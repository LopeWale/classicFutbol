//! C-ABI WebAssembly FFI boundary crate for `psfc-sim` (which enforces `#![forbid(unsafe_code)]`).
//!
//! Zero `unsafe` blocks and zero external JS bundler requirements: host environments
//! (browsers and Node.js CI) read/write linear memory buffers via exported pointers.

use psfc_sim::ai::suggest_cpu_input;
use psfc_sim::input::{BTN_CALL_RUN, BTN_LOB, BTN_PASS, BTN_SHOOT, BTN_THROUGH};
use psfc_sim::{
    CpuDifficulty, FixtureSnapshot, Fp, InputFrame, MatchPhase, MatchSimulation, PlayerActionState,
    SideController, TeamSide,
};
use serde::Serialize;
use std::cell::RefCell;

struct WasmSession {
    snapshot: FixtureSnapshot,
    sim: MatchSimulation,
    frames: Vec<[InputFrame; 2]>,
    checkpoints: Vec<HashCheckpointDto>,
}

impl WasmSession {
    fn new(snapshot: FixtureSnapshot, sim: MatchSimulation) -> Self {
        // Both exhibition and frozen league matches need room for inputs.
        // Bound the initial allocation even for an untrusted local snapshot.
        let half = snapshot.rules.half_duration_ticks.min(36_000) as usize;
        let periods = if snapshot.rules.extra_time_enabled { 3 } else { 2 };
        let capacity = half * periods + 512;
        Self {
            snapshot,
            sim,
            frames: Vec::with_capacity(capacity),
            checkpoints: Vec::with_capacity(capacity / 60),
        }
    }
}

#[derive(Clone, Serialize)]
struct HashCheckpointDto {
    tick: u32,
    hash_hex: String,
}

#[derive(Serialize)]
struct ExportedInputLog {
    session_id: String,
    claimed_final_hash_hex: String,
    claimed_score: [u16; 2],
    hash_checkpoints: Vec<HashCheckpointDto>,
    frames_hex: String,
    tick_count: u32,
}

#[derive(Serialize)]
struct ExportedSummary<'a> {
    fixture_id: &'a str,
    format_name: &'a str,
    players_per_side: usize,
    tick: u32,
    clock_ticks: u32,
    half: u8,
    finished: bool,
    final_hash_hex: String,
    score: [u16; 2],
    went_to_extra_time: bool,
    shootout_score: Option<[u8; 2]>,
    possession_ticks: [u32; 2],
    home_player_stats: Vec<psfc_sim::PlayerMatchStats>,
    away_player_stats: Vec<psfc_sim::PlayerMatchStats>,
    events: &'a [psfc_sim::MatchEvent],
}

#[derive(Serialize)]
struct ExportedTeams<'a> {
    home: &'a psfc_sim::TeamSnapshot,
    away: &'a psfc_sim::TeamSnapshot,
    subs_used: [u8; 2],
}

thread_local! {
    static INPUT_BUF: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static OUTPUT_BUF: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static PACKED_STATE: RefCell<Vec<i32>> = const { RefCell::new(Vec::new()) };
    static SESSION: RefCell<Option<WasmSession>> = const { RefCell::new(None) };
}

/// Contact render word (contract §3.2) with the keeper live-ball branch in bits `29..=30`
/// (`docs/round5-sim-renderer-contract.md`).
fn contact_render_word(p: &psfc_sim::PlayerState) -> u32 {
    p.contact.pack_word() | (u32::from(p.gk_recovery.branch & 0x3) << 29)
}

fn set_output_bytes(bytes: Vec<u8>) -> usize {
    let len = bytes.len();
    OUTPUT_BUF.with(|b| {
        *b.borrow_mut() = bytes;
    });
    len
}

/// Controller code: `0` Human, `1..=5` CPU at Amateur, Semi-Pro, Professional, World Class,
/// Legendary (the host menu's `DIFF_OPTIONS` codes); larger values clamp to Legendary.
fn decode_controller(mode: u32) -> SideController {
    match mode {
        0 => SideController::Human,
        m => SideController::Cpu(CpuDifficulty::from_level(i64::from(m) - 1)),
    }
}

/// The level an auto-piloted human side plays at in `sim_auto_step`: the match's CPU level (the
/// level the person set, so a simulated rest of the match is played at it), or the human side's
/// AI level when both sides are human.
fn auto_step_level(snapshot: &FixtureSnapshot) -> CpuDifficulty {
    match (snapshot.rules.home_controller, snapshot.rules.away_controller) {
        (SideController::Cpu(d), _) | (_, SideController::Cpu(d)) => d,
        _ => psfc_sim::ai::HUMAN_SIDE_AI_LEVEL,
    }
}

