//! Receiving a pass and taking a chance (`docs/passing-and-shooting.md`).
//!
//! - An uncontested receiver settles to take the ball: before the receive rule every receiver
//!   sprinted onto the pass (6-9 m/s at the touch) and the ball popped off him in up to 38% of
//!   passes.
//! - A pressed carrier in range with no pass shoots instead of carrying the ball at goal ("use it
//!   or lose it"): before it, the top levels kept the ball below the chance gate until it was lost.

use psfc_sim::{
    CpuDifficulty, FixtureSnapshot, InputFrame, MatchEventType, MatchPhase, MatchSimulation, MatchState, SideController,
    TeamSide, Vec2, Vec3,
};
use psfc_sim::state::PassInFlight;

fn edit(sim: &mut MatchSimulation, func: impl FnOnce(&mut MatchState)) {
    let mut st: MatchState = serde_json::from_slice(&sim.save_state().unwrap()).unwrap();
    func(&mut st);
    sim.load_state(&serde_json::to_vec(&st).unwrap()).unwrap();
}

fn f(v: psfc_sim::Fp) -> f64 {
    v.to_milli() as f64 / 1_000.0
}

/// 11v11 CPU Professional in open play, home attacking +x, every outfielder moved out of the way:
/// home in its own half, away deep in its own half, keepers on their lines.
fn cleared_pitch(level: CpuDifficulty) -> MatchSimulation {
    let mut snap = FixtureSnapshot::sample_eleven_a_side(7);
    snap.rules.home_controller = SideController::Cpu(level);
    snap.rules.away_controller = SideController::Cpu(level);
    let mut sim = MatchSimulation::new(&snap).unwrap();
    edit(&mut sim, |st| {
        st.phase = MatchPhase::OpenPlay;
        for side in 0..2 {
            let n = st.players[side].len();
            for idx in 0..n {
                let p = &mut st.players[side][idx];
                p.vel = Vec2::ZERO;
                p.action = psfc_sim::PlayerActionState::Normal;
                let (x, y) = if idx == 0 {
                    (if side == 0 { -51_000 } else { 51_000 }, 0)
                } else if side == 0 {
                    (-30_000 + (idx as i64) * 1_000, -25_000 + (idx as i64) * 4_500)
                } else {
                    (40_000, -25_000 + (idx as i64) * 4_500)
                };
                p.pos = Vec2::from_milli(x, y);
            }
        }
    });
    sim
}

/// An uncontested 11 m/s ground pass across the middle: the receiver takes it nearly standing and
/// keeps it (no pop off the first touch).
#[test]
fn uncontested_pass_is_received_cleanly() {
    let mut sim = cleared_pitch(CpuDifficulty::Professional);
    edit(&mut sim, |st| {
        st.players[0][4].pos = Vec2::from_milli(0, -6_000);
        st.players[0][6].pos = Vec2::from_milli(0, 9_000);
        st.ball.owner = None;
        st.ball.pos = Vec3::from_milli(0, -5_400, 0);
        st.ball.vel = Vec3::from_milli(0, 11_000, 0);
        st.ball.pass_in_flight = Some(PassInFlight {
            team: TeamSide::Home,
            passer_idx: 4,
            passer_id: st.players[0][4].footballer_id.clone(),
            passer_name: String::new(),
            intended_receiver_idx: 6,
            target_pos: Vec2::from_milli(0, 9_000),
            launched_tick: st.tick,
            receiver_was_offside: false,
        });
        st.ball.last_touch_team = Some(TeamSide::Home);
        st.ball.last_touch_player = Some((TeamSide::Home, 4));
    });
    let mut received = None;
    for _ in 0..180 {
        let before = sim.state().players[0][6].vel;
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        if sim.state().ball.owner == Some((TeamSide::Home, 6)) {
            received = Some(f(before.len()));
            break;
        }
        assert!(sim.state().ball.owner.is_none(), "someone else took the pass: {:?}", sim.state().ball.owner);
    }
    let speed = received.expect("the receiver controls the pass");
    assert!(speed < 3.0, "receiver at {speed:.1} m/s at the touch (should have settled)");
}

/// A World Class carrier 14 m out, central, a defender 1.5 m goal-side, nobody to pass to: he
/// shoots within 1.5 s, and never carries the ball within 9 m of goal first.
#[test]
fn pressed_carrier_in_range_shoots() {
    let mut sim = cleared_pitch(CpuDifficulty::WorldClass);
    edit(&mut sim, |st| {
        let gx = f(st.format.half_length());
        let me = Vec2::from_milli(((gx - 14.0) * 1_000.0) as i64, 500);
        st.players[0][9].pos = me;
        st.players[1][4].pos = Vec2::from_milli(((gx - 12.5) * 1_000.0) as i64, 300);
        st.ball.owner = Some((TeamSide::Home, 9));
        st.ball.pos = Vec3::new(me.x, me.y, psfc_sim::Fp::ZERO);
        st.ball.vel = Vec3::ZERO;
        st.ball.pass_in_flight = None;
        st.controlled_idx[0] = 9;
    });
    let gx = f(sim.state().format.half_length());
    let mut shot = false;
    for _ in 0..90 {
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        if sim.drain_events().iter().any(|e| e.event_type == MatchEventType::Shot && e.team == TeamSide::Home) {
            shot = true;
            break;
        }
        let st = sim.state();
        if st.ball.owner == Some((TeamSide::Home, 9)) {
            let p = st.players[0][9].pos;
            let d = (gx - f(p.x)).hypot(f(p.y));
            assert!(d > 9.0, "carried the ball to {d:.1} m without shooting");
        }
        if st.ball.owner.is_some_and(|(s, _)| s == TeamSide::Away) {
            break;
        }
    }
    assert!(shot, "no shot within 1.5 s from 14 m with a defender on him");
}
