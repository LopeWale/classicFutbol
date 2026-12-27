//! Deterministic 60 Hz football simulation engine (`MatchSimulation`).

use crate::ai::{
    best_ball_intercept_for_player, choose_safe_gk_distribution, decide_goalkeeper,
    compute_outfield_ai_intent, generate_cpu_input, predict_ball_xy_at_ticks,
    world_anchor_for_player,
};
use crate::config::{SideController, TeamSide, TICKS_PER_SECOND};
use crate::events::{MatchEvent, MatchEventType, PlayerMatchStats};
use crate::input::{
    AssistLevel, AutoSwitchMode, ControlSettings, DefendingMode, InputFrame, BTN_CALL_RUN,
    BTN_CONTAIN, BTN_FINESSE, BTN_GK_RUSH, BTN_JOCKEY, BTN_LOB, BTN_PACE_CONTROL, BTN_PASS,
    BTN_SHOOT, BTN_SKILL, BTN_SLIDE, BTN_SPRINT, BTN_SWITCH, BTN_TACKLE, BTN_TEAMMATE_CONTAIN,
    BTN_THROUGH, RESERVED_SETTINGS_FLAG, RESERVED_SUB_FLAG,
};
use crate::input::{charge_units_to_ticks, max_charge_ticks_for};
use crate::math::{angle_diff_bam, atan2_bam, turn_toward_bam, Fp, Vec2, Vec3};
use crate::referee::{
    judge_contact, Attrs, Bearing, CardKind, FoulGrade, HeldCard, Offence, PreTick, RefereeCall,
    RestartAward, RulesProfile, SinBin, TackleFacts, Tactical, ADVANTAGE_BOX_TICKS, HOLD_FROM_BEHIND,
    HOLD_FROM_SIDE, HOLD_IMPACT_LINE,
};
use crate::rng::DeterministicRng;
use crate::snapshot::{FixtureSnapshot, PlayerRole};
use crate::state::{
    AssistCandidate, BallState, BufferedAction, MatchPhase, MatchState, PassInFlight,
    PendingAdvantage, PlayerActionState, PlayerState, PossessionContext, RestartKind,
    RestartTouchState,
};
use crate::state::{
    dive_elapsed_ticks, dive_total_ticks, effective_dive_kind, getup_total_ticks,
    DIVE_CONTACT_TICKS, DIVE_GROUND_TICKS, DIVE_LAUNCH_END_TICKS, DIVE_TOTAL_TICKS,
};

const CHARGE_MASK: u16 = BTN_PASS | BTN_THROUGH | BTN_LOB | BTN_SHOOT;
// Carry attack modifiers with the kick through wind-up, release and first-time
// buffering. Only the primary face button controls release. A retro shoulder
// also sends pace control and finesse, so it keeps its existing chip command.
fn kick_command(button: u16, input: InputFrame) -> u16 {
    let run = input.pressed(BTN_CALL_RUN);
    if button & BTN_SHOOT != 0 {
        if run && input.pressed(BTN_FINESSE) && !input.pressed(BTN_PACE_CONTROL) {
            return BTN_SHOOT | BTN_CALL_RUN; // power shot
        }
        if button & BTN_CALL_RUN != 0 {
            return button;
        }
        if run || input.pressed(BTN_LOB) {
            return BTN_SHOOT | BTN_LOB;
        }
    } else if run && button & (BTN_PASS | BTN_THROUGH) != 0 {
        return button | BTN_CALL_RUN;
    }
    button
}

fn start_kick(input: InputFrame) -> u16 {
    let primary = if input.pressed(BTN_SHOOT) {
        BTN_SHOOT
    } else if input.pressed(BTN_LOB) {
        BTN_LOB
    } else if input.pressed(BTN_THROUGH) {
        BTN_THROUGH
    } else {
        BTN_PASS
    };
    kick_command(primary, input)
}

/// Normalised power-bar fill `(0, 1]` for `ticks` held on `button`, using the per-action fill time
/// from [`max_charge_ticks_for`] (pass 500 ms, lob/cross 600 ms, shot 900 ms).
#[inline]
fn charge_norm_for(button: u16, ticks: u16) -> Fp {
    let max = max_charge_ticks_for(button);
    Fp::from_ratio(ticks.clamp(1, max) as i64, max as i64)
}
/// 15 ticks at 60 Hz = exact 250ms pre-contact input buffer window.
const INPUT_BUFFER_TTL_TICKS: u8 = 15;
const QUICK_LOW_MAX_TICKS: u16 = 8;
/// Unified Right-Stick deflection threshold (`0.58`) for rising-edge directional switches, skill moves, and knock-ons.
const RSTICK_FLICK_THRESH_MM: i64 = 580;
/// "Air Balls" auto-switching: the height at which a free ball counts as an air ball. The only
/// published figure is from a later title's controller-settings text ("8 feet in the air or
/// higher"); FIFA 11 itself says only "high balls".
const AIR_BALL_SWITCH_HEIGHT_MM: i64 = 2_400;
/// When a free ball the opponents touched last stops being "their pass on its way" and becomes a
/// loose ball. No figure is published for these; they are this sim's own: a pass older than 2 s
/// or slower than a walk is going nowhere, and without a pass in flight anything faster than a
/// firm pass (passes here leave the foot at 10 to 13 m/s) is a shot or a clearance.
const THEIR_PASS_MAX_TICKS: u32 = 120;
const THEIR_PASS_MIN_SPEED_MM_S: i64 = 2_500;
const STRUCK_BALL_SPEED_MM_S: i64 = 9_000;
/// Goal celebration length (ticks, 5 s): FIFA 11-13 interactive celebration window (report range
/// 300-480 ticks), long enough for a beaten keeper's full dive cycle (at most 96 + 90 ticks).
/// The match clock does not run during it. Hard timeout: the restart always follows.
pub const CELEBRATION_TICKS: u16 = 300;
/// A diving keeper holding the ball stops this far (mm) in front of his goal line.
const DIVE_BALL_LINE_MARGIN_MM: i64 = 600;
/// Minimum distance (mm) between a diving / getting-up keeper's centre and a goal post.
const DIVE_POST_CLEARANCE_MM: i64 = 350;

/// Resolves live kick/pass/shot aim vector:
/// - Human under dual-map `ControlProfile` (`!is_cpu && dual_map`): strictly Left Stick (`move_vec`)
///   so Right Stick is 100% dedicated to Skill Moves, Knock-Ons, and Directional Player Switching.
/// - Legacy single-map raw `InputFrame` (`!is_cpu && !dual_map`): Left Stick primary, `aim_vec` fallback.
/// - CPU (`is_cpu`): explicit `aim_vec` generated by AI takes priority over `move_vec`.
#[inline]
fn resolve_kick_aim(inp: InputFrame, is_cpu: bool, dual_map: bool, fallback: Vec2) -> Vec2 {
    if is_cpu {
        if inp.aim_vec().len() > Fp::from_milli(150) {
            inp.aim_vec()
        } else if inp.move_vec().len() > Fp::from_milli(140) {
            inp.move_vec()
        } else {
            fallback
        }
    } else if dual_map && inp.move_vec().len() > Fp::ZERO {
        // Stick magnitude sets running speed, not the strength of directional aim.
        inp.move_vec().normalize_or_zero()
    } else if inp.move_vec().len() > Fp::from_milli(140) {
        inp.move_vec()
    } else if !dual_map && inp.aim_vec().len() > Fp::from_milli(150) {
        inp.aim_vec()
    } else {
        fallback
    }
}

/// Active step-in reach (body centre to ball) of a defender holding Jockey/Contain, at a
/// Standing Tackle of 90 (one value for every controller; the round-4 "manual" value).
pub const STEP_IN_REACH_MM: i64 = 515;
/// Passive claim: a ball an unshielding carrier dribbles into a defender's feet.
pub const PASSIVE_CLAIM_REACH_MM: i64 = 285;
/// Standing-tackle boot reach (boot point to ball) at a Standing Tackle of 90: the round-4 AI value,
/// now every body's (the human-only 640 mm was FC 27 Competitive "Manual-First Defending").
pub const STAND_TACKLE_BOOT_REACH_MM: i64 = 590;
/// Interception reach of a body that is not the pass's team, at a defensive reading of 90: the
/// round-4 AI value, now every body's (the human-only 630 mm was FC 27 Competitive).
pub const INTERCEPT_REACH_MM: i64 = 465;

/// Defensive reach of an action for a body with defending attribute `attr` (Standing Tackle for
/// tackles, the mean of tackling and positioning for interceptions): `base x (0.82 + 0.002 attr)`,
/// i.e. the full base at 90, 0.96 at 70, 0.90 at 40, 1.018 at 99. FIFA 22 lets attributes set "how
/// far players can reach to intercept" and FC 26 gates stand-tackle animations by Standing Tackle
/// (<71 basic, 71-84 most, 85+ all); the 10 % span is an [estimate].
pub fn defensive_reach_mm(base_mm: i64, attr: u8) -> i64 {
    base_mm * (820 + 2 * i64::from(attr.min(99))) / 1_000
}

/// Shot Assistance's goal-frame target: the lateral `y` on the goal line that a shot aimed
/// `aim_norm` (unit) from `kicker_pos` is assisted toward (`execute_kick`). A person's stick is
/// read as a tilt across the goal frame (frame tilt x 0.82 + the stick's ray x 0.18; a neutral stick
/// snaps to the far corner away from the keeper); the CPU's aim is already an exact world-space ray
/// at its corner. `ai::virtual_user_shot_stick` inverts this for the CPU's virtual user on a human
/// side, so it tilts the stick the way a person with Assisted shooting would.
#[allow(clippy::too_many_arguments)]
pub(crate) fn shot_assist_target_y(
    aim_norm: Vec2,
    kicker_pos: Vec2,
    attack_sign: i64,
    opp_goal_x: Fp,
    goal_half_w: Fp,
    opp_gk_y: Fp,
    finesse: bool,
    kicker_is_cpu: bool,
) -> Fp {
    let aim_toward_goal = aim_norm.x.mul(Fp::from_int(attack_sign as i32));
    let dx_goal = (opp_goal_x - kicker_pos.x).abs().max(Fp::from_milli(1_500));
    if aim_toward_goal < Fp::from_milli(-450) {
        let wide_sign = if aim_norm.y >= Fp::ZERO { Fp::ONE } else { Fp::NEG_ONE };
        return wide_sign.mul(goal_half_w.mul(Fp::from_milli(1_380)));
    }
    let frame_reach = if finesse { Fp::from_milli(875) } else { Fp::from_milli(840) };
    let eff_ax = aim_toward_goal.max(Fp::from_milli(420));
    let ray_y = (kicker_pos.y + dx_goal.mul(aim_norm.y).div(eff_ax))
        .clamp(-goal_half_w.mul(Fp::from_milli(890)), goal_half_w.mul(Fp::from_milli(890)));
    if kicker_is_cpu {
        // CPU `aim_norm` is already an exact world-space ray toward the open corner!
        ray_y
    } else if aim_norm.y.abs() < Fp::from_milli(160) && aim_toward_goal > Fp::from_milli(250) {
        // Neutral stick: snap to the far corner away from the GK. If the GK is centred, pick the
        // far post across the shooter's body (opposite the shooter's lateral offset).
        let ref_y = if opp_gk_y.abs() > Fp::from_milli(320) {
            opp_gk_y
        } else if kicker_pos.y.abs() > Fp::from_milli(600) {
            kicker_pos.y
        } else {
            opp_gk_y - kicker_pos.y
        };
        let away_sign = if ref_y >= Fp::ZERO { Fp::NEG_ONE } else { Fp::ONE };
        away_sign.mul(goal_half_w.mul(Fp::from_milli(660)))
    } else {
        let frame_y = aim_norm.y.clamp(Fp::NEG_ONE, Fp::ONE).mul(goal_half_w.mul(frame_reach));
        (frame_y.mul(Fp::from_milli(820)) + ray_y.mul(Fp::from_milli(180)))
            .clamp(-goal_half_w.mul(Fp::from_milli(885)), goal_half_w.mul(Fp::from_milli(885)))
    }
}

/// Shot Assistance's error-free shot direction for `assist` (`execute_kick`): Manual the aim
/// itself, Semi the aim blended 55 / 45 with the assisted direction, Assisted the direction to the
/// goal-frame target `assisted_target_y`.
pub(crate) fn shot_assist_base_dir(
    aim_norm: Vec2,
    kicker_pos: Vec2,
    attack_sign: i64,
    opp_goal_x: Fp,
    assisted_target_y: Fp,
    assist: AssistLevel,
) -> Vec2 {
    let assisted_dir = (Vec2::new(opp_goal_x, assisted_target_y) - kicker_pos).normalize_or_zero();
    match assist {
        AssistLevel::Manual => aim_norm,
        AssistLevel::Semi => {
            if aim_norm.x.mul(Fp::from_int(attack_sign as i32)) > Fp::from_milli(150) {
                (aim_norm.scale(Fp::from_milli(550)) + assisted_dir.scale(Fp::from_milli(450))).normalize_or_zero()
            } else {
                aim_norm
            }
        }
        AssistLevel::Assisted => assisted_dir,
    }
}

#[derive(Debug, Clone)]
pub struct SimError(pub String);

impl core::fmt::Display for SimError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// An offence the referee has called, before sanctions (`MatchSimulation::award_foul`).
#[derive(Clone, Copy, Debug)]
struct FoulCall {
    offender: (TeamSide, usize),
    victim: (TeamSide, usize),
    offence: Offence,
    grade: Option<FoulGrade>,
    pos: Vec2,
}

#[derive(Clone, Debug)]
pub struct MatchSimulation {
    state: MatchState,
    /// Per side, whether this tick's input frame is the CPU's virtual user (`InputFrame::
    /// is_virtual_user_frame`). Derived from the tick's inputs before anything reads it, so it is
    /// not match state and is neither hashed nor saved.
    virtual_user_frame: [bool; 2],
    // Frozen fixtures replay with the corner positioning they started with.
    short_corner_support: bool,
    preserve_pass_direction: bool,
    track_manual_receiver: bool,
}

impl MatchSimulation {
    /// The execution-error profile of `side`'s kicks and touches this tick (`ai::execution_profile`):
    /// the CPU side's level, the human side's AI level for the CPU's virtual user on a human side,
    /// none for a person.
    #[inline]
    fn execution_profile(&self, side: TeamSide) -> Option<&'static crate::ai::LevelProfile> {
        crate::ai::execution_profile(&self.state, side, self.virtual_user_frame[side.index()])
    }

    /// The virtual user's shooting patience (`MatchState::shot_patience`), written here inside the
    /// tick from the patience bits of its frame (`input::RESERVED_PATIENCE_MASK`), whether it drives
    /// a CPU side (`ai::generate_cpu_input`, called in this tick) or auto-pilots a human side (a
    /// frame tagged `RESERVED_VIRTUAL_USER_FLAG`, built by `ai::suggest_cpu_input` outside it).
    /// The virtual user keeps no memory of its own, so the same rule holds on both code paths.
    /// A person's frame carries no patience and is ignored. A side that has lost the ball, or whose
    /// opponent restarts play, is no longer patient.
    fn update_shot_patience(&mut self, inputs: &[InputFrame; 2]) {
        use crate::input::{RESERVED_PATIENCE_ARM, RESERVED_PATIENCE_BEAT, RESERVED_PATIENCE_END};
        for side in [TeamSide::Home, TeamSide::Away] {
            let s = side.index();
            let is_cpu = match side {
                TeamSide::Home => self.state.rules.home_controller.is_cpu(),
                TeamSide::Away => self.state.rules.away_controller.is_cpu(),
            };
            let op = if is_cpu || inputs[s].is_virtual_user_frame() { inputs[s].patience_op() } else { 0 };
            let cur = self.state.shot_patience[s];
            let next = match op {
                RESERVED_PATIENCE_ARM => 1,
                RESERVED_PATIENCE_BEAT if cur > 0 => cur.saturating_add(1),
                RESERVED_PATIENCE_END => 0,
                _ => cur,
            };
            let lost_ball = self.state.ball.owner.is_some_and(|(o, _)| o != side)
                || matches!(
                    self.state.phase,
                    MatchPhase::KickOff { team, .. } | MatchPhase::SetPiece { team, .. } if team != side
                );
            self.state.shot_patience[s] = if lost_ball { 0 } else { next };
        }
    }

    pub fn new(snapshot: &FixtureSnapshot) -> Result<Self, SimError> {
        snapshot.validate().map_err(SimError)?;

        let build_side = |side: TeamSide, snap: &crate::snapshot::TeamSnapshot| {
            let roles: Vec<_> = snap.starters.iter().map(|p| p.role).collect();
            let anchors = crate::config::role_aware_formation_anchors(
                &snap.formation,
                snapshot.format.players_per_side,
                &roles,
            );
            let mut players = Vec::with_capacity(snap.starters.len());
            let mut stats = Vec::with_capacity(snap.starters.len());
            for (idx, p) in snap.starters.iter().enumerate() {
                let anchor = anchors.get(idx).copied().unwrap_or((0, 0));
                players.push(PlayerState {
                    team: side,
                    index: idx,
                    footballer_id: p.footballer_id.clone(),
                    name: p.name.clone(),
                    shirt_number: p.shirt_number,
                    role: p.role,
                    attributes: p.attributes,
                    base_anchor_permille: anchor,
                    pos: Vec2::ZERO,
                    vel: Vec2::ZERO,
                    z: Fp::ZERO,
                    vz: Fp::ZERO,
                    facing_bam: if side == TeamSide::Home { 0 } else { 32768 },
                    stamina_permille: 1_000,
                    action: PlayerActionState::Normal,
                    run_boost_ticks: 0,
                    recent_kick_ticks: 0,
                    recent_kick_kind: 0,
                    contain_stamina: 100,
                    contain_cooldown: 0,
                    skill_chain_count: 0,
                    skill_chain_decay_ticks: 0,
                    jump_recover_ticks: 0,
                    overlap_ticks: 0,
                    yellow_cards: 0,
                    sent_off: false,
                    steer_debug: crate::state::SteerDebug::default(),
                    contact: crate::state::ContactInfo::default(),
                    balance_budget: crate::state::full_balance_budget(),
                    jostle_partner: 0,
                    jostle_ticks: 0,
                    contact_stumble_ticks: 0,
                    contact_stumble_speed_milli: 0,
                    contact_cmd: crate::state::ContactCmd::default(),
                    gk_recovery: crate::state::GkRecovery::default(),
                });
                stats.push(PlayerMatchStats {
                    footballer_id: p.footballer_id.clone(),
                    name: p.name.clone(),
                    team: Some(side),
                    ..PlayerMatchStats::default()
                });
            }
            (players, stats)
        };

        let (home_players, home_stats) = build_side(TeamSide::Home, &snapshot.home);
        let (away_players, away_stats) = build_side(TeamSide::Away, &snapshot.away);
        let default_ctrl_home = snapshot.format.players_per_side.saturating_sub(1).max(1);
        let default_ctrl_away = snapshot.format.players_per_side.saturating_sub(1).max(1);

        // Frozen fixtures retain the behaviour they started with. As before,
        // unversioned five-a-side presets use the current rules.
        let five_revision = match (snapshot.format.players_per_side, snapshot.gameplay_version.as_str()) {
            (5, "0.1.0-5v5") => 0,
            (5, "0.1.1-5v5") => 1,
            (5, "0.1.2-5v5") => 2,
            (5, "0.1.3-5v5") => 3,
            (5, "0.1.4-5v5") => 4,
            (5, "0.1.5-5v5") => 5,
            (5, "0.1.6-5v5") => 6,
            (5, "0.1.7-5v5") => 7,
            (5, "0.1.8-5v5") => 8,
            (5, "0.1.9-5v5") => 9,
            (5, "0.1.10-5v5") => 10,
            (5, _) => 11,
            _ => 0,
        };
        let mut sim = Self {
            state: MatchState {
                continuous_strike: five_revision >= 6,
                stride_passes: five_revision >= 7,
                defensive_handoffs: five_revision >= 8,
                five_defensive_reads: five_revision >= 9,
                five_outlets_and_cover: five_revision >= 10,
                directed_returns: five_revision >= 11,
                jockey_pose: [0; 2],
                box_handoffs: five_revision >= 5,
                directed_five: five_revision >= 2,
                fixture_id: snapshot.fixture_id.clone(),
                format: snapshot.format.clone(),
                rules: snapshot.rules.clone(),
                teams: [snapshot.home.clone(), snapshot.away.clone()],
                tick: 0,
                clock_ticks: 0,
                half: 1,
                score: [0, 0],
                possession_ticks: [0, 0],
                possession_balance_permille: 0,
                phase: MatchPhase::KickOff {
                    team: TeamSide::Home,
                    wait_ticks: 0,
                },
                controlled_idx: [default_ctrl_home, default_ctrl_away],
                prev_buttons: [0, 0],
                switch_cooldown: [0, 0],
                manual_switch_lock: [0, 0],
                control_settings: [ControlSettings::default(), ControlSettings::default()],
                dual_map_controls: [false, false],
                switch_move_assist_ticks: [0, 0],
                switch_move_assist_dir: [Vec2::ZERO, Vec2::ZERO],
                prev_rstick_active: [false, false],
                teammate_contain_idx: [None, None],
                push_pull_slow_ticks: [0, 0],
                input_buffer: [None, None],
                cpu_target_charge: [0, 0],
                shot_patience: [0, 0],
                restart_touch_state: None,
                pending_advantage: None,
                subs_used: [0, 0],
                players: [home_players, away_players],
                player_stats: [home_stats, away_stats],
                archived_player_stats: [Vec::new(), Vec::new()],
                ball: BallState {
                    pos: Vec3::ZERO,
                    prev_pos: Vec3::ZERO,
                    vel: Vec3::ZERO,
                    spin_side: Fp::ZERO,
                    spin_top: Fp::ZERO,
                    owner_ticks: 0,
                    owner_ticks_of: None,
                    owner: None,
                    gk_hold_ticks: 0,
                    dribble_touch_cd: 0,
                    last_touch_team: None,
                    last_touch_player: None,
                    last_touch_meta: None,
                    last_team_touch_meta: [None, None],
                    offside_team: None,
                    offside_mask: 0,
                    deliberate_foot_backpass: None,
                    pending_shot_on_target: None,
                    kicker_lockout: None,
                    possession_grace_ticks: 0,
                    shot_launched_tick: 0,
                    shot_origin: Vec2::ZERO,
                    pass_in_flight: None,
                    assist_candidate: None,
                },
                rng: DeterministicRng::new(snapshot.seed),
                went_to_extra_time: false,
                shootout_score: None,
                gk_brain: [crate::state::GoalkeeperBrain::default(); 2],
                ai_memory: Default::default(),
                steer_memory: Default::default(),
                referee: Default::default(),
                pending_events: Vec::new(),
                recorded_events: Vec::new(),
            },
            virtual_user_frame: [false; 2],
            track_manual_receiver: five_revision >= 4,
            preserve_pass_direction: five_revision >= 3,
            short_corner_support: five_revision >= 1,
        };
        sim.arrange_kickoff(TeamSide::Home);
        sim.emit_event(
            MatchEventType::KickOff,
            TeamSide::Home,
            None,
            None,
            "First half ready for kick-off".to_string(),
        );
        Ok(sim)
    }

    #[inline]
    fn set_last_touch(&mut self, side: TeamSide, idx: usize) {
        let p = &self.state.players[side.index()][idx];
        let fid = p.footballer_id.clone();
        let pname = p.name.clone();
        self.state.ball.last_team_touch_meta[side.index()] = Some((fid.clone(), pname.clone()));
        self.state.ball.last_touch_team = Some(side);
        self.state.ball.last_touch_player = Some((side, idx));
        self.state.ball.last_touch_meta = Some((side, fid, pname));
    }

    /// Snapshots IFAB Law 11 offside positions (`1 << idx`) for all teammates of `side` at the
    /// exact tick `kicker_idx` plays or touches the ball.
    fn snapshot_offside_mask(&mut self, side: TeamSide, kicker_idx: usize) {
        if !self.state.rules.offsides_enabled {
            self.state.ball.offside_team = None;
            self.state.ball.offside_mask = 0;
            return;
        }
        let count = self.state.players[side.index()].len();
        let mut mask: u16 = 0;
        for idx in 1..count.min(16) {
            if idx != kicker_idx
                && !self.state.players[side.index()][idx].sent_off
                && self.is_player_offside_at_pass(side, kicker_idx, idx)
            {
                mask |= 1_u16 << idx;
            }
        }
        self.state.ball.offside_team = Some(side);
        self.state.ball.offside_mask = mask;
    }

    /// Rolls back a tentative `shots_on_target` credit if an outfielder blocks the shot or it hits woodwork and misses.
    /// A draw from a near-normal distribution with mean 0 and standard deviation 1 (in thousandths,
    /// within +/-3000): the sum of three uniform draws.
    fn unit_normal_milli(&mut self) -> i64 {
        (0..3).map(|_| self.state.rng.range_milli(-1_000, 1_000).to_milli()).sum()
    }

    fn rollback_pending_shot_on_target(&mut self) {
        if let Some((shot_side, shot_fid)) = self.state.ball.pending_shot_on_target.take() {
            if let Some(st) = self.state.player_stats_mut_by_id(shot_side, &shot_fid) {
                st.shots_on_target = st.shots_on_target.saturating_sub(1);
            }
        }
    }

    /// IFAB Law 12: at any stoppage (throw-in, corner, goal kick, free kick, half-time, full-time)
    /// every card held for the next stoppage is shown before play restarts.
    fn flush_pending_advantage_card(&mut self) {
        self.flush_held_cards(None);
    }

    #[inline]
    pub fn state(&self) -> &MatchState {
        &self.state
    }

    #[inline]
    pub fn is_finished(&self) -> bool {
        matches!(self.state.phase, MatchPhase::FullTime)
    }

    #[inline]
    pub fn state_hash(&self) -> u64 {
        self.state.compute_hash()
    }

    pub fn drain_events(&mut self) -> Vec<MatchEvent> {
        core::mem::take(&mut self.state.pending_events)
    }

    pub fn save_state(&self) -> Result<Vec<u8>, SimError> {
        serde_json::to_vec(&self.state).map_err(|e| SimError(e.to_string()))
    }

    pub fn load_state(&mut self, bytes: &[u8]) -> Result<(), SimError> {
        let mut restored: MatchState =
            serde_json::from_slice(bytes).map_err(|e| SimError(e.to_string()))?;
        restored.directed_five = self.state.directed_five;
        restored.box_handoffs = self.state.box_handoffs;
        restored.continuous_strike = self.state.continuous_strike;
        restored.stride_passes = self.state.stride_passes;
        restored.defensive_handoffs = self.state.defensive_handoffs;
        restored.five_defensive_reads = self.state.five_defensive_reads;
        restored.five_outlets_and_cover = self.state.five_outlets_and_cover;
        restored.directed_returns = self.state.directed_returns;
        self.state = restored;
        Ok(())
    }

    /// Advance the simulation by one 60 Hz tick (`16.667 ms`).
    pub fn tick(&mut self, external_inputs: &[InputFrame; 2]) {
        if matches!(self.state.phase, MatchPhase::FullTime) {
            return;
        }

        self.state.tick = self.state.tick.saturating_add(1);
        self.state.jockey_pose = [0; 2];

        // Time on the ball, counted before any decision of this tick reads it.
        if self.state.ball.owner.is_some() && self.state.ball.owner == self.state.ball.owner_ticks_of {
            self.state.ball.owner_ticks = self.state.ball.owner_ticks.saturating_add(1);
        } else {
            self.state.ball.owner_ticks_of = self.state.ball.owner;
            self.state.ball.owner_ticks = 0;
        }

        // Execute any deterministic substitution or FIFA ControlSettings sync encoded in `external_inputs[s].reserved`
        for side in [TeamSide::Home, TeamSide::Away] {
            let s_idx = side.index();
            let is_human = match side {
                TeamSide::Home => !self.state.rules.home_controller.is_cpu(),
                TeamSide::Away => !self.state.rules.away_controller.is_cpu(),
            };
            let ext = external_inputs[s_idx];
            if let Some((pitch_slot, bench_idx)) = ext.decode_substitution() {
                self.apply_substitution(side, pitch_slot, bench_idx);
            } else if is_human {
                if let Some(cfg) = ext.decode_settings() {
                    self.state.control_settings[s_idx] = cfg;
                    self.state.dual_map_controls[s_idx] = true;
                } else if (ext.reserved & (RESERVED_SUB_FLAG | RESERVED_SETTINGS_FLAG)) == 0 {
                    self.state.control_settings[s_idx].auto_switch_mode = ext.auto_switch_mode();
                    if ext.is_dual_map_frame() {
                        self.state.dual_map_controls[s_idx] = true;
                    }
                }
            }
        }

        // Avoidance snapshot of every player (positions, velocities, priority classes), taken once
        // per tick BEFORE the CPU input generators run their team plans: `generate_cpu_input`
        // resets a side's move classes to the plan baseline, so a frame built later would see the
        // previous tick's refined classes on human sides but only baseline classes on CPU sides.
        // Taken here, both sides are seen with the classes refined during the previous tick, and the
        // velocity stage stays independent of the stepping order.
        let avoid_frame = crate::avoidance::build_frame(&self.state);
        // Steering memory (WA1): size it for this frame and age the per-pair passing sides.
        crate::avoidance::begin_tick(&mut self.state.steer_memory, &avoid_frame);

        let home_in = match self.state.rules.home_controller {
            SideController::Human => external_inputs[0],
            SideController::Cpu(diff) => generate_cpu_input(&self.state, TeamSide::Home, diff),
        };
        let away_in = match self.state.rules.away_controller {
            SideController::Human => external_inputs[1],
            SideController::Cpu(diff) => generate_cpu_input(&self.state, TeamSide::Away, diff),
        };
        let inputs = [home_in, away_in];
        self.virtual_user_frame = [inputs[0].is_virtual_user_frame(), inputs[1].is_virtual_user_frame()];
        self.update_shot_patience(&inputs);

        for c in &mut self.state.switch_cooldown {
            *c = c.saturating_sub(1);
        }
        for m in &mut self.state.manual_switch_lock {
            *m = m.saturating_sub(1);
        }
        for a in &mut self.state.switch_move_assist_ticks {
            *a = a.saturating_sub(1);
        }
        for p in &mut self.state.push_pull_slow_ticks {
            *p = p.saturating_sub(1);
        }
        let cur_tick = self.state.tick;
        for (s_i, side_players) in self.state.players.iter_mut().enumerate() {
            let active_contain = self.state.teammate_contain_idx[s_i];
            for (p_i, pl) in side_players.iter_mut().enumerate() {
                // Human contact stumble (steering-authority rule): counts down every tick.
                if pl.contact_stumble_ticks > 0 {
                    pl.contact_stumble_ticks -= 1;
                    if pl.contact_stumble_ticks == 0 {
                        pl.contact_stumble_speed_milli = 0;
                    }
                }
                if pl.recent_kick_ticks > 0 {
                    pl.recent_kick_ticks -= 1;
                    if pl.recent_kick_ticks == 0 {
                        pl.recent_kick_kind = 0;
                    }
                }
                if pl.skill_chain_decay_ticks > 0 {
                    pl.skill_chain_decay_ticks -= 1;
                    if pl.skill_chain_decay_ticks == 0 {
                        pl.skill_chain_count = 0;
                    }
                }
                if pl.contain_cooldown > 0 {
                    pl.contain_cooldown -= 1;
                } else if active_contain != Some(p_i) && cur_tick.is_multiple_of(4) {
                    pl.contain_stamina = (pl.contain_stamina + 1).min(100);
                }
            }
        }
        // Advance pre-contact Input Buffer & live Power Bar charging (with FIFA Super Cancel, Pass Transitions & Double-Tap Low Driven)!
        for s_idx in 0..2 {
            if self
                .state
                .ball
                .owner
                .is_some_and(|(o_side, _)| o_side.index() != s_idx)
            {
                self.state.input_buffer[s_idx] = None;
                continue;
            }
            let side_in = inputs[s_idx];
            let prev_b = self.state.prev_buttons[s_idx];
            let dual_map = self.state.dual_map_controls[s_idx];
            let is_cpu = match s_idx {
                0 => self.state.rules.home_controller.is_cpu(),
                _ => self.state.rules.away_controller.is_cpu(),
            };
            let super_cancel = !is_cpu
                && side_in.pressed(BTN_SPRINT)
                && is_pace_control_pressed(side_in, dual_map);
            if super_cancel {
                self.state.input_buffer[s_idx] = None;
                continue;
            }
            if let Some(mut buf) = self.state.input_buffer[s_idx] {
                if buf.charging {
                    let pass_mask = BTN_PASS | BTN_THROUGH | BTN_LOB;
                    let newly_pressed_pass = (side_in.buttons & pass_mask) & !(prev_b & pass_mask);
                    if (buf.button & BTN_SHOOT) == 0 && newly_pressed_pass != 0 {
                        buf.button = if (newly_pressed_pass & BTN_LOB) != 0 {
                            BTN_LOB
                        } else if (newly_pressed_pass & BTN_THROUGH) != 0 {
                            BTN_THROUGH
                        } else {
                            BTN_PASS
                        };
                    }
                    let primary_btn = if (buf.button & BTN_SHOOT) != 0 {
                        BTN_SHOOT
                    } else {
                        buf.button & CHARGE_MASK
                    };
                    let still_held = (side_in.buttons & primary_btn) != 0;
                    buf.button = kick_command(buf.button, side_in);
                    if is_finesse_pressed(side_in, dual_map) {
                        buf.finesse = true;
                    }
                    buf.aim = resolve_kick_aim(side_in, is_cpu, dual_map, buf.aim);
                    if still_held && buf.charge_ticks < max_charge_ticks_for(buf.button) {
                        buf.charge_ticks = side_in.advance_charge(buf.charge_ticks, buf.button);
                        buf.ttl_ticks = INPUT_BUFFER_TTL_TICKS;
                        self.state.input_buffer[s_idx] = Some(buf);
                    } else {
                        buf.charging = false;
                        buf.ttl_ticks = INPUT_BUFFER_TTL_TICKS;
                        self.state.input_buffer[s_idx] = Some(buf);
                    }
                } else {
                    // First-time shots stay steerable through contact, just
                    // like an on-ball wind-up. Neutral retains the last aim.
                    if self.state.continuous_strike && dual_map && !is_cpu
                        && !side_in.is_virtual_user_frame() && buf.button & BTN_SHOOT != 0
                    {
                        buf.aim = resolve_kick_aim(side_in, false, true, buf.aim);
                    }
                    // EA FC 26 Double-Tap Shoot (`power up B -> tap B before contact`) = Low Driven!
                    if (buf.button & BTN_SHOOT) != 0
                        && side_in.pressed(BTN_SHOOT)
                        && (prev_b & BTN_SHOOT) == 0
                    {
                        buf.low_driven = true;
                    }
                    if buf.ttl_ticks <= 1 {
                        self.state.input_buffer[s_idx] = None;
                    } else {
                        buf.ttl_ticks -= 1;
                        self.state.input_buffer[s_idx] = Some(buf);
                    }
                }
            }
        }

        // The contact solver only runs in OpenPlay. In every other phase the bodies are walked to
        // their marks or drift, so last tick's contact word and jostle lock would go stale and point
        // at bodies that are no longer there: clear them before the phase machine.
        if !matches!(self.state.phase, MatchPhase::OpenPlay) {
            self.clear_contact_state();
        }

        // Phase state machine before movement/ball
        match self.state.phase {
            MatchPhase::GoalScored {
                scoring_team,
                scorer_idx,
                celebration_ticks,
            } => {
                // Sampled before this tick's step, so a keeper who just got up is seen standing
                // for one tick of the celebration before the restart.
                let anyone_grounded = self
                    .state
                    .players
                    .iter()
                    .flatten()
                    .any(|p| !p.sent_off && p.action.is_dive_lifecycle());
                // A goal ends a spread like any other end of the shot (`ai::decide_goalkeeper`,
                // which does not run in this phase): a set keeper is down for the get-up.
                for s in [TeamSide::Home, TeamSide::Away] {
                    let set = crate::ai::gk_spread_set(&self.state, s);
                    let tick = self.state.tick;
                    let b = &mut self.state.gk_brain[s.index()];
                    if b.strike_cue_tick != 0 {
                        if set {
                            b.spread_down_until =
                                tick + crate::state::GETUP_TOTAL_TICKS[crate::state::DIVE_KIND_REFLEX as usize] as u32;
                        }
                        b.strike_cue_tick = 0;
                    }
                }
                // Actions, gravity and the dive lifecycle keep running through the celebration:
                // a keeper beaten mid-dive (or in a spread) lands, gets up, then joins the drift.
                self.step_dead_ball_bodies();
                if celebration_ticks <= 1 && !anyone_grounded {
                    let restart_team = scoring_team.opponent();
                    self.arrange_kickoff(restart_team);
                } else {
                    // The restart waits until a beaten keeper is back on his feet (FIFA: the ball
                    // returns to the centre once the celebration has died down). Every grounded
                    // state has a tick timeout, so the wait is bounded.
                    self.state.phase = MatchPhase::GoalScored {
                        scoring_team,
                        scorer_idx,
                        celebration_ticks: celebration_ticks.saturating_sub(1).max(1),
                    };
                    self.step_celebration_drift(scoring_team, scorer_idx);
                }
                self.state.prev_buttons = [inputs[0].buttons, inputs[1].buttons];
                return;
            }
            MatchPhase::HalfTime { wait_ticks } => {
                if wait_ticks <= 1 {
                    match self.state.half {
                        1 => {
                            self.state.half = 2;
                            self.arrange_kickoff(TeamSide::Away);
                            self.emit_event(
                                MatchEventType::KickOff,
                                TeamSide::Away,
                                None,
                                None,
                                "Second half kick-off".to_string(),
                            );
                        }
                        2 => {
                            self.state.half = 3;
                            self.state.went_to_extra_time = true;
                            self.arrange_kickoff(TeamSide::Home);
                            self.emit_event(
                                MatchEventType::ExtraTimeStart,
                                TeamSide::Home,
                                None,
                                None,
                                "Extra time first half kick-off".to_string(),
                            );
                        }
                        _ => {
                            self.state.half = 4;
                            self.arrange_kickoff(TeamSide::Away);
                            self.emit_event(
                                MatchEventType::KickOff,
                                TeamSide::Away,
                                None,
                                None,
                                "Extra time second half kick-off".to_string(),
                            );
                        }
                    }
                } else {
                    self.state.phase = MatchPhase::HalfTime {
                        wait_ticks: wait_ticks - 1,
                    };
                }
                self.state.prev_buttons = [inputs[0].buttons, inputs[1].buttons];
                return;
            }
            MatchPhase::KickOff { team, wait_ticks } => {
                let side_in = inputs[team.index()];
                let prev = self.state.prev_buttons[team.index()];
                let kick_pressed = (side_in.buttons & CHARGE_MASK) != 0 && (prev & CHARGE_MASK) == 0;
                if kick_pressed || wait_ticks >= 150 {
                    let taker_idx = self.state.controlled_idx[team.index()];
                    let attack_sign = team.attack_sign(self.state.second_half_swapped());
                    let default_aim = Vec2::new(Fp::from_int(-attack_sign as i32), Fp::from_milli(400));
                    let aim = if side_in.move_vec().len() > Fp::from_milli(150) {
                        side_in.move_vec()
                    } else {
                        default_aim.normalize_or_zero()
                    };
                    self.state.phase = MatchPhase::OpenPlay;
                    self.execute_kick(team, taker_idx, BTN_PASS, charge_units_to_ticks(8, BTN_PASS), false, false, aim);
                    // IFAB Law 8: kicker may not touch the ball a second time before another player,
                    // and cannot score an own goal directly from kick-off!
                    self.state.restart_touch_state = Some(RestartTouchState {
                        kind: None,
                        taker_side: team,
                        taker_idx,
                        indirect: false,
                    });
                } else {
                    self.state.phase = MatchPhase::KickOff {
                        team,
                        wait_ticks: wait_ticks + 1,
                    };
                }
                self.state.prev_buttons = [inputs[0].buttons, inputs[1].buttons];
                return;
            }
            MatchPhase::SetPiece {
                kind,
                team,
                spot,
                taker_idx,
                wait_ticks,
            } => {
                let t_s_idx = team.index();
                let side_in = inputs[t_s_idx];
                let prev = self.state.prev_buttons[t_s_idx];
                let action_btns = side_in.buttons & CHARGE_MASK;
                let just_pressed = action_btns != 0 && (prev & CHARGE_MASK) == 0;

                self.step_set_piece_movement(kind, team, taker_idx, spot);
                // Players walking to shared marks must not end the tick inside each other.
                self.deoverlap_restart_placement();

                let taker_is_cpu = match team {
                    TeamSide::Home => self.state.rules.home_controller.is_cpu(),
                    TeamSide::Away => self.state.rules.away_controller.is_cpu(),
                };
                let raw_stick = resolve_kick_aim(
                    side_in,
                    taker_is_cpu,
                    self.state.dual_map_controls[t_s_idx],
                    Vec2::ZERO,
                );
                let user_steering = raw_stick.len() > Fp::from_milli(140);
                let live_aim = if user_steering {
                    let clamped = self.clamp_set_piece_aim(kind, team, spot, raw_stick);
                    self.state.players[t_s_idx][taker_idx].facing_bam = clamped.to_bam();
                    clamped
                } else {
                    let cur_dir = Vec2::from_bam(self.state.players[t_s_idx][taker_idx].facing_bam, Fp::ONE);
                    self.clamp_set_piece_aim(kind, team, spot, cur_dir)
                };

                if kind == RestartKind::ThrowIn {
                    let taker_pos = self.state.players[t_s_idx][taker_idx].pos;
                    let hold_xy = taker_pos + live_aim.scale(Fp::from_milli(110));
                    self.state.ball.pos = Vec3::new(hold_xy.x, hold_xy.y, Fp::from_milli(1_820));
                }

                let taker_action = self.state.players[t_s_idx][taker_idx].action;
                let mut fire_delivery: Option<(u16, u16, bool, Vec2)> = None;
                match taker_action {
                    PlayerActionState::Charging {
                        button,
                        ticks,
                        finesse,
                        aim: prev_aim,
                    } => {
                        let primary_btn = if (button & BTN_SHOOT) != 0 {
                            BTN_SHOOT
                        } else {
                            button & CHARGE_MASK
                        };
                        let still_held = (side_in.buttons & primary_btn) != 0;
                        let next_ticks = side_in.advance_charge(ticks, button);
                        let next_finesse =
                            finesse || is_finesse_pressed(side_in, self.state.dual_map_controls[t_s_idx]);
                        let eff_aim = if user_steering {
                            live_aim
                        } else if prev_aim.len() > Fp::from_milli(120) {
                            prev_aim
                        } else {
                            live_aim
                        };
                        self.state.players[t_s_idx][taker_idx].facing_bam = eff_aim.to_bam();
                        if !still_held || next_ticks >= max_charge_ticks_for(button) {
                            self.state.players[t_s_idx][taker_idx].action =
                                PlayerActionState::Cooldown { ticks_left: 8 };
                            fire_delivery = Some((button, next_ticks, next_finesse, eff_aim));
                        } else {
                            self.state.players[t_s_idx][taker_idx].action = PlayerActionState::Charging {
                                button,
                                ticks: next_ticks,
                                finesse: next_finesse,
                                aim: eff_aim,
                            };
                        }
                    }
                    _ => {
                        let timeout_ticks = if user_steering { 360 } else { 210 };
                        if just_pressed {
                            let single_btn = if (action_btns & BTN_SHOOT) != 0 {
                                BTN_SHOOT
                            } else if (action_btns & BTN_LOB) != 0 {
                                BTN_LOB
                            } else if (action_btns & BTN_THROUGH) != 0 {
                                BTN_THROUGH
                            } else {
                                BTN_PASS
                            };
                            self.state.players[t_s_idx][taker_idx].action = PlayerActionState::Charging {
                                button: single_btn,
                                ticks: 1,
                                finesse: is_finesse_pressed(
                                    side_in,
                                    self.state.dual_map_controls[t_s_idx],
                                ),
                                aim: live_aim,
                            };
                        } else if wait_ticks >= timeout_ticks {
                            let no_direct_fk = !RulesProfile::of(&self.state).direct_free_kicks();
                            let is_indirect_fk = self
                                .state
                                .restart_touch_state
                                .is_some_and(|rt| rt.indirect);
                            let default_btn = match kind {
                                RestartKind::CornerKick => BTN_LOB,
                                RestartKind::PenaltyKick => BTN_SHOOT,
                                RestartKind::GoalKick => {
                                    let (b, _, _) = choose_safe_gk_distribution(&self.state, team);
                                    b
                                }
                                RestartKind::FreeKick => {
                                    if no_direct_fk || is_indirect_fk {
                                        BTN_PASS
                                    } else {
                                        let attack_sign = team.attack_sign(self.state.second_half_swapped());
                                        let opp_goal = Vec2::new(
                                            Fp::from_milli(attack_sign * self.state.format.half_length().to_milli()),
                                            Fp::ZERO,
                                        );
                                        if spot.dist(opp_goal) <= Fp::from_milli(25_000) {
                                            BTN_SHOOT
                                        } else {
                                            BTN_PASS
                                        }
                                    }
                                }
                                RestartKind::ThrowIn => BTN_PASS,
                            };
                            let default_charge = match kind {
                                RestartKind::PenaltyKick => 12,
                                RestartKind::CornerKick | RestartKind::GoalKick => 13,
                                RestartKind::FreeKick if default_btn == BTN_SHOOT => 14,
                                _ => 9,
                            };
                            fire_delivery = Some((
                                default_btn,
                                charge_units_to_ticks(default_charge, default_btn),
                                kind == RestartKind::FreeKick && default_btn == BTN_SHOOT,
                                live_aim,
                            ));
                        }
                    }
                }

                let def_side = team.opponent();
                let d_idx = def_side.index();
                let def_is_cpu = match def_side {
                    TeamSide::Home => self.state.rules.home_controller.is_cpu(),
                    TeamSide::Away => self.state.rules.away_controller.is_cpu(),
                };
                let def_in = inputs[d_idx];
                if kind == RestartKind::PenaltyKick && !self.state.players[d_idx][0].sent_off {
                    let dt = Fp::from_ratio(1, TICKS_PER_SECOND as i64);
                    let max_gk_y = (self.state.format.goal_half_width() - Fp::from_milli(280))
                        .max(Fp::from_milli(500));
                    let vy = def_in.move_vec().y.mul(Fp::from_milli(3_400));
                    let gk = &mut self.state.players[d_idx][0];
                    gk.pos.y = (gk.pos.y + vy.mul(dt)).clamp(-max_gk_y, max_gk_y);
                    gk.vel = Vec2::new(Fp::ZERO, vy);
                } else {
                    let def_prev = self.state.prev_buttons[d_idx];
                    let def_switch_rising = def_in.pressed(BTN_SWITCH) && (def_prev & BTN_SWITCH) == 0;
                    let rstick_now = !def_is_cpu
                        && def_in.aim_vec().len() > Fp::from_milli(RSTICK_FLICK_THRESH_MM);
                    let rstick_rising = rstick_now && !self.state.prev_rstick_active[d_idx];
                    if def_switch_rising || rstick_rising {
                        let sw_dir = if rstick_rising {
                            def_in.aim_vec()
                        } else {
                            Vec2::ZERO
                        };
                        self.switch_player(def_side, sw_dir);
                        self.state.switch_cooldown[d_idx] = 12;
                    }
                }
                self.state.prev_rstick_active[0] =
                    inputs[0].aim_vec().len() > Fp::from_milli(RSTICK_FLICK_THRESH_MM);
                self.state.prev_rstick_active[1] =
                    inputs[1].aim_vec().len() > Fp::from_milli(RSTICK_FLICK_THRESH_MM);

                if let Some((chosen_btn, charge_ticks, finesse, aim)) = fire_delivery {
                    self.state.phase = MatchPhase::OpenPlay;
                    self.execute_set_piece_delivery(
                        kind,
                        team,
                        taker_idx,
                        spot,
                        chosen_btn,
                        charge_ticks,
                        finesse,
                        aim,
                    );
                } else {
                    self.state.phase = MatchPhase::SetPiece {
                        kind,
                        team,
                        spot,
                        taker_idx,
                        wait_ticks: wait_ticks + 1,
                    };
                }
                self.state.prev_buttons = [inputs[0].buttons, inputs[1].buttons];
                return;
            }
            MatchPhase::OpenPlay => {}
            MatchPhase::FullTime => return,
        }

        // OpenPlay tick!
        self.state.clock_ticks = self.state.clock_ticks.saturating_add(1);
        if let Some((owner_side, _)) = self.state.ball.owner {
            self.state.possession_ticks[owner_side.index()] += 1;
            let target_bal = if owner_side == TeamSide::Home { 1_000 } else { -1_000 };
            let diff = target_bal - self.state.possession_balance_permille;
            self.state.possession_balance_permille += diff.clamp(-38, 38);
        } else if let Some(ref pass) = self.state.ball.pass_in_flight {
            let target_bal = if pass.team == TeamSide::Home { 850 } else { -850 };
            let diff = target_bal - self.state.possession_balance_permille;
            self.state.possession_balance_permille += diff.clamp(-24, 24);
        } else {
            let cur = self.state.possession_balance_permille;
            self.state.possession_balance_permille -= cur.clamp(-12, 12);
        }

        for side in [TeamSide::Home, TeamSide::Away] {
            for (idx, p) in self.state.players[side.index()].iter().enumerate() {
                if !p.sent_off {
                    self.state.player_stats[side.index()][idx].ticks_on_pitch += 1;
                }
            }
        }

        // 1. Handle LB/L1 & Right-Stick switching, Auto-Switching, FIFA 22 Teammate Contain Stamina, & Trigger Run
        for side in [TeamSide::Home, TeamSide::Away] {
            let s_idx = side.index();
            let inp = inputs[s_idx];
            let prev = self.state.prev_buttons[s_idx];
            let ctx = self.state.possession_context(side);
            let side_ctrl = match side {
                TeamSide::Home => self.state.rules.home_controller,
                TeamSide::Away => self.state.rules.away_controller,
            };

            let in_attack_ctx = self.side_in_attack_or_buffer(side, inp, prev);
            let switch_rising = inp.pressed(BTN_SWITCH) && (prev & BTN_SWITCH) == 0 && !in_attack_ctx;
            let loose_attack_kick = matches!(ctx, PossessionContext::LooseBall)
                && (inp.buttons & CHARGE_MASK) != 0
                && (in_attack_ctx
                    || (inp.buttons & (BTN_CONTAIN | BTN_JOCKEY | BTN_TEAMMATE_CONTAIN)) == 0);
            let rstick_len = inp.aim_vec().len();
            let rstick_now = rstick_len > Fp::from_milli(RSTICK_FLICK_THRESH_MM);
            let rstick_switch_rising = rstick_now
                && !self.state.prev_rstick_active[s_idx]
                && !matches!(ctx, PossessionContext::Attacking)
                && !loose_attack_kick
                && self.state.input_buffer[s_idx].is_none()
                && !side_ctrl.is_cpu();

            // A pass in flight is classified as loose. Keep control on the receiver
            // for a directed give-and-go, leaving the last two metres for first touch.
            let return_pass = self.state.ball.pass_in_flight.as_ref().filter(|pass| {
                rstick_switch_rising && self.state.directed_returns && !switch_rising
                    && matches!(ctx, PossessionContext::LooseBall)
                    && !inp.is_virtual_user_frame()
                    && inp.buttons & (BTN_JOCKEY | BTN_CONTAIN | BTN_TEAMMATE_CONTAIN) == 0
                    && pass.team == side && !pass.receiver_was_offside
                    && pass.passer_idx != 0 && pass.passer_idx != pass.intended_receiver_idx
                    && self.state.controlled_idx[s_idx] == pass.intended_receiver_idx
                    && !self.state.players[s_idx][pass.passer_idx].sent_off
            }).and_then(|pass| {
                let receiver = &self.state.players[s_idx][pass.intended_receiver_idx];
                let first_touch = receiver.pos.dist(self.state.ball.pos.xy()) <= Fp::from_int(2);
                (first_touch || self.state.tick.saturating_sub(pass.launched_tick) <= 12)
                    .then_some((pass.passer_idx, first_touch))
            });
            if let Some((passer, first_touch)) = return_pass {
                if !first_touch {
                    crate::ai::direct_return_run(&self.state, side, passer, inp.aim_vec());
                    self.state.players[s_idx][passer].run_boost_ticks = crate::ai::RUN_CALLED_TICKS as u16;
                }
            } else if switch_rising || rstick_switch_rising {
                let sw_dir = if rstick_switch_rising {
                    inp.aim_vec()
                } else {
                    Vec2::ZERO
                };
                self.switch_player(side, sw_dir);
                self.state.switch_cooldown[s_idx] = 12;
                self.state.manual_switch_lock[s_idx] = 75;
            } else {
                let auto_mode = match side_ctrl {
                    SideController::Human => self.state.control_settings[s_idx].auto_switch_mode,
                    SideController::Cpu(_) => AutoSwitchMode::AssistedBall,
                };
                self.auto_switch_player(side, auto_mode);
            }

            // FIFA 22 *Teammate Contain Stamina* (`RB / R1` hold off the ball):
            // Drains per-player `contain_stamina` and enters `contain_cooldown` (`2.5s`) when depleted!
            if !in_attack_ctx && inp.pressed(BTN_TEAMMATE_CONTAIN) {
                let current_ctrl = self.state.controlled_idx[s_idx];
                let mut best_tc: Option<usize> = None;
                let mut best_u = i64::MIN;
                for (idx, p) in self.state.players[s_idx].iter().enumerate().skip(1) {
                    if idx == current_ctrl || p.sent_off || p.contain_cooldown > 0 || p.contain_stamina == 0 {
                        continue;
                    }
                    // Round 4, area T: never pull a back-liner who owns a runner in behind.
                    if crate::ai::owns_runner(&self.state, side, idx) {
                        continue;
                    }
                    let u = self.defensive_switch_utility(side, idx);
                    if u > best_u {
                        best_u = u;
                        best_tc = Some(idx);
                    }
                }
                if let Some(tc_idx) = best_tc {
                    if self.state.tick.is_multiple_of(2) {
                        let pl = &mut self.state.players[s_idx][tc_idx];
                        pl.contain_stamina = pl.contain_stamina.saturating_sub(1);
                        if pl.contain_stamina == 0 {
                            pl.contain_cooldown = 150;
                        }
                    }
                    self.state.teammate_contain_idx[s_idx] =
                        (self.state.players[s_idx][tc_idx].contain_cooldown == 0).then_some(tc_idx);
                } else {
                    self.state.teammate_contain_idx[s_idx] = None;
                }
            } else {
                self.state.teammate_contain_idx[s_idx] = None;
            }

            // An unaccompanied release calls a short option. Reject modifiers
            // released with a kick, while charging, or after a possession change.
            if !side_ctrl.is_cpu() && !inp.is_virtual_user_frame()
                && prev & BTN_FINESSE != 0 && !inp.pressed(BTN_FINESSE)
                && (prev | inp.buttons) & (CHARGE_MASK | BTN_CALL_RUN) == 0
                && self.state.ball.owner == Some((side, self.state.controlled_idx[s_idx]))
                && self.state.ball.owner_ticks > 1
                && matches!(self.state.players[s_idx][self.state.controlled_idx[s_idx]].action, PlayerActionState::Normal)
            {
                crate::ai::call_short(&self.state, side, inp.move_vec());
            }
            let run_rising = inp.pressed(BTN_CALL_RUN) && (prev & BTN_CALL_RUN) == 0;
            if run_rising && in_attack_ctx
                && inp.buttons & CHARGE_MASK == 0
                && !matches!(self.state.players[s_idx][self.state.controlled_idx[s_idx]].action, PlayerActionState::Charging { .. } | PlayerActionState::Striking { .. })
            {
                self.trigger_teammate_run(side, inp.move_vec());
            }
        }

        // Referee: the bodies' approach velocities before anyone moves this tick.
        let referee_pre = PreTick::capture(&self.state);

        // 2. Step all players (movement, stamina, charging, tackles, GK dives)
        self.step_all_players(&inputs, &avoid_frame);

        // 3. Resolve active tackles against ball / ball carrier
        self.resolve_tackles();

        // 4. Step 3D ball physics & dribbler ball-carry
        if matches!(self.state.phase, MatchPhase::OpenPlay) {
            self.step_ball(&inputs);
        }

        // 5. Resolve loose ball pickups, pass completions, interceptions, offsides & GK saves
        if matches!(self.state.phase, MatchPhase::OpenPlay) {
            self.resolve_ball_contacts(&inputs);
        }

        // 5b. Step active IFAB Law 12 Referee Advantage window (whistles play back if advantage fails!)
        if matches!(self.state.phase, MatchPhase::OpenPlay) {
            self.step_pending_advantage();
        }

        // 6. Player-player soft body separation so models never stack on identical coordinates
        self.resolve_player_separation(&avoid_frame);

        // 6b. The referee judges this tick's contact (Law 12), the keeper's 8 s and Rush sin bins.
        self.referee_pass(&referee_pre);

        // 7. Check goal scored or out-of-bounds (throw-in, corner, goal kick)
        if matches!(self.state.phase, MatchPhase::OpenPlay) {
            self.check_boundaries_and_goals();
        }

        // 8. Check halftime / fulltime whistle (let an imminent shot or box attack finish, else blow whistle)
        if matches!(self.state.phase, MatchPhase::OpenPlay) {
            self.check_clock_whistle();
        }

        self.state.prev_buttons = [inputs[0].buttons, inputs[1].buttons];
        self.state.prev_rstick_active[0] =
            inputs[0].aim_vec().len() > Fp::from_milli(RSTICK_FLICK_THRESH_MM);
        self.state.prev_rstick_active[1] =
            inputs[1].aim_vec().len() > Fp::from_milli(RSTICK_FLICK_THRESH_MM);
    }

    /// Law 5 advantage window: called back to the original offence if the offending team wins
    /// the ball (or, in the penalty area, if no shot comes), over once the non-offending team has
    /// progressed or shot; any card waits for the next stoppage.
    fn step_pending_advantage(&mut self) {
        let Some(mut adv) = self.state.pending_advantage.take() else {
            return;
        };
        let owner = self.state.ball.owner;
        let owner_side = owner.map(|(s, _)| s);
        // A sending-off offence played on: the offender plays the ball -> stop play, send him off,
        // indirect free kick (Law 12).
        if adv.pending_red && owner == Some((adv.fouling_side, adv.fouler_idx)) {
            let spot = self.state.ball.pos.xy();
            let victim = adv.victim_side;
            self.state.pending_advantage = Some(adv);
            self.flush_held_cards(None);
            self.restart_for_offence(RestartAward::IndirectFreeKick, victim, 0, spot, false);
            return;
        }
        let restart = RestartAward::from_code(adv.restart_code);
        if owner_side == Some(adv.fouling_side) {
            let (vs, vi, pos) = (adv.victim_side, adv.victim_idx as usize, adv.foul_pos);
            self.state.pending_advantage = Some(adv);
            self.flush_held_cards(None);
            self.restart_for_offence(restart, vs, vi, pos, true);
            return;
        }
        let in_box = restart == RestartAward::PenaltyKick;
        let victim_sign = adv.victim_side.attack_sign(self.state.second_half_swapped());
        let prog_gain = (self.state.ball.pos.x.to_milli() - adv.start_ball_x.to_milli()) * victim_sign;
        let materialized = !in_box && owner_side == Some(adv.victim_side) && prog_gain >= 7_500;
        if materialized {
            self.hold_advantage_card(&adv);
            return;
        }
        if adv.ticks_left <= 1 {
            if in_box {
                // No shot came: the penalty.
                let (vs, vi, pos) = (adv.victim_side, adv.victim_idx as usize, adv.foul_pos);
                self.state.pending_advantage = Some(adv);
                self.flush_held_cards(None);
                self.restart_for_offence(restart, vs, vi, pos, true);
            } else {
                self.hold_advantage_card(&adv);
            }
            return;
        }
        adv.ticks_left -= 1;
        self.state.pending_advantage = Some(adv);
    }

    /// Restart arrangement (kick-off) followed by the round-5 placement de-overlap.
    fn arrange_kickoff(&mut self, kicking_team: TeamSide) {
        self.arrange_kickoff_raw(kicking_team);
        self.deoverlap_restart_placement();
    }

    /// Set-piece arrangement followed by the round-5 placement de-overlap.
    fn setup_set_piece(&mut self, kind: RestartKind, team: TeamSide, spot: Vec2) {
        self.setup_set_piece_with_taker(kind, team, spot, None);
    }

    /// [`Self::setup_set_piece`] with a named taker (Rush: the fouled player takes the free
    /// kick or penalty).
    fn setup_set_piece_with_taker(&mut self, kind: RestartKind, team: TeamSide, spot: Vec2, taker: Option<usize>) {
        self.setup_set_piece_raw(kind, team, spot, taker);
        self.deoverlap_restart_placement();
    }

    /// Deterministic de-overlap of a restart placement (round 5): no two players start within the
    /// 0.81 m shell sum. Pairs are visited in ascending flattened index (home 0..n, away 0..n) for
    /// a fixed number of sweeps; the later-indexed player moves (the earlier one if the later is
    /// the taker / ball owner). Candidates, first legal one wins: along the formation's lateral axis
    /// (pitch y, keeping x so halves and offside lines are unchanged), on the side it already
    /// leans to, then the other side, then straight away from the ball. A candidate is legal when
    /// it stays on the pitch, is not closer to the ball than the player was (keeps the 10-yard
    /// exclusion, the kick-off circle and the penalty-area / arc clearance), and does not land on
    /// a player already settled in this sweep. Free-kick wall members keep their deliberate 0.58 m
    /// shoulder-to-shoulder spacing. Fixed point only; idempotent on an overlap-free placement.
    fn deoverlap_restart_placement(&mut self) {
        // Runs after every restart arrangement and on every dead-ball walk tick: the bodies have
        // been placed or moved without the contact solver, so last tick's contact words and jostle
        // locks (set earlier in this same tick when the ball went out) would point at nobody.
        self.clear_contact_state();
        let sum = Fp::from_milli(2 * crate::avoidance::BODY_RADIUS_MM + 5);
        let half_len = self.state.format.half_length() - Fp::from_milli(200);
        let half_wid = self.state.format.half_width() - Fp::from_milli(200);
        let ball = self.state.ball.pos.xy();
        let (wall_team, wall): (Option<usize>, Vec<usize>) = match self.state.phase {
            MatchPhase::SetPiece {
                kind: RestartKind::FreeKick,
                team,
                spot,
                ..
            } => (
                Some(team.opponent().index()),
                self.compute_free_kick_wall(RestartKind::FreeKick, team, spot)
                    .iter()
                    .map(|w| w.0)
                    .collect(),
            ),
            _ => (None, Vec::new()),
        };
        let taker: Option<(usize, usize)> = match self.state.phase {
            MatchPhase::SetPiece { team, taker_idx, .. } => Some((team.index(), taker_idx)),
            _ => self.state.ball.owner.map(|(s, i)| (s.index(), i)),
        };
        let ids: Vec<(usize, usize)> = (0..2)
            .flat_map(|s| (0..self.state.players[s].len()).map(move |i| (s, i)))
            .filter(|&(s, i)| !self.state.players[s][i].sent_off)
            .collect();
        let in_wall = |id: (usize, usize)| wall_team == Some(id.0) && wall.contains(&id.1);
        for _sweep in 0..6 {
            let mut moved = false;
            for ai in 0..ids.len() {
                for bi in (ai + 1)..ids.len() {
                    let (ia, ib) = (ids[ai], ids[bi]);
                    if in_wall(ia) && in_wall(ib) {
                        continue;
                    }
                    let pa = self.state.players[ia.0][ia.1].pos;
                    let pb = self.state.players[ib.0][ib.1].pos;
                    if (pb - pa).len() >= sum {
                        continue;
                    }
                    // Move the later one unless it takes the restart.
                    let (anchor, mpos, mid) = if Some(ib) == taker { (pb, pa, ia) } else { (pa, pb, ib) };
                    let dx = mpos.x - anchor.x;
                    let need = sum.mul(sum) - dx.mul(dx);
                    let lean = if mpos.y >= anchor.y { Fp::ONE } else { Fp::NEG_ONE };
                    let mut cands: Vec<Vec2> = Vec::with_capacity(3);
                    if need > Fp::ZERO {
                        let dy = need.sqrt() + Fp::from_milli(5);
                        cands.push(Vec2::new(mpos.x, anchor.y + dy.mul(lean)));
                        cands.push(Vec2::new(mpos.x, anchor.y - dy.mul(lean)));
                    }
                    let away = (mpos - ball).normalize_or_zero();
                    let away = if away == Vec2::ZERO { Vec2::new(Fp::ZERO, lean) } else { away };
                    cands.push(anchor + away.scale(sum + Fp::from_milli(5)));
                    let d_ball = (mpos - ball).len();
                    let mut chosen: Option<Vec2> = None;
                    for c in cands {
                        if c.x.abs() > half_len || c.y.abs() > half_wid {
                            continue;
                        }
                        if (c - ball).len() + Fp::from_milli(1) < d_ball {
                            continue;
                        }
                        let clash = ids.iter().take(bi.max(ai) + 1).any(|&o| {
                            o != mid && (self.state.players[o.0][o.1].pos - c).len() < sum
                        });
                        if !clash {
                            chosen = Some(c);
                            break;
                        }
                    }
                    let c = chosen.unwrap_or_else(|| {
                        // Last resort: straight away from the ball, clamped to the pitch.
                        (mpos + away.scale(sum)).clamp_box(half_len, half_wid)
                    });
                    let p = &mut self.state.players[mid.0][mid.1];
                    p.pos = c;
                    moved = true;
                }
            }
            if !moved {
                break;
            }
        }
    }

    fn arrange_kickoff_raw(&mut self, kicking_team: TeamSide) {
        let half_len = self.state.format.half_length();
        let half_wid = self.state.format.half_width();
        let circle_clear_r = self.state.format.center_circle_radius() + Fp::from_milli(350);

        self.state.restart_touch_state = None;
        // Any held card was shown when the goal / half-time stopped play (`flush_held_cards`).
        self.flush_held_cards(None);
        self.state.referee.episodes.clear();
        self.state.referee.gk_control_ticks = 0;
        self.state.cpu_target_charge = [0, 0];
        self.state.input_buffer = [None, None];
        self.state.ball = BallState {
            pos: Vec3::ZERO,
            prev_pos: Vec3::ZERO,
            vel: Vec3::ZERO,
            spin_side: Fp::ZERO,
            spin_top: Fp::ZERO,
            owner_ticks: 0,
            owner_ticks_of: None,
            owner: None,
            gk_hold_ticks: 0,
            dribble_touch_cd: 0,
            last_touch_team: Some(kicking_team),
            last_touch_player: None,
            last_touch_meta: None,
            last_team_touch_meta: [None, None],
            offside_team: None,
            offside_mask: 0,
            deliberate_foot_backpass: None,
            pending_shot_on_target: None,
            kicker_lockout: None,
            possession_grace_ticks: 0,
            shot_launched_tick: 0,
            shot_origin: Vec2::ZERO,
            pass_in_flight: None,
            assist_candidate: None,
        };

        for side in [TeamSide::Home, TeamSide::Away] {
            let attack_sign = side.attack_sign(self.state.second_half_swapped());
            let count = self.state.players[side.index()].len();
            for (idx, p) in self.state.players[side.index()].iter_mut().enumerate() {
                if p.sent_off {
                    p.pos = Vec2::from_milli(0, self.state.format.pitch_width_mm);
                    p.vel = Vec2::ZERO;
                    continue;
                }
                let (ax_pm, ay_pm) = p.base_anchor_permille;
                let own_half_pm = if idx == 0 {
                    -920
                } else {
                    (-520 + (ax_pm + 500) * 320 / 1000).clamp(-820, -110)
                };
                let wx = Fp::from_milli(own_half_pm)
                    .mul(half_len)
                    .mul(Fp::from_int(attack_sign as i32));
                let wy = Fp::from_milli(ay_pm)
                    .mul(half_wid)
                    .mul(Fp::from_int(attack_sign as i32))
                    .mul(Fp::from_milli(800));

                let mut pos = Vec2::new(wx, wy);
                if side != kicking_team && idx > 0 && pos.len() < circle_clear_r {
                    let away = if pos.len() > Fp::from_milli(50) {
                        pos.normalize_or_zero()
                    } else {
                        Vec2::new(Fp::from_int(-attack_sign as i32), Fp::ZERO)
                    };
                    pos = away.scale(circle_clear_r);
                }

                p.pos = pos;
                p.vel = Vec2::ZERO;
                p.z = Fp::ZERO;
                p.vz = Fp::ZERO;
                p.facing_bam = if attack_sign > 0 { 0 } else { 32768 };
                p.action = PlayerActionState::Normal;
                p.run_boost_ticks = 0;
                p.recent_kick_ticks = 0;
                p.recent_kick_kind = 0;
                p.contain_stamina = 100;
                p.contain_cooldown = 0;
                p.skill_chain_count = 0;
                p.skill_chain_decay_ticks = 0;
            }

            let taker = (1..count)
                .rev()
                .find(|&i| !self.state.players[side.index()][i].sent_off)
                .unwrap_or(0);
            self.state.controlled_idx[side.index()] = taker;
        }

        let k_idx = self.state.controlled_idx[kicking_team.index()];
        let k_sign = kicking_team.attack_sign(self.state.second_half_swapped());
        self.state.players[kicking_team.index()][k_idx].pos =
            Vec2::from_milli(-k_sign * 380, 180);
        self.state.ball.owner = Some((kicking_team, k_idx));
        self.set_last_touch(kicking_team, k_idx);
        self.state.manual_switch_lock = [0, 0];
        self.state.phase = MatchPhase::KickOff {
            team: kicking_team,
            wait_ticks: 0,
        };
    }

    fn setup_set_piece_raw(&mut self, kind: RestartKind, team: TeamSide, spot: Vec2, named_taker: Option<usize>) {
        let half_len = self.state.format.half_length();
        let half_wid = self.state.format.half_width();
        let attack_sign = team.attack_sign(self.state.second_half_swapped());
        let profile = RulesProfile::of(&self.state);
        self.state.manual_switch_lock = [0, 0];
        self.state.restart_touch_state = None;
        self.flush_pending_advantage_card();
        // Everyone is walked to his mark: no contact episode survives the stoppage.
        self.state.referee.episodes.clear();
        self.state.referee.gk_control_ticks = 0;
        self.state.cpu_target_charge = [0, 0];
        self.state.input_buffer = [None, None];

        // Pick taker
        let count = self.state.players[team.index()].len();
        let named = named_taker.filter(|&i| {
            matches!(kind, RestartKind::FreeKick | RestartKind::PenaltyKick)
                && i > 0
                && i < count
                && !self.state.players[team.index()][i].sent_off
        });
        // Rush: "the player closest to the ball when it goes out of play will take throw-ins and
        // corner kicks" (EA FC 25 Rush deep dive).
        let rush_corner = kind == RestartKind::CornerKick && profile == RulesProfile::Rush;
        let taker_idx = match kind {
            _ if named.is_some() => named.unwrap_or(1),
            RestartKind::GoalKick => 0,
            RestartKind::PenaltyKick => (1..count)
                .rev()
                .find(|&i| !self.state.players[team.index()][i].sent_off)
                .unwrap_or(0),
            RestartKind::CornerKick if !rush_corner => {
                let mut best = 1.min(count.saturating_sub(1));
                let mut best_pass = -1_i32;
                for (idx, p) in self.state.players[team.index()].iter().enumerate().skip(1) {
                    if p.sent_off {
                        continue;
                    }
                    let sc = (p.attributes.passing as i32)
                        + if p.role == PlayerRole::Midfielder { 8 } else { 0 };
                    if sc > best_pass {
                        best_pass = sc;
                        best = idx;
                    }
                }
                best
            }
            _ => {
                let mut best = 1.min(count.saturating_sub(1));
                let mut best_d = Fp::from_int(9999);
                for (idx, p) in self.state.players[team.index()].iter().enumerate().skip(1) {
                    if p.sent_off {
                        continue;
                    }
                    let d = p.pos.dist(spot);
                    if d < best_d {
                        best_d = d;
                        best = idx;
                    }
                }
                best
            }
        };

        // EA SPORTS FC 25 *5v5 Rush*: all Free Kicks are Indirect (`kind: None` until delivered)!
        if kind == RestartKind::FreeKick && !profile.direct_free_kicks() {
            self.state.restart_touch_state = Some(RestartTouchState {
                kind: None,
                taker_side: team,
                taker_idx,
                indirect: true,
            });
        }

        let taker_fid = self.state.players[team.index()][taker_idx]
            .footballer_id
            .clone();
        let taker_fname = self.state.players[team.index()][taker_idx].name.clone();
        let mut set_piece_team_meta: [Option<(String, String)>; 2] = [None, None];
        set_piece_team_meta[team.index()] = Some((taker_fid.clone(), taker_fname.clone()));
        let taker_meta = (team, taker_fid, taker_fname);
        let init_ball_z = if kind == RestartKind::ThrowIn {
            Fp::from_milli(1_820)
        } else {
            Fp::ZERO
        };
        let init_ball_pos = Vec3::new(spot.x, spot.y, init_ball_z);
        self.state.ball = BallState {
            pos: init_ball_pos,
            prev_pos: init_ball_pos,
            vel: Vec3::ZERO,
            spin_side: Fp::ZERO,
            spin_top: Fp::ZERO,
            owner_ticks: 0,
            owner_ticks_of: None,
            owner: Some((team, taker_idx)),
            gk_hold_ticks: 0,
            dribble_touch_cd: 0,
            last_touch_team: Some(team),
            last_touch_player: Some((team, taker_idx)),
            last_touch_meta: Some(taker_meta),
            last_team_touch_meta: set_piece_team_meta,
            offside_team: None,
            offside_mask: 0,
            deliberate_foot_backpass: None,
            pending_shot_on_target: None,
            kicker_lockout: None,
            possession_grace_ticks: 0,
            shot_launched_tick: 0,
            shot_origin: Vec2::ZERO,
            pass_in_flight: None,
            assist_candidate: None,
        };

        for s in [TeamSide::Home, TeamSide::Away] {
            for p in &mut self.state.players[s.index()] {
                p.vel = Vec2::ZERO;
                p.z = Fp::ZERO;
                p.vz = Fp::ZERO;
                p.action = PlayerActionState::Normal;
                p.recent_kick_ticks = 0;
                p.recent_kick_kind = 0;
                p.skill_chain_count = 0;
                p.skill_chain_decay_ticks = 0;
            }
        }

        // Place taker & initial facing based on restart type!
        let y_sign = if spot.y >= Fp::ZERO { 1_i64 } else { -1_i64 };
        let (taker_pos, init_aim) = match kind {
            RestartKind::ThrowIn => {
                let touch_pos = Vec2::new(
                    spot.x,
                    Fp::from_milli(y_sign * (half_wid.to_milli() + 60)),
                );
                let infield_aim = Vec2::new(
                    Fp::from_milli(attack_sign * 340),
                    Fp::from_milli(-y_sign * 940),
                )
                .normalize_or_zero();
                (touch_pos, infield_aim)
            }
            RestartKind::CornerKick => {
                let arc_pos = spot
                    - Vec2::from_milli(attack_sign * 260, -y_sign * 260);
                let pen_x = Fp::from_milli(
                    attack_sign * (half_len.to_milli() - self.state.format.box_deep(CORNER_AIM_DEPTH_MM)),
                );
                let box_aim = (Vec2::new(pen_x, Fp::ZERO) - spot).normalize_or_zero();
                (arc_pos, box_aim)
            }
            RestartKind::FreeKick => {
                let opp_goal = Vec2::new(Fp::from_milli(attack_sign * half_len.to_milli()), Fp::ZERO);
                let to_goal = (opp_goal - spot).normalize_or_zero();
                (spot - to_goal.scale(Fp::from_milli(340)), to_goal)
            }
            _ => (
                spot - Vec2::from_milli(attack_sign * 320, 0),
                Vec2::new(Fp::from_int(attack_sign as i32), Fp::ZERO),
            ),
        };
        {
            let taker = &mut self.state.players[team.index()][taker_idx];
            taker.pos = taker_pos;
            taker.facing_bam = init_aim.to_bam();
        }
        self.state.controlled_idx[team.index()] = taker_idx;

        let opp = team.opponent();
        let opp_goal_x = Fp::from_milli(attack_sign * half_len.to_milli());
        let opp_goal = Vec2::new(opp_goal_x, Fp::ZERO);

        if kind == RestartKind::PenaltyKick {
            // IFAB Law 14: Defending GK on goal line; ALL other players of BOTH teams outside penalty box,
            // behind the penalty mark, and outside the penalty arc (the format's restart distance,
            // 9.15 m under Law 1; `MatchFormat::restart_distance_mm`)!
            let box_edge_x = opp_goal_x
                - Fp::from_milli(
                    attack_sign * (self.state.format.penalty_box_depth().to_milli() + 650),
                );
            let arc_r = Fp::from_milli(self.state.format.restart_distance_mm() + RESTART_DISTANCE_MARGIN_MM);
            for s in [TeamSide::Home, TeamSide::Away] {
                for (idx, p) in self.state.players[s.index()].iter_mut().enumerate() {
                    if p.sent_off || (s == team && idx == taker_idx) {
                        continue;
                    }
                    if s == opp && idx == 0 {
                        p.pos = opp_goal;
                        p.facing_bam = if attack_sign > 0 { 32768 } else { 0 };
                        continue;
                    }
                    if idx == 0 {
                        let own_gx = -opp_goal_x;
                        p.pos = Vec2::new(own_gx + Fp::from_milli(attack_sign * 2_500), Fp::ZERO);
                        p.facing_bam = if attack_sign > 0 { 0 } else { 32768 };
                        continue;
                    }
                    if attack_sign > 0 {
                        p.pos.x = p.pos.x.min(box_edge_x);
                    } else {
                        p.pos.x = p.pos.x.max(box_edge_x);
                    }
                    let d_spot = p.pos.dist(spot);
                    if d_spot < arc_r {
                        let dy = if p.pos.y.abs() > Fp::from_milli(200) {
                            p.pos.y
                        } else {
                            Fp::from_milli(((idx as i64 % 2) * 2 - 1) * 2_200)
                        };
                        let push = Vec2::new(
                            Fp::from_int(-attack_sign as i32),
                            Fp::from_int(dy.signum_int()),
                        )
                        .normalize_or_zero();
                        p.pos = spot + push.scale(arc_r);
                        if attack_sign > 0 {
                            p.pos.x = p.pos.x.min(box_edge_x);
                        } else {
                            p.pos.x = p.pos.x.max(box_edge_x);
                        }
                    }
                    p.facing_bam = (spot - p.pos).to_bam();
                }
            }
            self.state.controlled_idx[opp.index()] = 0;
        } else if matches!(
            kind,
            RestartKind::ThrowIn | RestartKind::CornerKick | RestartKind::GoalKick
        ) {
            let (att_marks, def_marks) =
                self.compute_set_piece_targets(kind, team, taker_idx, spot);
            for (idx, m_pos, m_face) in att_marks {
                let p = &mut self.state.players[team.index()][idx];
                p.pos = m_pos;
                p.facing_bam = m_face;
            }
            for (idx, m_pos, m_face) in def_marks {
                let p = &mut self.state.players[opp.index()][idx];
                p.pos = m_pos;
                p.facing_bam = m_face;
            }
            // Select nearest outfield defender for opponent side
            let mut best_def = 1.min(self.state.players[opp.index()].len().saturating_sub(1));
            let mut best_d = Fp::from_int(9999);
            for (idx, p) in self.state.players[opp.index()].iter().enumerate().skip(1) {
                if !p.sent_off {
                    let d = p.pos.dist(spot);
                    if d < best_d {
                        best_d = d;
                        best_def = idx;
                    }
                }
            }
            self.state.controlled_idx[opp.index()] = best_def;
        } else {
            // FreeKick: enforce minimum legal distance & form defensive wall!
            let min_dist = Fp::from_milli(self.state.format.restart_distance_mm());
            for (idx, p) in self.state.players[opp.index()].iter_mut().enumerate() {
                if idx == 0 || p.sent_off {
                    continue;
                }
                let d = p.pos.dist(spot);
                if d < min_dist {
                    let push_dir = if d > Fp::from_milli(100) {
                        (p.pos - spot).normalize_or_zero()
                    } else {
                        Vec2::from_milli(attack_sign * 1_000, 0).normalize_or_zero()
                    };
                    p.pos = spot + push_dir.scale(min_dist);
                }
            }

            let wall_assignments = self.compute_free_kick_wall(kind, team, spot);
            for (w_idx, w_pos, w_facing) in wall_assignments {
                let p = &mut self.state.players[opp.index()][w_idx];
                p.pos = w_pos;
                p.facing_bam = w_facing;
                p.vel = Vec2::ZERO;
            }
        }

        self.state.phase = MatchPhase::SetPiece {
            kind,
            team,
            spot,
            taker_idx,
            wait_ticks: 0,
        };
    }

    #[allow(clippy::type_complexity)]
    fn compute_set_piece_targets(
        &self,
        kind: RestartKind,
        taking_team: TeamSide,
        taker_idx: usize,
        spot: Vec2,
    ) -> (Vec<(usize, Vec2, u16)>, Vec<(usize, Vec2, u16)>) {
        let fmt = &self.state.format;
        let half_len = self.state.format.half_length();
        let half_wid = self.state.format.half_width();
        let attack_sign = taking_team.attack_sign(self.state.second_half_swapped());
        let opp = taking_team.opponent();
        let y_sign = if spot.y >= Fp::ZERO { 1_i64 } else { -1_i64 };
        let clamp_in = |pt: Vec2| -> Vec2 {
            pt.clamp_box(
                half_len - Fp::from_milli(1_450),
                half_wid - Fp::from_milli(1_550),
            )
        };

        let mut att_out = Vec::new();
        let mut def_out = Vec::new();

        match kind {
            RestartKind::ThrowIn => {
                // Sort taking outfield teammates by proximity to throw-in spot so nearest teammates check to ball!
                let mut mates: Vec<(i64, usize)> = self.state.players[taking_team.index()]
                    .iter()
                    .enumerate()
                    .skip(1)
                    .filter(|&(i, p)| i != taker_idx && !p.sent_off)
                    .map(|(i, p)| (p.pos.dist(spot).to_milli(), i))
                    .collect();
                mates.sort_by_key(|&(d, i)| (d, i));

                let short_check = clamp_in(Vec2::new(
                    spot.x - Fp::from_milli(attack_sign * 1_650),
                    spot.y - Fp::from_milli(y_sign * 4_600),
                ));
                // Receiver marks scale with the pitch: down the line along it, the infield pocket across.
                let down_line = clamp_in(Vec2::new(
                    spot.x + Fp::from_milli(attack_sign * fmt.along(9_400)),
                    spot.y - Fp::from_milli(y_sign * 3_400),
                ));
                let infield_pocket = clamp_in(Vec2::new(
                    spot.x + Fp::from_milli(attack_sign * 2_200),
                    spot.y - Fp::from_milli(y_sign * fmt.across(13_500)),
                ));
                let triangle = [short_check, down_line, infield_pocket];

                let mut marked_targets = Vec::new();
                for (slot, &(_, m_idx)) in mates.iter().enumerate() {
                    let tgt = if slot < triangle.len() {
                        triangle[slot]
                    } else {
                        let base = world_anchor_for_player(&self.state, taking_team, m_idx, Fp::ZERO);
                        clamp_in(Vec2::new(
                            base.x.lerp(spot.x, Fp::from_milli(420)),
                            base.y,
                        ))
                    };
                    let face_bam = (spot - tgt).to_bam();
                    att_out.push((m_idx, tgt, face_bam));
                    marked_targets.push(tgt);
                }

                // Keep taking GK in own goal area
                let own_goal_x = Fp::from_milli(-attack_sign * half_len.to_milli());
                if !self.state.players[taking_team.index()][0].sent_off {
                    let gk_pos = Vec2::new(
                        own_goal_x + Fp::from_milli(attack_sign * 2_200),
                        Fp::ZERO,
                    );
                    att_out.push((0, gk_pos, if attack_sign > 0 { 0 } else { 32768 }));
                }

                // Defending GK & goal-side markers (`2.0m` goal-side of throw-in receivers, >= `2.8m` from thrower!)
                let def_goal = Vec2::new(Fp::from_milli(attack_sign * half_len.to_milli()), Fp::ZERO);
                if !self.state.players[opp.index()][0].sent_off {
                    let d_gk = Vec2::new(
                        def_goal.x - Fp::from_milli(attack_sign * 1_900),
                        spot.y.mul(Fp::from_milli(120)),
                    );
                    def_out.push((0, d_gk, (spot - d_gk).to_bam()));
                }

                let mut defs: Vec<(i64, usize)> = self.state.players[opp.index()]
                    .iter()
                    .enumerate()
                    .skip(1)
                    .filter(|(_, p)| !p.sent_off)
                    .map(|(i, p)| (p.pos.dist(spot).to_milli(), i))
                    .collect();
                defs.sort_by_key(|&(d, i)| (d, i));

                for (slot, &(_, d_idx)) in defs.iter().enumerate() {
                    let raw_mark = if let Some(&r_tgt) = marked_targets.get(slot) {
                        let to_goal = (def_goal - r_tgt).normalize_or_zero();
                        let cushion = if slot == 0 { 2_250 } else { 1_850 };
                        r_tgt + to_goal.scale(Fp::from_milli(cushion))
                    } else {
                        world_anchor_for_player(&self.state, opp, d_idx, Fp::ZERO)
                    };
                    let mut m_pos = clamp_in(raw_mark);
                    if m_pos.dist(spot) < Fp::from_milli(2_800) {
                        let away = (m_pos - spot).normalize_or_zero();
                        m_pos = clamp_in(spot + away.scale(Fp::from_milli(2_800)));
                    }
                    def_out.push((d_idx, m_pos, (spot - m_pos).to_bam()));
                }
            }
            RestartKind::CornerKick => {
                let opp_goal_x = Fp::from_milli(attack_sign * half_len.to_milli());
                let own_goal_x = -opp_goal_x;
                let opp_goal = Vec2::new(opp_goal_x, Fp::ZERO);

                // Order attacking teammates so Forwards/Midfielders attack prime header spots in the box!
                let mut mates: Vec<usize> = (1..self.state.players[taking_team.index()].len())
                    .rev()
                    .filter(|&i| i != taker_idx && !self.state.players[taking_team.index()][i].sent_off)
                    .collect();
                // Keep highest-tackling defender back as last slot in 11v11
                mates.sort_by_key(|&i| {
                    let p = &self.state.players[taking_team.index()][i];
                    let role_pri = match p.role {
                        PlayerRole::Forward => 0,
                        PlayerRole::Midfielder => 1,
                        PlayerRole::Defender => 2,
                        PlayerRole::Goalkeeper => 3,
                    };
                    (role_pri, -(p.attributes.shooting as i32))
                });

                // One delivery plan for every format, filled in priority order by however many
                // outfielders the side has: box spots (depths in penalty-area depths, `box_deep`;
                // lateral offsets around the goal mouth, which is the same 7.32 m in every format),
                // then the counter-attack cover.
                let box_spots: [Vec2; 7] = [
                    // 0: Central Six-Yard / Penalty Corridor
                    Vec2::new(opp_goal_x - Fp::from_milli(attack_sign * fmt.box_deep(7_400)), Fp::ZERO),
                    // 1: Near-Post Flicker
                    Vec2::new(
                        opp_goal_x - Fp::from_milli(attack_sign * fmt.box_deep(5_200)),
                        Fp::from_milli(y_sign * 2_500),
                    ),
                    // 2: Far-Post Back-Stick Tower
                    Vec2::new(
                        opp_goal_x - Fp::from_milli(attack_sign * fmt.box_deep(6_900)),
                        Fp::from_milli(-y_sign * 3_350),
                    ),
                    // 3: Penalty-Spot Late Runner
                    Vec2::new(
                        opp_goal_x - Fp::from_milli(attack_sign * fmt.box_deep(10_800)),
                        Fp::from_milli(-y_sign * 950),
                    ),
                    // 4: Short-Corner Winger
                    Vec2::new(
                        opp_goal_x - Fp::from_milli(attack_sign * fmt.box_deep(6_800)),
                        Fp::from_milli(y_sign * (half_wid.to_milli() - fmt.across(7_600))),
                    ),
                    // 5 & 6: Edge-of-Box Rebound Shooters
                    Vec2::new(opp_goal_x - Fp::from_milli(attack_sign * fmt.box_deep(18_200)), Fp::from_milli(3_600)),
                    Vec2::new(opp_goal_x - Fp::from_milli(attack_sign * fmt.box_deep(18_200)), Fp::from_milli(-3_600)),
                ];
                // 7 & 8: Stay-Back Counter-Attack Cover Defenders
                let cover_spots: [Vec2; 2] = [
                    Vec2::new(Fp::from_milli(-attack_sign * fmt.along(6_200)), Fp::from_milli(fmt.across(7_600))),
                    Vec2::new(Fp::from_milli(-attack_sign * fmt.along(6_200)), Fp::from_milli(-fmt.across(7_600))),
                ];
                let box_targets: Vec<Vec2> = box_spots.iter().chain(cover_spots.iter()).copied().collect();

                let mut active_box_marks = Vec::new();
                for (slot, &m_idx) in mates.iter().enumerate() {
                    // Four outfielders leave only three receivers. Bring
                    // one short while keeping the central and far-post runs.
                    let target = if self.short_corner_support && slot == 1 { 4 } else { slot };
                    let tgt = clamp_in(
                        box_targets
                            .get(target)
                            .copied()
                            .unwrap_or_else(|| Vec2::new(Fp::ZERO, Fp::ZERO)),
                    );
                    let face = (spot - tgt).lerp(opp_goal - tgt, Fp::from_milli(350)).to_bam();
                    att_out.push((m_idx, tgt, face));
                    active_box_marks.push(tgt);
                }

                if !self.state.players[taking_team.index()][0].sent_off {
                    let gk_pos = Vec2::new(
                        own_goal_x + Fp::from_milli(attack_sign * 3_500),
                        Fp::ZERO,
                    );
                    att_out.push((0, gk_pos, if attack_sign > 0 { 0 } else { 32768 }));
                }

                // Defending GK on 6-yard line + defending outfielders marking goal-side inside the box!
                if !self.state.players[opp.index()][0].sent_off {
                    let d_gk = Vec2::new(
                        opp_goal_x - Fp::from_milli(attack_sign * crate::ai::GK_CORNER_STANCE_DEPTH_MM),
                        Fp::from_milli(y_sign * 360),
                    );
                    def_out.push((0, d_gk, (spot - d_gk).to_bam()));
                }

                // Law 17: opponents at the restart distance from the corner arc.
                let min_corner_dist = Fp::from_milli(fmt.restart_distance_mm() + RESTART_DISTANCE_MARGIN_MM);
                let defs: Vec<usize> = (1..self.state.players[opp.index()].len())
                    .filter(|&i| !self.state.players[opp.index()][i].sent_off)
                    .collect();

                for (slot, &d_idx) in defs.iter().enumerate() {
                    let raw_mark = if slot == 0 {
                        // Near-post zonal guard!
                        Vec2::new(
                            opp_goal_x - Fp::from_milli(attack_sign * 2_250),
                            Fp::from_milli(y_sign * 1_550),
                        )
                    } else if let Some(&att_pt) = active_box_marks.get(slot - 1) {
                        if (att_pt.x - opp_goal_x).abs() <= Fp::from_milli(24_000) {
                            let to_goal = (opp_goal - att_pt).normalize_or_zero();
                            att_pt + to_goal.scale(Fp::from_milli(1_150))
                        } else {
                            // Leave counter-attacking striker near halfway line!
                            Vec2::new(Fp::from_milli(-attack_sign * 2_500), Fp::ZERO)
                        }
                    } else {
                        Vec2::new(
                            opp_goal_x - Fp::from_milli(attack_sign * 8_500),
                            Fp::ZERO,
                        )
                    };
                    let mut m_pos = clamp_in(raw_mark);
                    if m_pos.dist(spot) < min_corner_dist {
                        let away = (m_pos - spot).normalize_or_zero();
                        m_pos = clamp_in(spot + away.scale(min_corner_dist));
                    }
                    def_out.push((d_idx, m_pos, (spot - m_pos).to_bam()));
                }
            }
            RestartKind::GoalKick => {
                let own_goal_x = Fp::from_milli(-attack_sign * half_len.to_milli());
                let box_depth = self.state.format.penalty_box_depth();
                let box_hw = self.state.format.penalty_box_half_width();

                let mates: Vec<usize> = (1..self.state.players[taking_team.index()].len())
                    .filter(|&i| !self.state.players[taking_team.index()][i].sent_off)
                    .collect();
                for (slot, &m_idx) in mates.iter().enumerate() {
                    let tgt = if slot == 0 {
                        clamp_in(Vec2::new(
                            own_goal_x + Fp::from_milli(attack_sign * (box_depth.to_milli() + 1_600)),
                            -box_hw.mul(Fp::from_milli(850)),
                        ))
                    } else if slot == 1 {
                        clamp_in(Vec2::new(
                            own_goal_x + Fp::from_milli(attack_sign * (box_depth.to_milli() + 1_600)),
                            box_hw.mul(Fp::from_milli(850)),
                        ))
                    } else {
                        world_anchor_for_player(&self.state, taking_team, m_idx, Fp::ZERO)
                    };
                    att_out.push((m_idx, tgt, (spot - tgt).to_bam()));
                }

                // Opponents must stay outside the penalty area on a Goal Kick!
                for (idx, p) in self.state.players[opp.index()].iter().enumerate() {
                    if idx == 0 || p.sent_off {
                        continue;
                    }
                    let mut tgt = world_anchor_for_player(&self.state, opp, idx, Fp::ZERO);
                    let min_clear_x = own_goal_x
                        + Fp::from_milli(attack_sign * (box_depth.to_milli() + 2_600));
                    if attack_sign > 0 {
                        tgt.x = tgt.x.max(min_clear_x);
                    } else {
                        tgt.x = tgt.x.min(min_clear_x);
                    }
                    def_out.push((idx, clamp_in(tgt), (spot - tgt).to_bam()));
                }
            }
            _ => {}
        }

        (att_out, def_out)
    }

    fn compute_free_kick_wall(
        &self,
        kind: RestartKind,
        taking_team: TeamSide,
        spot: Vec2,
    ) -> Vec<(usize, Vec2, u16)> {
        if kind != RestartKind::FreeKick {
            return Vec::new();
        }
        let half_len = self.state.format.half_length();
        let half_wid = self.state.format.half_width();
        let attack_sign = taking_team.attack_sign(self.state.second_half_swapped());
        let opp_goal = Vec2::new(Fp::from_milli(attack_sign * half_len.to_milli()), Fp::ZERO);
        let dist_to_goal = spot.dist(opp_goal);
        // A wall goes up within shooting reach of the goal (the same goal and the same strike in
        // every format), at the restart distance.
        let max_wall_range = Fp::from_milli(FREE_KICK_WALL_RANGE_MM);
        if dist_to_goal > max_wall_range || dist_to_goal < Fp::from_milli(5_200) {
            return Vec::new();
        }

        let min_dist = Fp::from_milli(self.state.format.restart_distance_mm());
        let to_goal = (opp_goal - spot).normalize_or_zero();
        let perp = Vec2::new(-to_goal.y, to_goal.x);
        let wall_center = spot + to_goal.scale(min_dist);
        let face_ball_bam = (spot - wall_center).to_bam();

        let opp = taking_team.opponent();
        let mut eligible: Vec<(i64, usize)> = self.state.players[opp.index()]
            .iter()
            .enumerate()
            .skip(1)
            .filter(|(_, p)| !p.sent_off)
            .map(|(i, p)| (p.pos.dist(wall_center).to_milli(), i))
            .collect();
        eligible.sort_by_key(|&(d, i)| (d, i));

        // Three men from a wide angle, four from central, never more than half the outfield (two
        // of Rush's four outfielders; no cap with ten).
        let by_angle = if spot.y.abs() > Fp::from_milli(14_000) { 3 } else { 4 };
        let half_outfield = (self.state.format.outfield_per_side() / 2).max(1) as usize;
        let wall_count = by_angle.min(half_outfield).min(eligible.len());
        if wall_count == 0 {
            return Vec::new();
        }

        let spacing_mm = 580_i64;
        let mut out = Vec::with_capacity(wall_count);
        for (slot, &(_, idx)) in eligible.iter().take(wall_count).enumerate() {
            let offset_mm = (slot as i64) * spacing_mm - ((wall_count as i64 - 1) * spacing_mm) / 2;
            let w_pos = (wall_center + perp.scale(Fp::from_milli(offset_mm)))
                .clamp_box(half_len - Fp::from_milli(600), half_wid - Fp::from_milli(600));
            out.push((idx, w_pos, face_ball_bam));
        }
        out
    }

    fn step_set_piece_movement(
        &mut self,
        kind: RestartKind,
        taking_team: TeamSide,
        taker_idx: usize,
        spot: Vec2,
    ) {
        if kind == RestartKind::PenaltyKick {
            // Hold all non-taker outfielders outside the penalty area & arc until the ball is kicked (IFAB Law 14)!
            return;
        }
        let dt = Fp::from_ratio(1, TICKS_PER_SECOND as i64);
        let opp = taking_team.opponent();

        if matches!(
            kind,
            RestartKind::ThrowIn | RestartKind::CornerKick | RestartKind::GoalKick
        ) {
            let (att_marks, def_marks) =
                self.compute_set_piece_targets(kind, taking_team, taker_idx, spot);
            // Subtle live check-to-ball / box-jostle movement so set pieces feel alive!
            let phase_wave = ((self.state.tick as i64 % 80) - 40).abs() - 20; // -20 .. +20
            let attack_sign = taking_team.attack_sign(self.state.second_half_swapped());
            for (idx, base_tgt, face_bam) in att_marks {
                if idx == taker_idx || self.state.players[taking_team.index()][idx].sent_off {
                    continue;
                }
                let jostle = if idx > 0 && kind == RestartKind::CornerKick {
                    Vec2::from_milli(attack_sign * phase_wave * 18, ((idx as i64 % 2) * 2 - 1) * phase_wave * 12)
                } else if idx > 0 && kind == RestartKind::ThrowIn {
                    let to_spot = (spot - base_tgt).normalize_or_zero();
                    to_spot.scale(Fp::from_milli((20 + phase_wave) * 20))
                } else {
                    Vec2::ZERO
                };
                let goal_pt = base_tgt + jostle;
                let p = &mut self.state.players[taking_team.index()][idx];
                let delta = goal_pt - p.pos;
                if delta.len() > Fp::from_milli(120) {
                    let step = delta.normalize_or_zero().scale(Fp::from_milli(2_200)).scale(dt);
                    p.pos += step.clamp_len(delta.len());
                    p.vel = delta.normalize_or_zero().scale(Fp::from_milli(950));
                } else {
                    p.vel = Vec2::ZERO;
                }
                p.facing_bam = face_bam;
            }
            for (idx, base_tgt, face_bam) in def_marks {
                if self.state.players[opp.index()][idx].sent_off {
                    continue;
                }
                let p = &mut self.state.players[opp.index()][idx];
                let delta = base_tgt - p.pos;
                if delta.len() > Fp::from_milli(120) {
                    let step = delta.normalize_or_zero().scale(Fp::from_milli(2_100)).scale(dt);
                    p.pos += step.clamp_len(delta.len());
                }
                p.vel = Vec2::ZERO;
                p.facing_bam = face_bam;
            }
            return;
        }

        let wall = self.compute_free_kick_wall(kind, taking_team, spot);
        for side in [TeamSide::Home, TeamSide::Away] {
            let count = self.state.players[side.index()].len();
            for idx in 0..count {
                if side == taking_team && idx == taker_idx {
                    continue;
                }
                if idx == 0 || self.state.players[side.index()][idx].sent_off {
                    continue;
                }
                if side == opp {
                    if let Some(&(_, w_pos, w_facing)) = wall.iter().find(|&&(wi, _, _)| wi == idx) {
                        let p = &mut self.state.players[side.index()][idx];
                        p.pos = w_pos;
                        p.facing_bam = w_facing;
                        p.vel = Vec2::ZERO;
                        continue;
                    }
                }
                let anchor = world_anchor_for_player(&self.state, side, idx, Fp::ZERO);
                let p = &mut self.state.players[side.index()][idx];
                let delta = anchor - p.pos;
                if delta.len() > Fp::from_milli(500) {
                    let step = delta.normalize_or_zero().scale(Fp::from_milli(3_500)).scale(dt);
                    p.pos += step;
                }
            }
        }
    }

    fn clamp_set_piece_aim(
        &self,
        kind: RestartKind,
        team: TeamSide,
        spot: Vec2,
        raw_dir: Vec2,
    ) -> Vec2 {
        let attack_sign = team.attack_sign(self.state.second_half_swapped());
        let dir = if raw_dir.len() > Fp::from_milli(100) {
            raw_dir.normalize_or_zero()
        } else {
            Vec2::new(Fp::from_int(attack_sign as i32), Fp::ZERO)
        };
        match kind {
            RestartKind::ThrowIn => {
                // Guarantee Throw-In ALWAYS points >= 17° infield (never straight along or outside touchline!)
                let y_inward_sign = if spot.y >= Fp::ZERO {
                    Fp::NEG_ONE
                } else {
                    Fp::ONE
                };
                let inward_comp = dir.y.mul(y_inward_sign);
                if inward_comp >= Fp::from_milli(300) {
                    dir
                } else {
                    let x_comp = if dir.x.abs() > Fp::from_milli(80) {
                        dir.x
                    } else {
                        Fp::from_milli(attack_sign * 600)
                    };
                    Vec2::new(x_comp, y_inward_sign.mul(Fp::from_milli(340))).normalize_or_zero()
                }
            }
            RestartKind::CornerKick => {
                // Guarantee Corner Kick stays inside end-line & touchline (`inward_x >= 0.08`, `inward_y >= 0.22`)
                let x_inward_sign = Fp::from_int(-attack_sign as i32);
                let y_inward_sign = if spot.y >= Fp::ZERO {
                    Fp::NEG_ONE
                } else {
                    Fp::ONE
                };
                let cx = dir.x.mul(x_inward_sign).max(Fp::from_milli(90));
                let cy = dir.y.mul(y_inward_sign).max(Fp::from_milli(240));
                Vec2::new(x_inward_sign.mul(cx), y_inward_sign.mul(cy)).normalize_or_zero()
            }
            RestartKind::GoalKick => {
                let fwd = dir.x.mul(Fp::from_int(attack_sign as i32)).max(Fp::from_milli(280));
                Vec2::new(Fp::from_int(attack_sign as i32).mul(fwd), dir.y).normalize_or_zero()
            }
            _ => dir,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn execute_set_piece_delivery(
        &mut self,
        kind: RestartKind,
        team: TeamSide,
        taker_idx: usize,
        spot: Vec2,
        chosen_btn: u16,
        charge_ticks: u16,
        finesse: bool,
        aim: Vec2,
    ) {
        let rush_fk = !RulesProfile::of(&self.state).direct_free_kicks();
        let was_indirect = self
            .state
            .restart_touch_state
            .is_some_and(|rt| rt.indirect && rt.taker_side == team);

        match kind {
            RestartKind::ThrowIn => {
                self.execute_throw_in(team, taker_idx, chosen_btn, charge_ticks, aim, spot);
                // Law 11: NO offside from a Throw-In; Law 12: GK cannot handle a teammate's Throw-In!
                self.state.ball.offside_team = None;
                self.state.ball.offside_mask = 0;
                self.state.ball.deliberate_foot_backpass = Some(team);
                self.state.ball.pending_shot_on_target = None;
            }
            RestartKind::CornerKick => {
                self.execute_corner_kick(
                    team,
                    taker_idx,
                    chosen_btn,
                    charge_ticks,
                    finesse,
                    aim,
                    spot,
                );
                // Law 11: NO offside directly from a Corner Kick!
                self.state.ball.offside_team = None;
                self.state.ball.offside_mask = 0;
                self.state.ball.deliberate_foot_backpass = Some(team);
                self.state.players[team.index()][taker_idx].recent_kick_ticks = 12;
                self.state.players[team.index()][taker_idx].recent_kick_kind =
                    if (chosen_btn & (BTN_PASS | BTN_THROUGH)) != 0 { 1 } else { 3 };
            }
            RestartKind::GoalKick => {
                // Step taker onto ball and ensure GK never passes straight into an opponent!
                self.state.players[team.index()][taker_idx].pos =
                    spot - Vec2::from_milli(team.attack_sign(self.state.second_half_swapped()) * 280, 0);
                let (safe_btn, safe_charge, safe_aim) =
                    choose_safe_gk_distribution(&self.state, team);
                let use_aim = if aim.dist(Vec2::new(
                    Fp::from_int(team.attack_sign(self.state.second_half_swapped()) as i32),
                    Fp::ZERO,
                )) < Fp::from_milli(220)
                {
                    safe_aim
                } else {
                    aim
                };
                let use_btn = if chosen_btn == BTN_PASS && safe_btn == BTN_LOB && use_aim == safe_aim {
                    BTN_LOB
                } else {
                    chosen_btn
                };
                let use_charge = charge_ticks.max(safe_charge.min(charge_units_to_ticks(13, use_btn)));
                self.execute_kick(team, taker_idx, use_btn, use_charge, finesse, false, use_aim);
                // IFAB Law 11: NO offside offence directly from a Goal Kick!
                self.state.ball.offside_team = None;
                self.state.ball.offside_mask = 0;
                self.state.ball.deliberate_foot_backpass = None;
                if let Some(ref mut pf) = self.state.ball.pass_in_flight {
                    pf.receiver_was_offside = false;
                }
            }
            _ => {
                // EA SPORTS FC 25 *5v5 Rush*: all 5v5 Free Kicks are Indirect (shooting on a 5v5 FK converts to a pass)!
                let eff_btn = if kind == RestartKind::FreeKick && rush_fk && (chosen_btn & BTN_SHOOT) != 0 {
                    BTN_PASS
                } else {
                    chosen_btn
                };
                self.execute_kick(team, taker_idx, eff_btn, charge_ticks, finesse, false, aim);
            }
        }

        // Track untouched restart for IFAB double-touch & direct-goal / direct-own-goal rules!
        self.state.restart_touch_state = Some(RestartTouchState {
            kind: Some(kind),
            taker_side: team,
            taker_idx,
            indirect: was_indirect
                || kind == RestartKind::ThrowIn
                || (kind == RestartKind::FreeKick && rush_fk),
        });
    }

    fn execute_throw_in(
        &mut self,
        side: TeamSide,
        taker_idx: usize,
        button: u16,
        charge_ticks: u16,
        aim_dir: Vec2,
        spot: Vec2,
    ) {
        let s_idx = side.index();
        let opp_s_idx = side.opponent().index();
        let half_len = self.state.format.half_length();
        let half_wid = self.state.format.half_width();
        let attack_sign = side.attack_sign(self.state.second_half_swapped());
        let y_sign = if spot.y >= Fp::ZERO { 1_i64 } else { -1_i64 };

        let charge_norm = charge_norm_for(button, charge_ticks);
        let aim_norm = self.clamp_set_piece_aim(RestartKind::ThrowIn, side, spot, aim_dir);

        // Step thrower cleanly inside touchline after release so he immediately rejoins open play!
        let step_in_pos = Vec2::new(
            spot.x,
            Fp::from_milli(y_sign * (half_wid.to_milli() - 320)),
        );
        self.state.players[s_idx][taker_idx].pos = step_in_pos;
        self.state.players[s_idx][taker_idx].facing_bam = aim_norm.to_bam();
        self.state.players[s_idx][taker_idx].action = PlayerActionState::Cooldown { ticks_left: 9 };

        let kicker_id = self.state.players[s_idx][taker_idx].footballer_id.clone();
        let kicker_name = self.state.players[s_idx][taker_idx].name.clone();
        self.state.player_stats[s_idx][taker_idx].passes_attempted += 1;

        let is_space_throw = (button & (BTN_THROUGH | BTN_LOB)) != 0;
        // Throw distance per charge: the thrower's arm, the same in every format.
        let pref_dist = Fp::from_milli(4_500) + charge_norm.mul(Fp::from_milli(18_500));

        let mut best_recv: Option<(usize, Vec2)> = None;
        let mut best_score = Fp::from_int(-999_999);
        for (idx, mate) in self.state.players[s_idx].iter().enumerate().skip(1) {
            if idx == taker_idx || mate.sent_off {
                continue;
            }
            let lead = if is_space_throw {
                let space_step = (aim_norm.scale(Fp::from_milli(550))
                    + Vec2::new(Fp::from_int(attack_sign as i32), Fp::ZERO).scale(Fp::from_milli(450)))
                .normalize_or_zero();
                mate.pos
                    + space_step.scale(Fp::from_milli(2_200) + charge_norm.mul(Fp::from_milli(3_400)))
            } else {
                mate.pos + mate.vel.scale(Fp::from_milli(200))
            };
            let to_m = lead - spot;
            let dist = to_m.len();
            if dist < Fp::from_milli(1_800) || dist > Fp::from_milli(26_000) {
                continue;
            }
            let align = to_m.normalize_or_zero().dot(aim_norm);
            if align < Fp::from_milli(260) {
                continue;
            }
            let mut opp_clr = Fp::from_milli(8_000);
            for opp in self.state.players[opp_s_idx].iter().skip(1) {
                if !opp.sent_off {
                    opp_clr = opp_clr.min(opp.pos.dist(lead));
                }
            }
            let sc = align.mul(Fp::from_int(32))
                - (dist - pref_dist).abs().mul(Fp::from_milli(880))
                + opp_clr.min(Fp::from_milli(4_500)).mul(Fp::from_milli(420));
            if sc > best_score {
                best_score = sc;
                best_recv = Some((idx, lead));
            }
        }

        let (receiver_idx, mut target_pos) = best_recv.unwrap_or_else(|| {
            let manual_pt = spot + aim_norm.scale(pref_dist);
            let mut nearest_i = (1..self.state.players[s_idx].len())
                .find(|&i| i != taker_idx && !self.state.players[s_idx][i].sent_off)
                .unwrap_or(taker_idx);
            let mut nearest_d = Fp::from_int(999_999);
            for (i, mate) in self.state.players[s_idx].iter().enumerate().skip(1) {
                if i != taker_idx && !mate.sent_off {
                    let d = mate.pos.dist(manual_pt);
                    if d < nearest_d {
                        nearest_d = d;
                        nearest_i = i;
                    }
                }
            }
            (nearest_i, manual_pt)
        });

        target_pos = target_pos.clamp_box(
            half_len - Fp::from_milli(1_500),
            half_wid - Fp::from_milli(1_850),
        );

        let launch_xy = Vec2::new(
            spot.x,
            Fp::from_milli(y_sign * (half_wid.to_milli() - 360)),
        );
        let launch_z = Fp::from_milli(1_820);
        let delta = target_pos - launch_xy;
        let dist = delta.len().max(Fp::from_milli(2_000));
        let dir = delta.normalize_or_zero();
        self.state.players[s_idx][taker_idx].facing_bam = dir.to_bam();

        let horiz_speed = (Fp::from_milli(8_400)
            + dist.mul(Fp::from_milli(360))
            + charge_norm.mul(Fp::from_milli(2_800)))
        .clamp(Fp::from_milli(9_200), Fp::from_milli(16_800));
        let flight_t = dist.div(horiz_speed);
        let target_z = Fp::from_milli(if is_space_throw { 580 } else { 380 });
        let vz = ((target_z - launch_z).div(flight_t) + Fp::from_milli(4_650).mul(flight_t))
            .clamp(Fp::from_milli(-1_200), Fp::from_milli(5_800));

        self.state.ball.owner = None;
        self.state.ball.gk_hold_ticks = 0;
        self.state.ball.dribble_touch_cd = 0;
        self.state.ball.kicker_lockout = Some((side, taker_idx, 24));
        self.state.ball.pos = Vec3::new(launch_xy.x, launch_xy.y, launch_z);
        self.state.ball.vel = Vec3::new(dir.x.mul(horiz_speed), dir.y.mul(horiz_speed), vz);
        self.state.ball.spin_side = Fp::ZERO;
        self.state.ball.spin_top = Fp::from_milli(-580);
        self.set_last_touch(side, taker_idx);

        if is_space_throw && receiver_idx != 0 && receiver_idx != taker_idx {
            self.state.players[s_idx][receiver_idx].run_boost_ticks = 45;
        }
        self.state.ball.pass_in_flight = Some(PassInFlight {
            team: side,
            passer_idx: taker_idx,
            passer_id: kicker_id.clone(),
            passer_name: kicker_name.clone(),
            intended_receiver_idx: receiver_idx,
            target_pos,
            launched_tick: self.state.tick,
            receiver_was_offside: false,
        });
        if receiver_idx != 0 {
            self.state.controlled_idx[s_idx] = receiver_idx;
        }

        self.emit_event(
            MatchEventType::Pass,
            side,
            Some(kicker_id),
            None,
            format!("{kicker_name} throws in"),
        );
    }

    /// The guide uses the same receiver selection as the kick. Preview
    /// release on the next tick, including the faster charge setting.
    pub fn corner_guide(&self, inputs: &[InputFrame; 2]) -> Option<Vec2> {
        let MatchPhase::SetPiece { kind: RestartKind::CornerKick, team, taker_idx, spot, .. }
            = self.state.phase else { return None };
        let player = &self.state.players[team.index()][taker_idx];
        let (button, ticks, aim) = match player.action {
            PlayerActionState::Charging { button, ticks, aim, .. } =>
                (button, inputs[team.index()].advance_charge(ticks, button), aim),
            _ => (BTN_LOB, 0, Vec2::from_bam(player.facing_bam, Fp::ONE)),
        };
        Some(self.corner_target(team, taker_idx, button, ticks, aim, spot).1)
    }

    fn corner_target(
        &self,
        side: TeamSide,
        taker_idx: usize,
        button: u16,
        charge_ticks: u16,
        aim_dir: Vec2,
        spot: Vec2,
    ) -> (usize, Vec2) {
        let s_idx = side.index();
        let fmt = &self.state.format;
        let half_len = self.state.format.half_length();
        let half_wid = self.state.format.half_width();
        let goal_half_w = self.state.format.goal_half_width();
        let attack_sign = side.attack_sign(self.state.second_half_swapped());
        let opp_goal_x = Fp::from_milli(attack_sign * half_len.to_milli());
        let y_sign = if spot.y >= Fp::ZERO { 1_i64 } else { -1_i64 };

        let charge_norm = charge_norm_for(button, charge_ticks);
        let aim_norm = self.clamp_set_piece_aim(RestartKind::CornerKick, side, spot, aim_dir);

        if (button & (BTN_PASS | BTN_THROUGH)) != 0 {
            let mut best_short_idx = taker_idx;
            let mut best_sc = Fp::from_int(-999_999);
            for (idx, mate) in self.state.players[s_idx].iter().enumerate().skip(1) {
                if idx == taker_idx || mate.sent_off {
                    continue;
                }
                let to_m = mate.pos - spot;
                let dist = to_m.len();
                if dist < Fp::from_milli(1_500) {
                    continue;
                }
                let align = to_m.normalize_or_zero().dot(aim_norm);
                let sc = align.mul(Fp::from_int(26)) - dist.mul(Fp::from_milli(950));
                if sc > best_sc {
                    best_sc = sc;
                    best_short_idx = idx;
                }
            }
            let target_pos = if best_short_idx != taker_idx {
                let mp = self.state.players[s_idx][best_short_idx].pos;
                if (button & BTN_THROUGH) != 0 {
                    (mp + Vec2::from_milli(-attack_sign * 1_600, -y_sign * 1_800)).clamp_box(
                        half_len - Fp::from_milli(1_200),
                        half_wid - Fp::from_milli(1_200),
                    )
                } else {
                    mp
                }
            } else {
                (spot + aim_norm.scale(Fp::from_milli(6_500))).clamp_box(
                    half_len - Fp::from_milli(1_200),
                    half_wid - Fp::from_milli(1_200),
                )
            };
            return (best_short_idx, target_pos);
        }

        // Delivery zone: depth in penalty-area depths, width around the (identical) goal mouth.
        let base_depth_mm = fmt.box_deep(7_800);
        let stick_depth_nudge = (-aim_norm.x.mul(Fp::from_int(attack_sign as i32)) - Fp::from_milli(350))
            .clamp(Fp::from_milli(-450), Fp::from_milli(550))
            .mul(Fp::from_milli(3_600));
        let zone_x = opp_goal_x
            - Fp::from_int(attack_sign as i32)
                .mul(Fp::from_milli(base_depth_mm) + stick_depth_nudge);

        let y_span = goal_half_w.mul(Fp::from_milli(1_350));
        let zone_y = if charge_norm < Fp::from_milli(360) {
            Fp::from_int(y_sign as i32).mul(y_span.mul(Fp::from_milli(780)))
        } else if charge_norm <= Fp::from_milli(720) {
            Fp::from_int(-y_sign as i32).mul(y_span.mul(Fp::from_milli(120)))
        } else {
            Fp::from_int(-y_sign as i32).mul(y_span.mul(Fp::from_milli(880)))
        };
        let ideal_zone = Vec2::new(zone_x, zone_y);

        let mut target_idx = taker_idx;
        let mut best_box_d = Fp::from_int(999_999);
        for (idx, mate) in self.state.players[s_idx].iter().enumerate().skip(1) {
            if idx == taker_idx || mate.sent_off {
                continue;
            }
            if (mate.pos.x - opp_goal_x).abs() > Fp::from_milli(fmt.box_deep(19_000)) {
                continue;
            }
            let d = mate.pos.dist(ideal_zone);
            if d < best_box_d {
                best_box_d = d;
                target_idx = idx;
            }
        }

        let target_pos = if target_idx != taker_idx {
            let mp = self.state.players[s_idx][target_idx].pos;
            ideal_zone.lerp(mp, Fp::from_milli(580))
        } else {
            ideal_zone
        }
        .clamp_box(
            half_len - Fp::from_milli(1_150),
            half_wid - Fp::from_milli(1_500),
        );

        (target_idx, target_pos)
    }

    #[allow(clippy::too_many_arguments)]
    fn execute_corner_kick(
        &mut self,
        side: TeamSide,
        taker_idx: usize,
        button: u16,
        charge_ticks: u16,
        finesse: bool,
        aim_dir: Vec2,
        spot: Vec2,
    ) {
        let s_idx = side.index();
        let attack_sign = side.attack_sign(self.state.second_half_swapped());
        let y_sign = if spot.y >= Fp::ZERO { 1_i64 } else { -1_i64 };
        let opp_goal_x = Fp::from_milli(attack_sign * self.state.format.half_length().to_milli());
        let charge_norm = charge_norm_for(button, charge_ticks);
        let (target_idx, target_pos) =
            self.corner_target(side, taker_idx, button, charge_ticks, aim_dir, spot);
        let kicker_id = self.state.players[s_idx][taker_idx].footballer_id.clone();
        let kicker_name = self.state.players[s_idx][taker_idx].name.clone();
        self.state.players[s_idx][taker_idx].action = PlayerActionState::Cooldown { ticks_left: 9 };
        self.state.player_stats[s_idx][taker_idx].passes_attempted += 1;

        if (button & (BTN_PASS | BTN_THROUGH)) != 0 {
            let delta = target_pos - spot;
            let dist = delta.len().max(Fp::ONE);
            let dir = delta.normalize_or_zero();
            let spd = (Fp::from_milli(9_800)
                + dist.mul(Fp::from_milli(420))
                + charge_norm.mul(Fp::from_milli(4_500)))
            .clamp(Fp::from_milli(10_500), Fp::from_milli(19_500));

            self.state.players[s_idx][taker_idx].facing_bam = dir.to_bam();
            self.state.ball.owner = None;
            self.state.ball.gk_hold_ticks = 0;
            self.state.ball.kicker_lockout = Some((side, taker_idx, 24));
            self.state.ball.pos = Vec3::new(spot.x, spot.y, Fp::ZERO);
            self.state.ball.vel = Vec3::new(dir.x.mul(spd), dir.y.mul(spd), Fp::ZERO);
            self.state.ball.spin_side = Fp::ZERO;
            self.state.ball.spin_top = Fp::from_milli(-520);
            self.set_last_touch(side, taker_idx);
            self.state.ball.pass_in_flight = Some(PassInFlight {
                team: side,
                passer_idx: taker_idx,
                passer_id: kicker_id.clone(),
                passer_name: kicker_name.clone(),
                intended_receiver_idx: target_idx,
                target_pos,
                launched_tick: self.state.tick,
                receiver_was_offside: false,
            });
            if target_idx != 0 && target_idx != taker_idx {
                self.state.controlled_idx[s_idx] = target_idx;
            }
            self.emit_event(
                MatchEventType::Pass,
                side,
                Some(kicker_id),
                None,
                format!("{kicker_name} plays a short corner"),
            );
            return;
        }

        let whip_mag: i64 = if finesse || (button & BTN_SHOOT) != 0 {
            4_400
        } else {
            3_300
        };
        let spin_side = Fp::from_milli(attack_sign * y_sign * whip_mag);
        let spin_top = Fp::from_milli(-1_050);

        let raw_delta = target_pos - spot;
        let dist = raw_delta.len().max(Fp::from_milli(4_000));
        // Corner strike pace: the kicker's leg, the same in every format.
        let horiz_speed = (Fp::from_milli(17_800) + charge_norm.mul(Fp::from_milli(5_600)))
            .clamp(Fp::from_milli(17_800), Fp::from_milli(23_600));
        let flight_t = dist.div(horiz_speed);
        let curve_comp_x = -Fp::from_int(attack_sign as i32)
            .mul(Fp::from_milli(whip_mag / 2))
            .mul(flight_t.mul(flight_t));
        let aimed_pt = Vec2::new(target_pos.x + curve_comp_x, target_pos.y);
        let dir = (aimed_pt - spot).normalize_or_zero();

        let desired_hdr_z = Fp::from_milli(1_860);
        let vz = (desired_hdr_z.div(flight_t) + Fp::from_milli(4_530).mul(flight_t))
            .clamp(Fp::from_milli(3_400), Fp::from_milli(9_400));

        self.state.players[s_idx][taker_idx].facing_bam = dir.to_bam();
        self.state.ball.owner = None;
        self.state.ball.gk_hold_ticks = 0;
        self.state.ball.kicker_lockout = Some((side, taker_idx, 24));
        self.state.ball.pos = Vec3::new(spot.x, spot.y, Fp::from_milli(90));
        self.state.ball.vel = Vec3::new(dir.x.mul(horiz_speed), dir.y.mul(horiz_speed), vz);
        self.state.ball.spin_side = spin_side;
        self.state.ball.spin_top = spin_top;
        self.set_last_touch(side, taker_idx);

        for (idx, mate) in self.state.players[s_idx].iter_mut().enumerate().skip(1) {
            if idx != taker_idx
                && !mate.sent_off
                && (mate.pos.x - opp_goal_x).abs() <= Fp::from_milli(15_000)
            {
                mate.run_boost_ticks = 40;
            }
        }
        self.state.ball.pass_in_flight = Some(PassInFlight {
            team: side,
            passer_idx: taker_idx,
            passer_id: kicker_id.clone(),
            passer_name: kicker_name.clone(),
            intended_receiver_idx: target_idx,
            target_pos,
            launched_tick: self.state.tick,
            receiver_was_offside: false,
        });
        if target_idx != 0 && target_idx != taker_idx {
            self.state.controlled_idx[s_idx] = target_idx;
        }

        self.emit_event(
            MatchEventType::Pass,
            side,
            Some(kicker_id),
            None,
            format!("{kicker_name} whips in the corner"),
        );
    }

    pub fn apply_substitution(&mut self, side: TeamSide, pitch_slot: usize, bench_idx: usize) -> bool {
        let s_idx = side.index();
        if self.state.subs_used[s_idx] >= 5 {
            return false;
        }
        if pitch_slot >= self.state.players[s_idx].len()
            || bench_idx >= self.state.teams[s_idx].substitutes.len()
        {
            return false;
        }
        if self.state.players[s_idx][pitch_slot].sent_off {
            return false;
        }
        let incoming = self.state.teams[s_idx].substitutes[bench_idx].clone();
        let is_gk_slot = pitch_slot == 0;
        if is_gk_slot != (incoming.role == PlayerRole::Goalkeeper) {
            return false;
        }
        if self.state.archived_player_stats[s_idx]
            .iter()
            .any(|st| st.footballer_id == incoming.footballer_id && st.red_cards > 0)
        {
            return false;
        }

        let outgoing_snap = self.state.teams[s_idx].starters[pitch_slot].clone();
        let outgoing_name = self.state.players[s_idx][pitch_slot].name.clone();
        let incoming_id = incoming.footballer_id.clone();
        let incoming_name = incoming.name.clone();

        let outgoing_stats = core::mem::replace(
            &mut self.state.player_stats[s_idx][pitch_slot],
            PlayerMatchStats {
                footballer_id: incoming.footballer_id.clone(),
                name: incoming.name.clone(),
                team: Some(side),
                ..PlayerMatchStats::default()
            },
        );
        if let Some(prev_pos) = self.state.archived_player_stats[s_idx]
            .iter()
            .position(|st| st.footballer_id == incoming.footballer_id)
        {
            self.state.player_stats[s_idx][pitch_slot] =
                self.state.archived_player_stats[s_idx].swap_remove(prev_pos);
        }
        self.state.archived_player_stats[s_idx].push(outgoing_stats);

        self.state.teams[s_idx].starters[pitch_slot] = incoming.clone();
        self.state.teams[s_idx].substitutes[bench_idx] = outgoing_snap;

        let restored_yellows = self.state.player_stats[s_idx][pitch_slot].yellow_cards;
        let p = &mut self.state.players[s_idx][pitch_slot];
        p.footballer_id = incoming.footballer_id;
        p.name = incoming.name;
        p.shirt_number = incoming.shirt_number;
        p.role = incoming.role;
        p.attributes = incoming.attributes;
        p.stamina_permille = 1_000;
        p.contain_stamina = 100;
        p.contain_cooldown = 0;
        p.skill_chain_count = 0;
        p.skill_chain_decay_ticks = 0;
        p.yellow_cards = restored_yellows;

        self.state.subs_used[s_idx] += 1;

        self.emit_event(
            MatchEventType::Substitution,
            side,
            Some(incoming_id),
            None,
            format!("SUB: {incoming_name} ON for {outgoing_name}"),
        );
        true
    }

    /// Dead-ball body step during `GoalScored`: every player's vertical motion (`z`, `vz`,
    /// gravity) and action timers keep running, so nobody stays frozen mid-action through the
    /// celebration. Diving bodies keep their dive's own lateral profile; get-up bodies lie still.
    /// Reset every player's contact word and jostle lock (dead-ball phases; the solver does not run).
    fn clear_contact_state(&mut self) {
        for p in self.state.players.iter_mut().flatten() {
            p.contact = crate::state::ContactInfo::default();
            p.jostle_partner = 0;
            p.jostle_ticks = 0;
            p.contact_stumble_ticks = 0;
            p.contact_stumble_speed_milli = 0;
        }
    }

    fn step_dead_ball_bodies(&mut self) {
        let dt = Fp::from_ratio(1, TICKS_PER_SECOND as i64);
        let half_len = self.state.format.half_length();
        let half_wid = self.state.format.half_width();
        for p in self.state.players.iter_mut().flatten() {
            p.jump_recover_ticks = p.jump_recover_ticks.saturating_sub(1);
            if p.z > Fp::ZERO || p.vz != Fp::ZERO {
                p.z += p.vz.mul(dt);
                p.vz -= Fp::from_milli(9_810).mul(dt);
                if p.z <= Fp::ZERO {
                    p.z = Fp::ZERO;
                    p.vz = Fp::ZERO;
                }
            }
            // No live ball: a gather in progress is abandoned (dead-ball budget).
            if p.gk_recovery.branch == crate::state::GK_BRANCH_GATHER {
                p.gk_recovery.branch = crate::state::GK_BRANCH_DEAD_BALL;
                p.gk_recovery.gather_ticks = 0;
            }
            p.action = match p.action {
                PlayerActionState::Diving { .. } | PlayerActionState::GettingUp { .. } => {
                    step_dive_lifecycle(p);
                    p.action
                }
                PlayerActionState::Tackling { ticks_left } if ticks_left <= 1 => {
                    PlayerActionState::Cooldown { ticks_left: 14 }
                }
                PlayerActionState::Tackling { ticks_left } => PlayerActionState::Tackling {
                    ticks_left: ticks_left - 1,
                },
                PlayerActionState::Sliding { ticks_left, .. } if ticks_left <= 1 => {
                    PlayerActionState::Cooldown { ticks_left: 18 }
                }
                PlayerActionState::Sliding { ticks_left, dir } => PlayerActionState::Sliding {
                    ticks_left: ticks_left - 1,
                    dir,
                },
                PlayerActionState::Stumbled { ticks_left } if ticks_left > 1 => {
                    PlayerActionState::Stumbled {
                        ticks_left: ticks_left - 1,
                    }
                }
                PlayerActionState::Cooldown { ticks_left } if ticks_left > 1 => {
                    PlayerActionState::Cooldown {
                        ticks_left: ticks_left - 1,
                    }
                }
                // Timers run out, and no kicks or skill moves after the whistle.
                PlayerActionState::Stumbled { .. }
                | PlayerActionState::Cooldown { .. }
                | PlayerActionState::Charging { .. } | PlayerActionState::Striking { .. }
                | PlayerActionState::SkillMove { .. }
                | PlayerActionState::Normal => PlayerActionState::Normal,
            };
            match p.action {
                PlayerActionState::Diving {
                    ticks_left,
                    dir,
                    kind,
                    burst_mm_s,
                    ..
                } => {
                    let speed = Fp::from_milli(dive_lateral_speed_mm(
                        p.attributes.goalkeeping as i64,
                        ticks_left,
                        kind,
                        burst_mm_s,
                    ));
                    p.vel = dir.scale(speed);
                    p.pos = (p.pos + p.vel.scale(dt)).clamp_box(half_len, half_wid);
                }
                PlayerActionState::GettingUp { .. } => p.vel = Vec2::ZERO,
                _ => {}
            }
        }
    }

    /// After a save contact (parry, tip, punch) the keeper recovers for `cooldown_ticks`, unless he
    /// made it in a dive: a committed dive is never cancelled by the contact and plays through its
    /// landing and get-up (FIFA "visual only" decoupling of outcome and clip).
    fn gk_post_save_recovery(&mut self, s_idx: usize, cooldown_ticks: u8) {
        let gk = &mut self.state.players[s_idx][0];
        if !gk.action.is_dive_lifecycle() {
            gk.action = PlayerActionState::Cooldown {
                ticks_left: cooldown_ticks,
            };
        }
    }

    /// Lateral sign (`+1` / `-1` along `y`) for a keeper's parry or body deflection: the nearer
    /// touchline for a ball off centre, else the side with more room from opposing outfielders.
    fn gk_parry_lat_sign(&self, side: TeamSide, ball_y: Fp) -> Fp {
        if ball_y.abs() >= Fp::from_milli(650) {
            return if ball_y >= Fp::ZERO { Fp::ONE } else { Fp::NEG_ONE };
        }
        let attack_sign = side.attack_sign(self.state.second_half_swapped());
        let own_goal_x = Fp::from_milli(-attack_sign * self.state.format.half_length().to_milli());
        let mut pos_y_clear = Fp::from_milli(15_000);
        let mut neg_y_clear = Fp::from_milli(15_000);
        let test_x = own_goal_x + Fp::from_milli(attack_sign * 4_500);
        for opp in self.state.players[side.opponent().index()].iter().skip(1) {
            if !opp.sent_off {
                pos_y_clear = pos_y_clear.min(opp.pos.dist(Vec2::new(test_x, Fp::from_milli(5_500))));
                neg_y_clear = neg_y_clear.min(opp.pos.dist(Vec2::new(test_x, Fp::from_milli(-5_500))));
            }
        }
        if pos_y_clear >= neg_y_clear {
            Fp::ONE
        } else {
            Fp::NEG_ONE
        }
    }

    /// Where a deflection from the keeper of `side` ends: `false` if it would go into his goal or
    /// come to rest (or be stopped by the 4 s horizon) inside the central channel
    /// (`GK_CENTRAL_CHANNEL_DEPTH_MM` in front of goal, between the posts); `true` once it leaves
    /// the pitch elsewhere or rests outside the channel. Spin-free free-ball model.
    fn gk_deflection_is_safe(&self, side: TeamSide, from: Vec3, vel: Vec3) -> bool {
        let attack_sign = side.attack_sign(self.state.second_half_swapped());
        let into = Fp::from_int(attack_sign as i32);
        let half_len = self.state.format.half_length();
        let half_wid = self.state.format.half_width();
        let own_goal_x = -into.mul(half_len);
        let goal_hw = self.state.format.goal_half_width();
        let goal_h = self.state.format.goal_height();
        let in_channel = |pos: Vec3| {
            (pos.x - own_goal_x).mul(into) <= Fp::from_milli(GK_CENTRAL_CHANNEL_DEPTH_MM)
                && pos.y.abs() <= goal_hw
        };
        let mut pos = from;
        let mut v = vel;
        let mut spin_side = Fp::ZERO;
        let mut spin_top = Fp::ZERO;
        for _ in 0..240 {
            step_free_ball_kinematics(&mut pos, &mut v, &mut spin_side, &mut spin_top);
            if (pos.x - own_goal_x).mul(into) < Fp::ZERO {
                // Over his own goal line: a goal between the posts under the bar, else a corner.
                return !(pos.y.abs() <= goal_hw && pos.z <= goal_h);
            }
            if pos.y.abs() > half_wid || pos.x.abs() > half_len {
                return true;
            }
            if v.xy().len() < Fp::from_milli(GK_DEFLECTION_REST_MM_S) && pos.z <= Fp::from_milli(150) {
                return !in_channel(pos);
            }
        }
        !in_channel(pos)
    }

    /// Steers a keeper deflection `vel` (from `from`) so it neither goes into the goal nor rests
    /// in the central channel: keep the planned direction if it is safe, else turn it toward the
    /// touchline in steps (same speed), then try the other touchline; the most lateral attempt
    /// is the fallback.
    fn steer_gk_deflection(&self, side: TeamSide, from: Vec3, vel: Vec3) -> Vec3 {
        if self.gk_deflection_is_safe(side, from, vel) {
            return vel;
        }
        let attack_sign = side.attack_sign(self.state.second_half_swapped());
        let into = Fp::from_int(attack_sign as i32);
        let base_speed = vel.xy().len().max(Fp::from_milli(1_000));
        let lat_sign = if vel.y >= Fp::ZERO { Fp::ONE } else { Fp::NEG_ONE };
        // (forward permille, lateral permille) of the planned speed: from 30 degrees off the
        // touchline into the pitch down to straight at it.
        const TURNS: [(i64, i64); 4] = [(500, 866), (342, 940), (174, 985), (0, 1_000)];
        // A soft deflection that cannot clear the channel at its own pace is pushed harder
        // (up to `GK_DEFLECTION_MAX_PUSH_MM_S`).
        const PUSH: [i64; 4] = [1_000, 1_500, 2_200, 3_000];
        let mut last = vel;
        for &push in &PUSH {
            let speed = base_speed
                .mul(Fp::from_milli(push))
                .min(Fp::from_milli(GK_DEFLECTION_MAX_PUSH_MM_S).max(base_speed));
            for sign in [lat_sign, -lat_sign] {
                for &(f, l) in &TURNS {
                    let cand = Vec3::new(
                        into.mul(speed.mul(Fp::from_milli(f))),
                        sign.mul(speed.mul(Fp::from_milli(l))),
                        vel.z,
                    );
                    if self.gk_deflection_is_safe(side, from, cand) {
                        return cand;
                    }
                    if sign == lat_sign {
                        last = cand;
                    }
                }
            }
        }
        last
    }

    /// Grounded torso as a ball collider (report recommendation 5; FIFA 18 TU3, FIFA 21, FIFA 22
    /// TU4): a keeper lying in his get-up (capsule `GK_BODY_HALF_LEN_MM` either side of his centre
    /// along the lying direction, radius `GK_BODY_RADIUS_MM`, up to `GK_BODY_MAX_Z_MM`) blocks a
    /// low ball moving into him. The block loses most of the ball's pace and is steered like a
    /// parry. Returns `true` when it handled the ball this tick.
    fn resolve_grounded_keeper_body(&mut self) -> bool {
        let dt = Fp::from_ratio(1, TICKS_PER_SECOND as i64);
        let ball_xy = self.state.ball.pos.xy();
        let ball_vel = self.state.ball.vel;
        let prev_xy = ball_xy - ball_vel.xy().scale(dt);
        if self.state.ball.pos.z > Fp::from_milli(GK_BODY_MAX_Z_MM) || ball_vel.xy().len() < Fp::from_milli(1_500) {
            return false;
        }
        for side in [TeamSide::Home, TeamSide::Away] {
            let s_idx = side.index();
            let Some(gk) = self.state.players[s_idx].first() else {
                continue;
            };
            let PlayerActionState::GettingUp { dir, .. } = gk.action else {
                continue;
            };
            if gk.sent_off
                || self
                    .state
                    .ball
                    .kicker_lockout
                    .is_some_and(|(ls, li, left)| ls == side && li == 0 && left > 0)
            {
                continue;
            }
            let axis = if dir.len() > Fp::from_milli(100) { dir.normalize_or_zero() } else { Vec2::new(Fp::ZERO, Fp::ONE) };
            let a = gk.pos - axis.scale(Fp::from_milli(GK_BODY_HALF_LEN_MM));
            let b = gk.pos + axis.scale(Fp::from_milli(GK_BODY_HALF_LEN_MM));
            let hit_r = Fp::from_milli(GK_BODY_RADIUS_MM + 110);
            // Sample the ball's path this tick against the torso segment.
            let mut hit: Option<Vec2> = None;
            for k in 0..=4_i64 {
                let pt = prev_xy + (ball_xy - prev_xy).scale(Fp::from_milli(k * 250));
                let (d, t) = point_to_segment_dist_and_t(pt, a, b);
                if d <= hit_r {
                    hit = Some(a + (b - a).scale(t));
                    break;
                }
            }
            let Some(closest) = hit else {
                continue;
            };
            let normal = (ball_xy - closest).normalize_or_zero();
            if normal.dot(ball_vel.xy()) >= Fp::ZERO {
                continue; // already moving away from the body
            }
            let attack_sign = side.attack_sign(self.state.second_half_swapped());
            let vel_toward_own_goal = if attack_sign > 0 { -ball_vel.x } else { ball_vel.x };
            let was_shot_threat = self.state.ball.last_touch_team == Some(side.opponent())
                && vel_toward_own_goal > Fp::from_milli(5_400);
            let out_speed = ball_vel
                .xy()
                .len()
                .mul(Fp::from_milli(GK_BODY_RESTITUTION_PERMILLE))
                .clamp(Fp::from_milli(2_500), Fp::from_milli(11_000));
            let lat = self.gk_parry_lat_sign(side, self.state.ball.pos.y);
            let into = Fp::from_int(attack_sign as i32);
            let planned = Vec3::new(
                into.mul(out_speed.mul(Fp::from_milli(500))),
                lat.mul(out_speed.mul(Fp::from_milli(866))),
                Fp::from_milli(800),
            );
            let from = self.state.ball.pos;
            self.state.ball.vel = self.steer_gk_deflection(side, from, planned);
            self.state.ball.spin_side = Fp::ZERO;
            self.state.ball.spin_top = Fp::ZERO;
            self.state.ball.kicker_lockout = Some((side, 0, 18));
            self.state.ball.shot_launched_tick = 0;
            self.state.ball.pass_in_flight = None;
            self.state.ball.assist_candidate = None;
            self.set_last_touch(side, 0);
            if was_shot_threat {
                self.state.ball.pending_shot_on_target = None;
                self.state.player_stats[s_idx][0].saves += 1;
                let pid = self.state.players[s_idx][0].footballer_id.clone();
                let pname = self.state.players[s_idx][0].name.clone();
                self.emit_event(
                    MatchEventType::Save,
                    side,
                    Some(pid),
                    None,
                    format!("{pname} blocks it with his body on the ground!"),
                );
            }
            return true;
        }
        false
    }

    fn step_celebration_drift(&mut self, scoring_team: TeamSide, scorer_idx: usize) {
        let dt = Fp::from_ratio(1, TICKS_PER_SECOND as i64);
        let half_len = self.state.format.half_length();
        let half_wid = self.state.format.half_width();
        let goal_half_w = self.state.format.goal_half_width();
        let goal_h = self.state.format.goal_height();

        // 1. Celebration choreography (FIFA 11-13 shape): the scorer runs toward the corner flag,
        //    his teammates jog after him, the conceding keeper (once back on his feet) walks to the
        //    ball, the conceding outfielders slow down and walk back toward their half.
        let swapped = self.state.second_half_swapped();
        let scorer_pos = self.state.players[scoring_team.index()]
            .get(scorer_idx)
            .map(|p| p.pos);
        let ball_xy = self.state.ball.pos.xy();
        // Steer `vel` toward `target` at `speed`, stopping within `stop_mm`.
        let walk = |p: &mut PlayerState, target: Vec2, speed_mm: i64, stop_mm: i64| {
            let to = target - p.pos;
            let want = if to.len() > Fp::from_milli(stop_mm) {
                to.normalize_or_zero().scale(Fp::from_milli(speed_mm))
            } else {
                Vec2::ZERO
            };
            p.vel = p.vel.scale(Fp::from_milli(900)) + want.scale(Fp::from_milli(100));
        };
        for side in [TeamSide::Home, TeamSide::Away] {
            let s_idx = side.index();
            let own_half_x = Fp::from_milli(-side.attack_sign(swapped) * half_len.to_milli() / 4);
            let keeper_down = self.state.gk_brain[s_idx].spread_down_until > self.state.tick;
            for (idx, p) in self.state.players[s_idx].iter_mut().enumerate() {
                if p.action.is_dive_lifecycle() {
                    // Moved by its own dive profile in `step_dead_ball_bodies`, never by the drift.
                    continue;
                }
                if idx == 0 && keeper_down {
                    // Beaten in the spread: down until the get-up is over, as after a dive.
                    p.vel = Vec2::ZERO;
                    continue;
                }
                if p.sent_off {
                    p.vel = Vec2::ZERO;
                    continue;
                }
                if side == scoring_team && idx == scorer_idx && idx > 0 {
                    let corner_y = if p.pos.y >= Fp::ZERO {
                        half_wid - Fp::from_milli(2_500)
                    } else {
                        -half_wid + Fp::from_milli(2_500)
                    };
                    let target = Vec2::new(p.pos.x.mul(Fp::from_milli(820)), corner_y);
                    if (target - p.pos).len() > Fp::from_milli(1_500) {
                        let to_corner = (target - p.pos).normalize_or_zero();
                        let celeb_vel = to_corner.scale(Fp::from_milli(4_200));
                        p.vel = p.vel.scale(Fp::from_milli(850)) + celeb_vel.scale(Fp::from_milli(150));
                    } else {
                        p.vel = p.vel.scale(Fp::from_milli(880));
                    }
                } else if side == scoring_team {
                    match scorer_pos {
                        Some(sp) if idx > 0 => walk(p, sp, 3_000, 2_500),
                        _ => p.vel = p.vel.scale(Fp::from_milli(915)),
                    }
                } else if idx == 0 {
                    walk(p, ball_xy, 1_400, 1_200);
                } else {
                    walk(p, Vec2::new(own_half_x, p.pos.y), 1_200, 1_500);
                }
                if p.vel.len() > Fp::from_milli(200) {
                    p.facing_bam = p.vel.to_bam();
                }
                p.pos = (p.pos + p.vel.scale(dt)).clamp_box(half_len, half_wid);
            }
        }

        // 2. Physical 3D Goal-Pocket Net Containment: ball hits back/side/top nylon net, drops under gravity, and rolls!
        let goal_sign = if self.state.ball.pos.x >= Fp::ZERO {
            Fp::ONE
        } else {
            Fp::NEG_ONE
        };
        let net_back_abs_x = half_len + Fp::from_milli(1_680);
        let net_front_abs_x = half_len + Fp::from_milli(80);
        let net_side_y = (goal_half_w - Fp::from_milli(120)).max(Fp::from_milli(600));
        let net_top_z = (goal_h - Fp::from_milli(120)).max(Fp::from_milli(1_200));

        if self.state.ball.pos.z > Fp::ZERO || self.state.ball.vel.z != Fp::ZERO {
            self.state.ball.vel.z -= Fp::from_milli(9_810).mul(dt);
        } else {
            let roll_dec = Fp::from_milli(2_400).mul(dt);
            let v_xy = self.state.ball.vel.xy();
            let spd = v_xy.len();
            if spd <= roll_dec {
                self.state.ball.vel.x = Fp::ZERO;
                self.state.ball.vel.y = Fp::ZERO;
            } else {
                let n_xy = (v_xy - v_xy.normalize_or_zero().scale(roll_dec)).scale(Fp::from_milli(985));
                self.state.ball.vel.x = n_xy.x;
                self.state.ball.vel.y = n_xy.y;
            }
        }

        self.state.ball.pos = self.state.ball.pos + self.state.ball.vel.scale(dt);

        // Back nylon net absorption (`restitution = 0.16`, mesh friction `0.62`)
        if self.state.ball.pos.x.abs() > net_back_abs_x {
            self.state.ball.pos.x = goal_sign.mul(net_back_abs_x);
            if self.state.ball.vel.x.mul(goal_sign) > Fp::ZERO {
                self.state.ball.vel.x = (-self.state.ball.vel.x).mul(Fp::from_milli(160));
                self.state.ball.vel.y = self.state.ball.vel.y.mul(Fp::from_milli(620));
                self.state.ball.vel.z = self.state.ball.vel.z.mul(Fp::from_milli(580));
                self.state.ball.spin_top = self.state.ball.spin_top.mul(Fp::from_milli(350));
                self.state.ball.spin_side = self.state.ball.spin_side.mul(Fp::from_milli(350));
            }
        } else if self.state.ball.pos.x.abs() < net_front_abs_x {
            self.state.ball.pos.x = goal_sign.mul(net_front_abs_x);
            if self.state.ball.vel.x.mul(goal_sign) < Fp::ZERO {
                self.state.ball.vel.x = Fp::ZERO;
            }
        }

        // Side net walls
        if self.state.ball.pos.y.abs() > net_side_y {
            let y_sgn = if self.state.ball.pos.y >= Fp::ZERO {
                Fp::ONE
            } else {
                Fp::NEG_ONE
            };
            self.state.ball.pos.y = y_sgn.mul(net_side_y);
            if self.state.ball.vel.y.mul(y_sgn) > Fp::ZERO {
                self.state.ball.vel.y = (-self.state.ball.vel.y).mul(Fp::from_milli(180));
                self.state.ball.vel.x = self.state.ball.vel.x.mul(Fp::from_milli(680));
            }
        }

        // Roof net ceiling
        if self.state.ball.pos.z > net_top_z {
            self.state.ball.pos.z = net_top_z;
            if self.state.ball.vel.z > Fp::ZERO {
                self.state.ball.vel.z = (-self.state.ball.vel.z).mul(Fp::from_milli(150));
                self.state.ball.vel.x = self.state.ball.vel.x.mul(Fp::from_milli(700));
            }
        }

        // Turf floor inside goal mouth
        if self.state.ball.pos.z < Fp::ZERO {
            self.state.ball.pos.z = Fp::ZERO;
            if self.state.ball.vel.z < Fp::from_milli(-650) {
                self.state.ball.vel.z = (-self.state.ball.vel.z).mul(Fp::from_milli(440));
                self.state.ball.vel.x = self.state.ball.vel.x.mul(Fp::from_milli(820));
                self.state.ball.vel.y = self.state.ball.vel.y.mul(Fp::from_milli(820));
            } else {
                self.state.ball.vel.z = Fp::ZERO;
            }
        }
    }

    fn defensive_switch_utility(&self, side: TeamSide, idx: usize) -> i64 {
        let s_idx = side.index();
        let p = &self.state.players[s_idx][idx];
        let ball_xy = self.state.ball.pos.xy();
        let attack_sign = side.attack_sign(self.state.second_half_swapped());
        let own_goal_x = Fp::from_milli(-attack_sign * self.state.format.half_length().to_milli());
        let to_own_goal = (Vec2::new(own_goal_x, Fp::ZERO) - ball_xy).normalize_or_zero();

        // Against a carried ball the time is a pursuit of the carrier's heading, so the defender
        // in his path outranks the one he has just beaten.
        let intercept_ticks = if self.state.ball.owner.is_some() {
            crate::ai::carried_ball_intercept_ticks(&self.state, p)
        } else {
            best_ball_intercept_for_player(&self.state, side, idx).1
        };
        let dist_ball_mm = p.pos.dist(ball_xy).to_milli();

        let air_land_pen =
            if self.state.ball.owner.is_none() && self.state.ball.pos.z > Fp::from_milli(850) {
                let landing_xy = predict_ball_xy_at_ticks(&self.state, 22);
                (p.pos.dist(landing_xy).to_milli() * 150) / 1_000
            } else {
                0
            };

        let rel_ball = (p.pos - ball_xy).normalize_or_zero();
        let goal_align = rel_ball.dot(to_own_goal);
        let goal_side_bonus = if goal_align > Fp::from_milli(120) {
            if self.state.ball.owner.is_some() {
                2_450
            } else {
                1_650
            }
        } else if dist_ball_mm <= 1_950 {
            // Very close presser right on the ball carrier's shoulder remains a valid switch option
            750
        } else {
            0
        };

        -(intercept_ticks as i64) * 195 - (dist_ball_mm * 75) / 1_000 - air_land_pen + goal_side_bonus
    }

    /// Returns the outfield player index (`1..count`) that a neutral defensive `BTN_SWITCH` will select next,
    /// or `None` when `side` already possesses the ball. Used by both `switch_player` and 3D HUD indicators.
    pub fn best_switch_target(&self, side: TeamSide) -> Option<usize> {
        if self.state.ball.owner.map(|(s, _)| s) == Some(side) {
            return None;
        }
        let s_idx = side.index();
        let current = self.state.controlled_idx[s_idx];
        let mut best_idx: Option<usize> = None;
        let mut best_u = i64::MIN;
        for (idx, p) in self.state.players[s_idx].iter().enumerate() {
            if idx == 0 || idx == current || p.sent_off {
                continue;
            }
            let u = self.defensive_switch_utility(side, idx);
            if u > best_u {
                best_u = u;
                best_idx = Some(idx);
            }
        }
        best_idx
    }

    fn arm_switch_move_assist(&mut self, side: TeamSide, new_idx: usize) {
        let s_idx = side.index();
        let dur = self.state.control_settings[s_idx]
            .auto_switch_move_assist
            .duration_ticks();
        if dur == 0 || new_idx >= self.state.players[s_idx].len() {
            self.state.switch_move_assist_ticks[s_idx] = 0;
            self.state.switch_move_assist_dir[s_idx] = Vec2::ZERO;
            return;
        }
        let vel = self.state.players[s_idx][new_idx].vel;
        if vel.len() > Fp::from_milli(450) {
            self.state.switch_move_assist_ticks[s_idx] = dur;
            self.state.switch_move_assist_dir[s_idx] = vel.normalize_or_zero();
        } else {
            self.state.switch_move_assist_ticks[s_idx] = 0;
            self.state.switch_move_assist_dir[s_idx] = Vec2::ZERO;
        }
    }

    fn switch_player(&mut self, side: TeamSide, aim_dir: Vec2) {
        let s_idx = side.index();
        let current = self.state.controlled_idx[s_idx];
        let cur_pos = self.state.players[s_idx][current].pos;
        let use_directional = aim_dir.len() > Fp::from_milli(300);

        if use_directional {
            let aim_norm = aim_dir.normalize_or_zero();
            let mut best_idx = current;
            let mut best_score = Fp::from_int(-999_999);
            for (idx, p) in self.state.players[s_idx].iter().enumerate() {
                if idx == 0 || idx == current || p.sent_off {
                    continue;
                }
                let rel = p.pos - cur_pos;
                let dist = rel.len().max(Fp::ONE);
                let align = rel.normalize_or_zero().dot(aim_norm);
                if align < Fp::from_milli(160) {
                    continue;
                }
                let score = align.mul(Fp::from_int(22)) - dist.mul(Fp::from_milli(320));
                if score > best_score {
                    best_score = score;
                    best_idx = idx;
                }
            }
            if best_idx != current {
                self.state.controlled_idx[s_idx] = best_idx;
                self.arm_switch_move_assist(side, best_idx);
                return;
            }
        }

        if let Some(next_idx) = self.best_switch_target(side) {
            self.state.controlled_idx[s_idx] = next_idx;
            self.arm_switch_move_assist(side, next_idx);
        }
    }

    /// FIFA 11/12's shipped auto-switching ("Air Balls": "auto switching to occur only with high
    /// balls"). The later in-game wording is the only description with detail: control "can be
    /// switched by the game when the ball is 8 feet in the air or higher. This Auto Switch occurs
    /// once ... An Auto Switch can also occur during a loose ball situation, such as when a
    /// defender gets a touch on a pass." So, for `side` without the ball:
    /// - nobody switches while any player has the ball;
    /// - an air ball switches once, on the tick the free ball climbs through the height;
    /// - a free ball `side` touched last (a deflection, a tackle, a save, a block) is loose;
    /// - a free ball the opponents touched last is theirs while it is a pass on its way or was
    ///   struck hard (a shot, a clearance), and loose once it is neither.
    fn air_or_loose_ball_for(&self, side: TeamSide) -> bool {
        let ball = &self.state.ball;
        if ball.owner.is_some() {
            return false;
        }
        let air = Fp::from_milli(AIR_BALL_SWITCH_HEIGHT_MM);
        if ball.pos.z >= air {
            return ball.prev_pos.z < air;
        }
        match ball.last_touch_team {
            Some(team) if team != side => {
                let speed = ball.vel.xy().len();
                let their_pass_on_its_way = ball.pass_in_flight.as_ref().is_some_and(|pf| {
                    pf.team != side
                        && self.state.tick.saturating_sub(pf.launched_tick) <= THEIR_PASS_MAX_TICKS
                }) && speed > Fp::from_milli(THEIR_PASS_MIN_SPEED_MM_S);
                !their_pass_on_its_way && speed <= Fp::from_milli(STRUCK_BALL_SPEED_MM_S)
            }
            _ => true,
        }
    }

    fn auto_switch_player(&mut self, side: TeamSide, mode: AutoSwitchMode) {
        if mode == AutoSwitchMode::Manual {
            return;
        }
        // Never auto-switch away while our team owns the ball!
        if self.state.ball.owner.map(|(s, _)| s) == Some(side) {
            return;
        }
        // FIFA 11/12 "Air Balls": only an air ball or a loose ball moves control.
        if mode == AutoSwitchMode::AirAndLoose && !self.air_or_loose_ball_for(side) {
            return;
        }

        let s_idx = side.index();
        if self.state.manual_switch_lock[s_idx] > 0 || self.state.switch_cooldown[s_idx] > 0 {
            return;
        }

        let current = self.state.controlled_idx[s_idx];
        // Never yank control away from a player actively charging/holding an attacking input buffer!
        if self.state.input_buffer[s_idx].is_some()
            && current != 0
            && !self.state.players[s_idx][current].sent_off
        {
            return;
        }
        // While our own pass is cleanly in flight toward `intended_receiver_idx`, keep that receiver active!
        if let Some(ref pf) = self.state.ball.pass_in_flight {
            if pf.team == side
                && self.state.tick.saturating_sub(pf.launched_tick) <= 50
                && current != 0
                && !self.state.players[s_idx][current].sent_off
            {
                return;
            }
        }

        // Never interrupt an active standing tackle or sliding lunge mid-animation!
        if current > 0
            && matches!(
                self.state.players[s_idx][current].action,
                PlayerActionState::Tackling { .. } | PlayerActionState::Sliding { .. }
            )
        {
            return;
        }

        let mut best_idx = current;
        let mut best_u = i64::MIN;
        for (idx, p) in self.state.players[s_idx].iter().enumerate().skip(1) {
            if p.sent_off {
                continue;
            }
            let u = self.defensive_switch_utility(side, idx);
            if u > best_u {
                best_u = u;
                best_idx = idx;
            }
        }

        if best_idx == current || best_idx == 0 {
            return;
        }

        let force_switch = current == 0 || self.state.players[s_idx][current].sent_off;
        let cur_u = if force_switch {
            i64::MIN / 2
        } else {
            self.defensive_switch_utility(side, current)
        };

        // ~5.5-tick utility hysteresis so control follows the ball decisively without 1-tick flickering!
        if force_switch || best_u >= cur_u + 1_120 {
            self.state.controlled_idx[s_idx] = best_idx;
            self.state.switch_cooldown[s_idx] = 14;
            self.arm_switch_move_assist(side, best_idx);
        }
    }

    /// True when `side` is in the Attacking control context (`is_attacking_context`) OR is
    /// initiating a valid pre-contact first-time attacking kick buffer on this tick.
    fn side_in_attack_or_buffer(&self, side: TeamSide, inp: InputFrame, prev_btns: u16) -> bool {
        if self.state.is_attacking_context(side) {
            return true;
        }
        if self.state.ball.owner.is_some() || !matches!(self.state.phase, MatchPhase::OpenPlay) {
            return false;
        }
        let s_idx = side.index();
        let c_idx = self.state.controlled_idx[s_idx];
        if c_idx == 0 || c_idx >= self.state.players[s_idx].len() {
            return false;
        }
        let pressed_kick = inp.buttons & CHARGE_MASK;
        let kick_rising = pressed_kick != 0 && (prev_btns & CHARGE_MASK) == 0;
        if !kick_rising {
            return false;
        }
        let p_ctrl = &self.state.players[s_idx][c_idx];
        if p_ctrl.sent_off || !matches!(p_ctrl.action, PlayerActionState::Normal) {
            return false;
        }
        let ball_xy = self.state.ball.pos.xy();
        let dist = p_ctrl.pos.dist(ball_xy);
        if dist > Fp::from_milli(8_500) {
            return false;
        }
        let (_, my_ticks) = best_ball_intercept_for_player(&self.state, side, c_idx);
        let opp_ticks = self.state.fastest_outfield_intercept_ticks(side.opponent());
        let ball_z = self.state.ball.pos.z;
        let aerial_contest = ball_z >= Fp::from_milli(1_150) && dist <= Fp::from_milli(2_400);
        let attack_sign = side.attack_sign(self.state.second_half_swapped());
        let in_attacking_half = p_ctrl.pos.x.mul(Fp::from_int(attack_sign as i32)) > Fp::ZERO;
        let through_first_time = (pressed_kick & BTN_THROUGH) != 0 && my_ticks <= opp_ticks + 4;
        let rebound_shot_first_time = (pressed_kick & BTN_SHOOT) != 0
            && in_attacking_half
            && dist <= Fp::from_milli(3_400)
            && my_ticks <= opp_ticks + 2;
        aerial_contest || through_first_time || rebound_shot_first_time
    }

    /// `BTN_CALL_RUN` (round 4, `docs/attacking-support-and-runs.md`): the teammate the carrier is
    /// facing with the best 1 s look-ahead Control gets a committed run with an end-point beyond
    /// the offside line and the arbiter's hold-and-release (`ai::assign_called_run`), plus the
    /// existing 90-tick burst.
    fn trigger_teammate_run(&mut self, side: TeamSide, aim: Vec2) {
        let s_idx = side.index();
        if let Some(target_idx) = crate::ai::assign_called_run(&self.state, side, aim) {
            // EA FC 27 Limited Distance for Triggered Runs (`90` ticks = `1.5s` burst before returning to FC IQ shape)
            self.state.players[s_idx][target_idx].run_boost_ticks = 90;
        }
    }

    fn step_all_players(&mut self, inputs: &[InputFrame; 2], avoid_frame: &crate::avoidance::Frame) {
        let dt = Fp::from_ratio(1, TICKS_PER_SECOND as i64);
        let stamina_rule = RulesProfile::of(&self.state);
        let half_len = self.state.format.half_length() + Fp::from_milli(1_500);
        let half_wid = self.state.format.half_width() + Fp::from_milli(1_500);
        for side in [TeamSide::Home, TeamSide::Away] {
            let s_idx = side.index();
            let opp_s_idx = side.opponent().index();
            let ctrl_idx = self.state.controlled_idx[s_idx];
            let side_input = inputs[s_idx];
            let prev_btns = self.state.prev_buttons[s_idx];
            let ctrl_cfg = self.state.control_settings[s_idx];
            let side_dual_map = self.state.dual_map_controls[s_idx];
            let side_has_buffer = self.state.input_buffer[s_idx].is_some();
            let side_is_cpu = match side {
                TeamSide::Home => self.state.rules.home_controller.is_cpu(),
                TeamSide::Away => self.state.rules.away_controller.is_cpu(),
            };
            let super_cancel_now = !side_is_cpu
                && side_input.pressed(BTN_SPRINT)
                && is_pace_control_pressed(side_input, side_dual_map);
            let us_fastest_ticks = self.state.fastest_outfield_intercept_ticks(side);
            let opp_fastest_ticks = self.state.fastest_outfield_intercept_ticks(side.opponent());
            let side_in_attack_ctx = self.side_in_attack_or_buffer(side, side_input, prev_btns);
            let gk_rush_held = side_input.pressed(BTN_GK_RUSH) && !side_in_attack_ctx;
            let opp_carrier_snapshot = self.state.ball.owner.and_then(|(o_side, o_idx)| {
                if o_side == side.opponent() {
                    let op = &self.state.players[opp_s_idx][o_idx];
                    Some((o_idx, op.pos, op.vel, op.facing_bam))
                } else {
                    None
                }
            });

            let count = self.state.players[s_idx].len();
            for idx in 0..count {
                if self.state.players[s_idx][idx].sent_off {
                    continue;
                }

                if self.state.players[s_idx][idx].run_boost_ticks > 0 {
                    self.state.players[s_idx][idx].run_boost_ticks -= 1;
                }

                let is_gk = idx == 0;
                let is_controlled = idx == ctrl_idx && (!is_gk || self.state.ball.owner == Some((side, 0)));
                let has_ball = self.state.ball.owner == Some((side, idx));

                // Compute movement / dive intent first using immutable state borrow
                let ai_intent = if is_gk {
                    let (gk_intent, gk_brain) =
                        decide_goalkeeper(&self.state, side, gk_rush_held);
                    self.state.gk_brain[s_idx] = gk_brain;
                    Some(gk_intent)
                } else if !is_controlled {
                    Some(compute_outfield_ai_intent(&self.state, side, idx))
                } else {
                    None
                };
                // An AI teammate already engaged on the carrier challenges him in its own third
                // when the opportunity is right (`ai::ai_teammate_challenge`): the same standing
                // tackle as a pressed Tackle button, through the same contact model.
                let ai_challenge = if !is_gk && !is_controlled {
                    crate::ai::ai_teammate_challenge(&self.state, side, idx)
                } else {
                    None
                };

                // Round 4, area T: pressing engagers drain stamina x2.5 while counter-pressing.
                let press_drain_pm = crate::ai::stamina_drain_mult_pm(&self.state, side, idx);
                let my_intercept_ticks = if is_controlled && !is_gk && self.state.ball.owner.is_none() {
                    best_ball_intercept_for_player(&self.state, side, idx).1
                } else {
                    120
                };
                let nearest_opp_to_carrier: Option<Vec2> = if has_ball && !is_gk {
                    let c_pos = self.state.players[s_idx][idx].pos;
                    let mut best_op: Option<Vec2> = None;
                    let mut best_d = Fp::from_milli(2_150);
                    for op in self.state.players[opp_s_idx].iter().skip(1) {
                        if !op.sent_off {
                            let d = op.pos.dist(c_pos);
                            if d < best_d {
                                best_d = d;
                                best_op = Some(op.pos);
                            }
                        }
                    }
                    best_op
                } else {
                    None
                };
                let cpu_mate_dist_along = |aim_v: Vec2, k_pos: Vec2| -> Fp {
                    let aim_n = aim_v.normalize_or_zero();
                    let mut best_d = Fp::from_milli(11_500);
                    let mut best_sc = Fp::from_int(-999_999);
                    for (m_i, mate) in self.state.players[s_idx].iter().enumerate().skip(1) {
                        if m_i == idx || mate.sent_off {
                            continue;
                        }
                        let rel = mate.pos + mate.vel.scale(Fp::from_milli(220)) - k_pos;
                        let d = rel.len();
                        if d < Fp::from_milli(1_500) {
                            continue;
                        }
                        let al = rel.normalize_or_zero().dot(aim_n);
                        if al < Fp::from_milli(450) {
                            continue;
                        }
                        let sc = al.mul(Fp::from_int(30)) - d.mul(Fp::from_milli(180));
                        if sc > best_sc {
                            best_sc = sc;
                            best_d = d;
                        }
                    }
                    best_d
                };

                let current_tick = self.state.tick;
                let side_attack_sign = side.attack_sign(self.state.second_half_swapped());
                let ball_xy_now = self.state.ball.pos.xy();
                let ball_vel_xy_now = self.state.ball.vel.xy();
                let pred_ball_xy = ball_xy_now + ball_vel_xy_now.scale(Fp::from_milli(50));
                let pred_ball_10t = ball_xy_now + ball_vel_xy_now.scale(Fp::from_milli(165));
                let ball_z_now = self.state.ball.pos.z;
                let ball_vz_now = self.state.ball.vel.z;
                let ball_is_loose = self.state.ball.owner.is_none();
                let last_touch_was_me = self.state.ball.last_touch_player == Some((side, idx));
                // Tighten `own_team_receiving` (`+ 2` ticks) so intercepted/contested passes immediately unlock defensive Jockey & Stand Tackle!
                let own_team_receiving = ball_is_loose
                    && ((self
                        .state
                        .ball
                        .pass_in_flight
                        .as_ref()
                        .is_some_and(|pf| pf.team == side)
                        && us_fastest_ticks <= opp_fastest_ticks + 2)
                        || (self.state.ball.last_touch_team == Some(side)
                            && us_fastest_ticks + 2 <= opp_fastest_ticks));
                let my_pass_target: Option<Vec2> = self
                    .state
                    .ball
                    .pass_in_flight
                    .as_ref()
                    .filter(|pf| pf.team == side && pf.intended_receiver_idx == idx && ball_is_loose)
                    .map(|pf| pf.target_pos);
                // Where and how he takes it: the receive rule every receiver uses (`ai::receive_point`).
                let my_receive = (is_controlled && !is_gk && my_pass_target.is_some() && !super_cancel_now)
                    .then(|| crate::ai::receive_point(&self.state, side, idx));
                let is_open_play = matches!(self.state.phase, MatchPhase::OpenPlay);
                let pitch_half_len = self.state.format.half_length();
                let own_box_depth = self.state.format.penalty_box_depth();
                let own_box_hw = self.state.format.penalty_box_half_width();
                let own_goal_x_now = Fp::from_milli(-side_attack_sign * pitch_half_len.to_milli());
                let goal_hw_now = self.state.format.goal_half_width();
                let move_assist_ticks_now = self.state.switch_move_assist_ticks[s_idx];
                let move_assist_dir_now = self.state.switch_move_assist_dir[s_idx];
                let carrier_push_pulled = self.state.push_pull_slow_ticks[s_idx] > 0 && has_ball;
                let mut clear_move_assist = false;
                let mut kick_to_execute: Option<(u16, u16, bool, bool, Vec2)> = None;
                let mut skill_move_triggered: Option<(String, String, u8)> = None;
                let mut knock_on_dir: Option<Vec2> = None;
                let mut heavy_skill_chain_error = false;
                let mut new_buffered: Option<BufferedAction> = None;
                let mut push_pull_victim: Option<(usize, bool)> = None;
                let mut new_cpu_charge: Option<u8> = None;
                let k_pos_snap = self.state.players[s_idx][idx].pos;
                // The virtual user's planned power for the press it is making (read back by
                // `ai::generate_cpu_input` to release the button): stored for either side, so the
                // CPU's virtual user keeps it whether it drives a CPU side or auto-pilots a human
                // one (`ai::suggest_cpu_input` cannot keep memory of its own). A person's own release
                // decides his power; the stored plan is never read for him.
                let init_cpu_pass_dist = if has_ball {
                    let probe_aim = resolve_kick_aim(
                        side_input,
                        true,
                        side_dual_map,
                        Vec2::from_bam(self.state.players[s_idx][idx].facing_bam, Fp::ONE),
                    );
                    cpu_mate_dist_along(probe_aim, k_pos_snap)
                } else {
                    Fp::from_milli(11_000)
                };
                {
                    // Aerial contest: at most ONE best-placed outfield contestant per team may leap for a loose
                    // high ball (human-controlled player preferred while pressing for it); nobody else jumps.
                    let aerial_mate_airborne = aerial_teammate_airborne(&self.state.players[s_idx]);
                    let aerial_plan = if !is_gk
                        && !last_touch_was_me
                        && is_open_play
                        && ball_is_loose
                        && !aerial_mate_airborne
                    {
                        aerial_jump_plan(&self.state, side, idx).and_then(|_| {
                            let prefer = (!side_is_cpu
                                && (side_has_buffer || (side_input.buttons & CHARGE_MASK) != 0))
                                .then_some(ctrl_idx);
                            aerial_team_contestant(&self.state, side, prefer)
                                .filter(|&(pick, _)| pick == idx)
                                .map(|(_, plan)| plan)
                        })
                    } else {
                        None
                    };
                    let p = &mut self.state.players[s_idx][idx];
                    if !p.action.is_dive_lifecycle()
                        && p.gk_recovery != crate::state::GkRecovery::default()
                    {
                        // Back on his feet (or reset by a restart): the live-ball branch ends.
                        p.gk_recovery = crate::state::GkRecovery::default();
                    }
                    let gk_in_own_box = is_gk
                        && (p.pos.x - own_goal_x_now).abs() <= own_box_depth
                        && p.pos.y.abs() <= own_box_hw;

                    // Step vertical jump kinematics (`p.z`, `p.vz`) for authentic forehead headers & GK high claims!
                    p.jump_recover_ticks = p.jump_recover_ticks.saturating_sub(1);
                    if p.z > Fp::ZERO || p.vz != Fp::ZERO {
                        p.z += p.vz.mul(dt);
                        p.vz -= Fp::from_milli(9_810).mul(dt);
                        if p.z <= Fp::ZERO {
                            p.z = Fp::ZERO;
                            p.vz = Fp::ZERO;
                            // Landing recovery: no bunny-hop re-jump for `0.7s`.
                            p.jump_recover_ticks = AERIAL_JUMP_RECOVER_TICKS;
                        }
                    } else if is_open_play
                        && ball_is_loose
                        && p.can_control_ball()
                        && p.jump_recover_ticks == 0
                        && !p.action.is_dive_lifecycle()
                    {
                        let cur_d = p.pos.dist(ball_xy_now);
                        let p_pred_10t = p.pos + p.vel.scale(Fp::from_milli(165));
                        let pred_d = p_pred_10t.dist(pred_ball_10t);
                        if gk_in_own_box
                            && ball_z_now.max(ball_z_now + ball_vz_now.mul(Fp::from_milli(140)))
                                >= Fp::from_milli(1_800)
                            && ball_z_now <= Fp::from_milli(2_950)
                            && (cur_d <= Fp::from_milli(2_350) || pred_d <= Fp::from_milli(1_650))
                        {
                            // GK claims only genuinely high balls (standing glove reach covers `< 1.8m`).
                            let jump_boost = 3_720 + (p.attributes.goalkeeping as i64) * 4;
                            p.vz = Fp::from_milli(jump_boost);
                        } else if let Some(plan) = aerial_plan {
                            // Time the leap so the apex meets the ball (`contact <= apex + 1` tick).
                            if plan.contact_tick <= plan.apex_ticks + 1 {
                                p.vz = plan.takeoff_vz;
                            }
                        }
                    }

                    // Tick down temporary action states
                    match p.action {
                        PlayerActionState::Tackling { ticks_left } => {
                            if ticks_left <= 1 {
                                // EA FC 26 Tackle Spam Prevention: consistent recovery delay on missed tackles
                                p.action = PlayerActionState::Cooldown { ticks_left: 14 };
                            } else {
                                p.action = PlayerActionState::Tackling {
                                    ticks_left: ticks_left - 1,
                                };
                            }
                        }
                        PlayerActionState::Sliding { ticks_left, dir } => {
                            if ticks_left <= 1 {
                                p.action = PlayerActionState::Cooldown { ticks_left: 18 };
                            } else {
                                p.action = PlayerActionState::Sliding {
                                    ticks_left: ticks_left - 1,
                                    dir,
                                };
                            }
                        }
                        PlayerActionState::Diving { .. } | PlayerActionState::GettingUp { .. } => {
                            // Live-ball branch (gather / chained re-dive / scramble / dead-ball
                            // budget) before the lifecycle step, keeper slot only.
                            let step = if is_gk {
                                let ctx = GkBranchCtx {
                                    side,
                                    open_play: is_open_play,
                                    tick: current_tick,
                                    into: side_attack_sign,
                                    own_goal_x: own_goal_x_now,
                                    goal_hw: goal_hw_now,
                                    box_depth: own_box_depth,
                                    box_hw: own_box_hw,
                                };
                                gk_live_ball_branch(p, &mut self.state.ball, &ctx)
                            } else {
                                GkBranchStep::Continue
                            };
                            if step == GkBranchStep::Continue {
                                step_dive_lifecycle(p);
                            }
                        }
                        PlayerActionState::Stumbled { ticks_left } => {
                            if ticks_left <= 1 {
                                p.action = PlayerActionState::Normal;
                            } else {
                                p.action = PlayerActionState::Stumbled {
                                    ticks_left: ticks_left - 1,
                                };
                            }
                        }
                        PlayerActionState::Cooldown { ticks_left } => {
                            if ticks_left <= 1 {
                                p.action = PlayerActionState::Normal;
                            } else {
                                p.action = PlayerActionState::Cooldown {
                                    ticks_left: ticks_left - 1,
                                };
                            }
                        }
                        PlayerActionState::SkillMove {
                            kind,
                            ticks_left,
                            dir,
                        } => {
                            if !has_ball || ticks_left <= 1 {
                                p.action = PlayerActionState::Normal;
                            } else {
                                p.action = PlayerActionState::SkillMove {
                                    kind,
                                    ticks_left: ticks_left - 1,
                                    dir,
                                };
                            }
                        }
                        PlayerActionState::Striking { ticks, finesse, aim, contact_in } => {
                            if !has_ball || !is_controlled || super_cancel_now {
                                p.action = PlayerActionState::Normal;
                            } else {
                                let aim = resolve_kick_aim(side_input, false, side_dual_map, aim);
                                let low = side_input.pressed(BTN_SHOOT) && prev_btns & BTN_SHOOT == 0;
                                if low || contact_in <= 1 {
                                    p.action = PlayerActionState::Cooldown { ticks_left: 6 };
                                    kick_to_execute = Some((BTN_SHOOT, ticks, finesse, low, aim));
                                } else {
                                    p.action = PlayerActionState::Striking {
                                        ticks, finesse, aim, contact_in: contact_in - 1,
                                    };
                                }
                            }
                        }
                        PlayerActionState::Charging {
                            button,
                            ticks,
                            finesse,
                            aim: prev_aim,
                        } => {
                            let fake_shot_cancel = !is_gk
                                && !side_is_cpu
                                && (button & (BTN_SHOOT | BTN_LOB)) != 0
                                && side_input.pressed(BTN_PASS)
                                && (prev_btns & BTN_PASS) == 0;
                            if !has_ball || (is_controlled && super_cancel_now) {
                                p.action = PlayerActionState::Normal;
                                new_cpu_charge = Some(0);
                            } else if is_controlled && fake_shot_cancel {
                                let cut_raw = resolve_kick_aim(
                                    side_input,
                                    false,
                                    side_dual_map,
                                    Vec2::from_bam(p.facing_bam, Fp::ONE),
                                );
                                let cut_dir = if cut_raw.len() > Fp::from_milli(120) {
                                    cut_raw.normalize_or_zero()
                                } else {
                                    Vec2::from_bam(p.facing_bam, Fp::ONE)
                                };
                                p.facing_bam = cut_dir.to_bam();
                                p.skill_chain_count = p.skill_chain_count.saturating_add(1);
                                p.skill_chain_decay_ticks = 180;
                                if p.skill_chain_count > 3 {
                                    // FIFA 21 Chained Skill-Move Error: > 3 chained complex moves causes a heavy loose touch!
                                    p.skill_chain_count = 0;
                                    heavy_skill_chain_error = true;
                                    knock_on_dir = Some(cut_dir);
                                } else {
                                    p.action = PlayerActionState::SkillMove {
                                        kind: 4,
                                        ticks_left: 13,
                                        dir: cut_dir,
                                    };
                                    skill_move_triggered =
                                        Some((p.footballer_id.clone(), p.name.clone(), 4));
                                }
                            } else {
                                // FIFA 22 *Pass Transitions*: requesting a different pass button mid-wind-up branches cleanly into the new pass!
                                let pass_mask = BTN_PASS | BTN_THROUGH | BTN_LOB;
                                let newly_pressed_pass =
                                    (side_input.buttons & pass_mask) & !(prev_btns & pass_mask);
                                let upgraded_chip = button == BTN_LOB
                                    && ticks <= 4
                                    && side_input.pressed(BTN_SHOOT);
                                let eff_button = if upgraded_chip {
                                    BTN_SHOOT | BTN_LOB
                                } else if (button & BTN_SHOOT) == 0 && newly_pressed_pass != 0 {
                                    if (newly_pressed_pass & BTN_LOB) != 0 {
                                        BTN_LOB
                                    } else if (newly_pressed_pass & BTN_THROUGH) != 0 {
                                        BTN_THROUGH
                                    } else {
                                        BTN_PASS
                                    }
                                } else {
                                    button
                                };
                                let primary_btn = if (eff_button & BTN_SHOOT) != 0 {
                                    BTN_SHOOT
                                } else {
                                    eff_button & CHARGE_MASK
                                };
                                let still_held = (side_input.buttons & primary_btn) != 0;
                                let next_button = kick_command(eff_button, side_input);
                                let next_ticks = side_input.advance_charge(ticks, next_button);
                                // FIFA 20/23/FC 26 `Pass Receiver Lock: Late`: aim updates continuously right up to foot contact!
                                let fallback_aim = if prev_aim.len() > Fp::from_milli(120) {
                                    prev_aim
                                } else {
                                    Vec2::from_bam(p.facing_bam, Fp::ONE)
                                };
                                let aim = resolve_kick_aim(
                                    side_input,
                                    side_is_cpu,
                                    side_dual_map,
                                    fallback_aim,
                                );
                                let next_finesse =
                                    finesse || is_finesse_pressed(side_input, side_dual_map);
                                if !still_held || next_ticks >= max_charge_ticks_for(next_button) {
                                    new_cpu_charge = Some(0);
                                    // Only a ground strike from the human Classic controls has a
                                    // second-press window. Passes, chips and full power fire immediately.
                                    let ground_shot = next_button == BTN_SHOOT && side_dual_map
                                        && !side_is_cpu && !side_input.is_virtual_user_frame()
                                        && ball_z_now <= Fp::from_milli(300) && !still_held;
                                    let quick_low = ground_shot && next_ticks <= QUICK_LOW_MAX_TICKS && !next_finesse;
                                    if ground_shot && !quick_low && next_ticks < max_charge_ticks_for(next_button) {
                                        p.action = PlayerActionState::Striking {
                                            ticks: next_ticks, finesse: next_finesse, aim, contact_in: 5,
                                        };
                                    } else {
                                        p.action = PlayerActionState::Cooldown { ticks_left: 6 };
                                        kick_to_execute = Some((next_button, next_ticks, next_finesse, quick_low, aim));
                                    }
                                } else {
                                    p.action = PlayerActionState::Charging {
                                        button: next_button,
                                        ticks: next_ticks,
                                        finesse: next_finesse,
                                        aim,
                                    };
                                }
                            }
                        }
                        PlayerActionState::Normal => {
                            if let Some(intent) = ai_intent {
                                if let Some(dive) = intent.trigger_dive {
                                    // Launch = first push-off force: the body stays on the turf
                                    // until the launch edge (take-off in `step_dive_lifecycle`).
                                    let kind = effective_dive_kind(dive.kind);
                                    p.action = PlayerActionState::Diving {
                                        ticks_left: dive_total_ticks(kind)
                                            .saturating_sub(dive.start_offset)
                                            .max(1),
                                        dir: dive.dir,
                                        kind,
                                        burst_mm_s: dive.burst_mm_s,
                                        takeoff_vz_mm_s: dive.takeoff_vz_mm_s,
                                    };
                                }
                            }
                            if let Some(lunge_dir) = ai_challenge {
                                // The controlled player's standing tackle (`Tackling`, 13 ticks,
                                // facing the ball): same lunge, reach and refereeing.
                                p.facing_bam = lunge_dir.to_bam();
                                p.action = PlayerActionState::Tackling { ticks_left: 13 };
                            }

                            let gk_human_distribute =
                                is_gk && has_ball && (side_input.buttons & CHARGE_MASK) != 0;
                            if (is_controlled || gk_human_distribute)
                                && matches!(p.action, PlayerActionState::Normal)
                            {
                                let pressed_kick = side_input.buttons & CHARGE_MASK;
                                // A keeper on the ball and free to act (Normal: no charge running,
                                // not in a dive, get-up or kick cooldown) takes a held charge
                                // button as a press. It went down while he could not act (he
                                // gathered the ball at his feet in a dive, or it reached him
                                // with the button already held), the keeper's counterpart of the
                                // outfield pre-contact buffer (the FIFA "preload", a press before
                                // the player can play the ball is honoured when he can). An edge
                                // alone left a user or the CPU's virtual user who held pass
                                // through a dive with a keeper who never distributed.
                                let kick_rising = pressed_kick != 0
                                    && ((prev_btns & CHARGE_MASK) == 0 || (is_gk && has_ball));
                                if has_ball {
                                    let skill_rising =
                                        side_input.pressed(BTN_SKILL) && (prev_btns & BTN_SKILL) == 0;
                                    let rstick_vec = side_input.aim_vec();
                                    let rstick_flick = !is_gk
                                        && !side_is_cpu
                                        && !kick_rising
                                        && rstick_vec.len() > Fp::from_milli(RSTICK_FLICK_THRESH_MM);
                                    let rstick_flick_rising =
                                        rstick_flick && !self.state.prev_rstick_active[s_idx];
                                    if kick_rising && !super_cancel_now {
                                        let single_btn = start_kick(side_input);
                                        let init_finesse =
                                            is_finesse_pressed(side_input, side_dual_map);
                                        let init_aim = resolve_kick_aim(
                                            side_input,
                                            side_is_cpu,
                                            side_dual_map,
                                            Vec2::from_bam(p.facing_bam, Fp::ONE),
                                        );
                                        {
                                            let tgt_c = if (single_btn & BTN_SHOOT) != 0 {
                                                let dx_g = (Fp::from_milli(
                                                    side_attack_sign * pitch_half_len.to_milli(),
                                                ) - p.pos.x)
                                                    .abs()
                                                    .to_milli();
                                                let by_dist = if (single_btn & BTN_LOB) != 0 {
                                                    10
                                                } else if init_finesse {
                                                    11
                                                } else if dx_g < 10_000 {
                                                    7
                                                } else if dx_g < 18_500 {
                                                    11
                                                } else {
                                                    14
                                                };
                                                // With an opponent on him the shot is struck quickly,
                                                // a shorter wind-up for less power, as players do;
                                                // a full 11-unit wind-up (0.45 s) under pressure was
                                                // tackled before the ball left his foot
                                                // (`docs/passing-and-shooting.md`).
                                                let pressed = crate::avoidance::nearest_opponent_dist(
                                                    avoid_frame,
                                                    avoid_frame.id(s_idx, idx),
                                                ) < Fp::from_milli(PRESSED_SHOT_RELEASE_MM);
                                                if pressed {
                                                    by_dist.min(PRESSED_SHOT_CHARGE_UNITS)
                                                } else {
                                                    by_dist
                                                }
                                            } else {
                                                crate::ai::desired_pass_charge_ticks(
                                                    init_cpu_pass_dist,
                                                    (single_btn & BTN_LOB) != 0,
                                                )
                                            };
                                            new_cpu_charge = Some(tgt_c);
                                        }
                                        p.action = PlayerActionState::Charging {
                                            button: single_btn,
                                            ticks: 1,
                                            finesse: init_finesse,
                                            aim: init_aim,
                                        };
                                    } else if !is_gk
                                        && rstick_flick_rising
                                        && side_input.pressed(BTN_SPRINT)
                                        && !is_pace_control_pressed(side_input, side_dual_map)
                                    {
                                        let ko_dir = rstick_vec.normalize_or_zero();
                                        p.facing_bam = ko_dir.to_bam();
                                        p.run_boost_ticks = p.run_boost_ticks.max(24);
                                        knock_on_dir = Some(ko_dir);
                                    } else if !is_gk && (skill_rising || rstick_flick_rising) {
                                        let cur_fwd = Vec2::from_bam(p.facing_bam, Fp::ONE);
                                        let burst_dir = if rstick_flick_rising {
                                            rstick_vec.normalize_or_zero()
                                        } else if side_input.move_vec().len() > Fp::from_milli(150) {
                                            side_input.move_vec().normalize_or_zero()
                                        } else {
                                            cur_fwd
                                        };
                                        let rel_dot = burst_dir.dot(cur_fwd);
                                        let kind: u8 = if skill_rising || rel_dot < Fp::from_milli(-350) {
                                            1 // 360° Roulette
                                        } else if rel_dot.abs() < Fp::from_milli(450) {
                                            3 // Ball Roll / Lateral Body Feint
                                        } else {
                                            2 // Explosive Step-Over
                                        };
                                        p.facing_bam = burst_dir.to_bam();
                                        p.skill_chain_count = p.skill_chain_count.saturating_add(1);
                                        p.skill_chain_decay_ticks = 180;
                                        if p.skill_chain_count > 3 {
                                            // FIFA 21 Chained Skill-Move Error: 4th consecutive skill move loses close control!
                                            p.skill_chain_count = 0;
                                            heavy_skill_chain_error = true;
                                            knock_on_dir = Some(burst_dir);
                                        } else {
                                            p.action = PlayerActionState::SkillMove {
                                                kind,
                                                ticks_left: 14,
                                                dir: burst_dir,
                                            };
                                            skill_move_triggered = Some((
                                                p.footballer_id.clone(),
                                                p.name.clone(),
                                                kind,
                                            ));
                                        }
                                    }
                                } else if !is_gk {
                                    // Pre-contact Input Buffering & Live Power-Bar Charge (`250ms` window)
                                    let dist_ball_ctrl = p.pos.dist(ball_xy_now);
                                    let aerial_contest = ball_is_loose
                                        && ball_z_now >= Fp::from_milli(1_150)
                                        && dist_ball_ctrl <= Fp::from_milli(2_400);
                                    let in_attacking_half =
                                        p.pos.x.mul(Fp::from_int(side_attack_sign as i32)) > Fp::ZERO;
                                    let explicit_first_time = aerial_contest
                                        || ((pressed_kick & BTN_THROUGH) != 0
                                            && my_intercept_ticks <= opp_fastest_ticks + 4)
                                        || ((pressed_kick & BTN_SHOOT) != 0
                                            && in_attacking_half
                                            && dist_ball_ctrl <= Fp::from_milli(3_400)
                                            && my_intercept_ticks <= opp_fastest_ticks + 2);
                                    if !super_cancel_now
                                        && !side_has_buffer
                                        && kick_rising
                                        && ball_is_loose
                                        && (own_team_receiving || explicit_first_time)
                                        && dist_ball_ctrl <= Fp::from_milli(8_500)
                                    {
                                        let single_btn = start_kick(side_input);
                                        let init_aim = resolve_kick_aim(
                                            side_input,
                                            side_is_cpu,
                                            side_dual_map,
                                            Vec2::new(Fp::from_int(side_attack_sign as i32), Fp::ZERO),
                                        );
                                        new_buffered = Some(BufferedAction {
                                            button: single_btn,
                                            aim: init_aim,
                                            finesse: is_finesse_pressed(side_input, side_dual_map),
                                            low_driven: false,
                                            charge_ticks: 1,
                                            charging: true,
                                            ttl_ticks: INPUT_BUFFER_TTL_TICKS,
                                        });
                                        if aerial_contest
                                            && p.z == Fp::ZERO
                                            && p.vz == Fp::ZERO
                                            && p.jump_recover_ticks == 0
                                            && !aerial_mate_airborne
                                            && ball_z_now >= Fp::from_milli(AERIAL_MIN_JUMP_BALL_MM)
                                            && dist_ball_ctrl <= Fp::from_milli(1_850)
                                        {
                                            let needed_lift = (ball_z_now - Fp::from_milli(1_600))
                                                .clamp(Fp::from_milli(180), Fp::from_milli(680));
                                            let max_vz = Fp::from_milli(
                                                3_350 + (p.attributes.strength as i64) * 3,
                                            );
                                            p.vz = (Fp::from_milli(19_620).mul(needed_lift))
                                                .sqrt()
                                                .min(max_vz);
                                        }
                                    } else if !own_team_receiving && !side_has_buffer {
                                        let tackle_rising =
                                            side_input.pressed(BTN_TACKLE) && (prev_btns & BTN_TACKLE) == 0;
                                        let slide_rising =
                                            side_input.pressed(BTN_SLIDE) && (prev_btns & BTN_SLIDE) == 0;
                                        let legacy_auto_tackle = ctrl_cfg.defending_mode
                                            == DefendingMode::Legacy
                                            && side_input.pressed(BTN_CONTAIN)
                                            && opp_carrier_snapshot.is_some()
                                            && p.pos.dist(ball_xy_now) <= Fp::from_milli(1_180);
                                        let mv = side_input.move_vec();
                                        let to_pred = pred_ball_xy - p.pos;
                                        let d_pred = to_pred.len();
                                        let to_pred_dir = to_pred.normalize_or_zero();
                                        let stick_active = mv.len() > Fp::from_milli(155);
                                        let mv_norm = mv.normalize_or_zero();
                                        let cur_fwd = Vec2::from_bam(p.facing_bam, Fp::ONE);

                                        if slide_rising {
                                            let in_assist_cone = d_pred <= Fp::from_milli(3_750)
                                                && d_pred > Fp::from_milli(60)
                                                && if stick_active {
                                                    mv_norm.dot(to_pred_dir) >= Fp::from_milli(-120)
                                                } else {
                                                    cur_fwd.dot(to_pred_dir) >= Fp::from_milli(-260)
                                                };
                                            let dir = if in_assist_cone {
                                                if stick_active {
                                                    (to_pred_dir.scale(Fp::from_milli(820))
                                                        + mv_norm.scale(Fp::from_milli(180)))
                                                    .normalize_or_zero()
                                                } else {
                                                    to_pred_dir
                                                }
                                            } else if stick_active {
                                                mv_norm
                                            } else {
                                                cur_fwd
                                            };
                                            p.facing_bam = dir.to_bam();
                                            p.action = PlayerActionState::Sliding {
                                                ticks_left: 20,
                                                dir,
                                            };
                                        } else if tackle_rising || legacy_auto_tackle {
                                            let mut did_push_pull = false;
                                            if tackle_rising {
                                                if let Some((o_idx, o_pos, o_vel, _)) = opp_carrier_snapshot {
                                                    let d_carrier = p.pos.dist(o_pos);
                                                    let d_ball_now = p.pos.dist(ball_xy_now);
                                                    let o_spd = o_vel.len();
                                                    if d_carrier <= Fp::from_milli(1_280)
                                                        && d_ball_now > Fp::from_milli(780)
                                                        && o_spd > Fp::from_milli(3_400)
                                                    {
                                                        let o_dir = o_vel.normalize_or_zero();
                                                        let def_to_c = (o_pos - p.pos).normalize_or_zero();
                                                        if def_to_c.dot(o_dir) > Fp::from_milli(350) {
                                                            let from_dead_behind =
                                                                def_to_c.dot(o_dir) > Fp::from_milli(820);
                                                            p.facing_bam = def_to_c.to_bam();
                                                            p.action = PlayerActionState::Tackling { ticks_left: 8 };
                                                            push_pull_victim = Some((o_idx, from_dead_behind));
                                                            did_push_pull = true;
                                                        }
                                                    }
                                                }
                                            }
                                            if !did_push_pull {
                                                let in_assist_cone = d_pred <= Fp::from_milli(2_850)
                                                    && d_pred > Fp::from_milli(60)
                                                    && if stick_active {
                                                        mv_norm.dot(to_pred_dir) >= Fp::from_milli(-120)
                                                    } else {
                                                        cur_fwd.dot(to_pred_dir) >= Fp::from_milli(-260)
                                                    };
                                                let lunge_dir = if in_assist_cone {
                                                    if stick_active && d_pred > Fp::from_milli(1_650) {
                                                        (to_pred_dir.scale(Fp::from_milli(860))
                                                            + mv_norm.scale(Fp::from_milli(140)))
                                                        .normalize_or_zero()
                                                    } else {
                                                        to_pred_dir
                                                    }
                                                } else if stick_active {
                                                    mv_norm
                                                } else {
                                                    cur_fwd
                                                };
                                                p.facing_bam = lunge_dir.to_bam();
                                                p.action = PlayerActionState::Tackling { ticks_left: 13 };
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    let attacking_receive_or_buffer =
                        own_team_receiving || new_buffered.is_some() || side_has_buffer;
                    let (mut move_dir, sprint_throttle, mut jockey, contain_held, pace_control) =
                        if is_controlled {
                            (
                                side_input.move_vec(),
                                side_input.sprint_throttle_permille(ctrl_cfg.analog_sprint),
                                !has_ball && !attacking_receive_or_buffer && side_input.pressed(BTN_JOCKEY),
                                !has_ball && !attacking_receive_or_buffer && side_input.pressed(BTN_CONTAIN),
                                has_ball && is_pace_control_pressed(side_input, side_dual_map),
                            )
                        } else if let Some(intent) = ai_intent {
                            (
                                intent.move_dir,
                                if intent.sprint { 1_000 } else { 0 },
                                intent.jockey,
                                false,
                                false,
                            )
                        } else {
                            (Vec2::ZERO, 0, false, false, false)
                        };
                    let mut eff_sprint_throttle = sprint_throttle;

                    if is_controlled
                        && !has_ball
                        && !is_gk
                        && !contain_held
                        && !super_cancel_now
                        && move_assist_ticks_now > 0
                        && move_assist_dir_now.len() > Fp::from_milli(500)
                    {
                        let dur = ctrl_cfg.auto_switch_move_assist.duration_ticks().max(1);
                        let elapsed = dur.saturating_sub(move_assist_ticks_now);
                        let opposite_override = elapsed >= 5
                            && move_dir.len() > Fp::from_milli(720)
                            && move_dir.normalize_or_zero().dot(move_assist_dir_now)
                                < Fp::from_milli(-250);
                        if opposite_override {
                            clear_move_assist = true;
                        } else {
                            let assist_w_mm =
                                ((move_assist_ticks_now as i64) * 760) / (dur as i64);
                            let assist_w = Fp::from_milli(assist_w_mm.clamp(0, 760));
                            if move_dir.len() <= Fp::from_milli(120) {
                                move_dir = move_assist_dir_now.scale(assist_w.max(Fp::from_milli(480)));
                            } else {
                                move_dir = (move_dir.scale(Fp::ONE - assist_w)
                                    + move_assist_dir_now.scale(assist_w))
                                .clamp_len(Fp::ONE);
                            }
                        }
                    }

                    if is_controlled && contain_held && !has_ball && !is_gk {
                        let own_goal = Vec2::new(own_goal_x_now, Fp::ZERO);
                        let goal_side_dir = (own_goal - pred_ball_xy).normalize_or_zero();
                        match ctrl_cfg.defending_mode {
                            DefendingMode::Legacy => {
                                let press_pt = pred_ball_xy + goal_side_dir.scale(Fp::from_milli(280));
                                let to_press = press_pt - p.pos;
                                let d_press = to_press.len();
                                let press_dir = to_press.normalize_or_zero();
                                move_dir = if move_dir.len() > Fp::from_milli(150) {
                                    (press_dir.scale(Fp::from_milli(780))
                                        + move_dir.scale(Fp::from_milli(220)))
                                    .clamp_len(Fp::ONE)
                                } else {
                                    press_dir
                                };
                                if d_press > Fp::from_milli(1_300) {
                                    eff_sprint_throttle = eff_sprint_throttle.max(920);
                                }
                            }
                            DefendingMode::Tactical => {
                                let shadow_pt =
                                    pred_ball_xy + goal_side_dir.scale(Fp::from_milli(1_550));
                                let to_shadow = shadow_pt - p.pos;
                                let d_shadow = to_shadow.len();
                                let shadow_pull = if d_shadow > Fp::from_milli(220) {
                                    to_shadow
                                        .normalize_or_zero()
                                        .scale(if d_shadow > Fp::from_milli(1_200) {
                                            Fp::ONE
                                        } else {
                                            Fp::from_milli(700)
                                        })
                                } else {
                                    Vec2::ZERO
                                };
                                move_dir = if move_dir.len() > Fp::from_milli(150) {
                                    (shadow_pull.scale(Fp::from_milli(680))
                                        + move_dir.scale(Fp::from_milli(320)))
                                    .clamp_len(Fp::ONE)
                                } else {
                                    shadow_pull
                                };
                                jockey = true;
                                if d_shadow > Fp::from_milli(2_400) {
                                    eff_sprint_throttle = eff_sprint_throttle.max(850);
                                }
                            }
                        }
                    } else if is_controlled && jockey && !has_ball && !is_gk {
                        let d_pred = p.pos.dist(pred_ball_xy);
                        if d_pred <= Fp::from_milli(4_600) && d_pred >= Fp::from_milli(420) {
                            let own_goal = Vec2::new(own_goal_x_now, Fp::ZERO);
                            let contain_pt = pred_ball_xy
                                + (own_goal - pred_ball_xy)
                                    .normalize_or_zero()
                                    .scale(Fp::from_milli(820));
                            let contain_pull = (contain_pt - p.pos).clamp_len(Fp::ONE);
                            if move_dir.len() <= Fp::from_milli(150) {
                                move_dir = contain_pull.scale(Fp::from_milli(680));
                            } else {
                                move_dir = (move_dir.scale(Fp::from_milli(720))
                                    + contain_pull.scale(Fp::from_milli(280)))
                                .clamp_len(Fp::ONE);
                            }
                        }
                    } else if is_controlled && !has_ball && !is_gk && !super_cancel_now {
                        if let Some((recv_pt, how)) = my_receive {
                            // The controlled receiver with an idle stick is moved by the receive
                            // rule (FIFA 10's trapping system "controls how the player moves and
                            // controls the ball"), the same rule the CPU's receiver follows. It
                            // used to steer him to the pass's target point and, inside 4.2 m of the
                            // ball, to a point between the ball and that target: off the line he
                            // had settled on, then back head-on into the ball.
                            let (assist_dir, sprint) = if how == crate::ai::Receive::Contested {
                                ((recv_pt - p.pos).normalize_or_zero(), true)
                            } else {
                                crate::ai::receive_move(p, recv_pt, how)
                            };
                            if move_dir.len() <= Fp::from_milli(155) {
                                move_dir = assist_dir;
                                // Carry a timed run through the handoff. Leave manual steering,
                                // analog sprint and close contested touches to the player.
                                if self.state.stride_passes && sprint && sprint_throttle == 0
                                    && side_input.move_vec().len() <= Fp::from_milli(155)
                                    && matches!(how, crate::ai::Receive::Stride { .. } | crate::ai::Receive::RunOn { .. })
                                    && assist_dir.dot(p.vel) > Fp::ZERO
                                {
                                    eff_sprint_throttle = 1_000;
                                }
                            } else if assist_dir != Vec2::ZERO
                                && move_dir.normalize_or_zero().dot(assist_dir.normalize_or_zero()) > Fp::from_milli(-250)
                            {
                                move_dir = (move_dir.scale(Fp::from_milli(640)) + assist_dir.scale(Fp::from_milli(360)))
                                    .clamp_len(Fp::ONE);
                            }
                            // His facing is left to the turn logic: snapping it to the ball here
                            // while the turn logic rotated it back made a settled receiver twitch
                            // 21 degrees a tick.
                        }
                    }

                    // Stamina: one body, the rule book decides which stamina a sprint spends
                    // (`RulesProfile::long_term_stamina`). Rush: short-term stamina only ("only
                    // short-term stamina will be affected during matches", EA FC 25 Rush Deep
                    // Dive): floor 580, rapid recovery when jogging or walking. Laws: FIFA's
                    // long-term stamina, recovered only at rest.
                    let moving = move_dir.len() > Fp::from_milli(120);
                    let min_stamina = stamina_rule.stamina_floor_pm();
                    let long_term_stamina = stamina_rule.long_term_stamina();
                    if eff_sprint_throttle > 200 && moving && !long_term_stamina {
                        let base_drain = (125_u32.saturating_sub(p.attributes.stamina as u32)).max(25);
                        let drain_mod = ((base_drain as i64 * eff_sprint_throttle) / 1_000 * press_drain_pm / 1_000)
                            .max(8) as u32;
                        if (current_tick * drain_mod) % 420 < drain_mod {
                            p.stamina_permille = (p.stamina_permille - 1).max(min_stamina);
                        }
                    } else if eff_sprint_throttle > 200 && moving {
                        // Long-term stamina (round 4, area T fix). The short-term rate above (one
                        // permille per ~10 sprint ticks) has the fast jog recovery to balance it;
                        // long-term stamina recovers only when standing, so the same rate emptied
                        // outfielders to the 150 floor within ten minutes. The long-term rate is that rate x
                        // STAM11_RATE_PM / 1000, scaled by the stamina left above the 150 floor, so it
                        // decays like FIFA's long-term stamina: outfielders end a 10-minute match near
                        // 890 permille and a High-work-rate midfielder a 90-minute one near 450
                        // (measured; docs/transition-and-defending.md section 9). Rate resolution:
                        // one permille per 42 000 / drain_mod ticks.
                        const STAM11_RATE_PM: i64 = 66;
                        const STAM11_FLOOR: i64 = crate::referee::STAMINA_FLOOR_LONG_TERM_PM as i64;
                        let base_drain = (125_u32.saturating_sub(p.attributes.stamina as u32)).max(25) as i64;
                        let left_pm = ((p.stamina_permille as i64 - STAM11_FLOOR) * 1_000 / (1_000 - STAM11_FLOOR)).max(0);
                        let drain_mod = (base_drain * eff_sprint_throttle / 1_000 * press_drain_pm / 1_000 * 100
                            * STAM11_RATE_PM
                            / 1_000
                            * left_pm
                            / 1_000)
                            .max(1) as u32;
                        if (current_tick.wrapping_mul(drain_mod)) % 42_000 < drain_mod {
                            p.stamina_permille = (p.stamina_permille - 1).max(min_stamina);
                        }
                    } else if !long_term_stamina {
                        if current_tick.is_multiple_of(6) {
                            p.stamina_permille = (p.stamina_permille + 2).min(1_000);
                        }
                    } else if !moving && current_tick.is_multiple_of(12) {
                        p.stamina_permille = (p.stamina_permille + 1).min(1_000);
                    }

                    // One body (docs/body-contact-and-jostling.md): a body protecting the ball
                    // (carrier on protect) or jockeying with an opponent's body in contact
                    // (start-of-tick frame, within the 0.82 m contact distance) gets the FIFA 14
                    // shield brake and, with the ball, the FIFA 13 facing lock, whoever presses
                    // the button (the user's pad or the CPU's virtual user) or decides to jockey.
                    let shield_contact = !is_gk
                        && ((has_ball && pace_control) || (jockey && !has_ball))
                        && crate::avoidance::opponent_in_contact(avoid_frame, avoid_frame.id(s_idx, idx));
                    // Top speed: `5.45 + 0.026 * pace` m/s (x 1.22 / 1.205 at full sprint, 7.9-9.8
                    // m/s; real professionals peak at 8.4-9.7 m/s, Haugen et al. 2013). Fatigue
                    // costs every body the same `0.76 + 0.24 * stamina` (EA FIFA 12: Stamina sets
                    // "fatigue during a game", no exception for the controlled player): about 2.6 %
                    // at an 11v11 10-minute stamina of 0.89 (Mohr et al. 2010: -2.6 % repeated
                    // sprint after a match), 10 % at the 5v5 floor of 0.58 (-10 % after a peak
                    // period, Vigh-Larsen 2025; -11 % in extra time, Mohr 2022).
                    let pace_mm_s = 5_450 + (p.attributes.pace as i64) * 26;
                    let stamina_scale = Fp::from_milli(760 + (p.stamina_permille as i64) * 240 / 1_000);
                    let mut top_speed = Fp::from_milli(pace_mm_s).mul(stamina_scale);
                    let max_sprint_bonus = crate::avoidance::MAX_SPRINT_BONUS_PM;
                    if jockey && !has_ball {
                        if self.state.directed_returns {
                            self.state.jockey_pose[s_idx] |= 1 << idx;
                        }
                        // FIFA 23 *ML-Jockey* + FC 27 Boosted Manual Jockey: speed scales with `Defensive Awareness` (`tackling + positioning`)!
                        let def_aware_base =
                            755 + (p.attributes.tackling as i64 + p.attributes.positioning as i64) / 4;
                        let rj_mult = def_aware_base + (190 * eff_sprint_throttle) / 1_000;
                        // FIFA 14 shield brake: any body jockeying in body contact with an
                        // opponent is braked to SHIELD_CONTACT_BRAKE_MILLI.
                        let rj_mult = if shield_contact {
                            rj_mult.min(crate::avoidance::SHIELD_CONTACT_BRAKE_MILLI)
                        } else {
                            rj_mult.min(1_010)
                        };
                        top_speed = top_speed.mul(Fp::from_milli(rj_mult));
                    } else if pace_control && has_ball {
                        let pc_mult = 740 + (120 * eff_sprint_throttle) / 1_000;
                        // FIFA 14: holding protect in contact is a brake, not a stop.
                        let pc_mult = if shield_contact {
                            pc_mult.min(crate::avoidance::SHIELD_CONTACT_BRAKE_MILLI)
                        } else {
                            pc_mult
                        };
                        top_speed = top_speed.mul(Fp::from_milli(pc_mult));
                    } else if eff_sprint_throttle > 0 {
                        let sprint_mult = 1_000 + (max_sprint_bonus * eff_sprint_throttle) / 1_000;
                        top_speed = top_speed.mul(Fp::from_milli(sprint_mult));
                    }
                    if has_ball {
                        // Running with the ball costs speed: professionals are 8 % (forwards,
                        // wide midfielders) to 12 % (centre-backs) slower over 20 m with the
                        // ball and lose 6 % of top speed (52 professionals, 30 m sprints with
                        // and without the ball, J. Hum. Kinet. 2025), so the carrier keeps
                        // 88-94 % by Dribbling and a defender he has beaten can run him down.
                        let drib_keep = 840 + (p.attributes.dribbling as i64);
                        top_speed = top_speed.mul(Fp::from_milli(drib_keep.min(940)));
                        if p.run_boost_ticks > 0 {
                            top_speed = top_speed.mul(Fp::from_milli(1_065));
                        }
                        if carrier_push_pulled {
                            top_speed = top_speed.mul(Fp::from_milli(840));
                        }
                    }
                    // Contact stumble (every body): slowed, still steering.
                    if p.contact_stumble_ticks > 0 && p.contact_stumble_speed_milli > 0 {
                        top_speed = top_speed.mul(Fp::from_milli(p.contact_stumble_speed_milli as i64));
                    }

                    let heading_vec = Vec2::from_bam(p.facing_bam, Fp::ONE);
                    if moving
                        && !((jockey || contain_held) && !has_ball)
                        && !matches!(p.action, PlayerActionState::SkillMove { .. })
                    {
                        let move_norm = move_dir.normalize_or_zero();
                        let align_milli = move_norm.dot(heading_vec).to_milli();
                        let dir_scale_milli = (865 + (align_milli * 135) / 1_000).clamp(740, 1_000);
                        top_speed = top_speed.mul(Fp::from_milli(dir_scale_milli));
                    }

                    let desired_vel = match p.action {
                        PlayerActionState::Sliding { ticks_left, dir } => {
                            let burst = Fp::from_milli(4_300 + (ticks_left as i64) * 225);
                            dir.scale(burst)
                        }
                        PlayerActionState::Diving {
                            ticks_left,
                            dir,
                            kind,
                            burst_mm_s,
                            ..
                        } => {
                            // EA SEED `arXiv:2510.23216v4`: realistic human GK horizontal dive takeoff (`~4.1–4.7 m/s`, NEVER `9.95 m/s`!)
                            let gk_burst = Fp::from_milli(dive_lateral_speed_mm(
                                p.attributes.goalkeeping as i64,
                                ticks_left,
                                kind,
                                burst_mm_s,
                            ));
                            dir.scale(gk_burst)
                        }
                        PlayerActionState::GettingUp { .. } => Vec2::ZERO,
                        PlayerActionState::Tackling { ticks_left } => {
                            let lunge = Fp::from_milli(1_750 + (ticks_left as i64) * 195);
                            Vec2::from_bam(p.facing_bam, lunge)
                        }
                        PlayerActionState::SkillMove { dir, .. } => {
                            let skill_burst =
                                Fp::from_milli(5_950 + (p.attributes.dribbling as i64) * 22);
                            dir.scale(skill_burst)
                        }
                        PlayerActionState::Charging { .. } | PlayerActionState::Striking { .. } => {
                            let charge_cap = top_speed.mul(Fp::from_milli(900));
                            let raw_charge_vel = if p.vel.len() > Fp::from_milli(1_400) {
                                p.vel
                                    .clamp_len(charge_cap)
                                    .scale(Fp::from_milli(740))
                                    + move_dir.scale(top_speed.mul(Fp::from_milli(160)))
                            } else {
                                move_dir.scale(top_speed.mul(Fp::from_milli(420)))
                            };
                            raw_charge_vel.clamp_len(charge_cap)
                        }
                        PlayerActionState::Stumbled { .. } => p.vel.scale(Fp::from_milli(820)),
                        _ => move_dir.scale(top_speed),
                    };
                    // INTENT layer (not physics): where the desired velocity comes from. A person's
                    // stick is the controlled player's intent (bounded avoidance assist, no AI
                    // filter, input latency unchanged); every other body's intent is the AI's
                    // (full avoidance selection and the AI command filter), and so is the CPU's
                    // virtual user's, whether it drives a CPU side or a human side (a frame tagged
                    // `RESERVED_VIRTUAL_USER_FLAG`: the auto-pilot, "sim to end"). Everything below
                    // the intent (locomotion, fatigue, contact, reach) is one body for all 22.
                    let stick_driven = is_controlled && !side_is_cpu && !side_input.is_virtual_user_frame();
                    let dbg_desired = desired_vel;
                    // Predictive local avoidance on the DESIRED velocity, before any motion limit:
                    // AI outfielders get the full sampled reciprocal selection, human-controlled
                    // players only a bounded lateral adjustment, the ball carrier is never steered.
                    let desired_vel = if !is_gk
                        && !has_ball
                        && matches!(p.action, PlayerActionState::Normal | PlayerActionState::Cooldown { .. })
                    {
                        let a_id = avoid_frame.id(s_idx, idx);
                        if stick_driven {
                            crate::avoidance::human_adjust(avoid_frame, a_id, desired_vel, top_speed)
                        } else {
                            crate::avoidance::select_velocity_mem(
                                avoid_frame,
                                &mut self.state.steer_memory,
                                current_tick,
                                a_id,
                                desired_vel,
                                top_speed,
                            )
                        }
                    } else {
                        desired_vel
                    };
                    let dbg_selected = desired_vel;
                    // Movement model (outfield): second-order steering filter on the velocity COMMAND
                    // of AI/CPU-driven players (the CPU ball carrier with the shorter smoothing
                    // time), so it cannot flip sign tick to tick. Human-controlled players are
                    // never filtered (input latency unchanged). The intended receiver of a pass in
                    // flight is filtered with the short time while the ball is still far, and not
                    // at all within ai::RECEIVER_UNFILTERED_MM of the ball, where he must meet the ball's line
                    // exactly (filtering him there cost 5v5 pass completion).
                    let receiver_close = my_pass_target.is_some()
                        && p.pos.dist(ball_xy_now) < Fp::from_milli(crate::ai::RECEIVER_UNFILTERED_MM);
                    let desired_vel = if !is_gk
                        && !stick_driven
                        && !receiver_close
                        && matches!(p.action, PlayerActionState::Normal)
                    {
                        let mut mems = self.state.ai_memory.borrow_mut();
                        crate::ai::filter_velocity_command(
                            &mut mems[s_idx],
                            count,
                            idx,
                            current_tick,
                            &p.attributes,
                            // Short lag while the avoidance stage is steering (it changed the
                            // command): the dodge must not be delayed into contact.
                            has_ball || my_pass_target.is_some() || dbg_selected != dbg_desired,
                            desired_vel,
                        )
                    } else {
                        desired_vel
                    };
                    // Diagnostics only (never hashed or read back): the side-flip cause split.
                    p.steer_debug = crate::state::SteerDebug {
                        tick: current_tick,
                        desired: dbg_desired,
                        selected: dbg_selected,
                        filtered: desired_vel,
                        pre_contact: Vec2::ZERO,
                    };
                    let vel_before = p.vel;

                    // One locomotion model for every outfield body in free movement, whoever
                    // controls it (avoidance::locomotion_step, docs/body-contact-and-jostling.md
                    // "One body"); the keeper and scripted states (lunges, slides, dives, skill
                    // bursts, falls) keep the plain capped response toward their scripted velocity.
                    let free_move = !is_gk
                        && matches!(
                            p.action,
                            PlayerActionState::Normal
                                | PlayerActionState::Cooldown { .. }
                                | PlayerActionState::Charging { .. } | PlayerActionState::Striking { .. }
                        );
                    p.vel = if free_move {
                        let away_from_facing = !((jockey || contain_held) && !has_ball)
                            && heading_vec.dot(move_dir.normalize_or_zero()) < Fp::from_milli(200);
                        crate::avoidance::locomotion_step(
                            vel_before,
                            desired_vel,
                            &p.attributes,
                            moving,
                            away_from_facing,
                        )
                    } else {
                        let base_accel = crate::avoidance::loco_base_mm_s2(p.attributes.acceleration);
                        let dv = desired_vel - p.vel;
                        let cutting_or_braking = p.vel.len() > Fp::from_milli(900) && dv.dot(p.vel) < Fp::ZERO;
                        let mut accel_rate_mm_s2 = if cutting_or_braking {
                            (base_accel * 124) / 100
                        } else if moving && p.vel.len() < Fp::from_milli(3_200) {
                            (base_accel * 125) / 100
                        } else {
                            base_accel
                        };
                        if !cutting_or_braking
                            && p.vel.len() > Fp::from_milli(1_400)
                            && moving
                            && !((jockey || contain_held) && !has_ball)
                            && heading_vec.dot(move_dir.normalize_or_zero()) < Fp::from_milli(200)
                        {
                            accel_rate_mm_s2 = (accel_rate_mm_s2 * 82) / 100;
                        }
                        let max_dv = Fp::from_milli(accel_rate_mm_s2).mul(dt);
                        if dv.len() <= max_dv {
                            desired_vel
                        } else {
                            p.vel + dv.normalize_or_zero().scale(max_dv)
                        }
                    };
                    // Turn limit at speed (lateral grip): direction changes blend over several
                    // ticks; braking, walking, jogging and the first tick from rest are unaffected.
                    if !is_gk && matches!(p.action, PlayerActionState::Normal) {
                        p.vel = crate::ai::limit_turn_rate(vel_before, p.vel, &p.attributes);
                    }
                    p.steer_debug.pre_contact = p.vel;
                    // The body's own command this tick, the reference the steering-authority
                    // projection bounds contact against (every body: stick or AI intent).
                    p.contact_cmd = crate::state::ContactCmd {
                        tick: current_tick,
                        vel: p.vel,
                    };
                    // Non-penetration contact constraint (bodies already touching cannot be driven
                    // into; tangential sliding stays free) and the steering-authority projection
                    // (contact may slow the body, never turn or reverse it). Scripted lunges,
                    // slides and dives skip it.
                    if matches!(
                        p.action,
                        PlayerActionState::Normal
                            | PlayerActionState::Cooldown { .. }
                            | PlayerActionState::Charging { .. } | PlayerActionState::Striking { .. }
                    ) {
                        let cmd = p.vel;
                        p.vel = crate::avoidance::contact_constrain(avoid_frame, avoid_frame.id(s_idx, idx), p.vel);
                        p.vel = crate::avoidance::contact_project(cmd, p.vel);
                    }
                    // Grounded get-up: the body lies still (no braking slide, no steering).
                    if matches!(p.action, PlayerActionState::GettingUp { .. }) {
                        p.vel = Vec2::ZERO;
                    }

                    p.pos += p.vel.scale(dt);
                    p.pos.x = p.pos.x.clamp(-half_len, half_len);
                    p.pos.y = p.pos.y.clamp(-half_wid, half_wid);

                    // No own-half clamp on the keeper: neither the Laws nor EA's Rush rules confine
                    // him (`docs/referee-and-laws.md`); his AI keeps him near his goal.
                    if is_gk && p.action.is_dive_lifecycle() {
                        // eFootball v6 fix: a keeper carrying the ball has his slide truncated
                        // before the goal line (never carried over it).
                        let inward = Fp::from_int(side_attack_sign as i32);
                        if has_ball && (p.pos.x - own_goal_x_now).mul(inward) < Fp::from_milli(DIVE_BALL_LINE_MARGIN_MM) {
                            p.pos.x = own_goal_x_now + inward.mul(Fp::from_milli(DIVE_BALL_LINE_MARGIN_MM));
                            if p.vel.x.mul(inward) < Fp::ZERO {
                                p.vel.x = Fp::ZERO;
                            }
                        }
                        // FC 25 TU3 fix: a keeper landing against a post is pushed off it.
                        for post_y in [goal_hw_now, -goal_hw_now] {
                            let post = Vec2::new(own_goal_x_now, post_y);
                            let off = p.pos - post;
                            let d = off.len();
                            if d < Fp::from_milli(DIVE_POST_CLEARANCE_MM) {
                                let n = if d > Fp::from_milli(5) {
                                    off.normalize_or_zero()
                                } else {
                                    Vec2::new(inward, Fp::ZERO)
                                };
                                p.pos = post + n.scale(Fp::from_milli(DIVE_POST_CLEARANCE_MM));
                            }
                        }
                    }

                    let shield_away_bam = if has_ball
                        && pace_control
                        && (move_dir.len() <= Fp::from_milli(420) || shield_contact)
                    {
                        nearest_opp_to_carrier.and_then(|opp_p| {
                            let away = p.pos - opp_p;
                            (away.len() > Fp::from_milli(80)).then(|| away.to_bam())
                        })
                    } else {
                        None
                    };
                    let face_target = match p.action {
                        // ScrambleUp gets up facing the ball (FC 26 October update).
                        PlayerActionState::GettingUp { .. }
                            if p.gk_recovery.branch == crate::state::GK_BRANCH_SCRAMBLE
                                && (ball_xy_now - p.pos).len() > Fp::from_milli(100) =>
                        {
                            (ball_xy_now - p.pos).to_bam()
                        }
                        PlayerActionState::Tackling { .. } | PlayerActionState::GettingUp { .. } => {
                            p.facing_bam
                        }
                        PlayerActionState::Sliding { dir, .. } => dir.to_bam(),
                        _ if shield_away_bam.is_some() => shield_away_bam.unwrap_or(p.facing_bam),
                        _ if (jockey || (contain_held && ctrl_cfg.defending_mode == DefendingMode::Tactical))
                            && !has_ball =>
                        {
                            let to_ball = ball_xy_now - p.pos;
                            if to_ball.len() > Fp::from_milli(100) {
                                to_ball.to_bam()
                            } else {
                                p.facing_bam
                            }
                        }
                        _ if move_dir.len() > Fp::from_milli(120) => move_dir.to_bam(),
                        _ if p.vel.len() > Fp::from_milli(300) => p.vel.to_bam(),
                        _ => p.facing_bam,
                    };
                    let spd_mm = p.vel.len().to_milli().clamp(0, 8_500);
                    let pivot_bam: i64 = SCRIPTED_TURN_PIVOT_BAM;
                    let sprint_min_bam: i64 = SCRIPTED_TURN_SPRINT_BAM;
                    let dyn_turn = (pivot_bam - (spd_mm * (pivot_bam - sprint_min_bam)) / 8_500)
                        .clamp(sprint_min_bam, pivot_bam) as u16;
                    p.facing_bam = if free_move {
                        // One facing model for every outfield body (idle deadband, no twitching).
                        crate::ai::limit_facing_turn(p.facing_bam, face_target, p.vel)
                    } else {
                        turn_toward_bam(p.facing_bam, face_target, dyn_turn)
                    };
                }

                if let Some(c_tgt) = new_cpu_charge {
                    self.state.cpu_target_charge[s_idx] = c_tgt;
                }

                if clear_move_assist {
                    self.state.switch_move_assist_ticks[s_idx] = 0;
                    self.state.switch_move_assist_dir[s_idx] = Vec2::ZERO;
                }

                if let Some(ko_dir) = knock_on_dir {
                    let p_pos = self.state.players[s_idx][idx].pos;
                    let p_vel = self.state.players[s_idx][idx].vel;
                    let push_dist = if heavy_skill_chain_error { 980 } else { 780 };
                    let push_spd = if heavy_skill_chain_error { 4_700 } else { 3_800 };
                    let push_xy = p_pos + ko_dir.scale(Fp::from_milli(push_dist));
                    let ko_vel = p_vel.scale(Fp::from_milli(1_120)) + ko_dir.scale(Fp::from_milli(push_spd));
                    self.state.ball.owner = None;
                    self.state.ball.pos.x = push_xy.x;
                    self.state.ball.pos.y = push_xy.y;
                    self.state.ball.vel = Vec3::new(ko_vel.x, ko_vel.y, Fp::ZERO);
                    self.state.ball.spin_top = Fp::from_milli(680);
                    self.state.ball.dribble_touch_cd = 15;
                    self.state.ball.kicker_lockout = Some((
                        side,
                        idx,
                        if heavy_skill_chain_error { 16 } else { 9 },
                    ));
                    self.state.ball.deliberate_foot_backpass = Some(side);
                    self.state.restart_touch_state = None;
                    self.set_last_touch(side, idx);
                    self.snapshot_offside_mask(side, idx);
                    self.state.players[s_idx][idx].action = PlayerActionState::Cooldown {
                        ticks_left: if heavy_skill_chain_error { 14 } else { 6 },
                    };
                }

                if let Some((victim_idx, from_dead_behind)) = push_pull_victim {
                    self.state.push_pull_slow_ticks[opp_s_idx] =
                        self.state.push_pull_slow_ticks[opp_s_idx].max(11);
                    // The referee judges the hold (Law 12 "holds an opponent").
                    if self.state.rules.fouls_enabled && self.judge_holding(side, idx, victim_idx, from_dead_behind) {
                        let pos = self.state.players[opp_s_idx][victim_idx].pos;
                        self.award_foul(FoulCall {
                            offender: (side, idx),
                            victim: (side.opponent(), victim_idx),
                            offence: Offence::Holding,
                            grade: None,
                            pos,
                        });
                        return;
                    }
                }

                if let Some(buf) = new_buffered {
                    self.state.input_buffer[s_idx] = Some(buf);
                }

                if let Some((fid, pname, kind)) = skill_move_triggered {
                    self.state.player_stats[s_idx][idx].skill_moves_completed += 1;
                    let move_label = match kind {
                        1 => "roulette",
                        3 => "ball roll",
                        4 => "fake shot",
                        _ => "step-over",
                    };
                    self.emit_event(
                        MatchEventType::SkillMove,
                        side,
                        Some(fid),
                        None,
                        format!("{pname} executes {move_label}"),
                    );
                }

                if let Some((btn, charge_ticks, finesse, low, aim)) = kick_to_execute {
                    self.execute_kick(side, idx, btn, charge_ticks, finesse, low, aim);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn execute_kick(
        &mut self,
        side: TeamSide,
        kicker_idx: usize,
        button: u16,
        charge_ticks: u16,
        finesse: bool,
        low_driven: bool,
        aim_dir: Vec2,
    ) {
        let s_idx = side.index();
        let ctrl_cfg = self.state.control_settings[s_idx];
        let charge_norm = charge_norm_for(button, charge_ticks);
        let power_shot = button & (BTN_SHOOT | BTN_CALL_RUN) == (BTN_SHOOT | BTN_CALL_RUN);
        let finesse = finesse && !power_shot;
        let lofted_through = button & (BTN_THROUGH | BTN_CALL_RUN) == (BTN_THROUGH | BTN_CALL_RUN);
        let give_and_go = button & (BTN_PASS | BTN_CALL_RUN) == (BTN_PASS | BTN_CALL_RUN);
        let attack_sign = side.attack_sign(self.state.second_half_swapped());
        let half_len = self.state.format.half_length();
        let half_wid = self.state.format.half_width();
        let goal_half_w = self.state.format.goal_half_width();
        let opp_goal_x = Fp::from_milli(attack_sign * half_len.to_milli());

        let kicker_pos = self.state.players[s_idx][kicker_idx].pos;
        let kicker_vel = self.state.players[s_idx][kicker_idx].vel;
        let kicker_speed = kicker_vel.len();
        let pre_kick_heading = Vec2::from_bam(self.state.players[s_idx][kicker_idx].facing_bam, Fp::ONE);
        let kicker_attrs = self.state.players[s_idx][kicker_idx].attributes;
        let kicker_id = self.state.players[s_idx][kicker_idx].footballer_id.clone();
        let kicker_name = self.state.players[s_idx][kicker_idx].name.clone();

        self.state.ball.owner = None;
        self.state.ball.gk_hold_ticks = 0;
        self.state.ball.dribble_touch_cd = 0;
        self.state.ball.possession_grace_ticks = 0;
        self.state.ball.kicker_lockout = Some((side, kicker_idx, KICKER_LOCKOUT_TICKS));
        self.state.ball.shot_launched_tick = 0;
        self.state.ball.pending_shot_on_target = None;
        self.state.restart_touch_state = None;
        self.state.manual_switch_lock[s_idx] = 0;
        self.set_last_touch(side, kicker_idx);
        self.snapshot_offside_mask(side, kicker_idx);
        self.state.players[s_idx][kicker_idx].action = PlayerActionState::Cooldown {
            ticks_left: KICK_COOLDOWN_TICKS,
        };
        self.state.players[s_idx][kicker_idx].recent_kick_ticks = 12;
        self.state.players[s_idx][kicker_idx].recent_kick_kind = if (button & BTN_SHOOT) != 0 {
            if (button & BTN_LOB) != 0 { 5 } else { 4 }
        } else if (button & BTN_LOB) != 0 || lofted_through {
            3
        } else if (button & BTN_THROUGH) != 0 {
            2
        } else {
            1
        };

        let mut aim_norm = if aim_dir.len() > Fp::from_milli(100) {
            aim_dir.normalize_or_zero()
        } else {
            Vec2::new(Fp::from_int(attack_sign as i32), Fp::ZERO)
        };

        let kicker_prog_x = kicker_pos.x.mul(Fp::from_int(attack_sign as i32));
        // Pressing Shoot deep in our own half clears the ball (rule book: Rush's defensive offside
        // line, the Laws' own-half clearance zone; `RulesProfile::shot_clearance_line`).
        let in_own_def_third =
            kicker_prog_x < RulesProfile::of(&self.state).shot_clearance_line(&self.state.format);
        let in_own_box = kicker_prog_x
            < -(half_len - self.state.format.penalty_box_depth() - Fp::from_milli(2_000))
            && kicker_pos.y.abs()
                <= self.state.format.penalty_box_half_width() + Fp::from_milli(2_000);
        let is_shoot_clear =
            (button & BTN_SHOOT) != 0 && (button & BTN_LOB) == 0 && !finesse && in_own_def_third;
        let is_lob_clear = (button & BTN_SHOOT) == 0 && (button & BTN_LOB) != 0 && in_own_box;

        if kicker_idx != 0 && (is_shoot_clear || is_lob_clear) {
            // --- DEFENSIVE CLEARANCE (`B / Circle` before own defensive third line or `X / Square` in own box) ---
            self.state.ball.pass_in_flight = None;
            let launch_z = self.state.ball.pos.z.max(Fp::from_milli(110));
            let is_header_clear = launch_z > Fp::from_milli(1_380);
            self.state.ball.deliberate_foot_backpass = if is_header_clear { None } else { Some(side) };
            self.state.players[s_idx][kicker_idx].recent_kick_kind = 3;
            let fwd_x = Fp::from_int(attack_sign as i32)
                .mul(aim_norm.x.mul(Fp::from_int(attack_sign as i32)).max(Fp::from_milli(620)));
            let lat_y = aim_norm.y.clamp(Fp::from_milli(-780), Fp::from_milli(780));
            let clear_dir = Vec2::new(fwd_x, lat_y).normalize_or_zero();
            self.state.players[s_idx][kicker_idx].facing_bam = clear_dir.to_bam();

            let base_clear_spd = Fp::from_milli(19_500 + (kicker_attrs.strength as i64) * 30)
                + charge_norm.mul(Fp::from_milli(5_000));
            let (clear_spd, clear_vz) = if is_header_clear {
                (
                    base_clear_spd
                        .mul(Fp::from_milli(760))
                        .min(Fp::from_milli(19_000)),
                    Fp::from_milli(3_400) + charge_norm.mul(Fp::from_milli(1_400)),
                )
            } else {
                (
                    base_clear_spd.min(Fp::from_milli(25_500)),
                    Fp::from_milli(4_900) + charge_norm.mul(Fp::from_milli(1_850)),
                )
            };
            let clear_xy = (kicker_pos + clear_dir.scale(Fp::from_milli(360)))
                .clamp_box(half_len - Fp::from_milli(300), half_wid - Fp::from_milli(300));
            self.state.ball.pos = Vec3::new(clear_xy.x, clear_xy.y, launch_z);
            self.state.ball.vel = Vec3::new(
                clear_dir.x.mul(clear_spd),
                clear_dir.y.mul(clear_spd),
                clear_vz,
            );
            self.state.ball.spin_side = Fp::ZERO;
            self.state.ball.spin_top = Fp::from_milli(-950);
            self.emit_event(
                MatchEventType::Pass,
                side,
                Some(kicker_id),
                None,
                format!(
                    "{kicker_name} {}!",
                    if is_header_clear {
                        "heads clear"
                    } else {
                        "clears the danger"
                    }
                ),
            );
            return;
        }

        if (button & BTN_SHOOT) != 0 {
            // --- EA SPORTS FC SHOOTING WITH ASSISTED / SEMI / MANUAL BLENDING, LOW DRIVEN & SITUATIONAL ACCURACY ---
            self.state.ball.pass_in_flight = None;
            self.state.ball.shot_launched_tick = self.state.tick;
            self.state.ball.shot_origin = kicker_pos;
            self.state.player_stats[s_idx][kicker_idx].shots += 1;
            // Getting a shot away is the advantage ensuing (also inside the penalty area): play on,
            // and any card waits for the next stoppage (Law 12).
            if self
                .state
                .pending_advantage
                .as_ref()
                .is_some_and(|adv| adv.victim_side == side)
            {
                if let Some(adv) = self.state.pending_advantage.take() {
                    self.hold_advantage_card(&adv);
                }
            }

            let kicker_is_cpu = match side {
                TeamSide::Home => self.state.rules.home_controller.is_cpu(),
                TeamSide::Away => self.state.rules.away_controller.is_cpu(),
            };
            let shot_assist = ctrl_cfg.shot_assist;
            let is_chip_shot = (button & BTN_LOB) != 0;
            // The command resolver decides shot height before the launch solver runs.
            let is_low_driven = !is_chip_shot && low_driven;
            let dx_goal = (opp_goal_x - kicker_pos.x).abs().max(Fp::from_milli(1_500));
            let opp_gk_y = self.state.players[side.opponent().index()][0].pos.y;

            // 1. Compute both RawVector (`aim_norm`) and Goal-Frame TargetVector (`assisted_target_y`)
            let assisted_target_y = shot_assist_target_y(
                aim_norm,
                kicker_pos,
                attack_sign,
                opp_goal_x,
                goal_half_w,
                opp_gk_y,
                finesse,
                kicker_is_cpu,
            );
            let blended_base_dir =
                shot_assist_base_dir(aim_norm, kicker_pos, attack_sign, opp_goal_x, assisted_target_y, shot_assist);

            // 2. FIFA 22 / FC 25 Situational Shot Accuracy: body angle, sprint speed, overcharge & wide-byline angle penalty!
            let body_cos = pre_kick_heading.dot(blended_base_dir);
            let turn_penalty = if body_cos < Fp::ZERO {
                (-body_cos).mul(Fp::from_milli(720))
            } else if body_cos < Fp::from_milli(350) {
                (Fp::from_milli(350) - body_cos).mul(Fp::from_milli(340))
            } else {
                Fp::ZERO
            };
            let sprint_penalty = if kicker_speed > Fp::from_milli(6_600) {
                Fp::from_milli(240)
            } else {
                Fp::ZERO
            };
            let goal_center_cos = (Vec2::new(opp_goal_x, Fp::ZERO) - kicker_pos)
                .normalize_or_zero()
                .x
                .abs();
            let wide_angle_penalty = if goal_center_cos < Fp::from_milli(420) {
                (Fp::from_milli(420) - goal_center_cos).mul(Fp::from_int(4))
            } else {
                Fp::ZERO
            };
            let overcharge_err = if !is_chip_shot && !is_low_driven && charge_norm > Fp::from_milli(840) {
                (charge_norm - Fp::from_milli(840)).mul(Fp::from_int(3))
            } else {
                Fp::ZERO
            };

            // FIFA 10-12 shot error: a spread set by the shooter's skill and the kind of strike, widened
            // by each situational term on its own (turn, sprint, wide angle, overcharge, pressure).
            // It is an error of direction, so the miss grows with the range; match data puts it at
            // about 11.5 degrees (one standard deviation) for a top-flight shooter, flat with
            // distance beyond 11 m (`SHOT_ERR_URAD_PER_PT`, `SHOT_ERR_MIN_RANGE_MM`). The same
            // error for a person and the CPU; the CPU's level scales its own (1000 at Professional).
            let nearest_opp_mm = self.state.players[side.opponent().index()]
                .iter()
                .skip(1)
                .map(|o| o.pos.dist(kicker_pos).to_milli())
                .min()
                .unwrap_or(i64::MAX);
            let pressure_penalty = Fp::from_milli(
                (SHOT_PRESSURE_FAR_MM - nearest_opp_mm.clamp(SHOT_PRESSURE_NEAR_MM, SHOT_PRESSURE_FAR_MM))
                    * SHOT_PRESSURE_ERR_PM
                    / (SHOT_PRESSURE_FAR_MM - SHOT_PRESSURE_NEAR_MM),
            );
            let err_pts = (105_i64 - kicker_attrs.shooting as i64).clamp(0, 45);
            let launch_z = self.state.ball.pos.z.max(Fp::from_milli(110));
            let is_aerial_finish = !is_chip_shot && launch_z > Fp::from_milli(1_050);
            let placed = !kicker_is_cpu && !self.virtual_user_frame[s_idx] && !is_chip_shot
                && !finesse && !power_shot && !is_low_driven && !is_aerial_finish;
            let goal_dist_mm = kicker_pos.dist(Vec2::new(opp_goal_x, Fp::ZERO)).to_milli();
            // A softer finish inside ten metres fades out by 13 m or a quarter bar.
            let touch = if placed {
                (1_000 - charge_norm.to_milli() * 4).max(0)
                    * (13_000 - goal_dist_mm).clamp(0, 3_000) / 3_000
            } else {
                0
            };
            let type_pm: i64 = if power_shot {
                1_240
            } else if shot_assist == AssistLevel::Manual {
                360
            } else if finesse {
                // A side-foot placement misses by about two thirds of a full instep strike.
                670
            } else if is_low_driven {
                640
            } else {
                1_000
            };
            let type_pm = type_pm * (1_000 - touch / 3) / 1_000;
            let err_mult =
                Fp::ONE + turn_penalty + sprint_penalty + wide_angle_penalty + overcharge_err + pressure_penalty;
            let sigma_urad = err_pts * SHOT_ERR_URAD_PER_PT * type_pm / 1_000 * err_mult.to_milli() / 1_000
                * crate::ai::shot_error_pm(self.execution_profile(side))
                / 1_000;
            let sigma_mm = (sigma_urad * goal_dist_mm.max(SHOT_ERR_MIN_RANGE_MM) / 1_000_000).max(30);
            let err_y = Fp::from_milli(sigma_mm * self.unit_normal_milli() / 1_000);

            let (mut dir_xy, target_y) = match shot_assist {
                AssistLevel::Assisted => {
                    let ty = assisted_target_y + err_y;
                    let d = (Vec2::new(opp_goal_x, ty) - kicker_pos).normalize_or_zero();
                    (d, ty)
                }
                AssistLevel::Semi | AssistLevel::Manual => {
                    let perp = Vec2::new(-blended_base_dir.y, blended_base_dir.x);
                    let ref_pt = kicker_pos + blended_base_dir.scale(dx_goal) + perp.scale(err_y);
                    let d = (ref_pt - kicker_pos).normalize_or_zero();
                    let d_toward = d.x.mul(Fp::from_int(attack_sign as i32));
                    let est_ty = if d_toward > Fp::from_milli(120) {
                        kicker_pos.y + dx_goal.mul(d.y).div(d_toward)
                    } else {
                        goal_half_w.mul(Fp::from_int(4))
                    };
                    (d, est_ty)
                }
            };
            // 3. 5-Mode Shot + EA FC 26 Low Driven + Assisted Aerial Header / Volley Kinematics
            self.state.ball.deliberate_foot_backpass =
                if is_aerial_finish || kicker_idx == 0 { None } else { Some(side) };
            let power_keep = (Fp::ONE - turn_penalty.mul(Fp::from_milli(160)))
                .clamp(Fp::from_milli(840), Fp::ONE);
            let base_speed_mm = 16_600 + (kicker_attrs.shooting as i64) * 68 - touch * 7
                + if power_shot { 3_800 } else { 0 };
            let charge_boost_mm = charge_norm.mul(Fp::from_milli(10_400)).to_milli();
            let use_bar_ceiling = shot_assist == AssistLevel::Assisted;

            let (speed, vz, spin_side, spin_top) = if is_chip_shot {
                let chip_spd = (Fp::from_milli(9_800)
                    + dx_goal.mul(Fp::from_milli(290))
                    + charge_norm.mul(Fp::from_milli(4_600)))
                .clamp(Fp::from_milli(9_500), Fp::from_milli(16_200))
                .mul(power_keep);
                let chip_vz = Fp::from_milli(5_600) + charge_norm.mul(Fp::from_milli(2_750));
                (chip_spd, chip_vz, Fp::ZERO, Fp::from_milli(-2_350))
            } else if is_aerial_finish && charge_norm <= Fp::from_milli(860) {
                let hdr_spd = Fp::from_milli(((base_speed_mm + charge_boost_mm / 2) * 86) / 100)
                    .mul(power_keep);
                let flight_t = dx_goal.div(hdr_spd.max(Fp::from_int(10)));
                let goal_z = (Fp::from_milli(850) + charge_norm.mul(Fp::from_milli(650)))
                    .min(self.state.format.goal_height() - Fp::from_milli(280));
                let hdr_vz = ((goal_z - launch_z).div(flight_t) + Fp::from_milli(4_750).mul(flight_t))
                    .clamp(Fp::from_milli(-2_400), Fp::from_milli(2_200));
                (hdr_spd, hdr_vz, Fp::ZERO, Fp::from_milli(1_350))
            } else if finesse {
                let fin_spd = Fp::from_milli(((base_speed_mm + charge_boost_mm) * 88) / 100).mul(power_keep);
                let fin_vz = if is_low_driven {
                    Fp::from_milli(360) + charge_norm.mul(Fp::from_milli(880))
                } else {
                    let raw_fin_vz = Fp::from_milli(860) + charge_norm.mul(Fp::from_milli(3_650));
                    let ft = dx_goal.div(fin_spd.max(Fp::from_int(10)));
                    let max_bar_vz = ((self.state.format.goal_height() - Fp::from_milli(260) - launch_z)
                        .div(ft)
                        + Fp::from_milli(4_600).mul(ft))
                    .max(Fp::from_milli(1_100));
                    if use_bar_ceiling && charge_norm <= Fp::from_milli(840) {
                        raw_fin_vz.min(max_bar_vz)
                    } else {
                        raw_fin_vz
                    }
                };
                let curl_mag = FINESSE_CURL_MM_S2 * attack_sign;
                let curl = if target_y >= Fp::ZERO {
                    Fp::from_milli(-curl_mag)
                } else {
                    Fp::from_milli(curl_mag)
                };
                (fin_spd, fin_vz, curl, Fp::from_milli(1_250))
            } else if is_low_driven {
                // Keep the launch low even when a charged strike has high horizontal speed.
                let low_spd = Fp::from_milli(base_speed_mm + charge_boost_mm + 900).mul(power_keep);
                let low_vz = Fp::from_milli(320) + charge_norm.mul(Fp::from_milli(1_050));
                let swerve = self.state.rng.range_milli(-480, 480);
                (low_spd, low_vz, swerve, Fp::from_milli(980))
            } else {
                // Driven shot with a tuned, predictable red-bar overcharge (`> 84%` fill):
                // vz is continuous across the threshold and blends linearly from the 84% drive up to a
                // balloon that crosses the goal line `0.9 m + composure` over the bar at 100% fill,
                // independent of shot distance (no RNG on the vertical axis).
                let red_start = Fp::from_milli(840);
                let goal_h = self.state.format.goal_height();
                let vz_to_reach = |z_at_goal: Fp, ft: Fp| -> Fp {
                    (z_at_goal - launch_z).div(ft) + Fp::from_milli(4_750).mul(ft)
                };
                let drive_vz_at = |c: Fp, spd: Fp| -> Fp {
                    let ft = dx_goal.div(spd.max(Fp::from_int(10)));
                    let raw = Fp::from_milli(800) + c.mul(Fp::from_milli(3_850));
                    let max_bar = vz_to_reach(goal_h - Fp::from_milli(220), ft).max(Fp::from_milli(1_250));
                    if use_bar_ceiling {
                        raw.min(max_bar)
                    } else {
                        raw
                    }
                };
                let drv_spd = Fp::from_milli(base_speed_mm + charge_boost_mm).mul(power_keep);
                if charge_norm <= red_start {
                    let drv_vz = drive_vz_at(charge_norm, drv_spd);
                    let swerve = self.state.rng.range_milli(-780, 780);
                    let dip_top = Fp::from_milli(1_750) + charge_norm.mul(Fp::from_milli(1_250));
                    (drv_spd, drv_vz, swerve, dip_top)
                } else {
                    let over_frac = (charge_norm - red_start)
                        .div(Fp::ONE - red_start)
                        .clamp(Fp::ZERO, Fp::ONE);
                    let blast_spd = drv_spd + over_frac.mul(Fp::from_milli(800)).mul(power_keep);
                    let ft = dx_goal.div(blast_spd.max(Fp::from_int(10)));
                    let edge_spd = (Fp::from_milli(base_speed_mm) + red_start.mul(Fp::from_milli(10_400)))
                        .mul(power_keep);
                    let edge_vz = drive_vz_at(red_start, edge_spd);
                    let dip_top = Fp::from_milli(2_800) - over_frac.mul(Fp::from_milli(1_350));
                    // Balloon target uses gravity + the vertical Magnus dip `step_free_ball_kinematics` applies.
                    let spd_scale = blast_spd
                        .div(Fp::from_milli(15_500))
                        .clamp(Fp::from_milli(450), Fp::from_milli(1_380));
                    let half_g_eff = (Fp::from_milli(9_810)
                        + dip_top.mul(Fp::from_milli(720)).mul(spd_scale))
                    .mul(Fp::HALF);
                    let composure_sky_mm = ((100_i64 - kicker_attrs.shooting as i64).max(4)) * 12;
                    let balloon_z = goal_h + Fp::from_milli(900 + composure_sky_mm);
                    let balloon_vz = (balloon_z - launch_z).div(ft) + half_g_eff.mul(ft);
                    let blast_vz = edge_vz
                        + over_frac.mul((balloon_vz - edge_vz).max(Fp::ZERO))
                        + turn_penalty.mul(Fp::from_milli(1_200));
                    let swerve_mm = 780 + over_frac.mul(Fp::from_milli(470)).to_milli();
                    let swerve = self.state.rng.range_milli(-swerve_mm, swerve_mm);
                    (blast_spd, blast_vz, swerve, dip_top)
                }
            };

            // A curled shot is aimed off its target by the bend it will take, so it arrives where
            // it was aimed (and misses by its error, like any other shot).
            let goal_h = self.state.format.goal_height();
            let launch_of = |d: Vec2| -> Vec3 {
                let xy = (kicker_pos + d.scale(Fp::from_milli(350)))
                    .clamp_box(half_len - Fp::from_milli(120), half_wid - Fp::from_milli(200));
                Vec3::new(xy.x, xy.y, launch_z)
            };
            let curled = finesse && !is_chip_shot && !(is_aerial_finish && charge_norm <= Fp::from_milli(860));
            if curled && target_y.abs() < goal_half_w.mul(Fp::from_int(3)) {
                let mut aim_y = target_y;
                for _ in 0..2 {
                    let d = (Vec2::new(opp_goal_x, aim_y) - kicker_pos).normalize_or_zero();
                    let vel = Vec3::new(d.x.mul(speed), d.y.mul(speed), vz);
                    match predict_goal_line_crossing(launch_of(d), vel, spin_side, spin_top, opp_goal_x) {
                        Some((y, _)) => aim_y += target_y - y,
                        None => break,
                    }
                }
                dir_xy = (Vec2::new(opp_goal_x, aim_y) - kicker_pos).normalize_or_zero();
            }
            self.state.players[s_idx][kicker_idx].facing_bam = dir_xy.to_bam();
            let launch_pos = launch_of(dir_xy);

            // CPU difficulty: the CPU's share of mis-hit shots goes over the bar (a pad user's
            // over-the-bar misses come from his power bar). The share grows with the range, as in
            // match data (about 1 unblocked shot in 9 inside 6 m, 1 in 5 at 14 m, 1 in 3 at 20 m).
            let sky_pm = crate::ai::shot_sky_pm(self.execution_profile(side)) * err_mult.to_milli() / 1_000
                * (goal_dist_mm * 1_000 / SHOT_SKY_REF_RANGE_MM).clamp(500, 2_000)
                / 1_000;
            let vz = if sky_pm > 0
                && !is_chip_shot
                && !is_aerial_finish
                && i64::from(self.state.rng.range_i32(0, 999)) < sky_pm
            {
                let ft = dx_goal.div(speed.max(Fp::from_int(8))).max(Fp::from_milli(150));
                let mut sky_vz = vz + Fp::from_milli(2_600).div(ft);
                for _ in 0..4 {
                    let vel = Vec3::new(dir_xy.x.mul(speed), dir_xy.y.mul(speed), sky_vz);
                    match predict_goal_line_crossing(launch_pos, vel, spin_side, spin_top, opp_goal_x) {
                        Some((_, z)) if z < goal_h + Fp::from_milli(350) => {
                            sky_vz += (goal_h + Fp::from_milli(900) - z).div(ft);
                        }
                        _ => break,
                    }
                }
                sky_vz
            } else {
                vz
            };
            // On target: the struck ball's own flight (bend, dip and bounce included) crosses the
            // goal line inside the frame.
            let launch_vel = Vec3::new(dir_xy.x.mul(speed), dir_xy.y.mul(speed), vz);
            let on_target = predict_goal_line_crossing(launch_pos, launch_vel, spin_side, spin_top, opp_goal_x)
                .is_some_and(|(y, z)| y.abs() <= goal_half_w && z <= goal_h);
            if on_target {
                self.state.player_stats[s_idx][kicker_idx].shots_on_target += 1;
                self.state.ball.pending_shot_on_target = Some((side, kicker_id.clone()));
            }

            self.state.ball.pos = launch_pos;
            self.state.ball.vel = launch_vel;
            self.state.ball.spin_side = spin_side;
            self.state.ball.spin_top = spin_top;

            let shot_label = if power_shot {
                "powers a shot"
            } else if is_chip_shot {
                "chips"
            } else if is_aerial_finish && launch_z > Fp::from_milli(1_380) {
                "heads"
            } else if is_aerial_finish {
                "volleys"
            } else if finesse && is_low_driven {
                "curls low"
            } else if finesse {
                "curls"
            } else if is_low_driven {
                "drills low"
            } else {
                "shoots"
            };
            self.emit_event(
                MatchEventType::Shot,
                side,
                Some(kicker_id),
                None,
                format!("{kicker_name} {shot_label} ({})", if on_target { "on target" } else { "off target" }),
            );
            return;
        }

        // --- EA SPORTS FC PASSING / THROUGH BALL / CROSSING WITH ASSISTED, SEMI & MANUAL MODES ---
        self.state.player_stats[s_idx][kicker_idx].passes_attempted += 1;
        let is_through = (button & BTN_THROUGH) != 0;
        let is_lob = (button & BTN_LOB) != 0;
        let is_driven = finesse;
        let opp_s_idx = side.opponent().index();
        self.state.ball.deliberate_foot_backpass = if kicker_idx == 0 || self.state.ball.pos.z > Fp::from_milli(1_050) {
            None
        } else {
            Some(side)
        };

        let assist_level = if is_lob {
            ctrl_cfg.cross_assist
        } else if is_through {
            ctrl_cfg.through_assist
        } else {
            ctrl_cfg.pass_assist
        };

        if kicker_idx == 0 && assist_level == AssistLevel::Assisted {
            let (_, _, safe_gk_aim) = choose_safe_gk_distribution(&self.state, side);
            let mut blocked_by_presser = false;
            for opp in &self.state.players[opp_s_idx] {
                if opp.sent_off {
                    continue;
                }
                let rel = opp.pos - kicker_pos;
                let along = rel.dot(aim_norm);
                if along > Fp::from_milli(800) && along < Fp::from_milli(9_500) {
                    let lat = (rel - aim_norm.scale(along)).len();
                    if lat < Fp::from_milli(1_950) {
                        blocked_by_presser = true;
                        break;
                    }
                }
            }
            if aim_dir.len() <= Fp::from_milli(220) || blocked_by_presser {
                aim_norm = safe_gk_aim;
            }
        }

        let in_attacking_wing = is_lob
            && (kicker_pos.x.mul(Fp::from_int(attack_sign as i32)) > half_len.mul(Fp::from_milli(260)))
            && kicker_pos.y.abs() > half_wid.mul(Fp::from_milli(380))
            && aim_norm.y.mul(if kicker_pos.y >= Fp::ZERO { Fp::ONE } else { Fp::NEG_ONE })
                < Fp::from_milli(250);

        // Power bar -> intended distance: the footballer's leg, the same in every format
        // (`ai::desired_pass_charge_ticks` inverts it).
        let pref_dist = Fp::from_milli(crate::ai::PASS_POWER_BASE_MM)
            + charge_norm.mul(Fp::from_milli(crate::ai::PASS_POWER_SPAN_MM));

        let min_cone_align = match assist_level {
            AssistLevel::Manual => Fp::from_int(2),
            AssistLevel::Semi => {
                if in_attacking_wing {
                    Fp::from_milli(650)
                } else if is_through {
                    Fp::from_milli(710)
                } else {
                    Fp::from_milli(743)
                }
            }
            AssistLevel::Assisted => {
                if in_attacking_wing {
                    Fp::from_milli(240)
                } else if is_through {
                    Fp::from_milli(310)
                } else {
                    Fp::from_milli(380)
                }
            }
        };

        let opp_gk_pos = self.state.players[opp_s_idx][0].pos;
        let human = self.execution_profile(side).is_none();
        let directed = self.state.directed_five && human;
        let human_ground_pass = human && !is_lob && !lofted_through;
        let mut best_receiver: Option<(usize, Vec2)> = None;
        let mut best_score = Fp::from_int(-999_999);

        if assist_level != AssistLevel::Manual {
            for (idx, mate) in self.state.players[s_idx].iter().enumerate() {
                if idx == kicker_idx || mate.sent_off {
                    continue;
                }
                if idx == 0 && aim_norm.x.mul(Fp::from_int(attack_sign as i32)) > Fp::from_milli(-350) {
                    continue;
                }

                // Don't lock onto an offside runner when another teammate is available.
                // A manual pass and a player actually touching the ball still follow Law 11.
                if (human_ground_pass || directed) && idx < 16 && self.state.ball.offside_mask & (1 << idx) != 0 {
                    continue;
                }
                // Select from real running lanes before applying assistance.
                // Pulling every teammate into the box first could select a
                // retreating defender behind the crosser.
                let user_alignment = if directed {
                    let projected = mate.pos + mate.vel.scale(Fp::from_milli(450));
                    (projected - kicker_pos).normalize_or_zero().dot(aim_norm)
                } else { Fp::ZERO };
                if directed && user_alignment < min_cone_align {
                    continue;
                }
                let mut lead_pos = if directed && in_attacking_wing {
                    // Meet a runner in stride. Power can lead him further,
                    // but cannot move a stationary player across the box.
                    let travel = Fp::from_milli(450) + charge_norm.mul(Fp::from_milli(500));
                    mate.pos + mate.vel.scale(travel)
                } else if in_attacking_wing {
                    let box_x = Fp::from_milli(
                        attack_sign * (half_len.to_milli() - self.state.format.box_deep(9_200)),
                    );
                    let cross_y_span = self.state.format.goal_half_width().mul(Fp::from_milli(1_250));
                    let inward_sign = if kicker_pos.y >= Fp::ZERO { Fp::NEG_ONE } else { Fp::ONE };
                    let zone_bias = (charge_norm.mul(Fp::from_int(2)) - Fp::ONE).clamp(Fp::NEG_ONE, Fp::ONE);
                    let zone_y = inward_sign.mul(zone_bias).mul(cross_y_span);
                    Vec2::new(
                        mate.pos.x.mul(Fp::from_milli(350)) + box_x.mul(Fp::from_milli(650)),
                        mate.pos.y.mul(Fp::from_milli(400)) + zone_y.mul(Fp::from_milli(600)),
                    )
                } else if is_through {
                    let moving = mate.vel.len() > Fp::from_milli(900);
                    let base_lane = if moving {
                        mate.vel.normalize_or_zero()
                    } else {
                        Vec2::new(Fp::from_int(attack_sign as i32), Fp::ZERO)
                    };
                    // Follow a runner already cutting across the passing lane. Don't pull a
                    // backwards-moving teammate toward our own goal on a forward command.
                    let run_weight = if human_ground_pass && moving && base_lane.dot(aim_norm) > Fp::ZERO {
                        Fp::from_milli(620)
                    } else {
                        Fp::from_milli(280)
                    };
                    let space_dir = (aim_norm.scale(Fp::ONE - run_weight) + base_lane.scale(run_weight))
                        .normalize_or_zero();
                    // Through-ball lead: an absolute distance into the runner's path.
                    let lead_dist = Fp::from_milli(2_800) + charge_norm.mul(Fp::from_milli(9_800));
                    let mut raw_lead = mate.pos + space_dir.scale(lead_dist) + mate.vel.scale(Fp::from_milli(240));
                    // The keeper's claim zone in front of the (identical) goal: absolute.
                    let gk_safe_depth = half_len - Fp::from_milli(7_400);
                    if raw_lead.x.mul(Fp::from_int(attack_sign as i32)) > gk_safe_depth
                        && raw_lead.y.abs() <= goal_half_w + Fp::from_milli(2_100)
                        && opp_gk_pos.dist(raw_lead) + Fp::from_milli(900) < mate.pos.dist(raw_lead)
                    {
                        raw_lead.x = Fp::from_int(attack_sign as i32).mul(gk_safe_depth);
                    }
                    raw_lead
                } else {
                    // A short layoff and a long diagonal have different flight times.
                    let lead_time = if human_ground_pass && !is_driven && mate.vel.len() > Fp::from_int(2) {
                        mate.pos.dist(kicker_pos).div(Fp::from_int(13))
                            .clamp(Fp::from_milli(180), Fp::from_milli(850))
                    } else {
                        Fp::from_milli(240)
                    };
                    mate.pos + mate.vel.scale(lead_time)
                };

                let to_mate = lead_pos - kicker_pos;
                let dist = to_mate.len();
                if dist < Fp::from_milli(1_100) {
                    continue;
                }
                let lane_dir = to_mate.normalize_or_zero();
                let align = lane_dir.dot(aim_norm);
                if align < min_cone_align {
                    continue;
                }

                let dist_diff = (dist - pref_dist).abs();
                let mut nearest_opp = Fp::from_milli(7_500);
                let mut lane_blocked_pen = Fp::ZERO;
                for opp in self.state.players[opp_s_idx].iter().skip(1) {
                    if opp.sent_off {
                        continue;
                    }
                    nearest_opp = nearest_opp.min(opp.pos.dist(lead_pos));
                    if !is_lob && !lofted_through && !in_attacking_wing {
                        let rel = opp.pos - kicker_pos;
                        let along = rel.dot(lane_dir);
                        if along > Fp::from_milli(150) && along < dist - Fp::from_milli(650) {
                            let lat_d = (rel - lane_dir.scale(along)).len();
                            if along < Fp::from_milli(1_600) && lat_d < Fp::from_milli(980) {
                                lane_blocked_pen = lane_blocked_pen.max(Fp::from_milli(6_200));
                            } else if lat_d < Fp::from_milli(1_150) {
                                lane_blocked_pen = lane_blocked_pen.max(Fp::from_milli(2_600));
                            }
                        }
                    }
                }
                let vision_bonus = Fp::from_milli((kicker_attrs.passing as i64 - 75).max(0) * 18);
                let open_bonus = nearest_opp.min(Fp::from_milli(4_500)).mul(Fp::from_milli(360)) + vision_bonus;
                let score = if directed {
                    // A marked runner in the requested lane is still a valid choice.
                    user_alignment.mul(Fp::from_int(48)) + align.mul(Fp::from_int(16))
                        - dist_diff.mul(Fp::from_milli(600)) + open_bonus
                        - lane_blocked_pen.mul(Fp::from_milli(250))
                } else {
                    align.mul(Fp::from_int(32)) - dist_diff.mul(Fp::from_milli(920)) + open_bonus - lane_blocked_pen
                };
                if score > best_score {
                    best_score = score;
                    lead_pos = lead_pos.clamp_box(
                        half_len - Fp::from_milli(1_150),
                        half_wid - Fp::from_milli(1_150),
                    );
                    best_receiver = Some((idx, lead_pos));
                }
            }
        }

        // Round 4 (work area 3, `docs/attacking-support-and-runs.md`): a through pass, or a ground
        // pass with the run modifier, goes to a committed penetrate / called runner inside the aim
        // cone, led to his post-release look-ahead, instead of the cone's default pick.
        if assist_level != AssistLevel::Manual
            && !is_lob
            && !in_attacking_wing
            && (is_through || (button & BTN_CALL_RUN) != 0)
        {
            if let Some((r_idx, lead)) =
                crate::ai::released_runner_target(&self.state, side, kicker_idx, kicker_pos, aim_norm, min_cone_align)
            {
                best_receiver = Some((r_idx, lead.clamp_box(half_len - Fp::from_milli(1_150), half_wid - Fp::from_milli(1_150))));
            }
        }
        let locked_teammate = best_receiver.is_some();
        let track_receiver = directed && self.track_manual_receiver && assist_level == AssistLevel::Manual;
        let preserve_direction = directed && self.preserve_pass_direction;
        let (receiver_idx, mut target_pos) = match (assist_level, best_receiver) {
            (AssistLevel::Assisted, Some((r_idx, snapped_pos))) => (r_idx, snapped_pos),
            (AssistLevel::Semi, Some((r_idx, snapped_pos))) => {
                let target_dir = (snapped_pos - kicker_pos).normalize_or_zero();
                let semi_dir = (aim_norm.scale(Fp::from_milli(500)) + target_dir.scale(Fp::from_milli(500)))
                    .normalize_or_zero();
                (r_idx, kicker_pos + semi_dir.scale(pref_dist))
            }
            _ if track_receiver => (kicker_idx, kicker_pos + aim_norm.scale(pref_dist)),
            _ => {
                let manual_target = kicker_pos + aim_norm.scale(pref_dist);
                // An empty lane has no receiver. Do not transfer control
                // to a teammate behind a manual kick.
                let mut fastest_idx = kicker_idx;
                let mut best_d = Fp::from_int(999_999);
                for (i, mate) in self.state.players[s_idx].iter().enumerate().skip(1) {
                    if i != kicker_idx && !mate.sent_off {
                        if preserve_direction && (mate.pos - kicker_pos).dot(aim_norm) <= Fp::ZERO {
                            continue;
                        }
                        let d = mate.pos.dist(manual_target);
                        if d < best_d {
                            best_d = d;
                            fastest_idx = i;
                        }
                    }
                }
                (fastest_idx, manual_target)
            }
        };

        // A through ball asks for space along the run. Shorten unreachable
        // leads instead of teleporting the ball sideways around an opponent.
        if human_ground_pass && is_through && locked_teammate && assist_level == AssistLevel::Assisted {
            let runner = &self.state.players[s_idx][receiver_idx];
            let mut lead = target_pos - runner.pos;
            for _ in 0..4 {
                let d = target_pos.dist(kicker_pos);
                let launch = ground_pass_launch_speed(d, charge_norm, true, false, Fp::ZERO);
                let arrival = Fp::from_milli(4_200) + charge_norm.mul(Fp::from_milli(3_800));
                let flight_ticks = d.mul(Fp::from_int(120)).div(launch + arrival).to_milli() / 1_000;
                if i64::from(crate::ai::estimate_ticks_to_point(runner, target_pos)) <= flight_ticks {
                    break;
                }
                lead = lead.scale(Fp::from_milli(750));
                target_pos = runner.pos + lead;
            }
        }
        let mut lane_avoid_spin = Fp::ZERO;
        let mut bypassing_blocker = false;
        if assist_level == AssistLevel::Assisted && locked_teammate && !is_lob && !lofted_through
            && !in_attacking_wing && !(human_ground_pass && is_through)
        {
            let init_delta = target_pos - kicker_pos;
            let init_dist = init_delta.len().max(Fp::ONE);
            let init_dir = init_delta.normalize_or_zero();
            let perp = Vec2::new(-init_dir.y, init_dir.x);
            for opp in self.state.players[opp_s_idx].iter().skip(1) {
                if opp.sent_off {
                    continue;
                }
                let rel = opp.pos - kicker_pos;
                let along = rel.dot(init_dir);
                if along > Fp::from_milli(150) && along < init_dist - Fp::from_milli(750) {
                    let lat = rel.dot(perp);
                    if lat.abs() < Fp::from_milli(1_950) {
                        // A straight stick accepts a possible interception.
                        // A diagonal stick chooses which side to curl around.
                        let open_sign = if directed {
                            let steer = aim_norm.dot(perp);
                            if steer.abs() < Fp::from_milli(120) {
                                continue;
                            }
                            if steer > Fp::ZERO { Fp::ONE } else { Fp::NEG_ONE }
                        } else if lat >= Fp::ZERO { Fp::NEG_ONE } else { Fp::ONE };
                        let bend_mag = if is_through || is_driven { 4_600 } else { 3_900 };
                        let needed_clear = (Fp::from_milli(2_350) - lat.abs()).max(Fp::from_milli(950));
                        let aim_arc = if directed {
                            (needed_clear + lat.mul(open_sign).max(Fp::ZERO)).mul(init_dist.div(along).min(Fp::from_int(3)))
                                .min(Fp::from_int(4)).min(init_dist.mul(aim_norm.dot(perp).abs()))
                        } else {
                            needed_clear.mul(Fp::from_milli(1_450))
                                .clamp(Fp::from_milli(1_250), Fp::from_milli(2_550))
                        };
                        target_pos += perp.scale(open_sign.mul(aim_arc));
                        if !directed && along < Fp::from_milli(2_000) && lat.abs() < Fp::from_milli(1_150) {
                            let step_out = perp.scale(open_sign.mul(Fp::from_milli(260)));
                            self.state.ball.pos.x = (self.state.ball.pos.x + step_out.x).clamp(
                                -(half_len - Fp::from_milli(400)),
                                half_len - Fp::from_milli(400),
                            );
                            self.state.ball.pos.y = (self.state.ball.pos.y + step_out.y).clamp(
                                -(half_wid - Fp::from_milli(400)),
                                half_wid - Fp::from_milli(400),
                            );
                        }
                        lane_avoid_spin = (-open_sign).mul(Fp::from_milli(bend_mag));
                        bypassing_blocker = true;
                        break;
                    }
                }
            }
        }

        // The receiver waits inside the lines. Clipping the kick itself to that
        // inset can turn a parallel pass inward or reverse an outward kick.
        let launch_delta = target_pos - kicker_pos;
        let max_x = half_len - Fp::from_milli(1_150);
        let max_y = half_wid - Fp::from_milli(950);
        target_pos.x = target_pos.x.clamp(-max_x, max_x);
        target_pos.y = target_pos.y.clamp(-max_y, max_y);

        let receiver_was_offside =
            self.is_player_offside_at_pass(side, kicker_idx, receiver_idx);

        let delta = if preserve_direction && (!locked_teammate || assist_level != AssistLevel::Assisted) {
            launch_delta
        } else {
            target_pos - kicker_pos
        };
        let dist = delta.len().max(Fp::ONE);
        let raw_pass_dir = delta.normalize_or_zero();
        self.state.players[s_idx][kicker_idx].facing_bam = raw_pass_dir.to_bam();

        // EA FC 26 Pass Accuracy: penalize `135°–180°` blind turn passes (especially blind through balls)
        let pass_body_cos = pre_kick_heading.dot(raw_pass_dir);
        let blind_turn_mult = if is_through && pass_body_cos < Fp::from_milli(-550) {
            Fp::from_milli(2_500)
        } else if pass_body_cos < Fp::from_milli(-350) {
            Fp::from_milli(1_850)
        } else if pass_body_cos < Fp::from_milli(250) {
            Fp::from_milli(1_200)
        } else {
            Fp::ONE
        };
        let base_pass_err = if assist_level == AssistLevel::Manual {
            ((102_i64 - kicker_attrs.passing as i64).max(2)) * 2
        } else {
            ((102_i64 - kicker_attrs.passing as i64).max(3)) * if is_driven { 5 } else { 3 }
        };
        // CPU difficulty scales the CPU's own pass error (1000 for a human kick).
        let eff_pass_err = Fp::from_milli(base_pass_err).mul(blind_turn_mult).to_milli()
            * crate::ai::pass_error_pm(self.execution_profile(side))
            / 1_000;
        let lateral_err = self.state.rng.range_milli(-eff_pass_err, eff_pass_err);
        let dir = (delta + Vec2::new(-delta.y, delta.x).normalize_or_zero().scale(lateral_err))
            .normalize_or_zero();

        let solver_dist = if assist_level == AssistLevel::Assisted {
            dist
        } else {
            pref_dist
        };
        // CPU difficulty: the CPU's pass pace error (a human's comes from his own power bar).
        let pace_pm = crate::ai::pass_pace_error_pm(self.execution_profile(side));
        let solver_dist = if pace_pm > 0 {
            let e = i64::from(self.state.rng.range_i32(-(pace_pm as i32), pace_pm as i32));
            solver_dist.mul(Fp::from_milli(1_000 + e))
        } else {
            solver_dist
        };
        let launch_z = self.state.ball.pos.z.max(Fp::ZERO);
        let mut pass_spin_side = lane_avoid_spin;
        let (horiz_speed, vz, pass_spin_top) = if in_attacking_wing {
            let spin_top = Fp::from_milli(-1_250);
            let target_z = if is_driven {
                Fp::from_milli(550)
            } else {
                Fp::from_milli(1_750)
            };
            let flight_t = if is_driven {
                (solver_dist.div(Fp::from_milli(18_500))).clamp(Fp::from_milli(480), Fp::from_milli(1_150))
            } else {
                (Fp::from_milli(680) + solver_dist.mul(Fp::from_milli(34)) + charge_norm.mul(Fp::from_milli(220)))
                    .clamp(Fp::from_milli(780), Fp::from_milli(1_680))
            };
            let (spd, lift) =
                solve_ballistic_lob_launch(solver_dist, launch_z, target_z, flight_t, spin_top);
            let whip_mag = if is_driven { 5_100 } else { 3_800 };
            pass_spin_side = if kicker_pos.y >= Fp::ZERO {
                Fp::from_milli(-whip_mag * attack_sign)
            } else {
                Fp::from_milli(whip_mag * attack_sign)
            };
            (
                spd.clamp(Fp::from_milli(11_500), Fp::from_milli(22_500)),
                lift.clamp(Fp::from_milli(2_600), Fp::from_milli(8_200)),
                spin_top,
            )
        } else if is_lob || lofted_through {
            let check_backspin = Fp::from_milli(-1_750) - charge_norm.mul(Fp::from_milli(850));
            let flight_t = if is_driven {
                (Fp::from_milli(520) + solver_dist.mul(Fp::from_milli(32)))
                    .clamp(Fp::from_milli(550), Fp::from_milli(1_450))
            } else {
                (Fp::from_milli(620) + solver_dist.mul(Fp::from_milli(44)) + charge_norm.mul(Fp::from_milli(260)))
                    .clamp(Fp::from_milli(680), Fp::from_milli(1_950))
            };
            let (spd, lift) = solve_ballistic_lob_launch(
                solver_dist,
                launch_z,
                Fp::from_milli(280),
                flight_t,
                check_backspin,
            );
            (
                spd.clamp(Fp::from_milli(7_800), Fp::from_milli(22_000)),
                lift.clamp(Fp::from_milli(2_600), Fp::from_milli(9_200)),
                check_backspin,
            )
        } else if is_through {
            let blocker_zip = if bypassing_blocker { Fp::from_milli(2_200) } else { Fp::ZERO };
            let mut spd = ground_pass_launch_speed(solver_dist, charge_norm, true, false, blocker_zip);
            if self.state.stride_passes && human && locked_teammate && assist_level == AssistLevel::Assisted {
                let runner = &self.state.players[s_idx][receiver_idx];
                let along = runner.vel.dot(dir);
                let gap = (runner.pos - kicker_pos).dot(dir) - Fp::from_milli(340);
                // A rolling pass aimed ahead can still stop behind a sprinter.
                // Close the gap within the 84-tick forecast, allowing for turf
                // drag at the mean speed. Leave crossing runs and manual power alone.
                if gap > Fp::ZERO && along > Fp::from_int(4)
                    && along >= runner.vel.len().mul(Fp::from_milli(900))
                {
                    let flight = Fp::from_milli(1_300) - charge_norm.mul(Fp::from_milli(300));
                    let mean = along + gap.div(flight);
                    let loss = Fp::from_milli(BALL_ROLL_DECEL_MM_S2) + mean.mul(Fp::from_milli(180));
                    let launch = mean + loss.mul(flight).mul(Fp::from_milli(500));
                    spd = spd.max(launch.min(Fp::from_milli(22_800)));
                }
            }
            (spd, Fp::ZERO, Fp::from_milli(-1_150))
        } else if is_driven {
            let target_arr = Fp::from_milli(15_200) + charge_norm.mul(Fp::from_milli(4_400));
            let spd = solve_ground_pass_speed(solver_dist, target_arr)
                .clamp(Fp::from_milli(18_200), Fp::from_milli(24_800));
            (spd, Fp::ZERO, Fp::from_milli(350))
        } else {
            let blocker_zip = if bypassing_blocker { Fp::from_milli(2_600) } else { Fp::ZERO };
            // Assisted: power is scaled automatically by the receiver distance. The bar only adds pace up to a
            // distance-based arrival cap (`4.2 m/s + 0.32 /s * d`), so a 3 m lay-off is never blasted.
            let spd = ground_pass_launch_speed(
                solver_dist,
                charge_norm,
                false,
                assist_level == AssistLevel::Assisted,
                blocker_zip,
            );
            let skim_vz = if solver_dist > Fp::from_milli(12_000) && charge_norm > Fp::from_milli(620) {
                Fp::from_milli(220)
            } else {
                Fp::ZERO
            };
            (spd, skim_vz, Fp::from_milli(-580))
        };

        if directed || !bypassing_blocker {
            let launch_xy = (kicker_pos + dir.scale(Fp::from_milli(340)))
                .clamp_box(half_len - Fp::from_milli(200), half_wid - Fp::from_milli(200));
            self.state.ball.pos.x = launch_xy.x;
            self.state.ball.pos.y = launch_xy.y;
        }
        self.state.ball.vel = Vec3::new(dir.x.mul(horiz_speed), dir.y.mul(horiz_speed), vz);
        self.state.ball.spin_side = pass_spin_side;
        self.state.ball.spin_top = pass_spin_top;
        let (receiver_idx, receiver_was_offside) = if track_receiver {
            let idx = self.manual_receiver(s_idx, kicker_idx, aim_norm, pref_dist).unwrap_or(kicker_idx);
            (idx, self.state.ball.offside_mask & (1 << idx) != 0)
        } else {
            (receiver_idx, receiver_was_offside)
        };
        let has_receiver = !directed || locked_teammate
            || (assist_level == AssistLevel::Manual && (!preserve_direction || receiver_idx != kicker_idx));
        if has_receiver && (is_through || in_attacking_wing) && receiver_idx != 0 && receiver_idx != kicker_idx {
            self.state.players[s_idx][receiver_idx].run_boost_ticks =
                self.state.players[s_idx][receiver_idx].run_boost_ticks.max(45);
        }

        self.state.ball.pass_in_flight = has_receiver.then(|| PassInFlight {
            team: side,
            passer_idx: kicker_idx,
            passer_id: kicker_id.clone(),
            passer_name: kicker_name.clone(),
            intended_receiver_idx: receiver_idx,
            target_pos,
            launched_tick: self.state.tick,
            receiver_was_offside,
        });

        if has_receiver && give_and_go && kicker_idx != 0 && receiver_idx != kicker_idx {
            crate::ai::start_return_run(&self.state, side, kicker_idx);
            self.state.players[s_idx][kicker_idx].run_boost_ticks = crate::ai::RUN_CALLED_TICKS as u16;
        }
        if has_receiver && receiver_idx != 0 && receiver_idx != kicker_idx {
            self.state.controlled_idx[s_idx] = receiver_idx;
            self.arm_switch_move_assist(side, receiver_idx);
        }

        self.emit_event(
            MatchEventType::Pass,
            side,
            Some(kicker_id),
            None,
            format!("{kicker_name} pass"),
        );
    }

    // Predict only at release. A manual pass never bends toward the selected runner.
    fn manual_receiver(&self, team: usize, kicker: usize, aim: Vec2, range: Fp) -> Option<usize> {
        let players = &self.state.players[team];
        let origin = players[kicker].pos;
        let ball = &self.state.ball;
        let (mut pos, mut vel) = (ball.pos, ball.vel);
        let (mut side, mut top) = (ball.spin_side, ball.spin_top);
        for tick in 1..=3 * TICKS_PER_SECOND as u32 {
            step_free_ball_kinematics(&mut pos, &mut vel, &mut side, &mut top);
            if pos.x.abs() > self.state.format.half_length() || pos.y.abs() > self.state.format.half_width() {
                break;
            }
            if tick % 4 != 0 || pos.z > Fp::from_milli(2_250) {
                continue;
            }
            let first = players.iter().enumerate().skip(1)
                .filter(|(i, p)| *i != kicker && !p.sent_off && (p.pos - origin).dot(aim) > Fp::ZERO)
                .map(|(i, p)| (crate::ai::estimate_ticks_to_point(p, pos.xy()), i))
                .min();
            if let Some((arrival, idx)) = first {
                if arrival <= tick {
                    return Some(idx);
                }
            }
            if pos.xy().dist(origin) >= range && pos.z <= Fp::from_milli(200) {
                break;
            }
        }
        None
    }

    fn is_player_offside_at_pass(
        &self,
        attacking_side: TeamSide,
        passer_idx: usize,
        receiver_idx: usize,
    ) -> bool {
        if !self.state.rules.offsides_enabled || receiver_idx == passer_idx || receiver_idx == 0 {
            return false;
        }
        let attack_sign = attacking_side.attack_sign(self.state.second_half_swapped());
        let recv_proj = self.state.players[attacking_side.index()][receiver_idx]
            .pos
            .x
            .to_milli()
            * attack_sign;
        // Offside applies past the rule book's offside zone line: the halfway line under the Laws,
        // the attacking-third line under Rush (`RulesProfile::offside_zone_mm`).
        let offside_line_mm = RulesProfile::of(&self.state).offside_zone_mm(&self.state.format);
        if recv_proj <= offside_line_mm {
            return false;
        }
        let ball_proj = self.state.ball.pos.x.to_milli() * attack_sign;
        if recv_proj <= ball_proj + 150 {
            return false;
        }
        let opp_side = attacking_side.opponent();
        let mut opp_projs: Vec<i64> = self.state.players[opp_side.index()]
            .iter()
            .filter(|p| !p.sent_off)
            .map(|p| p.pos.x.to_milli() * attack_sign)
            .collect();
        opp_projs.sort_unstable();
        if opp_projs.len() < 2 {
            return false;
        }
        let second_last = opp_projs[opp_projs.len() - 2];
        recv_proj > second_last + 200
    }

    fn resolve_tackles(&mut self) {
        let Some((carrier_side, carrier_idx)) = self.state.ball.owner else {
            return;
        };
        if carrier_idx == 0 && self.state.ball.gk_hold_ticks > 0 {
            return;
        }

        let c_s_idx = carrier_side.index();
        let def_side = carrier_side.opponent();
        let d_s_idx = def_side.index();
        let def_ctrl_idx = self.state.controlled_idx[d_s_idx];
        let half_len = self.state.format.half_length();
        let half_wid = self.state.format.half_width();
        let carrier_pos = self.state.players[c_s_idx][carrier_idx].pos;
        let carrier_vel = self.state.players[c_s_idx][carrier_idx].vel;
        let carrier_speed = carrier_vel.len();
        let carrier_facing = self.state.players[c_s_idx][carrier_idx].facing_bam;
        let carrier_forward = Vec2::from_bam(carrier_facing, Fp::ONE);
        let carrier_shielding = is_pace_control_bits(
            self.state.prev_buttons[c_s_idx],
            self.state.dual_map_controls[c_s_idx],
        );
        let carrier_drib = self.state.players[c_s_idx][carrier_idx].attributes.dribbling as i64;
        let ball_xy = self.state.ball.pos.xy();
        let ball_z = self.state.ball.pos.z;
        let grace_active = self.state.ball.possession_grace_ticks > 0;

        let def_count = self.state.players[d_s_idx].len();

        // Layer 1, step-in. Reach belongs to the body and the action, never to the controller
        // (FIFA 10-12 has no user reach bonus; FC 27's manual-vs-AI reach split applies only to
        // its Competitive mode): docs/body-contact-and-jostling.md, "One body".
        // - Active step-in: the side's controlled player holding Jockey/Contain (the user's pad or
        //   the CPU's virtual user, which presses the same buttons) reaches
        //   `STEP_IN_REACH_MM` scaled by Standing Tackle ([`defensive_reach_mm`]).
        // - Only the designated pressing teammate may step onto an exposed touch.
        //   He cannot bypass shielding, possession protection or the ball-side checks.
        //   Other teammates retain their passive reach.
        let presser = self.state.teammate_contain_idx[d_s_idx]
            .or_else(|| crate::ai::committed_presser(&self.state, def_side));
        let exposed = ball_xy.dist(carrier_pos) >= Fp::from_milli(470);
        let level = crate::ai::level_profile(crate::ai::side_ai_level(&self.state, def_side));
        let side_jockey_held = (self.state.prev_buttons[d_s_idx] & (BTN_JOCKEY | BTN_CONTAIN)) != 0;
        for d_idx in 0..def_count {
            let is_active_step_in = d_idx == def_ctrl_idx && side_jockey_held;
            if grace_active && !is_active_step_in {
                continue;
            }
            if !is_active_step_in && carrier_shielding {
                continue;
            }
            let def_p = &self.state.players[d_s_idx][d_idx];
            if !def_p.can_control_ball()
                || !matches!(def_p.action, PlayerActionState::Normal)
                || ball_z > def_p.z + Fp::from_milli(520)
            {
                continue;
            }
            let dist_ball = def_p.pos.dist(ball_xy);
            let teammate_step = Some(d_idx) == presser && d_idx != def_ctrl_idx && d_idx != 0
                && exposed && dist_ball <= Fp::from_milli(STEP_IN_REACH_MM + 20)
                && Vec2::from_bam(def_p.facing_bam, Fp::ONE)
                    .dot((ball_xy - def_p.pos).normalize_or_zero()) >= Fp::HALF
                && self.state.players[d_s_idx].iter().enumerate().skip(1).any(|(j, cover)| {
                    j != d_idx && !cover.sent_off && cover.can_control_ball()
                        && (cover.pos.x - carrier_pos.x).to_milli() * def_side.attack_sign(self.state.second_half_swapped()) < 0
                        && (cover.pos.y - carrier_pos.y).abs() < Fp::from_int(9)
                });
            let intercept_r = Fp::from_milli(if teammate_step {
                // Lower levels react later to a loose touch, with no extra reach at Legendary.
                defensive_reach_mm(STEP_IN_REACH_MM, def_p.attributes.tackling)
                    - (level.cp_react_ticks as i64 - 3).max(0) * 10
            } else if is_active_step_in {
                defensive_reach_mm(STEP_IN_REACH_MM, def_p.attributes.tackling)
            } else {
                PASSIVE_CLAIM_REACH_MM
            });
            if dist_ball > intercept_r {
                continue;
            }
            let dist_carrier = def_p.pos.dist(carrier_pos);
            // Must be strictly ball-side (cannot phase through a shielding carrier's back!)
            if dist_ball + Fp::from_milli(65) >= dist_carrier {
                continue;
            }
            let def_fwd = Vec2::from_bam(def_p.facing_bam, Fp::ONE);
            let to_ball = (ball_xy - def_p.pos).normalize_or_zero();
            if dist_ball > Fp::from_milli(180) && def_fwd.dot(to_ball) < Fp::from_milli(-120) {
                continue;
            }
            // Active SkillMove beats passive step-in!
            if matches!(
                self.state.players[c_s_idx][carrier_idx].action,
                PlayerActionState::SkillMove { .. }
            ) {
                continue;
            }

            let def_id = def_p.footballer_id.clone();
            let def_name = def_p.name.clone();
            let def_pos_now = def_p.pos;
            let def_vel = def_p.vel;
            let away_from_carrier = {
                let sep = def_pos_now - carrier_pos;
                if sep.len() > Fp::from_milli(40) {
                    sep.normalize_or_zero()
                } else {
                    def_fwd
                }
            };
            let escape_dir = (def_fwd.scale(Fp::from_milli(650))
                + away_from_carrier.scale(Fp::from_milli(350)))
            .normalize_or_zero();
            let carry_step = def_pos_ahead(def_pos_now, escape_dir, 420);

            self.state.player_stats[d_s_idx][d_idx].tackles_won += 1;
            // EA FC 26 Anti-Tackleback + FIFA 23 Dispossessed Input Clear:
            self.state.players[c_s_idx][carrier_idx].action =
                PlayerActionState::Cooldown { ticks_left: 30 };
            self.state.players[c_s_idx][carrier_idx].vel =
                carrier_vel.scale(Fp::from_milli(340)) - away_from_carrier.scale(Fp::from_milli(950));
            self.state.players[c_s_idx][carrier_idx].pos =
                (carrier_pos - away_from_carrier.scale(Fp::from_milli(220))).clamp_box(half_len, half_wid);
            self.state.input_buffer[c_s_idx] = None;
            self.state.players[d_s_idx][d_idx].run_boost_ticks =
                self.state.players[d_s_idx][d_idx].run_boost_ticks.max(16);
            self.state.ball.owner = Some((def_side, d_idx));
            self.state.ball.possession_grace_ticks = 12;
            self.state.ball.kicker_lockout = None;
            self.state.ball.dribble_touch_cd = 6;
            self.state.ball.pos.x = carry_step.x;
            self.state.ball.pos.y = carry_step.y;
            self.state.ball.pos.z = Fp::ZERO;
            self.state.ball.vel = Vec3::new(
                def_vel.x.mul(Fp::from_milli(780)) + escape_dir.x.mul(Fp::from_milli(1_950)),
                def_vel.y.mul(Fp::from_milli(780)) + escape_dir.y.mul(Fp::from_milli(1_950)),
                Fp::ZERO,
            );
            if d_idx != 0 {
                self.state.controlled_idx[d_s_idx] = d_idx;
            }
            self.state.manual_switch_lock[d_s_idx] = 0;
            self.set_last_touch(def_side, d_idx);
            self.state.ball.offside_team = None;
            self.state.ball.offside_mask = 0;
            self.state.ball.deliberate_foot_backpass = None;
            self.state.ball.pending_shot_on_target = None;
            self.state.restart_touch_state = None;
            self.state.ball.pass_in_flight = None;
            self.state.ball.assist_candidate = None;
            self.emit_event(
                MatchEventType::Tackle,
                def_side,
                Some(def_id),
                None,
                format!("{def_name} steps in to win the ball"),
            );
            return;
        }

        // Layer 2 & 3: Assisted Standing Boot-Capsule Tackle & Sweeping Segment Slide Tackle
        for d_idx in 0..def_count {
            let def_action = self.state.players[d_s_idx][d_idx].action;
            let def_pos = self.state.players[d_s_idx][d_idx].pos;
            let def_z = self.state.players[d_s_idx][d_idx].z;
            let def_vel = self.state.players[d_s_idx][d_idx].vel;
            let def_facing = self.state.players[d_s_idx][d_idx].facing_bam;
            let def_fwd = Vec2::from_bam(def_facing, Fp::ONE);
            // One standing-tackle boot reach for every body, scaled by Standing Tackle.
            let stand_boot_r = Fp::from_milli(defensive_reach_mm(
                STAND_TACKLE_BOOT_REACH_MM,
                self.state.players[d_s_idx][d_idx].attributes.tackling,
            ));

            let (is_slide, contact_dist_ball, hit_man_before_ball, clipped_man) = match def_action {
                PlayerActionState::Tackling { ticks_left } if ticks_left >= 4 => {
                    let to_ball_vec = ball_xy - def_pos;
                    let raw_dist_ball = to_ball_vec.len();
                    let dist_carrier = def_pos.dist(carrier_pos);
                    if raw_dist_ball > Fp::from_milli(1_260) && dist_carrier > Fp::from_milli(640) {
                        continue;
                    }
                    let ball_in_vert_reach = ball_z <= def_z + Fp::from_milli(680);
                    let boot_to_ball = if ball_in_vert_reach {
                        let cone_align = if raw_dist_ball > Fp::from_milli(180) {
                            def_fwd.dot(to_ball_vec.normalize_or_zero())
                        } else {
                            Fp::ONE
                        };
                        if cone_align >= Fp::from_milli(240) {
                            let boot_pos = def_pos + def_fwd.scale(Fp::from_milli(550));
                            boot_pos.dist(ball_xy).min(raw_dist_ball)
                        } else {
                            Fp::from_int(99)
                        }
                    } else {
                        Fp::from_int(99)
                    };
                    if boot_to_ball > stand_boot_r && dist_carrier > Fp::from_milli(620) {
                        continue;
                    }
                    let def_to_c = (carrier_pos - def_pos).normalize_or_zero();
                    let def_to_b = to_ball_vec.normalize_or_zero();
                    let body_blocking = if !ball_in_vert_reach || boot_to_ball > stand_boot_r {
                        dist_carrier <= Fp::from_milli(620)
                            && def_fwd.dot(def_to_c) >= Fp::from_milli(350)
                    } else {
                        dist_carrier + Fp::from_milli(130) < raw_dist_ball
                            && def_to_c.dot(def_to_b) > Fp::from_milli(680)
                    };
                    if boot_to_ball > stand_boot_r && !body_blocking {
                        continue;
                    }
                    (false, boot_to_ball, body_blocking, dist_carrier <= Fp::from_milli(720))
                }
                PlayerActionState::Sliding { ticks_left, dir } if ticks_left >= 5 => {
                    let seg_a = def_pos - dir.scale(Fp::from_milli(120));
                    let seg_b = def_pos + dir.scale(Fp::from_milli(1_120));
                    let (d_ball_xy, t_ball) = point_to_segment_dist_and_t(ball_xy, seg_a, seg_b);
                    let d_ball = if ball_z <= Fp::from_milli(420) {
                        d_ball_xy
                    } else {
                        Fp::from_int(99)
                    };
                    let (d_man, t_man) = point_to_segment_dist_and_t(carrier_pos, seg_a, seg_b);
                    if d_ball > Fp::from_milli(540) && d_man > Fp::from_milli(520) {
                        continue;
                    }
                    let man_first = d_man <= Fp::from_milli(520)
                        && (d_ball > Fp::from_milli(510) || t_man + Fp::from_milli(160) < t_ball);
                    (true, d_ball, man_first, d_man <= Fp::from_milli(560))
                }
                _ => continue,
            };

            // Active SkillMove carrier can evade a lunging tackle based on dribbling skill
            if matches!(
                self.state.players[c_s_idx][carrier_idx].action,
                PlayerActionState::SkillMove { .. }
            ) {
                let evade_pct = (50 + (carrier_drib as u32) / 2).min(92);
                if self.state.rng.chance_percent(evade_pct) {
                    self.state.players[d_s_idx][d_idx].action =
                        PlayerActionState::Cooldown { ticks_left: 16 };
                    continue;
                }
            }

            let tackle_skill = self.state.players[d_s_idx][d_idx].attributes.tackling as u32;
            let def_id = self.state.players[d_s_idx][d_idx].footballer_id.clone();
            let def_name = self.state.players[d_s_idx][d_idx].name.clone();

            let def_to_carrier = (carrier_pos - def_pos).normalize_or_zero();
            let from_behind = def_to_carrier.dot(carrier_forward) > Fp::from_milli(480);

            // The referee judges the tackle contact (Law 12: careless / reckless / excessive force).
            // A follow-through on the man after the ball counts only if the tackle reached the ball.
            let judged_contact = hit_man_before_ball || (clipped_man && contact_dist_ball <= stand_boot_r);
            if judged_contact {
                if let Some(grade) = self.judge_tackle_contact(
                    def_side,
                    d_idx,
                    carrier_side,
                    carrier_idx,
                    is_slide,
                    hit_man_before_ball,
                    clipped_man,
                ) {
                    self.award_foul(FoulCall {
                        offender: (def_side, d_idx),
                        victim: (carrier_side, carrier_idx),
                        offence: if is_slide { Offence::SlideTackle } else { Offence::Tackle },
                        grade: Some(grade),
                        pos: carrier_pos,
                    });
                    return;
                }
            }

            if !is_slide && hit_man_before_ball && (carrier_shielding || from_behind) {
                self.state.players[d_s_idx][d_idx].action =
                    PlayerActionState::Cooldown { ticks_left: 14 };
                continue;
            }

            if contact_dist_ball > stand_boot_r {
                continue;
            }

            // Clean Physical Dispossession!
            self.state.player_stats[d_s_idx][d_idx].tackles_won += 1;
            self.state.manual_switch_lock[d_s_idx] = 0;
            // FIFA 23: dispossessed carrier never executes an unrequested buffered action after losing the ball!
            self.state.input_buffer[c_s_idx] = None;
            self.state.ball.kicker_lockout = None;

            // FIFA 22 *Possession-Style Tackles*: close body-range tackles (`<= 420mm`) or standing tackles against slower carriers (`< 5.2 m/s`)
            // cleanly hook possession, while outstretched lunges against sprinting carriers (`> 420mm`, `>= 5.2 m/s`) poke the ball loose!
            let clean_hook = (!is_slide
                && !hit_man_before_ball
                && ((contact_dist_ball <= Fp::from_milli(420)
                    && (carrier_speed < Fp::from_milli(6_600)
                        || (tackle_skill as i64) >= carrier_drib))
                    || (contact_dist_ball <= stand_boot_r
                        && carrier_speed < Fp::from_milli(5_200))))
                || (is_slide
                    && contact_dist_ball <= Fp::from_milli(380)
                    && !hit_man_before_ball
                    && def_vel.len() < Fp::from_milli(5_800));

            if clean_hook {
                self.state.players[d_s_idx][d_idx].action = PlayerActionState::Cooldown {
                    ticks_left: if is_slide { 8 } else { 2 },
                };
                self.state.players[d_s_idx][d_idx].run_boost_ticks =
                    self.state.players[d_s_idx][d_idx].run_boost_ticks.max(16);

                let away_from_carrier = {
                    let sep = def_pos - carrier_pos;
                    if sep.len() > Fp::from_milli(40) {
                        sep.normalize_or_zero()
                    } else {
                        def_fwd
                    }
                };
                // Stumble gate (FC 27 off-balance rule): a heavy crash only floors a carrier whose
                // Balance (agility/strength proxy) does not out-class the tackler's Strength.
                let heavy_crash = clipped_man
                    && (def_vel - carrier_vel).len() > Fp::from_milli(6_800)
                    && !carrier_keeps_balance(
                        &self.state.players[c_s_idx][carrier_idx].attributes,
                        &self.state.players[d_s_idx][d_idx].attributes,
                    );
                // EA FC 26 Anti-Tackleback: pronounced post-tackle reaction + physical separation!
                self.state.players[c_s_idx][carrier_idx].action = if heavy_crash {
                    PlayerActionState::Stumbled { ticks_left: 22 }
                } else {
                    PlayerActionState::Cooldown { ticks_left: 30 }
                };
                self.state.players[c_s_idx][carrier_idx].vel =
                    carrier_vel.scale(Fp::from_milli(340)) - away_from_carrier.scale(Fp::from_milli(900));
                self.state.players[c_s_idx][carrier_idx].pos =
                    (carrier_pos - away_from_carrier.scale(Fp::from_milli(220))).clamp_box(half_len, half_wid);

                let escape_dir = (def_fwd.scale(Fp::from_milli(650))
                    + away_from_carrier.scale(Fp::from_milli(350)))
                .normalize_or_zero();
                let hook_xy = def_pos_ahead(def_pos, escape_dir, 430);
                let hook_vel = def_vel.scale(Fp::from_milli(760))
                    + escape_dir.scale(Fp::from_milli(2_150));
                self.state.ball.owner = Some((def_side, d_idx));
                self.state.ball.possession_grace_ticks = 12;
                self.state.ball.dribble_touch_cd = 6;
                self.state.ball.pos.x = hook_xy.x;
                self.state.ball.pos.y = hook_xy.y;
                self.state.ball.pos.z = Fp::ZERO;
                self.state.ball.vel = Vec3::new(hook_vel.x, hook_vel.y, Fp::ZERO);
                if d_idx != 0 {
                    self.state.controlled_idx[d_s_idx] = d_idx;
                }
                self.state.ball.offside_team = None;
                self.state.ball.offside_mask = 0;
            } else {
                // FIFA 20 / FIFA 22 *Controlled Tackling* (*Tackle-to-Teammate*):
                // Bias loose tackle angle & speed toward an open teammate / infield so tackles NEVER blast out of touch!
                self.state.players[d_s_idx][d_idx].action = PlayerActionState::Cooldown {
                    ticks_left: if is_slide { 14 } else { 9 },
                };
                // Stumble only in "appropriate situations": a slide that clips the man from behind,
                // or at a real speed differential against a carrier who cannot keep his balance.
                let slide_floors = is_slide
                    && clipped_man
                    && (from_behind
                        || ((def_vel - carrier_vel).len() > Fp::from_milli(4_000)
                            && !carrier_keeps_balance(
                                &self.state.players[c_s_idx][carrier_idx].attributes,
                                &self.state.players[d_s_idx][d_idx].attributes,
                            )));
                self.state.players[c_s_idx][carrier_idx].action = if slide_floors {
                    PlayerActionState::Stumbled { ticks_left: 22 }
                } else {
                    PlayerActionState::Cooldown { ticks_left: 28 }
                };
                let push_out = {
                    let d = ball_xy - def_pos;
                    if d.len() > Fp::from_milli(40) {
                        d.normalize_or_zero()
                    } else {
                        def_fwd
                    }
                };
                let raw_poke = (def_fwd.scale(Fp::from_milli(580)) + push_out.scale(Fp::from_milli(420)))
                    .normalize_or_zero();

                let mut best_mate_dir: Option<(Vec2, Fp)> = None;
                let mut best_mate_sc = Fp::from_int(-999_999);
                for (m_idx, mate) in self.state.players[d_s_idx].iter().enumerate().skip(1) {
                    if m_idx == d_idx || mate.sent_off {
                        continue;
                    }
                    let rel = mate.pos - ball_xy;
                    let d = rel.len();
                    if d < Fp::from_milli(2_500) || d > Fp::from_milli(19_000) {
                        continue;
                    }
                    let dir_m = rel.normalize_or_zero();
                    let align = dir_m.dot(raw_poke);
                    if align < Fp::from_milli(-220) {
                        continue;
                    }
                    let sc = align.mul(Fp::from_int(24)) - d.mul(Fp::from_milli(240));
                    if sc > best_mate_sc {
                        best_mate_sc = sc;
                        best_mate_dir = Some((dir_m, d));
                    }
                }

                let mut poke_dir = if let Some((m_dir, _)) = best_mate_dir {
                    (m_dir.scale(Fp::from_milli(620)) + raw_poke.scale(Fp::from_milli(380)))
                        .normalize_or_zero()
                } else {
                    // Bias inward away from touchlines when near the sideline
                    let def_att_sign = def_side.attack_sign(self.state.second_half_swapped());
                    let infield = Vec2::new(
                        Fp::from_milli(def_att_sign * 500),
                        -ball_xy.y.clamp(Fp::from_milli(-8_000), Fp::from_milli(8_000)).mul(Fp::from_milli(85)),
                    )
                    .normalize_or_zero();
                    (raw_poke.scale(Fp::from_milli(650)) + infield.scale(Fp::from_milli(350)))
                        .normalize_or_zero()
                };
                // Hard touchline safety guard: if within 4.5m of sideline, clamp outward Y component!
                if ball_xy.y.abs() > half_wid - Fp::from_milli(4_500) {
                    let out_sign = if ball_xy.y >= Fp::ZERO { Fp::ONE } else { Fp::NEG_ONE };
                    if poke_dir.y.mul(out_sign) > Fp::from_milli(-150) {
                        let px = if poke_dir.x >= Fp::ZERO {
                            Fp::from_milli(880)
                        } else {
                            Fp::from_milli(-880)
                        };
                        poke_dir = Vec2::new(px, (-out_sign).mul(Fp::from_milli(460)))
                            .normalize_or_zero();
                    }
                }

                let poke_spd = if let Some((_, m_dist)) = best_mate_dir {
                    (Fp::from_milli(3_800) + m_dist.mul(Fp::from_milli(120)))
                        .clamp(Fp::from_milli(4_100), Fp::from_milli(5_600))
                } else if is_slide {
                    Fp::from_milli(4_900)
                } else {
                    Fp::from_milli(4_300)
                };
                let nudged = (ball_xy + poke_dir.scale(Fp::from_milli(340)))
                    .clamp_box(half_len - Fp::from_milli(400), half_wid - Fp::from_milli(400));
                self.state.ball.owner = None;
                self.state.ball.kicker_lockout = Some((carrier_side, carrier_idx, 20));
                self.state.ball.pos.x = nudged.x;
                self.state.ball.pos.y = nudged.y;
                self.state.ball.pos.z = ball_z.min(Fp::from_milli(380));
                self.state.ball.vel = Vec3::new(
                    poke_dir.x.mul(poke_spd),
                    poke_dir.y.mul(poke_spd),
                    Fp::from_milli(if is_slide { 280 } else { 120 }),
                );
                self.state.ball.spin_top = Fp::from_milli(-380);
                self.snapshot_offside_mask(def_side, d_idx);
            }

            self.set_last_touch(def_side, d_idx);
            self.state.ball.deliberate_foot_backpass = None;
            self.state.ball.pending_shot_on_target = None;
            self.state.restart_touch_state = None;
            self.state.ball.pass_in_flight = None;
            self.state.ball.assist_candidate = None;

            self.emit_event(
                MatchEventType::Tackle,
                def_side,
                Some(def_id),
                None,
                format!(
                    "{def_name} {}",
                    if clean_hook { "wins clean tackle" } else { "pokes the ball away" }
                ),
            );
            return;
        }
    }

    // =================================================================================
    // Referee (Law 5, Law 12; `referee.rs`, `docs/referee-and-laws.md`)
    // =================================================================================

    /// Test helper kept from the old two-roll referee: a careless (or, for a slide from behind,
    /// reckless) tackle by `fouler_idx` on `victim_idx`.
    #[cfg(test)]
    fn handle_foul(
        &mut self,
        fouling_side: TeamSide,
        fouler_idx: usize,
        victim_side: TeamSide,
        victim_idx: usize,
        is_slide: bool,
        from_behind: bool,
    ) {
        let pos = self.state.players[victim_side.index()][victim_idx].pos;
        self.award_foul(FoulCall {
            offender: (fouling_side, fouler_idx),
            victim: (victim_side, victim_idx),
            offence: if is_slide { Offence::SlideTackle } else { Offence::Tackle },
            grade: Some(if is_slide && from_behind { FoulGrade::Reckless } else { FoulGrade::Careless }),
            pos,
        });
    }

    /// Applies a referee call as if the referee had judged it this tick: the same sanctions,
    /// restart, DOGSO / SPA test and advantage as a call from contact (scripted scenarios and
    /// tests; the match itself only calls fouls through the referee pass and the tackle resolver).
    #[doc(hidden)]
    pub fn referee_whistle(
        &mut self,
        offender: (TeamSide, usize),
        victim: (TeamSide, usize),
        offence: Offence,
        grade: Option<FoulGrade>,
        pos: Vec2,
    ) {
        self.award_foul(FoulCall { offender, victim, offence, grade, pos });
    }

    /// `pos` lies inside the penalty area `side` defends.
    fn in_own_penalty_area(&self, side: TeamSide, pos: Vec2) -> bool {
        let half_len = self.state.format.half_length();
        let goal_x = Fp::from_milli(-side.attack_sign(self.state.second_half_swapped()) * half_len.to_milli());
        (pos.x - goal_x).abs() <= self.state.format.penalty_box_depth()
            && pos.y.abs() <= self.state.format.penalty_box_half_width()
    }

    /// One referee pass per open-play tick, after the contact resolver: Rush sin bins, the
    /// keeper's 8-second count, then every contact and near-miss episode (`referee::scan_contacts`).
    fn referee_pass(&mut self, pre: &PreTick) {
        if !matches!(self.state.phase, MatchPhase::OpenPlay) {
            self.state.referee.episodes.clear();
            return;
        }
        self.step_sin_bins();
        // A tackle is judged once: forget the flag once the player is no longer tackling.
        for s in 0..2 {
            let mut mask = self.state.referee.tackle_judged[s];
            if mask != 0 {
                for (i, p) in self.state.players[s].iter().enumerate().take(16) {
                    if !matches!(p.action, PlayerActionState::Tackling { .. } | PlayerActionState::Sliding { .. }) {
                        mask &= !(1_u16 << i);
                    }
                }
                self.state.referee.tackle_judged[s] = mask;
            }
        }
        if self.check_keeper_handling_time() {
            return;
        }
        if !self.state.rules.fouls_enabled {
            self.state.referee.episodes.clear();
            return;
        }
        let mut diag = self.state.referee.diag;
        let prev = core::mem::take(&mut self.state.referee.episodes);
        let scan = crate::referee::scan_contacts(&self.state, pre, &prev, &mut diag);
        self.state.referee.diag = diag;
        self.state.referee.episodes = scan.episodes;
        let referee = self.state.rules.referee;
        for c in scan.candidates {
            let op = &self.state.players[c.offender.0.index()][c.offender.1];
            let vp = &self.state.players[c.victim.0.index()][c.victim.1];
            let attrs = Attrs {
                aggression: op.attributes.aggression(),
                tackling: op.attributes.tackling,
                victim_balance: vp.attributes.balance(),
            };
            let (foul, grade) = match c.offence {
                // Second-list offence: no manner test, an indirect free kick.
                Offence::Impeding => (true, None),
                // A keeper holding the ball cannot be challenged at all; the manner sets the card.
                Offence::ChallengeOnKeeper => (
                    true,
                    Some(judge_contact(&c, attrs, &referee, &mut self.state.rng).unwrap_or(FoulGrade::Careless)),
                ),
                _ => {
                    let g = judge_contact(&c, attrs, &referee, &mut self.state.rng);
                    (g.is_some(), g)
                }
            };
            if foul {
                self.award_foul(FoulCall {
                    offender: c.offender,
                    victim: c.victim,
                    offence: c.offence,
                    grade,
                    pos: c.contact_pos,
                });
                self.state.referee.episodes.clear();
                return;
            }
        }
    }

    /// Judges a tackle contact from `resolve_tackles` once per tackle. `Some(grade)` = foul.
    #[allow(clippy::too_many_arguments)]
    fn judge_tackle_contact(
        &mut self,
        def_side: TeamSide,
        d_idx: usize,
        carrier_side: TeamSide,
        carrier_idx: usize,
        is_slide: bool,
        man_first: bool,
        clipped_man: bool,
    ) -> Option<FoulGrade> {
        if !self.state.rules.fouls_enabled || (!man_first && !clipped_man) || d_idx >= 16 {
            return None;
        }
        let d_s = def_side.index();
        if self.state.referee.tackle_judged[d_s] & (1_u16 << d_idx) != 0 {
            return None;
        }
        self.state.referee.tackle_judged[d_s] |= 1_u16 << d_idx;
        let dp = &self.state.players[d_s][d_idx];
        let cp = &self.state.players[carrier_side.index()][carrier_idx];
        let to_def = (dp.pos - cp.pos).normalize_or_zero();
        let facts = TackleFacts {
            slide: is_slide,
            man_first,
            clipped_man,
            late: cp.pos.dist(self.state.ball.pos.xy()) > Fp::from_milli(crate::referee::PLAYING_DISTANCE_MM),
            bearing: Bearing::of(to_def, Vec2::from_bam(cp.facing_bam, Fp::ONE)),
            closing_mm_s: (dp.vel - cp.vel).dot(Vec2::ZERO - to_def).to_milli().max(0),
            attrs: Attrs {
                aggression: dp.attributes.aggression(),
                tackling: dp.attributes.tackling,
                victim_balance: cp.attributes.balance(),
            },
        };
        let referee = self.state.rules.referee;
        let mut diag = self.state.referee.diag;
        let grade = crate::referee::judge_tackle(&facts, &referee, &mut self.state.rng, &mut diag);
        self.state.referee.diag = diag;
        grade
    }

    /// Push-and-pull on the carrier (the sim's holding action): an offence when it materially
    /// impedes him (PGMOL: "sustained and impactful holding", "clear impact on the opponent's
    /// movement"); mutual side-by-side jostling plays on.
    fn judge_holding(&mut self, side: TeamSide, idx: usize, victim_idx: usize, from_dead_behind: bool) -> bool {
        self.state.referee.diag.holds += 1;
        let h = self.state.players[side.index()][idx].attributes;
        let v = self.state.players[side.opponent().index()][victim_idx].attributes;
        let impact = 50 + (h.strength as i64 - v.strength as i64) / 2 + (h.aggression() as i64 - 50) / 2
            - (v.balance() as i64 - 50) / 2
            + if from_dead_behind { HOLD_FROM_BEHIND } else { -HOLD_FROM_SIDE };
        let line = HOLD_IMPACT_LINE * self.state.rules.referee.foul_strictness.threshold_milli() / 1_000;
        let judged = if (impact - line).abs() <= 15 {
            impact + i64::from(self.state.rng.range_i32(-15, 15))
        } else {
            impact
        };
        judged >= line
    }

    /// IFAB considerations for the tactical effect of an offence against `victim`: distance to
    /// goal, general direction of play, likelihood of keeping or gaining control of the ball,
    /// location and number of defenders (Law 12, 2026/27).
    fn tactical_impact(&self, offender: (TeamSide, usize), victim: (TeamSide, usize)) -> Tactical {
        let st = &self.state;
        let (vs, vi) = victim;
        let (fs, fi) = offender;
        let half_len = st.format.half_length().to_milli();
        let sign = vs.attack_sign(st.second_half_swapped());
        let goal = Vec2::from_milli(sign * half_len, 0);
        let vp = &st.players[vs.index()][vi];
        let ball_xy = st.ball.pos.xy();
        // Likelihood of keeping or gaining control of the ball.
        let has_ball = st.ball.owner == Some((vs, vi));
        let receiving = st
            .ball
            .pass_in_flight
            .as_ref()
            .is_some_and(|pf| pf.team == vs && pf.intended_receiver_idx == vi);
        let near_loose = st.ball.owner.is_none()
            && vp.pos.dist(ball_xy) <= Fp::from_milli(2_500)
            && st.ball.last_touch_team == Some(vs);
        if !(has_ball || receiving || near_loose) {
            return Tactical::None;
        }
        // General direction of play: the victim's movement is toward the offender's goal.
        let to_goal = (goal - vp.pos).normalize_or_zero();
        let dir = if vp.vel.len() >= Fp::from_milli(1_500) {
            vp.vel.normalize_or_zero()
        } else {
            Vec2::from_bam(vp.facing_bam, Fp::ONE)
        };
        if dir.dot(to_goal) < Fp::from_milli(500) {
            return Tactical::None;
        }
        // Location and number of defenders: outfield defenders (not the offender) goal-side of
        // the victim, inside a cone toward goal. The keeper alone does not prevent a DOGSO.
        let v_dist = vp.pos.dist(goal);
        let goal_side = st.players[fs.index()]
            .iter()
            .enumerate()
            .skip(1)
            .filter(|&(i, p)| {
                if i == fi || p.sent_off {
                    return false;
                }
                let rel = p.pos - vp.pos;
                p.pos.dist(goal) + Fp::from_milli(1_000) < v_dist
                    && rel.dot(to_goal) >= rel.len().mul(Fp::from_milli(600))
            })
            .count();
        let progress = vp.pos.x.to_milli() * sign;
        let box_depth = st.format.penalty_box_depth();
        if goal_side == 0 && v_dist <= box_depth.mul(Fp::from_int(2)) {
            return Tactical::DeniedGoalScoringOpportunity;
        }
        // A promising attack: at most a tenth of the defending outfield goal-side of the victim
        // (one of ten in 11v11, none of Rush's four).
        let spa_defenders = st.format.outfield_per_side() / 10;
        if progress > 0 && goal_side as i64 <= spa_defenders {
            return Tactical::StoppedPromisingAttack;
        }
        Tactical::None
    }

    /// Law 5 advantage: the non-offending team keeps or wins the ball in a promising position;
    /// not for a sending-off offence or a second caution unless there is a clear chance to score;
    /// inside the penalty area only when the attacker can still shoot.
    fn advantage_possible(&self, fc: &FoulCall, card: Option<CardKind>, in_box: bool) -> bool {
        let st = &self.state;
        if fc.offence == Offence::KeeperHandlingTime {
            return false;
        }
        let referee = st.rules.referee;
        let (vs, _) = fc.victim;
        let (fs, fi) = fc.offender;
        let half_len = st.format.half_length().to_milli();
        let sign = vs.attack_sign(st.second_half_swapped());
        let goal = Vec2::from_milli(sign * half_len, 0);
        let owner = st.ball.owner;
        let victim_has_ball = owner.is_some_and(|(s, _)| s == vs);
        let shoot_range = st.format.penalty_box_depth() + Fp::from_milli(4_000);
        let clear_chance = victim_has_ball
            && owner.is_some_and(|(s, i)| i != 0 && st.players[s.index()][i].pos.dist(goal) <= shoot_range);
        let would_dismiss = card == Some(CardKind::Red)
            || (card == Some(CardKind::Yellow) && st.players[fs.index()][fi].yellow_cards >= 1);
        if would_dismiss && !clear_chance {
            return false;
        }
        if in_box {
            return clear_chance;
        }
        let progress_pm = fc.pos.x.to_milli() * sign * 1_000 / half_len.max(1);
        if progress_pm < referee.advantage.min_progress_permille() {
            return false;
        }
        if victim_has_ball {
            return true;
        }
        if owner.is_none() {
            let v_t = st.fastest_outfield_intercept_ticks(vs);
            let f_t = st.fastest_outfield_intercept_ticks(fs);
            return v_t <= f_t + 2 && v_t <= 36;
        }
        false
    }

    /// Sanctions and restart for a called offence (Law 12, Law 13, Law 14, Law 5 advantage).
    fn award_foul(&mut self, fc: FoulCall) {
        // An earlier advantage window or held card ends at this stoppage: show its card now.
        self.flush_held_cards(None);
        let profile = RulesProfile::of(&self.state);
        let (fs, fi) = fc.offender;
        let (vs, vi) = fc.victim;
        let f_s = fs.index();
        let fouler_id = self.state.players[f_s][fi].footballer_id.clone();
        let fouler_name = self.state.players[f_s][fi].name.clone();
        let victim_id = self.state.players[vs.index()][vi].footballer_id.clone();
        let victim_name = self.state.players[vs.index()][vi].name.clone();
        if fc.offence != Offence::KeeperHandlingTime {
            self.state.player_stats[f_s][fi].fouls_committed += 1;
        }
        crate::referee::note_call(&mut self.state.referee.diag, fc.offence, fc.grade);

        let in_box = self.in_own_penalty_area(fs, fc.pos);
        let restart = if fc.offence == Offence::KeeperHandlingTime {
            RestartAward::CornerKick
        } else if !fc.offence.involves_contact() {
            RestartAward::IndirectFreeKick
        } else if in_box {
            RestartAward::PenaltyKick
        } else if profile.direct_free_kicks() {
            RestartAward::DirectFreeKick
        } else {
            RestartAward::IndirectFreeKick
        };
        let tactical = if fc.offence == Offence::KeeperHandlingTime {
            Tactical::None
        } else {
            self.tactical_impact(fc.offender, fc.victim)
        };
        // The card is the more serious of the physical tier and the tactical tier; in the own
        // penalty area an attempt to play the ball is discounted one step (Law 12, 2016/17 on).
        let physical = match fc.grade {
            Some(FoulGrade::Reckless) => Some(CardKind::Yellow),
            Some(FoulGrade::ExcessiveForce) => Some(CardKind::Red),
            _ => None,
        };
        let discount = restart == RestartAward::PenaltyKick && fc.offence.attempt_to_play_ball();
        let tact_card = match tactical {
            Tactical::None => None,
            Tactical::StoppedPromisingAttack => (!discount).then_some(CardKind::Yellow),
            Tactical::DeniedGoalScoringOpportunity => {
                Some(if discount { CardKind::Yellow } else { CardKind::Red })
            }
        };
        let mut card = physical.max(tact_card);
        if fi == 0 && !profile.keeper_cardable() {
            card = None;
        }
        let advantage = self.advantage_possible(&fc, card, in_box);
        // Cards for an offence played on: SPA earns none, DOGSO only a caution (Law 12).
        let held = if advantage {
            let dogso_y = (tactical == Tactical::DeniedGoalScoringOpportunity).then_some(CardKind::Yellow);
            let h = physical.max(dogso_y);
            if fi == 0 && !profile.keeper_cardable() { None } else { h }
        } else {
            None
        };
        let shown = if advantage { held } else { card };
        let call = RefereeCall {
            offence: fc.offence,
            grade: fc.grade,
            restart,
            tactical,
            advantage,
            card: shown.map(|c| if profile.sin_bin() && c == CardKind::Red { CardKind::Blue } else { c }),
            victim_id: Some(victim_id.clone()),
        };
        let manner = fc.grade.map(|g| format!(" ({})", g.label())).unwrap_or_default();
        let detail = if fc.offence == Offence::KeeperHandlingTime {
            format!("{fouler_name} holds the ball over 8 seconds — corner kick")
        } else {
            format!("Foul by {fouler_name} on {victim_name}: {}{manner}", fc.offence.label())
        };
        let ev_type = if fc.offence == Offence::KeeperHandlingTime {
            MatchEventType::KeeperEightSeconds
        } else {
            MatchEventType::Foul
        };
        self.emit_call_event(ev_type, fs, Some(fouler_id.clone()), detail, call);

        if advantage {
            self.state.players[f_s][fi].action = PlayerActionState::Cooldown { ticks_left: 24 };
            // Victim stays upright in a brief off-balance stride (`Cooldown`, no ball teleport).
            self.state.players[vs.index()][vi].action = PlayerActionState::Cooldown { ticks_left: 6 };
            let window = if in_box { ADVANTAGE_BOX_TICKS } else { self.state.rules.referee.advantage.window_ticks() };
            self.state.pending_advantage = Some(PendingAdvantage {
                victim_side: vs,
                fouling_side: fs,
                fouler_idx: fi,
                fouler_id,
                fouler_name,
                foul_pos: fc.pos,
                start_ball_x: self.state.ball.pos.x,
                ticks_left: window,
                pending_yellow: held == Some(CardKind::Yellow),
                restart_code: restart.code(),
                pending_red: held == Some(CardKind::Red),
                dogso: physical.is_none() && tactical == Tactical::DeniedGoalScoringOpportunity,
                victim_idx: vi as u8,
            });
            self.emit_event(
                MatchEventType::Advantage,
                vs,
                Some(victim_id),
                None,
                format!("Referee waves play on — advantage for {victim_name}!"),
            );
            return;
        }
        if let Some(c) = card {
            self.issue_card(fs, fi, &fouler_id, &fouler_name, c);
        }
        if restart == RestartAward::CornerKick {
            self.award_keeper_time_corner(vs, fc.pos);
        } else {
            self.restart_for_offence(restart, vs, vi, fc.pos, false);
        }
    }

    /// Restart for an offence: penalty kick, or a direct / indirect free kick where it occurred.
    fn restart_for_offence(&mut self, restart: RestartAward, victim_side: TeamSide, victim_idx: usize, pos: Vec2, called_back: bool) {
        let profile = RulesProfile::of(&self.state);
        // Rush: "free kicks and penalty kicks will be taken by the player who suffered the foul".
        let taker = (profile == RulesProfile::Rush
            && victim_idx != 0
            && !self.state.players[victim_side.index()][victim_idx].sent_off)
            .then_some(victim_idx);
        match restart {
            RestartAward::PenaltyKick => {
                let half_len = self.state.format.half_length();
                let sign = victim_side.attack_sign(self.state.second_half_swapped());
                let goal_x = Fp::from_milli(sign * half_len.to_milli());
                let pen_dist = (self.state.format.penalty_box_depth_mm * 2) / 3;
                let pen_spot = Vec2::new(goal_x - Fp::from_milli(sign * pen_dist), Fp::ZERO);
                self.emit_event(
                    MatchEventType::PenaltyKick,
                    victim_side,
                    None,
                    None,
                    if called_back { "No advantage — penalty kick".to_string() } else { "Penalty kick awarded!".to_string() },
                );
                self.setup_set_piece_with_taker(RestartKind::PenaltyKick, victim_side, pen_spot, taker);
            }
            RestartAward::CornerKick => self.award_keeper_time_corner(victim_side, pos),
            RestartAward::DirectFreeKick | RestartAward::IndirectFreeKick => {
                let indirect = restart == RestartAward::IndirectFreeKick;
                let text = match (called_back, indirect) {
                    (true, false) => "No advantage — pulled back for free kick",
                    (true, true) => "No advantage — pulled back for indirect free kick",
                    (false, false) => "Free kick awarded",
                    (false, true) => "Indirect free kick awarded",
                };
                self.emit_event(MatchEventType::FreeKick, victim_side, None, None, text.to_string());
                self.setup_set_piece_with_taker(RestartKind::FreeKick, victim_side, pos, taker);
                if indirect {
                    let t = self.state.controlled_idx[victim_side.index()];
                    self.state.restart_touch_state = Some(RestartTouchState {
                        kind: None,
                        taker_side: victim_side,
                        taker_idx: t,
                        indirect: true,
                    });
                }
            }
        }
    }

    /// Law 12 (2025/26 on): corner kick to the opponents "on the side of the field closest to the
    /// goalkeeper's position when penalised".
    fn award_keeper_time_corner(&mut self, team: TeamSide, keeper_pos: Vec2) {
        let half_len = self.state.format.half_length().to_milli();
        let half_wid = self.state.format.half_width().to_milli();
        let goal_sign = team.attack_sign(self.state.second_half_swapped());
        let y_sign = if keeper_pos.y >= Fp::ZERO { 1 } else { -1 };
        let spot = Vec2::from_milli(goal_sign * (half_len - 500), y_sign * (half_wid - 500));
        self.emit_event(MatchEventType::CornerKick, team, None, None, "Corner kick".to_string());
        self.setup_set_piece(RestartKind::CornerKick, team, spot);
    }

    /// The keeper's 8-second count (Law 12, 2025/26 on): from the moment he controls the ball
    /// with his hands, standing or not; a keeper already releasing (winding up his kick) is not
    /// penalised (PGMOL practice). Returns `true` if play was stopped.
    fn check_keeper_handling_time(&mut self) -> bool {
        let holder = [TeamSide::Home, TeamSide::Away]
            .into_iter()
            .find(|&s| crate::referee::keeper_holds(&self.state, s));
        let Some(side) = holder else {
            self.state.referee.gk_control_ticks = 0;
            return false;
        };
        self.state.referee.gk_control_ticks = self.state.referee.gk_control_ticks.saturating_add(1);
        let gk = &self.state.players[side.index()][0];
        if self.state.referee.gk_control_ticks <= crate::referee::KEEPER_HAND_LIMIT_TICKS
            || matches!(gk.action, PlayerActionState::Charging { .. })
        {
            return false;
        }
        let pos = gk.pos;
        let s = side.index();
        self.state.referee.gk_control_ticks = 0;
        self.state.referee.gk_time_offences[s] = self.state.referee.gk_time_offences[s].saturating_add(1);
        let repeated = self.state.referee.gk_time_offences[s] >= 3;
        self.award_foul(FoulCall {
            offender: (side, 0),
            victim: (side.opponent(), self.state.controlled_idx[side.opponent().index()]),
            offence: Offence::KeeperHandlingTime,
            grade: None,
            pos,
        });
        // "No disciplinary action unless the goalkeeper repeatedly commits the offence"
        // (PGMOL: corner, corner + warning, corner + caution).
        if repeated && RulesProfile::of(&self.state).keeper_cardable() {
            let fid = self.state.players[s][0].footballer_id.clone();
            let name = self.state.players[s][0].name.clone();
            self.issue_card(side, 0, &fid, &name, CardKind::Yellow);
        }
        true
    }

    /// Rush sin bins: one minute of running clock, then the player returns at his own half of the
    /// halfway line on the far touchline from the ball.
    fn step_sin_bins(&mut self) {
        if self.state.referee.sin_bin.is_empty() {
            return;
        }
        let mut returning = Vec::new();
        for sb in &mut self.state.referee.sin_bin {
            sb.ticks_left = sb.ticks_left.saturating_sub(1);
            if sb.ticks_left == 0 {
                returning.push(*sb);
            }
        }
        self.state.referee.sin_bin.retain(|sb| sb.ticks_left > 0);
        let half_wid = self.state.format.half_width();
        for sb in returning {
            let s = sb.side.index();
            let i = sb.idx as usize;
            let sign = sb.side.attack_sign(self.state.second_half_swapped());
            let y = if self.state.ball.pos.y >= Fp::ZERO {
                -(half_wid - Fp::from_milli(400))
            } else {
                half_wid - Fp::from_milli(400)
            };
            let name = self.state.players[s][i].name.clone();
            let fid = self.state.players[s][i].footballer_id.clone();
            let p = &mut self.state.players[s][i];
            p.sent_off = false;
            p.pos = Vec2::new(Fp::from_milli(-sign * 1_500), y);
            p.vel = Vec2::ZERO;
            p.action = PlayerActionState::Normal;
            if sb.reset_yellows {
                p.yellow_cards = 0;
            }
            self.emit_event(
                MatchEventType::SinBinEnd,
                sb.side,
                Some(fid),
                None,
                format!("{name} returns from the sin bin"),
            );
        }
    }

    /// Cards held for the next stoppage (an advantage window still open, or one that ensued) are
    /// shown now. `goal_for`: the stoppage is a goal for that side (a DOGSO played as advantage
    /// that ends in a goal earns no card, Law 12 2026/27).
    fn flush_held_cards(&mut self, goal_for: Option<TeamSide>) {
        if let Some(adv) = self.state.pending_advantage.take() {
            self.hold_advantage_card(&adv);
        }
        if self.state.referee.held_cards.is_empty() {
            return;
        }
        let cards = core::mem::take(&mut self.state.referee.held_cards);
        for c in cards {
            if c.dogso && goal_for == Some(c.victim_side) {
                continue;
            }
            self.issue_card(c.side, c.idx as usize, &c.footballer_id, &c.name, c.card);
        }
    }

    /// The ball went out of play while an advantage window was still open: the advantage did
    /// not ensue "at that time or within a few seconds", so the referee penalises the original
    /// offence (Law 5) instead of giving the throw-in, corner or goal kick.
    fn advantage_did_not_ensue(&mut self) -> bool {
        let Some(adv) = self.state.pending_advantage.as_ref() else {
            return false;
        };
        let restart = RestartAward::from_code(adv.restart_code);
        let (vs, vi, pos) = (adv.victim_side, adv.victim_idx as usize, adv.foul_pos);
        self.rollback_pending_shot_on_target();
        self.flush_held_cards(None);
        self.restart_for_offence(restart, vs, vi, pos, true);
        true
    }

    /// The advantage ensued (or play stopped): its card waits for the next stoppage.
    fn hold_advantage_card(&mut self, adv: &PendingAdvantage) {
        let card = if adv.pending_red {
            Some(CardKind::Red)
        } else if adv.pending_yellow {
            Some(CardKind::Yellow)
        } else {
            None
        };
        if let Some(card) = card {
            self.state.referee.held_cards.push(HeldCard {
                side: adv.fouling_side,
                idx: adv.fouler_idx.min(255) as u8,
                footballer_id: adv.fouler_id.clone(),
                name: adv.fouler_name.clone(),
                card,
                dogso: adv.dogso,
                victim_side: adv.victim_side,
            });
        }
    }

    /// Shows a card (Law 12; Rush blue cards): a second yellow is a sending-off (Laws) or a blue
    /// card (Rush); a red-card offence is a blue card in Rush; Rush keepers are exempt.
    fn issue_card(&mut self, side: TeamSide, idx_hint: usize, fid: &str, name: &str, card: CardKind) {
        let profile = RulesProfile::of(&self.state);
        let s = side.index();
        let slot = if !fid.is_empty() {
            self.state.players[s].iter().position(|p| p.footballer_id == fid)
        } else {
            (idx_hint < self.state.players[s].len()).then_some(idx_hint)
        };
        let Some(slot) = slot else {
            // Booked after being substituted off during the advantage window: archived stats only.
            if fid.is_empty() {
                return;
            }
            let mut dismissed = false;
            let mut second = false;
            if let Some(st) = self.state.player_stats_mut_by_id(side, fid) {
                if st.red_cards >= 1 {
                    return;
                }
                match card {
                    CardKind::Yellow => {
                        st.yellow_cards += 1;
                        second = st.yellow_cards >= 2;
                        if second && !profile.sin_bin() {
                            st.red_cards += 1;
                        }
                    }
                    CardKind::Red if !profile.sin_bin() => {
                        st.red_cards += 1;
                        dismissed = true;
                    }
                    _ => st.blue_cards += 1,
                }
            }
            if card == CardKind::Yellow {
                self.emit_event(MatchEventType::YellowCard, side, Some(fid.to_string()), None, format!("Yellow card for {name}"));
            }
            if (second && !profile.sin_bin()) || dismissed {
                self.emit_event(MatchEventType::RedCard, side, Some(fid.to_string()), None, format!("{name} sent off"));
            }
            return;
        };
        if self.state.players[s][slot].sent_off {
            return;
        }
        if slot == 0 && !profile.keeper_cardable() {
            return;
        }
        match card {
            CardKind::Yellow => {
                self.state.players[s][slot].yellow_cards += 1;
                self.state.player_stats[s][slot].yellow_cards += 1;
                self.emit_event(MatchEventType::YellowCard, side, Some(fid.to_string()), None, format!("Yellow card for {name}"));
                if self.state.players[s][slot].yellow_cards >= 2 {
                    if profile.sin_bin() {
                        self.sin_bin_player(side, slot, true, &format!("Second yellow — blue card for {name}, one minute in the sin bin"));
                    } else {
                        self.dismiss_player(side, slot, &format!("Second yellow — {name} sent off"));
                    }
                }
            }
            CardKind::Red | CardKind::Blue => {
                if profile.sin_bin() {
                    self.sin_bin_player(side, slot, false, &format!("Blue card for {name}, one minute in the sin bin"));
                } else {
                    self.dismiss_player(side, slot, &format!("Straight red card — {name} sent off!"));
                }
            }
        }
    }

    fn dismiss_player(&mut self, side: TeamSide, slot: usize, detail: &str) {
        let s = side.index();
        let fid = self.state.players[s][slot].footballer_id.clone();
        self.state.players[s][slot].sent_off = true;
        self.state.players[s][slot].pos = Vec2::from_milli(0, self.state.format.pitch_width_mm);
        self.state.players[s][slot].vel = Vec2::ZERO;
        self.state.player_stats[s][slot].red_cards += 1;
        self.emit_event(MatchEventType::RedCard, side, Some(fid), None, detail.to_string());
        if slot == 0 {
            self.replace_dismissed_keeper(side);
        }
    }

    fn sin_bin_player(&mut self, side: TeamSide, slot: usize, reset_yellows: bool, detail: &str) {
        let s = side.index();
        let fid = self.state.players[s][slot].footballer_id.clone();
        let p = &mut self.state.players[s][slot];
        p.sent_off = true;
        p.pos = Vec2::from_milli(0, self.state.format.pitch_width_mm);
        p.vel = Vec2::ZERO;
        p.action = PlayerActionState::Normal;
        self.state.player_stats[s][slot].blue_cards += 1;
        self.state.referee.sin_bin.push(SinBin {
            side,
            idx: slot.min(255) as u8,
            ticks_left: crate::referee::SIN_BIN_TICKS,
            reset_yellows,
        });
        self.emit_event(MatchEventType::BlueCard, side, Some(fid), None, detail.to_string());
    }

    /// The keeper (slot 0) has been sent off. With a reserve keeper on the bench and a
    /// substitution left, the most advanced outfielder makes way for him (the team plays one
    /// short); otherwise the outfielder with the best goalkeeping goes in goal.
    fn replace_dismissed_keeper(&mut self, side: TeamSide) {
        let s = side.index();
        let outfield: Vec<usize> = (1..self.state.players[s].len())
            .filter(|&i| !self.state.players[s][i].sent_off)
            .collect();
        if outfield.is_empty() {
            return;
        }
        let bench_gk = (self.state.subs_used[s] < 5)
            .then(|| {
                self.state.teams[s].substitutes.iter().position(|p| {
                    p.role == PlayerRole::Goalkeeper
                        && !self.state.archived_player_stats[s]
                            .iter()
                            .any(|st| st.footballer_id == p.footballer_id && st.red_cards > 0)
                })
            })
            .flatten();
        let half_len = self.state.format.half_length();
        let own_goal_x = Fp::from_milli(-side.attack_sign(self.state.second_half_swapped()) * half_len.to_milli());
        if let Some(b) = bench_gk {
            let off = outfield
                .iter()
                .rev()
                .copied()
                .find(|&i| self.state.players[s][i].role == PlayerRole::Forward)
                .unwrap_or(*outfield.last().unwrap_or(&1));
            let incoming = self.state.teams[s].substitutes[b].clone();
            let outgoing_keeper = self.state.teams[s].starters[0].clone();
            let off_name = self.state.players[s][off].name.clone();
            let ks = core::mem::replace(
                &mut self.state.player_stats[s][0],
                PlayerMatchStats {
                    footballer_id: incoming.footballer_id.clone(),
                    name: incoming.name.clone(),
                    team: Some(side),
                    ..PlayerMatchStats::default()
                },
            );
            self.state.archived_player_stats[s].push(ks);
            self.state.teams[s].starters[0] = incoming.clone();
            self.state.teams[s].substitutes[b] = outgoing_keeper;
            let p = &mut self.state.players[s][0];
            p.footballer_id = incoming.footballer_id.clone();
            p.name = incoming.name.clone();
            p.shirt_number = incoming.shirt_number;
            p.role = incoming.role;
            p.attributes = incoming.attributes;
            p.sent_off = false;
            p.yellow_cards = 0;
            p.stamina_permille = 1_000;
            p.pos = Vec2::new(own_goal_x, Fp::ZERO);
            p.vel = Vec2::ZERO;
            p.action = PlayerActionState::Normal;
            let q = &mut self.state.players[s][off];
            q.sent_off = true;
            q.pos = Vec2::from_milli(0, self.state.format.pitch_width_mm);
            q.vel = Vec2::ZERO;
            self.state.subs_used[s] += 1;
            self.emit_event(
                MatchEventType::Substitution,
                side,
                Some(incoming.footballer_id),
                None,
                format!("SUB: {} ON for {off_name} (keeper sent off)", incoming.name),
            );
        } else {
            let k = outfield
                .iter()
                .copied()
                .max_by_key(|&i| (self.state.players[s][i].attributes.goalkeeping, core::cmp::Reverse(i)))
                .unwrap_or(outfield[0]);
            self.state.players[s].swap(0, k);
            self.state.player_stats[s].swap(0, k);
            self.state.teams[s].starters.swap(0, k);
            self.state.players[s][0].index = 0;
            self.state.players[s][k].index = k;
            self.state.players[s][0].role = PlayerRole::Goalkeeper;
            self.state.players[s][0].pos = Vec2::new(own_goal_x, Fp::ZERO);
            self.state.players[s][0].vel = Vec2::ZERO;
            self.state.players[s][0].action = PlayerActionState::Normal;
            let name = self.state.players[s][0].name.clone();
            let fid = self.state.players[s][0].footballer_id.clone();
            self.emit_event(
                MatchEventType::Substitution,
                side,
                Some(fid),
                None,
                format!("{name} goes in goal (keeper sent off)"),
            );
        }
        let ctrl = self.state.controlled_idx[s];
        if ctrl == 0 || self.state.players[s].get(ctrl).is_none_or(|p| p.sent_off) {
            if let Some(i) = (1..self.state.players[s].len()).rev().find(|&i| !self.state.players[s][i].sent_off) {
                self.state.controlled_idx[s] = i;
            }
        }
    }

    fn emit_call_event(&mut self, event_type: MatchEventType, team: TeamSide, footballer_id: Option<String>, detail: String, call: RefereeCall) {
        self.emit_event(event_type, team, footballer_id, None, detail);
        if let Some(ev) = self.state.recorded_events.last_mut() {
            ev.call = Some(call.clone());
        }
        if let Some(ev) = self.state.pending_events.last_mut() {
            ev.call = Some(call);
        }
    }

    fn step_ball(&mut self, inputs: &[InputFrame; 2]) {
        let dt = Fp::from_ratio(1, TICKS_PER_SECOND as i64);
        let prev_pos = self.state.ball.pos;
        self.state.ball.prev_pos = prev_pos;
        self.state.ball.possession_grace_ticks =
            self.state.ball.possession_grace_ticks.saturating_sub(1);

        // Case A: Ball controlled by a player
        if let Some((side, idx)) = self.state.ball.owner {
            self.state.ball.kicker_lockout = None;
            self.state.ball.shot_launched_tick = 0;
            let p = &self.state.players[side.index()][idx];
            if p.sent_off {
                self.state.ball.owner = None;
                return;
            }
            // Goalkeeper holding caught ball
            if idx == 0 && self.state.ball.gk_hold_ticks > 0 {
                let carry_xy = p.pos + Vec2::from_bam(p.facing_bam, Fp::from_milli(420));
                self.state.ball.pos = Vec3::new(carry_xy.x, carry_xy.y, Fp::from_milli(1_150));
                self.state.ball.vel = Vec3::new(p.vel.x, p.vel.y, Fp::ZERO);
                // A keeper who caught the ball in a dive releases it only once back on his feet.
                if !p.action.is_dive_lifecycle() {
                    self.state.ball.gk_hold_ticks -= 1;
                }
                if self.state.ball.gk_hold_ticks == 0 {
                    // Auto-distribute safely to an unmarked teammate (or lofted clearance if pressed!)
                    let (gk_btn, gk_charge, gk_aim) =
                        choose_safe_gk_distribution(&self.state, side);
                    self.execute_kick(side, 0, gk_btn, gk_charge, false, false, gk_aim);
                }
                return;
            }

            // 1. Vertical aerial trap settle: if trapped above grass (chest/thigh), settle under gravity + cushioned bounce!
            let mut next_z = self.state.ball.pos.z;
            let mut next_vz = self.state.ball.vel.z;
            if next_z > Fp::ZERO || next_vz != Fp::ZERO {
                next_vz -= Fp::from_milli(9_810).mul(dt);
                next_z += next_vz.mul(dt);
                if next_z <= Fp::ZERO {
                    next_z = Fp::ZERO;
                    if next_vz < Fp::from_milli(-720) {
                        next_vz = (-next_vz).mul(Fp::from_milli(360));
                    } else {
                        next_vz = Fp::ZERO;
                    }
                }
            }

            // 2. Impulse-Based 360° Dribbling: free rolling ball between discrete rhythmic boot touches!
            let inp = inputs[side.index()];
            let drib_skill = p.attributes.dribbling as i64;
            let p_speed = p.vel.len();
            let facing_dir = Vec2::from_bam(p.facing_bam, Fp::ONE);
            let carry_dir = if p_speed > Fp::from_milli(380) {
                facing_dir
                    .lerp(p.vel.normalize_or_zero(), Fp::from_milli(480))
                    .normalize_or_zero()
            } else {
                facing_dir
            };

            let pace_control =
                is_pace_control_pressed(inp, self.state.dual_map_controls[side.index()]);
            let sprint_throttle =
                inp.sprint_throttle_permille(self.state.control_settings[side.index()].analog_sprint);
            let tight_lead = (445 - (drib_skill - 75) * 2).clamp(385, 480);

            let (touch_cd_ticks, lead_mm, max_reach_mm, touch_gain) = if pace_control {
                // Pace Control (`LT / L2`): tight sole/laces close control right at the boot
                (6_u8, 305_i64, 435_i64, Fp::from_milli(6_200))
            } else if sprint_throttle > 100 && p_speed > Fp::from_milli(3_600) {
                // Analog Sprint knock-on stride: smoothly scales push-ahead distance with RT/R2 trigger throttle!
                let lead = tight_lead + ((720 - tight_lead) * sprint_throttle) / 1_000;
                let reach = 620 + ((910 - 620) * sprint_throttle) / 1_000;
                let cd = (9 + (3 * sprint_throttle) / 1_000) as u8;
                (cd, lead, reach, Fp::from_milli(5_600))
            } else {
                // EA FC 26 Dynamic Dribbling: tighter default touch intervals (`8` ticks) for sharper responsiveness!
                (8_u8, tight_lead, 600_i64, Fp::from_milli(6_000))
            };

            let prev_ball_xy = self.state.ball.pos.xy();
            let mut vel_xy = self.state.ball.vel.xy();

            // Natural turf deceleration while ball rolls between stride touches
            let roll_decel = Fp::from_milli(1_850).mul(dt);
            let cur_spd = vel_xy.len();
            if cur_spd <= roll_decel {
                vel_xy = Vec2::ZERO;
            } else {
                vel_xy = (vel_xy - vel_xy.normalize_or_zero().scale(roll_decel)).scale(Fp::from_milli(996));
            }

            if self.state.ball.dribble_touch_cd > 0 {
                self.state.ball.dribble_touch_cd -= 1;
            }

            let rel_to_ball = prev_ball_xy - p.pos;
            let rel_dist = rel_to_ball.len();
            let align_with_carry = if rel_dist > Fp::from_milli(60) {
                rel_to_ball.normalize_or_zero().dot(carry_dir)
            } else {
                Fp::NEG_ONE
            };
            // Trigger discrete boot touch when stride cadence fires, or when cutting/turning or ball crowds the feet
            let cut_trigger = p_speed > Fp::from_milli(320) && align_with_carry < Fp::from_milli(700);
            let crowd_trigger = rel_dist < Fp::from_milli(235);
            let did_touch = self.state.ball.dribble_touch_cd == 0 || cut_trigger || crowd_trigger;
            if did_touch {
                let ideal_xy = p.pos + carry_dir.scale(Fp::from_milli(lead_mm));
                if p_speed <= Fp::from_milli(220) && rel_dist <= Fp::from_milli(440) {
                    vel_xy = (ideal_xy - prev_ball_xy).scale(Fp::from_milli(4_200));
                } else {
                    let tap_impulse = (ideal_xy - prev_ball_xy).scale(touch_gain);
                    vel_xy = p.vel.scale(Fp::from_milli(1_040)) + tap_impulse;
                    let max_tap_spd = (p_speed + Fp::from_milli(3_400)).max(Fp::from_milli(2_800));
                    vel_xy = vel_xy.clamp_len(max_tap_spd);
                }
                self.state.ball.dribble_touch_cd = touch_cd_ticks;
                self.state.ball.spin_side = Fp::ZERO;
                self.state.ball.spin_top = Fp::from_milli(520);
            }

            let mut next_xy = prev_ball_xy + vel_xy.scale(dt);

            let offset = next_xy - p.pos;
            let off_len = offset.len();
            let max_reach = Fp::from_milli(max_reach_mm);
            let min_clear = Fp::from_milli(210);
            if off_len > max_reach {
                next_xy = p.pos + offset.normalize_or_zero().scale(max_reach);
                vel_xy = (next_xy - prev_ball_xy).scale(Fp::from_int(TICKS_PER_SECOND as i32));
            } else if off_len < min_clear {
                next_xy = p.pos + carry_dir.scale(min_clear);
                vel_xy = (next_xy - prev_ball_xy).scale(Fp::from_int(TICKS_PER_SECOND as i32));
            }

            self.state.ball.vel = Vec3::new(vel_xy.x, vel_xy.y, next_vz);
            self.state.ball.pos = Vec3::new(next_xy.x, next_xy.y, next_z);
            if did_touch {
                self.set_last_touch(side, idx);
                self.snapshot_offside_mask(side, idx);
                if idx != 0 {
                    self.state.ball.deliberate_foot_backpass = Some(side);
                }
                self.state.restart_touch_state = None;
            }
            return;
        }

        // Tick down post-kick re-touch lockout while ball is free in flight!
        self.state.ball.kicker_lockout = match self.state.ball.kicker_lockout {
            Some((ls, li, left)) if left > 1 => Some((ls, li, left - 1)),
            _ => None,
        };

        // Case B: Free 3D flight / bounce / roll (shared deterministically with `ai::predict_ball_3d_at_ticks`!)
        step_free_ball_kinematics(
            &mut self.state.ball.pos,
            &mut self.state.ball.vel,
            &mut self.state.ball.spin_side,
            &mut self.state.ball.spin_top,
        );

        // Swept goalpost & crossbar collisions
        self.check_goal_frame_collisions(prev_pos);
    }

    fn check_goal_frame_collisions(&mut self, prev_pos: Vec3) {
        let half_len = self.state.format.half_length();
        let goal_half_w = self.state.format.goal_half_width();
        let goal_h = self.state.format.goal_height();
        let post_radius = Fp::from_milli(170); // ball radius (110mm) + post radius (60mm)

        for sign in [-1_i64, 1_i64] {
            let goal_x = Fp::from_milli(sign * half_len.to_milli());
            if (self.state.ball.pos.x - goal_x).abs() > Fp::from_milli(950)
                && (prev_pos.x - goal_x).abs() > Fp::from_milli(950)
            {
                continue;
            }

            // Left & right vertical posts (swept 2D segment check against `prev_pos -> pos` prevents high-speed tunneling!)
            let post_center_y = goal_half_w + Fp::from_milli(60);
            let bar_center_z = goal_h + Fp::from_milli(60);
            let mut hit_woodwork = false;
            if self.state.ball.pos.z.min(prev_pos.z) <= bar_center_z + post_radius {
                for post_y in [-post_center_y, post_center_y] {
                    let post_xy = Vec2::new(goal_x, post_y);
                    if let Some(contact_xy) = segment_circle_first_hit(
                        post_xy,
                        post_radius,
                        prev_pos.xy(),
                        self.state.ball.pos.xy(),
                    ) {
                        let delta = contact_xy - post_xy;
                        let normal = if delta.len() > Fp::from_milli(5) {
                            delta.normalize_or_zero()
                        } else {
                            (-self.state.ball.vel.xy()).normalize_or_zero()
                        };
                        let v_xy = self.state.ball.vel.xy();
                        let vn = v_xy.dot(normal);
                        if vn < Fp::ZERO {
                            let bounced = (v_xy - normal.scale(vn.mul(Fp::from_int(2))))
                                .scale(Fp::from_milli(720));
                            self.state.ball.vel.x = bounced.x;
                            self.state.ball.vel.y = bounced.y;
                            let pushed = post_xy + normal.scale(post_radius + Fp::from_milli(12));
                            self.state.ball.pos.x = pushed.x;
                            self.state.ball.pos.y = pushed.y;
                            self.state.ball.pass_in_flight = None;
                            hit_woodwork = true;
                        }
                    }
                }
            }

            // Swept cylindrical `(X, Z)` crossbar collision: top-edge grazes glance over, underside strikes rattle down!
            let max_y_span = post_center_y + post_radius;
            if self.state.ball.pos.y.abs() <= max_y_span || prev_pos.y.abs() <= max_y_span {
                let bar_xz = Vec2::new(goal_x, bar_center_z);
                let prev_xz = Vec2::new(prev_pos.x, prev_pos.z);
                let cur_xz = Vec2::new(self.state.ball.pos.x, self.state.ball.pos.z);
                if let Some(hit_xz) = segment_circle_first_hit(bar_xz, post_radius, prev_xz, cur_xz) {
                    let delta_xz = hit_xz - bar_xz;
                    let n_xz = if delta_xz.len() > Fp::from_milli(5) {
                        delta_xz.normalize_or_zero()
                    } else {
                        Vec2::new(Fp::from_int(-sign as i32), Fp::from_milli(500)).normalize_or_zero()
                    };
                    let v_xz = Vec2::new(self.state.ball.vel.x, self.state.ball.vel.z);
                    let vn = v_xz.dot(n_xz);
                    if vn < Fp::ZERO {
                        let bounced_xz = (v_xz - n_xz.scale(vn.mul(Fp::from_int(2))))
                            .scale(Fp::from_milli(690));
                        self.state.ball.vel.x = bounced_xz.x;
                        self.state.ball.vel.z = bounced_xz.y;
                        let pushed_xz = bar_xz + n_xz.scale(post_radius + Fp::from_milli(12));
                        self.state.ball.pos.x = pushed_xz.x;
                        self.state.ball.pos.z = pushed_xz.y.max(Fp::ZERO);
                        self.state.ball.pass_in_flight = None;
                        hit_woodwork = true;
                    }
                }
            }

            if hit_woodwork {
                // Woodwork rebound clears `kicker_lockout` so Penalty post-rebounds still enforce IFAB Law 14 double-touch!
                self.state.ball.kicker_lockout = None;
                let vx_in = self.state.ball.vel.x.to_milli() * sign;
                let past_line = self.state.ball.pos.x.to_milli() * sign > half_len.to_milli() + 110
                    && self.state.ball.pos.y.abs() <= goal_half_w
                    && self.state.ball.pos.z <= goal_h;
                let going_in = if past_line {
                    true
                } else if vx_in > 450 {
                    let rem_dx = (half_len.to_milli() + 110) - (self.state.ball.pos.x.to_milli() * sign);
                    if rem_dx <= 0 {
                        self.state.ball.pos.y.abs() <= goal_half_w && self.state.ball.pos.z <= goal_h
                    } else {
                        let proj_y = self.state.ball.pos.y.to_milli()
                            + (self.state.ball.vel.y.to_milli() * rem_dx) / vx_in;
                        proj_y.abs() <= goal_half_w.to_milli()
                            && (self.state.ball.pos.z <= goal_h || self.state.ball.vel.z < Fp::ZERO)
                    }
                } else {
                    false
                };
                if !going_in {
                    self.rollback_pending_shot_on_target();
                }
                let shoot_side = self.state.ball.last_touch_team.unwrap_or(TeamSide::Home);
                self.emit_event(
                    MatchEventType::Woodwork,
                    shoot_side,
                    None,
                    None,
                    "Rattles the woodwork!".to_string(),
                );
            }
        }

        // If a tentative on-target shot/rebound loses all forward momentum on the grass before crossing the line, roll back SOT!
        if self.state.ball.pending_shot_on_target.is_some()
            && self.state.ball.pos.z <= Fp::from_milli(120)
            && self.state.ball.vel.xy().len() < Fp::from_milli(250)
        {
            self.rollback_pending_shot_on_target();
        }
    }

    fn resolve_ball_contacts(&mut self, inputs: &[InputFrame; 2]) {
        if self.state.ball.owner.is_some() {
            return;
        }
        if self.resolve_grounded_keeper_body() {
            return;
        }

        let dt = Fp::from_ratio(1, TICKS_PER_SECOND as i64);
        let ball_xy = self.state.ball.pos.xy();
        let prev_ball_xy = ball_xy - self.state.ball.vel.xy().scale(dt);
        let ball_z = self.state.ball.pos.z;
        let ball_speed = self.state.ball.vel.xy().len();
        let half_len = self.state.format.half_length();

        // Collect eligible candidates sorted deterministically by 3D distance on aerials (so higher jumpers win headers!)
        let mut candidates: Vec<(i64, TeamSide, usize)> = Vec::new();
        for side in [TeamSide::Home, TeamSide::Away] {
            for (idx, p) in self.state.players[side.index()].iter().enumerate() {
                if !p.can_control_ball() {
                    continue;
                }
                // Post-kick re-touch lockout prevents self-pass traps & Goal-Kick double-touch fouls!
                if self
                    .state
                    .ball
                    .kicker_lockout
                    .is_some_and(|(ls, li, left)| ls == side && li == idx && left > 0)
                {
                    continue;
                }
                let attack_sign = side.attack_sign(self.state.second_half_swapped());
                let own_goal_x = Fp::from_milli(-attack_sign * half_len.to_milli());
                // Hand reach follows the ball, including catches on the
                // line. A boot inside the box cannot legalise an outside catch.
                let contact = if self.state.directed_five { ball_xy } else { p.pos };
                let in_own_box = (contact.x - own_goal_x).abs()
                    <= self.state.format.penalty_box_depth()
                    && contact.y.abs() <= self.state.format.penalty_box_half_width()
                    && (!self.state.directed_five || self.state.ball.deliberate_foot_backpass != Some(side));

                let is_intended_recv = self
                    .state
                    .ball
                    .pass_in_flight
                    .as_ref()
                    .is_some_and(|pf| pf.team == side && pf.intended_receiver_idx == idx);
                let is_team_pass = self
                    .state
                    .ball
                    .pass_in_flight
                    .as_ref()
                    .is_some_and(|pf| pf.team == side && pf.passer_idx != idx);
                let is_own_team_shot = self.state.ball.shot_launched_tick > 0
                    && self.state.ball.pass_in_flight.is_none()
                    && self.state.ball.last_touch_team == Some(side)
                    && ball_speed > Fp::from_milli(14_500);

                let (horiz_r, max_z, horiz_d, sort_metric_mm) = if idx == 0 && in_own_box {
                    let gk_attr = p.attributes.goalkeeping as i64;
                    let pre_reaction = self.state.ball.shot_launched_tick > 0
                        && self.state.ball.last_touch_team == Some(side.opponent())
                        && self
                            .state
                            .tick
                            .saturating_sub(self.state.ball.shot_launched_tick)
                            < crate::ai::gk_reaction_ticks(gk_attr) as u32;
                    let (reach_r_mm, swept_d) = match p.action {
                        PlayerActionState::Diving { dir, .. } => {
                            // Swept torso-to-glove capsule: 0-1.05 m along the dive plus the hand-and-ball
                            // radius (`ai::dive_glove_radius_mm`, about 0.33 m), a fingertip reach of
                            // about 1.4 m from the centre of mass (`docs/goalkeeper-reach.md`).
                            let (d_body, _) =
                                point_to_segment_dist_and_t(p.pos, prev_ball_xy, ball_xy);
                            let mid_pt = p.pos + dir.scale(Fp::from_milli(525));
                            let (d_mid, _) =
                                point_to_segment_dist_and_t(mid_pt, prev_ball_xy, ball_xy);
                            let glove_pt = p.pos + dir.scale(Fp::from_milli(1_050));
                            let (d_glove, _) =
                                point_to_segment_dist_and_t(glove_pt, prev_ball_xy, ball_xy);
                            (crate::ai::dive_glove_radius_mm(gk_attr), d_body.min(d_mid).min(d_glove))
                        }
                        _ => {
                            let (d_seg, _) =
                                point_to_segment_dist_and_t(p.pos, prev_ball_xy, ball_xy);
                            // Before his reaction to the strike the keeper blocks only with his torso
                            // (390 mm); after it, with his hands (`530 + 2 * Goalkeeping` mm). A
                            // keeper in a spread (`ai::gk_in_spread`: set on the shooter's wind-up, or
                            // down after it) covers a low ball out to `ai::GK_SPREAD_REACH_MM` whatever
                            // the reaction to the strike.
                            let stand_r = if pre_reaction {
                                390
                            } else {
                                530 + gk_attr * 2
                            };
                            let spread = ball_z <= Fp::from_milli(crate::ai::GK_SPREAD_MAX_Z_MM)
                                && crate::ai::gk_in_spread(&self.state, side);
                            let stand_r = if spread {
                                stand_r.max(crate::ai::GK_SPREAD_REACH_MM)
                            } else {
                                stand_r
                            };
                            (stand_r, d_seg)
                        }
                    };
                    let d_min = p.pos.dist(ball_xy).min(swept_d);
                    // A chained re-dive from the ground reaches no higher than 1.0 m.
                    let reach_z_mm = if p.gk_recovery.branch == crate::state::GK_BRANCH_REDIVE {
                        REDIVE_MAX_Z_MM
                    } else {
                        2_320
                    };
                    (
                        Fp::from_milli(reach_r_mm),
                        Fp::from_milli(reach_z_mm) + p.z,
                        d_min,
                        d_min.to_milli(),
                    )
                } else {
                    let (d_seg, _) = point_to_segment_dist_and_t(p.pos, prev_ball_xy, ball_xy);
                    let d_xy = p.pos.dist(ball_xy).min(d_seg);
                    // EA FC 26 Competitive: attacking teammates duck/evade outer-edge grazes of own-team shots!
                    if is_own_team_shot && idx != 0 && d_xy > Fp::from_milli(310) {
                        continue;
                    }
                    // Reach by role in the play, never by controller: the intended receiver and his
                    // teammates of a pass in flight, then one interception reach for every other
                    // body, scaled by its defensive reading (FIFA 22: "Attributes determining how far
                    // players can reach to intercept"; FC 27 TU 1.3 trims it for low defensive
                    // attributes). FC 27's manual-vs-AI split is Competitive-only, not FIFA 10-12.
                    let reach_mm = if is_intended_recv {
                        680
                    } else if is_team_pass {
                        600
                    } else {
                        let reading = (p.attributes.tackling as i64 + p.attributes.positioning as i64) / 2;
                        defensive_reach_mm(INTERCEPT_REACH_MM, reading.clamp(0, 99) as u8)
                    };
                    // On aerial balls (`> 1.25m`), rank candidates by 3D forehead distance `(dx, dy, (p.z + 1.65m) - ball_z)`!
                    let metric = if ball_z > Fp::from_milli(1_250) {
                        let head_dz = (p.z + Fp::from_milli(1_650)) - ball_z;
                        (d_xy.mul(d_xy) + head_dz.mul(head_dz)).sqrt().to_milli()
                    } else {
                        d_xy.to_milli()
                    };
                    // A leaping outfielder meets the ball at forehead height.
                    // Do not extend a boot's interception radius up to his head.
                    let heading = self.state.directed_five && idx != 0 && p.z > Fp::from_milli(140)
                        && ball_z > Fp::from_milli(1_380);
                    (
                        Fp::from_milli(if heading { 380 } else { reach_mm }),
                        Fp::from_milli(if heading { 1_800 } else { 1_480 }) + p.z,
                        d_xy,
                        metric,
                    )
                };

                if horiz_d <= horiz_r && ball_z <= max_z {
                    candidates.push((sort_metric_mm, side, idx));
                }
            }
        }

        // Fair deterministic tie-break on equal aerial/ground distance: stronger player first, then a
        // tick-salted index hash (never a fixed Home / low-index bias).
        let tie_tick = self.state.tick;
        candidates.sort_by_key(|&(d, side, idx)| {
            let strength = self.state.players[side.index()][idx].attributes.strength;
            (d, core::cmp::Reverse(strength), aerial_tie_hash(tie_tick, side, idx))
        });

        let Some((_, side, idx)) = candidates.first().copied() else {
            return;
        };

        // Any valid contact by an eligible non-locked-out player lifts the previous kicker's re-touch lockout and direct-shot state!
        let was_live_shot = self.state.ball.shot_launched_tick > 0;
        let shot_origin_snap = self.state.ball.shot_origin;
        self.state.ball.kicker_lockout = None;
        self.state.ball.shot_launched_tick = 0;

        let s_idx = side.index();
        let player_id = self.state.players[s_idx][idx].footballer_id.clone();
        let player_name = self.state.players[s_idx][idx].name.clone();

        // 0. IFAB Laws 8, 13–17 Restart Double-Touch Violation (including Penalty rebounding off post/crossbar!):
        //    The restart taker MUST NOT touch the ball a second time until it has touched another player!
        if let Some(rt) = self.state.restart_touch_state {
            if rt.kind.is_some() {
                if rt.taker_side == side && rt.taker_idx == idx {
                    let spot = self.state.players[s_idx][idx].pos;
                    self.rollback_pending_shot_on_target();
                    self.emit_event(
                        MatchEventType::Foul,
                        side,
                        Some(player_id),
                        None,
                        format!("{player_name} penalized for double-touch on restart"),
                    );
                    let opp_side = side.opponent();
                    self.setup_set_piece(RestartKind::FreeKick, opp_side, spot);
                    self.state.restart_touch_state = Some(RestartTouchState {
                        kind: None,
                        taker_side: opp_side,
                        taker_idx: self.state.controlled_idx[opp_side.index()],
                        indirect: true,
                    });
                    return;
                }
                // Another player has now touched the ball -> restart restrictions are satisfied!
                self.state.restart_touch_state = None;
            }
        }

        // 1. IFAB Law 11 Offside Check across ALL offside teammates (`offside_mask`) — including
        //    rebounds off woodwork, GK saves/parries, and deflections!
        let mask_offside = self.state.ball.offside_team == Some(side)
            && idx > 0
            && idx < 16
            && (self.state.ball.offside_mask & (1_u16 << idx)) != 0;
        let legacy_pf_offside = self.state.ball.pass_in_flight.as_ref().is_some_and(|pf| {
            pf.team == side && pf.intended_receiver_idx == idx && pf.receiver_was_offside
        });
        if self.state.rules.offsides_enabled && (mask_offside || legacy_pf_offside) {
            let spot = self.state.players[s_idx][idx].pos;
            self.rollback_pending_shot_on_target();
            self.emit_event(
                MatchEventType::Offside,
                side,
                Some(player_id),
                None,
                format!("{player_name} flagged offside"),
            );
            let opp_side = side.opponent();
            self.setup_set_piece(RestartKind::FreeKick, opp_side, spot);
            self.state.restart_touch_state = Some(RestartTouchState {
                kind: None,
                taker_side: opp_side,
                taker_idx: self.state.controlled_idx[opp_side.index()],
                indirect: true,
            });
            return;
        }

        // 2. Goalkeeper save / high-cross claim / fist punch inside own penalty area!
        let attack_sign = side.attack_sign(self.state.second_half_swapped());
        let own_goal_x = Fp::from_milli(-attack_sign * half_len.to_milli());
        let in_own_box = idx == 0
            && (ball_xy.x - own_goal_x).abs() <= self.state.format.penalty_box_depth()
            && ball_xy.y.abs() <= self.state.format.penalty_box_half_width();

        if in_own_box && self.state.ball.last_touch_team == Some(side.opponent()) {
            let gk_attr = self.state.players[s_idx][0].attributes.goalkeeping as i64;
            let gk_pos = self.state.players[s_idx][0].pos;
            let gk_z = self.state.players[s_idx][0].z;
            let vel_toward_own_goal = if attack_sign > 0 {
                -self.state.ball.vel.x
            } else {
                self.state.ball.vel.x
            };
            let was_shot_threat = vel_toward_own_goal > Fp::from_milli(5_400);
            let close_range_strike =
                was_live_shot && gk_pos.dist(shot_origin_snap) < Fp::from_milli(7_200);
            // A gentle ball (crosses, back-pass-free loose balls, tame shots) is always held.
            let catch_limit = Fp::from_milli(GK_CERTAIN_CATCH_MM_S);
            self.state.manual_switch_lock[s_idx] = 0;
            // GK save confirms any tentative on-target shot (clear without decrementing!)
            self.state.ball.pending_shot_on_target = None;
            self.state.ball.deliberate_foot_backpass = None;

            let gk_vz = self.state.players[s_idx][0].vz;
            // Crowded-box high aerial cross (`IMG_0365`): if an opposing attacker is contesting right on the GK,
            // a leaping GK punches a whipped cross powerfully clear instead of risking a spill!
            let crowded_high_cross = !was_shot_threat
                && (gk_z > Fp::from_milli(110) || gk_vz > Fp::from_milli(1_500))
                && ball_z > Fp::from_milli(1_450)
                && ball_speed > Fp::from_milli(9_600)
                && self.state.players[side.opponent().index()]
                    .iter()
                    .skip(1)
                    .any(|opp| !opp.sent_off && opp.pos.dist(gk_pos) <= Fp::from_milli(2_100));

            if crowded_high_cross {
                let punch_y = if self.state.ball.pos.y >= Fp::ZERO {
                    Fp::from_milli(5_600)
                } else {
                    Fp::from_milli(-5_600)
                };
                self.state.ball.vel = Vec3::new(
                    Fp::from_int(attack_sign as i32).mul(Fp::from_milli(12_400)),
                    punch_y,
                    Fp::from_milli(3_550),
                );
                self.state.ball.spin_top = Fp::from_milli(-650);
                self.state.ball.kicker_lockout = Some((side, 0, 18));
                self.set_last_touch(side, 0);
                // Note: Law 11 — GK punch/save does NOT reset `offside_mask` for poached rebounds!
                self.state.ball.pass_in_flight = None;
                self.state.ball.assist_candidate = None;
                self.gk_post_save_recovery(s_idx, 11);
                return;
            }

            // FIFA 10-14 keepers "would catch most balls they touched" (EA, FIFA 15 keeper
            // rewrite) and Handling sets catch-versus-parry frequency (report recommendation 6).
            // Below `GK_CERTAIN_CATCH_MM_S` the catch is certain; up to the torso limit
            // (`6.0 + 0.2 * goalkeeping` m/s: 20 m/s at 70, 24 m/s at 90) it is a deterministic RNG
            // roll that halves at full extension, loses 40 % with an attacker in body range, falls
            // 15 % toward the limit speed and rises with handling. Faster shots are parried.
            // [Estimate] numbers.
            let catch_now = ball_speed <= catch_limit || {
                let torso_limit = Fp::from_milli(GK_TORSO_CATCH_BASE_MM_S + GK_TORSO_CATCH_PER_POINT_MM_S * gk_attr);
                // A hard shot under the bar (or a riser met by an airborne keeper) is tipped
                // over, never plucked: the same test as the tip-over branch below.
                let under_bar = was_shot_threat
                    && (ball_z > self.state.format.goal_height() - Fp::from_milli(820)
                        || (gk_z > Fp::from_milli(120)
                            && ball_z > Fp::from_milli(1_480)
                            && self.state.ball.vel.z > Fp::from_milli(-400)))
                    && (ball_xy.x - own_goal_x).abs() <= Fp::from_milli(3_800)
                    && ball_xy.y.abs() <= self.state.format.goal_half_width();
                if ball_speed > torso_limit || crowded_high_cross || under_bar {
                    false
                } else {
                    let (seg_d, _) = point_to_segment_dist_and_t(gk_pos, prev_ball_xy, ball_xy);
                    let torso_gap_mm = seg_d.min(gk_pos.dist(ball_xy)).to_milli();
                    let full_reach_mm = match self.state.players[s_idx][0].action {
                        PlayerActionState::Diving { .. } => 1_050 + crate::ai::dive_glove_radius_mm(gk_attr),
                        _ => 530 + 2 * gk_attr,
                    };
                    let lat_ext = ((torso_gap_mm - GK_TORSO_GAP_MM) * 1_000
                        / (full_reach_mm - GK_TORSO_GAP_MM).max(1))
                    .clamp(0, 1_000);
                    let rel_z_mm = (ball_z - gk_z).to_milli();
                    let high_ext = ((rel_z_mm - GK_TORSO_MAX_Z_MM) * 1_000 / 700).clamp(0, 1_000);
                    let ext = lat_ext.max(high_ext);
                    let mut p_catch = 1_000 - (GK_CATCH_FULL_EXTENSION_LOSS_PERMILLE * ext) / 1_000;
                    // Harder shots stick less often: linear loss up to the torso limit.
                    let over = (ball_speed - catch_limit).to_milli().max(0);
                    let span = (torso_limit - catch_limit).to_milli().max(1);
                    p_catch = (p_catch * (1_000 - (GK_CATCH_SPEED_LOSS_PERMILLE * over) / span)) / 1_000;
                    let contested = self.state.players[side.opponent().index()]
                        .iter()
                        .skip(1)
                        .any(|o| !o.sent_off && o.pos.dist(ball_xy) <= Fp::from_milli(GK_CATCH_CONTEST_RANGE_MM));
                    if contested {
                        p_catch = (p_catch * (1_000 - GK_CATCH_CONTESTED_LOSS_PERMILLE)) / 1_000;
                    }
                    if close_range_strike {
                        p_catch = (p_catch * 850) / 1_000;
                    }
                    p_catch = (p_catch * (700 + 4 * gk_attr).min(1_000)) / 1_000;
                    i64::from(self.state.rng.range_i32(0, 999)) < p_catch
                }
            };
            if catch_now {
                // Clean catch (on ground or plucked out of the air at peak jump `IMG_0365`!) -> full possession resets offside
                self.state.ball.owner = Some((side, 0));
                self.state.ball.gk_hold_ticks = 105;
                self.state.ball.dribble_touch_cd = 0;
                self.state.ball.vel = Vec3::ZERO;
                self.state.ball.offside_team = None;
                self.state.ball.offside_mask = 0;
                self.state.ball.pass_in_flight = None;
                self.state.ball.assist_candidate = None;
                self.set_last_touch(side, 0);
                if was_shot_threat {
                    self.state.player_stats[s_idx][0].saves += 1;
                    self.emit_event(
                        MatchEventType::Save,
                        side,
                        Some(player_id),
                        None,
                        format!("{player_name} catches the shot!"),
                    );
                }
                return;
            } else {
                // Blistering shot -> Fingertip tip OVER the crossbar on high risers (`IMG_0356`) or smart parry wide away from strikers!
                let goal_h = self.state.format.goal_height();
                let goal_hw = self.state.format.goal_half_width();
                let dist_from_line = (ball_xy.x - own_goal_x).abs();
                let tip_over_bar = was_shot_threat
                    && (ball_z > goal_h - Fp::from_milli(820)
                        || (gk_z > Fp::from_milli(120)
                            && ball_z > Fp::from_milli(1_480)
                            && self.state.ball.vel.z > Fp::from_milli(-400)))
                    && dist_from_line <= Fp::from_milli(3_800)
                    && self.state.ball.pos.y.abs() <= goal_hw;
                let save_msg = if tip_over_bar {
                    self.state.ball.pos.z = self.state.ball.pos.z.max(goal_h + Fp::from_milli(180));
                    self.state.ball.vel = Vec3::new(
                        Fp::from_int(-attack_sign as i32).mul(Fp::from_milli(9_200)),
                        self.state.ball.vel.y.mul(Fp::from_milli(450)),
                        Fp::from_milli(4_600),
                    );
                    self.state.ball.spin_top = Fp::from_milli(-900);
                    format!("{player_name} tips it over the bar!")
                } else {
                    // EA FC 24/25/26 Safe Deflection Control: steer parries wide away from poaching opposing forwards!
                    let parry_y_sign = self.gk_parry_lat_sign(side, self.state.ball.pos.y);
                    let tip_behind_for_corner = was_shot_threat
                        && self.state.ball.pos.y.abs() > goal_hw - Fp::from_milli(680)
                        && dist_from_line >= Fp::from_milli(550);
                    let (rebound_x, rebound_y) = if tip_behind_for_corner {
                        (
                            Fp::from_int(-attack_sign as i32).mul(Fp::from_milli(4_200)),
                            parry_y_sign.mul(Fp::from_milli(17_500)),
                        )
                    } else {
                        (
                            Fp::from_int(attack_sign as i32).mul(Fp::from_milli(6_200)),
                            parry_y_sign.mul(Fp::from_milli(11_800)),
                        )
                    };
                    // FIFA 20 TU2 / FC 25 TU4 / FC 26 Deflection Control: the parry is checked
                    // along its predicted path and turned toward the touchline or byline until
                    // it neither goes in nor comes to rest in the central channel.
                    self.state.ball.vel = self.steer_gk_deflection(
                        side,
                        self.state.ball.pos,
                        Vec3::new(rebound_x, rebound_y, Fp::from_milli(1_800)),
                    );
                    format!("{player_name} parries wide!")
                };
                self.state.ball.kicker_lockout = Some((side, 0, 18));
                self.set_last_touch(side, 0);
                // IFAB Law 11: deliberate save/parry does NOT reset `offside_mask` on rebounds!
                self.state.ball.pass_in_flight = None;
                self.state.ball.assist_candidate = None;
                self.gk_post_save_recovery(s_idx, 14);
                if was_shot_threat {
                    self.state.player_stats[s_idx][0].saves += 1;
                    self.emit_event(
                        MatchEventType::Save,
                        side,
                        Some(player_id),
                        None,
                        save_msg,
                    );
                }
                return;
            }
        }

        // 3. FIFA 23 / FC 26 Shot Block & Body Ricochet Physics:
        //    High-velocity strikes hitting an opponent OR squarely striking an un-targeted teammate's torso
        //    produce physics-driven deflections (never `0 m/s` magnetic cushion traps)!
        let drib_attr = self.state.players[s_idx][idx].attributes.dribbling as i64;
        let opp_control_threshold = Fp::from_milli(10_200 + drib_attr * 52);
        let square_own_shot_hit = idx != 0
            && was_live_shot
            && self.state.ball.pass_in_flight.is_none()
            && self.state.ball.last_touch_team == Some(side)
            && ball_speed > Fp::from_milli(14_500);
        if (ball_speed > opp_control_threshold && self.state.ball.last_touch_team != Some(side))
            || square_own_shot_hit
        {
            let p_pos = self.state.players[s_idx][idx].pos;
            let p_vel = self.state.players[s_idx][idx].vel;
            let v_in = self.state.ball.vel.xy();
            let pre_ball_xy = ball_xy - v_in.scale(Fp::from_ratio(1, TICKS_PER_SECOND as i64));
            let normal = {
                let d = pre_ball_xy - p_pos;
                if d.len() > Fp::from_milli(25) {
                    d.normalize_or_zero()
                } else {
                    (-v_in).normalize_or_zero()
                }
            };
            let vn = v_in.dot(normal);
            let reflected = if vn < Fp::ZERO {
                v_in - normal.scale(vn.mul(Fp::from_int(2)))
            } else {
                normal.scale(ball_speed.mul(Fp::from_milli(700)))
            };
            // EA FC 26 Shot Blocks: when a defender faces & blocks a shot squarely (`vn < -0.5 * ball_speed`),
            // steer lateral deflection outward away from the central six-yard danger zone!
            let wide_clear_bias = if !square_own_shot_hit && vn < -ball_speed.mul(Fp::HALF) {
                let out_y = if p_pos.y >= Fp::ZERO {
                    Fp::from_milli(2_200)
                } else {
                    Fp::from_milli(-2_200)
                };
                Vec2::new(Fp::from_milli(attack_sign * 1_400), out_y)
            } else {
                Vec2::ZERO
            };
            let defl_xy = reflected.scale(Fp::from_milli(510))
                + p_vel.scale(Fp::from_milli(350))
                + wide_clear_bias;
            let defl_vz = self.state.ball.vel.z.mul(Fp::from_milli(420)) + Fp::from_milli(1_150);
            let pushed_xy = p_pos + normal.scale(Fp::from_milli(550));
            self.state.ball.pos.x = pushed_xy.x;
            self.state.ball.pos.y = pushed_xy.y;
            self.state.ball.vel = Vec3::new(defl_xy.x, defl_xy.y, defl_vz);
            self.state.ball.spin_top = Fp::from_milli(-450);
            self.state.ball.kicker_lockout = Some((side, idx, 14));
            self.state.manual_switch_lock[s_idx] = 0;
            self.set_last_touch(side, idx);
            // IFAB Law 10 & 11 (Codex PR #20 fix): project whether the post-deflection ray `pushed_xy + t * defl_xy`
            // still crosses the attacking goal line inside the goal frame (`|proj_y| <= goal_half_w + 150mm`)!
            // If deflected wide or back upfield, roll back `pending_shot_on_target`; if glancing into the frame, retain shooter & assist!
            let goal_hw_mm = self.state.format.goal_half_width().to_milli();
            let still_on_target = self
                .state
                .ball
                .pending_shot_on_target
                .as_ref()
                .is_some_and(|(shot_side, _)| {
                    let shot_sign = shot_side.attack_sign(self.state.second_half_swapped());
                    let vx_toward = defl_xy.x.to_milli() * shot_sign;
                    if vx_toward <= 1_500 {
                        return false;
                    }
                    let goal_x_mm = shot_sign * half_len.to_milli();
                    let rem_dx_mm = (goal_x_mm - pushed_xy.x.to_milli()) * shot_sign;
                    if rem_dx_mm <= 0 {
                        return pushed_xy.y.to_milli().abs() <= goal_hw_mm + 150;
                    }
                    let proj_y_mm =
                        pushed_xy.y.to_milli() + (defl_xy.y.to_milli() * rem_dx_mm) / vx_toward;
                    proj_y_mm.abs() <= goal_hw_mm + 150
                });
            if idx != 0 && !still_on_target {
                self.rollback_pending_shot_on_target();
                self.state.ball.assist_candidate = None;
            }
            self.state.ball.deliberate_foot_backpass = None;
            self.state.ball.pass_in_flight = None;
            self.state.players[s_idx][idx].action = PlayerActionState::Cooldown { ticks_left: 9 };
            return;
        }

        // Deliberate control / header by `side` clears any offside snapshot held against `side.opponent()`
        if self.state.ball.offside_team == Some(side.opponent()) {
            self.state.ball.offside_team = None;
            self.state.ball.offside_mask = 0;
        }
        if idx != 0
            && self
                .state
                .ball
                .pending_shot_on_target
                .as_ref()
                .is_some_and(|(ss, _)| *ss != side)
        {
            self.rollback_pending_shot_on_target();
        }

        // 4. Clean trap & possession (with substitution-safe pass & assist attribution)!
        let mut was_intentional_team_pass = false;
        if let Some(pass) = self.state.ball.pass_in_flight.take() {
            let same_athlete = if !pass.passer_id.is_empty() {
                pass.passer_id == player_id
            } else {
                pass.passer_idx == idx
            };
            if pass.team == side && !same_athlete {
                was_intentional_team_pass = true;
                if !pass.passer_id.is_empty() {
                    if let Some(st) = self.state.player_stats_mut_by_id(side, &pass.passer_id) {
                        st.passes_completed += 1;
                    }
                } else if pass.passer_idx < self.state.player_stats[s_idx].len() {
                    self.state.player_stats[s_idx][pass.passer_idx].passes_completed += 1;
                }
                self.state.ball.assist_candidate = Some(AssistCandidate {
                    team: side,
                    passer_idx: pass.passer_idx,
                    passer_id: pass.passer_id,
                    passer_name: pass.passer_name,
                    receiver_idx: idx,
                    receiver_id: player_id.clone(),
                    completed_tick: self.state.tick,
                });
            } else if pass.team != side {
                self.state.player_stats[s_idx][idx].interceptions += 1;
                self.state.ball.assist_candidate = None;
                self.emit_event(
                    MatchEventType::Interception,
                    side,
                    Some(player_id.clone()),
                    None,
                    format!("{player_name} intercepts pass"),
                );
            }
        } else if self.state.ball.last_touch_team != Some(side) {
            self.state.ball.assist_candidate = None;
        }

        // 4b. Contested Aerial Header Physics when a leaping player (`z > 140mm`) meets a high ball (`ball_z > 1.38m`)!
        let player_jump_z = self.state.players[s_idx][idx].z;
        if idx != 0
            && player_jump_z > Fp::from_milli(140)
            && ball_z > Fp::from_milli(1_380)
            && (self.state.directed_five || self.state.input_buffer[s_idx].is_none())
        {
            let command = self.state.input_buffer[s_idx].take();
            let shot = command.filter(|b| b.button & BTN_SHOOT != 0);
            let opp_goal_x = Fp::from_milli(attack_sign * half_len.to_milli());
            let dist_opp_goal = (self.state.players[s_idx][idx].pos.x - opp_goal_x).abs();
            // A header goes for goal within 12.5 m of the goal line: the same goal in every format.
            if shot.is_some() || (command.is_none() && dist_opp_goal <= Fp::from_milli(HEADER_AT_GOAL_MAX_MM)) {
                // Attacking downward bullet header toward goal mouth!
                let opp_gk_y = self.state.players[side.opponent().index()][0].pos.y;
                let corner_y = if opp_gk_y.abs() > Fp::from_milli(250) {
                    -Fp::from_int(opp_gk_y.signum_int())
                        .mul(self.state.format.goal_half_width().mul(Fp::from_milli(580)))
                } else if self.state.players[s_idx][idx].pos.y >= Fp::ZERO {
                    -self.state.format.goal_half_width().mul(Fp::from_milli(520))
                } else {
                    self.state.format.goal_half_width().mul(Fp::from_milli(520))
                };
                let hdr_origin = self.state.players[s_idx][idx].pos;
                // A header is far less accurate than a foot shot: in match data about 6 in 10
                // unblocked headers are inside the posts and 2 in 3 under the bar, at any range,
                // so one in three is on target. The error is one of direction
                // (`HEADER_ERR_URAD_PER_PT` per point of `110 - Shooting`), about 22 degrees for a
                // good header of the ball, and `HEADER_OVER_PM` of headers go over. Speed is a
                // real header's (`11..15 m/s`). The level scales the CPU's error as it scales its
                // foot shots (`ai::header_error_pm`, 1000 at Professional and for a person).
                let hdr_shooting = self.state.players[s_idx][idx].attributes.shooting as i64;
                let hdr_level_pm = crate::ai::header_error_pm(self.execution_profile(side));
                let hdr_sigma_urad = (110 - hdr_shooting).clamp(10, 70) * HEADER_ERR_URAD_PER_PT * hdr_level_pm / 1_000;
                let hdr_range_mm = hdr_origin.dist(Vec2::new(opp_goal_x, corner_y)).to_milli();
                let aim_err = Fp::from_milli(
                    hdr_sigma_urad * hdr_range_mm / 1_000_000 * self.unit_normal_milli() / 1_000,
                );
                let hdr_dir = if let Some(b) = shot {
                    let aim = b.aim.normalize_or_zero();
                    let y = shot_assist_target_y(aim, hdr_origin, attack_sign, opp_goal_x,
                        self.state.format.goal_half_width(), opp_gk_y, false, self.execution_profile(side).is_some());
                    let dir = shot_assist_base_dir(aim, hdr_origin, attack_sign, opp_goal_x, y,
                        self.state.control_settings[s_idx].shot_assist);
                    (dir.scale(dist_opp_goal.max(Fp::ONE)) + Vec2::new(Fp::ZERO, aim_err)).normalize_or_zero()
                } else {
                    (Vec2::new(opp_goal_x, corner_y + aim_err) - hdr_origin).normalize_or_zero()
                };
                let hdr_spd = Fp::from_milli(11_000 + hdr_shooting * 40).min(Fp::from_milli(15_500));
                let hdr_spin_top = Fp::from_milli(1_400);
                let hdr_pos = Vec3::new(self.state.ball.pos.x, self.state.ball.pos.y, ball_z);
                let hdr_goal_h = self.state.format.goal_height();
                let hdr_over = i64::from(self.state.rng.range_i32(0, 999)) < (HEADER_OVER_PM * hdr_level_pm / 1_000).min(700);
                let mut hdr_vz = Fp::from_milli(-1_150);
                if hdr_over {
                    let ft = (opp_goal_x - hdr_origin.x).abs().div(hdr_spd).max(Fp::from_milli(150));
                    hdr_vz = Fp::from_milli(2_000);
                    for _ in 0..4 {
                        let vel = Vec3::new(hdr_dir.x.mul(hdr_spd), hdr_dir.y.mul(hdr_spd), hdr_vz);
                        match predict_goal_line_crossing(hdr_pos, vel, Fp::ZERO, hdr_spin_top, opp_goal_x) {
                            Some((_, z)) if z < hdr_goal_h + Fp::from_milli(300) => {
                                hdr_vz += (hdr_goal_h + Fp::from_milli(800) - z).div(ft);
                            }
                            _ => break,
                        }
                    }
                }
                // Credit a shot on target only when the headed ball's own flight reaches the frame.
                let hdr_vel = Vec3::new(hdr_dir.x.mul(hdr_spd), hdr_dir.y.mul(hdr_spd), hdr_vz);
                let hdr_on_target = predict_goal_line_crossing(hdr_pos, hdr_vel, Fp::ZERO, hdr_spin_top, opp_goal_x)
                    .is_some_and(|(y, z)| y.abs() <= self.state.format.goal_half_width() && z <= hdr_goal_h);
                self.state.ball.owner = None;
                self.state.ball.vel = hdr_vel;
                self.state.ball.spin_top = hdr_spin_top;
                self.state.ball.deliberate_foot_backpass = None;
                self.state.ball.kicker_lockout = Some((side, idx, 18));
                self.state.ball.shot_launched_tick = self.state.tick;
                self.state.ball.shot_origin = hdr_origin;
                self.state.ball.pending_shot_on_target = hdr_on_target.then(|| (side, player_id.clone()));
                self.state.manual_switch_lock[s_idx] = 0;
                self.set_last_touch(side, idx);
                self.snapshot_offside_mask(side, idx);
                self.state.players[s_idx][idx].facing_bam = hdr_dir.to_bam();
                self.state.players[s_idx][idx].action = PlayerActionState::Cooldown { ticks_left: 9 };
                self.state.players[s_idx][idx].recent_kick_ticks = 11;
                self.state.players[s_idx][idx].recent_kick_kind = 4;
                self.state.player_stats[s_idx][idx].shots += 1;
                if hdr_on_target {
                    self.state.player_stats[s_idx][idx].shots_on_target += 1;
                }
                self.emit_event(
                    MatchEventType::Shot,
                    side,
                    Some(player_id),
                    None,
                    format!("{player_name} powers a header toward goal!"),
                );
                return;
            } else if command.is_none() && (self.state.players[s_idx][idx].pos.x - own_goal_x).abs() <= Fp::from_milli(16_000) {
                // Defensive clearing header away from danger!
                let clr_dir = Vec2::new(
                    Fp::from_int(attack_sign as i32),
                    if self.state.players[s_idx][idx].pos.y >= Fp::ZERO {
                        Fp::from_milli(340)
                    } else {
                        Fp::from_milli(-340)
                    },
                )
                .normalize_or_zero();
                self.state.ball.owner = None;
                self.state.ball.vel = Vec3::new(
                    clr_dir.x.mul(Fp::from_milli(13_400)),
                    clr_dir.y.mul(Fp::from_milli(13_400)),
                    Fp::from_milli(3_150),
                );
                self.state.ball.spin_top = Fp::from_milli(-700);
                self.state.ball.deliberate_foot_backpass = None;
                self.state.ball.kicker_lockout = Some((side, idx, 18));
                self.state.manual_switch_lock[s_idx] = 0;
                self.set_last_touch(side, idx);
                self.snapshot_offside_mask(side, idx);
                self.state.players[s_idx][idx].action = PlayerActionState::Cooldown { ticks_left: 9 };
                self.state.players[s_idx][idx].recent_kick_ticks = 11;
                self.state.players[s_idx][idx].recent_kick_kind = 3;
                return;
            } else {
                // Midfield headed pass / flick-on (an airborne player HEADS the ball instead of chest-trapping
                // it mid-leap): nod it toward the best-placed forward teammate, else straight upfield.
                let hdr_origin = self.state.players[s_idx][idx].pos;
                let att = Fp::from_int(attack_sign as i32);
                let aim = command.map(|b| b.aim.normalize_or_zero());
                let mut receiver = None;
                let mut best_target: Option<Vec2> = None;
                let mut best_sc = Fp::from_int(-999_999);
                for (m_i, mate) in self.state.players[s_idx].iter().enumerate().skip(1) {
                    if m_i == idx || mate.sent_off {
                        continue;
                    }
                    let rel = mate.pos - hdr_origin;
                    let along = rel.x.mul(att);
                    let d = rel.len();
                    if let Some(dir) = aim {
                        let align = rel.normalize_or_zero().dot(dir);
                        if align < Fp::from_milli(600) || d > Fp::from_int(18)
                            || self.is_player_offside_at_pass(side, idx, m_i) {
                            continue;
                        }
                        let score = align.mul(Fp::from_int(25)) - d.mul(Fp::from_milli(300));
                        if score > best_sc {
                            best_sc = score;
                            receiver = Some(m_i);
                            best_target = Some(mate.pos + mate.vel.scale(Fp::from_milli(350)));
                        }
                        continue;
                    }
                    if along < Fp::from_milli(2_500) || d < Fp::from_milli(4_500) || d > Fp::from_milli(21_000) {
                        continue;
                    }
                    let sc = along - rel.y.abs().mul(Fp::from_milli(600)) - d.mul(Fp::from_milli(150));
                    if sc > best_sc {
                        best_sc = sc;
                        best_target = Some(mate.pos);
                    }
                }
                let raw = hdr_origin + aim.unwrap_or(Vec2::new(att, Fp::ZERO)).scale(Fp::from_int(12));
                let mut target = best_target.unwrap_or(raw);
                if let (Some(b), Some(r)) = (command, receiver) {
                    let control = self.state.control_settings[s_idx];
                    let assist = if b.button & BTN_THROUGH != 0 { control.through_assist }
                        else if b.button & BTN_LOB != 0 { control.cross_assist } else { control.pass_assist };
                    target = match assist {
                        AssistLevel::Assisted => target,
                        AssistLevel::Semi => (target + raw).scale(Fp::from_milli(500)),
                        AssistLevel::Manual => raw,
                    };
                    self.state.ball.pass_in_flight = Some(PassInFlight {
                        team: side, passer_idx: idx, passer_id: player_id.clone(), passer_name: player_name.clone(),
                        intended_receiver_idx: r, target_pos: target, launched_tick: self.state.tick,
                        receiver_was_offside: false,
                    });
                    self.state.controlled_idx[s_idx] = r;
                    self.arm_switch_move_assist(side, r);
                    self.state.player_stats[s_idx][idx].passes_attempted += 1;
                }
                let rel = target - hdr_origin;
                let hdr_dir = rel.normalize_or_zero();
                let hdr_spd = (Fp::from_milli(6_200) + rel.len().mul(Fp::from_milli(330)))
                    .clamp(Fp::from_milli(8_000), Fp::from_milli(12_600));
                self.state.ball.owner = None;
                self.state.ball.vel = Vec3::new(hdr_dir.x.mul(hdr_spd), hdr_dir.y.mul(hdr_spd), Fp::from_milli(2_450));
                self.state.ball.spin_top = Fp::from_milli(-300);
                self.state.ball.deliberate_foot_backpass = None;
                self.state.ball.kicker_lockout = Some((side, idx, 18));
                self.state.manual_switch_lock[s_idx] = 0;
                self.set_last_touch(side, idx);
                self.snapshot_offside_mask(side, idx);
                self.state.players[s_idx][idx].facing_bam = hdr_dir.to_bam();
                self.state.players[s_idx][idx].action = PlayerActionState::Cooldown { ticks_left: 9 };
                self.state.players[s_idx][idx].recent_kick_ticks = 11;
                self.state.players[s_idx][idx].recent_kick_kind = 1;
                return;
            }
        }

        // 4c. Pre-Reception Right-Stick First-Touch Knock-On (FIFA 22 / FC 24 Effort Dribble Touch):
        //     Holding/flicking Right Stick on reception pushes the first touch into open stride space!
        let side_is_cpu = match side {
            TeamSide::Home => self.state.rules.home_controller.is_cpu(),
            TeamSide::Away => self.state.rules.away_controller.is_cpu(),
        };
        let rs_knock = inputs[s_idx].aim_vec();
        if !side_is_cpu
            && idx != 0
            && self.state.input_buffer[s_idx].is_none()
            && ball_z <= Fp::from_milli(950)
            && rs_knock.len() > Fp::from_milli(RSTICK_FLICK_THRESH_MM)
        {
            let ko_dir = rs_knock.normalize_or_zero();
            let p_pos = self.state.players[s_idx][idx].pos;
            let p_vel = self.state.players[s_idx][idx].vel;
            let push_xy = p_pos + ko_dir.scale(Fp::from_milli(820));
            let ko_vel = p_vel.scale(Fp::from_milli(950)) + ko_dir.scale(Fp::from_milli(4_100));
            self.state.ball.owner = None;
            self.state.ball.pos = Vec3::new(push_xy.x, push_xy.y, Fp::ZERO);
            self.state.ball.vel = Vec3::new(ko_vel.x, ko_vel.y, Fp::ZERO);
            self.state.ball.spin_top = Fp::from_milli(650);
            self.state.ball.dribble_touch_cd = 14;
            self.state.ball.kicker_lockout = Some((side, idx, 9));
            self.state.ball.deliberate_foot_backpass = Some(side);
            self.set_last_touch(side, idx);
            self.snapshot_offside_mask(side, idx);
            self.state.controlled_idx[s_idx] = idx;
            self.state.players[s_idx][idx].facing_bam = ko_dir.to_bam();
            self.state.players[s_idx][idx].run_boost_ticks = 22;
            self.state.players[s_idx][idx].action = PlayerActionState::Cooldown { ticks_left: 5 };
            return;
        }

        let incoming_xy = self.state.ball.vel.xy();
        let recv_vel = self.state.players[s_idx][idx].vel;
        let rel_vel = incoming_xy - recv_vel;
        let rel_speed = rel_vel.len();

        // FIFA 22 Composed Ball Control & FC 26 First Touch:
        // Releasing Sprint (`RT`) grants composed cushioned traps, while sprinting (`RT` held) onto hard balls risks a heavier touch!
        let heading = Vec2::from_bam(self.state.players[s_idx][idx].facing_bam, Fp::ONE);
        let pre_ball_xy = ball_xy - incoming_xy.scale(Fp::from_ratio(1, TICKS_PER_SECOND as i64));
        let to_ball_dir = (pre_ball_xy - self.state.players[s_idx][idx].pos).normalize_or_zero();
        let face_align = heading.dot(to_ball_dir);
        let recv_sprint = inputs[s_idx].pressed(BTN_SPRINT)
            && !is_pace_control_pressed(inputs[s_idx], self.state.dual_map_controls[s_idx]);
        let team_pass_bonus = if was_intentional_team_pass {
            Fp::from_milli(7_600)
        } else {
            Fp::ZERO
        };
        let sprint_trap_pen = if recv_sprint {
            Fp::from_milli(1_500)
        } else {
            Fp::ZERO
        };
        // `touch_adjust_mm_s` is 0 at every level: FIFA 10-12 had no level-dependent trap error.
        let soft_trap_limit = Fp::from_milli(11_200 + drib_attr * 52 + crate::ai::touch_adjust_mm_s(self.execution_profile(side)))
            + face_align.mul(Fp::from_milli(2_200))
            + team_pass_bonus
            - sprint_trap_pen;
        if idx != 0
            && self.state.input_buffer[s_idx].is_none()
            && rel_speed > soft_trap_limit
            && ball_z <= Fp::from_milli(1_480)
        {
            let carry_dir = if recv_vel.len() > Fp::from_milli(450) {
                recv_vel.normalize_or_zero()
            } else {
                heading
            };
            let pop_spd = ((rel_speed - soft_trap_limit).mul(Fp::from_milli(420)) + Fp::from_milli(2_650))
                .clamp(Fp::from_milli(2_500), Fp::from_milli(5_600));
            let pop_xy = carry_dir.scale(pop_spd) + recv_vel.scale(Fp::from_milli(680));
            let nudged = self.state.players[s_idx][idx].pos + carry_dir.scale(Fp::from_milli(560));
            self.state.ball.owner = None;
            self.state.ball.pos = Vec3::new(nudged.x, nudged.y, ball_z.min(Fp::from_milli(220)));
            self.state.ball.vel = Vec3::new(pop_xy.x, pop_xy.y, Fp::from_milli(320));
            self.state.ball.spin_top = Fp::from_milli(380);
            self.state.ball.kicker_lockout = Some((side, idx, 8));
            self.state.ball.deliberate_foot_backpass = Some(side);
            self.set_last_touch(side, idx);
            self.snapshot_offside_mask(side, idx);
            self.state.controlled_idx[s_idx] = idx;
            self.state.players[s_idx][idx].action = PlayerActionState::Cooldown { ticks_left: 4 };
            return;
        }

        // IFAB Law 12 Back-Pass Rule: GK may ONLY handle/catch inside own box when NOT deliberately kicked/thrown-in by a teammate!
        let allow_gk_hand_catch =
            idx == 0 && in_own_box && self.state.ball.deliberate_foot_backpass != Some(side);

        let cushion_keep = Fp::from_milli((290 - drib_attr).clamp(150, 250));
        let stick_turn = inputs[s_idx].move_vec();
        let cushioned_xy = if allow_gk_hand_catch {
            Vec2::ZERO
        } else if idx != 0 && stick_turn.len() > Fp::from_milli(220) {
            // Directional first-touch cushion: open body & guide ball smoothly into stick direction!
            let turn_dir = stick_turn.normalize_or_zero();
            incoming_xy.scale(cushion_keep.mul(Fp::from_milli(550)))
                + recv_vel.scale(Fp::from_milli(680))
                + turn_dir.scale(Fp::from_milli(1_450))
        } else {
            incoming_xy.scale(cushion_keep) + recv_vel.scale(Fp::from_milli(760))
        };

        // Aerial chest/thigh cushioning: preserve elevated `ball_z` above 180mm so it drops smoothly under gravity!
        let (trapped_z, trapped_vz) = if allow_gk_hand_catch {
            (Fp::from_milli(1_150), Fp::ZERO)
        } else if ball_z > Fp::from_milli(180) {
            let damped_vz = self
                .state
                .ball
                .vel
                .z
                .min(Fp::ZERO)
                .mul(Fp::from_milli(320))
                - Fp::from_milli(480);
            (ball_z, damped_vz)
        } else {
            (Fp::ZERO, Fp::ZERO)
        };

        if idx != 0 {
            self.rollback_pending_shot_on_target();
        } else {
            self.state.ball.pending_shot_on_target = None;
        }
        self.state.ball.owner = Some((side, idx));
        self.state.ball.gk_hold_ticks = if allow_gk_hand_catch { 75 } else { 0 };
        self.state.ball.deliberate_foot_backpass = if idx == 0 { None } else { Some(side) };
        self.state.ball.possession_grace_ticks = 6;
        self.state.ball.dribble_touch_cd = 6;
        self.state.ball.pos.z = trapped_z;
        self.state.ball.vel = Vec3::new(cushioned_xy.x, cushioned_xy.y, trapped_vz);
        self.state.manual_switch_lock[s_idx] = 0;
        self.state.input_buffer[side.opponent().index()] = None;
        self.set_last_touch(side, idx);

        if idx != 0 && self.state.controlled_idx[s_idx] != idx {
            self.state.controlled_idx[s_idx] = idx;
            self.arm_switch_move_assist(side, idx);
        }

        // Consume any pre-buffered command (`input_buffer`) with its real recorded charge bar power, Low Driven latch & aim!
        if idx != 0 {
            if let Some(buffered) = self.state.input_buffer[s_idx].take() {
                let buf_max_ticks = max_charge_ticks_for(buffered.button);
                if buffered.charging && ball_z <= Fp::from_milli(1_050) && buffered.charge_ticks < buf_max_ticks {
                    // Button is still held down on contact -> smoothly continue charging on the ball!
                    self.state.players[s_idx][idx].action = PlayerActionState::Charging {
                        button: buffered.button,
                        ticks: buffered.charge_ticks.max(1),
                        finesse: buffered.finesse,
                        aim: buffered.aim,
                    };
                } else {
                    self.state.players[s_idx][idx].action = PlayerActionState::Cooldown { ticks_left: 6 };
                    // Test the actual tap before the minimum first-time
                    // power floor raises its charge above the low-shot window.
                    let controller = match side {
                        TeamSide::Home => self.state.rules.home_controller,
                        TeamSide::Away => self.state.rules.away_controller,
                    };
                    let quick_low = self.state.continuous_strike && self.state.dual_map_controls[s_idx]
                        && !self.virtual_user_frame[s_idx] && !buffered.charging
                        && buffered.button == BTN_SHOOT && !buffered.finesse
                        && buffered.charge_ticks <= QUICK_LOW_MAX_TICKS && ball_z <= Fp::from_milli(300)
                        && !controller.is_cpu();
                    let min_one_touch: u16 = charge_units_to_ticks(
                        if (buffered.button & BTN_SHOOT) != 0 { 6 } else { 5 },
                        buffered.button,
                    );
                    let eff_charge = buffered.charge_ticks.max(min_one_touch).min(buf_max_ticks);
                    self.execute_kick(
                        side,
                        idx,
                        buffered.button,
                        eff_charge,
                        buffered.finesse,
                        buffered.low_driven || quick_low,
                        buffered.aim,
                    );
                }
            }
        }
    }

    /// Two-radius body contact (soft shell + hard core, `docs/body-contact-and-jostling.md`) plus
    /// the gated body-contact rules. Positions come from the solver; velocities change only through
    /// the hard-core response (mass-weighted closing removal, friction) and the outcome ladder.
    /// `start` is the frame snapshot taken at the start of the tick (renderer contact strength).
    fn resolve_player_separation(&mut self, start: &crate::avoidance::Frame) {
        let frame = crate::avoidance::build_frame(&self.state);
        let stride = frame.stride;
        let open_play = matches!(self.state.phase, MatchPhase::OpenPlay);
        let mut bodies: Vec<crate::avoidance::Body> = Vec::with_capacity(stride * 2);
        let mut slots: Vec<Option<(usize, usize)>> = Vec::with_capacity(stride * 2);
        for s in 0..2 {
            // One body for all 22 players (docs/body-contact-and-jostling.md, "One body"): every
            // body is displaced, slowed, stumbled or floored by the same contact model (FIFA 12
            // Player Impact Engine), never jostle-locked, and its velocity response is projected
            // onto its own command (stick or AI intent).
            for i in 0..stride {
                let Some(p) = self.state.players[s].get(i) else {
                    slots.push(None);
                    bodies.push(crate::avoidance::Body {
                        class: 0,
                        mass: 1,
                        active: false,
                        ..Default::default()
                    });
                    continue;
                };
                let owns = self.state.ball.owner.map(|(os, oi)| (os.index(), oi)) == Some((s, i));
                // The shielding mass bonus belongs to the body doing the shielding: the carrier on
                // protect, or the side's controlled player on jockey (not every teammate of a side
                // whose button is held). Same rule for CPU and human sides.
                let shield = if owns {
                    is_pace_control_bits(self.state.prev_buttons[s], self.state.dual_map_controls[s])
                } else {
                    i == self.state.controlled_idx[s] && (self.state.prev_buttons[s] & BTN_JOCKEY) != 0
                };
                let shield_bonus = if shield { 8 + (p.stamina_permille as i64 * 8) / 1_000 } else { 0 };
                slots.push(Some((s, i)));
                bodies.push(crate::avoidance::Body {
                    pos: p.pos,
                    vel: p.vel,
                    class: frame.agents[frame.id(s, i)].class,
                    mass: 68 + (p.attributes.strength as i64) * 3 / 10 + shield_bonus,
                    active: !p.sent_off,
                    stuck_ticks: p.overlap_ticks,
                    strength: p.attributes.strength.min(99),
                    balance: p.attributes.balance(),
                    team: s as u8,
                    carrier: owns,
                    // A keeper on the turf (diving or getting up) is never displaced by contact.
                    pinned: matches!(
                        p.action,
                        PlayerActionState::Diving { .. } | PlayerActionState::GettingUp { .. }
                    ),
                    can_stumble: open_play
                        && i != 0
                        && !p.sent_off
                        && matches!(p.action, PlayerActionState::Normal),
                    stamina_permille: p.stamina_permille,
                });
            }
        }

        if self.resolve_body_contacts(&bodies, &slots) {
            // A foul stopped play and repositioned everyone: nothing left to push out.
            for side in &mut self.state.players {
                for p in side {
                    p.contact = crate::state::ContactInfo::default();
                }
            }
            return;
        }

        let pre: Vec<Vec2> = bodies.iter().map(|b| b.pos).collect();
        let res = crate::avoidance::resolve_contacts(&mut bodies);
        let n = bodies.len();
        // 1. Positions, stuck counters and the hard-core velocity response.
        for (k, (b, slot)) in bodies.iter().zip(&slots).enumerate() {
            let Some((s, i)) = *slot else {
                continue;
            };
            let p = &mut self.state.players[s][i];
            p.pos = b.pos;
            p.overlap_ticks = b.stuck_ticks;
            if res.dvel[k] != Vec2::ZERO
                && matches!(
                    p.action,
                    PlayerActionState::Normal
                        | PlayerActionState::Cooldown { .. }
                        | PlayerActionState::Charging { .. } | PlayerActionState::Striking { .. }
                        | PlayerActionState::Stumbled { .. }
                )
            {
                // Steering authority (every body): the hard-core response (mass-shared closing
                // removal, friction) may slow the body along its own command but not turn it by
                // more than 30 % of the command, reverse it or push it past it.
                let cmd = if p.contact_cmd.tick == self.state.tick { p.contact_cmd.vel } else { p.vel };
                p.vel = crate::avoidance::contact_project(cmd, p.vel + res.dvel[k]);
            }
        }
        // 2. Contact geometry per body: partner, closing speed (the larger of the start-of-tick
        //    velocity closing and the centre approach rate over this tick), glancing flag.
        let vel0 = |k: usize| start.agents.get(k).map(|a| a.vel).unwrap_or(Vec2::ZERO);
        let pos0 = |k: usize| start.agents.get(k).map(|a| a.pos).unwrap_or(pre[k]);
        let mut contact: Vec<Option<(usize, Fp, bool)>> = vec![None; n];
        for k in 0..n {
            let Some(o) = res.nearest[k] else {
                continue;
            };
            if slots[k].is_none() || !bodies[k].active {
                continue;
            }
            let rel = bodies[o].pos - bodies[k].pos;
            let n_dir = rel.normalize_or_zero();
            let v_close = (vel0(k) - vel0(o)).dot(n_dir).max(Fp::ZERO);
            let d_start = (pos0(o) - pos0(k)).len();
            let d_pre = (pre[o] - pre[k]).len();
            let approach = (d_start - d_pre).max(Fp::ZERO).mul(Fp::from_int(60));
            let closing = v_close.max(approach);
            let t = Vec2::new(-n_dir.y, n_dir.x);
            let glancing = (vel0(o) - vel0(k)).dot(t).abs() > closing;
            contact[k] = Some((o, closing, glancing));
        }
        // 3. No jostle lock (FIFA 12 removed FIFA 11's paired lock for every player): the legacy
        //    partner fields stay clear, so a state loaded from an older snapshot drops its lock.
        for side in &mut self.state.players {
            for p in side {
                p.jostle_partner = 0;
                p.jostle_ticks = 0;
            }
        }
        // 4. Contact word, Balance budget and the outcome ladder (evaluated at contact onset).
        let mut outcomes: Vec<(usize, u8, i64)> = Vec::new();
        for k in 0..n {
            let Some((s, i)) = slots[k] else {
                continue;
            };
            let prev = self.state.players[s][i].contact;
            let yielded = res.disp[k].len() > Fp::from_milli(1);
            let mut budget = self.state.players[s][i].balance_budget as i64;
            let info = match contact[k] {
                Some((o, closing, glancing)) => {
                    let rel = bodies[o].pos - bodies[k].pos;
                    let dir_bam = if rel.len() > Fp::from_milli(1) { rel.to_bam() } else { 0 };
                    let closing_mm_s = closing.to_milli();
                    let now = (closing_mm_s * 1_000 / crate::avoidance::CONTACT_FULL_MM_S).clamp(0, 1_000);
                    let decayed = if prev.in_contact {
                        prev.strength_permille as i64 * crate::avoidance::CONTACT_DECAY_MILLI / 1_000
                    } else {
                        0
                    };
                    if bodies[o].team != bodies[k].team {
                        let share = crate::avoidance::absorbed_share(&bodies[k], &bodies[o]);
                        let loses = share >= Fp::HALF;
                        if loses {
                            let bal = bodies[k].balance as i64;
                            let drain = (crate::avoidance::BUDGET_DRAIN_BASE
                                + closing_mm_s / crate::avoidance::BUDGET_DRAIN_DIV)
                                * (150 - bal).max(50)
                                / 100;
                            budget = (budget - drain).max(0);
                        }
                        // Only a torso impact can knock a player over: the ladder runs when the hard
                        // core was reached this tick (the 0.81 m shell is personal space, the bodies
                        // have not touched), or at a new contact once the Balance budget is empty.
                        let impact = res.core[k] || (!prev.in_contact && budget == 0);
                        if impact && loses && closing_mm_s >= crate::avoidance::JOSTLE_CLOSING_MM_S {
                            let absorbed = closing.mul(share).to_milli();
                            let (tier, loss) = crate::avoidance::stumble_outcome(
                                &bodies[k],
                                absorbed,
                                glancing,
                                budget == 0,
                            );
                            if tier > 0 {
                                outcomes.push((k, tier, loss));
                                budget = budget.max(500);
                            }
                        }
                    } else {
                        budget = (budget + crate::avoidance::BUDGET_REFILL).min(1_000);
                    }
                    crate::state::ContactInfo {
                        dir_bam,
                        strength_permille: now.max(decayed) as u16,
                        in_contact: true,
                        other_is_carrier: bodies[o].carrier,
                        yielded_this_tick: yielded,
                    }
                }
                None => {
                    budget = (budget + crate::avoidance::BUDGET_REFILL).min(1_000);
                    crate::state::ContactInfo {
                        yielded_this_tick: yielded,
                        ..Default::default()
                    }
                }
            };
            let p = &mut self.state.players[s][i];
            p.contact = info;
            p.balance_budget = budget as u16;
        }
        // 5. Apply outcomes, the same ladder for every body (FIFA 12: "the player can keep moving
        //    with the ball when he is not charged too hard"; "both or just one of you may end up in
        //    a heap"): a STUMBLE slows the body for 18-60 ticks (Agility) with its own steering
        //    live and, for a carrier, forces a touch off his line while he keeps the ball; a FALL
        //    floors the body (`Stumbled`, 12-36 ticks by Agility) and a carrier releases the ball.
        for (k, tier, loss) in outcomes {
            let Some((s, i)) = slots[k] else {
                continue;
            };
            let carrier = bodies[k].carrier;
            // Off-line direction of a forced touch: perpendicular to the body's travel into the
            // contact (start-of-tick velocity: the contact itself may have stopped him), on the
            // side away from the opponent it lost to.
            let touch_dir = {
                let v_in = if vel0(k) != Vec2::ZERO { vel0(k) } else { bodies[k].vel };
                let travel = v_in.normalize_or_zero();
                let away = contact[k]
                    .map(|(o, _, _)| (bodies[k].pos - bodies[o].pos).normalize_or_zero())
                    .unwrap_or(Vec2::ZERO);
                let t = Vec2::new(-travel.y, travel.x);
                if t == Vec2::ZERO {
                    away
                } else if t.dot(away) < Fp::ZERO {
                    -t
                } else {
                    t
                }
            };
            let p = &mut self.state.players[s][i];
            p.vel = p.vel.scale(Fp::from_milli(1_000 - loss));
            let agi = crate::ai::agility(&p.attributes);
            if tier >= 2 {
                p.action = PlayerActionState::Stumbled {
                    ticks_left: crate::avoidance::fall_ticks(agi),
                };
                p.contact_stumble_ticks = 0;
                p.contact_stumble_speed_milli = 0;
                if carrier {
                    self.state.ball.owner = None;
                }
                continue;
            }
            let sev = ((loss - crate::avoidance::STUMBLE_LOSS_MIN_MILLI) * 1_000
                / (crate::avoidance::STUMBLE_LOSS_MAX_MILLI - crate::avoidance::STUMBLE_LOSS_MIN_MILLI))
                .clamp(0, 1_000);
            let (ticks, speed) = crate::avoidance::contact_stumble(sev, agi);
            p.contact_stumble_ticks = p.contact_stumble_ticks.max(ticks);
            p.contact_stumble_speed_milli = if p.contact_stumble_speed_milli == 0 {
                speed
            } else {
                p.contact_stumble_speed_milli.min(speed)
            };
            if carrier {
                // FIFA 13 "stumbling dribble touches": the ball is knocked off the carrier's line.
                self.forced_touch(touch_dir, sev);
            }
        }
    }

    /// Forced touch of a stumbling carrier (FIFA 13 "stumbling dribble touches"): the ball is
    /// pushed `FORCED_TOUCH_MIN_MM..=FORCED_TOUCH_MAX_MM` (by severity, permille) off the carrier's
    /// line along `dir`, and the next stride touch waits `FORCED_TOUCH_CD_TICKS`. The carrier keeps
    /// possession; the dribble's own reach limit still bounds how far the ball can run from him.
    fn forced_touch(&mut self, dir: Vec2, sev_milli: i64) {
        if dir == Vec2::ZERO || self.state.ball.owner.is_none() {
            return;
        }
        let push = crate::avoidance::FORCED_TOUCH_MIN_MM
            + (crate::avoidance::FORCED_TOUCH_MAX_MM - crate::avoidance::FORCED_TOUCH_MIN_MM) * sev_milli.clamp(0, 1_000)
                / 1_000;
        let off = dir.scale(Fp::from_milli(push));
        self.state.ball.pos.x += off.x;
        self.state.ball.pos.y += off.y;
        self.state.ball.dribble_touch_cd = self.state.ball.dribble_touch_cd.max(crate::avoidance::FORCED_TOUCH_CD_TICKS);
    }

    /// Gated contact rules for opponent pairs in body contact (rules, not impulses):
    /// - any hard contact (closing > 4.8 m/s) costs both players a little stamina;
    /// - shoulder challenge on the carrier only side-by-side (bearing within 50 deg of square) and at
    ///   speed (both > 3 m/s): the clearly stronger defender (Strength + shielding, >= 8) costs the
    ///   carrier speed (off-balance, keeps the ball);
    /// - fouls from body contact are judged by the referee pass (`referee_pass`, Law 12), not here.
    fn resolve_body_contacts(&mut self, bodies: &[crate::avoidance::Body], slots: &[Option<(usize, usize)>]) -> bool {
        let contact_r = Fp::from_milli(2 * crate::avoidance::BODY_RADIUS_MM);
        let n = bodies.len();
        for a in 0..n {
            for b in (a + 1)..n {
                let (Some((sa, ia)), Some((sb, ib))) = (slots[a], slots[b]) else {
                    continue;
                };
                if sa == sb || !bodies[a].active || !bodies[b].active {
                    continue;
                }
                let delta = bodies[b].pos - bodies[a].pos;
                let dist = delta.len();
                if dist >= contact_r {
                    continue;
                }
                let n_ab = if dist > Fp::from_milli(10) { delta.normalize_or_zero() } else { Vec2::new(Fp::ONE, Fp::ZERO) };
                let closing = -(bodies[b].vel - bodies[a].vel).dot(n_ab);
                if closing > Fp::from_milli(4_800) {
                    let min_stam = RulesProfile::of(&self.state).stamina_floor_pm();
                    for (s, i) in [(sa, ia), (sb, ib)] {
                        let p = &mut self.state.players[s][i];
                        p.stamina_permille = (p.stamina_permille - 2).max(min_stam);
                    }
                }
                let owner = self.state.ball.owner.map(|(os, oi)| (os.index(), oi));
                let (c, d, ci, di) = if owner == Some((sa, ia)) {
                    ((sa, ia), (sb, ib), a, b)
                } else if owner == Some((sb, ib)) {
                    ((sb, ib), (sa, ia), b, a)
                } else {
                    continue;
                };
                let carrier = &self.state.players[c.0][c.1];
                let def = &self.state.players[d.0][d.1];
                let c_fwd = Vec2::from_bam(carrier.facing_bam, Fp::ONE);
                let d_to_c = (bodies[ci].pos - bodies[di].pos).normalize_or_zero();
                let bearing = d_to_c.dot(c_fwd);
                let c_speed = bodies[ci].vel.len();
                let d_speed = bodies[di].vel.len();
                let side_by_side = bearing.abs() < Fp::from_milli(643);
                let shielding = is_pace_control_bits(self.state.prev_buttons[c.0], self.state.dual_map_controls[c.0]);
                if side_by_side && c_speed > Fp::from_milli(3_000) && d_speed > Fp::from_milli(3_000) {
                    let c_str = carrier.attributes.strength as i64
                        + if shielding { 8 + (carrier.stamina_permille as i64 * 8) / 1_000 } else { 0 };
                    let d_str = def.attributes.strength as i64;
                    // Round 5: a smoothstep in the Strength difference (0 at 0, 0.5 at the old step
                    // of 8, 1 at 16) scales the off-balance time instead of a hard step at 8.
                    let k = crate::avoidance::strength_contest_milli(d_str - c_str);
                    let drib_mit = carrier.attributes.dribbling / 14;
                    let full = 14_u8.saturating_sub(drib_mit) as i64;
                    let slow = (full * k / 1_000) as u8;
                    if slow >= 2 {
                        self.state.push_pull_slow_ticks[c.0] = self.state.push_pull_slow_ticks[c.0].max(slow);
                    }
                }
                // Fouls from this contact are judged by the referee pass (`referee_pass`).
            }
        }
        false
    }

    fn check_boundaries_and_goals(&mut self) {
        let half_len = self.state.format.half_length();
        let half_wid = self.state.format.half_width();
        let goal_half_w = self.state.format.goal_half_width();
        let goal_h = self.state.format.goal_height();
        let ball_margin = Fp::from_milli(110);

        let bx = self.state.ball.pos.x;
        let by = self.state.ball.pos.y;
        let bz = self.state.ball.pos.z;
        let prev = self.state.ball.prev_pos;

        // 1. Goal line (`|x| > half_len + ball_radius`) with exact 3D ray-plane `(y_at_line, z_at_line)` crossing!
        if bx.abs() > half_len + ball_margin {
            let crossed_pos_x = bx > Fp::ZERO;
            let goal_sign = if crossed_pos_x { 1_i64 } else { -1_i64 };
            let plane_x = Fp::from_milli(goal_sign * (half_len.to_milli() + ball_margin.to_milli()));
            let dx_step = bx - prev.x;
            let (y_at_line, z_at_line) = if dx_step.abs() > Fp::from_milli(2)
                && (prev.x.abs() <= half_len + ball_margin)
            {
                let t = ((plane_x - prev.x).div(dx_step)).clamp(Fp::ZERO, Fp::ONE);
                (prev.y.lerp(by, t), prev.z.lerp(bz, t))
            } else {
                (by, bz)
            };
            let entered_from_mouth = prev.x.abs() <= half_len + ball_margin
                || prev.y.abs() <= goal_half_w + Fp::from_milli(160);

            let home_attacks_pos_x = TeamSide::Home.attack_sign(self.state.second_half_swapped()) > 0;
            let attacking_team = if crossed_pos_x == home_attacks_pos_x {
                TeamSide::Home
            } else {
                TeamSide::Away
            };
            let defending_team = attacking_team.opponent();

            if entered_from_mouth
                && y_at_line.abs() < goal_half_w
                && z_at_line + Fp::from_milli(85) < goal_h
            {
                // IFAB Laws 8, 10, 13, 15, 16, 17: untouched restart restrictions!
                if let Some(rt) = self.state.restart_touch_state.take() {
                    if rt.taker_side != attacking_team {
                        // Direct own-goal from untouched restart -> Corner Kick to opponent!
                        self.rollback_pending_shot_on_target();
                        let cy = if y_at_line >= Fp::ZERO { 1_i64 } else { -1_i64 };
                        let spot = Vec2::from_milli(
                            goal_sign * (half_len.to_milli() - 500),
                            cy * (half_wid.to_milli() - 500),
                        );
                        self.emit_event(
                            MatchEventType::CornerKick,
                            attacking_team,
                            None,
                            None,
                            "Untouched restart into own net — corner kick".to_string(),
                        );
                        self.setup_set_piece(RestartKind::CornerKick, attacking_team, spot);
                        return;
                    } else if rt.indirect {
                        // Direct goal from Throw-In or Indirect Free Kick -> Goal Kick!
                        self.rollback_pending_shot_on_target();
                        let spot = Vec2::from_milli(goal_sign * (half_len.to_milli() - 4_200), 0);
                        self.emit_event(
                            MatchEventType::GoalKick,
                            defending_team,
                            None,
                            None,
                            "Untouched indirect restart — goal kick".to_string(),
                        );
                        self.setup_set_piece(RestartKind::GoalKick, defending_team, spot);
                        return;
                    }
                }
                // GOAL SCORED!
                self.record_goal(attacking_team);
                return;
            }

            // Out over goal line without scoring -> roll back tentative on-target shot & award Corner / Goal Kick
            if self.advantage_did_not_ensue() {
                return;
            }
            self.rollback_pending_shot_on_target();
            self.state.ball.owner = None;
            if self.state.ball.last_touch_team == Some(defending_team) {
                let corner_y_sign = if by >= Fp::ZERO { 1_i64 } else { -1_i64 };
                let spot = Vec2::from_milli(
                    goal_sign * (half_len.to_milli() - 500),
                    corner_y_sign * (half_wid.to_milli() - 500),
                );
                self.emit_event(
                    MatchEventType::CornerKick,
                    attacking_team,
                    None,
                    None,
                    "Corner kick".to_string(),
                );
                self.setup_set_piece(RestartKind::CornerKick, attacking_team, spot);
            } else {
                let spot = Vec2::from_milli(goal_sign * (half_len.to_milli() - 4_200), 0);
                self.emit_event(
                    MatchEventType::GoalKick,
                    defending_team,
                    None,
                    None,
                    "Goal kick".to_string(),
                );
                self.setup_set_piece(RestartKind::GoalKick, defending_team, spot);
            }
            return;
        }

        // 2. Touchline (`y > +half_wid` or `y < -half_wid`)
        if by.abs() > half_wid + ball_margin {
            if self.advantage_did_not_ensue() {
                return;
            }
            self.rollback_pending_shot_on_target();
            self.state.ball.owner = None;
            let throw_team = self
                .state
                .ball
                .last_touch_team
                .map(|t| t.opponent())
                .unwrap_or(TeamSide::Home);
            let y_sign = if by >= Fp::ZERO { 1_i64 } else { -1_i64 };
            let clamped_x = bx.clamp(
                -(half_len - Fp::from_milli(1_000)),
                half_len - Fp::from_milli(1_000),
            );
            let spot = Vec2::new(clamped_x, Fp::from_milli(y_sign * (half_wid.to_milli() - 250)));
            self.emit_event(
                MatchEventType::ThrowIn,
                throw_team,
                None,
                None,
                "Throw-in".to_string(),
            );
            self.setup_set_piece(RestartKind::ThrowIn, throw_team, spot);
        }
    }

    fn record_goal(&mut self, scoring_team: TeamSide) {
        let s_idx = scoring_team.index();
        let defending_team = scoring_team.opponent();
        self.state.score[s_idx] += 1;
        self.state.ball.owner = None;
        self.state.ball.shot_launched_tick = 0;
        self.flush_held_cards(Some(scoring_team));
        // Rush: a sin-binned player's timer drops 15 s for every goal his team concedes.
        for sb in &mut self.state.referee.sin_bin {
            if sb.side == defending_team {
                sb.ticks_left = sb.ticks_left.saturating_sub(crate::referee::SIN_BIN_GOAL_CREDIT_TICKS).max(1);
            }
        }
        self.state.restart_touch_state = None;
        let pending_sot = self.state.ball.pending_shot_on_target.take();
        // Preserve 82% entry momentum so the ball flies into the back of the 3D goal net before hitting the mesh!
        self.state.ball.vel = self.state.ball.vel.scale(Fp::from_milli(820));

        // IFAB Law 10 Own-Goal Check: if `defending_team` last touched the ball AND there was no
        // active on-target shot from `scoring_team` (nor a defending GK parry/graze of an attacking shot),
        // record an Own Goal (`OG`) instead of crediting a random forward!
        let gk_grazed_attacking_shot = self.state.ball.last_touch_player == Some((defending_team, 0))
            && self.state.ball.last_team_touch_meta[s_idx].is_some()
            && self.state.ball.deliberate_foot_backpass != Some(defending_team);
        let is_own_goal = self.state.ball.last_touch_team == Some(defending_team)
            && pending_sot.as_ref().is_none_or(|(ss, _)| *ss != scoring_team)
            && !gk_grazed_attacking_shot;
        if is_own_goal {
            let (og_id, og_name) = match self.state.ball.last_touch_meta.clone() {
                Some((ts, fid, fname)) if ts == defending_team => (Some(fid), fname),
                _ => (
                    None,
                    match defending_team {
                        TeamSide::Home => "Home",
                        TeamSide::Away => "Away",
                    }
                    .to_string(),
                ),
            };
            let celeb_idx = (self.state.players[s_idx].len() - 1).max(1);
            self.state.ball.assist_candidate = None;
            self.state.ball.pass_in_flight = None;
            self.emit_event(
                MatchEventType::Goal,
                scoring_team,
                og_id,
                None,
                format!("OWN GOAL! {og_name} (OG)"),
            );
            self.state.phase = MatchPhase::GoalScored {
                scoring_team,
                scorer_idx: celeb_idx,
                celebration_ticks: CELEBRATION_TICKS,
            };
            return;
        }

        // Credit scorer using substitution-safe `last_touch_meta`, then `pending_sot` (exact shooter
        // of an on-target deflected strike), then `last_team_touch_meta`!
        let (scorer_id, scorer_name, scorer_idx) = match self.state.ball.last_touch_meta.clone() {
            Some((touch_side, fid, fname)) if touch_side == scoring_team && !fid.is_empty() => {
                let cur_slot = self.state.players[s_idx]
                    .iter()
                    .position(|p| p.footballer_id == fid)
                    .or_else(|| {
                        self.state
                            .ball
                            .last_touch_player
                            .and_then(|(ts, idx)| (ts == scoring_team).then_some(idx))
                    })
                    .unwrap_or((self.state.players[s_idx].len() - 1).max(1));
                (fid, fname, cur_slot)
            }
            _ => {
                let valid_shot_fid = match pending_sot.clone() {
                    Some((ss, shot_fid)) if ss == scoring_team && !shot_fid.is_empty() => {
                        Some(shot_fid)
                    }
                    _ => None,
                };
                if let Some(shot_fid) = valid_shot_fid {
                    let cur_slot = self.state.players[s_idx]
                        .iter()
                        .position(|p| p.footballer_id == shot_fid)
                        .unwrap_or((self.state.players[s_idx].len() - 1).max(1));
                    let s_name = self
                        .state
                        .player_stats_mut_by_id(scoring_team, &shot_fid)
                        .map(|st| st.name.clone())
                        .unwrap_or_else(|| self.state.players[s_idx][cur_slot].name.clone());
                    (shot_fid, s_name, cur_slot)
                } else if let Some((fid, fname)) = self.state.ball.last_team_touch_meta[s_idx].clone() {
                    if !fid.is_empty() {
                        let cur_slot = self.state.players[s_idx]
                            .iter()
                            .position(|p| p.footballer_id == fid)
                            .unwrap_or((self.state.players[s_idx].len() - 1).max(1));
                        (fid, fname, cur_slot)
                    } else {
                        let slot = (self.state.players[s_idx].len() - 1).max(1);
                        (
                            self.state.players[s_idx][slot].footballer_id.clone(),
                            self.state.players[s_idx][slot].name.clone(),
                            slot,
                        )
                    }
                } else {
                    let slot = match self.state.ball.last_touch_player {
                        Some((touch_side, idx)) if touch_side == scoring_team => idx,
                        _ => {
                            let ball_xy = self.state.ball.pos.xy();
                            let mut best = (self.state.players[s_idx].len() - 1).max(1);
                            let mut best_d = Fp::from_int(9999);
                            for (i, p) in self.state.players[s_idx].iter().enumerate().skip(1) {
                                let d = p.pos.dist(ball_xy);
                                if d < best_d {
                                    best_d = d;
                                    best = i;
                                }
                            }
                            best
                        }
                    };
                    (
                        self.state.players[s_idx][slot].footballer_id.clone(),
                        self.state.players[s_idx][slot].name.clone(),
                        slot,
                    )
                }
            }
        };

        if let Some(st) = self.state.player_stats_mut_by_id(scoring_team, &scorer_id) {
            st.goals += 1;
        } else if scorer_idx < self.state.player_stats[s_idx].len() {
            self.state.player_stats[s_idx][scorer_idx].goals += 1;
        }

        // Check assist within 420 ticks (7 seconds) using substitution-safe identity
        let mut assist_id: Option<String> = None;
        let mut detail = format!("GOAL! {scorer_name}");
        if let Some(cand) = self.state.ball.assist_candidate.clone() {
            let recv_matches = if !cand.receiver_id.is_empty() {
                cand.receiver_id == scorer_id
            } else {
                cand.receiver_idx == scorer_idx
            };
            let distinct_passer = if !cand.passer_id.is_empty() {
                cand.passer_id != scorer_id
            } else {
                cand.passer_idx != scorer_idx
            };
            if cand.team == scoring_team
                && recv_matches
                && distinct_passer
                && self.state.tick.saturating_sub(cand.completed_tick) <= 420
            {
                let (a_id, a_name) = if !cand.passer_id.is_empty() {
                    (cand.passer_id.clone(), cand.passer_name.clone())
                } else {
                    (
                        self.state.players[s_idx][cand.passer_idx]
                            .footballer_id
                            .clone(),
                        self.state.players[s_idx][cand.passer_idx].name.clone(),
                    )
                };
                if let Some(ast) = self.state.player_stats_mut_by_id(scoring_team, &a_id) {
                    ast.assists += 1;
                } else if cand.passer_idx < self.state.player_stats[s_idx].len() {
                    self.state.player_stats[s_idx][cand.passer_idx].assists += 1;
                }
                assist_id = Some(a_id);
                detail = format!("GOAL! {scorer_name} (assist: {a_name})");
            }
        }
        self.state.ball.assist_candidate = None;
        self.state.ball.pass_in_flight = None;

        self.emit_event(
            MatchEventType::Goal,
            scoring_team,
            Some(scorer_id),
            assist_id,
            detail,
        );

        self.state.phase = MatchPhase::GoalScored {
            scoring_team,
            scorer_idx,
            celebration_ticks: CELEBRATION_TICKS,
        };
    }

    fn check_clock_whistle(&mut self) {
        let half_limit = self.state.rules.half_duration_ticks;
        let full_limit = half_limit.saturating_mul(2);
        let et_half = (half_limit / 3).max(180);
        let et_first_limit = full_limit.saturating_add(et_half);
        let et_full_limit = full_limit.saturating_add(et_half.saturating_mul(2));

        // FIFA Last-Attack Stoppage Protection (`<= 150 ticks = 2.5s`): never blow the whistle mid-shot,
        // mid-cross, or while an attacker is actively driving inside the final 16.5m box zone!
        let danger_zone_x = self.state.format.half_length() - Fp::from_milli(16_500);
        let active_box_attack = self.state.ball.pos.x.abs() > danger_zone_x
            && match self.state.ball.owner {
                Some((owner_side, idx)) if idx != 0 => {
                    let att_sign = owner_side.attack_sign(self.state.second_half_swapped());
                    self.state.ball.pos.x.to_milli() * att_sign > danger_zone_x.to_milli()
                }
                None => self.state.ball.vel.xy().len() > Fp::from_milli(5_500),
                _ => false,
            };

        // EA FC Rush: one continuous period, no half-time (the clock still runs 2 x half).
        let single_period = RulesProfile::of(&self.state).single_period();
        if self.state.half == 1 && !single_period && self.state.clock_ticks >= half_limit {
            if active_box_attack && self.state.clock_ticks < half_limit + 150 {
                return;
            }
            self.rollback_pending_shot_on_target();
            self.flush_pending_advantage_card();
            self.emit_event(
                MatchEventType::HalfTime,
                TeamSide::Home,
                None,
                None,
                format!(
                    "Half-time: {} {} - {} {}",
                    self.state.teams[0].short_name,
                    self.state.score[0],
                    self.state.score[1],
                    self.state.teams[1].short_name
                ),
            );
            self.state.phase = MatchPhase::HalfTime { wait_ticks: 60 };
        } else if (self.state.half == 2 || (single_period && self.state.half == 1))
            && self.state.clock_ticks >= full_limit
        {
            if active_box_attack && self.state.clock_ticks < full_limit + 150 {
                return;
            }
            self.rollback_pending_shot_on_target();
            self.flush_pending_advantage_card();
            if self.state.rules.extra_time_enabled && self.state.score[0] == self.state.score[1] {
                // Single period: extra time follows as if after a second half.
                self.state.half = 2;
                self.emit_event(
                    MatchEventType::HalfTime,
                    TeamSide::Home,
                    None,
                    None,
                    format!(
                        "End of regulation ({} - {}) — Extra Time!",
                        self.state.score[0], self.state.score[1]
                    ),
                );
                self.state.phase = MatchPhase::HalfTime { wait_ticks: 60 };
            } else {
                self.finish_full_time();
            }
        } else if self.state.half == 3 && self.state.clock_ticks >= et_first_limit {
            if active_box_attack && self.state.clock_ticks < et_first_limit + 150 {
                return;
            }
            self.rollback_pending_shot_on_target();
            self.flush_pending_advantage_card();
            self.emit_event(
                MatchEventType::HalfTime,
                TeamSide::Home,
                None,
                None,
                format!(
                    "Extra time half-time: {} {} - {} {}",
                    self.state.teams[0].short_name,
                    self.state.score[0],
                    self.state.score[1],
                    self.state.teams[1].short_name
                ),
            );
            self.state.phase = MatchPhase::HalfTime { wait_ticks: 45 };
        } else if self.state.half >= 4 && self.state.clock_ticks >= et_full_limit {
            if active_box_attack && self.state.clock_ticks < et_full_limit + 150 {
                return;
            }
            self.rollback_pending_shot_on_target();
            self.flush_pending_advantage_card();
            if self.state.score[0] == self.state.score[1] {
                self.resolve_penalty_shootout();
            }
            self.finish_full_time();
        }
    }

    fn finish_full_time(&mut self) {
        let summary = match self.state.shootout_score {
            Some([hp, ap]) => format!(
                "Full-time (AET, Pens {hp}-{ap}): {} {} - {} {}",
                self.state.teams[0].short_name,
                self.state.score[0],
                self.state.score[1],
                self.state.teams[1].short_name
            ),
            None if self.state.went_to_extra_time => format!(
                "Full-time (AET): {} {} - {} {}",
                self.state.teams[0].short_name,
                self.state.score[0],
                self.state.score[1],
                self.state.teams[1].short_name
            ),
            None => format!(
                "Full-time: {} {} - {} {}",
                self.state.teams[0].short_name,
                self.state.score[0],
                self.state.score[1],
                self.state.teams[1].short_name
            ),
        };
        self.emit_event(MatchEventType::FullTime, TeamSide::Home, None, None, summary);
        self.state.phase = MatchPhase::FullTime;
    }

    fn resolve_penalty_shootout(&mut self) {
        self.emit_event(
            MatchEventType::PenaltyShootoutStart,
            TeamSide::Home,
            None,
            None,
            "Scores level after 120' — Penalty Shootout!".to_string(),
        );

        let takers_for = |players: &[PlayerState]| -> Vec<usize> {
            let mut order: Vec<usize> = (1..players.len())
                .rev()
                .filter(|&i| !players[i].sent_off)
                .collect();
            if !players[0].sent_off {
                order.push(0);
            }
            if order.is_empty() {
                order.push(0);
            }
            order
        };

        let home_order = takers_for(&self.state.players[0]);
        let away_order = takers_for(&self.state.players[1]);
        let mut h_pens: u8 = 0;
        let mut a_pens: u8 = 0;

        for round in 0..25_usize {
            // Home kick
            {
                let idx = home_order[round % home_order.len()];
                let sht = self.state.players[0][idx].attributes.shooting as i32;
                let gk = self.state.players[1][0].attributes.goalkeeping as i32;
                let fid = self.state.players[0][idx].footballer_id.clone();
                let name = self.state.players[0][idx].name.clone();
                let pct = (58 + sht / 2 - gk / 3).clamp(48, 88) as u32;
                if self.state.rng.chance_percent(pct) {
                    h_pens = h_pens.saturating_add(1);
                    self.emit_event(
                        MatchEventType::ShootoutGoal,
                        TeamSide::Home,
                        Some(fid),
                        None,
                        format!("Shootout R{}: {name} scores! ({h_pens}-{a_pens})", round + 1),
                    );
                } else {
                    self.emit_event(
                        MatchEventType::ShootoutMiss,
                        TeamSide::Home,
                        Some(fid),
                        None,
                        format!("Shootout R{}: {name} saved/missed ({h_pens}-{a_pens})", round + 1),
                    );
                }
            }

            if round < 5 {
                let rem_h = (4 - round) as u8;
                let rem_a = (5 - round) as u8;
                if h_pens > a_pens + rem_a || a_pens > h_pens + rem_h {
                    break;
                }
            }

            // Away kick
            {
                let idx = away_order[round % away_order.len()];
                let sht = self.state.players[1][idx].attributes.shooting as i32;
                let gk = self.state.players[0][0].attributes.goalkeeping as i32;
                let fid = self.state.players[1][idx].footballer_id.clone();
                let name = self.state.players[1][idx].name.clone();
                let pct = (58 + sht / 2 - gk / 3).clamp(48, 88) as u32;
                if self.state.rng.chance_percent(pct) {
                    a_pens = a_pens.saturating_add(1);
                    self.emit_event(
                        MatchEventType::ShootoutGoal,
                        TeamSide::Away,
                        Some(fid),
                        None,
                        format!("Shootout R{}: {name} scores! ({h_pens}-{a_pens})", round + 1),
                    );
                } else {
                    self.emit_event(
                        MatchEventType::ShootoutMiss,
                        TeamSide::Away,
                        Some(fid),
                        None,
                        format!("Shootout R{}: {name} saved/missed ({h_pens}-{a_pens})", round + 1),
                    );
                }
            }

            if round < 5 {
                let rem = (4 - round) as u8;
                if h_pens > a_pens + rem || a_pens > h_pens + rem {
                    break;
                }
            } else if h_pens != a_pens {
                break;
            }
        }

        if h_pens == a_pens {
            if self.state.rng.chance_percent(50) {
                h_pens = h_pens.saturating_add(1);
            } else {
                a_pens = a_pens.saturating_add(1);
            }
        }
        self.state.shootout_score = Some([h_pens, a_pens]);
    }

    fn emit_event(
        &mut self,
        event_type: MatchEventType,
        team: TeamSide,
        footballer_id: Option<String>,
        assist_footballer_id: Option<String>,
        detail: String,
    ) {
        let ev = MatchEvent {
            tick: self.state.tick,
            minute: self.state.display_minute(),
            event_type,
            team,
            footballer_id,
            assist_footballer_id,
            pos_mm: (
                self.state.ball.pos.x.to_milli(),
                self.state.ball.pos.y.to_milli(),
            ),
            detail,
            call: None,
        };
        self.state.pending_events.push(ev.clone());
        self.state.recorded_events.push(ev);
    }
}

/// Turf rolling resistance of the free ball (Coulomb term, mm/s^2). One ball, one pitch surface:
/// the same in every format (EA: Rush harnesses "the same gameplay controls and football mechanics
/// of 11v11"). The former 5v5 value (1.75 m/s^2) was a per-format retune; the 11v11 value is the
/// FIFA-calibrated one (`docs/one-player-model.md`).
pub const BALL_ROLL_DECEL_MM_S2: i64 = 1_880;
/// Base vertical restitution of a bounce on turf (permille), before the topspin modifier. Same in
/// every format (was 610 in 5v5, 585 in 11v11).
pub const BALL_TURF_RESTITUTION_PM: i64 = 585;

/// A CPU or auto-pilot shot with an opponent within this distance is struck with at most
/// `PRESSED_SHOT_CHARGE_UNITS` of charge (a quick release).
const PRESSED_SHOT_RELEASE_MM: i64 = 2_500;
const PRESSED_SHOT_CHARGE_UNITS: u8 = 4;

/// Corner taker's default aim: this deep in the penalty area on the reference 16.5 m area
/// (`MatchFormat::box_deep`).
pub const CORNER_AIM_DEPTH_MM: i64 = 9_800;
/// Opponents are placed this far beyond the restart distance (Law 1 circle radius).
pub const RESTART_DISTANCE_MARGIN_MM: i64 = 100;
/// A free kick this close to the goal gets a wall (the strike and the goal are the same in every
/// format; was 24 m in 5v5).
pub const FREE_KICK_WALL_RANGE_MM: i64 = 35_000;

/// Ticks after a kick during which the kicker cannot touch the ball again (same body, every format;
/// was 24 in 5v5, 20 in 11v11).
pub const KICKER_LOCKOUT_TICKS: u8 = 20;
/// Recovery cooldown of the kicker after a kick, in ticks (was 7 in 5v5, 10 in 11v11).
pub const KICK_COOLDOWN_TICKS: u8 = 10;
/// Side-spin of a finesse finish (mm/s^2 of curl; was 5.4 in 5v5, 4.95 in 11v11).
pub const FINESSE_CURL_MM_S2: i64 = 4_950;

/// Shot direction error (one standard deviation, microradians) per point of `105 - Shooting`: a
/// Shooting 84 driven shot struck clean and unpressured spreads 200 mrad (11.5 degrees).
pub const SHOT_ERR_URAD_PER_PT: i64 = 9_500;
/// The range below which a shot's miss distance stops shrinking: inside 9 m shots are taken
/// first time and under pressure, and miss the posts about as often as from 9 m.
pub const SHOT_ERR_MIN_RANGE_MM: i64 = 9_000;
/// A defender this close to the shooter adds the whole pressure error (`SHOT_PRESSURE_ERR_PM`).
pub const SHOT_PRESSURE_NEAR_MM: i64 = 1_000;
/// A defender further than this adds none.
pub const SHOT_PRESSURE_FAR_MM: i64 = 2_000;
/// Share (permille) a defender on the shooter adds to the shot error.
pub const SHOT_PRESSURE_ERR_PM: i64 = 250;
/// Range at which the CPU's over-the-bar share is its level's `shot_sky_pm` (0.5x to 2x with range).
pub const SHOT_SKY_REF_RANGE_MM: i64 = 14_000;
/// Header direction error (one standard deviation, microradians) per point of `110 - Shooting`.
pub const HEADER_ERR_URAD_PER_PT: i64 = 15_600;
/// Share (permille) of headers at goal that go over the bar.
pub const HEADER_OVER_PM: i64 = 320;
/// A header goes for goal within this distance of the goal line (9 in 10 real headed attempts
/// are from inside 12.7 m).
pub const HEADER_AT_GOAL_MAX_MM: i64 = 12_500;

/// Free flight of a struck ball to the goal line `x = goal_x`: where it crosses (`y`, `z`), or
/// `None` when it stops or turns back first. Players and the goal frame are ignored.
pub fn predict_goal_line_crossing(
    mut pos: Vec3,
    mut vel: Vec3,
    mut spin_side: Fp,
    mut spin_top: Fp,
    goal_x: Fp,
) -> Option<(Fp, Fp)> {
    let ahead = goal_x >= pos.x;
    for _ in 0..360 {
        let prev = pos;
        step_free_ball_kinematics(&mut pos, &mut vel, &mut spin_side, &mut spin_top);
        if (pos.x >= goal_x) == ahead {
            let span = pos.x - prev.x;
            if span.abs() < Fp::from_milli(1) {
                return Some((pos.y, pos.z));
            }
            let frac = (goal_x - prev.x).div(span);
            return Some((prev.y + (pos.y - prev.y).mul(frac), prev.z + (pos.z - prev.z).mul(frac)));
        }
        if vel.xy().len() < Fp::from_milli(300) {
            return None;
        }
    }
    None
}
/// Facing turn of a scripted (non-free-movement) body per tick, from standing (pivot) down to a
/// full sprint, in BAM (was 5400 / 2850 in 5v5, 3900 / 2100 in 11v11).
pub const SCRIPTED_TURN_PIVOT_BAM: i64 = 3_900;
pub const SCRIPTED_TURN_SPRINT_BAM: i64 = 2_100;

/// Shared 60 Hz free-ball 3D kinematics stepper (quadratic air drag, speed-proportional horizontal &
/// vertical Magnus forces, single-decay turf rolling resistance, and rigid-body oblique spin bounce),
/// guaranteeing 100% trajectory parity between `MatchSimulation::step_ball` and `ai::predict_ball_3d_at_ticks`.
pub(crate) fn step_free_ball_kinematics(
    pos: &mut Vec3,
    vel: &mut Vec3,
    spin_side: &mut Fp,
    spin_top: &mut Fp,
) {
    let dt = Fp::from_ratio(1, TICKS_PER_SECOND as i64);
    let speed_xy = vel.xy().len();
    let spd_scale = speed_xy
        .div(Fp::from_milli(15_500))
        .clamp(Fp::from_milli(450), Fp::from_milli(1_380));

    // Speed-proportional horizontal Magnus curve ($F_M \propto \omega \times v$): full aerodynamic bend in air, subtle English on grass
    if speed_xy > Fp::from_milli(1_800) && spin_side.abs() > Fp::from_milli(45) {
        let perp = Vec2::new(-vel.y, vel.x).normalize_or_zero();
        let surf_mult = if pos.z > Fp::from_milli(35) {
            Fp::from_milli(1_080)
        } else {
            Fp::from_milli(310)
        };
        let magnus_accel = spin_side.mul(surf_mult).mul(spd_scale);
        vel.x += perp.x.mul(magnus_accel).mul(dt);
        vel.y += perp.y.mul(magnus_accel).mul(dt);
        if pos.z > Fp::from_milli(45) {
            *spin_side = spin_side.mul(Fp::from_milli(991));
        }
    }

    // Quadratic aerodynamic drag + speed-proportional vertical Magnus lift/dip in air vs natural grass rolling friction
    if pos.z > Fp::from_milli(45) {
        let speed_3d = (vel.xy().len_sq() + vel.z.mul(vel.z)).sqrt();
        let drag_loss = speed_3d.mul(Fp::from_milli(14)).mul(dt);
        let air_keep = (Fp::ONE - drag_loss).clamp(Fp::from_milli(978), Fp::from_milli(999));
        vel.x = vel.x.mul(air_keep);
        vel.y = vel.y.mul(air_keep);
        vel.z = vel.z.mul(air_keep);

        if speed_xy > Fp::from_milli(2_200) && spin_top.abs() > Fp::from_milli(40) {
            let vert_magnus = (-*spin_top).mul(Fp::from_milli(720)).mul(spd_scale);
            vel.z += vert_magnus.mul(dt);
            *spin_top = spin_top.mul(Fp::from_milli(992));
        }
        vel.z -= Fp::from_milli(9_810).mul(dt);
    } else {
        let decel = Fp::from_milli(BALL_ROLL_DECEL_MM_S2).mul(dt);
        let v_xy = vel.xy();
        let len = v_xy.len();
        if len <= decel {
            vel.x = Fp::ZERO;
            vel.y = Fp::ZERO;
        } else {
            let next_xy = v_xy - v_xy.normalize_or_zero().scale(decel);
            let grass_viscous = Fp::from_milli(997);
            vel.x = next_xy.x.mul(grass_viscous);
            vel.y = next_xy.y.mul(grass_viscous);
        }
        *spin_top = spin_top.mul(Fp::from_milli(930));
        *spin_side = spin_side.mul(Fp::from_milli(945));
        if vel.z < Fp::ZERO {
            vel.z = Fp::ZERO;
        }
        pos.z = Fp::ZERO;
    }

    *pos = *pos + vel.scale(dt);

    // Rigid-body oblique spin-to-turf bounce (`v_slip = v_t - R * omega_top` + forward skid topspin)
    if pos.z < Fp::ZERO {
        pos.z = Fp::ZERO;
        if vel.z < Fp::from_milli(-720) {
            let base_rest = Fp::from_milli(BALL_TURF_RESTITUTION_PM);
            let spin_clamped = (*spin_top).clamp(Fp::from_milli(-2_600), Fp::from_milli(2_800));
            let rest_mod = Fp::ONE - spin_clamped.mul(Fp::from_milli(42));
            let restitution = base_rest.mul(rest_mod).clamp(Fp::from_milli(480), Fp::from_milli(690));
            vel.z = (-vel.z).mul(restitution);

            let v_xy = vel.xy();
            let spd_xy = v_xy.len();
            if spd_xy > Fp::from_milli(180) {
                let fwd = v_xy.normalize_or_zero();
                let perp = Vec2::new(-fwd.y, fwd.x);
                let horiz_keep = (Fp::from_milli(855) + spin_clamped.mul(Fp::from_milli(48)))
                    .clamp(Fp::from_milli(715), Fp::from_milli(935));
                let skid_add = spin_clamped.mul(Fp::from_milli(280));
                let side_kick = (*spin_side)
                    .clamp(Fp::from_milli(-5_500), Fp::from_milli(5_500))
                    .mul(Fp::from_milli(165));
                let next_spd = (spd_xy.mul(horiz_keep) + skid_add).max(Fp::ZERO);
                let bounced_xy = fwd.scale(next_spd) + perp.scale(side_kick);
                vel.x = bounced_xy.x;
                vel.y = bounced_xy.y;
                // Oblique turf grip imparts natural forward topspin when landing without heavy backspin
                *spin_top = spin_top.mul(Fp::from_milli(620))
                    + spd_xy.mul(Fp::from_milli(75)).min(Fp::from_milli(850));
            } else {
                vel.x = vel.x.mul(Fp::from_milli(820));
                vel.y = vel.y.mul(Fp::from_milli(820));
                *spin_top = spin_top.mul(Fp::from_milli(620));
            }
            *spin_side = spin_side.mul(Fp::from_milli(720));
        } else {
            vel.z = Fp::ZERO;
        }
    }
}

#[inline]
/// Contact outcome gate: the carrier keeps his feet when his Balance (mean of agility and strength;
/// the attribute set has no Balance stat) beats the challenger's Strength by 10 or more.
fn carrier_keeps_balance(carrier: &crate::snapshot::PlayerAttributes, challenger: &crate::snapshot::PlayerAttributes) -> bool {
    let balance = (crate::ai::agility(carrier) + carrier.strength as i64) / 2;
    balance >= challenger.strength as i64 + 10
}

fn def_pos_ahead(pos: Vec2, fwd: Vec2, dist_mm: i64) -> Vec2 {
    pos + fwd.scale(Fp::from_milli(dist_mm))
}

fn point_to_segment_dist_and_t(p: Vec2, a: Vec2, b: Vec2) -> (Fp, Fp) {
    let ab = b - a;
    let ab_len_sq = ab.len_sq();
    let t = if ab_len_sq > Fp::from_milli(1) {
        (p - a).dot(ab).div(ab_len_sq).clamp(Fp::ZERO, Fp::ONE)
    } else {
        Fp::ZERO
    };
    let closest = a + ab.scale(t);
    (p.dist(closest), t)
}

/// Computes the first intersection point along segment `a -> b` against a circle of `radius` at `center`
/// so swept high-speed post/crossbar strikes always produce an outward normal opposing incoming travel (`vn < 0`).
fn segment_circle_first_hit(center: Vec2, radius: Fp, a: Vec2, b: Vec2) -> Option<Vec2> {
    let start_delta = a - center;
    let start_dist = start_delta.len();
    if start_dist < radius {
        let out_dir = if start_dist > Fp::from_milli(2) {
            start_delta.normalize_or_zero()
        } else if (b - a).len() > Fp::from_milli(1) {
            (-(b - a)).normalize_or_zero()
        } else {
            Vec2::new(Fp::NEG_ONE, Fp::ZERO)
        };
        return Some(center + out_dir.scale(radius));
    }
    let ab = b - a;
    let len = ab.len();
    if len <= Fp::from_milli(1) {
        return None;
    }
    let u = ab.scale(Fp::ONE.div(len));
    let ac = center - a;
    let s_closest = ac.dot(u);
    let s_clamped = s_closest.clamp(Fp::ZERO, len);
    let closest = a + u.scale(s_clamped);
    if closest.dist(center) >= radius {
        return None;
    }
    let perp_vec = (a + u.scale(s_closest)) - center;
    let r_sq = radius.mul(radius);
    let half_chord = (r_sq - perp_vec.len_sq()).max(Fp::ZERO).sqrt();
    let s_entry = (s_closest - half_chord).clamp(Fp::ZERO, len);
    Some(a + u.scale(s_entry))
}

/// Returns true when Finesse / Driven modifier is active (`RB / R1` `BTN_FINESSE`).
/// Legacy single-map frames (`!dual_map`) preserve `BTN_JOCKEY` without `BTN_PACE_CONTROL`;
/// dual-map (`ControlProfile`) frames never leak defensive `BTN_JOCKEY` into attacking Finesse.
#[inline]
const fn is_finesse_pressed(inp: InputFrame, dual_map: bool) -> bool {
    if dual_map {
        inp.pressed(BTN_FINESSE)
    } else {
        inp.pressed(BTN_FINESSE) || (inp.pressed(BTN_JOCKEY) && !inp.pressed(BTN_PACE_CONTROL))
    }
}

/// Returns true when Pace Control / Close Shielding / Skill Modifier is active (`LT / L2` `BTN_PACE_CONTROL`).
/// Legacy single-map frames (`!dual_map`) preserve `BTN_JOCKEY`; dual-map frames keep defensive `BTN_JOCKEY` separate.
#[inline]
const fn is_pace_control_bits(buttons: u16, dual_map: bool) -> bool {
    if dual_map {
        (buttons & BTN_PACE_CONTROL) != 0
    } else {
        (buttons & (BTN_PACE_CONTROL | BTN_JOCKEY)) != 0
    }
}

#[inline]
const fn is_pace_control_pressed(inp: InputFrame, dual_map: bool) -> bool {
    is_pace_control_bits(inp.buttons, dual_map)
}

/// Solves the launch speed of a ground pass that covers `dist` and arrives at `target_arrival_spd`,
/// by integrating `step_free_ball_kinematics`'s rolling model *backwards* tick by tick:
/// the forward step is `v' = (v - c*dt) * 0.997` (Coulomb turf resistance `c = 1.75 / 1.88 m/s^2`
/// plus viscous grass damping `~0.18 s^-1`), then `x += v' * dt`. The inverse is exact for the
/// discrete stepper (no `ln`/`sqrt` approximation), fully fixed-point and bounded to 10 s of roll.
/// Launch speed of a ground pass (`execute_kick`), solved so the ball arrives `solver_dist` away at
/// the power bar's arrival speed: 5.2-10 m/s for an ordinary pass (capped under Assisted passing at
/// `4.2 m/s + 0.32 /s x d`, never under 6.2 m/s; 8.2 m/s without assistance), 4.2-8 m/s for a
/// through ball (never under 8.6 m/s). `zip` is the extra pace of a pass threaded past a blocker.
fn ground_pass_launch_speed(solver_dist: Fp, charge_norm: Fp, through: bool, assisted: bool, zip: Fp) -> Fp {
    if through {
        let target_arr = Fp::from_milli(4_200) + charge_norm.mul(Fp::from_milli(3_800));
        (solve_ground_pass_speed(solver_dist, target_arr) + zip).clamp(Fp::from_milli(8_600), Fp::from_milli(22_800))
    } else {
        let charged_arr = Fp::from_milli(5_200) + charge_norm.mul(Fp::from_milli(4_800));
        let (target_arr, min_spd) = if assisted {
            (
                charged_arr.min(Fp::from_milli(4_200) + solver_dist.mul(Fp::from_milli(320))),
                Fp::from_milli(6_200),
            )
        } else {
            (charged_arr, Fp::from_milli(8_200))
        };
        (solve_ground_pass_speed(solver_dist, target_arr) + zip).clamp(min_spd, Fp::from_milli(22_800))
    }
}

fn solve_ground_pass_speed(dist: Fp, target_arrival_spd: Fp) -> Fp {
    let dt = Fp::from_ratio(1, TICKS_PER_SECOND as i64);
    let decel = Fp::from_milli(BALL_ROLL_DECEL_MM_S2).mul(dt);
    let keep = Fp::from_milli(997);
    let dist = dist.max(Fp::ZERO);
    let mut v = target_arrival_spd.max(decel + Fp::from_milli(1));
    let mut covered = Fp::ZERO;
    for _ in 0..(10 * TICKS_PER_SECOND) {
        let step = v.mul(dt);
        let v_prev = v.div(keep) + decel;
        if covered + step >= dist {
            // Fractional final tick: interpolate between this tick's speed and the previous one.
            let frac = if step > Fp::ZERO {
                (dist - covered).div(step).clamp(Fp::ZERO, Fp::ONE)
            } else {
                Fp::ZERO
            };
            return v + (v_prev - v).mul(frac);
        }
        covered += step;
        v = v_prev;
    }
    v
}

/// Solves `(v_xy, v_z)` for aerial crosses & lobs so the ball is `dist` downrange at height `target_z`
/// after `flight_t`. An analytic drag/Magnus-compensated guess is refined by shooting: the exact shared
/// `step_free_ball_kinematics` stepper (quadratic drag, gravity, vertical Magnus with spin decay) is run
/// forward for `flight_t` and the launch is corrected (`v_xy *= dist / x_T`, `v_z += (z* - z_T) / t`).
/// Four fixed iterations keep this deterministic and bounded (~4 x 120 stepper calls per kick).
fn solve_ballistic_lob_launch(
    dist: Fp,
    launch_z: Fp,
    target_z: Fp,
    flight_t: Fp,
    spin_top: Fp,
) -> (Fp, Fp) {
    let t = flight_t.max(Fp::from_milli(350));
    // Initial guess: first-order analytic inversion of drag + effective gravity incl. vertical Magnus.
    let drag_comp = (Fp::ONE + dist.mul(Fp::from_milli(7))).clamp(Fp::ONE, Fp::from_milli(1_320));
    let mut v_xy = dist.div(t).mul(drag_comp);
    let g_eff = (Fp::from_milli(9_810) + spin_top.mul(Fp::from_milli(720)))
        .clamp(Fp::from_milli(6_800), Fp::from_milli(12_800));
    let mut v_z =
        ((target_z - launch_z).div(t) + g_eff.mul(t).mul(Fp::HALF)).mul(Fp::from_milli(1_040));

    let n_ticks = (t.mul(Fp::from_int(TICKS_PER_SECOND as i32)).to_milli() + 500) / 1_000;
    let n_ticks = n_ticks.clamp(1, 4 * TICKS_PER_SECOND as i64);
    for _ in 0..4 {
        let mut pos = Vec3::new(Fp::ZERO, Fp::ZERO, launch_z);
        let mut vel = Vec3::new(v_xy, Fp::ZERO, v_z);
        let mut spin_side = Fp::ZERO;
        let mut spin_t = spin_top;
        for _ in 0..n_ticks {
            step_free_ball_kinematics(&mut pos, &mut vel, &mut spin_side, &mut spin_t);
        }
        if pos.x > Fp::from_milli(500) {
            v_xy = v_xy
                .mul(dist.div(pos.x))
                .clamp(Fp::from_milli(1_000), Fp::from_milli(40_000));
        }
        v_z = (v_z + (target_z - pos.z).div(t)).clamp(Fp::from_milli(-2_000), Fp::from_milli(16_000));
    }
    (v_xy, v_z)
}

// Re-export angle_diff_bam / atan2_bam silence check if needed by callers
const _: fn(u16, u16) -> i16 = angle_diff_bam;
const _: fn(Fp, Fp) -> u16 = atan2_bam;

// ============================================================================
// Aerial contest selection: only ONE legitimate outfield contestant per team leaps for a loose high ball.
// ============================================================================

/// Standing forehead height assumed by aerial contact ranking (`p.z + 1.62..1.65m`).
const AERIAL_FOREHEAD_MM: i64 = 1_620;
/// Below this contact height the ball is chested / controlled on the ground (outfield standing reach `1.48m`).
const AERIAL_MIN_JUMP_BALL_MM: i64 = 1_550;
/// Comfortable standing-header ceiling: a DROPPING ball below this is simply let down onto the chest.
const AERIAL_COMFORT_HEADER_MM: i64 = 1_750;
/// Landing recovery (`0.7s`) before the same player may leave the ground again.
const AERIAL_JUMP_RECOVER_TICKS: u8 = 42;
/// Trajectory look-ahead window (`~0.67s`).
const AERIAL_LOOKAHEAD_TICKS: i32 = 40;

/// Deterministic per-player aerial plan for a loose high ball (all Fp math, fixed tick order).
#[derive(Clone, Copy, Debug)]
struct AerialJumpPlan {
    /// First tick (from now) at which this player can meet the ball in the header band.
    contact_tick: i32,
    /// Takeoff vertical speed that puts the forehead at the predicted ball height at apex.
    takeoff_vz: Fp,
    /// Ticks from takeoff to apex for `takeoff_vz`.
    apex_ticks: i32,
    /// Lower = better placed (`contact_tick * 1000 + horizontal miss mm`).
    score: i64,
}

#[inline]
fn outfield_max_jump_vz(p: &PlayerState) -> Fp {
    Fp::from_milli(3_320 + (p.attributes.strength as i64) * 3)
}

/// Predicts where/when the loose ball crosses this player's reachable header band and whether a leap is worthwhile.
/// Returns `None` for GKs, airborne / recovering / unavailable players, the last toucher, balls that will drop
/// onto the chest (`< 1.75m` and falling) or that stay below `1.55m`, and balls nobody can reach in time.
fn aerial_jump_plan(state: &MatchState, side: TeamSide, idx: usize) -> Option<AerialJumpPlan> {
    if idx == 0 {
        return None;
    }
    let p = state.players.get(side.index())?.get(idx)?;
    if !p.can_control_ball()
        || p.z > Fp::ZERO
        || p.vz != Fp::ZERO
        || p.jump_recover_ticks > 0
        || state.ball.owner.is_some()
        || state.ball.last_touch_player == Some((side, idx))
    {
        return None;
    }
    let g = Fp::from_milli(9_810);
    let two_g = Fp::from_milli(19_620);
    let dt = Fp::from_ratio(1, TICKS_PER_SECOND as i64);
    let bz0 = state.ball.pos.z;
    let bvz0 = state.ball.vel.z;
    let min_jump_z = Fp::from_milli(AERIAL_MIN_JUMP_BALL_MM);
    let ball_apex = if bvz0 > Fp::ZERO {
        bz0 + bvz0.mul(bvz0).div(two_g)
    } else {
        bz0
    };
    if ball_apex < min_jump_z {
        return None;
    }
    let max_vz = outfield_max_jump_vz(p);
    let max_lift = max_vz.mul(max_vz).div(two_g).min(Fp::from_milli(680));
    let forehead = Fp::from_milli(AERIAL_FOREHEAD_MM);
    // Forehead at apex + ~ball radius: anything higher sails over this player.
    let reach_top = forehead + max_lift + Fp::from_milli(110);
    let b0 = state.ball.pos.xy();
    let bv = state.ball.vel.xy();
    let ball_z_at = |t: i32| -> Fp {
        let tf = dt.mul(Fp::from_int(t));
        bz0 + bvz0.mul(tf) - g.mul(tf).mul(tf).mul(Fp::HALF)
    };
    for t in 0..=AERIAL_LOOKAHEAD_TICKS {
        let tf = dt.mul(Fp::from_int(t));
        let bz = ball_z_at(t);
        if bz <= Fp::ZERO {
            break;
        }
        let bxy = b0 + bv.scale(tf);
        let pxy = p.pos + p.vel.scale(tf);
        // Head/shoulder reach radius + modest steering allowance (`1.1 m/s`) on top of current run.
        let reach_r = Fp::from_milli(560) + Fp::from_milli(1_100).mul(tf);
        let miss = pxy.dist(bxy);
        if miss > reach_r {
            continue;
        }
        if bz > reach_top {
            // Still over this player's head here; maybe it drops into the band later in the window.
            continue;
        }
        if bz < min_jump_z {
            // Ball arrives low enough to chest / control on the ground: never jump for it.
            return None;
        }
        let bvz_t = bvz0 - g.mul(tf);
        if bz < Fp::from_milli(AERIAL_COMFORT_HEADER_MM) && bvz_t <= Fp::ZERO {
            // Dropping ball at chest-to-forehead height: let it come down and control it standing.
            return None;
        }
        // Earliest physically meaningful contact after takeoff is ~8 ticks; aim the forehead there.
        let aim_z = ball_z_at(t.max(8)).clamp(min_jump_z, reach_top);
        let lift = (aim_z - forehead).clamp(Fp::from_milli(160), max_lift.max(Fp::from_milli(160)));
        let takeoff_vz = two_g.mul(lift).sqrt().min(max_vz);
        let apex_ticks = takeoff_vz
            .div(g)
            .mul(Fp::from_int(TICKS_PER_SECOND as i32))
            .to_milli()
            / 1_000;
        return Some(AerialJumpPlan {
            contact_tick: t,
            takeoff_vz,
            apex_ticks: apex_ticks as i32,
            score: (t as i64) * 1_000 + miss.to_milli(),
        });
    }
    None
}

/// Picks at most ONE outfield aerial contestant for `side` (best placed, deterministic lowest-index tie-break).
/// `prefer_idx` (the human-controlled player actively pressing for the ball) wins whenever it is feasible.
/// Returns `None` while any outfield teammate is already airborne, so a team never leaps twice for one ball.
fn aerial_team_contestant(
    state: &MatchState,
    side: TeamSide,
    prefer_idx: Option<usize>,
) -> Option<(usize, AerialJumpPlan)> {
    let team = state.players.get(side.index())?;
    if aerial_teammate_airborne(team) {
        return None;
    }
    if let Some(pi) = prefer_idx {
        if let Some(plan) = aerial_jump_plan(state, side, pi) {
            return Some((pi, plan));
        }
    }
    let mut best: Option<(usize, AerialJumpPlan)> = None;
    for idx in 1..team.len() {
        if let Some(plan) = aerial_jump_plan(state, side, idx) {
            if best.is_none_or(|(_, b)| plan.score < b.score) {
                best = Some((idx, plan));
            }
        }
    }
    best
}

/// Deterministic, side-symmetric tie-break salt for equal-distance ball-contact candidates.
#[inline]
fn aerial_tie_hash(tick: u32, side: TeamSide, idx: usize) -> u64 {
    let mut x = (u64::from(tick) << 8) ^ ((side.index() as u64) << 5) ^ (idx as u64);
    x = x.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x ^= x >> 29;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^ (x >> 32)
}

/// `true` while any (non-sent-off) outfield player of this team is off the ground.
#[inline]
fn aerial_teammate_airborne(team: &[PlayerState]) -> bool {
    team.iter()
        .skip(1)
        .any(|m| !m.sent_off && (m.z > Fp::ZERO || m.vz != Fp::ZERO))
}

/// Live-ball branch of the grounded keeper (`docs/goalkeeper-dive-lifecycle.md`, "Live-ball
/// branch"; spec `reports/FIFA keeper recovery contact and flow.md`, recommendations 1-4).
/// Evaluated on every open-play tick on which the keeper is on the turf after a dive (Diving past
/// its ground-contact edge, or GettingUp) and does not hold the ball:
/// (a) loose ball within arm reach -> GatherFromGround (hands reach it in 12-24 ticks, then he
///     holds it and the dead-ball get-up budget runs with the ball safe);
/// (b) follow-up shot arriving within the reflex window -> one chained reflex re-dive from the
///     landing pose (no third dive without standing);
/// (c) live ball within 4 m but out of reach -> ScrambleUp: slide cut to 2 ticks, get-up capped at
///     20, facing turned toward the ball;
/// (d) otherwise the dead-ball budget (`GETUP_TOTAL_TICKS`). The airborne phase is never cut.
/// Ticks are [Estimate] values inside the report's bands.
pub const SCRAMBLE_GETUP_TICKS: u8 = 20;

/// Central channel a parry or body deflection must not come to rest in (report recommendation 5):
/// this deep in front of the goal line and between the posts. [Estimate]
pub const GK_CENTRAL_CHANNEL_DEPTH_MM: i64 = 6_000;
/// A deflected ball slower than this (mm/s) on the turf counts as at rest for the steering check.
const GK_DEFLECTION_REST_MM_S: i64 = 1_000;
/// Hardest push (mm/s) the steering gives a soft deflection to clear the channel. [Estimate]
const GK_DEFLECTION_MAX_PUSH_MM_S: i64 = 9_000;
/// Grounded torso collider: half length along the lying direction (1.8 m body), radius and the
/// highest ball it blocks (report: about 1.8 m by 0.25 m, z up to 0.5 m). [Estimate]
pub const GK_BODY_HALF_LEN_MM: i64 = 900;
pub const GK_BODY_RADIUS_MM: i64 = 250;
pub const GK_BODY_MAX_Z_MM: i64 = 500;
/// Share of the ball's speed kept after a block off the lying body. [Estimate]
const GK_BODY_RESTITUTION_PERMILLE: i64 = 450;

/// Catch share (report recommendation 6, [Estimate] numbers): torso-reach catch speed limit
/// `base + per_point * goalkeeping` mm/s (20 m/s at 70, 24 m/s at 90).
pub const GK_TORSO_CATCH_BASE_MM_S: i64 = 6_000;
pub const GK_TORSO_CATCH_PER_POINT_MM_S: i64 = 200;
/// Ball speed (mm/s) at or below which any keeper contact is a clean catch.
pub const GK_CERTAIN_CATCH_MM_S: i64 = 9_000;
/// Torso reach: lateral gap from the body centre to the ball path and height above the keeper.
pub const GK_TORSO_GAP_MM: i64 = 600;
pub const GK_TORSO_MAX_Z_MM: i64 = 1_600;
/// P(catch) lost at full extension (about half) and with an attacker in body range (about 40 %).
pub const GK_CATCH_FULL_EXTENSION_LOSS_PERMILLE: i64 = 500;
pub const GK_CATCH_CONTESTED_LOSS_PERMILLE: i64 = 400;
/// P(catch) lost at the torso limit speed relative to a gentle ball (linear in between).
pub const GK_CATCH_SPEED_LOSS_PERMILLE: i64 = 150;
/// "Body range": an opposing outfielder this close to the ball at the save.
pub const GK_CATCH_CONTEST_RANGE_MM: i64 = 1_200;
const SCRAMBLE_SLIDE_TICKS: u8 = 2;
/// Ball distance (mm) within which a live ball sends the grounded keeper into ScrambleUp.
pub const SCRAMBLE_BALL_RANGE_MM: i64 = 4_000;
/// Arm sweep (mm) added to the glove capsule ([`crate::ai::dive_glove_radius_mm`]) for the gather reach
/// (report: 0.5-0.7 m; 1.0-1.3 m from the torso in total). [Estimate]
pub const GATHER_SWEEP_MM: i64 = 600;
/// Hands reach the ball between these many ticks after the gather decision, scaled by distance
/// (report: 12-24 ticks, bounded by the 0.40 s single-limb push-off). [Estimate]
pub const GATHER_MIN_TICKS: u8 = 12;
pub const GATHER_MAX_TICKS: u8 = 24;
/// Extra distance (mm) the rolling ball may have drifted at hand contact and still be gathered.
const GATHER_CONTACT_SLOP_MM: i64 = 150;
/// Highest ball (mm) a lying keeper can gather (the gather is a ground / knee-height scoop).
const GATHER_MAX_Z_MM: i64 = 900;
/// Chained re-dive: vertical reach (report: at or below 1.0 m) and lateral reach as permille of
/// the standing dive reach `1.85 + 0.012 * goalkeeping` m (report: about 50 %). [Estimate]
pub const REDIVE_MAX_Z_MM: i64 = 1_000;
pub const REDIVE_REACH_PERMILLE: i64 = 500;

/// Gather reach (mm) of a lying keeper: the report's 1.0-1.3 m from the torso (an arm sweep of
/// `GATHER_SWEEP_MM` beyond a 0.44 m + 2 mm per point hand reach, 1.2 m at goalkeeping 82). It is
/// a scoop of a ball at rest beside him, not a dive's fingertip reach, so it does not use the
/// dive's glove capsule ([`crate::ai::dive_glove_radius_mm`]).
#[inline]
pub fn gk_gather_reach_mm(goalkeeping: i64) -> i64 {
    440 + 2 * goalkeeping + GATHER_SWEEP_MM
}

/// The keeper is on the turf after a dive: past the ground-contact edge with the body down, or
/// getting up.
fn gk_is_grounded(p: &PlayerState) -> bool {
    match p.action {
        PlayerActionState::Diving {
            ticks_left, kind, ..
        } => {
            let k = effective_dive_kind(kind) as usize;
            dive_elapsed_ticks(ticks_left, kind) >= DIVE_GROUND_TICKS[k] && p.z <= Fp::from_milli(80)
        }
        PlayerActionState::GettingUp { .. } => true,
        _ => false,
    }
}

/// Pitch facts the live-ball branch reads (copied so the keeper and the ball can be borrowed
/// mutably side by side).
#[derive(Clone, Copy)]
struct GkBranchCtx {
    side: TeamSide,
    open_play: bool,
    tick: u32,
    /// `+1` / `-1`: direction from the keeper's own goal into the pitch along `x`.
    into: i64,
    own_goal_x: Fp,
    goal_hw: Fp,
    box_depth: Fp,
    box_hw: Fp,
}

/// Hands-plane arrival `(ticks from now, y, z)` of a follow-up shot at a grounded keeper, or `None`
/// when no on-target opponent shot is incoming.
fn gk_redive_arrival(p: &PlayerState, ball: &BallState, ctx: &GkBranchCtx) -> Option<(u32, Fp, Fp)> {
    if ball.owner.is_some() || ball.last_touch_team != Some(ctx.side.opponent()) {
        return None;
    }
    let into = Fp::from_int(ctx.into as i32);
    let vel_toward_goal = -ball.vel.x.mul(into);
    let live_shot = ball.shot_launched_tick > 0;
    if vel_toward_goal <= Fp::from_milli(5_200)
        || (!live_shot && vel_toward_goal <= Fp::from_milli(9_000))
        || (live_shot
            && i64::from(ctx.tick.saturating_sub(ball.shot_launched_tick))
                < crate::ai::DIVE_REACTION_FLOOR_TICKS)
    {
        return None;
    }
    let hands_x = p.pos.x + into.mul(Fp::from_milli(crate::ai::DIVE_HAND_LEAD_MM));
    let mut pos = ball.pos;
    let mut vel = ball.vel;
    let mut spin_side = ball.spin_side;
    let mut spin_top = ball.spin_top;
    let mut t = 0_u32;
    while t < 60 && (pos.x - hands_x).mul(into) > Fp::ZERO {
        step_free_ball_kinematics(&mut pos, &mut vel, &mut spin_side, &mut spin_top);
        t += 1;
    }
    if t >= 60 || pos.y.abs() > ctx.goal_hw + Fp::from_milli(500) {
        return None;
    }
    Some((t.max(1), pos.y, pos.z.max(Fp::ZERO)))
}

/// What the live-ball branch did this tick (the caller skips the lifecycle step on a re-dive's
/// launch tick, as for a dive launched from Normal).
#[derive(Clone, Copy, PartialEq, Eq)]
enum GkBranchStep {
    Continue,
    Redived,
}

fn gk_live_ball_branch(p: &mut PlayerState, ball: &mut BallState, ctx: &GkBranchCtx) -> GkBranchStep {
    use crate::state::{
        GkRecovery, GK_BRANCH_DEAD_BALL, GK_BRANCH_GATHER, GK_BRANCH_REDIVE, GK_BRANCH_SCRAMBLE,
        GK_MAX_CHAIN,
    };
    if !p.action.is_dive_lifecycle() {
        p.gk_recovery = GkRecovery::default();
        return GkBranchStep::Continue;
    }
    let mut rec = p.gk_recovery;
    let owns = ball.owner == Some((ctx.side, 0));
    if !ctx.open_play || owns {
        // (d) Held or dead ball: the dead-ball budget.
        rec.branch = GK_BRANCH_DEAD_BALL;
        rec.gather_ticks = 0;
        p.gk_recovery = rec;
        return GkBranchStep::Continue;
    }
    if !gk_is_grounded(p) {
        // Still in the air: never cut; a chained dive keeps its label until it lands.
        if rec.branch != GK_BRANCH_REDIVE {
            rec.branch = GK_BRANCH_DEAD_BALL;
        }
        p.gk_recovery = rec;
        return GkBranchStep::Continue;
    }
    if rec.branch == GK_BRANCH_REDIVE {
        rec.branch = GK_BRANCH_DEAD_BALL;
    }
    let gk_attr = i64::from(p.attributes.goalkeeping);
    let reach = gk_gather_reach_mm(gk_attr);
    let ball_xy = ball.pos.xy();
    let dist_mm = p.pos.dist(ball_xy).to_milli();
    // Handling is legal only for a ball inside his own penalty area that is not a deliberate
    // back pass (Law 12; a save is not control, so re-handling a parry is legal).
    let in_box = (ball_xy.x - ctx.own_goal_x).abs() <= ctx.box_depth && ball_xy.y.abs() <= ctx.box_hw;
    let may_handle = in_box && ball.deliberate_foot_backpass != Some(ctx.side);

    // (a) GatherFromGround in progress: the hands reach the ball when the countdown ends.
    if rec.branch == GK_BRANCH_GATHER {
        if ball.owner.is_none() && rec.gather_ticks > 1 {
            rec.gather_ticks -= 1;
            p.gk_recovery = rec;
            return GkBranchStep::Continue;
        }
        if ball.owner.is_none()
            && may_handle
            && dist_mm <= reach + GATHER_CONTACT_SLOP_MM
            && ball.pos.z <= Fp::from_milli(GATHER_MAX_Z_MM)
        {
            gk_take_ball_from_ground(p, ball, ctx.side);
            if let PlayerActionState::GettingUp { dir, kind, .. } = p.action {
                p.action = PlayerActionState::GettingUp {
                    ticks_left: getup_total_ticks(kind),
                    dir,
                    kind,
                };
            }
            rec.branch = GK_BRANCH_DEAD_BALL;
            rec.gather_ticks = 0;
            p.gk_recovery = rec;
            return GkBranchStep::Continue;
        }
        // An attacker got there first, or the ball rolled away: re-evaluate below.
        rec.branch = GK_BRANCH_DEAD_BALL;
        rec.gather_ticks = 0;
    }

    // (a) Start a gather: loose, low ball inside arm reach now and at the hand-contact tick.
    if ball.owner.is_none()
        && may_handle
        && dist_mm <= reach
        && ball.pos.z <= Fp::from_milli(GATHER_MAX_Z_MM)
    {
        let span = i64::from(GATHER_MAX_TICKS - GATHER_MIN_TICKS);
        let n = (i64::from(GATHER_MIN_TICKS) + (span * dist_mm) / reach.max(1))
            .clamp(i64::from(GATHER_MIN_TICKS), i64::from(GATHER_MAX_TICKS)) as u8;
        let mut pos = ball.pos;
        let mut vel = ball.vel;
        let mut spin_side = ball.spin_side;
        let mut spin_top = ball.spin_top;
        for _ in 0..n {
            step_free_ball_kinematics(&mut pos, &mut vel, &mut spin_side, &mut spin_top);
        }
        if p.pos.dist(pos.xy()).to_milli() <= reach && pos.z <= Fp::from_milli(GATHER_MAX_Z_MM) {
            if let PlayerActionState::Diving { dir, kind, .. } = p.action {
                p.z = Fp::ZERO;
                p.vz = Fp::ZERO;
                p.action = PlayerActionState::GettingUp {
                    ticks_left: getup_total_ticks(kind),
                    dir,
                    kind,
                };
            }
            rec.branch = GK_BRANCH_GATHER;
            rec.gather_ticks = n;
            p.gk_recovery = rec;
            return GkBranchStep::Continue;
        }
    }

    // (b) One chained reflex re-dive from the landing pose at a follow-up shot.
    if rec.chain < GK_MAX_CHAIN {
        if let Some((ta_now, proj_y, proj_z)) = gk_redive_arrival(p, ball, ctx) {
            let contact = i64::from(DIVE_CONTACT_TICKS[crate::state::DIVE_KIND_REFLEX as usize]);
            let tol = i64::from(crate::state::DIVE_CONTACT_TOLERANCE_TICKS);
            let compress = i64::from(crate::ai::DIVE_REFLEX_LATE_COMPRESS_MAX_TICKS);
            let ta = i64::from(ta_now.saturating_sub(1).max(1));
            let gap = proj_y - p.pos.y;
            let gap_mm = gap.abs().to_milli();
            let lat_reach = ((1_850 + 12 * gk_attr) * REDIVE_REACH_PERMILLE) / 1_000;
            if ta <= contact + tol && proj_z.to_milli() <= REDIVE_MAX_Z_MM && gap_mm <= lat_reach {
                let offset = (contact - ta).clamp(0, compress);
                let to_contact = (contact - offset + 1).max(1);
                let travel = (gap_mm - crate::ai::DIVE_GLOVE_LATERAL_MM).max(0);
                // From the ground: half the push-off travel of a standing dive.
                let half_travel = crate::ai::dive_max_travel_mm(gk_attr, to_contact) / 2;
                let half_burst = ((half_travel * 60) / to_contact).max(1);
                let edge = (travel - crate::ai::dive_glove_radius_mm(gk_attr)).max(0);
                if edge <= half_travel {
                    let burst = ((travel * 60) / to_contact)
                        .clamp(crate::ai::DIVE_MIN_BURST_MM_S.min(half_burst), half_burst);
                    let lat_sign = if gap < Fp::ZERO { -1 } else { 1 };
                    let dir = Vec2::new(
                        Fp::from_int(ctx.into as i32).mul(Fp::from_milli(180)),
                        Fp::from_int(lat_sign),
                    )
                    .normalize_or_zero();
                    let kind = crate::state::DIVE_KIND_REFLEX;
                    p.z = Fp::ZERO;
                    p.vz = Fp::ZERO;
                    p.action = PlayerActionState::Diving {
                        ticks_left: dive_total_ticks(kind).saturating_sub(offset as u8).max(1),
                        dir,
                        kind,
                        burst_mm_s: burst as u16,
                        takeoff_vz_mm_s: 0,
                    };
                    p.gk_recovery = GkRecovery {
                        branch: GK_BRANCH_REDIVE,
                        chain: rec.chain + 1,
                        gather_ticks: 0,
                    };
                    return GkBranchStep::Redived;
                }
            }
        }
    }

    // (c) ScrambleUp: live ball near but out of reach.
    if dist_mm <= SCRAMBLE_BALL_RANGE_MM {
        match p.action {
            PlayerActionState::Diving {
                ticks_left,
                dir,
                kind,
                burst_mm_s,
                takeoff_vz_mm_s,
            } if ticks_left > SCRAMBLE_SLIDE_TICKS => {
                p.action = PlayerActionState::Diving {
                    ticks_left: SCRAMBLE_SLIDE_TICKS,
                    dir,
                    kind,
                    burst_mm_s,
                    takeoff_vz_mm_s,
                };
            }
            PlayerActionState::GettingUp {
                ticks_left,
                dir,
                kind,
            } if ticks_left > SCRAMBLE_GETUP_TICKS => {
                p.action = PlayerActionState::GettingUp {
                    ticks_left: SCRAMBLE_GETUP_TICKS,
                    dir,
                    kind,
                };
            }
            _ => {}
        }
        rec.branch = GK_BRANCH_SCRAMBLE;
        p.gk_recovery = rec;
        return GkBranchStep::Continue;
    }

    // (d) Dead-ball budget (a scramble already under way keeps its capped timer and label).
    if rec.branch != GK_BRANCH_SCRAMBLE {
        rec.branch = GK_BRANCH_DEAD_BALL;
    }
    p.gk_recovery = rec;
    GkBranchStep::Continue
}

/// GatherFromGround hand contact: the keeper holds the ball (same possession state as a clean
/// catch; attackers can no longer take it, `resolve_tackles` skips a holding keeper).
fn gk_take_ball_from_ground(p: &PlayerState, ball: &mut BallState, side: TeamSide) {
    ball.owner = Some((side, 0));
    ball.gk_hold_ticks = 105;
    ball.dribble_touch_cd = 0;
    ball.vel = Vec3::ZERO;
    ball.spin_side = Fp::ZERO;
    ball.spin_top = Fp::ZERO;
    ball.offside_team = None;
    ball.offside_mask = 0;
    ball.pass_in_flight = None;
    ball.assist_candidate = None;
    ball.kicker_lockout = None;
    ball.shot_launched_tick = 0;
    ball.pending_shot_on_target = None;
    ball.deliberate_foot_backpass = None;
    let fid = p.footballer_id.clone();
    let pname = p.name.clone();
    ball.last_team_touch_meta[side.index()] = Some((fid.clone(), pname.clone()));
    ball.last_touch_team = Some(side);
    ball.last_touch_player = Some((side, 0));
    ball.last_touch_meta = Some((side, fid, pname));
}

/// One tick of the dive lifecycle (`Diving` -> `GettingUp` -> `Normal`). Pure tick timeouts: no
/// exit depends on `z` reaching a threshold, and a dive never outlasts its total. The body takes
/// off at the launch edge with the vertical speed whose flight lands on the ground-contact edge;
/// entering `GettingUp` puts it on the turf (`z = 0`, `vz = 0`) whatever the flight did.
/// A GatherFromGround holds the get-up countdown until the hands reach the ball; a ScrambleUp
/// enters the get-up at [`SCRAMBLE_GETUP_TICKS`]; back in Normal the live-ball branch resets.
fn step_dive_lifecycle(p: &mut PlayerState) {
    match p.action {
        PlayerActionState::Diving {
            ticks_left,
            dir,
            kind,
            burst_mm_s,
            takeoff_vz_mm_s,
        } => {
            let left = ticks_left.min(dive_total_ticks(kind)).saturating_sub(1);
            if left == 0 {
                p.z = Fp::ZERO;
                p.vz = Fp::ZERO;
                let getup = if p.gk_recovery.branch == crate::state::GK_BRANCH_SCRAMBLE {
                    getup_total_ticks(kind).min(SCRAMBLE_GETUP_TICKS)
                } else {
                    getup_total_ticks(kind)
                };
                p.action = if getup == 0 {
                    PlayerActionState::Normal
                } else {
                    PlayerActionState::GettingUp {
                        ticks_left: getup,
                        dir,
                        kind,
                    }
                };
            } else {
                let k = effective_dive_kind(kind) as usize;
                if dive_elapsed_ticks(left, kind) == DIVE_LAUNCH_END_TICKS[k] && p.z <= Fp::from_milli(80) {
                    p.vz = Fp::from_milli(dive_takeoff_vz_mm(kind, takeoff_vz_mm_s));
                }
                p.action = PlayerActionState::Diving {
                    ticks_left: left,
                    dir,
                    kind,
                    burst_mm_s,
                    takeoff_vz_mm_s,
                };
            }
        }
        PlayerActionState::GettingUp {
            ticks_left,
            dir,
            kind,
        } => {
            p.z = Fp::ZERO;
            p.vz = Fp::ZERO;
            // GatherFromGround: lying with the arms out until the hands reach the ball.
            let gathering = p.gk_recovery.branch == crate::state::GK_BRANCH_GATHER
                && p.gk_recovery.gather_ticks > 0;
            let left = if gathering {
                ticks_left.min(getup_total_ticks(kind)).max(1)
            } else {
                ticks_left.min(getup_total_ticks(kind)).saturating_sub(1)
            };
            p.action = if left == 0 {
                PlayerActionState::Normal
            } else {
                PlayerActionState::GettingUp {
                    ticks_left: left,
                    dir,
                    kind,
                }
            };
        }
        _ => {}
    }
    if !p.action.is_dive_lifecycle() {
        p.gk_recovery = crate::state::GkRecovery::default();
    }
}

/// Take-off vertical speed (mm/s) at the launch edge: the ballistic flight that lands on the
/// ground-contact edge, `vz = g * T / 2` with `T = DIVE_GROUND_TICKS - DIVE_LAUNCH_END_TICKS`
/// (apex 0.11 / 0.25 / 0.42 / 0.05 m: collapse and reflex dives are nearly ground-hugging, Ibrahim
/// 2019 vertical momentum ~30 kg m/s for low dives), raised to what a high intercept asks for
/// (`height_vz_mm_s`) but capped so the body is down by the end of the dive (no snap on GettingUp).
fn dive_takeoff_vz_mm(kind: u8, height_vz_mm_s: u16) -> i64 {
    let k = effective_dive_kind(kind) as usize;
    let tps = TICKS_PER_SECOND as i64;
    let flight_ticks = i64::from(DIVE_GROUND_TICKS[k].saturating_sub(DIVE_LAUNCH_END_TICKS[k]));
    let max_ticks = i64::from(DIVE_TOTAL_TICKS[k].saturating_sub(DIVE_LAUNCH_END_TICKS[k]));
    let own = (9_810 * flight_ticks) / (2 * tps);
    let cap = (9_810 * max_ticks) / (2 * tps);
    own.max(i64::from(height_vz_mm_s)).min(cap)
}

/// Lateral speed at ground contact, as permille of the dive's burst.
const DIVE_GROUND_SPEED_PERMILLE: i64 = 200;

/// Dive lateral speed (mm/s) following the dive phases: the full (warped) burst through launch
/// and airborne up to hand contact, linear decay through the landing to
/// `DIVE_GROUND_SPEED_PERMILLE` at ground contact, then to zero over the slide.
/// `burst_mm_s == 0` (pre-round-5 snapshot) uses the legacy take-off burst.
fn dive_lateral_speed_mm(goalkeeping: i64, ticks_left: u8, kind: u8, burst_mm_s: u16) -> i64 {
    let k = effective_dive_kind(kind) as usize;
    let burst = if burst_mm_s == 0 {
        3_550 + goalkeeping * 8 + 300
    } else {
        i64::from(burst_mm_s)
    };
    let e = i64::from(dive_elapsed_ticks(ticks_left, kind));
    let contact = i64::from(DIVE_CONTACT_TICKS[k]);
    let ground = i64::from(DIVE_GROUND_TICKS[k]).max(contact + 1);
    let total = i64::from(dive_total_ticks(kind)).max(ground + 1);
    if e < contact {
        burst
    } else if e < ground {
        let frac = 1_000 - ((1_000 - DIVE_GROUND_SPEED_PERMILLE) * (e - contact)) / (ground - contact);
        (burst * frac) / 1_000
    } else {
        let frac = (DIVE_GROUND_SPEED_PERMILLE * (total - e).max(0)) / (total - ground);
        (burst * frac) / 1_000
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::{
        charge_permille_for, LOB_CHARGE_TICKS, PASS_CHARGE_TICKS, SHOT_CHARGE_TICKS,
    };
    use crate::config::{CpuDifficulty, MatchFormat, SideController};

    #[test]
    fn five_a_side_setup_has_four_outfield_plus_one_goalkeeper_per_side() {
        let snap = FixtureSnapshot::sample_five_a_side(42);
        let sim = MatchSimulation::new(&snap).expect("valid 5v5 snapshot");
        assert_eq!(sim.state().players[0].len(), 5);
        assert_eq!(sim.state().players[1].len(), 5);
        assert!(sim.state().players[0][0].is_goalkeeper());
        assert!(sim.state().players[1][0].is_goalkeeper());
        assert_eq!(
            sim.state().players[0]
                .iter()
                .filter(|p| !p.is_goalkeeper())
                .count(),
            4
        );
    }

    #[test]
    fn identical_inputs_and_seed_produce_bit_identical_hash_series() {
        let mut snap = FixtureSnapshot::sample_five_a_side(2026_11_18);
        snap.rules.home_controller = SideController::Cpu(CpuDifficulty::Professional);
        snap.rules.away_controller = SideController::Cpu(CpuDifficulty::WorldClass);
        snap.rules.half_duration_ticks = 900; // 15s halves

        let mut sim_a = MatchSimulation::new(&snap).unwrap();
        let mut sim_b = MatchSimulation::new(&snap).unwrap();

        // 1800 clock ticks + half-time, kick-offs, goal celebrations and the 150-tick last-attack
        // protection: 2_600 leaves room for a two-goal match with a late corner.
        for _ in 0..2_600 {
            sim_a.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            sim_b.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            assert_eq!(sim_a.state_hash(), sim_b.state_hash());
        }
        assert!(sim_a.is_finished());
        assert_eq!(sim_a.state().score, sim_b.state().score);
    }

    #[test]
    fn rollback_save_and_load_restores_exact_future_trajectory() {
        let mut snap = FixtureSnapshot::sample_five_a_side(777);
        snap.rules.home_controller = SideController::Cpu(CpuDifficulty::WorldClass);
        snap.rules.away_controller = SideController::Cpu(CpuDifficulty::WorldClass);

        let mut sim = MatchSimulation::new(&snap).unwrap();
        for _ in 0..240 {
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        }
        let saved = sim.save_state().unwrap();
        let checkpoint_hash = sim.state_hash();

        for _ in 0..120 {
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        }
        let target_hash_at_360 = sim.state_hash();

        // Mutate further, then rewind back to tick 240 and re-simulate 120 ticks!
        for _ in 0..50 {
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        }
        sim.load_state(&saved).unwrap();
        assert_eq!(sim.state_hash(), checkpoint_hash);

        for _ in 0..120 {
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        }
        assert_eq!(sim.state_hash(), target_hash_at_360);
    }

    #[test]
    fn parameterized_eleven_a_side_preset_runs_with_offsides_enabled() {
        let mut snap = FixtureSnapshot::sample_eleven_a_side(99);
        assert_eq!(snap.format, MatchFormat::eleven_a_side());
        assert!(snap.rules.offsides_enabled);
        snap.rules.home_controller = SideController::Cpu(CpuDifficulty::Professional);
        snap.rules.away_controller = SideController::Cpu(CpuDifficulty::Professional);
        snap.rules.half_duration_ticks = 300;

        let mut sim = MatchSimulation::new(&snap).unwrap();
        assert_eq!(sim.state().players[0].len(), 11);
        assert_eq!(sim.state().players[1].len(), 11);
        for _ in 0..800 {
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        }
        assert!(sim.is_finished());
    }

    #[test]
    fn goal_and_goalkeeper_save_mechanics_work_in_5v5() {
        let mut snap = FixtureSnapshot::sample_five_a_side(12345);
        snap.rules.home_controller = SideController::Human;
        snap.rules.away_controller = SideController::Human;
        let mut sim = MatchSimulation::new(&snap).unwrap();

        // Kick off into OpenPlay
        sim.tick(&[
            InputFrame {
                move_x: -80,
                move_y: 40,
                buttons: BTN_PASS,
                ..InputFrame::IDLE
            },
            InputFrame::IDLE,
        ]);
        assert_eq!(sim.state().phase, MatchPhase::OpenPlay);

        // 1. Place striker in front of open net (move away GK aside) and shoot -> Goal!
        let half_len = sim.state.format.half_length().to_milli();
        sim.state.players[1][0].pos = Vec2::from_milli(half_len - 1_000, -11_000);
        sim.state.players[0][4].pos = Vec2::from_milli(half_len - 6_000, 0);
        sim.state.players[0][4].action = PlayerActionState::Normal;
        sim.state.controlled_idx[0] = 4;
        sim.state.ball.owner = Some((TeamSide::Home, 4));
        sim.state.ball.pass_in_flight = None;
        sim.state.ball.pos = Vec3::from_milli(half_len - 5_500, 0, 0);
        sim.state.prev_buttons = [0, 0];

        // Charge shot for 6 ticks and release
        for _ in 0..6 {
            sim.tick(&[
                InputFrame {
                    move_x: 127,
                    move_y: 0,
                    buttons: BTN_SHOOT,
                    ..InputFrame::IDLE
                },
                InputFrame::IDLE,
            ]);
        }
        for _ in 0..60 {
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            if sim.state().score[0] == 1 {
                break;
            }
        }
        assert_eq!(sim.state().score[0], 1, "expected Home goal on open net");
        assert!(
            sim.state()
                .recorded_events
                .iter()
                .any(|e| e.event_type == MatchEventType::Goal)
        );

        // 2. Test Goalkeeper shot-stopping save!
        // A person's shot carries the shot error, so where one shot goes is a draw, and a keeper
        // leaves a shot that will miss. The shot is repeated (each at a later tick, so each with
        // its own draw) until one is heading inside the posts, beyond his standing reach and
        // within a dive's, and that one must be saved.
        let mut tested_a_shot_on_target = false;
        for _attempt in 0..12 {
            sim.state.phase = MatchPhase::OpenPlay;
            // Move outfielders away from shot lane so GK Raya makes the save cleanly
            for p in sim.state.players[1].iter_mut().skip(1) {
                p.pos = Vec2::from_milli(5_000, 12_000);
            }
            sim.state.players[1][0].pos = Vec2::from_milli(half_len - 1_500, 0);
            sim.state.players[1][0].vel = Vec2::ZERO;
            sim.state.players[1][0].action = PlayerActionState::Normal;

            // From 18 m: the ball takes about 0.8 s, time for a dive. From 10 m an assisted tap
            // shot placed 2 m from the keeper arrives 0.2 s after his reaction, beyond any
            // keeper's reach in that time (`docs/goalkeeper-reach.md`).
            sim.state.players[0][4].pos = Vec2::from_milli(half_len - 18_500, 0);
            sim.state.players[0][4].vel = Vec2::ZERO;
            sim.state.players[0][4].action = PlayerActionState::Normal;
            sim.state.controlled_idx[0] = 4;
            sim.state.ball.owner = Some((TeamSide::Home, 4));
            sim.state.ball.pass_in_flight = None;
            sim.state.ball.pos = Vec3::from_milli(half_len - 18_000, 0, 0);
            sim.state.ball.vel = Vec3::ZERO;
            sim.state.prev_buttons = [0, 0];
            let saves_before = sim.state().player_stats[1][0].saves;

            // Low tap shot toward goal.
            sim.tick(&[
                InputFrame {
                    move_x: 127,
                    move_y: 0,
                    buttons: BTN_SHOOT,
                    ..InputFrame::IDLE
                },
                InputFrame::IDLE,
            ]);
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            let ball = &sim.state().ball;
            let heading = predict_goal_line_crossing(
                ball.pos,
                ball.vel,
                ball.spin_side,
                ball.spin_top,
                Fp::from_milli(half_len),
            );
            let within_reach = heading.is_some_and(|(y, z)| {
                y.abs() >= Fp::from_milli(1_000) && y.abs() <= Fp::from_milli(2_500) && z <= Fp::from_milli(2_000)
            });
            for _ in 0..60 {
                sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
                if sim.state().player_stats[1][0].saves > saves_before {
                    break;
                }
            }
            if within_reach {
                assert!(
                    sim.state().player_stats[1][0].saves > saves_before,
                    "expected Away Goalkeeper to record a Save on a shot heading {heading:?} at his goal line"
                );
                tested_a_shot_on_target = true;
                break;
            }
        }
        assert!(tested_a_shot_on_target, "no shot in 12 was heading 1.0-2.5 m from the middle of the goal");
    }

    #[test]
    fn skill_move_execution_and_right_stick_flick_work() {
        let mut snap = FixtureSnapshot::sample_five_a_side(31415);
        snap.rules.home_controller = SideController::Human;
        snap.rules.away_controller = SideController::Human;
        let mut sim = MatchSimulation::new(&snap).unwrap();

        sim.state.phase = MatchPhase::OpenPlay;
        sim.state.controlled_idx[0] = 4;
        sim.state.players[0][4].pos = Vec2::from_milli(5_000, 0);
        sim.state.players[0][4].action = PlayerActionState::Normal;
        sim.state.ball.owner = Some((TeamSide::Home, 4));
        sim.state.ball.pos = Vec3::from_milli(5_500, 0, 0);
        sim.state.prev_buttons = [0, 0];

        // Trigger roulette via BTN_SKILL
        sim.tick(&[
            InputFrame {
                move_x: 127,
                move_y: 20,
                buttons: BTN_SKILL,
                ..InputFrame::IDLE
            },
            InputFrame::IDLE,
        ]);
        assert!(matches!(
            sim.state().players[0][4].action,
            PlayerActionState::SkillMove { kind: 1, .. }
        ));
        assert_eq!(sim.state().player_stats[0][4].skill_moves_completed, 1);
        assert!(
            sim.state()
                .recorded_events
                .iter()
                .any(|e| e.event_type == MatchEventType::SkillMove)
        );
    }

    #[test]
    fn knockout_extra_time_and_penalty_shootout_produce_deterministic_winner() {
        let mut snap = FixtureSnapshot::sample_five_a_side(8888);
        snap.rules.extra_time_enabled = true;
        snap.rules.half_duration_ticks = 180;
        snap.rules.home_controller = SideController::Human;
        snap.rules.away_controller = SideController::Human;

        let mut sim_a = MatchSimulation::new(&snap).unwrap();
        let mut sim_b = MatchSimulation::new(&snap).unwrap();

        // Both human sides stay idle after auto-kickoffs -> 0-0 draw through regulation & extra time -> shootout!
        for _ in 0..1_600 {
            sim_a.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            sim_b.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            if sim_a.is_finished() && sim_b.is_finished() {
                break;
            }
        }

        assert!(sim_a.is_finished());
        assert!(sim_a.state().went_to_extra_time);
        let pens = sim_a
            .state()
            .shootout_score
            .expect("expected shootout score after level extra time");
        assert_ne!(pens[0], pens[1], "shootout must produce a winner");
        assert_eq!(sim_a.state().shootout_score, sim_b.state().shootout_score);
        assert_eq!(sim_a.state_hash(), sim_b.state_hash());
    }

    #[test]
    fn custom_five_a_side_lineup_formations_and_physics_tuning_work() {
        let mut snap = FixtureSnapshot::sample_five_a_side(2026_55);
        snap.home.formation = "2-2".to_string();
        snap.away.formation = "1-1-2".to_string();
        // Swap an official-XI substitute into the 5v5 starting lineup if present
        if let Some(sub) = snap.home.substitutes.pop() {
            let old = snap.home.starters.remove(1);
            snap.home.starters.insert(1, sub);
            snap.home.substitutes.push(old);
        }
        snap.rules.home_controller = SideController::Human;
        snap.rules.away_controller = SideController::Human;

        let mut sim = MatchSimulation::new(&snap).expect("valid custom 5v5 lineup snapshot");
        assert_eq!(sim.state().teams[0].formation, "2-2");
        assert_eq!(sim.state().teams[1].formation, "1-1-2");

        // Enter OpenPlay and verify tight sole-roll vs sprint knock-on carry offset
        sim.state.phase = MatchPhase::OpenPlay;
        sim.state.controlled_idx[0] = 4;
        sim.state.players[0][4].pos = Vec2::from_milli(-4_000, 0);
        sim.state.players[0][4].facing_bam = 0;
        sim.state.ball.owner = Some((TeamSide::Home, 4));
        sim.state.ball.pos = Vec3::from_milli(-3_600, 0, 0);

        for _ in 0..10 {
            sim.tick(&[
                InputFrame {
                    move_x: 127,
                    move_y: 0,
                    buttons: BTN_JOCKEY,
                    ..InputFrame::IDLE
                },
                InputFrame::IDLE,
            ]);
        }
        let close_dist = sim.state().players[0][4]
            .pos
            .dist(sim.state().ball.pos.xy());

        for _ in 0..14 {
            sim.tick(&[
                InputFrame {
                    move_x: 127,
                    move_y: 0,
                    buttons: BTN_SPRINT,
                    ..InputFrame::IDLE
                },
                InputFrame::IDLE,
            ]);
        }
        let sprint_dist = sim.state().players[0][4]
            .pos
            .dist(sim.state().ball.pos.xy());
        assert!(
            close_dist < sprint_dist,
            "BTN_JOCKEY close-control carry ({close_dist:?}) must stay tighter than sprint knock-on ({sprint_dist:?})"
        );

        // Verify neutral BTN_SWITCH favors goal-side defender over attacker standing behind ball
        sim.state.ball.owner = Some((TeamSide::Home, 4));
        sim.state.ball.pos = Vec3::from_milli(4_000, 0, 0);
        // Away defends +X goal (`+28m`). Put Away[1] goal-side at +7.0m (`3.0m` away) and Away[4] behind ball at +1.5m (`2.5m` away).
        sim.state.players[1][1].pos = Vec2::from_milli(7_000, 0);
        sim.state.players[1][2].pos = Vec2::from_milli(16_000, 9_000);
        sim.state.players[1][3].pos = Vec2::from_milli(16_000, -9_000);
        sim.state.players[1][4].pos = Vec2::from_milli(1_500, 0);
        sim.state.controlled_idx[1] = 2;
        sim.state.prev_buttons = [0, 0];

        sim.tick(&[
            InputFrame::IDLE,
            InputFrame {
                buttons: BTN_SWITCH,
                ..InputFrame::IDLE
            },
        ]);
        assert_eq!(
            sim.state().controlled_idx[1],
            1,
            "neutral defensive switch should prioritize goal-side defender"
        );
    }

    #[test]
    fn input_buffering_free_kick_wall_and_live_substitutions_are_deterministic() {
        let mut snap = FixtureSnapshot::sample_five_a_side(2026_99);
        snap.rules.home_controller = SideController::Human;
        snap.rules.away_controller = SideController::Human;

        let mut sim_a = MatchSimulation::new(&snap).expect("valid 5v5 snapshot");
        let mut sim_b = MatchSimulation::new(&snap).expect("valid 5v5 snapshot");

        // 1. Test Free-Kick Defensive Wall setup in shooting range (`+16m` toward Away goal `+28m`)
        sim_a.setup_set_piece(RestartKind::FreeKick, TeamSide::Home, Vec2::from_milli(16_000, 1_500));
        sim_b.setup_set_piece(RestartKind::FreeKick, TeamSide::Home, Vec2::from_milli(16_000, 1_500));
        let wall_dists: Vec<i64> = sim_a.state().players[1]
            .iter()
            .skip(1)
            .map(|p| p.pos.dist(Vec2::from_milli(16_000, 1_500)).to_milli())
            .collect();
        // The wall stands at the format's restart distance (its centre-circle radius, Law 1).
        let restart_mm = sim_a.state().format.restart_distance_mm();
        let at_wall_dist =
            wall_dists.iter().filter(|&&d| (restart_mm - 150..=restart_mm + 150).contains(&d)).count();
        assert!(
            at_wall_dist >= 2,
            "5v5 free kick should form a 2-man defensive wall at the restart distance {restart_mm} mm ({wall_dists:?})"
        );

        // 2. Test Deterministic Live Substitution via `InputFrame::encode_substitution`
        sim_a.state.players[0][4].stamina_permille = 420;
        sim_b.state.players[0][4].stamina_permille = 420;
        let bench_player_id = sim_a.state().teams[0].substitutes[4].footballer_id.clone();
        let sub_frame = InputFrame {
            reserved: InputFrame::encode_substitution(4, 4),
            ..InputFrame::IDLE
        };
        sim_a.tick(&[sub_frame, InputFrame::IDLE]);
        sim_b.tick(&[sub_frame, InputFrame::IDLE]);
        assert_eq!(sim_a.state().players[0][4].footballer_id, bench_player_id);
        assert_eq!(sim_a.state().players[0][4].stamina_permille, 1_000);
        assert_eq!(sim_a.state().subs_used[0], 1);
        assert_eq!(sim_a.state_hash(), sim_b.state_hash());

        // 3. Test Pre-Contact Input Buffering -> Crisp First-Time One-Touch Shot!
        sim_a.state.phase = MatchPhase::OpenPlay;
        sim_a.state.controlled_idx[0] = 4;
        sim_a.state.players[0][4].pos = Vec2::from_milli(12_000, 0);
        sim_a.state.players[0][4].vel = Vec2::ZERO;
        sim_a.state.ball.owner = None;
        sim_a.state.ball.last_touch_team = Some(TeamSide::Home);
        sim_a.state.ball.pos = Vec3::from_milli(10_800, 0, 0); // 1.2m away (outside 0.72m trap radius!)
        sim_a.state.ball.vel = Vec3::from_milli(14_000, 0, 0); // Rolling rapidly toward Home[4]

        // Press Shoot BEFORE ball reaches Home[4]!
        sim_a.tick(&[
            InputFrame {
                move_x: 127,
                aim_x: 127,
                buttons: BTN_SHOOT,
                ..InputFrame::IDLE
            },
            InputFrame::IDLE,
        ]);
        assert!(
            sim_a.state().input_buffer[0].is_some() || sim_a.state().player_stats[0][4].shots >= 1,
            "pressing Shoot right before ball arrives must buffer or fire a first-time shot"
        );
        // Step 4 more ticks with buttons released: ball contacts Home[4] and fires one-touch shot!
        for _ in 0..4 {
            sim_a.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        }
        assert!(
            sim_a.state().player_stats[0][4].shots >= 1,
            "buffered pre-contact BTN_SHOOT must execute a crisp first-time shot upon contact!"
        );
    }

    #[test]
    fn in_flight_substitution_attribution_and_authentic_ball_physics_work() {
        let mut snap = FixtureSnapshot::sample_five_a_side(2026_77);
        snap.rules.home_controller = SideController::Human;
        snap.rules.away_controller = SideController::Human;
        let mut sim = MatchSimulation::new(&snap).expect("valid 5v5 snapshot");

        sim.state.phase = MatchPhase::OpenPlay;
        // Clear GK far away (open net) and place Away outfielders deep near the wide corner flag (onside & out of central lane)
        sim.state.players[1][0].pos = Vec2::from_milli(-18_000, -14_000);
        for p in sim.state.players[1].iter_mut().skip(1) {
            p.pos = Vec2::from_milli(27_500, -21_000);
        }

        // 1. Aerial chest trap cushioning: ball at z = 1.05m should NOT snap to z = 0 in 1 tick!
        sim.state.players[0][2].pos = Vec2::from_milli(0, 0);
        sim.state.players[0][2].vel = Vec2::ZERO;
        sim.state.ball.owner = None;
        sim.state.ball.pos = Vec3::from_milli(180, 0, 1_050);
        sim.state.ball.vel = Vec3::from_milli(2_000, 0, -1_200);
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        assert_eq!(sim.state().ball.owner, Some((TeamSide::Home, 2)));
        assert!(
            sim.state().ball.pos.z > Fp::from_milli(700),
            "chest-high aerial trap must cushion downward under gravity instead of snapping to z=0 ({:?})",
            sim.state().ball.pos.z
        );

        // 2. Driven shot deflection off opponent defender (`21 m/s` > opponent trap limit -> ricochets free!)
        sim.state.ball.owner = None;
        sim.state.ball.last_touch_team = Some(TeamSide::Home);
        sim.state.players[1][2].pos = Vec2::from_milli(8_000, 0);
        sim.state.players[1][2].vel = Vec2::ZERO;
        sim.state.players[1][2].action = PlayerActionState::Normal;
        sim.state.ball.pos = Vec3::from_milli(7_650, 0, 150);
        sim.state.ball.vel = Vec3::from_milli(21_000, 0, 400);
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        assert!(
            sim.state().ball.owner.is_none(),
            "21 m/s thunderbolt hitting defender must deflect off body rather than magnetically trapping"
        );
        assert!(sim.state().ball.vel.x < Fp::ZERO, "frontal block should ricochet backward");
        sim.state.players[1][2].pos = Vec2::from_milli(27_500, -21_000);

        // 3. Codex PR #8 edge case: Passer (slot 3) passes to Striker (slot 4), Passer is subbed off mid-flight,
        // Striker traps & shoots toward open net, Striker is ALSO subbed off while shot is in flight -> Goal!
        // Both outgoing Passer and outgoing Striker MUST be credited in `combined_player_stats`!
        let passer_orig_id = sim.state().players[0][3].footballer_id.clone();
        let scorer_orig_id = sim.state().players[0][4].footballer_id.clone();
        let sub_passer_id = sim.state().teams[0].substitutes[2].footballer_id.clone();
        let sub_scorer_id = sim.state().teams[0].substitutes[3].footballer_id.clone();

        sim.state.players[0][3].pos = Vec2::from_milli(12_000, 0);
        sim.state.players[0][3].vel = Vec2::ZERO;
        sim.state.players[0][3].action = PlayerActionState::Normal;
        sim.state.players[0][4].pos = Vec2::from_milli(21_000, 0);
        sim.state.players[0][4].vel = Vec2::ZERO;
        sim.state.players[0][4].action = PlayerActionState::Normal;
        sim.state.controlled_idx[0] = 3;
        sim.state.ball.owner = Some((TeamSide::Home, 3));
        sim.state.ball.pos = Vec3::from_milli(12_350, 0, 0);
        sim.state.ball.vel = Vec3::ZERO;
        sim.state.prev_buttons = [0, 0];

        // Launch ground pass from slot 3 -> slot 4 (charge 4 ticks then release)
        for _ in 0..4 {
            sim.tick(&[
                InputFrame {
                    move_x: 127,
                    aim_x: 127,
                    buttons: BTN_PASS,
                    ..InputFrame::IDLE
                },
                InputFrame::IDLE,
            ]);
        }
        sim.tick(&[
            InputFrame {
                move_x: 127,
                aim_x: 127,
                buttons: 0,
                ..InputFrame::IDLE
            },
            InputFrame::IDLE,
        ]);
        assert!(sim.state().ball.pass_in_flight.is_some());

        // Substitute slot 3 OFF while pass is still in flight!
        assert!(sim.apply_substitution(TeamSide::Home, 3, 2));
        assert_eq!(sim.state().players[0][3].footballer_id, sub_passer_id);

        // Step until slot 4 traps the pass
        for _ in 0..90 {
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            if sim.state().ball.owner == Some((TeamSide::Home, 4)) {
                break;
            }
        }
        assert_eq!(sim.state().ball.owner, Some((TeamSide::Home, 4)));

        // Shooting 105 carries no shot error, so the shot goes where it is aimed.
        sim.state.players[0][4].attributes.shooting = 105;
        // Slot 4 shoots at open Away goal (`+28m`) — charge 5 ticks then release!
        for _ in 0..5 {
            sim.tick(&[
                InputFrame {
                    move_x: 127,
                    aim_x: 127,
                    buttons: BTN_SHOOT,
                    ..InputFrame::IDLE
                },
                InputFrame::IDLE,
            ]);
        }
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        assert!(sim.state().ball.owner.is_none());

        // Substitute slot 4 OFF while shot is flying toward the net!
        assert!(sim.apply_substitution(TeamSide::Home, 4, 3));
        assert_eq!(sim.state().players[0][4].footballer_id, sub_scorer_id);

        // Step until ball crosses goal line!
        for _ in 0..60 {
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            if sim.state().score[0] >= 1 {
                break;
            }
        }
        assert_eq!(sim.state().score[0], 1, "expected in-flight shot to score");

        let combined = sim.state().combined_player_stats(TeamSide::Home);
        let orig_passer_st = combined
            .iter()
            .find(|s| s.footballer_id == passer_orig_id)
            .expect("archived passer stats present");
        let orig_scorer_st = combined
            .iter()
            .find(|s| s.footballer_id == scorer_orig_id)
            .expect("archived scorer stats present");
        let sub_scorer_st = combined
            .iter()
            .find(|s| s.footballer_id == sub_scorer_id)
            .expect("incoming sub scorer stats present");

        assert_eq!(orig_passer_st.passes_completed, 1, "outgoing passer must get completed pass");
        assert_eq!(orig_passer_st.assists, 1, "outgoing passer must get assist");
        assert_eq!(orig_scorer_st.goals, 1, "outgoing shooter must get goal");
        assert_eq!(sub_scorer_st.goals, 0, "incoming substitute must NOT steal in-flight goal");

        // 4. Deflected-shot edge case: Shooter (`slot 2`) shoots, is subbed off, Away GK touches/deflects
        // on the way into the net -> outgoing Shooter (`slot 2`) STILL gets the goal rather than incoming sub!
        sim.state.phase = MatchPhase::OpenPlay;
        let defl_shooter_id = sim.state().players[0][2].footballer_id.clone();
        sim.set_last_touch(TeamSide::Home, 2);
        sim.state.ball.owner = None;
        sim.state.ball.pos =
            Vec3::from_milli(sim.state.format.pitch_length_mm / 2 - 400, 0, 200);
        sim.state.ball.vel = Vec3::from_milli(19_000, 0, 0);
        assert!(sim.apply_substitution(TeamSide::Home, 2, 1));
        // Simulate Away GK grazing the shot (`last_touch_meta` becomes Away, while `last_team_touch_meta[0]` stays `defl_shooter_id`)
        sim.set_last_touch(TeamSide::Away, 0);
        for _ in 0..10 {
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            if sim.state().score[0] >= 2 {
                break;
            }
        }
        assert_eq!(sim.state().score[0], 2);
        let combined2 = sim.state().combined_player_stats(TeamSide::Home);
        let defl_shooter_st = combined2
            .iter()
            .find(|s| s.footballer_id == defl_shooter_id)
            .expect("archived deflected-shot shooter stats present");
        assert_eq!(
            defl_shooter_st.goals, 1,
            "outgoing shooter must still be credited when shot deflects off opponent GK into net"
        );

        // 5. 3D Goal-Pocket Net Containment during `GoalScored`: ball hits back net & settles inside goal mouth!
        for _ in 0..45 {
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        }
        let half_len = sim.state().format.half_length();
        assert!(
            sim.state().ball.pos.x >= half_len && sim.state().ball.pos.x <= half_len + Fp::from_milli(1_700),
            "ball must stay contained inside the 3D goal-net pocket during celebration ({:?})",
            sim.state().ball.pos.x
        );
        assert!(
            sim.state().ball.pos.z <= Fp::from_milli(120),
            "ball must drop under gravity onto the turf inside the goal mouth ({:?})",
            sim.state().ball.pos.z
        );

        // 6. Oblique Spin-Turf Bounce: backspin checks forward speed while topspin skids forward faster!
        sim.state.phase = MatchPhase::OpenPlay;
        sim.state.ball.owner = None;
        sim.state.ball.pos = Vec3::from_milli(0, 0, 50);
        sim.state.ball.vel = Vec3::from_milli(14_000, 0, -5_000);
        sim.state.ball.spin_top = Fp::from_milli(-2_400);
        sim.state.ball.spin_side = Fp::ZERO;
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        let backspin_vx = sim.state().ball.vel.x;

        sim.state.ball.pos = Vec3::from_milli(0, 0, 50);
        sim.state.ball.vel = Vec3::from_milli(14_000, 0, -5_000);
        sim.state.ball.spin_top = Fp::from_milli(2_400);
        sim.state.ball.spin_side = Fp::ZERO;
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        let topspin_vx = sim.state().ball.vel.x;
        assert!(
            topspin_vx > backspin_vx + Fp::from_milli(1_500),
            "topspin bounce ({:?}) must skid faster than checking backspin bounce ({:?})",
            topspin_vx,
            backspin_vx
        );

        // 7. Visco-Elastic Heavy First Touch: bullet pass hitting player from behind pops ahead (`owner = None`)!
        sim.state.controlled_idx[0] = 1;
        sim.state.players[0][1].pos = Vec2::from_milli(-4_000, 5_000);
        sim.state.players[0][1].vel = Vec2::ZERO;
        sim.state.players[0][1].facing_bam = 0; // facing +X while ball strikes from behind (-X -> +X)
        sim.state.players[0][1].action = PlayerActionState::Normal;
        sim.state.ball.owner = None;
        sim.state.ball.pos = Vec3::from_milli(-4_350, 5_000, 80);
        sim.state.ball.vel = Vec3::from_milli(20_500, 0, 0);
        sim.state.ball.last_touch_team = Some(TeamSide::Home);
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        assert!(
            sim.state().ball.owner.is_none() && sim.state().ball.vel.x > Fp::from_milli(1_500),
            "20.5 m/s bullet pass from behind must produce an elastic heavy first-touch pop-out instead of 0ms glue"
        );
    }

    #[test]
    fn tackle_dispossession_and_directional_pass_shot_mechanics_work() {
        let mut snap = FixtureSnapshot::sample_five_a_side(2026_11);
        snap.rules.home_controller = SideController::Human;
        snap.rules.away_controller = SideController::Human;
        snap.rules.fouls_enabled = false; // Isolate deterministic dispossession kinematics first
        let mut sim = MatchSimulation::new(&snap).expect("valid 5v5 snapshot");
        sim.state.phase = MatchPhase::OpenPlay;

        // Park extra players safely away from center test lane
        for i in 1..5 {
            sim.state.players[0][i].pos = Vec2::from_milli(-18_000, -14_000 + (i as i64) * 2_000);
            sim.state.players[0][i].vel = Vec2::ZERO;
            sim.state.players[0][i].action = PlayerActionState::Normal;
            sim.state.players[1][i].pos = Vec2::from_milli(18_000, -14_000 + (i as i64) * 2_000);
            sim.state.players[1][i].vel = Vec2::ZERO;
            sim.state.players[1][i].action = PlayerActionState::Normal;
        }

        // 1A. NO 360° behind-the-back vacuum steal: defender 1.02m behind carrier facing away (`-X`) MUST NOT steal!
        sim.state.controlled_idx = [1, 1];
        sim.state.players[0][1].pos = Vec2::from_milli(0, 0);
        sim.state.players[0][1].facing_bam = 0; // facing +X
        sim.state.players[0][1].vel = Vec2::ZERO;
        sim.state.ball.owner = Some((TeamSide::Home, 1));
        sim.state.ball.pos = Vec3::from_milli(350, 0, 0);
        sim.state.ball.vel = Vec3::ZERO;

        sim.state.players[1][1].pos = Vec2::from_milli(-680, 0); // 1.03m from ball, behind carrier's back
        sim.state.players[1][1].facing_bam = 32_768; // facing -X (away from ball!)
        sim.state.players[1][1].vel = Vec2::ZERO;
        sim.state.prev_buttons = [0, 0];
        sim.tick(&[
            InputFrame::IDLE,
            InputFrame {
                move_x: -127,
                buttons: BTN_TACKLE,
                ..InputFrame::IDLE
            },
        ]);
        assert_eq!(
            sim.state().ball.owner,
            Some((TeamSide::Home, 1)),
            "defender behind carrier facing away must NOT vacuum-steal the ball"
        );

        // 1B. Physical Shielding (`BTN_JOCKEY`): carrier shielding between defender and ball absorbs standing reach!
        sim.state.players[0][1].pos = Vec2::from_milli(0, 0);
        sim.state.players[0][1].facing_bam = 0;
        sim.state.players[0][1].vel = Vec2::ZERO;
        sim.state.players[0][1].action = PlayerActionState::Normal;
        sim.state.ball.owner = Some((TeamSide::Home, 1));
        sim.state.ball.pos = Vec3::from_milli(420, 0, 0);

        sim.state.players[1][1].pos = Vec2::from_milli(-420, 260); // oblique side-rear through carrier's body
        sim.state.players[1][1].facing_bam = 0;
        sim.state.players[1][1].vel = Vec2::ZERO;
        sim.state.players[1][1].action = PlayerActionState::Normal;
        sim.state.prev_buttons = [BTN_JOCKEY, 0];
        sim.tick(&[
            InputFrame {
                buttons: BTN_JOCKEY,
                ..InputFrame::IDLE
            },
            InputFrame {
                move_x: 127,
                move_y: -45,
                buttons: BTN_TACKLE,
                ..InputFrame::IDLE
            },
        ]);
        assert_eq!(
            sim.state().ball.owner,
            Some((TeamSide::Home, 1)),
            "shielding carrier (`BTN_JOCKEY`) positioned between tackler and ball must protect possession"
        );

        // 1C. Clean Frontal Standing Tackle (`~0.72m` head-on): hooks ball into tackler's stride WITHOUT knocking carrier down!
        sim.state.players[0][1].pos = Vec2::from_milli(0, 0);
        sim.state.players[0][1].facing_bam = 0;
        sim.state.players[0][1].vel = Vec2::ZERO;
        sim.state.players[0][1].action = PlayerActionState::Normal;
        sim.state.ball.owner = Some((TeamSide::Home, 1));
        sim.state.ball.pos = Vec3::from_milli(360, 0, 0);

        sim.state.players[1][1].pos = Vec2::from_milli(1_060, 0); // 0.70m in front of ball
        sim.state.players[1][1].facing_bam = 32_768; // facing -X directly at ball
        sim.state.players[1][1].vel = Vec2::ZERO;
        sim.state.players[1][1].action = PlayerActionState::Normal;
        sim.state.prev_buttons = [0, 0];
        sim.tick(&[
            InputFrame::IDLE,
            InputFrame {
                move_x: -127,
                buttons: BTN_TACKLE,
                ..InputFrame::IDLE
            },
        ]);
        assert_eq!(
            sim.state().ball.owner,
            Some((TeamSide::Away, 1)),
            "clean frontal standing tackle in range must hook possession cleanly"
        );
        assert!(
            !matches!(sim.state().players[0][1].action, PlayerActionState::Stumbled { .. }),
            "routine standing tackle must NOT face-plant the carrier onto the grass"
        );

        // 1D. Outstretched Standing Toe-Poke (`~1.02m` reach): pokes ball LOOSE into space (`owner == None`)!
        sim.state.players[0][1].pos = Vec2::from_milli(0, 0);
        sim.state.players[0][1].facing_bam = 0;
        sim.state.players[0][1].vel = Vec2::from_milli(6_500, 0); // sprinting carrier
        sim.state.players[0][1].action = PlayerActionState::Normal;
        sim.state.ball.owner = Some((TeamSide::Home, 1));
        sim.state.ball.pos = Vec3::from_milli(360, 0, 0);

        sim.state.players[1][1].pos = Vec2::from_milli(1_380, 0); // 1.02m from ball -> outstretched boot tip (`480mm` boot_to_ball > `390mm`)
        sim.state.players[1][1].facing_bam = 32_768;
        sim.state.players[1][1].vel = Vec2::ZERO;
        sim.state.players[1][1].action = PlayerActionState::Normal;
        sim.state.prev_buttons = [0, 0];
        sim.tick(&[
            InputFrame::IDLE,
            InputFrame {
                move_x: -127,
                buttons: BTN_TACKLE,
                ..InputFrame::IDLE
            },
        ]);
        assert!(
            sim.state().ball.owner.is_none() && sim.state().ball.vel.xy().len() > Fp::from_milli(3_500),
            "outstretched toe-poke must knock the ball loose with realistic pace ({:?}, {:?})",
            sim.state().ball.owner,
            sim.state().ball.vel
        );

        // 2A. Pass Direction × Charge Force: Near (`6m`) vs Far (`21m`) Teammate Selection in Same Corridor!
        let setup_pass_corridor = |sim: &mut MatchSimulation| {
            sim.state.phase = MatchPhase::OpenPlay;
            sim.state.controlled_idx = [1, 1];
            sim.state.players[0][1].pos = Vec2::from_milli(-10_000, 0);
            sim.state.players[0][1].vel = Vec2::ZERO;
            sim.state.players[0][1].facing_bam = 0;
            sim.state.players[0][1].action = PlayerActionState::Normal;
            // Near teammate (`slot 2`) 5.5m ahead; Far teammate (`slot 3`) 20.5m ahead along +X!
            sim.state.players[0][2].pos = Vec2::from_milli(-4_500, 300);
            sim.state.players[0][2].vel = Vec2::ZERO;
            sim.state.players[0][3].pos = Vec2::from_milli(10_500, -300);
            sim.state.players[0][3].vel = Vec2::ZERO;
            sim.state.players[0][4].pos = Vec2::from_milli(-12_000, -14_000);
            sim.state.players[0][4].vel = Vec2::ZERO;
            sim.state.ball.owner = Some((TeamSide::Home, 1));
            sim.state.ball.pos = Vec3::from_milli(-9_650, 0, 0);
            sim.state.ball.vel = Vec3::ZERO;
            sim.state.ball.pass_in_flight = None;
            sim.state.prev_buttons = [0, 0];
        };

        // Light tap (`2` ticks `BTN_PASS`) -> selects NEAR teammate (`slot 2`) at cushioned speed!
        setup_pass_corridor(&mut sim);
        for _ in 0..2 {
            sim.tick(&[
                InputFrame {
                    move_x: 127,
                    aim_x: 127,
                    buttons: BTN_PASS,
                    ..InputFrame::IDLE
                },
                InputFrame::IDLE,
            ]);
        }
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        let tap_pass = sim.state().ball.pass_in_flight.clone().expect("tap pass launched");
        let tap_spd = sim.state().ball.vel.xy().len();
        assert_eq!(tap_pass.intended_receiver_idx, 2, "light tap must target near teammate");

        // Firm hold (`23` ticks `BTN_PASS`) -> skips near teammate to hit FAR teammate (`slot 3`) much harder!
        setup_pass_corridor(&mut sim);
        for _ in 0..23 {
            sim.tick(&[
                InputFrame {
                    move_x: 127,
                    aim_x: 127,
                    buttons: BTN_PASS,
                    ..InputFrame::IDLE
                },
                InputFrame::IDLE,
            ]);
        }
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        let firm_pass = sim.state().ball.pass_in_flight.clone().expect("firm pass launched");
        let firm_spd = sim.state().ball.vel.xy().len();
        assert_eq!(firm_pass.intended_receiver_idx, 3, "high-force pass must target far teammate in corridor");
        assert!(
            firm_spd > tap_spd + Fp::from_milli(6_500),
            "firm long pass ({:?}) must travel markedly faster than short tap ({:?})",
            firm_spd,
            tap_spd
        );

        // 2B. Driven Ground Pass (`BTN_JOCKEY | BTN_PASS`) vs Manual Open-Lane Directional Pass!
        setup_pass_corridor(&mut sim);
        for _ in 0..3 {
            sim.tick(&[
                InputFrame {
                    move_x: 127,
                    aim_x: 127,
                    buttons: BTN_PASS | BTN_JOCKEY,
                    ..InputFrame::IDLE
                },
                InputFrame::IDLE,
            ]);
        }
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        let driven_spd = sim.state().ball.vel.xy().len();
        assert!(
            driven_spd >= Fp::from_milli(18_000),
            "driven pass (`BTN_JOCKEY + BTN_PASS`) must zip above 18 m/s (got {:?})",
            driven_spd
        );

        // Aim pure `+Y` (`move_y = 127`) where NO teammate stands (`slot 4` is at `-14m`, `slots 2,3` along `+X`):
        // Must pass along `+Y` (`vel.y > 7 m/s`) instead of overriding stick by 90°!
        setup_pass_corridor(&mut sim);
        for _ in 0..4 {
            sim.tick(&[
                InputFrame {
                    move_y: 127,
                    aim_y: 127,
                    buttons: BTN_PASS,
                    ..InputFrame::IDLE
                },
                InputFrame::IDLE,
            ]);
        }
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        assert!(
            sim.state().ball.vel.y > Fp::from_milli(7_000)
                && sim.state().ball.vel.x.abs() < Fp::from_milli(3_000),
            "aiming into an empty +Y lane must pass along +Y instead of hijacking 90° sideways ({:?})",
            sim.state().ball.vel
        );

        // 2C. Through-Ball (`BTN_THROUGH`): force scales lead distance into space!
        setup_pass_corridor(&mut sim);
        for _ in 0..2 {
            sim.tick(&[
                InputFrame {
                    move_x: 127,
                    aim_x: 127,
                    buttons: BTN_THROUGH,
                    ..InputFrame::IDLE
                },
                InputFrame::IDLE,
            ]);
        }
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        let short_thr_x = sim.state().ball.pass_in_flight.as_ref().unwrap().target_pos.x;

        setup_pass_corridor(&mut sim);
        // Move slot 3 out of corridor so both compare lead distance on slot 2 (`x = -4.5m`)!
        sim.state.players[0][3].pos = Vec2::from_milli(-12_000, 14_000);
        for _ in 0..22 {
            sim.tick(&[
                InputFrame {
                    move_x: 127,
                    aim_x: 127,
                    buttons: BTN_THROUGH,
                    ..InputFrame::IDLE
                },
                InputFrame::IDLE,
            ]);
        }
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        let deep_thr_x = sim.state().ball.pass_in_flight.as_ref().unwrap().target_pos.x;
        assert!(
            deep_thr_x > short_thr_x + Fp::from_milli(3_500),
            "charged through-ball ({:?}) must lead much deeper into space than light tap ({:?})",
            deep_thr_x,
            short_thr_x
        );

        // 3. Shot Direction × Shot Type (`Low Skimmer`, `Sweet-Spot Laces`, `Overcharge`, `Finesse`, `Chip`)!
        let setup_shooter = |sim: &mut MatchSimulation| {
            sim.state.phase = MatchPhase::OpenPlay;
            sim.state.controlled_idx = [1, 1];
            sim.state.players[0][0].pos = Vec2::from_milli(-27_000, 0);
            sim.state.players[1][0].pos = Vec2::from_milli(27_600, 0);
            sim.state.players[1][0].vel = Vec2::ZERO;
            sim.state.players[1][0].action = PlayerActionState::Normal;
            for idx in 2..5 {
                sim.state.players[0][idx].pos = Vec2::from_milli(-15_000, -14_000 + (idx as i64) * 2_000);
                sim.state.players[0][idx].vel = Vec2::ZERO;
                sim.state.players[1][idx].pos = Vec2::from_milli(-5_000, -14_000 + (idx as i64) * 2_000);
                sim.state.players[1][idx].vel = Vec2::ZERO;
            }
            sim.state.players[1][1].pos = Vec2::from_milli(-5_000, -16_000);
            sim.state.players[1][1].vel = Vec2::ZERO;
            sim.state.players[0][1].pos = Vec2::from_milli(17_500, 0);
            sim.state.players[0][1].vel = Vec2::ZERO;
            sim.state.players[0][1].facing_bam = 0;
            // Shooting 105 carries no shot error (`105 - Shooting` points): the test reads the aim.
            sim.state.players[0][1].attributes.shooting = 105;
            sim.state.players[0][1].action = PlayerActionState::Normal;
            sim.state.ball.owner = Some((TeamSide::Home, 1));
            sim.state.ball.pos = Vec3::from_milli(17_850, 0, 0);
            sim.state.ball.vel = Vec3::ZERO;
            sim.state.ball.spin_side = Fp::ZERO;
            sim.state.ball.spin_top = Fp::ZERO;
            sim.state.prev_buttons = [0, 0];
        };

        // Left-post vs Right-post directional stick aiming
        setup_shooter(&mut sim);
        for _ in 0..8 {
            sim.tick(&[
                InputFrame {
                    move_x: 110,
                    move_y: -85,
                    aim_x: 110,
                    aim_y: -85,
                    buttons: BTN_SHOOT,
                    ..InputFrame::IDLE
                },
                InputFrame::IDLE,
            ]);
        }
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        let left_vy = sim.state().ball.vel.y;

        setup_shooter(&mut sim);
        for _ in 0..8 {
            sim.tick(&[
                InputFrame {
                    move_x: 110,
                    move_y: 85,
                    aim_x: 110,
                    aim_y: 85,
                    buttons: BTN_SHOOT,
                    ..InputFrame::IDLE
                },
                InputFrame::IDLE,
            ]);
        }
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        let right_vy = sim.state().ball.vel.y;
        assert!(
            left_vy < Fp::from_milli(-1_200) && right_vy > Fp::from_milli(1_200),
            "diagonal left/right stick must steer shots toward opposite posts ({:?} vs {:?})",
            left_vy,
            right_vy
        );

        // Cheeky Chip Shot (`BTN_SHOOT | BTN_CALL_RUN`) vs Low Skimmer (`2` ticks) vs Red-Bar Overcharge (`26` ticks)
        setup_shooter(&mut sim);
        for _ in 0..8 {
            sim.tick(&[
                InputFrame {
                    move_x: 127,
                    aim_x: 127,
                    buttons: BTN_SHOOT | BTN_CALL_RUN,
                    ..InputFrame::IDLE
                },
                InputFrame::IDLE,
            ]);
        }
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        let chip_vz = sim.state().ball.vel.z;
        let chip_spin_top = sim.state().ball.spin_top;
        assert!(
            chip_vz > Fp::from_milli(5_500) && chip_spin_top < Fp::from_milli(-2_000),
            "chip shot must launch high with checking backspin (vz={:?}, spin_top={:?})",
            chip_vz,
            chip_spin_top
        );

        setup_shooter(&mut sim);
        for _ in 0..2 {
            sim.tick(&[
                InputFrame {
                    move_x: 127,
                    aim_x: 127,
                    buttons: BTN_SHOOT,
                    ..InputFrame::IDLE
                },
                InputFrame::IDLE,
            ]);
        }
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        let low_vz = sim.state().ball.vel.z;

        setup_shooter(&mut sim);
        // Hold past the full 54-tick (900 ms) shot bar so it auto-fires at 100% red-bar overcharge.
        for _ in 0..60 {
            sim.tick(&[
                InputFrame {
                    move_x: 127,
                    aim_x: 127,
                    buttons: BTN_SHOOT,
                    ..InputFrame::IDLE
                },
                InputFrame::IDLE,
            ]);
        }
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        let redbar_vz = sim.state().ball.vel.z;
        assert!(
            low_vz < Fp::from_milli(950) && redbar_vz > Fp::from_milli(5_500),
            "quick tap must skim low ({:?}) while 100% red-bar overcharge blasts steeply ({:?})",
            low_vz,
            redbar_vz
        );

        // Finesse Curler (`BTN_SHOOT | BTN_JOCKEY`) imparts strong corner-bending `spin_side`
        setup_shooter(&mut sim);
        for _ in 0..10 {
            sim.tick(&[
                InputFrame {
                    move_x: 115,
                    move_y: 75,
                    aim_x: 115,
                    aim_y: 75,
                    buttons: BTN_SHOOT | BTN_JOCKEY,
                    ..InputFrame::IDLE
                },
                InputFrame::IDLE,
            ]);
        }
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        assert!(
            sim.state().ball.spin_side.abs() > Fp::from_milli(4_500),
            "finesse shot (`BTN_JOCKEY + BTN_SHOOT`) must impart strong Magnus side-spin ({:?})",
            sim.state().ball.spin_side
        );

        // 4A. Charging Movement Speed Cap (Codex PR #10 Finding #1):
        // Holding kick + full stick + sprint must NEVER accelerate the carrier above ordinary sprint `top_speed`!
        setup_shooter(&mut sim);
        sim.state.players[0][1].pos = Vec2::from_milli(-15_000, 0);
        sim.state.ball.pos = Vec3::from_milli(-14_650, 0, 0);
        for _ in 0..35 {
            sim.tick(&[
                InputFrame {
                    move_x: 127,
                    buttons: BTN_SPRINT,
                    ..InputFrame::IDLE
                },
                InputFrame::IDLE,
            ]);
        }
        let normal_sprint_speed = sim.state().players[0][1].vel.len();

        setup_shooter(&mut sim);
        sim.state.players[0][1].pos = Vec2::from_milli(-15_000, 0);
        sim.state.ball.pos = Vec3::from_milli(-14_650, 0, 0);
        sim.state.players[0][1].vel = Vec2::new(normal_sprint_speed, Fp::ZERO);
        let mut peak_charging_speed = Fp::ZERO;
        for _ in 0..27 {
            sim.tick(&[
                InputFrame {
                    move_x: 127,
                    aim_x: 127,
                    buttons: BTN_SPRINT | BTN_PASS,
                    ..InputFrame::IDLE
                },
                InputFrame::IDLE,
            ]);
            peak_charging_speed = peak_charging_speed.max(sim.state().players[0][1].vel.len());
        }
        assert!(
            peak_charging_speed <= normal_sprint_speed + Fp::from_milli(5),
            "charging a kick while sprinting ({:?}) must NEVER boost carrier speed beyond top_speed ({:?})",
            peak_charging_speed,
            normal_sprint_speed
        );

        // 4B. Vertical Reach Gating on Aerial Chest-Cushioned Possession (Codex PR #10 Finding #2):
        // Grounded passive step-in, standing tackle, and low turf slide must NOT steal a chest-high (`z = 1.25m`) ball!
        let setup_chest_trap = |sim: &mut MatchSimulation, def_x_mm: i64| {
            sim.state.phase = MatchPhase::OpenPlay;
            sim.state.controlled_idx = [1, 1];
            sim.state.players[0][1].pos = Vec2::from_milli(0, 0);
            sim.state.players[0][1].vel = Vec2::ZERO;
            sim.state.players[0][1].z = Fp::ZERO;
            sim.state.players[0][1].facing_bam = 0;
            sim.state.players[0][1].action = PlayerActionState::Normal;
            sim.state.ball.owner = Some((TeamSide::Home, 1));
            sim.state.ball.pos = Vec3::from_milli(340, 0, 1_250); // 1.25m chest-cushioned aerial trap
            sim.state.ball.vel = Vec3::ZERO;

            sim.state.players[1][1].pos = Vec2::from_milli(def_x_mm, 0);
            sim.state.players[1][1].vel = Vec2::ZERO;
            sim.state.players[1][1].z = Fp::ZERO;
            sim.state.players[1][1].facing_bam = 32_768; // facing -X directly at ball
            sim.state.players[1][1].action = PlayerActionState::Normal;
            sim.state.prev_buttons = [0, 0];
        };

        // Grounded passive jockey step-in (`def_x = 0.62m`, `dist_ball = 0.28m < 0.475m`, but `ball_z = 1.25m > 0.52m`)
        setup_chest_trap(&mut sim, 620);
        sim.state.prev_buttons = [0, BTN_JOCKEY];
        sim.tick(&[
            InputFrame::IDLE,
            InputFrame {
                buttons: BTN_JOCKEY,
                ..InputFrame::IDLE
            },
        ]);
        assert_eq!(
            sim.state().ball.owner,
            Some((TeamSide::Home, 1)),
            "grounded passive step-in must NOT pluck a 1.25m chest-cushioned ball with a foot"
        );

        // Grounded standing tackle (`def_x = 0.96m`, `ball_z = 1.25m > 0.68m`)
        setup_chest_trap(&mut sim, 960);
        sim.tick(&[
            InputFrame::IDLE,
            InputFrame {
                move_x: -127,
                buttons: BTN_TACKLE,
                ..InputFrame::IDLE
            },
        ]);
        assert_eq!(
            sim.state().ball.owner,
            Some((TeamSide::Home, 1)),
            "grounded standing tackle must NOT steal a 1.25m chest-cushioned ball above boot reach"
        );

        // Grounded turf slide (`def_x = 0.96m`, `ball_z = 1.25m > 0.42m`)
        setup_chest_trap(&mut sim, 960);
        sim.tick(&[
            InputFrame::IDLE,
            InputFrame {
                move_x: -127,
                buttons: BTN_SLIDE,
                ..InputFrame::IDLE
            },
        ]);
        assert_eq!(
            sim.state().ball.owner,
            Some((TeamSide::Home, 1)),
            "grounded slide tackle must NOT sweep a 1.25m chest-cushioned ball from below"
        );
    }

    #[test]
    fn goalkeeper_airborne_dive_over_bar_tip_and_high_cross_punch_work() {
        let mut snap = FixtureSnapshot::sample_five_a_side(2026_12);
        snap.rules.home_controller = SideController::Human;
        snap.rules.away_controller = SideController::Human;
        let mut sim = MatchSimulation::new(&snap).expect("valid 5v5 snapshot");
        sim.state.phase = MatchPhase::OpenPlay;

        for idx in 1..5 {
            sim.state.players[0][idx].pos = Vec2::from_milli(-12_000, -14_000 + (idx as i64) * 2_000);
            sim.state.players[0][idx].vel = Vec2::ZERO;
            sim.state.players[1][idx].pos = Vec2::from_milli(0, -14_000 + (idx as i64) * 2_000);
            sim.state.players[1][idx].vel = Vec2::ZERO;
        }

        // 1. Airborne Top-Corner GK Dive (`IMG_0364`) + Fingertip Tip Over the Crossbar (`IMG_0356`) -> Corner Kick!
        let half_len = sim.state().format.half_length().to_milli();
        let goal_h = sim.state().format.goal_height().to_milli();
        sim.state.players[1][0].pos = Vec2::from_milli(half_len - 1_200, 0);
        sim.state.players[1][0].vel = Vec2::ZERO;
        sim.state.players[1][0].z = Fp::ZERO;
        sim.state.players[1][0].vz = Fp::ZERO;
        sim.state.players[1][0].action = PlayerActionState::Normal;

        sim.set_last_touch(TeamSide::Home, 1);
        sim.state.ball.owner = None;
        sim.state.ball.pos = Vec3::from_milli(half_len - 8_200, 200, 1_100);
        sim.state.ball.vel = Vec3::from_milli(23_500, 3_600, 3_350); // Blistering top-corner riser!
        sim.state.ball.spin_side = Fp::ZERO;
        sim.state.ball.spin_top = Fp::from_milli(800);

        let mut peak_gk_z = Fp::ZERO;
        let mut saw_tip_save = false;
        for _ in 0..40 {
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            peak_gk_z = peak_gk_z.max(sim.state().players[1][0].z);
            if sim
                .state()
                .recorded_events
                .iter()
                .any(|e| e.detail.contains("tips it over the bar"))
            {
                saw_tip_save = true;
            }
            if matches!(
                sim.state().phase,
                MatchPhase::SetPiece {
                    kind: RestartKind::CornerKick,
                    ..
                }
            ) {
                break;
            }
        }
        assert!(
            peak_gk_z > Fp::from_milli(180),
            "GK diving for a high top-corner riser must launch airborne ({:?})",
            peak_gk_z
        );
        assert!(
            saw_tip_save && sim.state().score[0] == 0,
            "blistering high shot at `(goal_h = {}mm)` must be tipped over the bar without conceding",
            goal_h
        );
        assert!(
            matches!(
                sim.state().phase,
                MatchPhase::SetPiece {
                    kind: RestartKind::CornerKick,
                    team: TeamSide::Home,
                    ..
                }
            ),
            "fingertip save over the crossbar must award an attacking Corner Kick (got {:?})",
            sim.state().phase
        );

        // 2. Crowded-Box High-Cross GK Leap & Fist Punch Clear (`IMG_0365`)!
        sim.state.phase = MatchPhase::OpenPlay;
        sim.state.controlled_idx = [4, 1];
        sim.state.players[1][0].pos = Vec2::from_milli(half_len - 2_200, 0);
        sim.state.players[1][0].vel = Vec2::ZERO;
        sim.state.players[1][0].z = Fp::ZERO;
        sim.state.players[1][0].vz = Fp::ZERO;
        sim.state.players[1][0].action = PlayerActionState::Normal;
        // Contesting Home striker lurking 0.5m away inside the 6-yard area!
        sim.state.players[0][4].pos = Vec2::from_milli(half_len - 2_650, 250);
        sim.state.players[0][4].vel = Vec2::ZERO;

        sim.set_last_touch(TeamSide::Home, 2);
        sim.state.ball.owner = None;
        sim.state.ball.pos = Vec3::from_milli(half_len - 2_650, 2_850, 2_180);
        sim.state.ball.vel = Vec3::from_milli(1_400, -13_600, -420); // Fast whipped aerial cross across 6-yard box!

        let mut gk_leapt = false;
        let mut punched_upfield = false;
        for _ in 0..24 {
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            if sim.state().players[1][0].z > Fp::from_milli(220) {
                gk_leapt = true;
            }
            if sim.state().ball.last_touch_team == Some(TeamSide::Away)
                && sim.state().ball.vel.x < Fp::from_milli(-9_000)
            {
                punched_upfield = true;
                break;
            }
        }
        assert!(
            gk_leapt && punched_upfield,
            "GK must leap ({gk_leapt}) and punch a crowded fast aerial cross clear upfield ({punched_upfield})"
        );
    }

    #[test]
    fn assisted_auto_switching_follows_ball_and_respects_manual_override_and_modes() {
        let mut snap = FixtureSnapshot::sample_five_a_side(2026_21);
        snap.rules.home_controller = SideController::Human;
        snap.rules.away_controller = SideController::Human;
        let mut sim = MatchSimulation::new(&snap).expect("valid 5v5 snapshot");
        sim.state.phase = MatchPhase::OpenPlay;

        // Place Away defenders: #1 far left (-12, -10), #2 right in front of Home ball carrier (-7.5, +6)
        sim.state.controlled_idx = [4, 1];
        sim.state.switch_cooldown = [0, 0];
        sim.state.manual_switch_lock = [0, 0];
        sim.state.players[1][1].pos = Vec2::from_milli(-12_000, -10_500);
        sim.state.players[1][2].pos = Vec2::from_milli(-7_500, 6_000);
        sim.state.players[1][3].pos = Vec2::from_milli(2_000, -8_000);
        sim.state.players[1][4].pos = Vec2::from_milli(5_000, 8_000);

        // Home #4 carries the ball at (-5.0, +6.0) right toward Away #2!
        sim.state.players[0][4].pos = Vec2::from_milli(-5_000, 6_000);
        sim.state.ball.owner = Some((TeamSide::Home, 4));
        sim.state.ball.pos = Vec3::from_milli(-5_200, 6_000, 0);

        // 1. In `Manual` mode, Away controlled player (#1) does NOT auto-switch even though #2 is right on the ball!
        let mut away_manual = InputFrame::IDLE;
        away_manual.reserved = InputFrame::encode_auto_switch_mode(crate::input::AutoSwitchMode::Manual);
        sim.tick(&[InputFrame::IDLE, away_manual]);
        assert_eq!(
            sim.state().controlled_idx[1],
            1,
            "Manual auto-switch mode must not switch Away player without BTN_SWITCH"
        );

        // 2. In `AirAndLoose` mode ("Air Balls", FIFA 11/12's shipped setting) Away's controlled
        //    player (#1) keeps control while the opponent dribbles on the ground...
        let mut away_air = InputFrame::IDLE;
        away_air.reserved = InputFrame::encode_auto_switch_mode(crate::input::AutoSwitchMode::AirAndLoose);
        sim.tick(&[InputFrame::IDLE, away_air]);
        assert_eq!(
            sim.state().controlled_idx[1],
            1,
            "AirAndLoose mode must not auto-switch while opponent carries ball on ground"
        );

        // ...and while the opponent's ground pass is on its way past #2...
        sim.state.ball.owner = None;
        sim.state.ball.last_touch_team = Some(TeamSide::Home);
        sim.state.ball.pos = Vec3::from_milli(-6_200, 6_000, 110);
        sim.state.ball.prev_pos = Vec3::from_milli(-6_000, 6_000, 110);
        sim.state.ball.vel = Vec3::from_milli(-11_000, 0, 0);
        sim.state.ball.pass_in_flight = Some(PassInFlight {
            team: TeamSide::Home,
            passer_idx: 4,
            passer_id: String::new(),
            passer_name: String::new(),
            intended_receiver_idx: 3,
            target_pos: Vec2::from_milli(-20_000, 6_000),
            launched_tick: sim.state.tick,
            receiver_was_offside: false,
        });
        sim.tick(&[InputFrame::IDLE, away_air]);
        assert_eq!(
            sim.state().controlled_idx[1],
            1,
            "AirAndLoose mode must not auto-switch on an opponent's pass in flight"
        );

        // ...and at hip height (a bouncing pass is not an air ball)...
        sim.state.ball.pos = Vec3::from_milli(-6_200, 6_000, 1_450);
        sim.state.ball.prev_pos = Vec3::from_milli(-6_000, 6_000, 1_400);
        sim.state.ball.vel = Vec3::from_milli(-11_000, 0, 1_200);
        sim.state.ball.pass_in_flight.as_mut().expect("pass").launched_tick = sim.state.tick;
        sim.tick(&[InputFrame::IDLE, away_air]);
        assert_eq!(
            sim.state().controlled_idx[1],
            1,
            "AirAndLoose mode must not auto-switch on a ball below the air-ball height"
        );

        // ...then switches once, on the tick the ball climbs through 2.4 m.
        sim.state.ball.pos = Vec3::from_milli(-6_200, 6_000, 2_450);
        sim.state.ball.prev_pos = Vec3::from_milli(-6_100, 6_000, 2_350);
        sim.state.ball.vel = Vec3::from_milli(-3_000, 0, 1_200);
        sim.tick(&[InputFrame::IDLE, away_air]);
        assert_eq!(
            sim.state().controlled_idx[1],
            2,
            "AirAndLoose mode must auto-switch to the best-placed defender on an air ball"
        );

        // A loose ball (Away got a touch on it) also switches: #1 is back in control far away,
        // the ball lies free at #2's feet.
        sim.state.controlled_idx[1] = 1;
        sim.state.switch_cooldown[1] = 0;
        sim.state.manual_switch_lock[1] = 0;
        sim.state.ball.owner = None;
        sim.state.ball.pass_in_flight = None;
        sim.state.ball.last_touch_team = Some(TeamSide::Away);
        sim.state.ball.pos = Vec3::from_milli(-7_000, 2_000, 110);
        sim.state.ball.prev_pos = Vec3::from_milli(-7_000, 2_000, 110);
        sim.state.ball.vel = Vec3::ZERO;
        sim.state.players[1][2].pos = Vec2::from_milli(-9_000, 2_000);
        sim.state.players[0][4].pos = Vec2::from_milli(6_000, 8_000);
        sim.tick(&[InputFrame::IDLE, away_air]);
        assert_eq!(
            sim.state().controlled_idx[1],
            2,
            "AirAndLoose mode must auto-switch to the nearest defender on a loose ball"
        );
        // Back to the starting picture for the steps below (Home's own control followed the loose ball).
        sim.state.players[1][2].pos = Vec2::from_milli(-7_500, 6_000);
        sim.state.players[0][4].pos = Vec2::from_milli(-5_000, 6_000);
        sim.state.controlled_idx[0] = 4;
        sim.state.switch_cooldown[0] = 0;
        sim.state.ball.last_touch_team = Some(TeamSide::Home);

        // 3. Default `AssistedBall` mode tracks the ball carrier automatically on defense!
        sim.state.controlled_idx[1] = 1;
        sim.state.switch_cooldown[1] = 0;
        sim.state.manual_switch_lock[1] = 0;
        sim.state.ball.owner = Some((TeamSide::Home, 4));
        sim.state.ball.pos = Vec3::from_milli(-5_200, 6_000, 0);
        sim.state.ball.vel = Vec3::ZERO;
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]); // default reserved=0 => AssistedBall
        assert_eq!(
            sim.state().controlled_idx[1],
            2,
            "AssistedBall mode must automatically switch active defender to follow the ball"
        );

        // 4. Manual `BTN_SWITCH` overrides to next best defender (`best_switch_target`) and holds `manual_switch_lock`!
        let expected_next = sim
            .best_switch_target(TeamSide::Away)
            .expect("must expose next switch candidate");
        assert_ne!(expected_next, 2);
        sim.tick(&[
            InputFrame::IDLE,
            InputFrame {
                buttons: BTN_SWITCH,
                ..InputFrame::IDLE
            },
        ]);
        assert_eq!(
            sim.state().controlled_idx[1],
            expected_next,
            "BTN_SWITCH must switch to best_switch_target"
        );
        assert!(
            sim.state().manual_switch_lock[1] >= 70,
            "manual BTN_SWITCH must engage ~1.25s manual_switch_lock grace window"
        );

        // During the grace window, even if the opponent launches AND completes a pass (`execute_kick` + `resolve_ball_contacts`),
        // Away's manual_switch_lock MUST stay intact past `switch_cooldown` (Codex PR #16 regression check)!
        sim.state.players[0][3].pos = Vec2::from_milli(-5_000, 1_200);
        for _ in 0..3 {
            sim.tick(&[
                InputFrame {
                    move_y: -127,
                    aim_y: -127,
                    buttons: BTN_PASS,
                    ..InputFrame::IDLE
                },
                InputFrame::IDLE,
            ]);
        }
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]); // Home #4 releases pass!
        for _ in 0..30 {
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        }
        assert_eq!(
            sim.state().ball.owner,
            Some((TeamSide::Home, 3)),
            "Home #3 must have received the pass during Away's manual grace window"
        );
        assert!(
            sim.state().manual_switch_lock[1] > 0,
            "opponent pass launch & completion must not clear defending team's manual_switch_lock"
        );
        assert_eq!(
            sim.state().controlled_idx[1],
            expected_next,
            "AssistedBall must respect manual_switch_lock during grace window even across opponent passes"
        );

        // Once the 75-tick manual grace lock expires and ball is back at (-5.2, +6.0) by #2, AssistedBall resumes!
        for _ in 0..55 {
            sim.state.players[0][4].pos = Vec2::from_milli(-5_000, 6_000);
            sim.state.players[1][2].pos = Vec2::from_milli(-7_200, 6_000);
            sim.state.ball.owner = Some((TeamSide::Home, 4));
            sim.state.ball.pos = Vec3::from_milli(-5_200, 6_000, 0);
            sim.state.ball.pass_in_flight = None;
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        }
        assert_eq!(
            sim.state().controlled_idx[1],
            2,
            "AssistedBall must resume tracking the ball after manual_switch_lock expires"
        );
    }

    #[test]
    fn overhauled_throw_in_overhead_staging_infield_clamp_and_law11_no_offside() {
        let mut snap = FixtureSnapshot::sample_eleven_a_side(2026_22);
        snap.rules.home_controller = SideController::Human;
        snap.rules.away_controller = SideController::Human;
        let mut sim = MatchSimulation::new(&snap).expect("valid 11v11 snapshot");

        let half_wid = sim.state().format.half_width();
        let spot = Vec2::new(Fp::from_milli(12_000), half_wid);
        sim.setup_set_piece(RestartKind::ThrowIn, TeamSide::Home, spot);

        let MatchPhase::SetPiece {
            kind: RestartKind::ThrowIn,
            team: TeamSide::Home,
            ..
        } = sim.state().phase
        else {
            panic!("expected ThrowIn SetPiece phase");
        };
        let taker_idx = sim.state().controlled_idx[0];
        assert_eq!(
            sim.state().ball.pos.z,
            Fp::from_milli(1_820),
            "throw-in taker must hold ball overhead at z = 1.82m"
        );

        // Verify at least 3 infield teammates checked within 18m of the throw-in spot!
        let support_count = sim
            .state()
            .players[0]
            .iter()
            .enumerate()
            .skip(1)
            .filter(|(i, p)| *i != taker_idx && p.pos.dist(spot) <= Fp::from_milli(18_500))
            .count();
        assert!(
            support_count >= 3,
            "throw-in setup must stage at least 3 infield support options (got {support_count})"
        );

        // Hold `BTN_PASS` for 6 ticks while aiming dangerously along/toward the touchline (`move_x: 127, move_y: 50`),
        // then release to execute the throw-in!
        let hold_in = InputFrame {
            move_x: 127,
            move_y: 50,
            aim_x: 127,
            aim_y: 50,
            buttons: BTN_PASS,
            ..InputFrame::IDLE
        };
        for _ in 0..6 {
            sim.tick(&[hold_in, InputFrame::IDLE]);
        }
        assert!(
            matches!(
                sim.state().players[0][taker_idx].action,
                PlayerActionState::Charging { .. }
            ),
            "holding BTN_PASS during SetPiece must charge throw-in power"
        );

        // Release button to deliver!
        sim.tick(&[
            InputFrame {
                move_x: 127,
                move_y: 50,
                ..InputFrame::IDLE
            },
            InputFrame::IDLE,
        ]);
        assert_eq!(
            sim.state().phase,
            MatchPhase::OpenPlay,
            "releasing BTN_PASS must launch throw-in into OpenPlay"
        );
        let pif = sim
            .state()
            .ball
            .pass_in_flight
            .as_ref()
            .expect("throw-in must create PassInFlight");
        assert!(
            !pif.receiver_was_offside,
            "Law 11: a player cannot be offside directly from a throw-in"
        );
        assert!(
            pif.target_pos.y <= half_wid - Fp::from_milli(1_850),
            "throw-in target must clamp >= 1.85m inside the touchline (got {:?} vs {:?})",
            pif.target_pos.y,
            half_wid
        );

        // Step 65 ticks and verify the ball stays in bounds (no immediate opposite/same touchline turnover!) and reaches Home!
        let mut home_received = false;
        for _ in 0..65 {
            let recv_idx = sim.state().controlled_idx[0];
            let ball_xy = sim.state().ball.pos.xy();
            let recv_pos = sim.state().players[0][recv_idx].pos;
            let to_b = ball_xy - recv_pos;
            let dir = to_b.normalize_or_zero();
            let h_in = if to_b.len() > Fp::from_milli(250) {
                InputFrame {
                    move_x: (dir.x.to_milli() * 127 / 1_000).clamp(-127, 127) as i8,
                    move_y: (dir.y.to_milli() * 127 / 1_000).clamp(-127, 127) as i8,
                    ..InputFrame::IDLE
                }
            } else {
                InputFrame::IDLE
            };
            sim.tick(&[h_in, InputFrame::IDLE]);
            assert!(
                !matches!(
                    sim.state().phase,
                    MatchPhase::SetPiece {
                        kind: RestartKind::ThrowIn,
                        ..
                    }
                ),
                "clamped throw-in must never drift directly out of bounds for another throw-in"
            );
            if let Some((TeamSide::Home, idx)) = sim.state().ball.owner {
                if idx != taker_idx {
                    home_received = true;
                    break;
                }
            }
        }
        assert!(
            home_received,
            "assisted overhead throw-in must be cleanly received by an infield Home teammate"
        );
    }

    #[test]
    fn five_a_side_corner_has_a_short_outlet_on_both_touchlines() {
        let mut snap = FixtureSnapshot::sample_five_a_side(2026_23);
        snap.rules.home_controller = SideController::Human;
        snap.rules.away_controller = SideController::Human;
        for side in [TeamSide::Home, TeamSide::Away] {
            for touchline in [-1, 1] {
                let mut sim = MatchSimulation::new(&snap).unwrap();
                let spot = Vec2::from_milli(side.attack_sign(false) as i64 * 31_600, touchline * 23_050);
                sim.setup_set_piece(RestartKind::CornerKick, side, spot);
                let taker = sim.state.controlled_idx[side.index()];
                let short = sim.state.players[side.index()].iter().enumerate()
                    .filter(|(idx, p)| *idx != 0 && *idx != taker && !p.sent_off)
                    .filter(|(_, p)| p.pos.dist(spot) < Fp::from_int(9)).count();
                assert_eq!(short, 1, "missing short runner at {spot:?}");
                let mut input = [InputFrame::IDLE; 2];
                input[side.index()].buttons = BTN_PASS;
                sim.tick(&input);
                let preview = sim.corner_guide(&input).unwrap();
                sim.tick(&[InputFrame::IDLE; 2]);
                assert!(sim.corner_guide(&input).is_none());
                let pass = sim.state.ball.pass_in_flight.as_ref().unwrap();
                assert!(pass.target_pos.dist(preview) < Fp::from_milli(100));
                assert!(pass.target_pos.dist(spot) < Fp::from_int(9));
                assert_ne!(pass.intended_receiver_idx, taker);
                assert_eq!(sim.state.ball.vel.z, Fp::ZERO);
            }
        }
    }

    #[test]
    fn overhauled_corner_kick_box_staging_short_option_and_whipped_aerial_header_delivery() {
        let mut snap = FixtureSnapshot::sample_five_a_side(2026_23);
        snap.rules.home_controller = SideController::Human;
        snap.rules.away_controller = SideController::Human;
        let mut sim = MatchSimulation::new(&snap).expect("valid 5v5 snapshot");

        let half_len = sim.state().format.half_length();
        let half_wid = sim.state().format.half_width();
        let corner_spot = Vec2::new(half_len - Fp::from_milli(250), half_wid - Fp::from_milli(250));

        // 1. Verify box staging: attackers & defenders must stage in the attacking penalty area!
        sim.setup_set_piece(RestartKind::CornerKick, TeamSide::Home, corner_spot);
        let taker_idx = sim.state().controlled_idx[0];
        let attackers_in_att_third = sim
            .state()
            .players[0]
            .iter()
            .enumerate()
            .skip(1)
            .filter(|(i, p)| *i != taker_idx && p.pos.x > half_len - Fp::from_milli(12_500))
            .count();
        let defenders_in_box = sim
            .state()
            .players[1]
            .iter()
            .skip(1)
            .filter(|p| p.pos.x > half_len - Fp::from_milli(11_500))
            .count();
        assert!(
            attackers_in_att_third >= 2 && defenders_in_box >= 3,
            "corner kick must stage attackers ({attackers_in_att_third}) and defenders ({defenders_in_box}) inside the box"
        );

        // 2. Option A: Short Ground Corner (`BTN_PASS` hold + release) -> crisp ground ball to short support!
        for _ in 0..5 {
            sim.tick(&[
                InputFrame {
                    buttons: BTN_PASS,
                    ..InputFrame::IDLE
                },
                InputFrame::IDLE,
            ]);
        }
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        assert_eq!(sim.state().phase, MatchPhase::OpenPlay);
        assert_eq!(
            sim.state().ball.vel.z,
            Fp::ZERO,
            "BTN_PASS on corner must play a crisp ground short corner"
        );
        assert_ne!(
            sim.state().controlled_idx[0],
            taker_idx,
            "short corner must switch control to the short-corner support receiver"
        );

        // 3. Option B: Whipped In-Swinging Aerial Corner (`BTN_LOB` hold + release) -> high header cross into box!
        sim.setup_set_piece(RestartKind::CornerKick, TeamSide::Home, corner_spot);
        let taker_idx2 = sim.state().controlled_idx[0];
        for _ in 0..10 {
            sim.tick(&[
                InputFrame {
                    buttons: BTN_LOB,
                    ..InputFrame::IDLE
                },
                InputFrame::IDLE,
            ]);
        }
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        assert_eq!(sim.state().phase, MatchPhase::OpenPlay);
        let box_target_idx = sim.state().controlled_idx[0];
        assert!(
            box_target_idx != 0 && box_target_idx != taker_idx2,
            "aerial corner must switch active control to the target header attacker in the box"
        );
        assert!(
            sim.state().ball.spin_side.abs() >= Fp::from_milli(3_000),
            "whipped aerial corner must impart strong in-swinging Magnus side-spin"
        );

        let mut peak_z = Fp::ZERO;
        let mut entered_box = false;
        for _ in 0..75 {
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            peak_z = peak_z.max(sim.state().ball.pos.z);
            if sim.state().ball.pos.x > half_len - Fp::from_milli(9_500)
                && sim.state().ball.pos.y.abs() < Fp::from_milli(6_500)
            {
                entered_box = true;
            }
        }
        assert!(
            peak_z > Fp::from_milli(1_650) && entered_box,
            "whipped aerial corner must reach header height (peak_z={:?}) inside the penalty box ({entered_box})",
            peak_z
        );
    }

    #[test]
    fn fifa_assisted_shooting_passing_tackling_and_upgraded_goalkeeper_work() {
        let mut snap = FixtureSnapshot::sample_five_a_side(2026_24);
        snap.rules.home_controller = SideController::Human;
        snap.rules.away_controller = SideController::Human;
        let mut sim = MatchSimulation::new(&snap).expect("valid 5v5 snapshot");
        sim.state.phase = MatchPhase::OpenPlay;

        let half_len = sim.state().format.half_length().to_milli();
        let goal_hw = sim.state().format.goal_half_width();

        // Park extra players out of the way
        for idx in 1..5 {
            sim.state.players[0][idx].pos = Vec2::from_milli(-10_000, -12_000 + (idx as i64) * 2_000);
            sim.state.players[0][idx].vel = Vec2::ZERO;
            sim.state.players[1][idx].pos = Vec2::from_milli(-10_000, 12_000 - (idx as i64) * 2_000);
            sim.state.players[1][idx].vel = Vec2::ZERO;
        }

        // 1. Assisted Diagonal 45° D-Pad Shot (`move_x: 90, move_y: -90` from 11m out):
        //    Raw 45° ray would miss 11m wide, but FIFA goal-frame assist maps cleanly inside the post (`on_target`)!
        sim.state.controlled_idx = [4, 1];
        // Shooting 105 carries no shot error (`105 - Shooting` points), so the test reads the aim alone.
        sim.state.players[0][4].attributes.shooting = 105;
        sim.state.players[0][4].pos = Vec2::from_milli(half_len - 11_000, 0);
        sim.state.players[0][4].facing_bam = 0;
        sim.state.players[0][4].action = PlayerActionState::Normal;
        sim.state.players[1][0].pos = Vec2::from_milli(half_len - 600, 950); // GK shifted +Y
        sim.state.ball.owner = Some((TeamSide::Home, 4));
        sim.state.ball.pos = Vec3::from_milli(half_len - 10_650, 0, 0);
        let shots_on_before = sim.state().player_stats[0][4].shots_on_target;

        let diag_shoot = InputFrame {
            move_x: 90,
            move_y: -90,
            aim_x: 90,
            aim_y: -90,
            buttons: BTN_SHOOT,
            ..InputFrame::IDLE
        };
        for _ in 0..7 {
            sim.tick(&[diag_shoot, InputFrame::IDLE]);
        }
        sim.tick(&[
            InputFrame {
                move_x: 90,
                move_y: -90,
                ..InputFrame::IDLE
            },
            InputFrame::IDLE,
        ]);
        assert_eq!(
            sim.state().player_stats[0][4].shots_on_target,
            shots_on_before + 1,
            "45-degree diagonal D-pad shot must map inside goal_half_w ({:?}) as an on-target corner strike",
            goal_hw
        );
        assert!(
            sim.state().ball.vel.y < Fp::ZERO,
            "aiming -Y must steer shot toward the -Y post"
        );

        // 2. Neutral Forward Aim (`move_x: 127, move_y: 0`) vs Off-Center GK (`y = +1.15m`):
        //    Assisted finishing automatically biases away from the GK toward the open `-Y` side!
        sim.state.phase = MatchPhase::OpenPlay;
        sim.state.players[0][4].pos = Vec2::from_milli(half_len - 9_500, 0);
        sim.state.players[0][4].vel = Vec2::ZERO;
        sim.state.players[0][4].facing_bam = 0;
        sim.state.players[0][4].action = PlayerActionState::Normal;
        sim.state.players[1][0].pos = Vec2::from_milli(half_len - 600, 1_150);
        sim.state.ball.owner = Some((TeamSide::Home, 4));
        sim.state.ball.pos = Vec3::from_milli(half_len - 9_150, 0, 0);
        for _ in 0..6 {
            sim.tick(&[
                InputFrame {
                    move_x: 127,
                    aim_x: 127,
                    buttons: BTN_SHOOT,
                    ..InputFrame::IDLE
                },
                InputFrame::IDLE,
            ]);
        }
        sim.tick(&[
            InputFrame {
                move_x: 127,
                ..InputFrame::IDLE
            },
            InputFrame::IDLE,
        ]);
        assert!(
            sim.state().ball.vel.y < Fp::from_milli(-300),
            "neutral forward shot against +Y-shifted GK must bias into open -Y side (got vy={:?})",
            sim.state().ball.vel.y
        );

        // 3. Blocker-Avoiding Assisted Pass + Curl + Cushioned Teammate First Touch:
        sim.state.phase = MatchPhase::OpenPlay;
        sim.state.controlled_idx = [1, 2];
        sim.state.players[0][1].pos = Vec2::from_milli(-6_000, 0);
        sim.state.players[0][1].vel = Vec2::ZERO;
        sim.state.players[0][1].facing_bam = 0;
        sim.state.players[0][1].action = PlayerActionState::Normal;
        // Receiver #2 at (+4.0, +3.5), and an Away blocker #1 standing near the direct passing lane at (-1.0, +1.5)!
        sim.state.players[0][2].pos = Vec2::from_milli(4_000, 3_500);
        sim.state.players[0][2].vel = Vec2::ZERO;
        sim.state.players[1][1].pos = Vec2::from_milli(-1_000, 1_500);
        sim.state.players[1][1].vel = Vec2::ZERO;
        sim.state.ball.owner = Some((TeamSide::Home, 1));
        sim.state.ball.pos = Vec3::from_milli(-5_650, 0, 0);

        for _ in 0..6 {
            sim.tick(&[
                InputFrame {
                    move_x: 90,
                    move_y: 90,
                    aim_x: 90,
                    aim_y: 90,
                    buttons: BTN_PASS,
                    ..InputFrame::IDLE
                },
                InputFrame::IDLE,
            ]);
        }
        sim.tick(&[
            InputFrame {
                move_x: 90,
                move_y: 90,
                ..InputFrame::IDLE
            },
            InputFrame::IDLE,
        ]);
        assert!(
            sim.state().ball.spin_side.abs() > Fp::ZERO,
            "assisted pass bending around a lane blocker must apply non-zero side-spin curl"
        );
        let mut completed_to_2 = false;
        for _ in 0..55 {
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            if sim.state().ball.owner == Some((TeamSide::Home, 2)) {
                completed_to_2 = true;
                break;
            }
        }
        assert!(
            completed_to_2,
            "blocker-avoiding assisted pass must curve around defender and cushion cleanly onto receiver #2"
        );

        // 4. Assisted Homing Standing Tackle within `1.65m` while holding lateral stick:
        sim.state.phase = MatchPhase::OpenPlay;
        sim.state.controlled_idx = [2, 1];
        sim.state.players[0][2].pos = Vec2::from_milli(0, 0);
        sim.state.players[0][2].vel = Vec2::ZERO;
        sim.state.players[0][2].facing_bam = 0;
        sim.state.players[0][2].action = PlayerActionState::Normal;
        sim.state.ball.owner = Some((TeamSide::Home, 2));
        sim.state.ball.pos = Vec3::from_milli(320, 0, 0);

        // Away #1 is 1.25m away at `(1.57, -0.35)` holding lateral stick `(0, 90)` + `BTN_TACKLE`:
        sim.state.players[1][1].pos = Vec2::from_milli(1_570, -350);
        sim.state.players[1][1].vel = Vec2::ZERO;
        sim.state.players[1][1].facing_bam = 32_768;
        sim.state.players[1][1].action = PlayerActionState::Normal;
        sim.state.prev_buttons = [0, 0];

        sim.tick(&[
            InputFrame::IDLE,
            InputFrame {
                move_x: -20,
                move_y: 90,
                buttons: BTN_TACKLE,
                ..InputFrame::IDLE
            },
        ]);
        for _ in 0..8 {
            if sim.state().ball.owner == Some((TeamSide::Away, 1)) {
                break;
            }
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        }
        assert_eq!(
            sim.state().ball.owner,
            Some((TeamSide::Away, 1)),
            "assisted standing tackle must home onto nearby ball inside cone and win clean possession"
        );

        // 5. Swept High-Speed GK Save + Safe GK Distribution Avoiding Pressing Striker:
        sim.state.phase = MatchPhase::OpenPlay;
        sim.state.players[1][0].pos = Vec2::from_milli(half_len - 900, 0);
        sim.state.players[1][0].vel = Vec2::ZERO;
        sim.state.players[1][0].z = Fp::ZERO;
        sim.state.players[1][0].action = PlayerActionState::Normal;
        sim.set_last_touch(TeamSide::Home, 4);
        sim.state.ball.owner = None;
        // Place blistering `28 m/s` shot `220mm` in front of GK so in 1 tick (`466mm` step) it crosses GK plane!
        sim.state.ball.pos = Vec3::from_milli(half_len - 1_120, 180, 650);
        sim.state.ball.vel = Vec3::from_milli(28_000, 0, 100);
        let saves_before = sim.state().player_stats[1][0].saves;
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        assert!(
            sim.state().player_stats[1][0].saves > saves_before && sim.state().score[0] == 0,
            "continuous swept segment-to-GK-glove check must save a 28 m/s shot without tunneling"
        );

        // Safe GK Distribution: put Away #1 blocked by Home striker #4, while Away #2 is wide open on the flank!
        sim.state.players[1][0].pos = Vec2::from_milli(half_len - 1_200, 0);
        sim.state.players[1][1].pos = Vec2::from_milli(half_len - 8_000, 0);
        sim.state.players[0][4].pos = Vec2::from_milli(half_len - 5_500, 0); // Striker camping right in lane to #1!
        sim.state.players[1][2].pos = Vec2::from_milli(half_len - 9_000, 9_500); // Wide open on +Y wing!
        let (_btn, _chg, safe_dir) =
            crate::ai::choose_safe_gk_distribution(sim.state(), TeamSide::Away);
        assert!(
            safe_dir.y > Fp::from_milli(450),
            "safe GK distribution must steer toward wide-open flank teammate #2 (+Y) instead of blocked central lane (got {:?})",
            safe_dir
        );
    }

    #[test]
    fn fifa_control_settings_wire_sync_and_assistance_modes() {
        let mut snap = FixtureSnapshot::sample_five_a_side(7701);
        snap.rules.home_controller = SideController::Human;
        snap.rules.away_controller = SideController::Human;
        let mut sim = MatchSimulation::new(&snap).unwrap();

        // 1. ControlSettings 14-bit reserved wire sync round-trip:
        let custom_cfg = ControlSettings {
            pass_assist: AssistLevel::Manual,
            through_assist: AssistLevel::Semi,
            shot_assist: AssistLevel::Manual,
            cross_assist: AssistLevel::Assisted,
            defending_mode: DefendingMode::Legacy,
            auto_switch_move_assist: crate::AutoSwitchMoveAssist::High,
            analog_sprint: false,
            auto_switch_mode: AutoSwitchMode::AirAndLoose,
        };
        let encoded = custom_cfg.encode_reserved();
        assert_eq!(ControlSettings::decode_reserved(encoded), Some(custom_cfg));
        sim.tick(&[
            InputFrame {
                reserved: encoded,
                ..InputFrame::IDLE
            },
            InputFrame::IDLE,
        ]);
        assert_eq!(sim.state().control_settings[0], custom_cfg);
        assert_eq!(
            sim.state().control_settings[0].auto_switch_mode,
            AutoSwitchMode::AirAndLoose
        );

        // 2. Ground Pass: Manual (100% RawVector + manual power) vs Assisted (target snap + ballistic speed):
        let run_pass = |assist: AssistLevel, charge_ticks: usize| -> Vec2 {
            let mut s = MatchSimulation::new(&snap).unwrap();
            s.state.phase = MatchPhase::OpenPlay;
            s.state.controlled_idx = [1, 1];
            s.state.control_settings[0].pass_assist = assist;
            s.state.players[0][1].pos = Vec2::from_milli(-10_000, 0);
            s.state.players[0][1].vel = Vec2::ZERO;
            s.state.players[0][1].facing_bam = 0;
            // Place teammate #2 14m ahead and slightly off-axis (+3.2m Y), clear of opponents & other teammates:
            s.state.players[0][2].pos = Vec2::from_milli(4_000, 3_200);
            s.state.players[0][2].vel = Vec2::ZERO;
            for idx in 3..s.state.players[0].len() {
                s.state.players[0][idx].pos = Vec2::from_milli(-18_000, -10_000);
                s.state.players[0][idx].vel = Vec2::ZERO;
            }
            for opp in &mut s.state.players[1] {
                opp.pos = Vec2::from_milli(22_000, -14_000);
            }
            s.state.ball.owner = Some((TeamSide::Home, 1));
            s.state.ball.pos = Vec3::from_milli(-9_650, 0, 0);
            for _ in 0..charge_ticks {
                s.tick(&[
                    InputFrame {
                        move_x: 127,
                        move_y: 0,
                        aim_x: 127,
                        aim_y: 0,
                        buttons: BTN_PASS,
                        ..InputFrame::IDLE
                    },
                    InputFrame::IDLE,
                ]);
            }
            s.tick(&[
                InputFrame {
                    move_x: 127,
                    move_y: 0,
                    ..InputFrame::IDLE
                },
                InputFrame::IDLE,
            ]);
            Vec2::new(s.state().ball.vel.x, s.state().ball.vel.y)
        };

        let manual_short = run_pass(AssistLevel::Manual, 2);
        let assisted_short = run_pass(AssistLevel::Assisted, 2);
        let semi_short = run_pass(AssistLevel::Semi, 2);
        assert!(
            manual_short.y.abs() < Fp::from_milli(400),
            "Manual pass aiming straight +X must keep 100% raw vector (got {:?})",
            manual_short
        );
        assert!(
            assisted_short.y > Fp::from_milli(1_500),
            "Assisted pass must snap toward off-axis teammate #2 (+Y) (got {:?})",
            assisted_short
        );
        assert!(
            assisted_short.len() > manual_short.len() + Fp::from_milli(1_000),
            "Assisted pass must scale ground ballistics for 14m distance even on short tap (assisted={:?}, manual={:?})",
            assisted_short.len(),
            manual_short.len()
        );
        assert!(
            semi_short.y > manual_short.y + Fp::from_milli(400) && semi_short.y < assisted_short.y,
            "Semi pass must blend direction between Manual and Assisted (manual={:?}, semi={:?}, assisted={:?})",
            manual_short.y,
            semi_short.y,
            assisted_short.y
        );

        // 3. Shot Assistance: Manual allows shooting wide off-goal, Assisted snaps inside posts:
        let run_shot = |assist: AssistLevel| -> Vec2 {
            let mut s = MatchSimulation::new(&snap).unwrap();
            let half_len = s.state.format.pitch_length_mm / 2;
            s.state.phase = MatchPhase::OpenPlay;
            s.state.controlled_idx = [4, 0];
            s.state.control_settings[0].shot_assist = assist;
            s.state.players[0][4].pos = Vec2::from_milli(half_len - 10_000, 0);
            s.state.players[0][4].vel = Vec2::ZERO;
            s.state.players[0][4].facing_bam = 0;
            s.state.ball.owner = Some((TeamSide::Home, 4));
            s.state.ball.pos = Vec3::from_milli(half_len - 9_650, 0, 0);
            // Aim strongly diagonal (+X, +Y = ~35° wide of goal posts):
            for _ in 0..8 {
                s.tick(&[
                    InputFrame {
                        move_x: 100,
                        move_y: 80,
                        aim_x: 100,
                        aim_y: 80,
                        buttons: BTN_SHOOT,
                        ..InputFrame::IDLE
                    },
                    InputFrame::IDLE,
                ]);
            }
            s.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            Vec2::new(s.state().ball.vel.x, s.state().ball.vel.y)
        };
        let shot_manual = run_shot(AssistLevel::Manual);
        let shot_assisted = run_shot(AssistLevel::Assisted);
        assert!(
            shot_manual.y > shot_assisted.y + Fp::from_milli(3_000),
            "Manual shot must preserve wide diagonal aim while Assisted steers inside posts (manual={:?}, assisted={:?})",
            shot_manual,
            shot_assisted
        );
    }

    #[test]
    fn fifa12_tactical_vs_legacy_defending_teammate_contain_and_gk_rush() {
        let mut snap = FixtureSnapshot::sample_five_a_side(7702);
        snap.rules.home_controller = SideController::Human;
        snap.rules.away_controller = SideController::Human;

        let run_contain = |mode: DefendingMode| -> (bool, Fp) {
            let mut sim = MatchSimulation::new(&snap).unwrap();
            sim.state.phase = MatchPhase::OpenPlay;
            sim.state.controlled_idx = [2, 1];
            sim.state.control_settings[1].defending_mode = mode;
            sim.state.players[0][2].pos = Vec2::from_milli(0, 0);
            sim.state.players[0][2].vel = Vec2::ZERO;
            sim.state.players[0][2].facing_bam = 0;
            sim.state.players[1][1].pos = Vec2::from_milli(2_100, 0);
            sim.state.players[1][1].vel = Vec2::ZERO;
            sim.state.players[1][1].facing_bam = 32_768;
            // Move other defenders away so only Away #1 interacts
            for idx in 2..sim.state.players[1].len() {
                sim.state.players[1][idx].pos = Vec2::from_milli(18_000, 12_000);
            }
            sim.state.ball.owner = Some((TeamSide::Home, 2));
            sim.state.ball.pos = Vec3::from_milli(320, 0, 0);

            let mut tackled_or_won = false;
            for _ in 0..38 {
                sim.tick(&[
                    InputFrame::IDLE,
                    InputFrame {
                        buttons: BTN_CONTAIN,
                        ..InputFrame::IDLE
                    },
                ]);
                if matches!(
                    sim.state().players[1][1].action,
                    PlayerActionState::Tackling { .. }
                ) || sim.state().ball.owner == Some((TeamSide::Away, 1))
                {
                    tackled_or_won = true;
                }
            }
            let dist = (sim.state().players[1][1].pos - sim.state().players[0][2].pos).len();
            (tackled_or_won, dist)
        };

        let (tactical_tackled, tactical_dist) = run_contain(DefendingMode::Tactical);
        let (legacy_tackled, _legacy_dist) = run_contain(DefendingMode::Legacy);
        assert!(
            !tactical_tackled && tactical_dist > Fp::from_milli(950),
            "Tactical Contain must jockey/shadow at set buffer distance without auto-tackling (tackled={tactical_tackled}, dist={tactical_dist:?})"
        );
        assert!(
            legacy_tackled,
            "Legacy Contain must close down the ball carrier and automatically attempt a standing tackle"
        );

        // Teammate Contain (`RB / R1`) + Rush GK (`Y / Triangle` out of possession):
        let mut sim = MatchSimulation::new(&snap).unwrap();
        let half_len = sim.state.format.pitch_length_mm / 2;
        sim.state.phase = MatchPhase::OpenPlay;
        sim.state.controlled_idx = [2, 3];
        sim.state.players[0][2].pos = Vec2::from_milli(6_000, 0);
        sim.state.players[0][2].vel = Vec2::ZERO;
        sim.state.players[1][3].pos = Vec2::from_milli(12_000, 8_000); // User controls far defender #3
        sim.state.players[1][1].pos = Vec2::from_milli(10_500, 500); // Nearest AI teammate #1
        sim.state.players[1][0].pos = Vec2::from_milli(half_len - 1_200, 0);
        sim.state.ball.owner = Some((TeamSide::Home, 2));
        sim.state.ball.pos = Vec3::from_milli(6_320, 0, 0);
        let gk_x_before = sim.state().players[1][0].pos.x;
        let mate_dist_before = (sim.state().players[1][1].pos - sim.state().players[0][2].pos).len();

        for _ in 0..24 {
            sim.tick(&[
                InputFrame::IDLE,
                InputFrame {
                    buttons: BTN_TEAMMATE_CONTAIN | BTN_GK_RUSH,
                    ..InputFrame::IDLE
                },
            ]);
        }
        assert_eq!(
            sim.state().teammate_contain_idx[1],
            Some(1),
            "holding BTN_TEAMMATE_CONTAIN must assign nearest AI teammate #1 to second-man press"
        );
        let mate_dist_after = (sim.state().players[1][1].pos - sim.state().players[0][2].pos).len();
        assert!(
            mate_dist_after < mate_dist_before - Fp::from_milli(600),
            "second-man press teammate must close down carrier (before={mate_dist_before:?}, after={mate_dist_after:?})"
        );
        assert!(
            sim.state().players[1][0].pos.x < gk_x_before - Fp::from_milli(1_000),
            "holding BTN_GK_RUSH must rush goalkeeper off the line toward the ball carrier"
        );
    }

    #[test]
    fn analog_sprint_right_stick_switch_knock_on_and_move_assist() {
        let mut snap = FixtureSnapshot::sample_five_a_side(7703);
        snap.rules.home_controller = SideController::Human;
        snap.rules.away_controller = SideController::Human;

        // 1. Analog Sprint ON vs OFF speed modulation:
        let measure_sprint_speed = |analog_enabled: bool, raw_trigger: u8| -> Fp {
            let mut s = MatchSimulation::new(&snap).unwrap();
            s.state.phase = MatchPhase::OpenPlay;
            s.state.controlled_idx = [1, 1];
            s.state.control_settings[0].analog_sprint = analog_enabled;
            s.state.players[0][1].pos = Vec2::from_milli(-14_000, 0);
            s.state.players[0][1].vel = Vec2::ZERO;
            s.state.players[0][1].facing_bam = 0;
            s.state.ball.owner = None;
            s.state.ball.pos = Vec3::from_milli(20_000, 10_000, 0);
            let res = InputFrame::encode_gameplay_reserved(AutoSwitchMode::Manual, raw_trigger);
            for _ in 0..45 {
                s.tick(&[
                    InputFrame {
                        move_x: 127,
                        buttons: BTN_SPRINT,
                        reserved: res,
                        ..InputFrame::IDLE
                    },
                    InputFrame::IDLE,
                ]);
            }
            s.state().players[0][1].vel.len()
        };
        let analog_quarter = measure_sprint_speed(true, 32);
        let analog_full = measure_sprint_speed(true, 127);
        let digital_quarter = measure_sprint_speed(false, 32);
        assert!(
            analog_full > analog_quarter + Fp::from_milli(650),
            "Analog Sprint ON must scale speed smoothly with trigger depth (quarter={analog_quarter:?}, full={analog_full:?})"
        );
        assert!(
            (digital_quarter - analog_full).abs() < Fp::from_milli(120),
            "Analog Sprint OFF must treat any trigger press past deadzone as full sprint (digital={digital_quarter:?}, full={analog_full:?})"
        );

        // 2. Right Stick Directional Player Switch (Defending):
        let mut sim = MatchSimulation::new(&snap).unwrap();
        sim.state.phase = MatchPhase::OpenPlay;
        sim.state.controlled_idx = [1, 2];
        sim.state.players[0][1].pos = Vec2::from_milli(0, 0);
        sim.state.players[0][2].pos = Vec2::from_milli(0, 8_000); // Straight +Y (South/Down)
        sim.state.players[0][3].pos = Vec2::from_milli(0, -8_000); // Straight -Y (North/Up)
        sim.state.players[0][4].pos = Vec2::from_milli(12_000, 0);
        sim.state.ball.owner = Some((TeamSide::Away, 2));
        sim.state.players[1][2].pos = Vec2::from_milli(5_000, 0);
        sim.state.ball.pos = Vec3::from_milli(5_000, 0, 0);
        sim.tick(&[
            InputFrame {
                aim_x: 0,
                aim_y: -120, // Flick Right Stick North (-Y) -> should pick #3!
                ..InputFrame::IDLE
            },
            InputFrame::IDLE,
        ]);
        assert_eq!(
            sim.state().controlled_idx[0],
            3,
            "Right Stick directional switch toward -Y must select teammate #3"
        );

        // 3. Auto-Switch Move Assistance (High vs None) preserves momentum briefly after switch:
        let measure_post_switch_drift = |assist: crate::AutoSwitchMoveAssist| -> Fp {
            let mut s = MatchSimulation::new(&snap).unwrap();
            s.state.phase = MatchPhase::OpenPlay;
            s.state.controlled_idx = [1, 2];
            s.state.control_settings[0].auto_switch_move_assist = assist;
            s.state.players[0][1].pos = Vec2::from_milli(0, 0);
            s.state.players[0][2].pos = Vec2::from_milli(0, 8_000);
            s.state.players[0][2].vel = Vec2::from_milli(5_500, 0); // Moving +X when switched onto!
            s.state.ball.owner = Some((TeamSide::Away, 2));
            s.state.players[1][2].pos = Vec2::from_milli(6_000, 0);
            s.state.ball.pos = Vec3::from_milli(6_000, 0, 0);
            s.tick(&[
                InputFrame {
                    aim_y: 120, // Switch onto #2 via Right Stick
                    ..InputFrame::IDLE
                },
                InputFrame::IDLE,
            ]);
            assert_eq!(s.state().controlled_idx[0], 2);
            let x_after_switch = s.state().players[0][2].pos.x;
            for _ in 0..18 {
                s.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            }
            s.state().players[0][2].pos.x - x_after_switch
        };
        let drift_none = measure_post_switch_drift(crate::AutoSwitchMoveAssist::None);
        let drift_high = measure_post_switch_drift(crate::AutoSwitchMoveAssist::High);
        assert!(
            drift_high > drift_none + Fp::from_milli(500),
            "Auto-Switch Move Assistance High must maintain previous run direction longer than None (high={drift_high:?}, none={drift_none:?})"
        );

        // 4. Right Stick Sprint Knock-On (Attacking with ball + BTN_SPRINT + Right Stick):
        let mut ko_sim = MatchSimulation::new(&snap).unwrap();
        ko_sim.state.phase = MatchPhase::OpenPlay;
        ko_sim.state.controlled_idx = [1, 1];
        ko_sim.state.players[0][1].pos = Vec2::from_milli(-5_000, 0);
        ko_sim.state.players[0][1].vel = Vec2::from_milli(5_000, 0);
        ko_sim.state.players[0][1].facing_bam = 0;
        ko_sim.state.ball.owner = Some((TeamSide::Home, 1));
        ko_sim.state.ball.pos = Vec3::from_milli(-4_650, 0, 0);
        ko_sim.tick(&[
            InputFrame {
                move_x: 127,
                aim_x: 120,
                buttons: BTN_SPRINT,
                ..InputFrame::IDLE
            },
            InputFrame::IDLE,
        ]);
        assert!(
            ko_sim.state().ball.dribble_touch_cd >= 10 && ko_sim.state().ball.vel.x > Fp::from_milli(7_500),
            "RT + Right Stick flick while carrying must knock the ball ahead into sprint stride"
        );
    }

    #[test]
    fn pre_contact_buffered_power_bar_and_forehead_jump_physics() {
        let mut snap = FixtureSnapshot::sample_five_a_side(7704);
        snap.rules.home_controller = SideController::Human;
        snap.rules.away_controller = SideController::Human;

        // 1. Pre-contact buffered power bar charges live before touch and drives first-time kick speed:
        let run_buffered_first_time = |hold_ticks: usize| -> Fp {
            let mut s = MatchSimulation::new(&snap).unwrap();
            s.state.phase = MatchPhase::OpenPlay;
            s.state.controlled_idx = [1, 1];
            s.state.control_settings[0].pass_assist = AssistLevel::Manual;
            s.state.players[0][1].pos = Vec2::from_milli(0, 0);
            s.state.players[0][1].vel = Vec2::ZERO;
            s.state.players[0][1].facing_bam = 0;
            for idx in 2..s.state.players[0].len() {
                s.state.players[0][idx].pos = Vec2::from_milli(-20_000, -10_000);
                s.state.players[0][idx].vel = Vec2::ZERO;
            }
            for opp in &mut s.state.players[1] {
                opp.pos = Vec2::from_milli(22_000, -14_000);
            }
            // Loose ball rolling toward stationary #1 from 1.75m away (~11 ticks to arrive inside 250ms window):
            s.state.ball.owner = None;
            s.state.ball.pos = Vec3::from_milli(-1_750, 0, 0);
            s.state.ball.vel = Vec3::from_milli(9_500, 0, 0);
            s.state.ball.last_touch_team = Some(TeamSide::Home);
            s.state.ball.last_touch_player = Some((TeamSide::Home, 2));

            let mut kicked_speed = Fp::ZERO;
            for t in 0..32 {
                let btns = if t < hold_ticks { BTN_PASS } else { 0 };
                s.tick(&[
                    InputFrame {
                        move_x: 0,
                        aim_x: 127,
                        buttons: btns,
                        ..InputFrame::IDLE
                    },
                    InputFrame::IDLE,
                ]);
                if s.state().ball.last_touch_player == Some((TeamSide::Home, 1))
                    && s.state().ball.owner.is_none()
                {
                    kicked_speed = Vec2::new(s.state().ball.vel.x, s.state().ball.vel.y).len();
                    break;
                }
            }
            kicked_speed
        };
        let buf_tap = run_buffered_first_time(2);
        let buf_heavy = run_buffered_first_time(18);
        assert!(
            buf_heavy > buf_tap + Fp::from_milli(2_500),
            "longer pre-contact charge hold in input buffer must produce faster first-time pass (heavy={buf_heavy:?}, tap={buf_tap:?})"
        );

        // 2. Refined Jump Physics: NO chest-height jump (1.20m) and NO jumping when ball is 2.1m away moving away!
        let mut j_sim = MatchSimulation::new(&snap).unwrap();
        j_sim.state.phase = MatchPhase::OpenPlay;
        j_sim.state.controlled_idx = [1, 1];
        j_sim.state.players[0][1].pos = Vec2::from_milli(0, 0);
        j_sim.state.players[0][1].vel = Vec2::ZERO;
        j_sim.state.ball.owner = None;
        j_sim.state.ball.pos = Vec3::from_milli(400, 0, 1_200); // Chest height (1.20m)
        j_sim.state.ball.vel = Vec3::from_milli(-1_000, 0, 0);
        j_sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        assert_eq!(
            j_sim.state().players[0][1].vz,
            Fp::ZERO,
            "outfielder must NOT jump for a 1.20m chest-height ball"
        );

        // Ball at 1.95m height, 2.1m away moving AWAY -> must NOT jump:
        j_sim.state.players[0][1].z = Fp::ZERO;
        j_sim.state.players[0][1].vz = Fp::ZERO;
        j_sim.state.ball.pos = Vec3::from_milli(2_100, 0, 1_950);
        j_sim.state.ball.vel = Vec3::from_milli(6_000, 0, 0);
        j_sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        assert_eq!(
            j_sim.state().players[0][1].vz,
            Fp::ZERO,
            "outfielder must NOT jump for a distant aerial ball flying away"
        );

        // Incoming aerial header at 1.85m vs 2.35m -> jump vz must scale to forehead height!
        let measure_jump_vz = |ball_z_mm: i64| -> Fp {
            let mut s = MatchSimulation::new(&snap).unwrap();
            s.state.phase = MatchPhase::OpenPlay;
            s.state.controlled_idx = [1, 1];
            s.state.players[0][1].pos = Vec2::from_milli(0, 0);
            s.state.players[0][1].vel = Vec2::ZERO;
            s.state.ball.owner = None;
            s.state.ball.pos = Vec3::from_milli(550, 0, ball_z_mm);
            s.state.ball.vel = Vec3::from_milli(-3_000, 0, 0);
            s.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            s.state().players[0][1].vz
        };
        let vz_low_header = measure_jump_vz(1_850);
        let vz_high_header = measure_jump_vz(2_350);
        assert!(
            vz_low_header > Fp::from_milli(1_000) && vz_high_header > vz_low_header + Fp::from_milli(500),
            "aerial header jump impulse must scale proportionally with forehead clearance (low={vz_low_header:?}, high={vz_high_header:?})"
        );
    }

    #[test]
    fn audit_edge_cases_rstick_while_containing_clearance_tackle_and_skill_edge() {
        let mut snap = FixtureSnapshot::sample_five_a_side(7705);
        snap.rules.home_controller = SideController::Human;
        snap.rules.away_controller = SideController::Human;

        // 1. Right-Stick directional switch MUST work even while simultaneously holding Contain (`BTN_CONTAIN | BTN_PASS`):
        let mut sim = MatchSimulation::new(&snap).unwrap();
        sim.state.phase = MatchPhase::OpenPlay;
        sim.state.controlled_idx = [1, 2];
        sim.state.players[0][1].pos = Vec2::from_milli(0, 0);
        sim.state.players[0][2].pos = Vec2::from_milli(0, 8_000);
        sim.state.players[0][3].pos = Vec2::from_milli(0, -8_000);
        sim.state.ball.owner = Some((TeamSide::Away, 2));
        sim.state.players[1][2].pos = Vec2::from_milli(4_000, 0);
        sim.state.ball.pos = Vec3::from_milli(4_000, 0, 0);
        // Tick 0: Holding Contain (`BTN_CONTAIN | BTN_PASS`), Left Stick pushing -X, Right Stick flicking +Y toward #2!
        sim.tick(&[
            InputFrame {
                move_x: -120,
                move_y: 0,
                aim_x: 0,
                aim_y: 120,
                buttons: BTN_CONTAIN | BTN_PASS,
                ..InputFrame::IDLE
            },
            InputFrame::IDLE,
        ]);
        assert_eq!(
            sim.state().controlled_idx[0],
            2,
            "Right Stick directional switch must work even while holding Contain (BTN_CONTAIN | BTN_PASS)"
        );

        // 2. LB/L1 (`BTN_SWITCH`) switches to Auto/Nearest to ball even while Left Stick is pushed away:
        let mut lb_sim = MatchSimulation::new(&snap).unwrap();
        lb_sim.state.phase = MatchPhase::OpenPlay;
        lb_sim.state.controlled_idx = [1, 2];
        lb_sim.state.players[0][1].pos = Vec2::from_milli(-10_000, 0);
        lb_sim.state.players[0][2].pos = Vec2::from_milli(-10_000, 10_000); // along +Y stick, far from ball
        lb_sim.state.players[0][3].pos = Vec2::from_milli(3_000, 0); // nearest to ball at (4.5m, 0)
        lb_sim.state.ball.owner = Some((TeamSide::Away, 2));
        lb_sim.state.players[1][2].pos = Vec2::from_milli(4_500, 0);
        lb_sim.state.ball.pos = Vec3::from_milli(4_500, 0, 0);
        lb_sim.tick(&[
            InputFrame {
                move_x: 0,
                move_y: 127, // Left stick aimed toward #2, NOT #3!
                buttons: BTN_SWITCH,
                ..InputFrame::IDLE
            },
            InputFrame::IDLE,
        ]);
        assert_eq!(
            lb_sim.state().controlled_idx[0],
            3,
            "LB/L1 (BTN_SWITCH) must pick Auto/Nearest defender to the ball, never hijacked by Left Stick"
        );

        // 3. Two-Button preset combo (`BTN_SWITCH | BTN_CONTAIN | BTN_PASS` on `south`) switches defender AND contains:
        let mut two_sim = MatchSimulation::new(&snap).unwrap();
        two_sim.state.phase = MatchPhase::OpenPlay;
        two_sim.state.controlled_idx = [1, 2];
        two_sim.state.players[0][1].pos = Vec2::from_milli(-12_000, 0);
        two_sim.state.players[0][3].pos = Vec2::from_milli(2_000, 0);
        two_sim.state.ball.owner = Some((TeamSide::Away, 2));
        two_sim.state.players[1][2].pos = Vec2::from_milli(5_500, 0);
        two_sim.state.ball.pos = Vec3::from_milli(5_500, 0, 0);
        two_sim.tick(&[
            InputFrame {
                buttons: BTN_SWITCH | BTN_CONTAIN | BTN_PASS,
                ..InputFrame::IDLE
            },
            InputFrame::IDLE,
        ]);
        assert_eq!(
            two_sim.state().controlled_idx[0],
            3,
            "Two-Button preset south press (BTN_SWITCH | BTN_CONTAIN | BTN_PASS) must switch to nearest defender"
        );
        assert!(
            two_sim.state().players[0][3].vel.x > Fp::from_milli(400), // one tick from rest at the one-body acceleration (14.4 + 0.095 x acc m/s^2, x 1.25 explosive start; the former 5v5 retune gave 0.52 m/s)
            "Two-Button preset south press must also engage Contain closing movement on the newly switched defender"
        );

        // 4. Defensive Box Clearance on B/Circle (`BTN_SHOOT`) & X/Square (`BTN_LOB`): clears high & upfield with 0 shots!
        for clear_btn in [BTN_SHOOT, BTN_LOB] {
            let mut clr = MatchSimulation::new(&snap).unwrap();
            let c_half_len = clr.state.format.half_length().to_milli();
            clr.state.phase = MatchPhase::OpenPlay;
            clr.state.controlled_idx = [1, 1];
            clr.state.players[0][1].pos = Vec2::from_milli(-(c_half_len - 5_500), 1_500); // Deep inside own penalty box
            clr.state.players[0][1].vel = Vec2::ZERO;
            clr.state.players[0][1].facing_bam = 0;
            clr.state.ball.owner = Some((TeamSide::Home, 1));
            clr.state.ball.pos = Vec3::from_milli(-(c_half_len - 5_900), 1_500, 0);
            // Charge for 6 ticks then release (using Left Stick only, pure Right Stick = 0!)
            for _ in 0..6 {
                clr.tick(&[
                    InputFrame {
                        move_x: 120,
                        move_y: 40,
                        buttons: clear_btn,
                        ..InputFrame::IDLE
                    },
                    InputFrame::IDLE,
                ]);
            }
            clr.tick(&[
                InputFrame {
                    move_x: 120,
                    move_y: 40,
                    ..InputFrame::IDLE
                },
                InputFrame::IDLE,
            ]);
            assert_eq!(
                clr.state().player_stats[0][1].shots,
                0,
                "defensive box clearance (btn={clear_btn:#x}) must NOT count as a shot on goal"
            );
            assert!(
                clr.state().ball.vel.x > Fp::from_milli(14_000)
                    && clr.state().ball.vel.z > Fp::from_milli(4_200),
                "defensive box clearance (btn={clear_btn:#x}) must hoist the ball high and upfield (vel={:?})",
                clr.state().ball.vel
            );
            assert!(
                clr.state()
                    .recorded_events
                    .iter()
                    .any(|e| e.detail.contains("clears the danger")),
                "defensive box clearance must emit a clearance commentary event"
            );
        }

        // 5. Ground 50-50 loose ball in defensive half: B/Circle (`BTN_SHOOT | BTN_TACKLE`) triggers Standing Tackle, NOT shot buffer!
        let mut tkl = MatchSimulation::new(&snap).unwrap();
        tkl.state.phase = MatchPhase::OpenPlay;
        tkl.state.controlled_idx = [1, 2];
        tkl.state.players[0][1].pos = Vec2::from_milli(-8_000, 0); // Own defensive half
        tkl.state.players[0][1].vel = Vec2::ZERO;
        tkl.state.ball.owner = None;
        tkl.state.ball.pos = Vec3::from_milli(-6_400, 0, 110); // Ground loose ball, opponent last touched
        tkl.state.ball.vel = Vec3::from_milli(-2_000, 0, 0);
        tkl.state.ball.last_touch_team = Some(TeamSide::Away);
        tkl.tick(&[
            InputFrame {
                move_x: 127,
                buttons: BTN_SHOOT | BTN_TACKLE,
                ..InputFrame::IDLE
            },
            InputFrame::IDLE,
        ]);
        assert!(
            matches!(
                tkl.state().players[0][1].action,
                PlayerActionState::Tackling { .. }
            ),
            "B/Circle on defensive-half ground loose ball must trigger Standing Tackle, got {:?}",
            tkl.state().players[0][1].action
        );
        assert!(
            tkl.state().input_buffer[0].is_none(),
            "defensive-half ground loose ball tackle must NOT be swallowed into an attacking shot buffer"
        );

        // 6. Holding Right Stick continuously while carrying must execute ONE Skill Move (not loop forever after 14 ticks):
        let mut sk = MatchSimulation::new(&snap).unwrap();
        sk.state.phase = MatchPhase::OpenPlay;
        sk.state.controlled_idx = [1, 1];
        sk.state.players[0][1].pos = Vec2::from_milli(-5_000, 0);
        sk.state.players[0][1].vel = Vec2::from_milli(3_000, 0);
        sk.state.players[0][1].facing_bam = 0;
        for opp in &mut sk.state.players[1] {
            opp.pos = Vec2::from_milli(20_000, -14_000);
        }
        sk.state.ball.owner = Some((TeamSide::Home, 1));
        sk.state.ball.pos = Vec3::from_milli(-4_650, 0, 0);
        let hold_rstick = InputFrame {
            move_x: 100,
            aim_y: 120, // Held Right Stick lateral flick
            ..InputFrame::IDLE
        };
        sk.tick(&[hold_rstick, InputFrame::IDLE]);
        assert!(
            matches!(
                sk.state().players[0][1].action,
                PlayerActionState::SkillMove { .. }
            ),
            "initial Right Stick flick while carrying must trigger a Skill Move"
        );
        for _ in 0..16 {
            sk.tick(&[hold_rstick, InputFrame::IDLE]);
        }
        assert!(
            matches!(sk.state().players[0][1].action, PlayerActionState::Normal),
            "continuously holding Right Stick past 14 ticks must NOT re-trigger/loop another Skill Move, got {:?}",
            sk.state().players[0][1].action
        );
    }

    #[test]
    fn codex_review_dual_map_isolation_and_pass_buffer_no_contain() {
        let mut snap = FixtureSnapshot::sample_five_a_side(7706);
        snap.rules.home_controller = SideController::Human;
        snap.rules.away_controller = SideController::Human;

        // 1. Codex P2 #1: Holding A/Cross (`BTN_PASS | BTN_CONTAIN`) to buffer a teammate's incoming pass
        //    MUST NOT activate defensive Containment or pull the receiver goal-side (-X)!
        let mut sim = MatchSimulation::new(&snap).unwrap();
        sim.state.phase = MatchPhase::OpenPlay;
        sim.state.controlled_idx = [1, 1];
        sim.state.players[0][1].pos = Vec2::from_milli(0, 0);
        sim.state.players[0][1].vel = Vec2::ZERO;
        sim.state.ball.owner = None;
        // Ball passed by Home teammate #2 rolling across in front of #1 (`own_team_receiving = true`)
        sim.state.ball.pos = Vec3::from_milli(3_500, 0, 0);
        sim.state.ball.vel = Vec3::from_milli(-4_000, 0, 0);
        sim.state.ball.last_touch_team = Some(TeamSide::Home);
        sim.state.ball.last_touch_player = Some((TeamSide::Home, 2));
        for _ in 0..5 {
            sim.tick(&[
                InputFrame {
                    move_x: 127, // Receiver running forward +X toward incoming pass!
                    buttons: BTN_PASS | BTN_CONTAIN,
                    reserved: InputFrame::encode_gameplay_reserved(AutoSwitchMode::AssistedBall, 0),
                    ..InputFrame::IDLE
                },
                InputFrame::IDLE,
            ]);
        }
        assert!(
            sim.state().players[0][1].vel.x > Fp::from_milli(2_000), // five ticks from rest at the one-body acceleration (the former 5v5 retune reached 2.6 m/s)
            "receiver buffering teammate pass with BTN_PASS|BTN_CONTAIN must run forward +X, NOT be pulled back by defensive contain (vel={:?})",
            sim.state().players[0][1].vel
        );

        // 2. Codex P2 #3: Under dual-map controls (`0x4000` / `0x0800`), remapping defensive Jockey to East
        //    (`BTN_SHOOT | BTN_JOCKEY`) must NOT trigger Finesse Shot and `BTN_JOCKEY` while carrying must NOT trigger Pace Control!
        let mut dm = MatchSimulation::new(&snap).unwrap();
        dm.state.phase = MatchPhase::OpenPlay;
        dm.state.controlled_idx = [1, 1];
        dm.state.players[0][1].pos = Vec2::from_milli(14_000, 2_000);
        dm.state.players[0][1].vel = Vec2::ZERO;
        dm.state.players[0][1].facing_bam = 0;
        dm.state.ball.owner = Some((TeamSide::Home, 1));
        dm.state.ball.pos = Vec3::from_milli(14_400, 2_000, 0);
        // Sync ControlSettings (enables dual_map_controls[0] = true)
        let settings_res = InputFrame::encode_settings(ControlSettings::default());
        dm.tick(&[
            InputFrame {
                move_x: 127,
                buttons: BTN_JOCKEY, // Remapped defensive Jockey held while running with ball
                reserved: settings_res,
                ..InputFrame::IDLE
            },
            InputFrame::IDLE,
        ]);
        // Compare carrier running speed with `BTN_JOCKEY` vs `BTN_PACE_CONTROL` under dual-map:
        let measure_dual_map_carry_speed = |extra_btn: u16| -> Fp {
            let mut s = MatchSimulation::new(&snap).unwrap();
            s.state.phase = MatchPhase::OpenPlay;
            s.state.controlled_idx = [1, 1];
            s.state.dual_map_controls[0] = true;
            s.state.players[0][1].pos = Vec2::from_milli(0, 0);
            s.state.players[0][1].vel = Vec2::ZERO;
            s.state.players[0][1].facing_bam = 0;
            for opp in &mut s.state.players[1] {
                opp.pos = Vec2::from_milli(24_000, -14_000);
            }
            s.state.ball.owner = Some((TeamSide::Home, 1));
            s.state.ball.pos = Vec3::from_milli(400, 0, 0);
            for _ in 0..24 {
                s.tick(&[
                    InputFrame {
                        move_x: 127,
                        buttons: extra_btn,
                        reserved: InputFrame::encode_gameplay_reserved(AutoSwitchMode::AssistedBall, 0),
                        ..InputFrame::IDLE
                    },
                    InputFrame::IDLE,
                ]);
            }
            s.state().players[0][1].vel.len()
        };
        let spd_def_jockey = measure_dual_map_carry_speed(BTN_JOCKEY);
        let spd_pace_ctrl = measure_dual_map_carry_speed(BTN_PACE_CONTROL);
        assert!(
            spd_def_jockey > spd_pace_ctrl + Fp::from_milli(800),
            "under dual-map controls, defensive BTN_JOCKEY must NOT slow carrier like attacking BTN_PACE_CONTROL (jockey={spd_def_jockey:?}, pace={spd_pace_ctrl:?})"
        );

        // Now shoot with `BTN_SHOOT | BTN_JOCKEY` (without `BTN_FINESSE`) under dual-map -> MUST NOT curl as Finesse!
        for _ in 0..10 {
            dm.tick(&[
                InputFrame {
                    move_x: 127,
                    buttons: BTN_SHOOT | BTN_JOCKEY,
                    reserved: InputFrame::encode_gameplay_reserved(AutoSwitchMode::AssistedBall, 0),
                    ..InputFrame::IDLE
                },
                InputFrame::IDLE,
            ]);
        }
        dm.tick(&[
            InputFrame {
                move_x: 127,
                reserved: InputFrame::encode_gameplay_reserved(AutoSwitchMode::AssistedBall, 0),
                ..InputFrame::IDLE
            },
            InputFrame::IDLE,
        ]);
        assert!(
            dm.state().ball.spin_side.abs() < Fp::from_milli(2_500),
            "dual-map shot with remapped defensive BTN_JOCKEY must NOT turn into a Finesse Curler (spin_side={:?})",
            dm.state().ball.spin_side
        );
        assert!(
            !dm.state()
                .recorded_events
                .iter()
                .any(|e| e.detail.contains("curls")),
            "dual-map shot without BTN_FINESSE must not report a finesse curl"
        );
    }

    #[test]
    fn world_class_cpu_vs_cpu_never_locks_in_midfield_duel_loop() {
        let mut snap = FixtureSnapshot::sample_five_a_side(2);
        snap.rules.half_duration_ticks = 3_600;
        snap.rules.home_controller = SideController::Cpu(crate::CpuDifficulty::WorldClass);
        snap.rules.away_controller = SideController::Cpu(crate::CpuDifficulty::WorldClass);

        let mut sim = MatchSimulation::new(&snap).unwrap();
        // Verify spectator Manual/MoveAssist ControlSettings on external_inputs NEVER overwrite CPU sides
        let manual_spec = InputFrame {
            reserved: InputFrame::encode_settings(ControlSettings {
                pass_assist: AssistLevel::Manual,
                through_assist: AssistLevel::Manual,
                shot_assist: AssistLevel::Manual,
                cross_assist: AssistLevel::Manual,
                defending_mode: DefendingMode::Legacy,
                auto_switch_mode: AutoSwitchMode::Manual,
                auto_switch_move_assist: crate::AutoSwitchMoveAssist::High,
                analog_sprint: false,
            }),
            ..InputFrame::IDLE
        };
        sim.tick(&[manual_spec, manual_spec]);
        assert_eq!(sim.state().control_settings[0].pass_assist, AssistLevel::Assisted);
        assert_eq!(sim.state().control_settings[1].pass_assist, AssistLevel::Assisted);
        assert!(!sim.state().dual_map_controls[0] && !sim.state().dual_map_controls[1]);

        let mut anchor_tick = 1_u32;
        let mut anchor_pos = sim.state().ball.pos.xy();
        let mut flips_in_zone = 0_u32;
        let mut prev_owner: Option<TeamSide> = None;
        let mut max_stall_ticks = 0_u32;
        let mut max_zone_flips = 0_u32;

        for _ in 1..3_800 {
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            let st = sim.state();
            if matches!(st.phase, MatchPhase::FullTime) {
                break;
            }
            if !matches!(st.phase, MatchPhase::OpenPlay) || st.ball.gk_hold_ticks > 0 {
                anchor_tick = st.tick;
                anchor_pos = st.ball.pos.xy();
                flips_in_zone = 0;
                prev_owner = st.ball.owner.map(|(s, _)| s);
                continue;
            }
            if let Some((cur_side, _)) = st.ball.owner {
                if let Some(prev_side) = prev_owner {
                    if prev_side != cur_side {
                        flips_in_zone += 1;
                    }
                }
                prev_owner = Some(cur_side);
            }
            if st.ball.pos.xy().dist(anchor_pos) > Fp::from_milli(3_200) {
                anchor_tick = st.tick;
                anchor_pos = st.ball.pos.xy();
                flips_in_zone = 0;
            } else {
                max_stall_ticks = max_stall_ticks.max(st.tick.saturating_sub(anchor_tick));
                max_zone_flips = max_zone_flips.max(flips_in_zone);
            }
        }

        assert!(
            max_stall_ticks <= 165 && max_zone_flips <= 5,
            "World Class CPU vs CPU must never lock into a repetitive duel loop (max_stall_ticks={max_stall_ticks}, max_zone_flips={max_zone_flips})"
        );
    }

    #[test]
    fn two_button_pass_buffer_preserves_receiver_and_through_buffer_suppresses_gk_rush() {
        let mut snap = FixtureSnapshot::sample_five_a_side(7709);
        snap.rules.home_controller = SideController::Human;
        snap.rules.away_controller = SideController::Human;

        // 1. Codex P2 (`IMG_0478`): Two-Button preset `South` (`BTN_PASS | BTN_CONTAIN | BTN_SWITCH`)
        //    pressed while receiving a teammate's pass MUST buffer `BTN_PASS` on receiver #3 and NEVER
        //    switch movement control away to #4 or engage `manual_switch_lock`!
        let mut sim = MatchSimulation::new(&snap).unwrap();
        sim.state.phase = MatchPhase::OpenPlay;
        sim.state.controlled_idx = [3, 2];
        sim.state.dual_map_controls = [true, true];
        sim.state.players[0][3].pos = Vec2::from_milli(2_000, 0);
        sim.state.players[0][3].vel = Vec2::ZERO;
        // Put #4 closer/goal-side so `best_switch_target(Home)` would pick #4 if defensive switch ran
        sim.state.players[0][4].pos = Vec2::from_milli(1_200, 400);
        sim.state.players[0][1].pos = Vec2::from_milli(-14_000, -5_000);
        sim.state.players[0][2].pos = Vec2::from_milli(-14_000, 5_000);
        sim.state.ball.owner = None;
        sim.state.ball.pos = Vec3::from_milli(4_200, 0, 0);
        sim.state.ball.vel = Vec3::from_milli(-6_500, 0, 0);
        sim.state.ball.last_touch_team = Some(TeamSide::Home);
        sim.state.ball.last_touch_player = Some((TeamSide::Home, 2));
        sim.state.ball.pass_in_flight = Some(PassInFlight {
            team: TeamSide::Home,
            passer_idx: 2,
            passer_id: "h2".to_string(),
            passer_name: "Home 2".to_string(),
            intended_receiver_idx: 3,
            target_pos: Vec2::from_milli(2_000, 0),
            launched_tick: 0,
            receiver_was_offside: false,
        });
        assert_eq!(sim.best_switch_target(TeamSide::Home), Some(4));

        sim.tick(&[
            InputFrame {
                move_x: 127,
                buttons: BTN_PASS | BTN_CONTAIN | BTN_SWITCH,
                reserved: InputFrame::encode_gameplay_reserved(AutoSwitchMode::AssistedBall, 0),
                ..InputFrame::IDLE
            },
            InputFrame::IDLE,
        ]);
        assert_eq!(
            sim.state().controlled_idx[0],
            3,
            "Two-Button South pass buffer during teammate pass must preserve receiver #3"
        );
        assert_eq!(
            sim.state().manual_switch_lock[0],
            0,
            "Two-Button South pass buffer must not lock defensive manual_switch_lock"
        );
        assert_eq!(
            sim.state().input_buffer[0].map(|b| b.button),
            Some(BTN_PASS),
            "Two-Button South must buffer BTN_PASS on receiver #3"
        );

        // Also verify RB/R1 (`BTN_FINESSE | BTN_TEAMMATE_CONTAIN`) & LB/L1 (`BTN_CALL_RUN | BTN_SWITCH`)
        // during own pass in flight stay strictly in Attacking context (no teammate_contain, no switch)!
        sim.tick(&[
            InputFrame {
                move_x: 127,
                buttons: BTN_PASS | BTN_FINESSE | BTN_TEAMMATE_CONTAIN | BTN_CALL_RUN | BTN_SWITCH,
                reserved: InputFrame::encode_gameplay_reserved(AutoSwitchMode::AssistedBall, 0),
                ..InputFrame::IDLE
            },
            InputFrame::IDLE,
        ]);
        assert_eq!(sim.state().controlled_idx[0], 3);
        assert_eq!(sim.state().teammate_contain_idx[0], None);
        assert_eq!(sim.state().input_buffer[0].map(|b| b.finesse), Some(true));
        assert!(
            sim.state().players[0][1..].iter().all(|p| p.run_boost_ticks == 0),
            "LB modifies a buffered pass without sending a second runner"
        );

        // A separate LB tap during the same flight still triggers a run.
        sim.tick(&[InputFrame::IDLE; 2]);
        sim.tick(&[hold(BTN_CALL_RUN | BTN_SWITCH, 127, 0), InputFrame::IDLE]);
        assert_eq!(sim.state().controlled_idx[0], 3);
        assert!(sim.state().players[0][1..].iter().any(|p| p.run_boost_ticks > 0));

        // 2. Codex P2 (`IMG_0479`): Classic `Y / Triangle` (`BTN_THROUGH | BTN_GK_RUSH`) held while
        //    receiving a teammate's pass within `penalty_box_depth + 4.5m` (`-16.0m` vs Home goal `-28.0m`,
        //    outside box `-19.0m`) MUST buffer `BTN_THROUGH` and NEVER rush Home GK (`players[0][0]`)!
        let run_gk_pass_buffer = |hold_through_rush: bool, own_pass: bool| -> (Vec2, Option<u16>) {
            let mut s = MatchSimulation::new(&snap).unwrap();
            s.state.phase = MatchPhase::OpenPlay;
            s.state.controlled_idx = [3, 2];
            s.state.dual_map_controls = [true, true];
            s.state.players[0][0].pos = Vec2::from_milli(-26_800, 0);
            s.state.players[0][0].vel = Vec2::ZERO;
            s.state.players[0][1].pos = Vec2::from_milli(4_000, -7_000);
            s.state.players[0][2].pos = Vec2::from_milli(4_000, 7_000);
            s.state.players[0][3].pos = Vec2::from_milli(-11_500, 0);
            s.state.players[0][3].vel = Vec2::ZERO;
            s.state.players[0][4].pos = Vec2::from_milli(10_000, 0);
            for opp in &mut s.state.players[1][1..] {
                opp.pos = Vec2::from_milli(18_000, 9_000);
            }
            s.state.ball.owner = None;
            // x = -16.0m -> 12.0m from Home goal (-28.0m): outside 9.0m box (`close_loose_ball == false`),
            // inside `9.0m + 4.5m = 13.5m` human GK-rush trigger window!
            s.state.ball.pos = Vec3::from_milli(-16_000, 0, 0);
            s.state.ball.vel = Vec3::from_milli(3_000, 0, 0);
            if own_pass {
                s.state.ball.last_touch_team = Some(TeamSide::Home);
                s.state.ball.last_touch_player = Some((TeamSide::Home, 1));
            } else {
                s.state.ball.last_touch_team = None;
            }
            let inp = if hold_through_rush {
                InputFrame {
                    move_x: 127,
                    buttons: BTN_THROUGH | BTN_GK_RUSH,
                    reserved: InputFrame::encode_gameplay_reserved(AutoSwitchMode::Manual, 0),
                    ..InputFrame::IDLE
                }
            } else {
                InputFrame {
                    move_x: 127,
                    reserved: InputFrame::encode_gameplay_reserved(AutoSwitchMode::Manual, 0),
                    ..InputFrame::IDLE
                }
            };
            for _ in 0..8 {
                s.tick(&[inp, InputFrame::IDLE]);
            }
            (
                s.state().players[0][0].pos,
                s.state().input_buffer[0].map(|b| b.button),
            )
        };

        let (gk_idle_own, _) = run_gk_pass_buffer(false, true);
        let (gk_through_own, buf_own) = run_gk_pass_buffer(true, true);
        assert_eq!(buf_own, Some(BTN_THROUGH));
        assert_eq!(
            gk_through_own, gk_idle_own,
            "holding Y/Triangle (BTN_THROUGH | BTN_GK_RUSH) during teammate pass must NOT rush own GK"
        );

        let (gk_idle_neutral, _) = run_gk_pass_buffer(false, false);
        let (gk_through_neutral, buf_neutral) = run_gk_pass_buffer(true, false);
        assert_eq!(buf_neutral, Some(BTN_THROUGH));
        assert_eq!(
            gk_through_neutral, gk_idle_neutral,
            "buffering a first-time through-ball on a neutral loose ball must NOT rush own GK"
        );
    }

    #[test]
    fn overhaul_controls_super_cancel_fake_shot_loose_tackle_and_curl() {
        let mut snap = FixtureSnapshot::sample_five_a_side(2026_1125);
        snap.rules.home_controller = SideController::Human;
        snap.rules.away_controller = SideController::Human;

        // 1. Loose-ball Tackle Priority & Toe-Poke Context:
        //    When opponent is closer to a loose ball, pressing Classic `B/Circle` (`BTN_SHOOT | BTN_TACKLE`)
        //    must execute `Tackling` instead of swallowing the press into a shot `input_buffer`, and a
        //    defender toe-poke (`last_touch_team == Some(Home)`, Away closer) must stay in Defending context!
        let mut sim = MatchSimulation::new(&snap).unwrap();
        sim.state.phase = MatchPhase::OpenPlay;
        sim.state.controlled_idx = [3, 2];
        sim.state.dual_map_controls = [true, true];
        sim.state.players[0][3].pos = Vec2::from_milli(12_000, 0);
        sim.state.players[0][3].vel = Vec2::ZERO;
        sim.state.players[1][2].pos = Vec2::from_milli(14_600, 0);
        sim.state.players[1][2].vel = Vec2::ZERO;
        sim.state.ball.owner = None;
        sim.state.ball.pos = Vec3::from_milli(15_200, 0, 0);
        sim.state.ball.vel = Vec3::ZERO;
        sim.state.ball.last_touch_team = Some(TeamSide::Home);
        assert!(
            !sim.state().is_attacking_context(TeamSide::Home),
            "toe-poked loose ball closer to opponent must NOT lock Home into attacking context"
        );
        sim.tick(&[
            InputFrame {
                move_x: 127,
                buttons: BTN_SHOOT | BTN_TACKLE,
                reserved: InputFrame::encode_gameplay_reserved(AutoSwitchMode::Manual, 0),
                ..InputFrame::IDLE
            },
            InputFrame::IDLE,
        ]);
        assert!(
            matches!(sim.state().players[0][3].action, PlayerActionState::Tackling { .. }),
            "high-press B/Circle (BTN_SHOOT | BTN_TACKLE) when opponent is closer must execute Standing Tackle"
        );
        assert!(sim.state().input_buffer[0].is_none());

        // 2. Super Cancel (`LT + RT` -> `BTN_PACE_CONTROL | BTN_JOCKEY | BTN_SPRINT`) cancels active Charging
        //    and Fake Shot (`Charging` `BTN_SHOOT` + rising `BTN_PASS`) executes `SkillMove { kind: 4 }`!
        let mut sc = MatchSimulation::new(&snap).unwrap();
        sc.state.phase = MatchPhase::OpenPlay;
        sc.state.controlled_idx = [4, 1];
        sc.state.dual_map_controls = [true, true];
        sc.state.players[0][4].pos = Vec2::from_milli(10_000, 0);
        sc.state.players[0][4].vel = Vec2::ZERO;
        sc.state.ball.owner = Some((TeamSide::Home, 4));
        sc.state.ball.pos = Vec3::from_milli(10_400, 0, 0);
        for opp in &mut sc.state.players[1][1..] {
            opp.pos = Vec2::from_milli(-18_000, 10_000);
        }
        // Start charging a shot
        sc.tick(&[
            InputFrame {
                move_x: 127,
                buttons: BTN_SHOOT,
                reserved: InputFrame::encode_gameplay_reserved(AutoSwitchMode::Manual, 0),
                ..InputFrame::IDLE
            },
            InputFrame::IDLE,
        ]);
        assert!(matches!(
            sc.state().players[0][4].action,
            PlayerActionState::Charging { .. }
        ));
        // Press Super Cancel (`LT + RT` while keeping `BTN_SHOOT` held so release doesn't fire first)
        sc.tick(&[
            InputFrame {
                move_x: 127,
                buttons: BTN_SHOOT | BTN_PACE_CONTROL | BTN_JOCKEY | BTN_SPRINT,
                reserved: InputFrame::encode_gameplay_reserved(AutoSwitchMode::Manual, 127),
                ..InputFrame::IDLE
            },
            InputFrame::IDLE,
        ]);
        assert_eq!(
            sc.state().players[0][4].action,
            PlayerActionState::Normal,
            "Super Cancel (LT+RT) must abort Charging without firing a shot"
        );
        assert_eq!(sc.state().combined_player_stats(TeamSide::Home)[4].shots, 0);

        // Now charge Shoot again and tap `BTN_PASS` -> Fake Shot (`SkillMove { kind: 4 }`)!
        sc.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        sc.tick(&[
            InputFrame {
                move_x: 127,
                buttons: BTN_SHOOT,
                reserved: InputFrame::encode_gameplay_reserved(AutoSwitchMode::Manual, 0),
                ..InputFrame::IDLE
            },
            InputFrame::IDLE,
        ]);
        sc.tick(&[
            InputFrame {
                move_x: 80,
                move_y: 80,
                buttons: BTN_SHOOT | BTN_PASS,
                reserved: InputFrame::encode_gameplay_reserved(AutoSwitchMode::Manual, 0),
                ..InputFrame::IDLE
            },
            InputFrame::IDLE,
        ]);
        assert!(
            matches!(
                sc.state().players[0][4].action,
                PlayerActionState::SkillMove { kind: 4, .. }
            ),
            "Charging Shoot + rising Pass must execute Fake Shot chop (kind=4) without shooting"
        );
        assert_eq!(sc.state().combined_player_stats(TeamSide::Home)[4].shots, 0);

        // 3. `-X` Finesse Shot (`half = 2` for Home) curls INWARD toward `y = 0` symmetrically with `+X` (`half = 1`)!
        let measure_finesse_spin = |second_half: bool| -> Fp {
            let mut fs = MatchSimulation::new(&snap).unwrap();
            fs.state.phase = MatchPhase::OpenPlay;
            fs.state.half = if second_half { 2 } else { 1 };
            fs.state.controlled_idx = [4, 0];
            fs.state.dual_map_controls = [true, true];
            let sgn: i64 = if second_half { -1 } else { 1 };
            // Place shooter on `y = +4.5m` attacking `sgn * X`
            fs.state.players[0][4].pos = Vec2::from_milli(sgn * 14_000, 4_500);
            fs.state.players[0][4].vel = Vec2::ZERO;
            fs.state.players[0][4].facing_bam = if second_half { 32768 } else { 0 };
            fs.state.players[1][0].pos = Vec2::from_milli(sgn * 27_200, -1_800);
            for opp in &mut fs.state.players[1][1..] {
                opp.pos = Vec2::from_milli(-sgn * 20_000, -12_000);
            }
            fs.state.ball.owner = Some((TeamSide::Home, 4));
            fs.state.ball.pos = Vec3::from_milli(sgn * 14_350, 4_500, 0);
            for _ in 0..8 {
                fs.tick(&[
                    InputFrame {
                        move_x: (sgn * 127) as i8,
                        buttons: BTN_SHOOT | BTN_FINESSE,
                        reserved: InputFrame::encode_gameplay_reserved(AutoSwitchMode::Manual, 0),
                        ..InputFrame::IDLE
                    },
                    InputFrame::IDLE,
                ]);
            }
            fs.tick(&[
                InputFrame {
                    move_x: (sgn * 127) as i8,
                    buttons: BTN_FINESSE,
                    reserved: InputFrame::encode_gameplay_reserved(AutoSwitchMode::Manual, 0),
                    ..InputFrame::IDLE
                },
                InputFrame::IDLE,
            ]);
            for _ in 0..10 {
                fs.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            }
            fs.state().ball.pos.y
        };
        let y_h1 = measure_finesse_spin(false);
        let y_h2 = measure_finesse_spin(true);
        assert!(
            (y_h1 - y_h2).abs() < Fp::from_milli(650) && y_h1 < Fp::from_milli(4_500) && y_h2 < Fp::from_milli(4_500),
            "Finesse shot from y=+4.5m must curl inward toward goal center symmetrically in both halves (y_h1={y_h1:?}, y_h2={y_h2:?})"
        );
    }

    #[test]
    fn overhaul_ifab_laws_offside_mask_backpass_advantage_and_penalty() {
        let mut snap11 = FixtureSnapshot::sample_eleven_a_side(2026_1126);
        snap11.rules.home_controller = SideController::Human;
        snap11.rules.away_controller = SideController::Human;

        // 1. IFAB Law 11 `offside_mask`:
        //    (a) Attacker #10 standing offside when #9 shoots is flagged for Offside on a GK parried rebound!
        let mut sim = MatchSimulation::new(&snap11).unwrap();
        sim.state.phase = MatchPhase::OpenPlay;
        sim.state.controlled_idx = [9, 1];
        for i in 1..11 {
            sim.state.players[0][i].pos = Vec2::from_milli(-10_000, (i as i64 - 5) * 3_000);
            sim.state.players[1][i].pos = Vec2::from_milli(25_000, (i as i64 - 5) * 3_000);
        }
        sim.state.players[1][0].pos = Vec2::from_milli(51_200, 0);
        sim.state.players[0][9].pos = Vec2::from_milli(22_000, 0); // Onside shooter
        sim.state.players[0][10].pos = Vec2::from_milli(42_000, 1_200); // Offside poacher past 2nd-last defender (25.0m)!
        sim.state.ball.owner = Some((TeamSide::Home, 9));
        sim.state.ball.pos = Vec3::from_milli(22_400, 0, 0);
        sim.snapshot_offside_mask(TeamSide::Home, 9);
        assert_ne!(
            sim.state().ball.offside_mask & (1_u16 << 10),
            0,
            "offside_mask must record offside poacher #10 at the moment #9 strikes the ball"
        );
        // Simulate GK save/parry (`last_touch_team` becomes Away, `offside_mask` stays intact per Law 11)
        sim.state.ball.owner = None;
        sim.set_last_touch(TeamSide::Away, 0);
        sim.state.ball.pos = Vec3::from_milli(42_100, 1_200, 100);
        sim.state.ball.vel = Vec3::from_milli(-2_000, 0, 0);
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        assert!(
            sim.state()
                .recorded_events
                .iter()
                .any(|e| e.event_type == MatchEventType::Offside),
            "poacher #10 touching GK rebound from an offside position at the shot must be whistled Offside"
        );

        //    (b) Law 11 Goal-Kick Exemption: direct Goal Kick to #10 beyond all defenders is NOT offside!
        let mut gk_sim = MatchSimulation::new(&snap11).unwrap();
        gk_sim.setup_set_piece(RestartKind::GoalKick, TeamSide::Home, Vec2::from_milli(-47_000, 0));
        gk_sim.state.players[0][10].pos = Vec2::from_milli(40_000, 0);
        for i in 1..11 {
            gk_sim.state.players[1][i].pos = Vec2::from_milli(10_000, (i as i64 - 5) * 3_000);
        }
        // Charge and release Goal Kick
        for _ in 0..6 {
            gk_sim.tick(&[
                InputFrame {
                    move_x: 127,
                    buttons: BTN_LOB,
                    ..InputFrame::IDLE
                },
                InputFrame::IDLE,
            ]);
        }
        gk_sim.tick(&[
            InputFrame {
                move_x: 127,
                ..InputFrame::IDLE
            },
            InputFrame::IDLE,
        ]);
        assert_eq!(
            gk_sim.state().ball.offside_mask, 0,
            "IFAB Law 11: Goal Kick must have offside_mask == 0 (no offside offense direct from a Goal Kick)"
        );

        // 2. IFAB Law 12 Deliberate Foot Back-Pass to Own Goalkeeper:
        //    GK must trap at feet (`gk_hold_ticks == 0`) instead of catching with hands!
        let mut bp = MatchSimulation::new(&snap11).unwrap();
        bp.state.phase = MatchPhase::OpenPlay;
        bp.state.players[0][0].pos = Vec2::from_milli(-49_500, 0);
        bp.state.players[0][0].vel = Vec2::ZERO;
        bp.state.ball.owner = None;
        bp.state.ball.pos = Vec3::from_milli(-49_300, 0, 0);
        bp.state.ball.vel = Vec3::from_milli(-3_500, 0, 0);
        bp.state.ball.last_touch_team = Some(TeamSide::Home);
        bp.state.ball.last_touch_player = Some((TeamSide::Home, 2));
        bp.state.ball.deliberate_foot_backpass = Some(TeamSide::Home);
        bp.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        assert_eq!(bp.state().ball.owner, Some((TeamSide::Home, 0)));
        assert_eq!(
            bp.state().ball.gk_hold_ticks, 0,
            "IFAB Law 12: GK receiving deliberate foot back-pass inside own box must control with feet (gk_hold_ticks == 0)"
        );

        // 3. IFAB Law 12 Non-Teleporting Advantage + Pull-Back when fouling team regains ball:
        let mut adv = MatchSimulation::new(&snap11).unwrap();
        adv.state.phase = MatchPhase::OpenPlay;
        let foul_spot = Vec2::from_milli(5_000, 2_000);
        adv.state.ball.owner = Some((TeamSide::Away, 4));
        adv.state.ball.pos = Vec3::from_milli(6_200, 2_000, 0);
        adv.state.pending_advantage = Some(PendingAdvantage {
            victim_side: TeamSide::Home,
            fouling_side: TeamSide::Away,
            fouler_idx: 4,
            fouler_id: adv.state.players[1][4].footballer_id.clone(),
            fouler_name: adv.state.players[1][4].name.clone(),
            foul_pos: foul_spot,
            start_ball_x: Fp::from_milli(6_200),
            ticks_left: 140,
            pending_yellow: true,
            restart_code: 0,
            pending_red: false,
            dogso: false,
            victim_idx: 0,
        });
        adv.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        assert!(
            matches!(
                adv.state().phase,
                MatchPhase::SetPiece {
                    kind: RestartKind::FreeKick,
                    team: TeamSide::Home,
                    ..
                }
            ),
            "Advantage failing (fouling team possessing ball) must pull play back to original FreeKick spot"
        );
        assert_eq!(adv.state().players[1][4].yellow_cards, 1);

        // 4. IFAB Law 14 Penalty Kick: all non-taker outfielders of BOTH teams pushed outside box & arc,
        //    and taker touching post rebound before any other player triggers double-touch indirect FreeKick!
        let mut pk = MatchSimulation::new(&snap11).unwrap();
        let half_len = pk.state().format.half_length();
        let box_x = half_len - pk.state().format.penalty_box_depth();
        let pen_spot = Vec2::new(half_len - Fp::from_milli(11_000), Fp::ZERO);
        pk.setup_set_piece(RestartKind::PenaltyKick, TeamSide::Home, pen_spot);
        let taker_idx = match pk.state().phase {
            MatchPhase::SetPiece { taker_idx, .. } => taker_idx,
            _ => panic!("expected Penalty SetPiece"),
        };
        for s in 0..2 {
            for (idx, p) in pk.state().players[s].iter().enumerate() {
                if idx == 0 || (s == 0 && idx == taker_idx) {
                    continue;
                }
                assert!(
                    p.pos.x <= box_x - Fp::from_milli(400),
                    "Law 14: non-taker outfielder ({s}, {idx}) must be outside penalty area (pos={:?}, box_x={box_x:?})",
                    p.pos
                );
                assert!(
                    p.pos.dist(pen_spot) >= Fp::from_milli(9_150),
                    "Law 14: non-taker outfielder ({s}, {idx}) must be >= 9.15m outside penalty arc (dist={:?})",
                    p.pos.dist(pen_spot)
                );
            }
        }
        // Simulate penalty rebound off post straight back to `taker_idx` with zero other player touches:
        pk.state.phase = MatchPhase::OpenPlay;
        pk.state.restart_touch_state = Some(crate::state::RestartTouchState {
            kind: Some(RestartKind::PenaltyKick),
            taker_side: TeamSide::Home,
            taker_idx,
            indirect: false,
        });
        pk.state.ball.owner = None;
        pk.state.players[0][taker_idx].pos = Vec2::from_milli(44_000, 0);
        pk.state.players[0][taker_idx].action = PlayerActionState::Normal;
        pk.state.ball.pos = Vec3::from_milli(44_200, 0, 0);
        pk.state.ball.vel = Vec3::from_milli(-3_000, 0, 0);
        pk.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        assert!(
            matches!(
                pk.state().phase,
                MatchPhase::SetPiece {
                    kind: RestartKind::FreeKick,
                    team: TeamSide::Away,
                    ..
                }
            ),
            "IFAB Law 14: penalty taker touching post rebound before any other player must award Away FreeKick"
        );
    }

    #[test]
    fn codex_pr20_swept_post_first_hit_delayed_advantage_card_and_deflected_sot_goal() {
        let mut snap = FixtureSnapshot::sample_five_a_side(2026_1127);
        snap.rules.home_controller = SideController::Human;
        snap.rules.away_controller = SideController::Human;

        // 1. Codex P1: Fast shot passing 100mm beside post center (`< 170mm` collision radius) within 1 tick
        //    must hit the entry surface of the post cylinder (`vn < 0`) and bounce back!
        let mut post_sim = MatchSimulation::new(&snap).unwrap();
        post_sim.state.phase = MatchPhase::OpenPlay;
        let p_half_len = post_sim.state.format.half_length().to_milli();
        let p_goal_hw = post_sim.state.format.goal_half_width().to_milli();
        for team_arr in &mut post_sim.state.players {
            for p in team_arr {
                p.pos = Vec2::from_milli(0, -14_000);
            }
        }
        // Post center at `(half_len, goal_half_w + 60)`; trajectory `100mm` outside post center (`< 170mm` swept radius!)
        post_sim.state.ball.owner = None;
        post_sim.state.ball.pos = Vec3::from_milli(p_half_len - 200, p_goal_hw + 160, 500);
        post_sim.state.ball.vel = Vec3::from_milli(26_000, 0, 0);
        post_sim.state.ball.last_touch_team = Some(TeamSide::Home);
        post_sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        assert!(
            post_sim.state().ball.vel.x < Fp::ZERO,
            "fast shot passing 100mm beside post center must reflect off first cylinder impact (vel={:?})",
            post_sim.state().ball.vel
        );
        assert!(
            post_sim
                .state()
                .recorded_events
                .iter()
                .any(|e| e.event_type == MatchEventType::Woodwork),
            "swept post strike must emit Woodwork event"
        );

        // Also verify an on-target shot glancing IN off the inside of the post preserves `shots_on_target == 1`!
        let mut in_off_post_sim = MatchSimulation::new(&snap).unwrap();
        in_off_post_sim.state.phase = MatchPhase::OpenPlay;
        for team_arr in &mut in_off_post_sim.state.players {
            for p in team_arr {
                p.pos = Vec2::from_milli(0, -14_000);
            }
        }
        let post_scorer_id = in_off_post_sim.state.players[0][4].footballer_id.clone();
        in_off_post_sim.set_last_touch(TeamSide::Home, 4);
        in_off_post_sim.state.player_stats[0][4].shots = 1;
        in_off_post_sim.state.player_stats[0][4].shots_on_target = 1;
        in_off_post_sim.state.ball.pending_shot_on_target =
            Some((TeamSide::Home, post_scorer_id));
        in_off_post_sim.state.ball.owner = None;
        // Post center at `(p_half_len, p_goal_hw + 60)`: `y = p_goal_hw - 85` is `145mm < 170mm` on the INSIDE of the post!
        in_off_post_sim.state.ball.pos = Vec3::from_milli(p_half_len - 200, p_goal_hw - 85, 500);
        in_off_post_sim.state.ball.vel = Vec3::from_milli(26_000, 0, 0);
        for _ in 0..8 {
            in_off_post_sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            if in_off_post_sim.state().score[0] >= 1 {
                break;
            }
        }
        assert!(
            in_off_post_sim
                .state()
                .recorded_events
                .iter()
                .any(|e| e.event_type == MatchEventType::Woodwork),
            "inside-post strike must hit woodwork"
        );
        assert_eq!(in_off_post_sim.state().score[0], 1, "inside-post glance must score");
        assert_eq!(
            in_off_post_sim.state().player_stats[0][4].shots_on_target,
            1,
            "shot going in off the inside of the post must retain shots_on_target == 1"
        );

        // 2. Codex P2 #1: Pending yellow card under Referee Advantage must be issued when play stops for a Throw-In
        //    OR when another foul stops play!
        let mut adv_sim = MatchSimulation::new(&snap).unwrap();
        adv_sim.state.phase = MatchPhase::OpenPlay;
        let a_half_wid = adv_sim.state.format.half_width().to_milli();
        adv_sim.state.pending_advantage = Some(PendingAdvantage {
            victim_side: TeamSide::Home,
            fouling_side: TeamSide::Away,
            fouler_idx: 2,
            fouler_id: adv_sim.state.players[1][2].footballer_id.clone(),
            fouler_name: adv_sim.state.players[1][2].name.clone(),
            foul_pos: Vec2::from_milli(2_000, 12_000),
            start_ball_x: Fp::from_milli(2_000),
            ticks_left: 120,
            pending_yellow: true,
            restart_code: 0,
            pending_red: false,
            dogso: false,
            victim_idx: 0,
        });
        // Ball rolls out over touchline before advantage timer expires
        adv_sim.state.ball.owner = None;
        adv_sim.state.ball.pos = Vec3::from_milli(4_000, a_half_wid + 250, 0);
        adv_sim.state.ball.vel = Vec3::from_milli(0, 4_000, 0);
        adv_sim.state.ball.last_touch_team = Some(TeamSide::Home);
        adv_sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        // Law 5: the advantage did not ensue within the window, so the original offence is
        // penalised (free kick to the fouled side) instead of the throw-in.
        assert!(matches!(
            adv_sim.state().phase,
            MatchPhase::SetPiece {
                kind: RestartKind::FreeKick,
                team: TeamSide::Home,
                ..
            }
        ));
        assert_eq!(
            adv_sim.state().players[1][2].yellow_cards, 1,
            "delayed yellow card must be issued when the advantage window ends at a stoppage"
        );

        // Also verify delayed yellow card is issued if play stops for a subsequent foul (`handle_foul`)!
        let mut foul_adv_sim = MatchSimulation::new(&snap).unwrap();
        foul_adv_sim.state.phase = MatchPhase::OpenPlay;
        foul_adv_sim.state.pending_advantage = Some(PendingAdvantage {
            victim_side: TeamSide::Home,
            fouling_side: TeamSide::Away,
            fouler_idx: 2,
            fouler_id: foul_adv_sim.state.players[1][2].footballer_id.clone(),
            fouler_name: foul_adv_sim.state.players[1][2].name.clone(),
            foul_pos: Vec2::from_milli(0, 0),
            start_ball_x: Fp::ZERO,
            ticks_left: 100,
            pending_yellow: true,
            restart_code: 0,
            pending_red: false,
            dogso: false,
            victim_idx: 0,
        });
        foul_adv_sim.state.players[0][4].pos = Vec2::from_milli(-12_000, 0);
        foul_adv_sim.handle_foul(TeamSide::Away, 3, TeamSide::Home, 4, false, false);
        assert_eq!(
            foul_adv_sim.state().players[1][2].yellow_cards, 1,
            "delayed yellow card from prior advantage must be flushed when a subsequent foul stops play"
        );

        // Also verify delayed booking resolves by `fouler_id` when the fouler is substituted off during the advantage window!
        let mut sub_adv_sim = MatchSimulation::new(&snap).unwrap();
        sub_adv_sim.state.phase = MatchPhase::OpenPlay;
        let outgoing_fouler_id = sub_adv_sim.state.players[1][2].footballer_id.clone();
        let outgoing_fouler_name = sub_adv_sim.state.players[1][2].name.clone();
        let incoming_sub_id = sub_adv_sim.state.teams[1].substitutes[2].footballer_id.clone();
        sub_adv_sim.state.pending_advantage = Some(PendingAdvantage {
            victim_side: TeamSide::Home,
            fouling_side: TeamSide::Away,
            fouler_idx: 2,
            fouler_id: outgoing_fouler_id.clone(),
            fouler_name: outgoing_fouler_name,
            foul_pos: Vec2::ZERO,
            start_ball_x: Fp::ZERO,
            ticks_left: 100,
            pending_yellow: true,
            restart_code: 0,
            pending_red: false,
            dogso: false,
            victim_idx: 0,
        });
        assert!(sub_adv_sim.apply_substitution(TeamSide::Away, 2, 2));
        sub_adv_sim.flush_pending_advantage_card();
        assert_eq!(
            sub_adv_sim.state().players[1][2].yellow_cards, 0,
            "incoming substitute must NOT inherit outgoing fouler's delayed yellow card"
        );
        let away_combined = sub_adv_sim.state().combined_player_stats(TeamSide::Away);
        assert_eq!(
            away_combined
                .iter()
                .find(|s| s.footballer_id == outgoing_fouler_id)
                .unwrap()
                .yellow_cards,
            1,
            "outgoing substituted fouler must receive delayed yellow card in archived stats"
        );
        assert_eq!(
            away_combined
                .iter()
                .find(|s| s.footballer_id == incoming_sub_id)
                .unwrap()
                .yellow_cards,
            0
        );

        // 3. Codex P2 #2: On-target shot glancing off an outfield defender into the net MUST credit the
        //    original shooter (goal + shot_on_target) AND passer (assist), whereas an off-target shot
        //    redirected into the net by a defender records an Own Goal!
        let mut sot_sim = MatchSimulation::new(&snap).unwrap();
        sot_sim.state.phase = MatchPhase::OpenPlay;
        let s_half_len = sot_sim.state.format.half_length().to_milli();
        for team_arr in &mut sot_sim.state.players {
            for p in team_arr {
                p.pos = Vec2::from_milli(-15_000, -14_000);
            }
        }
        let shooter_id = sot_sim.state.players[0][4].footballer_id.clone();
        let passer_id = sot_sim.state.players[0][2].footballer_id.clone();
        let passer_name = sot_sim.state.players[0][2].name.clone();
        sot_sim.set_last_touch(TeamSide::Home, 4);
        sot_sim.state.player_stats[0][4].shots = 1;
        sot_sim.state.player_stats[0][4].shots_on_target = 1;
        sot_sim.state.ball.pending_shot_on_target = Some((TeamSide::Home, shooter_id.clone()));
        sot_sim.state.ball.assist_candidate = Some(crate::state::AssistCandidate {
            team: TeamSide::Home,
            passer_idx: 2,
            passer_id: passer_id.clone(),
            passer_name,
            receiver_idx: 4,
            receiver_id: shooter_id.clone(),
            completed_tick: 0,
        });
        // Away defender #1 positioned beside the ball's path so the 26 m/s shot glances off their hip into the net!
        sot_sim.state.players[1][1].pos = Vec2::from_milli(s_half_len - 1_400, 560);
        sot_sim.state.players[1][1].vel = Vec2::ZERO;
        sot_sim.state.ball.owner = None;
        sot_sim.state.ball.pos = Vec3::from_milli(s_half_len - 1_550, 150, 200);
        sot_sim.state.ball.vel = Vec3::from_milli(26_000, 0, 0);
        for _ in 0..16 {
            sot_sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            if sot_sim.state().score[0] >= 1 {
                break;
            }
        }
        assert_eq!(
            sot_sim.state().ball.last_touch_team,
            Some(TeamSide::Away),
            "ball must genuinely deflect off Away defender #1"
        );
        assert_eq!(sot_sim.state().score[0], 1, "glancing deflected shot must enter goal");
        let h_stats = sot_sim.state().combined_player_stats(TeamSide::Home);
        let sh_st = h_stats.iter().find(|s| s.footballer_id == shooter_id).unwrap();
        let pa_st = h_stats.iter().find(|s| s.footballer_id == passer_id).unwrap();
        assert_eq!(sh_st.goals, 1, "on-target shot deflected off defender into net must credit original shooter");
        assert_eq!(sh_st.shots_on_target, 1, "on-target deflected goal must retain shot_on_target");
        assert_eq!(pa_st.assists, 1, "on-target deflected goal must retain passer assist");

        // Conversely, an OFF-TARGET ball (`pending_shot_on_target == None`) glancing off Away defender #1 into net MUST be an Own Goal!
        let mut og_sim = MatchSimulation::new(&snap).unwrap();
        og_sim.state.phase = MatchPhase::OpenPlay;
        for team_arr in &mut og_sim.state.players {
            for p in team_arr {
                p.pos = Vec2::from_milli(-15_000, -14_000);
            }
        }
        og_sim.set_last_touch(TeamSide::Home, 4);
        og_sim.state.ball.pending_shot_on_target = None;
        og_sim.state.players[1][1].pos = Vec2::from_milli(s_half_len - 1_400, 560);
        og_sim.state.players[1][1].vel = Vec2::ZERO;
        og_sim.state.ball.owner = None;
        og_sim.state.ball.pos = Vec3::from_milli(s_half_len - 1_550, 150, 200);
        og_sim.state.ball.vel = Vec3::from_milli(26_000, 0, 0);
        for _ in 0..16 {
            og_sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            if og_sim.state().score[0] >= 1 {
                break;
            }
        }
        assert_eq!(og_sim.state().score[0], 1);
        assert!(
            og_sim
                .state()
                .recorded_events
                .iter()
                .any(|e| e.event_type == MatchEventType::Goal && e.detail.contains("(OG)")),
            "off-target strike redirected into net by defender must record OWN GOAL (OG)"
        );
    }

    #[test]
    fn ea_fc_rush_5v5_rules_kicker_lockout_and_anti_tackleback_work() {
        let mut snap = FixtureSnapshot::sample_five_a_side(202_655);
        assert_eq!(snap.format.pitch_length_mm, 63_700);
        assert_eq!(snap.format.pitch_width_mm, 46_600);
        assert_eq!(snap.format.goal_width_mm, 7_320);
        assert_eq!(snap.format.goal_height_mm, 2_440);
        assert!(snap.rules.offsides_enabled);

        snap.rules.home_controller = SideController::Human;
        snap.rules.away_controller = SideController::Human;
        let mut sim = MatchSimulation::new(&snap).unwrap();
        sim.state.phase = MatchPhase::OpenPlay;

        // 1. EA FC 25 Rush Attacking-Third Offside (`+half_len / 3 = +10_616mm`):
        //    Attacker at `x = +8_500mm` (in opponent half, past all defenders, but BEFORE `+10_616mm` Rush line) is ONSIDE!
        for (i, p) in sim.state.players[1].iter_mut().enumerate().take(5).skip(1) {
            p.pos = Vec2::from_milli(2_000, (i as i64 - 2) * 3_000);
        }
        sim.state.players[1][0].pos = Vec2::from_milli(30_500, 0);
        sim.state.players[0][1].pos = Vec2::from_milli(-2_000, 0);
        sim.state.ball.pos = Vec3::from_milli(-1_600, 0, 0);
        sim.state.players[0][4].pos = Vec2::from_milli(8_500, 0);
        assert!(
            !sim.is_player_offside_at_pass(TeamSide::Home, 1, 4),
            "EA FC 25 Rush: attacker at +8.5m (before +10.62m attacking-third offside line) must be ONSIDE"
        );
        //    Attacker at `x = +14_500mm` (inside final attacking third, past second-last defender) IS OFFSIDE!
        sim.state.players[0][4].pos = Vec2::from_milli(14_500, 0);
        assert!(
            sim.is_player_offside_at_pass(TeamSide::Home, 1, 4),
            "EA FC 25 Rush: attacker at +14.5m (beyond +10.62m attacking-third line and 2nd-last defender) must be OFFSIDE"
        );

        // 2. EA FC 25 Rush Indirect Free Kicks: all 5v5 Free Kicks are indirect!
        sim.setup_set_piece(RestartKind::FreeKick, TeamSide::Home, Vec2::from_milli(16_000, 0));
        assert!(
            sim.state().restart_touch_state.is_some_and(|rt| rt.indirect),
            "EA FC 25 Rush: all 5v5 Free Kicks must be marked indirect"
        );

        // 3. Goal-Kick Kicker Lockout: GK taking a 5v5 Goal Kick NEVER double-touches their own kick!
        let half_len = sim.state().format.half_length().to_milli();
        sim.setup_set_piece(RestartKind::GoalKick, TeamSide::Home, Vec2::from_milli(-(half_len - 4_200), 0));
        for _ in 0..8 {
            sim.tick(&[
                InputFrame {
                    move_x: 120,
                    move_y: 35,
                    buttons: BTN_PASS,
                    ..InputFrame::IDLE
                },
                InputFrame::IDLE,
            ]);
        }
        for _ in 0..24 {
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        }
        assert!(
            !sim.state()
                .recorded_events
                .iter()
                .any(|e| e.detail.contains("double-touch")),
            "GK Goal Kick must never trigger a self-trap double-touch foul"
        );
    }

    // ---------------------------------------------------------------------------------------------
    // Area B audit: power bars, input buffer, assistance blending, defending, analog sprint, kick physics
    // ---------------------------------------------------------------------------------------------

    /// Clean 5v5 "kick lab": human vs human, open play, everybody parked far away from the action.
    fn kick_lab(seed: u64) -> MatchSimulation {
        let mut snap = FixtureSnapshot::sample_five_a_side(seed);
        snap.rules.home_controller = SideController::Human;
        snap.rules.away_controller = SideController::Human;
        let mut s = MatchSimulation::new(&snap).unwrap();
        s.state.phase = MatchPhase::OpenPlay;
        s.state.controlled_idx = [1, 1];
        for (i, p) in s.state.players[0].iter_mut().enumerate() {
            p.pos = Vec2::from_milli(-24_000, -15_000 + (i as i64) * 600);
            p.vel = Vec2::ZERO;
            p.facing_bam = 0;
        }
        for (i, p) in s.state.players[1].iter_mut().enumerate() {
            p.pos = Vec2::from_milli(24_000, 15_000 - (i as i64) * 600);
            p.vel = Vec2::ZERO;
        }
        s
    }

    fn place(s: &mut MatchSimulation, side: usize, idx: usize, x_mm: i64, y_mm: i64) {
        let p = &mut s.state.players[side][idx];
        p.pos = Vec2::from_milli(x_mm, y_mm);
        p.vel = Vec2::ZERO;
        p.facing_bam = 0;
    }

    fn hold(btns: u16, mx: i8, my: i8) -> InputFrame {
        InputFrame {
            move_x: mx,
            move_y: my,
            buttons: btns,
            ..InputFrame::IDLE
        }
    }

    /// Flies the current ball with the shared stepper until it crosses `x_line`; returns `(y, z)` there.
    fn fly_ball_to_x(s: &MatchSimulation, x_line: Fp) -> (Fp, Fp) {
        let mut pos = s.state.ball.pos;
        let mut vel = s.state.ball.vel;
        let mut ss = s.state.ball.spin_side;
        let mut st = s.state.ball.spin_top;
        for _ in 0..240 {
            step_free_ball_kinematics(&mut pos, &mut vel, &mut ss, &mut st);
            if pos.x >= x_line {
                break;
            }
        }
        (pos.y, pos.z)
    }

    #[test]
    fn five_directed_header_keeps_head_contact_and_user_intent() {
        for button in [BTN_PASS, BTN_SHOOT] {
            for lateral in [-1, 1] {
                let mut s = kick_lab(8123);
                place(&mut s, 0, 1, 27_000, 0);
                place(&mut s, 0, 2, 27_000, lateral * 5_000);
                s.state.players[0][1].z = Fp::from_milli(300);
                s.state.ball.owner = None;
                s.state.ball.pos = Vec3::from_milli(27_000, 0, 1_950);
                s.state.ball.vel = Vec3::from_milli(0, 4_000, -750);
                s.state.input_buffer[0] = Some(BufferedAction {
                    button, aim: Vec2::from_milli(0, lateral * 1_000),
                    finesse: false, low_driven: false, charge_ticks: 15,
                    charging: false, ttl_ticks: 8,
                });
                s.resolve_ball_contacts(&[InputFrame::IDLE; 2]);
                let ball = &s.state.ball;
                assert!(s.state.input_buffer[0].is_none());
                assert_eq!(ball.owner, None);
                assert!(ball.pos.z > Fp::from_milli(1_800), "headed ball teleported to feet");
                assert!(ball.vel.y.to_milli() * lateral > 0);
                assert_eq!(ball.deliberate_foot_backpass, None);
                if button == BTN_PASS {
                    assert_eq!(ball.pass_in_flight.as_ref().unwrap().intended_receiver_idx, 2);
                    assert_eq!(s.state.controlled_idx[0], 2);
                } else {
                    assert!(ball.vel.x > Fp::ZERO);
                    assert!(ball.vel.xy().len() < Fp::from_int(16));
                }
            }
        }
    }

    #[test]
    fn five_unlocked_passes_do_not_reverse_at_touchlines() {
        for sign in [-1, 1] {
            for assist in [AssistLevel::Manual, AssistLevel::Semi, AssistLevel::Assisted] {
                for button in [BTN_PASS, BTN_THROUGH, BTN_LOB] {
                    let mut s = combination_lab();
                    let y = sign * (s.state.format.half_width().to_milli() - 400);
                    place(&mut s, 0, 1, 0, y);
                    s.state.ball.pos = Vec3::from_milli(0, y, 110);
                    let cfg = &mut s.state.control_settings[0];
                    cfg.pass_assist = assist;
                    cfg.through_assist = assist;
                    cfg.cross_assist = assist;
                    let aim = Vec2::from_milli(0, sign * 1_000);
                    s.execute_kick(TeamSide::Home, 1, button, 12, false, false, aim);
                    assert!(s.state.ball.vel.xy().dot(aim) > Fp::ONE,
                        "{assist:?} kick {button} reversed on side {sign}");
                    assert!(s.state.ball.pass_in_flight.is_none());
                    assert_eq!(s.state.controlled_idx[0], 1);
                }
            }
        }
    }

    #[test]
    fn manual_pass_does_not_switch_to_unreachable_teammate() {
        for button in [BTN_PASS, BTN_THROUGH, BTN_LOB] {
            let mut s = combination_lab();
            // The only teammate ahead is 18 m across the pitch.
            place(&mut s, 0, 2, 1_000, 18_000);
            let cfg = &mut s.state.control_settings[0];
            cfg.pass_assist = AssistLevel::Manual;
            cfg.through_assist = AssistLevel::Manual;
            cfg.cross_assist = AssistLevel::Manual;
            s.execute_kick(TeamSide::Home, 1, button, 8, false, false, Vec2::new(Fp::ONE, Fp::ZERO));
            assert_eq!(s.state.controlled_idx[0], 1, "wrong switch on {button}");
            assert!(s.state.ball.pass_in_flight.is_none());
            assert_eq!(s.state.players[0][2].run_boost_ticks, 0);
        }
    }

    #[test]
    fn manual_pass_selects_runner_crossing_the_ball_path_before_distant_target() {
        let mut s = combination_lab();
        place(&mut s, 0, 2, 7_000, 2_000);
        s.state.players[0][2].vel = Vec2::from_milli(0, -4_000);
        place(&mut s, 0, 3, 18_000, 8_000);
        s.state.control_settings[0].through_assist = AssistLevel::Manual;
        s.execute_kick(TeamSide::Home, 1, BTN_THROUGH, 12, false, false, Vec2::new(Fp::ONE, Fp::ZERO));
        assert_eq!(s.state.controlled_idx[0], 2);
        assert_eq!(s.state.ball.pass_in_flight.as_ref().unwrap().intended_receiver_idx, 2);
        assert_eq!(s.state.players[0][3].run_boost_ticks, 0);
    }

    #[test]
    fn manual_pass_out_of_play_does_not_switch_to_nearby_runner() {
        for sign in [-1, 1] {
            let mut s = combination_lab();
            let y = sign * (s.state.format.half_width().to_milli() - 600);
            place(&mut s, 0, 1, 0, y);
            place(&mut s, 0, 2, 1_500, y + sign * 300);
            s.state.control_settings[0].pass_assist = AssistLevel::Manual;
            s.state.ball.pos = Vec3::from_milli(0, y + sign * 350, 110);
            s.execute_kick(TeamSide::Home, 1, BTN_PASS, 8, false, false, Vec2::from_milli(0, sign * 1_000));
            assert_eq!(s.state.controlled_idx[0], 1);
            assert!(s.state.ball.pass_in_flight.is_none());
        }
    }

    #[test]
    fn five_manual_pass_along_line_keeps_angle_and_forward_receiver() {
        for sign in [-1, 1] {
            let mut s = combination_lab();
            let y = sign * (s.state.format.half_width().to_milli() - 350);
            place(&mut s, 0, 1, 0, y);
            place(&mut s, 0, 2, 9_000, y);
            s.state.players[0][2].vel = Vec2::from_milli(3_500, 0);
            s.state.control_settings[0].pass_assist = AssistLevel::Manual;
            s.state.ball.pos = Vec3::from_milli(350, y, 110);
            s.execute_kick(TeamSide::Home, 1, BTN_PASS, 8, false, false, Vec2::new(Fp::ONE, Fp::ZERO));
            let velocity = s.state.ball.vel.xy();
            assert!(velocity.x > Fp::ONE);
            assert!(velocity.y.abs() < velocity.x.mul(Fp::from_milli(20)));
            assert_eq!(s.state.controlled_idx[0], 2);
        }
    }

    #[test]
    fn five_directed_ground_pass_does_not_dodge_a_marker_for_the_user() {
        let mut s = combination_lab();
        place(&mut s, 0, 2, 7_000, 0);
        place(&mut s, 1, 1, 1_600, 0);
        s.execute_kick(TeamSide::Home, 1, BTN_PASS, 12, false, false, Vec2::new(Fp::ONE, Fp::ZERO));
        assert_eq!(s.state.ball.pass_in_flight.as_ref().unwrap().target_pos.y, Fp::ZERO);
        assert!(s.state.ball.pos.y.abs() < Fp::from_milli(100));
    }

    #[test]
    fn five_directed_cross_cannot_select_a_teammate_behind_the_delivery() {
        let mut s = combination_lab();
        place(&mut s, 0, 1, 16_000, 14_000);
        place(&mut s, 0, 2, 12_000, 15_000);
        s.state.ball.pos = Vec3::from_milli(16_350, 14_000, 0);
        s.execute_kick(TeamSide::Home, 1, BTN_LOB, 18, false, false, Vec2::from_milli(500, -1_000));
        assert!(s.state.ball.vel.x > Fp::ZERO && s.state.ball.vel.y < Fp::ZERO);
        assert!(s.state.ball.pass_in_flight.is_none());
        assert_eq!(s.state.controlled_idx[0], 1);
        assert_eq!(s.state.players[0][2].run_boost_ticks, 0);
    }

    #[test]
    fn five_directed_keeper_reach_uses_ball_position_and_backpass_law() {
        for (inside, backpass) in [(false, false), (true, true), (true, false)] {
            let mut s = kick_lab(8123);
            let edge = (-s.state.format.half_length() + s.state.format.penalty_box_depth()).to_milli();
            let offset = if inside { -150 } else { 150 };
            place(&mut s, 0, 0, edge - offset, 0);
            s.state.ball.owner = None;
            s.state.ball.pos = Vec3::from_milli(edge + offset, 0, 1_950);
            s.state.ball.vel = Vec3::from_milli(-1_500, 0, -100);
            s.state.ball.last_touch_team = Some(if backpass { TeamSide::Home } else { TeamSide::Away });
            s.state.ball.deliberate_foot_backpass = backpass.then_some(TeamSide::Home);
            s.resolve_ball_contacts(&[InputFrame::IDLE; 2]);
            assert_eq!(s.state.ball.owner.is_some(), inside && !backpass);
        }
    }

    fn combination_lab() -> MatchSimulation {
        let mut s = kick_lab(8123);
        place(&mut s, 0, 1, 0, 0);
        place(&mut s, 0, 2, 12_000, 0);
        s.state.ball.owner = Some((TeamSide::Home, 1));
        s.state.ball.pos = Vec3::from_milli(350, 0, 0);
        s
    }

    #[test]
    fn five_pass_flick_keeps_receiver_and_moves_passer_only_in_the_command_window() {
        for (delay, buttons, direct) in [(0, 0, true), (12, 0, false), (0, BTN_JOCKEY, false)] {
            let mut s = combination_lab();
            s.execute_kick(TeamSide::Home, 1, BTN_PASS, 8, false, false, Vec2::new(Fp::ONE, Fp::ZERO));
            assert_eq!(s.state.controlled_idx[0], 2);
            for _ in 0..delay {
                s.tick(&[InputFrame::IDLE; 2]);
            }
            let flick = InputFrame { aim_y: -127, buttons, ..InputFrame::IDLE };
            s.tick(&[flick, InputFrame::IDLE]);
            assert_eq!(s.state.players[0][1].run_boost_ticks > 0, direct);
            if direct {
                assert_eq!(s.state.controlled_idx[0], 2);
                for _ in 0..20 {
                    s.tick(&[InputFrame::IDLE; 2]);
                }
                assert!(s.state.players[0][1].vel.y < -Fp::ONE);
            }
        }
    }

    #[test]
    fn five_jockey_cue_follows_the_defender_and_clears_on_release() {
        let mut s = combination_lab();
        let jockey = hold(BTN_JOCKEY, 0, 0);
        s.tick(&[jockey, jockey]);
        let defender = 1 << s.state.controlled_idx[1];
        assert_ne!(s.state.jockey_pose[1] & defender, 0);
        assert_eq!(s.state.jockey_pose[0] & (1 << 1), 0);
        s.tick(&[InputFrame::IDLE; 2]);
        assert_eq!(s.state.jockey_pose[1] & defender, 0);
    }

    #[test]
    fn five_late_flick_near_receiver_preserves_first_touch() {
        let mut s = combination_lab();
        place(&mut s, 0, 3, 12_000, -4_000);
        s.execute_kick(TeamSide::Home, 1, BTN_PASS, 8, false, false, Vec2::new(Fp::ONE, Fp::ZERO));
        s.state.tick += 20;
        s.state.ball.pos = Vec3::from_milli(10_500, 0, 110);
        let flick = InputFrame { aim_y: -127, ..InputFrame::IDLE };
        s.tick(&[flick, InputFrame::IDLE]);
        assert_eq!(s.state.controlled_idx[0], 2);
        assert_eq!(s.state.players[0][1].run_boost_ticks, 0);
        assert_eq!(s.state.manual_switch_lock[0], 0);
    }

    #[test]
    fn first_time_tap_stays_low_and_reads_the_last_stick_direction() {
        for (y, modifier, expected) in [
            (-75, 0, "drills low"), (75, 0, "drills low"),
            (-75, BTN_CALL_RUN, "chips"), (75, BTN_FINESSE, "curls"),
            (-75, BTN_FINESSE | BTN_CALL_RUN, "powers a shot"),
        ] {
            let mut s = combination_lab();
            place(&mut s, 0, 1, 19_000, 0);
            place(&mut s, 0, 2, 4_000, 8_000);
            s.state.players[0][1].attributes.shooting = 96;
            s.state.ball.owner = None;
            s.state.ball.pos = Vec3::from_milli(16_800, 0, 110);
            s.state.ball.vel = Vec3::from_milli(10_000, 0, 0);
            s.state.ball.last_touch_team = Some(TeamSide::Home);
            s.state.ball.last_touch_player = Some((TeamSide::Home, 2));
            for tick in 0..20 {
                let buttons = if tick < 2 { BTN_SHOOT | modifier } else { 0 };
                let mut input = hold(buttons, 100, if tick < 3 { -y } else { y });
                input.reserved = crate::input::RESERVED_DUAL_MAP_FLAG;
                s.tick(&[input, InputFrame::IDLE]);
                if tick == 2 {
                    let queued = s.state.input_buffer[0].unwrap();
                    assert!(!queued.charging);
                }
                if s.state.player_stats[0][1].shots > 0 { break; }
            }
            assert_eq!(s.state.player_stats[0][1].shots, 1);
            let shot = s.state.recorded_events.iter().find(|e| e.event_type == MatchEventType::Shot).unwrap();
            assert!(shot.detail.split(" (").next().unwrap().ends_with(expected), "{}", shot.detail);
            if modifier != 0 { continue; }
            let (side, height) = fly_ball_to_x(&s, s.state.format.half_length());
            assert!(height < Fp::from_milli(230), "height {height:?}, side {side:?}");
            assert_eq!(side.to_milli().signum(), i64::from(y.signum()));
        }
    }

    #[test]
    fn frozen_five_a_side_rules_survive_rollback() {
        for rev in 0..=11 {
            let mut snap = FixtureSnapshot::sample_five_a_side(7);
            snap.gameplay_version = format!("0.1.{rev}-5v5");
            let mut s = MatchSimulation::new(&snap).unwrap();
            let bytes = s.save_state().unwrap();
            s.load_state(&bytes).unwrap();
            assert_eq!(s.short_corner_support, rev >= 1);
            assert_eq!(s.state.directed_five, rev >= 2);
            assert_eq!(s.preserve_pass_direction, rev >= 3);
            assert_eq!(s.track_manual_receiver, rev >= 4);
            assert_eq!(s.state.box_handoffs, rev >= 5);
            assert_eq!(s.state.continuous_strike, rev >= 6);
            assert_eq!(s.state.stride_passes, rev >= 7);
            assert_eq!(s.state.defensive_handoffs, rev >= 8);
            assert_eq!(s.state.five_defensive_reads, rev >= 9);
            assert_eq!(s.state.five_outlets_and_cover, rev >= 10);
            assert_eq!(s.state.directed_returns, rev >= 11);
        }
    }

    #[test]
    fn keeper_keeps_the_strike_cue_until_contact_and_releases_on_turnover() {
        let mut s = combination_lab();
        place(&mut s, 0, 1, 27_000, 0);
        place(&mut s, 1, 0, 30_000, 0);
        s.state.ball.pos = Vec3::from_milli(27_350, 0, 110);
        s.state.tick = 90;
        let aim = Vec2::from_milli(1_000, 0);
        s.state.players[0][1].action = PlayerActionState::Charging {
            button: BTN_SHOOT, ticks: 20, finesse: false, aim,
        };
        let side = TeamSide::Away;
        let cue = crate::ai::gk_strike_cue_tick(&s.state, side, 0);
        assert_eq!(cue, 90);
        for contact_in in (1..=5).rev() {
            s.state.tick += 1;
            s.state.players[0][1].action = PlayerActionState::Striking {
                ticks: 20, finesse: false, aim, contact_in,
            };
            assert_eq!(crate::ai::gk_strike_cue_tick(&s.state, side, cue), cue);
            assert!(crate::ai::gk_shot_wind_up(&s.state, side));
        }
        s.state.ball.owner = Some((side, 2));
        assert_eq!(crate::ai::gk_strike_cue_tick(&s.state, side, cue), 0);
        assert!(!crate::ai::gk_shot_wind_up(&s.state, side));
    }

    #[test]
    fn classic_low_finish_follows_aim_and_only_fires_once() {
        for (held, second, low) in [(2, None, true), (32, Some(3), true), (32, Some(6), false)] {
            for y in [-75, 75] {
                let mut s = combination_lab();
                place(&mut s, 0, 1, 19_000, 0);
                s.state.ball.pos = Vec3::from_milli(19_350, 0, 110);
                s.state.players[0][1].attributes.shooting = 96;
                for frame in 0..held + 9 {
                    let down = frame < held || second == Some(frame - held);
                    let mut input = hold(if down { BTN_SHOOT } else { 0 }, 100, y);
                    input.reserved = crate::input::RESERVED_DUAL_MAP_FLAG;
                    s.tick(&[input, InputFrame::IDLE]);
                    if frame == held && held > 8 {
                        assert_eq!(s.state.player_stats[0][1].shots, 0);
                        let bytes = s.save_state().unwrap();
                        s.load_state(&bytes).unwrap();
                    }
                }
                assert_eq!(s.state.player_stats[0][1].shots, 1);
                assert_eq!(s.state.recorded_events.iter().any(|e| e.detail.contains("drills low")), low);
                let (side, height) = fly_ball_to_x(&s, s.state.format.half_length());
                assert!(side.to_milli().signum() == i64::from(y.signum()));
                assert!(side.abs() < s.state.format.goal_half_width());
                assert_eq!(height < Fp::from_milli(230), low, "{held} {second:?} {height:?}");
            }
        }
    }

    #[test]
    fn cancelled_strike_cannot_fire_after_losing_possession() {
        let mut s = combination_lab();
        for i in 0..14 {
            let mut input = hold(if i < 13 { BTN_SHOOT } else { 0 }, 127, 0);
            input.reserved = crate::input::RESERVED_DUAL_MAP_FLAG;
            s.tick(&[input, InputFrame::IDLE]);
        }
        assert!(matches!(s.state.players[0][1].action, PlayerActionState::Striking { .. }));
        s.state.ball.owner = Some((TeamSide::Away, 1));
        s.state.ball.pos = Vec3::from_milli(24_000, 14_400, 110);
        for _ in 0..7 {
            s.tick(&[InputFrame::IDLE; 2]);
        }
        assert_eq!(s.state.player_stats[0][1].shots, 0);
    }

    #[test]
    fn teammate_steps_only_with_cover_and_an_exposed_touch() {
        let challenge = |covered, shielded, nominated: bool, difficulty| {
            let mut s = combination_lab();
            s.state.rules.away_controller = SideController::Cpu(difficulty);
            place(&mut s, 1, 2, 1_030, 0);
            if covered {
                place(&mut s, 1, 3, 6_000, 2_000);
            }
            s.state.players[1][2].facing_bam = Vec2::from_milli(-1_000, 0).to_bam();
            s.state.players[1][2].attributes.tackling = 90;
            s.state.ball.pos = Vec3::from_milli(610, 0, 110);
            s.state.teammate_contain_idx[1] = nominated.then_some(2);
            if shielded {
                s.state.prev_buttons[0] = BTN_PACE_CONTROL;
                s.state.dual_map_controls[0] = true;
            }
            s.resolve_tackles();
            s.state.ball.owner == Some((TeamSide::Away, 2))
        };
        assert!(challenge(true, false, true, CpuDifficulty::Professional));
        assert!(!challenge(true, false, true, CpuDifficulty::Amateur));
        assert!(!challenge(false, false, true, CpuDifficulty::Legendary));
        assert!(!challenge(true, true, true, CpuDifficulty::Legendary));
        assert!(!challenge(true, false, false, CpuDifficulty::Legendary));
    }

    #[test]
    fn directed_call_does_not_choose_the_player_facing_the_carrier() {
        let mut s = combination_lab();
        place(&mut s, 0, 3, 0, -8_000);
        s.tick(&[hold(BTN_CALL_RUN, 0, -127), InputFrame::IDLE]);
        let m = &s.state.ai_memory.borrow()[0];
        assert_eq!(m.run_role[3], crate::ai::RUN_CALLED);
        assert_ne!(m.run_role[2], crate::ai::RUN_CALLED);
    }

    #[test]
    fn through_ball_receiver_does_not_brake_when_control_changes() {
        let mut s = combination_lab();
        place(&mut s, 0, 2, 7_000, 0);
        s.state.players[0][2].vel = Vec2::from_milli(8_500, 0);
        s.execute_kick(TeamSide::Home, 1, BTN_THROUGH, 12, false, false, Vec2::new(Fp::ONE, Fp::ZERO));
        assert_eq!(s.state.controlled_idx[0], 2);
        let (pt, how) = crate::ai::receive_point(&s.state, TeamSide::Home, 2);
        assert!(crate::ai::receive_move(&s.state.players[0][2], pt, how).1, "{how:?} {pt:?}");
        assert!(pt.x > s.state.players[0][2].pos.x);
        let mut steer = s.clone();
        for _ in 0..6 {
            s.tick(&[InputFrame::IDLE; 2]);
            steer.tick(&[hold(0, -127, 0), InputFrame::IDLE]);
            assert!(s.state.players[0][2].vel.x >= Fp::from_int(8));
        }
        assert!(steer.state.players[0][2].vel.x < Fp::from_int(6));
        for _ in 0..90 {
            if s.state.ball.owner.is_some() { break; }
            s.tick(&[InputFrame::IDLE; 2]);
        }
        assert_eq!(s.state.ball.owner, Some((TeamSide::Home, 2)));
        assert!(s.state.players[0][2].vel.x > Fp::from_int(5));
    }

    #[test]
    fn through_ball_pace_respects_power_and_does_not_override_manual_aim() {
        let kick = |assist, charge, stride_passes| {
            let mut s = combination_lab();
            s.state.stride_passes = stride_passes;
            s.state.control_settings[0].through_assist = assist;
            place(&mut s, 0, 2, 7_000, 0);
            s.state.players[0][2].vel = Vec2::from_milli(8_500, 0);
            s.execute_kick(TeamSide::Home, 1, BTN_THROUGH, charge, false, false, Vec2::new(Fp::ONE, Fp::ZERO));
            s.state.ball.vel
        };
        for assist in [AssistLevel::Manual, AssistLevel::Semi] {
            assert_eq!(kick(assist, 12, true), kick(assist, 12, false));
        }
        let tap = kick(AssistLevel::Assisted, 4, true);
        assert!(tap.x > kick(AssistLevel::Assisted, 4, false).x);
        assert!(kick(AssistLevel::Assisted, 18, true).x > tap.x);
    }

    #[test]
    fn through_ball_keeps_runner_lane_even_when_a_defender_blocks_it() {
        for blocked in [false, true] {
            let mut s = combination_lab();
            place(&mut s, 0, 2, 7_000, 0);
            s.state.players[0][2].vel = Vec2::from_milli(4_000, 0);
            if blocked {
                place(&mut s, 1, 1, 2_500, 0);
            }
            s.execute_kick(TeamSide::Home, 1, BTN_THROUGH, 12, false, false, Vec2::new(Fp::ONE, Fp::ZERO));
            let pf = s.state.ball.pass_in_flight.as_ref().unwrap();
            assert_eq!(pf.intended_receiver_idx, 2);
            assert_eq!(s.state.controlled_idx[0], 2);
            assert!(pf.target_pos.x > s.state.players[0][2].pos.x);
            assert_eq!(pf.target_pos.y, Fp::ZERO);
            for _ in 0..120 {
                s.tick(&[InputFrame::IDLE; 2]);
                if s.state.ball.owner.is_some() { break; }
            }
            if blocked {
                assert_eq!(s.state.ball.owner, Some((TeamSide::Away, 1)));
            } else {
                assert_eq!(s.state.ball.owner, Some((TeamSide::Home, 2)));
                assert!(s.state.players[0][2].vel.x > Fp::from_int(1));
            }
        }
    }

    #[test]
    fn shoulder_combinations_survive_release() {
        let kick = |buttons| {
            let mut s = combination_lab();
            for _ in 0..12 {
                s.tick(&[hold(buttons, 127, 0), InputFrame::IDLE]);
            }
            s.tick(&[hold(0, 127, 0), InputFrame::IDLE]);
            assert!(s.state.ball.owner.is_none());
            s
        };
        let mut give_go = kick(BTN_CALL_RUN | BTN_PASS);
        assert!(give_go.state.players[0][1].run_boost_ticks > 0);
        for _ in 0..6 {
            give_go.tick(&[InputFrame::IDLE; 2]);
        }
        assert!(give_go.state.players[0][1].vel.x > Fp::ZERO);
        assert_eq!(kick(BTN_FINESSE | BTN_PASS).state.players[0][1].run_boost_ticks, 0);
        let loft = kick(BTN_CALL_RUN | BTN_THROUGH);
        assert!(loft.state.ball.vel.z > Fp::from_int(2));
        assert!(loft.state.ball.vel.z > kick(BTN_THROUGH).state.ball.vel.z);
        let power = kick(BTN_SHOOT | BTN_CALL_RUN | BTN_FINESSE);
        assert!(power.state.ball.vel.xy().len() > kick(BTN_SHOOT).state.ball.vel.xy().len());
        assert!(kick(BTN_SHOOT | BTN_CALL_RUN).state.ball.vel.z > power.state.ball.vel.z);
    }

    #[test]
    fn call_short_moves_the_selected_teammate_towards_the_carrier() {
        let mut s = combination_lab();
        for buttons in [0, 0, BTN_FINESSE, 0] {
            s.tick(&[hold(buttons, 127, 0), InputFrame::IDLE]);
        }
        let end = s.state.ai_memory.borrow()[0].run_end[2];
        assert!(end.x > Fp::ZERO && end.x < s.state.players[0][2].pos.x);
        for _ in 0..20 {
            s.tick(&[InputFrame::IDLE; 2]);
        }
        assert!(s.state.players[0][2].vel.x < Fp::ZERO);
    }

    #[test]
    fn negative_call_short_near_offside_line_does_not_hold_or_target_a_forward_run() {
        let mut s = combination_lab();
        s.state.rules.offsides_enabled = true;
        place(&mut s, 0, 2, 22_500, 0);
        for buttons in [0, 0, BTN_FINESSE, 0] {
            s.tick(&[hold(buttons, 127, 0), InputFrame::IDLE]);
        }
        let gap = crate::ai::compute_onside_limit_x(&s.state, TeamSide::Home)
            - s.state.players[0][2].pos.x;
        assert!(gap > Fp::ZERO && gap < Fp::from_milli(2_500));
        for _ in 0..16 {
            s.tick(&[InputFrame::IDLE; 2]);
        }
        assert!(s.state.players[0][2].pos.x < Fp::from_milli(22_300),
            "support runner froze at the offside line");
        assert!(crate::ai::released_runner_target(&s.state, TeamSide::Home, 1,
            s.state.players[0][1].pos, Vec2::new(Fp::ONE, Fp::ZERO), Fp::ZERO).is_none());
    }

    #[test]
    fn negative_super_cancel_blocks_new_kicks_until_released() {
        for button in [BTN_PASS, BTN_THROUGH | BTN_CALL_RUN, BTN_SHOOT | BTN_CALL_RUN | BTN_FINESSE] {
            let mut s = combination_lab();
            let cancel = BTN_PACE_CONTROL | BTN_SPRINT;
            for buttons in [cancel, cancel | button, cancel, 0] {
                s.tick(&[hold(buttons, 127, 0), InputFrame::IDLE]);
                assert!(matches!(s.state.players[0][1].action, PlayerActionState::Normal));
                assert_eq!(s.state.ball.owner, Some((TeamSide::Home, 1)));
            }
        }
    }

    #[test]
    fn negative_defensive_jockey_binding_cannot_cancel_a_sprinting_pass() {
        let mut s = combination_lab();
        for buttons in [BTN_PASS, BTN_PASS | BTN_SPRINT | BTN_JOCKEY, 0] {
            let mut input = hold(buttons, 127, 0);
            input.reserved = InputFrame::encode_gameplay_reserved(AutoSwitchMode::Manual, 127);
            s.tick(&[input, InputFrame::IDLE]);
        }
        assert!(s.state.ball.pass_in_flight.is_some());
    }

    #[test]
    fn negative_turnover_discards_preloaded_command() {
        let mut s = combination_lab();
        s.state.ball.owner = None;
        s.state.ball.pos = Vec3::from_milli(-2_900, 0, 0);
        s.state.ball.vel = Vec3::from_milli(9_000, 0, 0);
        s.state.ball.last_touch_team = Some(TeamSide::Home);
        s.tick(&[hold(BTN_THROUGH | BTN_CALL_RUN, 127, 0), InputFrame::IDLE]);
        assert!(s.state.input_buffer[0].is_some());
        s.state.ball.owner = Some((TeamSide::Away, 1));
        s.tick(&[InputFrame::IDLE; 2]);
        assert!(s.state.input_buffer[0].is_none());
    }

    #[test]
    fn negative_buffered_chip_does_not_send_a_teammate_forward() {
        let mut s = combination_lab();
        s.state.ball.owner = None;
        s.state.ball.pos = Vec3::from_milli(-2_900, 0, 0);
        s.state.ball.vel = Vec3::from_milli(9_000, 0, 0);
        s.state.ball.last_touch_team = Some(TeamSide::Home);
        s.state.ball.last_touch_player = Some((TeamSide::Home, 2));
        s.tick(&[hold(BTN_SHOOT | BTN_CALL_RUN, 127, 0), InputFrame::IDLE]);
        assert_eq!(s.state.input_buffer[0].map(|b| b.button), Some(BTN_SHOOT | BTN_LOB));
        assert!(s.state.players[0].iter().all(|p| p.run_boost_ticks == 0));
    }

    #[test]
    fn light_tap_softens_only_close_range_finishes() {
        let speed = |range| {
            let mut s = combination_lab();
            let x = s.state.format.half_length().to_milli() - range;
            place(&mut s, 0, 1, x, 0);
            s.state.ball.pos = Vec3::from_milli(x + 350, 0, 0);
            s.execute_kick(TeamSide::Home, 1, BTN_SHOOT, 2, false, false, Vec2::new(Fp::ONE, Fp::ZERO));
            s.state.ball.vel.xy().len()
        };
        assert!(speed(9_000) < speed(11_500));
        assert!(speed(11_500) < speed(14_000));
    }

    #[test]
    fn buffered_lofted_through_ball_fires_on_contact() {
        let mut s = combination_lab();
        s.state.ball.owner = None;
        s.state.ball.pos = Vec3::from_milli(-2_900, 0, 0);
        s.state.ball.vel = Vec3::from_milli(9_000, 0, 0);
        s.state.ball.last_touch_team = Some(TeamSide::Home);
        s.state.ball.last_touch_player = Some((TeamSide::Home, 2));
        for t in 0..40 {
            let buttons = if t < 6 { BTN_THROUGH | BTN_CALL_RUN } else { 0 };
            s.tick(&[hold(buttons, 0, 0), InputFrame::IDLE]);
            if s.state.ball.last_touch_player == Some((TeamSide::Home, 1)) {
                assert!(t >= 6 && s.state.ball.owner.is_none());
                assert!(s.state.ball.vel.z > Fp::from_int(2));
                return;
            }
        }
        panic!("missed first-time through ball");
    }

    #[test]
    fn fast_charge_preserves_sprint_and_fires_at_two_thirds_time() {
        use crate::input::{RESERVED_DUAL_MAP_FLAG, RESERVED_FAST_CHARGE};
        for (button, duration) in [(BTN_PASS, 20), (BTN_LOB, 24), (BTN_SHOOT, 36)] {
            let mut s = combination_lab();
            let mut frame = hold(button, 127, 0);
            frame.reserved = RESERVED_DUAL_MAP_FLAG | RESERVED_FAST_CHARGE | 57;
            assert_eq!(frame.sprint_analog_raw(), 57);
            for t in 1..=duration {
                s.tick(&[frame, InputFrame::IDLE]);
                assert_eq!(s.state.ball.owner.is_none(), t == duration);
            }
        }
    }

    #[test]
    fn power_bar_fill_times_differ_per_action_and_hud_matches_sim() {
        // Hold each kick button well past full: it must auto-fire exactly when its own bar is full.
        let release_tick = |btn: u16| -> (usize, u16) {
            let mut s = kick_lab(8101);
            place(&mut s, 0, 1, -10_000, 0);
            place(&mut s, 0, 2, 4_000, 0);
            s.state.ball.owner = Some((TeamSide::Home, 1));
            s.state.ball.pos = Vec3::from_milli(-9_650, 0, 0);
            let mut hud_mid = 0;
            for t in 1..=80 {
                s.tick(&[hold(btn, 0, 0), InputFrame::IDLE]);
                if let PlayerActionState::Charging { button, ticks, .. } = s.state().players[0][1].action {
                    let hud = s.state().players[0][1].charge_ratio_permille();
                    assert_eq!(hud, charge_permille_for(button, ticks), "HUD bar must equal sim charge");
                    if t == 15 {
                        hud_mid = hud;
                    }
                }
                if s.state().ball.owner.is_none() {
                    return (t, hud_mid);
                }
            }
            (usize::MAX, hud_mid)
        };
        let (pass_t, pass_hud) = release_tick(BTN_PASS);
        let (lob_t, _) = release_tick(BTN_LOB);
        let (shot_t, shot_hud) = release_tick(BTN_SHOOT);
        assert_eq!(pass_t, PASS_CHARGE_TICKS as usize, "pass bar full at 500 ms");
        assert_eq!(lob_t, LOB_CHARGE_TICKS as usize, "lob/cross bar full at 600 ms");
        assert_eq!(shot_t, SHOT_CHARGE_TICKS as usize, "shot bar full at 900 ms");
        assert!(pass_hud > shot_hud + 150, "pass bar fills faster than shot bar (pass={pass_hud}, shot={shot_hud})");

        // Pre-contact buffered charge exports the same per-action permille the sim will use.
        let buf = BufferedAction {
            button: BTN_SHOOT,
            aim: Vec2::new(Fp::ONE, Fp::ZERO),
            finesse: false,
            low_driven: false,
            charge_ticks: 27,
            charging: true,
            ttl_ticks: INPUT_BUFFER_TTL_TICKS,
        };
        assert_eq!(buf.charge_ratio_permille(), 500);
        assert_eq!(charge_permille_for(BTN_PASS, 15), 500);
        assert_eq!(charge_units_to_ticks(11, BTN_SHOOT), 27);
        assert_eq!(charge_units_to_ticks(22, BTN_LOB), LOB_CHARGE_TICKS);
    }

    #[test]
    fn buffered_pass_fires_on_contact_with_recorded_power_and_aim() {
        // Ball rolls onto stationary #1; the user taps/holds Pass before contact and RELEASES before contact.
        let run = |hold_ticks: usize| -> (Fp, Vec2, usize, usize, u16) {
            let mut s = kick_lab(8102);
            s.state.control_settings[0].pass_assist = AssistLevel::Manual;
            place(&mut s, 0, 1, 0, 0);
            s.state.ball.owner = None;
            s.state.ball.pos = Vec3::from_milli(-2_900, 0, 0);
            s.state.ball.vel = Vec3::from_milli(9_000, 0, 0);
            s.state.ball.last_touch_team = Some(TeamSide::Home);
            s.state.ball.last_touch_player = Some((TeamSide::Home, 2));
            let aim_in = InputFrame {
                aim_x: 90,
                aim_y: 90,
                ..InputFrame::IDLE
            };
            let mut recorded_charge = 0;
            for t in 0..40 {
                let btns = if t < hold_ticks { BTN_PASS } else { 0 };
                s.tick(&[InputFrame { buttons: btns, ..aim_in }, InputFrame::IDLE]);
                if let Some(b) = s.state().input_buffer[0] {
                    assert_eq!(b.button & !CHARGE_MASK, 0, "buffer may only hold kick buttons");
                    recorded_charge = b.charge_ticks;
                }
                if s.state().ball.last_touch_player == Some((TeamSide::Home, 1))
                    && s.state().ball.owner.is_none()
                {
                    let v = s.state().ball.vel.xy();
                    assert!(
                        matches!(s.state().players[0][1].action, PlayerActionState::Cooldown { .. }),
                        "buffer must fire a pass, never a tackle/contain"
                    );
                    return (v.len(), v, t, hold_ticks, recorded_charge);
                }
            }
            panic!("buffered pass never fired (hold={hold_ticks})");
        };
        let (spd_a, dir_a, contact_a, hold_a, charge_a) = run(9);
        let (spd_b, _, contact_b, hold_b, charge_b) = run(4);
        assert!(contact_a >= hold_a && contact_b >= hold_b, "button must already be up at contact");
        assert!(
            contact_a - hold_a <= INPUT_BUFFER_TTL_TICKS as usize,
            "fires inside the 250 ms window"
        );
        assert_eq!(charge_a, 9, "release locks the recorded power (no further charging)");
        assert_eq!(charge_b, 4);
        // Recorded aim (45 deg) honoured on Manual.
        let ratio = dir_a.y.div(dir_a.x);
        assert!(
            ratio > Fp::from_milli(850) && ratio < Fp::from_milli(1_180),
            "buffered pass must follow recorded 45 deg aim (vy/vx={ratio:?})"
        );
        // Recorded power: the buffered kick equals a direct kick with the same charge (one stepper tick later).
        let mut r = kick_lab(8102);
        r.state.control_settings[0].pass_assist = AssistLevel::Manual;
        place(&mut r, 0, 1, 0, 0);
        r.execute_kick(TeamSide::Home, 1, BTN_PASS, 9, false, false, Vec2::from_milli(707, 707));
        let ref_spd = r.state().ball.vel.xy().len();
        assert!(
            (spd_a - ref_spd).abs() < Fp::from_milli(250),
            "buffered pass must use recorded charge power (buffered={spd_a:?}, direct={ref_spd:?})"
        );
        assert!(
            spd_a > spd_b + Fp::from_milli(600),
            "more recorded charge must mean more power (9={spd_a:?}, 4-> min one-touch={spd_b:?})"
        );
    }

    #[test]
    fn pass_assistance_manual_semi_assisted_direction_and_power() {
        // Teammate 14 m away, 30 deg off the stick aim (+X).
        let kick = |assist: AssistLevel, charge: u16, mate: (i64, i64)| -> Vec2 {
            let mut s = kick_lab(8103);
            s.state.control_settings[0].pass_assist = assist;
            place(&mut s, 0, 1, -10_000, 0);
            place(&mut s, 0, 2, mate.0, mate.1);
            s.state.players[0][1].attributes.passing = 99;
            s.state.ball.pos = Vec3::from_milli(-9_650, 0, 0);
            s.execute_kick(TeamSide::Home, 1, BTN_PASS, charge, false, false, Vec2::new(Fp::ONE, Fp::ZERO));
            s.state().ball.vel.xy()
        };
        let mate30 = (-10_000 + 12_124, 7_000);
        let manual = kick(AssistLevel::Manual, 15, mate30);
        let semi = kick(AssistLevel::Semi, 15, mate30);
        let assisted = kick(AssistLevel::Assisted, 15, mate30);
        let tan = |v: Vec2| v.y.div(v.x);
        // tan(30 deg) = 0.577, tan(15 deg) = 0.268
        assert!(tan(manual).abs() < Fp::from_milli(60), "Manual stays on the raw stick (~30 deg off mate): {:?}", tan(manual));
        assert!(
            tan(assisted) > Fp::from_milli(500) && tan(assisted) < Fp::from_milli(660),
            "Assisted snaps onto the teammate: {:?}",
            tan(assisted)
        );
        assert!(
            tan(semi) > Fp::from_milli(180) && tan(semi) < Fp::from_milli(400),
            "Semi lands in between: {:?}",
            tan(semi)
        );
        assert!(
            (semi.len() - manual.len()).abs() < Fp::from_milli(5),
            "Semi keeps power manual (== Manual for equal charge): semi={:?} manual={:?}",
            semi.len(),
            manual.len()
        );

        // Assisted scales power by distance; a 3 m pass is never blasted even on a full bar.
        let short_full = kick(AssistLevel::Assisted, PASS_CHARGE_TICKS, (-7_000, 0)).len();
        let short_tap = kick(AssistLevel::Assisted, 2, (-7_000, 0)).len();
        let long_tap = kick(AssistLevel::Assisted, 2, (10_000, 0)).len();
        assert!(short_full < Fp::from_milli(8_000), "3 m assisted full-bar pass must be soft: {short_full:?}");
        assert!(short_tap < Fp::from_milli(7_200), "3 m assisted tap: {short_tap:?}");
        assert!(
            long_tap > short_full + Fp::from_milli(4_000),
            "Assisted auto-scales power by distance even on a tap (20 m={long_tap:?}, 3 m={short_full:?})"
        );
        // Manual power ignores the receiver distance entirely.
        let man_short = kick(AssistLevel::Manual, 10, (-7_000, 0)).len();
        let man_long = kick(AssistLevel::Manual, 10, (10_000, 0)).len();
        assert_eq!(man_short, man_long, "Manual power must come only from the bar");
    }

    #[test]
    fn shot_assistance_far_corner_blend_and_predictable_overcharge() {
        let shoot = |assist: AssistLevel, charge: u16, aim: Vec2, gk_y: i64, kick_x_back: i64| -> MatchSimulation {
            let mut s = kick_lab(8104);
            let half_len = s.state.format.pitch_length_mm / 2;
            s.state.control_settings[0].shot_assist = assist;
            place(&mut s, 0, 4, half_len - kick_x_back, 0);
            s.state.players[0][4].attributes.shooting = 95;
            place(&mut s, 1, 0, half_len - 600, gk_y);
            s.state.ball.pos = Vec3::from_milli(half_len - kick_x_back + 350, 0, 0);
            s.execute_kick(TeamSide::Home, 4, BTN_SHOOT, charge, false, false, aim);
            s
        };
        let fwd = Vec2::new(Fp::ONE, Fp::ZERO);
        let half_len_of = |s: &MatchSimulation| s.state.format.half_length();
        let ghw = kick_lab(8104).state.format.goal_half_width();

        // Neutral stick, Assisted: far corner away from the GK.
        for gk_y in [900_i64, -900] {
            let s = shoot(AssistLevel::Assisted, 30, fwd, gk_y, 12_000);
            let (y, _) = fly_ball_to_x(&s, half_len_of(&s));
            assert!(
                y.mul(Fp::from_int(gk_y.signum() as i32)) < -ghw.mul(Fp::from_milli(250)),
                "assisted neutral shot must go to the corner away from GK (gk_y={gk_y}, y={y:?})"
            );
            assert!(y.abs() < ghw, "assisted neutral shot stays inside the posts ({y:?})");
        }

        // Wide diagonal aim: Manual raw > Semi blend > Assisted inside the frame.
        let diag = Vec2::from_milli(780, 625).normalize_or_zero();
        let y_at = |a: AssistLevel| {
            let s = shoot(a, 30, diag, 0, 12_000);
            fly_ball_to_x(&s, half_len_of(&s)).0
        };
        let (ym, ys, ya) = (y_at(AssistLevel::Manual), y_at(AssistLevel::Semi), y_at(AssistLevel::Assisted));
        assert!(ym > ys + Fp::from_milli(1_000) && ys > ya + Fp::from_milli(500), "blend order (m={ym:?}, s={ys:?}, a={ya:?})");
        assert!(ya.abs() < ghw, "Assisted keeps the shot on frame ({ya:?})");

        // Tuned overcharge: 83% stays under the bar, the red zone rises monotonically, 100% balloons over it.
        for assist in [AssistLevel::Assisted, AssistLevel::Manual] {
            for back in [11_000_i64, 18_000] {
                let z_at = |c: u16| {
                    let s = shoot(assist, c, fwd, 2_600, back);
                    fly_ball_to_x(&s, half_len_of(&s)).1
                };
                let gh = kick_lab(8104).state.format.goal_height();
                let (z83, z92, z100) = (z_at(45), z_at(50), z_at(SHOT_CHARGE_TICKS));
                assert!(z83 < gh, "{assist:?} {back}mm: 83% bar must stay under the bar (z={z83:?})");
                assert!(z92 > z83 && z100 > z92, "{assist:?} {back}mm: overcharge must rise monotonically ({z83:?},{z92:?},{z100:?})");
                assert!(
                    z100 > gh + Fp::from_milli(400),
                    "{assist:?} {back}mm: full red bar must balloon over the bar (z={z100:?})"
                );
            }
        }
    }

    #[test]
    fn kick_solvers_match_the_ball_stepper() {
        // Ground pass: launch speed arrives at the requested speed after exactly `d` metres.
        for d_mm in [3_000_i64, 8_000, 15_000, 25_000, 35_000] {
            for va_mm in [5_200_i64, 10_000, 15_200] {
                let v0 = solve_ground_pass_speed(Fp::from_milli(d_mm), Fp::from_milli(va_mm));
                let mut pos = Vec3::ZERO;
                let mut vel = Vec3::new(v0, Fp::ZERO, Fp::ZERO);
                let (mut ss, mut st) = (Fp::ZERO, Fp::ZERO);
                while pos.x < Fp::from_milli(d_mm) && vel.x > Fp::ZERO {
                    step_free_ball_kinematics(&mut pos, &mut vel, &mut ss, &mut st);
                }
                assert!(
                    (vel.x - Fp::from_milli(va_mm)).abs() < Fp::from_milli(120),
                    "ground pass d={d_mm} va={va_mm}: arrived at {:?}",
                    vel.x
                );
            }
        }
        // Lob / cross: downrange distance and height after the requested flight time.
        for (d_mm, t_ms, spin) in [(14_000_i64, 1_250_i64, -2_200_i64), (24_000, 1_600, -1_750), (30_000, 1_500, -1_250)] {
            let (vxy, vz) = solve_ballistic_lob_launch(
                Fp::from_milli(d_mm),
                Fp::ZERO,
                Fp::from_milli(280),
                Fp::from_milli(t_ms),
                Fp::from_milli(spin),
            );
            let mut pos = Vec3::ZERO;
            let mut vel = Vec3::new(vxy, Fp::ZERO, vz);
            let (mut ss, mut st) = (Fp::ZERO, Fp::from_milli(spin));
            for _ in 0..((t_ms * 60 + 500) / 1_000) {
                step_free_ball_kinematics(&mut pos, &mut vel, &mut ss, &mut st);
            }
            assert!(
                (pos.x - Fp::from_milli(d_mm)).abs() < Fp::from_milli(400)
                    && (pos.z - Fp::from_milli(280)).abs() < Fp::from_milli(300),
                "lob d={d_mm}: at t the ball is at x={:?} z={:?}",
                pos.x,
                pos.z
            );
        }
    }

    #[test]
    fn analog_sprint_half_throttle_and_stick_magnitude_scale_speed() {
        let speed = |mx: i8, btns: u16, raw: u8| -> Fp {
            let mut s = kick_lab(8105);
            place(&mut s, 0, 1, -14_000, 0);
            s.state.ball.pos = Vec3::from_milli(20_000, 12_000, 0);
            let res = InputFrame::encode_gameplay_reserved(AutoSwitchMode::Manual, raw);
            for _ in 0..60 {
                s.tick(&[
                    InputFrame {
                        move_x: mx,
                        buttons: btns,
                        reserved: res,
                        ..InputFrame::IDLE
                    },
                    InputFrame::IDLE,
                ]);
            }
            s.state().players[0][1].vel.len()
        };
        let jog = speed(127, 0, 0);
        let half = speed(127, BTN_SPRINT, 64);
        let full = speed(127, BTN_SPRINT, 127);
        assert!(
            half > jog + Fp::from_milli(300) && half < full - Fp::from_milli(300),
            "50% analog sprint must sit strictly between jog and full sprint (jog={jog:?}, half={half:?}, full={full:?})"
        );
        let walk = speed(45, 0, 0);
        assert!(
            walk < jog.mul(Fp::from_milli(450)) && walk > Fp::from_milli(800),
            "360 deg analog stick magnitude scales speed (walk={walk:?}, jog={jog:?})"
        );
    }

    #[test]
    fn jockey_strafes_slower_facing_ball_and_teammate_contain_stamina_cools_down() {
        // Jockey (LT) off the ball: reduced top speed while facing the ball.
        let run = |btns: u16| -> (Fp, u16, Vec2, Vec2) {
            let mut s = kick_lab(8106);
            s.state.controlled_idx = [2, 1];
            place(&mut s, 0, 2, 0, 0);
            s.state.ball.owner = Some((TeamSide::Home, 2));
            s.state.ball.pos = Vec3::from_milli(320, 0, 0);
            place(&mut s, 1, 1, 4_000, 0);
            for _ in 0..40 {
                s.tick(&[InputFrame::IDLE, hold(btns, 0, 127)]);
            }
            let p = &s.state().players[1][1];
            (p.vel.len(), p.facing_bam, p.pos, s.state().ball.pos.xy())
        };
        let (free_spd, _, _, _) = run(0);
        let (jockey_spd, jockey_face, jpos, ball) = run(BTN_JOCKEY);
        assert!(
            jockey_spd < free_spd.mul(Fp::from_milli(900)),
            "jockey must be slower than a normal run (jockey={jockey_spd:?}, free={free_spd:?})"
        );
        let to_ball = (ball - jpos).to_bam();
        assert!(
            angle_diff_bam(jockey_face, to_ball).unsigned_abs() < 6_000,
            "jockeying defender keeps facing the ball while strafing"
        );

        // Teammate Contain stamina: depletes -> 2.5 s cooldown -> another presser takes over -> recovers.
        let mut s = kick_lab(8106);
        s.state.controlled_idx = [2, 3];
        place(&mut s, 0, 2, 6_000, 0);
        s.state.ball.owner = Some((TeamSide::Home, 2));
        s.state.ball.pos = Vec3::from_milli(6_320, 0, 0);
        place(&mut s, 1, 3, 12_000, 8_000);
        place(&mut s, 1, 1, 10_500, 500);
        place(&mut s, 1, 2, 13_000, -3_000);
        s.tick(&[InputFrame::IDLE, hold(BTN_TEAMMATE_CONTAIN, 0, 0)]);
        let first = s.state().teammate_contain_idx[1].expect("RB summons a second-man presser");
        s.state.players[1][first].contain_stamina = 3;
        for _ in 0..12 {
            s.tick(&[InputFrame::IDLE, hold(BTN_TEAMMATE_CONTAIN, 0, 0)]);
        }
        assert_eq!(s.state().players[1][first].contain_stamina, 0, "presser stamina drains while RB held");
        assert!(s.state().players[1][first].contain_cooldown > 100, "depleted presser enters cooldown");
        assert!(
            s.state().teammate_contain_idx[1].is_some_and(|i| i != first),
            "another teammate takes over the second-man press"
        );
        for _ in 0..200 {
            s.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        }
        assert_eq!(s.state().players[1][first].contain_cooldown, 0);
        assert!(s.state().players[1][first].contain_stamina > 0, "contain stamina regenerates after cooldown");
    }

    /// 11v11 open-play sim with every outfielder parked far from the centre circle (GKs stay home).
    /// One assisted shot by a person from 14 m straight in front of an empty goal: the target the
    /// neutral stick picks, and where the struck ball's own flight crosses the goal line.
    fn shot_crossing_from_14m(seed: u64, shooting: u8, finesse: bool) -> (Fp, Option<(Fp, Fp)>, bool) {
        let mut snap = FixtureSnapshot::sample_five_a_side(seed);
        snap.rules.home_controller = SideController::Human;
        snap.rules.away_controller = SideController::Human;
        let mut sim = MatchSimulation::new(&snap).expect("valid 5v5 snapshot");
        sim.state.phase = MatchPhase::OpenPlay;
        let half_len = sim.state.format.half_length().to_milli();
        sim.state.controlled_idx = [1, 1];
        for idx in 0..5 {
            sim.state.players[0][idx].pos = Vec2::from_milli(-20_000, -8_000 + idx as i64 * 4_000);
            sim.state.players[1][idx].pos = Vec2::from_milli(-10_000, -8_000 + idx as i64 * 4_000);
        }
        // Their keeper stands on his line, well off centre, so the neutral stick picks the far corner.
        sim.state.players[1][0].pos = Vec2::from_milli(half_len - 300, 1_500);
        sim.state.players[0][1].pos = Vec2::from_milli(half_len - 14_000, 0);
        sim.state.players[0][1].vel = Vec2::ZERO;
        sim.state.players[0][1].facing_bam = 0;
        sim.state.players[0][1].attributes.shooting = shooting;
        sim.state.players[0][1].action = PlayerActionState::Normal;
        sim.state.ball.owner = Some((TeamSide::Home, 1));
        sim.state.ball.pos = Vec3::from_milli(half_len - 13_650, 0, 0);
        sim.state.ball.vel = Vec3::ZERO;
        sim.state.prev_buttons = [0, 0];
        let buttons = if finesse { BTN_SHOOT | BTN_FINESSE } else { BTN_SHOOT };
        let hold = InputFrame { move_x: 127, aim_x: 127, buttons, ..InputFrame::IDLE };
        for _ in 0..6 {
            sim.tick(&[hold, InputFrame::IDLE]);
        }
        let on_before = sim.state.player_stats[0][1].shots_on_target;
        for _ in 0..12 {
            if sim.state.ball.owner.is_none() {
                break;
            }
            sim.tick(&[InputFrame { buttons: 0, ..hold }, InputFrame::IDLE]);
        }
        assert!(sim.state.ball.owner.is_none(), "the shot left the foot");
        let b = &sim.state.ball;
        let crossing =
            predict_goal_line_crossing(b.pos, b.vel, b.spin_side, b.spin_top, Fp::from_milli(half_len));
        let target = -sim.state.format.goal_half_width().mul(Fp::from_milli(660));
        (target, crossing, sim.state.player_stats[0][1].shots_on_target > on_before)
    }

    /// A curled shot is aimed off its target by its own bend, so with no error it arrives at the
    /// target; and the on-target credit follows the ball's real flight for every shot.
    #[test]
    fn curled_shot_arrives_at_its_target_and_credit_follows_the_flight() {
        for finesse in [false, true] {
            let (target, crossing, _) = shot_crossing_from_14m(7, 105, finesse);
            let (y, _) = crossing.expect("the shot reaches the goal line");
            let tol = if finesse { 250 } else { 1_100 }; // a driven shot swerves at random
            assert!(
                (y - target).abs() <= Fp::from_milli(tol),
                "finesse={finesse}: crosses at {y:?}, aimed at {target:?}"
            );
        }
        let goal_hw = FixtureSnapshot::sample_five_a_side(1).format.goal_half_width();
        let goal_h = FixtureSnapshot::sample_five_a_side(1).format.goal_height();
        for seed in 0..60 {
            let (_, crossing, credited) = shot_crossing_from_14m(seed, 84, seed % 2 == 0);
            let inside = crossing.is_some_and(|(y, z)| y.abs() <= goal_hw && z <= goal_h);
            assert_eq!(credited, inside, "seed {seed}: credit {credited}, flight inside the frame {inside}");
        }
    }

    /// A Shooting 84 driven shot from 14 m spreads about 200 mrad (2.8 m at the goal line): from
    /// an aim two thirds of the way to the post, between half and four fifths stay inside the posts
    /// (real unblocked shots from 11-16.5 m: 7 in 10), and a person's shot carries that error too.
    #[test]
    fn shot_error_is_an_angle_with_the_match_data_spread() {
        let n = 300_i64;
        let goal_hw = FixtureSnapshot::sample_five_a_side(1).format.goal_half_width().to_milli();
        let (mut sum, mut sum_sq, mut inside) = (0_i64, 0_i64, 0_i64);
        for seed in 0..n as u64 {
            let (target, crossing, _) = shot_crossing_from_14m(1_000 + seed, 84, false);
            let (y, _) = crossing.expect("the shot reaches the goal line");
            let miss = (y - target).to_milli();
            sum += miss;
            sum_sq += miss * miss;
            inside += i64::from(y.to_milli().abs() <= goal_hw);
        }
        let mean = sum / n;
        let sd = ((sum_sq / n - mean * mean) as f64).sqrt() as i64;
        assert!((2_300..=3_500).contains(&sd), "spread at the goal line {sd} mm (mean {mean} mm)");
        assert!(mean.abs() < 600, "the error is centred on the aim (mean {mean} mm)");
        assert!((50..=80).contains(&(inside * 100 / n)), "{inside} of {n} inside the posts");
    }

    fn aerial_test_sim(seed: u64) -> MatchSimulation {
        let mut snap = FixtureSnapshot::sample_eleven_a_side(seed);
        snap.rules.home_controller = SideController::Human;
        snap.rules.away_controller = SideController::Human;
        let mut sim = MatchSimulation::new(&snap).unwrap();
        sim.state.phase = MatchPhase::OpenPlay;
        for s in 0..2 {
            let n = sim.state.players[s].len();
            for idx in 1..n {
                let p = &mut sim.state.players[s][idx];
                let y_sign = if s == 0 { -1 } else { 1 };
                p.pos = Vec2::from_milli(-30_000 + (idx as i64) * 5_000, y_sign * 28_000);
                p.vel = Vec2::ZERO;
                p.z = Fp::ZERO;
                p.vz = Fp::ZERO;
                p.action = PlayerActionState::Normal;
            }
        }
        // Controlled players are the parked far-flank #10s (idle input = they just stand).
        sim.state.controlled_idx = [10, 10];
        sim.state.ball.owner = None;
        sim.state.ball.last_touch_team = Some(TeamSide::Home);
        sim.state.ball.last_touch_player = Some((TeamSide::Home, 10));
        sim
    }

    #[test]
    fn aerial_only_best_placed_contestant_per_team_jumps_for_a_high_ball() {
        let mut sim = aerial_test_sim(4_401);
        // Five players (3 Home, 2 Away) all within the OLD `1.35m` everyone-jumps radius of a high ball.
        let home_spots = [(4, -450, 0), (2, -950, 350), (3, -350, -950)];
        let away_spots = [(2, -750, -420), (3, -1_150, 520)];
        for &(idx, x, y) in &home_spots {
            sim.state.players[0][idx].pos = Vec2::from_milli(x, y);
        }
        for &(idx, x, y) in &away_spots {
            sim.state.players[1][idx].pos = Vec2::from_milli(x, y);
        }
        sim.state.ball.pos = Vec3::from_milli(0, 0, 2_250);
        sim.state.ball.vel = Vec3::from_milli(-2_200, 0, 0);

        let mut home_jumpers = [false; 11];
        let mut away_jumpers = [false; 11];
        let first_touch = sim.state.ball.last_touch_player;
        for _ in 0..30 {
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            for idx in 1..11 {
                home_jumpers[idx] |= sim.state().players[0][idx].z > Fp::ZERO;
                away_jumpers[idx] |= sim.state().players[1][idx].z > Fp::ZERO;
            }
            if sim.state().ball.last_touch_player != first_touch {
                break;
            }
        }
        let home_count = home_jumpers.iter().filter(|&&j| j).count();
        let away_count = away_jumpers.iter().filter(|&&j| j).count();
        assert_eq!(home_count, 1, "exactly ONE Home contestant may leap (got {home_jumpers:?})");
        assert!(home_jumpers[4], "the best-placed Home player (#4, under the ball) must be the one who leaps");
        assert!(away_count <= 1, "at most ONE Away contestant may leap (got {away_jumpers:?})");
        assert!(
            !home_jumpers[2] && !home_jumpers[3],
            "non-contestant teammates must stay grounded and keep positioning"
        );
    }

    #[test]
    fn aerial_no_rejump_within_landing_recovery() {
        let mut sim = aerial_test_sim(4_402);
        sim.state.players[0][2].pos = Vec2::ZERO;
        let hang_ball = |sim: &mut MatchSimulation| {
            sim.state.ball.owner = None;
            sim.state.ball.pos = Vec3::from_milli(350, 0, 2_150);
            sim.state.ball.vel = Vec3::ZERO;
            sim.state.ball.kicker_lockout = None;
            sim.state.ball.last_touch_team = Some(TeamSide::Home);
            sim.state.ball.last_touch_player = Some((TeamSide::Home, 10));
            sim.state.players[0][2].pos = Vec2::ZERO;
            sim.state.players[0][2].vel = Vec2::ZERO;
        };
        // 1. First leap happens, then the player lands.
        let mut took_off = false;
        let mut landed_at = None;
        for t in 0..90 {
            hang_ball(&mut sim);
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            let p = &sim.state().players[0][2];
            if p.z > Fp::ZERO {
                took_off = true;
            } else if took_off && p.vz == Fp::ZERO {
                landed_at = Some(t);
                break;
            }
        }
        assert!(took_off, "player under a hanging 2.15m ball must leap for it");
        let landed_at = landed_at.expect("player must land again");
        assert!(sim.state().players[0][2].jump_recover_ticks > 0, "landing must start a recovery window");

        // 2. Ball still hanging right above him: NO bunny-hop until the 0.7s recovery elapses.
        let mut rejump_tick = None;
        for t in 1..=80 {
            hang_ball(&mut sim);
            sim.state.players[0][2].action = PlayerActionState::Normal;
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            if sim.state().players[0][2].vz != Fp::ZERO {
                rejump_tick = Some(t);
                break;
            }
        }
        let rejump_tick = rejump_tick.expect("player may leap again once recovered");
        assert!(
            rejump_tick >= i32::from(AERIAL_JUMP_RECOVER_TICKS) - 2,
            "no re-jump within the landing recovery window (landed at {landed_at}, re-jumped after {rejump_tick} ticks)"
        );
    }

    #[test]
    fn aerial_no_jump_for_chest_height_or_dropping_ball() {
        // (ball_z_mm, ball_vz_mm): a 1.3m ball, and a 1.65m ball already dropping onto the chest.
        for &(bz, bvz) in &[(1_300_i64, 0_i64), (1_650, -800)] {
            let mut sim = aerial_test_sim(4_403);
            sim.state.players[0][2].pos = Vec2::ZERO;
            sim.state.players[1][2].pos = Vec2::from_milli(-700, 300);
            sim.state.ball.pos = Vec3::from_milli(800, 0, bz);
            sim.state.ball.vel = Vec3::from_milli(-3_000, 0, bvz);
            for _ in 0..30 {
                sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
                for s in 0..2 {
                    for idx in 1..11 {
                        assert_eq!(
                            sim.state().players[s][idx].z,
                            Fp::ZERO,
                            "nobody may jump for a {bz}mm ball (vz {bvz}mm/s): side {s} #{idx} left the ground"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn aerial_midfield_airborne_contact_is_a_headed_pass_not_a_chest_trap() {
        let mut sim = aerial_test_sim(4_404);
        // Home #6 mid-leap at the halfway line meets the ball at forehead height.
        sim.state.players[0][6].pos = Vec2::ZERO;
        sim.state.players[0][6].z = Fp::from_milli(300);
        sim.state.players[0][6].vz = Fp::from_milli(400);
        // Forward teammate to nod it on to.
        sim.state.players[0][9].pos = Vec2::from_milli(
            12_000 * TeamSide::Home.attack_sign(sim.state.second_half_swapped()),
            2_000,
        );
        sim.state.ball.pos = Vec3::from_milli(150, 0, 1_700);
        sim.state.ball.vel = Vec3::from_milli(-2_000, 0, -300);
        for _ in 0..3 {
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            if sim.state().ball.last_touch_player == Some((TeamSide::Home, 6)) {
                break;
            }
        }
        assert_eq!(sim.state().ball.last_touch_player, Some((TeamSide::Home, 6)));
        assert!(sim.state().ball.owner.is_none(), "airborne midfield contact must HEAD the ball on, not trap it");
        assert_eq!(sim.state().players[0][6].recent_kick_kind, 1, "headed pass cue for the renderer");
        assert!(sim.state().ball.vel.xy().len() > Fp::from_milli(7_000));
    }

    #[test]
    fn aerial_attacking_header_speed_is_realistic_and_on_target_credit_matches_trajectory() {
        for seed in 0..6_u64 {
            let mut sim = aerial_test_sim(4_405 + seed);
            let att = TeamSide::Home.attack_sign(sim.state.second_half_swapped());
            let half_len = sim.state().format.half_length().to_milli();
            sim.state.players[0][9].pos = Vec2::from_milli(att * (half_len - 8_000), 600);
            sim.state.players[0][9].z = Fp::from_milli(320);
            sim.state.players[0][9].vz = Fp::from_milli(300);
            sim.state.ball.pos = Vec3::from_milli(att * (half_len - 8_000) - att * 150, 600, 1_750);
            sim.state.ball.vel = Vec3::from_milli(att * 2_000, 0, -300);
            for _ in 0..3 {
                sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
                if sim.state().ball.last_touch_player == Some((TeamSide::Home, 9)) {
                    break;
                }
            }
            assert_eq!(sim.state().ball.last_touch_player, Some((TeamSide::Home, 9)));
            let spd = sim.state().ball.vel.xy().len();
            assert!(
                spd >= Fp::from_milli(10_000) && spd <= Fp::from_milli(16_000),
                "attacking header must leave the head at 10..16 m/s (got {spd:?})"
            );
            let st = &sim.state().player_stats[0][9];
            assert_eq!(st.shots, 1);
            assert_eq!(
                st.shots_on_target,
                u16::from(sim.state().ball.pending_shot_on_target.is_some()),
                "shot-on-target credit must follow the predicted trajectory"
            );
        }
    }

    /// Round 5: no restart arrangement starts two players within the 0.81 m shell sum (except the
    /// free-kick wall, whose 0.58 m shoulder-to-shoulder spacing is deliberate), both right after
    /// the arrangement and while players walk to their marks.
    #[test]
    fn restart_placements_never_overlap() {
        fn min_dist(sim: &MatchSimulation) -> (Fp, String) {
            let st = sim.state();
            let wall: Vec<(usize, usize)> = match st.phase {
                MatchPhase::SetPiece {
                    kind: RestartKind::FreeKick,
                    team,
                    spot,
                    ..
                } => sim
                    .compute_free_kick_wall(RestartKind::FreeKick, team, spot)
                    .iter()
                    .map(|w| (team.opponent().index(), w.0))
                    .collect(),
                _ => Vec::new(),
            };
            let ids: Vec<(usize, usize)> = (0..2)
                .flat_map(|s| (0..st.players[s].len()).map(move |i| (s, i)))
                .filter(|&(s, i)| !st.players[s][i].sent_off)
                .collect();
            let mut best = (Fp::from_int(999), String::new());
            for a in 0..ids.len() {
                for b in (a + 1)..ids.len() {
                    if wall.contains(&ids[a]) && wall.contains(&ids[b]) {
                        continue;
                    }
                    let d = (st.players[ids[a].0][ids[a].1].pos - st.players[ids[b].0][ids[b].1].pos).len();
                    if d < best.0 {
                        best = (d, format!("{:?}-{:?} in {:?}", ids[a], ids[b], st.phase));
                    }
                }
            }
            best
        }
        let body_sum = Fp::from_milli(810);
        for eleven in [false, true] {
            for seed in 1..=3_u64 {
                let mut snap = if eleven {
                    FixtureSnapshot::sample_eleven_a_side(seed)
                } else {
                    FixtureSnapshot::sample_five_a_side(seed)
                };
                snap.rules.home_controller = SideController::Human;
                snap.rules.away_controller = SideController::Human;
                let base = MatchSimulation::new(&snap).unwrap();
                let hl = base.state().format.half_length().to_milli();
                let hw = base.state().format.half_width().to_milli();
                let pen = if eleven { 11_000 } else { 6_000 };
                let mut cases: Vec<(Option<RestartKind>, TeamSide, Vec2)> = Vec::new();
                for team in [TeamSide::Home, TeamSide::Away] {
                    cases.push((None, team, Vec2::ZERO));
                    for sx in [-1_i64, 1] {
                        for sy in [-1_i64, 1] {
                            cases.push((Some(RestartKind::CornerKick), team, Vec2::from_milli(sx * (hl - 500), sy * (hw - 500))));
                            cases.push((Some(RestartKind::ThrowIn), team, Vec2::from_milli(sx * hl / 3, sy * hw)));
                            cases.push((Some(RestartKind::ThrowIn), team, Vec2::from_milli(sx * (hl - 3_000), sy * hw)));
                        }
                        cases.push((Some(RestartKind::GoalKick), team, Vec2::from_milli(sx * (hl - 4_200), 0)));
                        cases.push((Some(RestartKind::PenaltyKick), team, Vec2::from_milli(sx * (hl - pen), 0)));
                        for (fx, fy) in [(hl / 2, 0), (hl - 18_000, 4_000), (hl / 4, -hw / 2), (hl - 25_000, 0)] {
                            cases.push((Some(RestartKind::FreeKick), team, Vec2::from_milli(sx * fx, fy)));
                        }
                    }
                }
                for (kind, team, spot) in cases {
                    let mut sim = base.clone();
                    match kind {
                        None => sim.arrange_kickoff(team),
                        Some(k) => sim.setup_set_piece(k, team, spot),
                    }
                    let (d, who) = min_dist(&sim);
                    assert!(d >= body_sum, "{kind:?} {spot:?} eleven={eleven} seed {seed}: {who} at {} mm", d.to_milli());
                    for _ in 0..90 {
                        if !matches!(sim.state().phase, MatchPhase::SetPiece { .. } | MatchPhase::KickOff { .. }) {
                            break;
                        }
                        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
                        if !matches!(sim.state().phase, MatchPhase::SetPiece { .. } | MatchPhase::KickOff { .. }) {
                            break;
                        }
                        let (d, who) = min_dist(&sim);
                        assert!(d >= body_sum, "walking {kind:?} {spot:?} eleven={eleven} seed {seed}: {who} at {} mm", d.to_milli());
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod gk_deflection_tests {
    use super::*;
    use crate::config::SideController;

    /// A keeper deflection planned into the central channel (or the goal) is turned until it is
    /// safe: never in, never at rest within 6 m in front of goal between the posts.
    #[test]
    fn unsafe_deflections_are_steered_toward_the_touchline() {
        let mut snap = FixtureSnapshot::sample_five_a_side(7);
        snap.rules.home_controller = SideController::Human;
        snap.rules.away_controller = SideController::Human;
        let sim = MatchSimulation::new(&snap).expect("valid snapshot");
        let side = TeamSide::Home;
        let into = side.attack_sign(sim.state.second_half_swapped());
        let gx = -into * sim.state.format.half_length().to_milli();
        let from = Vec3::from_milli(gx + into * 1_500, 0, 300);
        // Soft push straight out: rests about 3 m in front of goal, dead centre.
        let soft = Vec3::from_milli(into * 3_000, 0, 0);
        assert!(!sim.gk_deflection_is_safe(side, from, soft));
        let steered = sim.steer_gk_deflection(side, from, soft);
        assert!(sim.gk_deflection_is_safe(side, from, steered), "{steered:?}");
        // Back toward the goal mouth: never into the goal.
        let back = Vec3::from_milli(-into * 6_000, 0, 200);
        assert!(!sim.gk_deflection_is_safe(side, from, back));
        let steered = sim.steer_gk_deflection(side, from, back);
        assert!(sim.gk_deflection_is_safe(side, from, steered), "{steered:?}");
    }
}