fn encode_frames_hex(pairs: &[[InputFrame; 2]]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(pairs.len() * 32);
    for [h, a] in pairs {
        for b in h.to_bytes().into_iter().chain(a.to_bytes()) {
            out.push(HEX[(b >> 4) as usize] as char);
            out.push(HEX[(b & 0x0F) as usize] as char);
        }
    }
    out
}

#[no_mangle]
pub extern "C" fn wasm_prepare_input_buf(len: usize) -> *mut u8 {
    INPUT_BUF.with(|buf| {
        let mut b = buf.borrow_mut();
        b.clear();
        b.resize(len, 0);
        b.as_mut_ptr()
    })
}

#[no_mangle]
pub extern "C" fn wasm_output_ptr() -> *const u8 {
    OUTPUT_BUF.with(|buf| buf.borrow().as_ptr())
}

#[no_mangle]
pub extern "C" fn wasm_output_len() -> usize {
    OUTPUT_BUF.with(|buf| buf.borrow().len())
}

#[no_mangle]
pub extern "C" fn wasm_packed_state_ptr() -> *const i32 {
    PACKED_STATE.with(|buf| buf.borrow().as_ptr())
}

#[no_mangle]
pub extern "C" fn wasm_packed_state_len() -> usize {
    PACKED_STATE.with(|buf| buf.borrow().len())
}

/// Initialize a preset 5v5 (`format_code = 0`) or 11v11 (`format_code = 1`) match.
/// Writes the resulting `FixtureSnapshot` JSON to `OUTPUT_BUF` and returns `1` on success.
#[no_mangle]
pub extern "C" fn sim_init_preset(
    format_code: u32,
    seed_lo: u32,
    seed_hi: u32,
    half_ticks: u32,
    home_mode: u32,
    away_mode: u32,
) -> i32 {
    let seed = ((seed_hi as u64) << 32) | (seed_lo as u64);
    let mut snapshot = if format_code == 1 {
        FixtureSnapshot::sample_eleven_a_side(seed)
    } else {
        FixtureSnapshot::sample_five_a_side(seed)
    };
    if half_ticks >= 60 {
        snapshot.rules.half_duration_ticks = half_ticks;
    }
    snapshot.rules.home_controller = decode_controller(home_mode);
    snapshot.rules.away_controller = decode_controller(away_mode);

    match MatchSimulation::new(&snapshot) {
        Ok(sim) => {
            let json = serde_json::to_vec(&snapshot).unwrap_or_default();
            set_output_bytes(json);
            SESSION.with(|s| {
                *s.borrow_mut() = Some(WasmSession::new(snapshot, sim));
            });
            1
        }
        Err(e) => {
            set_output_bytes(e.to_string().into_bytes());
            0
        }
    }
}

/// Initialize from a frozen `FixtureSnapshot` JSON written into `INPUT_BUF`.
#[no_mangle]
pub extern "C" fn sim_init_from_snapshot_json() -> i32 {
    let parsed: Result<FixtureSnapshot, String> = INPUT_BUF.with(|buf| {
        serde_json::from_slice(&buf.borrow()).map_err(|e| e.to_string())
    });
    let snapshot = match parsed {
        Ok(s) => s,
        Err(err) => {
            set_output_bytes(err.into_bytes());
            return 0;
        }
    };
    match MatchSimulation::new(&snapshot) {
        Ok(sim) => {
            let json = serde_json::to_vec(&snapshot).unwrap_or_default();
            set_output_bytes(json);
            SESSION.with(|s| {
                *s.borrow_mut() = Some(WasmSession::new(snapshot, sim));
            });
            1
        }
        Err(err) => {
            set_output_bytes(err.to_string().into_bytes());
            0
        }
    }
}

