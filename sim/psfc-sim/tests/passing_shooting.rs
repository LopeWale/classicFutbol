//! Receiving a pass and taking a chance (`docs/passing-and-shooting.md`).
//!
//! - An uncontested receiver settles to take the ball: before the receive rule every receiver
//!   sprinted onto the pass (6-9 m/s at the touch) and the ball popped off him in up to 38% of
//!   passes. Once on the ball's line he stays there (the controlled receiver's move assist used to
//!   pull him off it and back head-on into the ball).
//! - A receiver already running with the pass takes it in his stride (FIFA 11) instead of braking
//!   to a stop on the line.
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

/// The settled receiver does not leave the ball's line while the ball rolls to him: once within
/// 0.5 m of where he settles, he never moves more than 0.3 m from it before the touch.
#[test]
fn settled_receiver_stays_on_the_line() {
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
    let mut settled_at: Option<Vec2> = None;
    let mut worst = 0.0_f64;
    for _ in 0..180 {
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        let st = sim.state();
        if st.ball.owner == Some((TeamSide::Home, 6)) {
            break;
        }
        let p = &st.players[0][6];
        match settled_at {
            None if f(p.vel.len()) < 0.1 && st.tick > 10 => settled_at = Some(p.pos),
            Some(at) => worst = worst.max(f(p.pos.dist(at))),
            None => {}
        }
    }
    assert!(settled_at.is_some(), "the receiver never settled");
    assert!(worst < 0.3, "the settled receiver moved {worst:.2} m off his spot before the touch");
    assert_eq!(sim.state().ball.owner, Some((TeamSide::Home, 6)), "the receiver controls the pass");
}

/// A runner going forward at 6 m/s, a 14 m/s through ball played into his path from 5 m behind
/// (it catches him in about 0.7 s): he takes it in his stride (still running forward at the touch,
/// never turning back toward it) and keeps it.
#[test]
fn running_receiver_takes_the_ball_in_stride() {
    let mut sim = cleared_pitch(CpuDifficulty::Professional);
    edit(&mut sim, |st| {
        st.players[0][4].pos = Vec2::from_milli(-12_000, 2_000);
        st.players[0][9].pos = Vec2::from_milli(-4_000, 0);
        st.players[0][9].vel = Vec2::from_milli(6_000, 0);
        st.players[0][9].facing_bam = 0;
        st.ball.owner = None;
        st.ball.pos = Vec3::from_milli(-9_000, 1_000, 0);
        st.ball.vel = Vec3::from_milli(14_000, -1_000, 0);
        st.ball.pass_in_flight = Some(PassInFlight {
            team: TeamSide::Home,
            passer_idx: 4,
            passer_id: st.players[0][4].footballer_id.clone(),
            passer_name: String::new(),
            intended_receiver_idx: 9,
            target_pos: Vec2::from_milli(8_000, 0),
            launched_tick: st.tick,
            receiver_was_offside: false,
        });
        st.ball.last_touch_team = Some(TeamSide::Home);
        st.ball.last_touch_player = Some((TeamSide::Home, 4));
    });
    let mut touch_vel = None;
    let mut min_forward = f64::MAX;
    for _ in 0..240 {
        let before = sim.state().players[0][9].vel;
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        if sim.state().ball.owner == Some((TeamSide::Home, 9)) {
            touch_vel = Some(before);
            break;
        }
        assert!(sim.state().ball.owner.is_none(), "someone else took the pass: {:?}", sim.state().ball.owner);
        min_forward = min_forward.min(f(sim.state().players[0][9].vel.x));
    }
    let v = touch_vel.expect("the runner controls the through ball");
    assert!(f(v.x) > 2.5, "runner at {:.1} m/s forward at the touch (should take it in stride)", f(v.x));
    assert!(min_forward > 0.0, "the runner turned back toward the ball ({min_forward:.1} m/s forward)");
    for _ in 0..30 {
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
    }
    assert_eq!(sim.state().ball.owner.map(|(s, _)| s), Some(TeamSide::Home), "the touch kept the ball");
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
