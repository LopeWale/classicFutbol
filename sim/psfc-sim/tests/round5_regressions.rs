//! Regression tests for the two round-5 complaints: a grounded keeper lying through a dead-ball
//! get-up budget while a live rebound sat next to him, and the contact contest acting on the
//! human-controlled player (jostle lock, carrier displacement, contact stumbles).

use psfc_sim::avoidance::{absorbed_share, Body};
use psfc_sim::sim::{SCRAMBLE_BALL_RANGE_MM, SCRAMBLE_GETUP_TICKS};
use psfc_sim::{
    CpuDifficulty, FixtureSnapshot, Fp, InputFrame, MatchPhase, MatchSimulation, MatchState,
    PlayerActionState, SideController, TeamSide, Vec2, Vec3, DIVE_GROUND_TICKS, DIVE_KIND_FULL,
    DIVE_TOTAL_TICKS, GETUP_TOTAL_TICKS,
};

const HOME: usize = 0;
const AWAY: usize = 1;

fn edit(sim: &mut MatchSimulation, f: impl FnOnce(&mut MatchState)) {
    let mut st: MatchState = serde_json::from_slice(&sim.save_state().unwrap()).unwrap();
    f(&mut st);
    sim.load_state(&serde_json::to_vec(&st).unwrap()).unwrap();
}

/// Open-play lab with every outfielder parked in the away half and the HOME keeper on his line,
/// lying on the turf at the ground-contact edge of a full-extension dive.
fn grounded_keeper_lab(ball_dx_mm: i64, keeper_holds: bool) -> MatchSimulation {
    let mut snap = FixtureSnapshot::sample_five_a_side(4_242);
    snap.rules.home_controller = SideController::Human;
    snap.rules.away_controller = SideController::Human;
    let mut sim = MatchSimulation::new(&snap).unwrap();
    edit(&mut sim, |st| {
        st.phase = MatchPhase::OpenPlay;
        let hl = st.format.half_length().to_milli();
        let n = st.players[HOME].len();
        for side in [HOME, AWAY] {
            for idx in 1..n {
                let p = &mut st.players[side][idx];
                p.pos = Vec2::from_milli(hl - 4_000 - (idx as i64) * 600, -12_000 + (idx as i64) * 2_200);
                p.vel = Vec2::ZERO;
                p.action = PlayerActionState::Normal;
            }
        }
        let gk_x = -hl + 1_200;
        let k = DIVE_KIND_FULL as usize;
        let gk = &mut st.players[HOME][0];
        gk.pos = Vec2::from_milli(gk_x, 0);
        gk.vel = Vec2::ZERO;
        gk.z = Fp::ZERO;
        gk.vz = Fp::ZERO;
        gk.action = PlayerActionState::Diving {
            ticks_left: DIVE_TOTAL_TICKS[k] - DIVE_GROUND_TICKS[k],
            dir: Vec2::from_milli(0, 1_000),
            kind: DIVE_KIND_FULL,
            burst_mm_s: 0,
            takeoff_vz_mm_s: 0,
        };
        st.players[AWAY][0].pos = Vec2::from_milli(hl - 1_200, 0);
        st.ball.pos = Vec3::from_milli(gk_x + ball_dx_mm, 0, 0);
        st.ball.vel = Vec3::ZERO;
        st.ball.owner = if keeper_holds { Some((TeamSide::Home, 0)) } else { None };
        st.ball.gk_hold_ticks = if keeper_holds { 105 } else { 0 };
        st.ball.shot_launched_tick = 0;
        st.ball.pass_in_flight = None;
        st.ball.last_touch_team = None;
        st.ball.last_touch_player = None;
        st.restart_touch_state = None;
    });
    sim
}

fn ticks_until_normal(sim: &mut MatchSimulation, max: u32) -> u32 {
    for t in 1..=max {
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        if matches!(sim.state().players[HOME][0].action, PlayerActionState::Normal) {
            return t;
        }
    }
    max + 1
}

#[test]
fn grounded_keeper_scrambles_up_for_a_live_rebound() {
    let k = DIVE_KIND_FULL as usize;
    // Live ball 2.5 m away: slide cut, get-up capped at the reflex table.
    let mut sim = grounded_keeper_lab(2_500, false);
    let t = ticks_until_normal(&mut sim, 400);
    let budget = u32::from(SCRAMBLE_GETUP_TICKS) + 8;
    assert!(t <= budget, "scramble took {t} ticks, budget {budget}");
    // Ball in his hands: the full dead-ball budget applies (rest of the slide + GettingUp).
    let mut held = grounded_keeper_lab(400, true);
    let t_held = ticks_until_normal(&mut held, 400);
    let full = u32::from(DIVE_TOTAL_TICKS[k] - DIVE_GROUND_TICKS[k]) + u32::from(GETUP_TOTAL_TICKS[k]);
    assert!(t_held + 2 >= full, "held-ball get-up took {t_held} ticks, expected about {full}");
    // Ball live but out of scramble range: full budget as well.
    let mut far = grounded_keeper_lab(SCRAMBLE_BALL_RANGE_MM + 2_000, false);
    let t_far = ticks_until_normal(&mut far, 400);
    assert!(t_far + 2 >= full, "far-ball get-up took {t_far} ticks, expected about {full}");
}

#[test]
fn human_controlled_player_is_never_jostle_locked_or_stumbled_by_contact() {
    let mut snap = FixtureSnapshot::sample_five_a_side(11);
    snap.rules.half_duration_ticks = 4 * 60 * 60;
    snap.rules.home_controller = SideController::Human;
    snap.rules.away_controller = SideController::Cpu(CpuDifficulty::Hard);
    let mut sim = MatchSimulation::new(&snap).unwrap();
    let mut cpu_jostles = 0u32;
    for t in 0..9_000u32 {
        // Run the controlled player around the pitch so he meets CPU bodies side by side.
        let phase = (t / 240) % 4;
        let (mx, my): (i8, i8) = match phase {
            0 => (100, 0),
            1 => (70, 70),
            2 => (-100, 0),
            _ => (0, -100),
        };
        let human = InputFrame {
            move_x: mx,
            move_y: my,
            ..InputFrame::IDLE
        };
        sim.tick(&[human, InputFrame::IDLE]);
        let st = sim.state();
        let ctrl = st.controlled_idx[HOME];
        let p = &st.players[HOME][ctrl];
        assert_eq!(p.jostle_partner, 0, "tick {t}: human player {ctrl} locked in a jostle");
        assert!(
            !matches!(p.action, PlayerActionState::Stumbled { .. }),
            "tick {t}: human player {ctrl} stumbled from contact"
        );
        for side in [HOME, AWAY] {
            for (i, q) in st.players[side].iter().enumerate() {
                if side == HOME && i == ctrl {
                    continue;
                }
                let partner = q.jostle_partner as usize;
                if partner > 0 {
                    cpu_jostles += 1;
                    let stride = st.players[0].len().max(st.players[1].len());
                    assert_ne!(partner - 1, ctrl, "tick {t}: a CPU body is jostling the human player");
                    let _ = stride;
                }
            }
        }
        if matches!(st.phase, MatchPhase::FullTime) {
            break;
        }
    }
    let _ = cpu_jostles;
}

#[test]
fn pinned_human_carrier_takes_no_core_displacement() {
    let carrier = Body {
        pinned: true,
        human: true,
        carrier: true,
        ..Default::default()
    };
    let defender = Body::default();
    assert_eq!(absorbed_share(&carrier, &defender), Fp::ZERO);
    assert_eq!(absorbed_share(&defender, &carrier), Fp::ONE);
}