/// Advance one 60 Hz tick and record the exact `[home, away]` input frames.
/// Upper 16 bits of `h_btns` / `a_btns` carry `InputFrame.reserved` (e.g. deterministic substitution command).
#[no_mangle]
pub extern "C" fn sim_tick(
    h_mx: i32,
    h_my: i32,
    h_ax: i32,
    h_ay: i32,
    h_btns: u32,
    a_mx: i32,
    a_my: i32,
    a_ax: i32,
    a_ay: i32,
    a_btns: u32,
) -> u32 {
    let home = InputFrame {
        move_x: h_mx.clamp(-127, 127) as i8,
        move_y: h_my.clamp(-127, 127) as i8,
        aim_x: h_ax.clamp(-127, 127) as i8,
        aim_y: h_ay.clamp(-127, 127) as i8,
        buttons: (h_btns & 0xFFFF) as u16,
        reserved: ((h_btns >> 16) & 0xFFFF) as u16,
    };
    let away = InputFrame {
        move_x: a_mx.clamp(-127, 127) as i8,
        move_y: a_my.clamp(-127, 127) as i8,
        aim_x: a_ax.clamp(-127, 127) as i8,
        aim_y: a_ay.clamp(-127, 127) as i8,
        buttons: (a_btns & 0xFFFF) as u16,
        reserved: ((a_btns >> 16) & 0xFFFF) as u16,
    };

    SESSION.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some(sess) = guard.as_mut() else {
            return 0;
        };
        if !sess.sim.is_finished() {
            let pair = [home, away];
            sess.sim.tick(&pair);
            sess.frames.push(pair);
            let t = sess.sim.state().tick;
            if t % 60 == 0 {
                sess.checkpoints.push(HashCheckpointDto {
                    tick: t,
                    hash_hex: format!("{:016x}", sess.sim.state_hash()),
                });
            }
        }
        sess.sim.state().tick
    })
}

/// Fast-forward up to `steps` ticks using deterministic tactical auto-inputs for any Human side
/// while logging those exact `InputFrame`s so host replay validation still matches 100% bit-for-bit!
/// The host uses it to simulate the rest of a match the person leaves (pause menu "sim to end",
/// official-session submit); the auto-piloted side plays at the match's CPU level
/// ([`auto_step_level`]), not a fixed World Class.
#[no_mangle]
pub extern "C" fn sim_auto_step(steps: u32) -> u32 {
    SESSION.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some(sess) = guard.as_mut() else {
            return 0;
        };
        let level = auto_step_level(&sess.snapshot);
        for _ in 0..steps {
            if sess.sim.is_finished() {
                break;
            }
            let h_in = match sess.snapshot.rules.home_controller {
                SideController::Human => suggest_cpu_input(sess.sim.state(), TeamSide::Home, level),
                SideController::Cpu(_) => InputFrame::IDLE,
            };
            let a_in = match sess.snapshot.rules.away_controller {
                SideController::Human => suggest_cpu_input(sess.sim.state(), TeamSide::Away, level),
                SideController::Cpu(_) => InputFrame::IDLE,
            };
            let pair = [h_in, a_in];
            sess.sim.tick(&pair);
            sess.frames.push(pair);
            let t = sess.sim.state().tick;
            if t % 60 == 0 {
                sess.checkpoints.push(HashCheckpointDto {
                    tick: t,
                    hash_hex: format!("{:016x}", sess.sim.state_hash()),
                });
            }
        }
        sess.sim.state().tick
    })
}

/// Packs current render state into `PACKED_STATE` (`i32` array) for zero-GC 60 FPS JS rendering:
/// Header (18 `i32`s):
/// `[0]=tick`, `[1]=clock_ticks`, `[2]=half`, `[3]=phase_code`, `[4]=home_score`, `[5]=away_score`,
/// `[6]=players_per_side`, `[7]=home_ctrl_idx`, `[8]=away_ctrl_idx`,
/// `[9]=ball_x_mm`, `[10]=ball_y_mm`, `[11]=ball_z_mm`, `[12]=ball_vx_mm`, `[13]=ball_vy_mm`, `[14]=ball_vz_mm`,
/// `[15]=ball_owner_side (-1,0,1)`, `[16]=ball_owner_idx`, `[17]=pending_event_count`
/// Followed by `2 * players_per_side` blocks of 10 `i32`s:
/// `[side, idx, shirt_no, role_code, x_mm, y_mm, vx_mm, vy_mm, facing_bam, flags_stamina_charge]`
/// where `flags_stamina_charge`:
/// - bits `0..=3`: `action_code` (`0..9`; 9 = keeper in a spread, `ai::gk_in_spread`)
/// - bits `4..=14`: `stamina_permille` (`0..=1000`)
/// - bits `15..=25`: `charge_permille` (`0..=1000`)
/// - bit `26`: `sent_off` (`0..1`)
/// - bit `27`: `has_yellow_card` (`0..1`)
/// - bits `28..=31`: `jump_z_steps` (`0..=15`, `60mm` per step -> `0..=900mm` aerial header elevation!)
#[no_mangle]
pub extern "C" fn sim_pack_render_state() -> usize {
    SESSION.with(|cell| {
        let guard = cell.borrow();
        let Some(sess) = guard.as_ref() else {
            return 0;
        };
        let st = sess.sim.state();
        let pps = st.format.players_per_side;
        let phase_code: i32 = match st.phase {
            MatchPhase::KickOff { .. } => 0,
            MatchPhase::OpenPlay => 1,
            MatchPhase::SetPiece { kind, .. } => 2 + (kind as i32),
            MatchPhase::GoalScored { .. } => 10,
            MatchPhase::HalfTime { .. } => 11,
            MatchPhase::FullTime => 12,
        };
        let (owner_side, owner_idx) = match st.phase {
            MatchPhase::GoalScored {
                scoring_team,
                scorer_idx,
                ..
            } => (scoring_team.index() as i32, scorer_idx as i32),
            _ => match st.ball.owner {
                Some((s, idx)) => (s.index() as i32, idx as i32),
                None => (-1, -1),
            },
        };

        PACKED_STATE.with(|buf| {
            let mut out = buf.borrow_mut();
            out.clear();
            out.reserve(27 + pps * 26);
            out.extend_from_slice(&[
                st.tick as i32,
                st.clock_ticks as i32,
                st.half as i32,
                phase_code,
                st.score[0] as i32,
                st.score[1] as i32,
                pps as i32,
                st.controlled_idx[0] as i32,
                st.controlled_idx[1] as i32,
                st.ball.pos.x.to_milli() as i32,
                st.ball.pos.y.to_milli() as i32,
                st.ball.pos.z.to_milli() as i32,
                st.ball.vel.x.to_milli() as i32,
                st.ball.vel.y.to_milli() as i32,
                st.ball.vel.z.to_milli() as i32,
                owner_side,
                owner_idx,
                st.pending_events.len() as i32,
            ]);

            let classify_kick_kind = |button: u16| -> i32 {
                if button & (BTN_SHOOT | BTN_CALL_RUN) == (BTN_SHOOT | BTN_CALL_RUN) {
                    6 // Power shot
                } else if button & (BTN_THROUGH | BTN_CALL_RUN) == (BTN_THROUGH | BTN_CALL_RUN) {
                    7 // Lofted through ball
                } else if (button & BTN_SHOOT) != 0 && (button & BTN_LOB) != 0 {
                    5 // Chip shot (LB/L1 + Shoot)
                } else if (button & BTN_SHOOT) != 0 {
                    4
                } else if (button & BTN_LOB) != 0 {
                    3
                } else if (button & BTN_THROUGH) != 0 {
                    2
                } else if (button & BTN_PASS) != 0 {
                    1
                } else {
                    0
                }
            };

            for (s, side_players) in st.players.iter().enumerate() {
                let side = if s == 0 { TeamSide::Home } else { TeamSide::Away };
                // The keeper's spread (`ai::gk_in_spread`: set, or down after it) is drawn from
                // the sim's state, so the pose is the block that counts.
                let keeper_spread = psfc_sim::ai::gk_in_spread(st, side);
                for p in side_players {
                    let action_code: i32 = match p.action {
                        PlayerActionState::Normal if p.index == 0 && keeper_spread => 9,
                        PlayerActionState::Normal => 0,
                        PlayerActionState::Charging { .. } | PlayerActionState::Striking { .. } => 1,
                        PlayerActionState::Tackling { .. } => 2,
                        PlayerActionState::Sliding { .. } => 3,
                        PlayerActionState::Diving { .. } => 4,
                        PlayerActionState::Stumbled { .. } => 5,
                        PlayerActionState::Cooldown { .. } => 6,
                        PlayerActionState::SkillMove { .. } => 7,
                        PlayerActionState::GettingUp { .. } => 8,
                    };
                    let stamina = p.stamina_permille.clamp(0, 1000);
                    let mut charge = (p.charge_ratio_permille() as i32).clamp(0, 1000);
                    // Surface live pre-contact input buffer charge on the HUD power bar.
                    if charge == 0 && p.index == st.controlled_idx[s] {
                        if let Some(buf) = st.input_buffer[s] {
                            charge = (buf.charge_ratio_permille() as i32).clamp(0, 1000);
                        }
                    }
                    let has_yellow = i32::from(p.yellow_cards > 0);
                    let jump_step = ((p.z.to_milli().clamp(0, 900)) / 60) as i32;
                    let packed = (action_code & 0xF)
                        | ((stamina & 0x7FF) << 4)
                        | ((charge & 0x7FF) << 15)
                        | ((i32::from(p.sent_off)) << 26)
                        | (has_yellow << 27)
                        | ((jump_step & 0xF) << 28);

                    out.extend_from_slice(&[
                        s as i32,
                        p.index as i32,
                        p.shirt_number as i32,
                        p.role as i32,
                        p.pos.x.to_milli() as i32,
                        p.pos.y.to_milli() as i32,
                        p.vel.x.to_milli() as i32,
                        p.vel.y.to_milli() as i32,
                        p.facing_bam as i32,
                        packed,
                    ]);
                }
            }
            let aim_bam_for = |side_idx: usize| -> i32 {
                let c_idx = st.controlled_idx[side_idx];
                if let Some(cp) = st.players[side_idx].get(c_idx) {
                    if let PlayerActionState::Charging { aim, .. } | PlayerActionState::Striking { aim, .. } = cp.action {
                        if aim.len() > Fp::from_milli(100) {
                            return aim.to_bam() as i32;
                        }
                        return cp.facing_bam as i32;
                    }
                    if let Some(buf) = st.input_buffer[side_idx] {
                        if buf.aim.len() > Fp::from_milli(100) {
                            return buf.aim.to_bam() as i32;
                        }
                        return cp.facing_bam as i32;
                    }
                    if let MatchPhase::SetPiece {
                        team, taker_idx, ..
                    } = st.phase
                    {
                        if team.index() == side_idx && taker_idx == c_idx {
                            return cp.facing_bam as i32;
                        }
                    }
                }
                -1
            };
            // Trailing words:
            // `[spin_side_milli, spin_top_milli, home_aim_bam, away_aim_bam, home_next_switch_idx, away_next_switch_idx,
            //   ball_hold_and_touch_word, player_kinematic_cue[0 .. 2*pps]]`
            let home_att = i32::from(st.is_attacking_context(TeamSide::Home));
            let away_att = i32::from(st.is_attacking_context(TeamSide::Away));
            let ball_hold_and_touch = 0x0400_0000
                | (home_att << 24)
                | (away_att << 25)
                | ((i32::from(st.ball.gk_hold_ticks) & 0xFFFF) << 8)
                | (i32::from(st.ball.dribble_touch_cd) & 0xFF);
            out.extend_from_slice(&[
                st.ball.spin_side.to_milli() as i32,
                st.ball.spin_top.to_milli() as i32,
                aim_bam_for(0),
                aim_bam_for(1),
                sess.sim
                    .best_switch_target(TeamSide::Home)
                    .map(|i| i as i32)
                    .unwrap_or(-1),
                sess.sim
                    .best_switch_target(TeamSide::Away)
                    .map(|i| i as i32)
                    .unwrap_or(-1),
                ball_hold_and_touch,
            ]);
            for (s, side_players) in st.players.iter().enumerate() {
                for p in side_players {
                    // Round 5 contract §3.1: dive kind (1..=4) while Diving or GettingUp, else 0.
                    let dive_kind: i32 = match p.action {
                        PlayerActionState::Diving { kind, .. }
                        | PlayerActionState::GettingUp { kind, .. } => {
                            i32::from(psfc_sim::state::effective_dive_kind(kind))
                        }
                        _ => 0,
                    };
                    let (kick_kind, finesse, action_ticks, dir_bam, has_dir): (
                        i32,
                        i32,
                        i32,
                        i32,
                        i32,
                    ) = match p.action {
                        // Charge never exceeds 54 ticks. Bit 7 distinguishes the locked
                        // power bar from the approach countdown in the same cue byte.
                        PlayerActionState::Striking { contact_in, finesse, aim, .. } => (
                            classify_kick_kind(psfc_sim::input::BTN_SHOOT),
                            i32::from(finesse), 0x80 | i32::from(contact_in), aim.to_bam() as i32, 1,
                        ),
                        PlayerActionState::Charging {
                            button,
                            ticks,
                            finesse,
                            aim,
                        } => {
                            let kind = classify_kick_kind(button);
                            let (bam, hd) = if aim.len() > Fp::from_milli(100) {
                                (aim.to_bam() as i32, 1)
                            } else {
                                (p.facing_bam as i32, 0)
                            };
                            (
                                kind,
                                i32::from(finesse && kind != 6),
                                (ticks.min(255)) as i32,
                                bam,
                                hd,
                            )
                        }
                        PlayerActionState::Tackling { ticks_left } => {
                            (0, 0, i32::from(ticks_left), p.facing_bam as i32, 0)
                        }
                        PlayerActionState::Sliding { ticks_left, dir } => {
                            let (bam, hd) = if dir.len() > Fp::from_milli(100) {
                                (dir.to_bam() as i32, 1)
                            } else {
                                (p.facing_bam as i32, 0)
                            };
                            (0, 0, i32::from(ticks_left), bam, hd)
                        }
                        PlayerActionState::Diving { ticks_left, dir, .. } => {
                            let (bam, hd) = if dir.len() > Fp::from_milli(100) {
                                (dir.to_bam() as i32, 1)
                            } else {
                                (p.facing_bam as i32, 0)
                            };
                            (0, 0, i32::from(ticks_left), bam, hd)
                        }
                        // Lying along the dive direction: always `has_dir = 1`.
                        PlayerActionState::GettingUp { ticks_left, dir, .. } => {
                            let bam = if dir.len() > Fp::from_milli(100) {
                                dir.to_bam() as i32
                            } else {
                                p.facing_bam as i32
                            };
                            (0, 0, i32::from(ticks_left), bam, 1)
                        }
                        PlayerActionState::Stumbled { ticks_left }
                        | PlayerActionState::Cooldown { ticks_left } => {
                            (0, 0, i32::from(ticks_left), p.facing_bam as i32, 0)
                        }
                        PlayerActionState::SkillMove {
                            ticks_left, dir, ..
                        } => {
                            let (bam, hd) = if dir.len() > Fp::from_milli(100) {
                                (dir.to_bam() as i32, 1)
                            } else {
                                (p.facing_bam as i32, 0)
                            };
                            (0, 0, i32::from(ticks_left), bam, hd)
                        }
                        PlayerActionState::Normal => {
                            if p.index == st.controlled_idx[s] {
                                if let Some(buf) = st.input_buffer[s] {
                                    let kind = classify_kick_kind(buf.button);
                                    let (bam, hd) = if buf.aim.len() > Fp::from_milli(100) {
                                        (buf.aim.to_bam() as i32, 1)
                                    } else {
                                        (p.facing_bam as i32, 0)
                                    };
                                    (
                                        kind,
                                        i32::from(buf.finesse && kind != 6),
                                        (buf.charge_ticks.min(255)) as i32,
                                        bam,
                                        hd,
                                    )
                                } else {
                                    (0, 0, 0, p.facing_bam as i32, 0)
                                }
                            } else {
                                (0, 0, 0, p.facing_bam as i32, 0)
                            }
                        }
                    };
                     let cue = (kick_kind & 0x7)
                        | ((finesse & 0x1) << 3)
                        | ((action_ticks & 0xFF) << 4)
                        | ((dir_bam & 0xFFFF) << 12)
                        | ((has_dir & 0x1) << 28)
                        | ((dive_kind & 0x7) << 29);
                    out.push(cue);
                }
            }
            // Trailing per-player elevation, vertical velocity, skill kind, and kick-strike trigger word:
            // - bits `0..=11`: `z_mm` (`0..=4095`, smooth 1mm precision without 60mm staircase spikes)
            // - bits `12..=25`: `vz_mm + 8192` (`0..=16383`, signed `-8.0..+8.0 m/s` vertical velocity)
            // - bits `26..=28`: `skill_kind` (`0..=4`: 1=Roulette, 2=StepOver, 3=BallRoll, 4=FakeShot)
            // - bits `29..=31`: `recent_kick_kind` (`0` idle, `1..=5` when `p.recent_kick_ticks > 0`)
            for side_players in &st.players {
                for p in side_players {
                    let z_mm = p.z.to_milli().clamp(0, 4095) as i32;
                    let vz_biased = (p.vz.to_milli().clamp(-8000, 8000) + 8192) as i32;
                    let skill_kind = match p.action {
                        PlayerActionState::SkillMove { kind, .. } => i32::from(kind) & 0x7,
                        _ => 0,
                    };
                    let recent_kick = if p.recent_kick_ticks > 0 {
                        i32::from(p.recent_kick_kind) & 0x7
                    } else {
                        0
                    };
                    let elev_word = (z_mm & 0xFFF)
                        | ((vz_biased & 0x3FFF) << 12)
                        | (skill_kind << 26)
                        | (recent_kick << 29);
                    out.push(elev_word);
                }
            }
            // Trailing per-player body-contact word (round 5, docs/round5-sim-renderer-contract.md
            // §3.2; `ContactInfo::pack_word`), detected by `len >= contactBase + 2 * pps` with
            // `contactBase = elevBase + 2 * pps`:
            // - bits `0..=15`: `contact_dir_bam` (direction to the touching body, 0 if none)
            // - bits `16..=25`: `contact_strength_permille` (1000 = 6 m/s closing at onset, x0.92
            //   decay per tick while the contact persists)
            // - bit `26`: `in_contact`, bit `27`: `other_is_carrier`, bit `28`: `yielded_this_tick`
            // - bits `29..=30`: keeper live-ball branch `PlayerState::gk_recovery.branch` (0 dead-ball,
            //   1 gather, 2 chained re-dive, 3 scramble; 0 for everyone else), bit `31`: jockey stance
            for (side, side_players) in st.players.iter().enumerate() {
                for (idx, p) in side_players.iter().enumerate() {
                    let jockey = u32::from((st.jockey_pose[side] >> idx) & 1);
                    out.push((contact_render_word(p) | (jockey << 31)) as i32);
                }
            }
            // Keep the stride constant across restarts and replay frames.
            // The two signed millimetre coordinates are used only on corners.
            let inputs = sess.frames.last().copied().unwrap_or([InputFrame::IDLE; 2]);
            if let Some(target) = sess.sim.corner_guide(&inputs) {
                out.extend_from_slice(&[target.x.to_milli() as i32, target.y.to_milli() as i32]);
            } else {
                out.extend_from_slice(&[0, 0]);
            }
            out.len()
        })
    })
}

#[no_mangle]
pub extern "C" fn sim_drain_events_json() -> usize {
    SESSION.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some(sess) = guard.as_mut() else {
            return set_output_bytes(b"[]".to_vec());
        };
        let events = sess.sim.drain_events();
        let json = serde_json::to_vec(&events).unwrap_or_else(|_| b"[]".to_vec());
        set_output_bytes(json)
    })
}

#[no_mangle]
pub extern "C" fn sim_export_teams_json() -> usize {
    SESSION.with(|cell| {
        let guard = cell.borrow();
        let Some(sess) = guard.as_ref() else {
            return set_output_bytes(b"{}".to_vec());
        };
        let st = sess.sim.state();
        let dto = ExportedTeams {
            home: &st.teams[0],
            away: &st.teams[1],
            subs_used: st.subs_used,
        };
        let json = serde_json::to_vec(&dto).unwrap_or_else(|_| b"{}".to_vec());
        set_output_bytes(json)
    })
}

#[no_mangle]
pub extern "C" fn sim_state_hash_hex() -> usize {
    SESSION.with(|cell| {
        let guard = cell.borrow();
        let Some(sess) = guard.as_ref() else {
            return set_output_bytes(Vec::new());
        };
        let hx = format!("{:016x}", sess.sim.state_hash());
        set_output_bytes(hx.into_bytes())
    })
}

#[no_mangle]
pub extern "C" fn sim_export_input_log_json() -> usize {
    SESSION.with(|cell| {
        let guard = cell.borrow();
        let Some(sess) = guard.as_ref() else {
            return set_output_bytes(b"{}".to_vec());
        };
        let st = sess.sim.state();
        let log = ExportedInputLog {
            session_id: format!("wasm-{}", sess.snapshot.fixture_id),
            claimed_final_hash_hex: format!("{:016x}", sess.sim.state_hash()),
            claimed_score: st.score,
            hash_checkpoints: sess.checkpoints.clone(),
            frames_hex: encode_frames_hex(&sess.frames),
            tick_count: st.tick,
        };
        let json = serde_json::to_vec(&log).unwrap_or_else(|_| b"{}".to_vec());
        set_output_bytes(json)
    })
}

#[no_mangle]
pub extern "C" fn sim_export_summary_json() -> usize {
    SESSION.with(|cell| {
        let guard = cell.borrow();
        let Some(sess) = guard.as_ref() else {
            return set_output_bytes(b"{}".to_vec());
        };
        let st = sess.sim.state();
        let summary = ExportedSummary {
            fixture_id: &st.fixture_id,
            format_name: &st.format.name,
            players_per_side: st.format.players_per_side,
            tick: st.tick,
            clock_ticks: st.clock_ticks,
            half: st.half,
            finished: sess.sim.is_finished(),
            final_hash_hex: format!("{:016x}", sess.sim.state_hash()),
            score: st.score,
            went_to_extra_time: st.went_to_extra_time,
            shootout_score: st.shootout_score,
            possession_ticks: st.possession_ticks,
            home_player_stats: st.combined_player_stats(TeamSide::Home),
            away_player_stats: st.combined_player_stats(TeamSide::Away),
            events: &st.recorded_events,
        };
        let json = serde_json::to_vec(&summary).unwrap_or_else(|_| b"{}".to_vec());
        set_output_bytes(json)
    })
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn controller_codes_follow_the_menu_and_auto_step_follows_the_cpu_level() {
        assert_eq!(decode_controller(0), SideController::Human);
        for (code, level) in (1..=5).zip(CpuDifficulty::ALL) {
            assert_eq!(decode_controller(code), SideController::Cpu(level));
        }
        assert_eq!(decode_controller(9), SideController::Cpu(CpuDifficulty::Legendary));
        let mut snap = FixtureSnapshot::sample_five_a_side(3);
        snap.rules.home_controller = SideController::Human;
        snap.rules.away_controller = SideController::Cpu(CpuDifficulty::SemiPro);
        assert_eq!(auto_step_level(&snap), CpuDifficulty::SemiPro);
        snap.rules.away_controller = SideController::Human;
        assert_eq!(auto_step_level(&snap), psfc_sim::ai::HUMAN_SIDE_AI_LEVEL);
    }

    /// Round 5 contract §3.2: the contact words are `2 * pps` words,
    /// right after the elev words, one `ContactInfo::pack_word` per player in `st.players` order.
    #[test]
    fn contact_words_trail_the_elev_words() {
        // 5v5, both sides human-controlled and auto-piloted by `sim_auto_step`.
        assert_eq!(sim_init_preset(0, 7, 0, 2 * 60 * 60, 0, 0), 1);
        let mut seen = 0;
        let mut outfield_jockey = false;
        // Every tick of 40 s: the auto-pilot's controlled players move through the virtual
        // user's intent layer (full avoidance) since the parity round, so a contact is rarer at
        // any one sampled instant than it was with a sample per second.
        for _ in 0..40 * 60 {
            sim_auto_step(1);
            let len = sim_pack_render_state();
            let (pps, words, expect, jockey) = SESSION.with(|cell| {
                let guard = cell.borrow();
                let st = guard.as_ref().unwrap().sim.state();
                let expect: Vec<i32> = st
                    .players
                    .iter()
                    .flatten()
                    .map(|p| contact_render_word(p) as i32)
                    .collect();
                let words = PACKED_STATE.with(|b| b.borrow().clone());
                (st.format.players_per_side, words, expect, st.jockey_pose)
            });
            assert_eq!(len, words.len());
            assert_eq!(expect.len(), 2 * pps);
            // Header 18 + 10 per player + 7 trailing ball words + cue + elev + contact.
            let contact_end = 18 + 10 * 2 * pps + 7 + 3 * 2 * pps;
            assert_eq!(words.len(), contact_end + 2);
            let contacts = &words[contact_end - 2 * pps..contact_end];
            for (side, team) in contacts.chunks_exact(pps).enumerate() {
                let mut mask = 0u16;
                for (idx, &word) in team.iter().enumerate() {
                    assert_eq!(word & i32::MAX, expect[side * pps + idx]);
                    if word < 0 {
                        mask |= 1 << idx;
                    }
                }
                assert_eq!(mask, jockey[side]);
                outfield_jockey |= mask & !1 != 0;
            }
            if words[3] != 3 {
                assert_eq!(&words[contact_end..], &[0, 0]);
            }
            seen += expect.iter().filter(|&&w| (w >> 26) & 1 == 1).count();
            for &w in &expect {
                let c = psfc_sim::ContactInfo::unpack_word(w as u32 & 0x1FFF_FFFF);
                assert_eq!(c.pack_word() as i32, w & 0x1FFF_FFFF);
                assert_eq!((w as u32) >> 31, 0);
            }
        }
        assert!(seen > 0, "no contact word set in 40 s");
        assert!(outfield_jockey, "no outfielder jockeyed in 40 s");
    }
}
