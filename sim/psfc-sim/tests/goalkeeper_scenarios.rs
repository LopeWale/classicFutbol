//! Goalkeeper scenario state machine: constructed-state scenario tests + CPU-vs-CPU behaviour metrics.
//!
//! All coordinates below are for the HOME keeper in the first half (own goal at `x = -half_length`).

use psfc_sim::ai::{decide_goalkeeper, goalkeeper_profile, goalkeeper_style, GkStyle};
use psfc_sim::{
    CpuDifficulty, FixtureSnapshot, Fp, GkScenario, InputFrame, MatchPhase, MatchSimulation,
    MatchState, PlayerActionState, SideController, TeamSide, Vec2, Vec3,
};

const HOME: usize = 0;
const AWAY: usize = 1;

fn edit(sim: &mut MatchSimulation, f: impl FnOnce(&mut MatchState)) {
    let mut st: MatchState = serde_json::from_slice(&sim.save_state().unwrap()).unwrap();
    f(&mut st);
    sim.load_state(&serde_json::to_vec(&st).unwrap()).unwrap();
}

/// Human-vs-human (idle inputs) open-play lab: every outfielder parked far up the pitch, both keepers on their line.
fn lab(eleven: bool) -> MatchSimulation {
    let mut snap = if eleven {
        FixtureSnapshot::sample_eleven_a_side(4_242)
    } else {
        FixtureSnapshot::sample_five_a_side(4_242)
    };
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
                // Park everyone deep in the AWAY half, spread across the width.
                p.pos = Vec2::from_milli(
                    hl - 4_000 - (idx as i64) * 600,
                    -12_000 + (idx as i64) * 2_200,
                );
                p.vel = Vec2::ZERO;
                p.action = PlayerActionState::Normal;
            }
        }
        st.players[HOME][0].pos = Vec2::from_milli(-hl + 1_200, 0);
        st.players[HOME][0].vel = Vec2::ZERO;
        st.players[AWAY][0].pos = Vec2::from_milli(hl - 1_200, 0);
        st.ball.owner = None;
        st.ball.vel = Vec3::ZERO;
        st.ball.shot_launched_tick = 0;
        st.ball.pass_in_flight = None;
        st.ball.last_touch_team = None;
        st.ball.last_touch_player = None;
        st.restart_touch_state = None;
    });
    sim
}

fn half_len_mm(sim: &MatchSimulation) -> i64 {
    sim.state().format.half_length().to_milli()
}

/// Keeper depth (mm) from the HOME goal line.
fn home_gk_depth(sim: &MatchSimulation) -> i64 {
    sim.state().players[HOME][0].pos.x.to_milli() + half_len_mm(sim)
}

fn idle(sim: &mut MatchSimulation, ticks: u32) {
    for _ in 0..ticks {
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
    }
}

fn home_scenario(sim: &MatchSimulation) -> GkScenario {
    sim.state().gk_brain[HOME].scenario
}

#[test]
fn style_and_profile_derivation() {
    let sim = lab(true);
    let st = sim.state();
    // Sample keepers: Lammens (82 gk / 81 pos / 56 pace) is a line keeper, Raya (88 / 87) commanding.
    assert_eq!(
        goalkeeper_style(&st.players[HOME][0].attributes),
        GkStyle::Line
    );
    assert_eq!(
        goalkeeper_style(&st.players[AWAY][0].attributes),
        GkStyle::Commanding
    );
    let mut a = st.players[HOME][0].attributes;
    a.positioning = 88;
    a.pace = 72;
    assert_eq!(goalkeeper_style(&a), GkStyle::Sweeper);

    let mut sim2 = lab(true);
    edit(&mut sim2, |st| {
        st.rules.home_controller = SideController::Cpu(CpuDifficulty::Amateur);
        st.rules.away_controller = SideController::Cpu(CpuDifficulty::WorldClass);
        st.players[AWAY][0].attributes = st.players[HOME][0].attributes;
    });
    let easy = goalkeeper_profile(sim2.state(), TeamSide::Home);
    let hard = goalkeeper_profile(sim2.state(), TeamSide::Away);
    assert!(easy.claim_margin_ticks > hard.claim_margin_ticks);
    assert!(easy.react_adjust_ticks > hard.react_adjust_ticks);
    assert!(easy.judgement_err_ticks > 0 && hard.judgement_err_ticks == 0);

}

/// The set depth is one rule: a sixth of the ball's distance between 1.0 and 2.75 m while the
/// ball is within shooting range, then up to the goal-area edge. Inside shooting range it does
/// not depend on the pitch.
#[test]
fn set_depth_is_a_fraction_of_the_ball_distance_and_the_same_on_every_pitch() {
    use psfc_sim::ai::gk_set_depth_mm;
    let five = lab(false).state().format.goal_area_depth_mm();
    let eleven = lab(true).state().format.goal_area_depth_mm();
    assert!(five < eleven);
    for d in (2_000..=25_000).step_by(500) {
        assert_eq!(gk_set_depth_mm(five, d), gk_set_depth_mm(eleven, d), "ball at {d} mm");
        let depth = gk_set_depth_mm(eleven, d);
        assert!((1_000..=2_750).contains(&depth), "ball at {d} mm: depth {depth} mm");
    }
    // 0.38 of the way to the ball, 2.75 m at most while the ball is within shooting range.
    assert_eq!(gk_set_depth_mm(eleven, 4_000), 1_520);
    assert_eq!(gk_set_depth_mm(eleven, 6_000), 2_280);
    assert_eq!(gk_set_depth_mm(eleven, 11_000), 2_750);
    assert_eq!(gk_set_depth_mm(eleven, 16_500), 2_750);
    assert_eq!(gk_set_depth_mm(eleven, 25_000), 2_750);
    // Close in he never stands nearer than a metre to the ball, nor shallower than a metre.
    assert_eq!(gk_set_depth_mm(eleven, 1_500), 1_000);
    // Far away he steps up, to 0.6 m inside the edge of his goal area at most.
    assert_eq!(gk_set_depth_mm(five, 60_000), five - 600);
    assert_eq!(gk_set_depth_mm(eleven, 60_000), eleven - 600);
    let mut last = 0;
    for d in (1_000..=70_000).step_by(250) {
        let depth = gk_set_depth_mm(eleven, d);
        assert!(depth >= last, "depth must not fall as the ball moves away ({d} mm)");
        last = depth;
    }
}

/// A keeper's Positioning no longer moves his set depth: the same ball, the same spot.
#[test]
fn set_position_does_not_depend_on_positioning() {
    let depth_for = |positioning: u8| {
        let mut sim = lab(true);
        let hl = half_len_mm(&sim);
        edit(&mut sim, |st| {
            st.players[HOME][0].attributes.positioning = positioning;
            st.controlled_idx = [1, 9];
            st.players[AWAY][9].pos = Vec2::from_milli(-hl + 20_000, 3_000);
            st.players[HOME][1].pos = Vec2::from_milli(-hl + 16_000, 2_400);
            st.ball.pos = Vec3::from_milli(-hl + 19_650, 3_000, 0);
            st.ball.owner = Some((TeamSide::Away, 9));
        });
        idle(&mut sim, 120);
        assert_eq!(home_scenario(&sim), GkScenario::Set);
        home_gk_depth(&sim)
    };
    let (poor, good) = (depth_for(45), depth_for(95));
    assert!((poor - good).abs() <= 150, "depth {poor} mm at 45, {good} mm at 95");
    assert!((2_300..=3_100).contains(&good), "set depth for a ball 20 m out: {good} mm");
}

/// From the shooter's wind-up the keeper stops where he is and stays stopped until the strike.
#[test]
fn keeper_sets_his_feet_on_the_shot_wind_up() {
    let shoot = InputFrame {
        buttons: psfc_sim::input::BTN_SHOOT,
        ..InputFrame::IDLE
    };
    for eleven in [false, true] {
        let mut sim = lab(eleven);
        let hl = half_len_mm(&sim);
        edit(&mut sim, |st| {
            st.controlled_idx = [1, 2];
            // The keeper starts on his line, well off his set point, so he is on the move.
            st.players[HOME][0].pos = Vec2::from_milli(-hl + 300, -2_500);
            st.players[AWAY][2].pos = Vec2::from_milli(-hl + 14_000, 4_000);
            st.players[AWAY][2].vel = Vec2::ZERO;
            st.players[AWAY][2].facing_bam = Vec2::new(Fp::from_int(-1), Fp::ZERO).to_bam();
            st.players[HOME][1].pos = Vec2::from_milli(-hl + 11_000, 3_200);
            st.ball.pos = Vec3::from_milli(-hl + 13_650, 4_000, 0);
            st.ball.owner = Some((TeamSide::Away, 2));
        });
        idle(&mut sim, 12);
        assert!(
            sim.state().players[HOME][0].vel.len() > Fp::from_milli(1_000),
            "the keeper must be moving to his set point before the wind-up"
        );
        assert!(!psfc_sim::ai::gk_shot_wind_up(sim.state(), TeamSide::Home));
        hold(&mut sim, shoot, 2);
        assert!(matches!(sim.state().players[AWAY][2].action, PlayerActionState::Charging { .. }));
        assert!(psfc_sim::ai::gk_shot_wind_up(sim.state(), TeamSide::Home));
        let (intent, _) = decide_goalkeeper(sim.state(), TeamSide::Home, false);
        assert_eq!(intent.move_dir, Vec2::ZERO, "no movement intent during the wind-up");
        assert!(!intent.sprint);
        // He brakes as hard as a body can (about 0.4 m/s a tick) and then stays stopped while
        // the wind-up lasts.
        let v0 = sim.state().players[HOME][0].vel.len().to_milli();
        hold(&mut sim, shoot, 6);
        let v6 = sim.state().players[HOME][0].vel.len().to_milli();
        assert!(v6 < (v0 - 6 * 330).max(300), "keeper at {v0} mm/s, {v6} mm/s six ticks later");
        hold(&mut sim, shoot, 12);
        let at = sim.state().players[HOME][0].pos;
        assert!(
            sim.state().players[HOME][0].vel.len() < Fp::from_milli(300),
            "keeper still at {} mm/s 20 ticks into the wind-up",
            sim.state().players[HOME][0].vel.len().to_milli()
        );
        hold(&mut sim, shoot, 10);
        if sim.state().ball.owner == Some((TeamSide::Away, 2)) {
            assert!(sim.state().players[HOME][0].pos.dist(at) < Fp::from_milli(100));
        }
    }
}

#[test]
fn keeper_stays_set_for_a_carrier_at_15m() {
    let mut sim = lab(false);
    let hl = half_len_mm(&sim);
    edit(&mut sim, |st| {
        // Away #2 (the controlled, idle player) holds the ball 15m out, slightly off centre.
        st.controlled_idx = [1, 2];
        st.players[AWAY][2].pos = Vec2::from_milli(-hl + 15_000, 2_000);
        st.players[AWAY][2].vel = Vec2::ZERO;
        st.ball.pos = Vec3::from_milli(-hl + 14_650, 2_000, 0);
        st.ball.owner = Some((TeamSide::Away, 2));
    });
    let (intent, brain) = decide_goalkeeper(sim.state(), TeamSide::Home, false);
    assert_eq!(brain.scenario, GkScenario::Set);
    assert!(!intent.sprint && intent.trigger_dive.is_none());

    let ga_mm = sim.state().format.penalty_box_depth_mm / 3;
    let mut max_depth = 0;
    for _ in 0..60 {
        idle(&mut sim, 1);
        if sim.state().ball.owner != Some((TeamSide::Away, 2)) {
            break;
        }
        assert!(
            !home_scenario(&sim).is_outward(),
            "{:?}",
            home_scenario(&sim)
        );
        max_depth = max_depth.max(home_gk_depth(&sim));
    }
    assert!(
        max_depth < ga_mm,
        "keeper must hold the set arc inside the goal area (depth {max_depth}mm)"
    );
    assert!(
        max_depth > 1_500,
        "keeper should step off the line to the set arc (depth {max_depth}mm)"
    );
}

#[test]
fn keeper_does_not_chase_a_loose_ball_an_attacker_reaches_first() {
    let mut sim = lab(false);
    let hl = half_len_mm(&sim);
    edit(&mut sim, |st| {
        st.controlled_idx = [1, 2];
        // Loose ball 7m out (inside the 5v5 box and inside the OLD 7.2m rush radius), attacker 0.9m away.
        st.ball.pos = Vec3::from_milli(-hl + 7_000, 500, 0);
        st.ball.vel = Vec3::from_milli(-400, 0, 0);
        st.ball.last_touch_team = Some(TeamSide::Away);
        st.players[AWAY][2].pos = Vec2::from_milli(-hl + 7_900, 600);
        st.players[AWAY][2].vel = Vec2::from_milli(-2_000, 0);
    });
    let (intent, brain) = decide_goalkeeper(sim.state(), TeamSide::Home, false);
    assert!(!brain.scenario.is_outward(), "{:?}", brain.scenario);
    assert!(!intent.sprint);
    let d0 = home_gk_depth(&sim);
    idle(&mut sim, 20);
    assert!(
        home_gk_depth(&sim) < d0 + 1_600,
        "keeper must not charge at a ball the attacker reaches first ({}mm -> {}mm)",
        d0,
        home_gk_depth(&sim)
    );
}

#[test]
fn keeper_collects_a_loose_ball_in_the_box_it_is_first_to() {
    let mut sim = lab(false);
    let hl = half_len_mm(&sim);
    edit(&mut sim, |st| {
        st.ball.pos = Vec3::from_milli(-hl + 6_000, -800, 0);
        st.ball.vel = Vec3::from_milli(-1_500, 0, 0);
        st.ball.last_touch_team = Some(TeamSide::Away);
        st.ball.last_touch_player = Some((TeamSide::Away, 3));
    });
    let (_, brain) = decide_goalkeeper(sim.state(), TeamSide::Home, false);
    assert_eq!(brain.scenario, GkScenario::Collect);
    let mut got_it = false;
    for _ in 0..90 {
        idle(&mut sim, 1);
        if sim.state().ball.owner == Some((TeamSide::Home, 0)) {
            got_it = true;
            break;
        }
    }
    assert!(
        got_it,
        "unchallenged loose ball in the box must be collected"
    );
}

#[test]
fn sweeper_keeper_sweeps_a_through_ball_it_clearly_reaches_first() {
    let mut sim = lab(true);
    let hl = half_len_mm(&sim);
    edit(&mut sim, |st| {
        // Sweeper profile (positioning 88, pace 74).
        st.players[HOME][0].attributes.positioning = 88;
        st.players[HOME][0].attributes.pace = 74;
        st.players[HOME][0].pos = Vec2::from_milli(-hl + 3_000, 0);
        st.controlled_idx = [1, 5];
        // Through ball played in behind: rolling toward goal from 24m and dying about 17m out, the
        // attacker 11m behind it. From his set depth the keeper cannot meet it inside the 84-tick
        // trajectory read, so he goes once the read shows where it comes to rest.
        st.ball.pos = Vec3::from_milli(-hl + 24_000, 2_000, 0);
        st.ball.vel = Vec3::from_milli(-6_200, -500, 0);
        st.ball.last_touch_team = Some(TeamSide::Away);
        st.ball.last_touch_player = Some((TeamSide::Away, 9));
        st.players[AWAY][9].pos = Vec2::from_milli(-hl + 35_000, 2_000);
        st.players[AWAY][9].vel = Vec2::from_milli(-5_000, 0);
    });
    let mut swept = false;
    let mut gk_first = false;
    for _ in 0..240 {
        idle(&mut sim, 1);
        swept |= home_scenario(&sim) == GkScenario::Sweep;
        let st = sim.state();
        if st.ball.last_touch_player == Some((TeamSide::Home, 0)) {
            gk_first = true;
            break;
        }
        if st.ball.last_touch_team == Some(TeamSide::Away) && st.ball.owner.is_some() {
            break;
        }
    }
    assert!(swept, "sweeper keeper must enter the Sweep scenario");
    assert!(
        gk_first,
        "sweeper keeper must reach the through ball before the attacker"
    );

    // The same ball against a line keeper outside his sweep radius: no sweep, he stays set.
    let mut sim = lab(true);
    edit(&mut sim, |st| {
        st.players[HOME][0].attributes.positioning = 60;
        st.players[HOME][0].attributes.pace = 50;
        st.players[HOME][0].pos = Vec2::from_milli(-hl + 3_000, 0);
        st.controlled_idx = [1, 9];
        st.ball.pos = Vec3::from_milli(-hl + 30_000, 4_000, 0);
        st.ball.vel = Vec3::from_milli(-6_000, -700, 0);
        st.ball.last_touch_team = Some(TeamSide::Away);
        st.players[AWAY][9].pos = Vec2::from_milli(-hl + 36_000, 4_000);
        st.players[AWAY][9].vel = Vec2::from_milli(-5_000, 0);
    });
    assert_eq!(
        goalkeeper_style(&sim.state().players[HOME][0].attributes),
        GkStyle::Line
    );
    let (_, brain) = decide_goalkeeper(sim.state(), TeamSide::Home, false);
    assert!(
        !matches!(brain.scenario, GkScenario::Sweep),
        "line keeper must not sweep beyond his radius ({:?})",
        brain.scenario
    );
}

/// High ball from the right wing aimed to drop at `(depth, y)`; returns the launch state edit.
fn cross_to(st: &mut MatchState, depth_mm: i64, y_mm: i64) {
    let hl = st.format.half_length().to_milli();
    // Launch 18m wide at the same depth; 1.0s flight -> vy = -(18 - y)/1.0 m/s; vz for a 1.0s parabola from 0.5m.
    st.ball.pos = Vec3::from_milli(-hl + depth_mm, 18_000, 500);
    st.ball.vel = Vec3::from_milli(0, -(18_000 - y_mm), 5_400);
    st.ball.last_touch_team = Some(TeamSide::Away);
    st.ball.last_touch_player = Some((TeamSide::Away, 7));
    st.ball.spin_side = Fp::ZERO;
    st.ball.spin_top = Fp::ZERO;
}

#[test]
fn keeper_claims_an_unchallenged_cross_in_the_six_yard_box() {
    let mut sim = lab(true);
    edit(&mut sim, |st| cross_to(st, 3_500, 800));
    let mut claimed_scenario = false;
    let mut got_it = false;
    for _ in 0..110 {
        idle(&mut sim, 1);
        if home_scenario(&sim) == GkScenario::CrossClaim {
            claimed_scenario = true;
        }
        if sim.state().ball.owner == Some((TeamSide::Home, 0))
            || sim.state().ball.last_touch_player == Some((TeamSide::Home, 0))
        {
            got_it = true;
            break;
        }
    }
    assert!(
        claimed_scenario,
        "unchallenged cross into the 6-yard box must be claimed"
    );
    assert!(got_it, "keeper must take the cross");
}

#[test]
fn keeper_holds_for_a_cross_to_the_penalty_spot_with_attackers_closer() {
    let mut sim = lab(true);
    let hl = half_len_mm(&sim);
    edit(&mut sim, |st| {
        cross_to(st, 11_000, 0);
        // Two attackers attacking the penalty spot.
        st.players[AWAY][9].pos = Vec2::from_milli(-hl + 11_800, 1_200);
        st.players[AWAY][10].pos = Vec2::from_milli(-hl + 12_200, -1_500);
        st.players[AWAY][9].vel = Vec2::ZERO;
        st.players[AWAY][10].vel = Vec2::ZERO;
        st.controlled_idx = [1, 9];
    });
    let mut max_depth = 0;
    for _ in 0..70 {
        idle(&mut sim, 1);
        let sc = home_scenario(&sim);
        assert!(
            sc != GkScenario::CrossClaim && sc != GkScenario::Sweep,
            "{sc:?}"
        );
        max_depth = max_depth.max(home_gk_depth(&sim));
        if sim.state().ball.pos.z < Fp::from_milli(300) {
            break;
        }
    }
    let ga_mm = sim.state().format.penalty_box_depth_mm / 3;
    assert!(
        max_depth < ga_mm,
        "keeper must not leave the 6-yard box for a contested penalty-spot cross ({max_depth}mm)"
    );
}

#[test]
fn one_v_one_advance_is_capped_and_holds_off_the_carrier() {
    let mut sim = lab(true);
    let hl = half_len_mm(&sim);
    let ga_mm = sim.state().format.goal_area_depth_mm();
    edit(&mut sim, |st| {
        st.controlled_idx = [1, 9];
        st.players[AWAY][9].pos = Vec2::from_milli(-hl + 14_000, 1_000);
        st.players[AWAY][9].vel = Vec2::ZERO;
        st.ball.pos = Vec3::from_milli(-hl + 13_650, 1_000, 0);
        st.ball.owner = Some((TeamSide::Away, 9));
    });
    let (_, brain) = decide_goalkeeper(sim.state(), TeamSide::Home, false);
    assert_eq!(brain.scenario, GkScenario::OneVOne);
    let mut dived = false;
    let mut max_depth = 0;
    for _ in 0..120 {
        idle(&mut sim, 1);
        if matches!(
            sim.state().players[HOME][0].action,
            PlayerActionState::Diving { .. }
        ) {
            dived = true;
        }
        max_depth = max_depth.max(home_gk_depth(&sim));
    }
    let st = sim.state();
    assert_eq!(
        st.ball.owner,
        Some((TeamSide::Away, 9)),
        "keeper must not lunge at the carrier"
    );
    assert!(!dived, "keeper must not dive before the shot");
    assert!(
        st.players[HOME][0].vel.len() < Fp::from_milli(1_200),
        "keeper must have decelerated"
    );
    // 0.38 of 13.7 m is 5.2 m: he narrows the angle but stays inside his goal area.
    let depth = home_gk_depth(&sim);
    assert!(
        (4_300..=ga_mm + 300).contains(&depth) && max_depth <= ga_mm + 300,
        "keeper must advance to about 0.38 of the carrier's distance, the goal-area edge at most (depth {depth} mm, max {max_depth} mm)"
    );

    // The carrier walks in to 8 m: the point 6 m short of him is now behind the keeper, who
    // holds his depth (he never retreats in the duel) and stays big.
    edit(&mut sim, |st| {
        st.players[AWAY][9].pos = Vec2::from_milli(-hl + 8_000, 1_000);
        st.ball.pos = Vec3::from_milli(-hl + 7_650, 1_000, 0);
    });
    idle(&mut sim, 60);
    let held = home_gk_depth(&sim);
    assert_eq!(home_scenario(&sim), GkScenario::OneVOne);
    assert!((held - depth).abs() <= 400, "keeper must hold his depth (was {depth} mm, now {held} mm)");

    // A carrier already close when the duel starts: the keeper does not come out at him.
    let mut near = lab(true);
    edit(&mut near, |st| {
        st.controlled_idx = [1, 9];
        st.players[AWAY][9].pos = Vec2::from_milli(-hl + 7_500, 1_000);
        st.players[AWAY][9].vel = Vec2::ZERO;
        st.ball.pos = Vec3::from_milli(-hl + 7_150, 1_000, 0);
        st.ball.owner = Some((TeamSide::Away, 9));
    });
    idle(&mut near, 90);
    let depth_near = home_gk_depth(&near);
    // He arrives at walking pace and keeps what he overshoots by (he does not back up in a duel).
    assert!(
        (2_300..=3_300).contains(&depth_near),
        "with the carrier 7 m out he stays at his set depth, 2.75 m (depth {depth_near} mm)"
    );

    // A defender recovering goal-side in the shooting lane aborts the 1v1.
    edit(&mut sim, |st| {
        st.players[HOME][1].pos = Vec2::from_milli(-hl + 7_000, 800);
        st.players[HOME][1].vel = Vec2::ZERO;
    });
    let (_, brain) = decide_goalkeeper(sim.state(), TeamSide::Home, false);
    assert!(
        !matches!(brain.scenario, GkScenario::OneVOne),
        "covering defender must abort the 1v1 ({:?})",
        brain.scenario
    );
}

#[test]
fn human_gk_rush_held_rushes_and_release_recovers() {
    let mut sim = lab(false);
    let hl = half_len_mm(&sim);
    edit(&mut sim, |st| {
        st.controlled_idx = [1, 2];
        st.players[AWAY][2].pos = Vec2::from_milli(-hl + 13_000, 0);
        st.players[AWAY][2].vel = Vec2::ZERO;
        st.ball.pos = Vec3::from_milli(-hl + 12_650, 0, 0);
        st.ball.owner = Some((TeamSide::Away, 2));
    });
    let rush = InputFrame {
        buttons: psfc_sim::BTN_GK_RUSH,
        ..InputFrame::IDLE
    };
    for _ in 0..40 {
        sim.tick(&[rush, InputFrame::IDLE]);
    }
    assert_eq!(home_scenario(&sim), GkScenario::HumanRush);
    let rushed = home_gk_depth(&sim);
    assert!(rushed > 5_000, "held GK rush must come out ({rushed}mm)");
    idle(&mut sim, 90);
    assert!(
        home_gk_depth(&sim) < rushed - 1_500,
        "released GK rush must recover toward the set position ({}mm)",
        home_gk_depth(&sim)
    );
}

#[test]
fn brain_is_hashed_and_old_saves_without_it_still_load() {
    let mut sim = lab(false);
    let h0 = sim.state_hash();
    edit(&mut sim, |st| st.gk_brain[HOME].commit_ticks = 7);
    assert_ne!(
        h0,
        sim.state_hash(),
        "goalkeeper brain must be part of the state hash"
    );

    let mut v: serde_json::Value = serde_json::from_slice(&sim.save_state().unwrap()).unwrap();
    v.as_object_mut().unwrap().remove("gk_brain");
    sim.load_state(&serde_json::to_vec(&v).unwrap()).unwrap();
    assert_eq!(sim.state().gk_brain[HOME].commit_ticks, 0);
}

// ---------------------------------------------------------------------------------------------
// CPU vs CPU behaviour metrics.
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Default, Clone, Copy)]
struct KeeperMetrics {
    open_ticks: u64,
    outside_box_ticks: u64,
    /// Leaving the 6-yard box (depth `box/3`, half width `goal/2 + box/3`) while moving toward the ball.
    rush_events: u64,
    /// Rush events after which the keeper touched the ball within 1.5s.
    rush_won: u64,
    scenario_switches: u64,
    /// Switches out of a scenario that lasted <= 4 ticks (tick-to-tick flicker).
    flicker_switches: u64,
    /// GK outward/inward velocity reversals (1 m/s dead-band).
    direction_flips: u64,
    goals_conceded: u64,
}

#[allow(clippy::too_many_lines)]
fn cpu_match_metrics(eleven: bool, seed: u64, half_ticks: u32) -> [KeeperMetrics; 2] {
    let mut snap = if eleven {
        FixtureSnapshot::sample_eleven_a_side(seed)
    } else {
        FixtureSnapshot::sample_five_a_side(seed)
    };
    snap.rules.half_duration_ticks = half_ticks;
    snap.rules.home_controller = SideController::Cpu(CpuDifficulty::WorldClass);
    snap.rules.away_controller = SideController::Cpu(CpuDifficulty::WorldClass);
    let mut sim = MatchSimulation::new(&snap).unwrap();
    let mut m = [KeeperMetrics::default(); 2];
    let mut in_ga = [true; 2];
    let mut dir_state = [0_i8; 2];
    let mut prev_sc = [GkScenario::Set; 2];
    let mut since = [0_u32; 2];
    let mut rush_open: [Option<u32>; 2] = [None; 2];
    for _ in 0..(half_ticks * 2 + 20_000) {
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        let st = sim.state();
        if matches!(st.phase, MatchPhase::FullTime) {
            break;
        }
        if !matches!(st.phase, MatchPhase::OpenPlay) {
            in_ga = [true; 2];
            continue;
        }
        for side in [TeamSide::Home, TeamSide::Away] {
            let s = side.index();
            let km = &mut m[s];
            km.open_ticks += 1;
            let sign = side.attack_sign(st.second_half_swapped());
            let goal_x = Fp::from_milli(-sign * st.format.half_length().to_milli());
            let gk = &st.players[s][0];
            let depth = (gk.pos.x - goal_x).abs();
            let box_d = st.format.penalty_box_depth();
            if depth > box_d || gk.pos.y.abs() > st.format.penalty_box_half_width() {
                km.outside_box_ticks += 1;
            }
            let ga_d = Fp::from_milli(box_d.to_milli() / 3);
            let now_in = depth <= ga_d && gk.pos.y.abs() <= st.format.goal_half_width() + ga_d;
            if in_ga[s]
                && !now_in
                && st.ball.owner != Some((side, 0))
                && (st.ball.pos.xy() - gk.pos).dot(gk.vel) > Fp::ZERO
            {
                km.rush_events += 1;
                rush_open[s] = Some(st.tick);
            }
            in_ga[s] = now_in;
            if let Some(t0) = rush_open[s] {
                if st.tick > t0 && st.ball.last_touch_player == Some((side, 0)) {
                    km.rush_won += 1;
                    rush_open[s] = None;
                } else if st.tick > t0 + 90 {
                    rush_open[s] = None;
                }
            }
            let sc = st.gk_brain[s].scenario;
            since[s] += 1;
            if sc != prev_sc[s] {
                km.scenario_switches += 1;
                if since[s] <= 4 {
                    km.flicker_switches += 1;
                }
                since[s] = 0;
                prev_sc[s] = sc;
            }
            let out_v = gk.vel.x.mul(Fp::from_int(sign as i32));
            let d = if out_v > Fp::from_milli(1_000) {
                1
            } else if out_v < Fp::from_milli(-1_000) {
                -1
            } else {
                0
            };
            if d != 0 {
                if dir_state[s] != 0 && d != dir_state[s] {
                    km.direction_flips += 1;
                }
                dir_state[s] = d;
            }
        }
    }
    m[0].goals_conceded = u64::from(sim.state().score[1]);
    m[1].goals_conceded = u64::from(sim.state().score[0]);
    m
}

/// 3 seeds x 10 minutes, 5v5 and 11v11, Hard vs Hard (1 seed x 2 minutes in unoptimised debug builds).
///
/// Bounds (per keeper, per match, scaled to 10 minutes of open play):
/// - outside the penalty box `< 2%` of open-play ticks;
/// - rush events (leaving the 6-yard box toward the ball) `<= 16` per 10 minutes (unmodified code: 32-44 in 5v5);
/// - scenario switches `<= 60` per minute (most are genuine Set <-> Support possession changes);
/// - flicker (leaving a scenario after <= 4 ticks) `<= 6` per minute.
#[test]
fn cpu_vs_cpu_keeper_metrics_within_bounds() {
    let (seeds, half_ticks): (&[u64], u32) = if cfg!(debug_assertions) {
        (&[11], 3_600)
    } else {
        (&[11, 22, 33], 18_000)
    };
    let mut handles = Vec::new();
    for &seed in seeds {
        for eleven in [false, true] {
            handles.push(std::thread::spawn(move || {
                (eleven, seed, cpu_match_metrics(eleven, seed, half_ticks))
            }));
        }
    }
    for h in handles {
        let (eleven, seed, ms) = h.join().unwrap();
        for (s, km) in ms.iter().enumerate() {
            let open = km.open_ticks.max(1);
            let per_10min = |v: u64| v * 36_000 / open;
            let per_min_x10 = |v: u64| v * 36_000 / open;
            println!(
                "{} seed {seed} side {s}: open {} outside_box {}.{:02}% rushes/10min {} (won {}) switches/min {}.{} flicker/min {}.{} flips/min {}.{} conceded {}",
                if eleven { "11v11" } else { "5v5" },
                km.open_ticks,
                km.outside_box_ticks * 100 / open,
                (km.outside_box_ticks * 10_000 / open) % 100,
                per_10min(km.rush_events),
                per_10min(km.rush_won),
                per_min_x10(km.scenario_switches) / 10,
                per_min_x10(km.scenario_switches) % 10,
                per_min_x10(km.flicker_switches) / 10,
                per_min_x10(km.flicker_switches) % 10,
                per_min_x10(km.direction_flips) / 10,
                per_min_x10(km.direction_flips) % 10,
                km.goals_conceded,
            );
            assert!(
                km.outside_box_ticks * 50 < open,
                "keeper outside the box for >= 2% of open play ({} of {})",
                km.outside_box_ticks,
                open
            );
            assert!(
                per_10min(km.rush_events) <= 16,
                "too many rush events: {km:?}"
            );
            assert!(
                per_min_x10(km.scenario_switches) <= 600,
                "scenario churn: {km:?}"
            );
            assert!(
                per_min_x10(km.flicker_switches) <= 60,
                "scenario flicker: {km:?}"
            );
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Spread: the keeper reads the shooter's wind-up at close range and blocks with a spread
// (`ai::gk_strike_cue_tick`, `ai::gk_spread_set`, `docs/goalkeeper-reach.md`).
// ---------------------------------------------------------------------------------------------

/// HOME keeper 2 m off his line, AWAY carrier (controlled) `gap_mm` in front of him with the ball.
fn spread_lab(gap_mm: i64) -> MatchSimulation {
    let mut sim = lab(false);
    let hl = half_len_mm(&sim);
    edit(&mut sim, |st| {
        st.controlled_idx = [1, 2];
        st.players[HOME][0].pos = Vec2::from_milli(-hl + 2_000, 0);
        st.players[HOME][0].vel = Vec2::ZERO;
        st.players[AWAY][2].pos = Vec2::from_milli(-hl + 2_000 + gap_mm, 0);
        st.players[AWAY][2].vel = Vec2::ZERO;
        st.players[AWAY][2].facing_bam = Vec2::new(Fp::from_int(-1), Fp::ZERO).to_bam();
        st.ball.pos = Vec3::from_milli(-hl + 2_000 + gap_mm - 350, 0, 0);
        st.ball.owner = Some((TeamSide::Away, 2));
    });
    sim
}

fn hold(sim: &mut MatchSimulation, away: InputFrame, ticks: u32) {
    for _ in 0..ticks {
        sim.tick(&[InputFrame::IDLE, away]);
    }
}

#[test]
fn keeper_sets_a_spread_a_reaction_after_the_wind_up_at_close_range() {
    let shoot = InputFrame {
        buttons: psfc_sim::input::BTN_SHOOT,
        ..InputFrame::IDLE
    };
    let mut sim = spread_lab(4_000);
    let reaction = psfc_sim::ai::gk_reaction_ticks(
        i64::from(sim.state().players[HOME][0].attributes.goalkeeping),
    ) as u32;
    hold(&mut sim, shoot, 2);
    assert!(
        matches!(sim.state().players[AWAY][2].action, PlayerActionState::Charging { .. }),
        "the carrier must be winding up"
    );
    let cue = sim.state().gk_brain[HOME].strike_cue_tick;
    assert_ne!(cue, 0, "the keeper must read the wind-up");
    let now = sim.state().tick;
    hold(&mut sim, shoot, cue + reaction - 1 - now);
    assert!(
        !psfc_sim::ai::gk_spread_set(sim.state(), TeamSide::Home),
        "no spread before the keeper's reaction"
    );
    hold(&mut sim, shoot, 1);
    assert!(
        psfc_sim::ai::gk_spread_set(sim.state(), TeamSide::Home),
        "spread set a reaction after the wind-up"
    );
    // The step into the spread carries him a little, then he holds his ground.
    hold(&mut sim, shoot, 14);
    assert!(sim.state().players[HOME][0].vel.len() < Fp::from_milli(200));
    let at = sim.state().players[HOME][0].pos;
    hold(&mut sim, shoot, 6);
    assert!(
        sim.state().players[HOME][0].pos.dist(at) < Fp::from_milli(50),
        "a set spread holds its ground"
    );

    // Beyond his spread range (a close-range shot's travel in his reaction time) he stays set to
    // dive: 6 m is inside the coaching sources' 8 yards but a dive covers more from there.
    let range = psfc_sim::ai::gk_spread_range_mm(i64::from(sim.state().players[HOME][0].attributes.goalkeeping));
    assert!((3_900..=5_400).contains(&range), "spread range {range} mm");
    let mut far = spread_lab(6_000);
    hold(&mut far, shoot, reaction + 4);
    assert_eq!(far.state().gk_brain[HOME].strike_cue_tick, 0);
    assert!(!psfc_sim::ai::gk_spread_set(far.state(), TeamSide::Home));
}

/// A low 20 m/s shot passing `lateral_mm` beside the HOME keeper, struck 2 ticks ago; `cue`
/// sets the keeper's strike cue 40 ticks back (a set spread) or clears it. Returns whether the
/// keeper touched the ball.
fn low_shot_past_keeper(lateral_mm: i64, cue: bool) -> bool {
    let mut sim = lab(false);
    let hl = half_len_mm(&sim);
    edit(&mut sim, |st| {
        let t = st.tick.max(60);
        st.tick = t;
        st.players[HOME][0].pos = Vec2::from_milli(-hl + 3_000, 0);
        st.players[HOME][0].vel = Vec2::ZERO;
        st.ball.pos = Vec3::from_milli(-hl + 4_800, lateral_mm, 200);
        st.ball.prev_pos = st.ball.pos;
        st.ball.vel = Vec3::from_milli(-20_000, 0, 0);
        st.ball.owner = None;
        st.ball.shot_launched_tick = t - 2;
        st.ball.last_touch_team = Some(TeamSide::Away);
        st.ball.last_touch_player = Some((TeamSide::Away, 2));
        st.gk_brain[HOME].strike_cue_tick = if cue { t - 40 } else { 0 };
    });
    for _ in 0..8 {
        idle(&mut sim, 1);
        if sim.state().ball.last_touch_team == Some(TeamSide::Home) {
            return true;
        }
    }
    false
}

#[test]
fn a_set_spread_blocks_a_low_shot_within_its_reach_and_no_further() {
    assert!(low_shot_past_keeper(800, true), "spread must block a low shot 0.8 m beside the keeper");
    assert!(!low_shot_past_keeper(1_250, true), "spread must not reach a low shot 1.25 m beside him");
    assert!(
        !low_shot_past_keeper(800, false),
        "without the wind-up cue, a shot 0.8 m beside the keeper inside his reaction beats him"
    );
}

#[test]
fn keeper_who_spread_for_a_faked_shot_stays_down() {
    let shoot = InputFrame {
        buttons: psfc_sim::input::BTN_SHOOT,
        ..InputFrame::IDLE
    };
    let fake = InputFrame {
        buttons: psfc_sim::input::BTN_SHOOT | psfc_sim::input::BTN_PASS,
        ..InputFrame::IDLE
    };
    let mut sim = spread_lab(4_000);
    let reaction = psfc_sim::ai::gk_reaction_ticks(
        i64::from(sim.state().players[HOME][0].attributes.goalkeeping),
    ) as u32;
    hold(&mut sim, shoot, reaction + 3);
    assert!(psfc_sim::ai::gk_spread_set(sim.state(), TeamSide::Home));
    hold(&mut sim, fake, 1);
    hold(&mut sim, InputFrame::IDLE, 1);
    let st = sim.state();
    assert_eq!(st.ball.owner, Some((TeamSide::Away, 2)), "the fake keeps the ball");
    assert!(
        st.gk_brain[HOME].spread_down_until > st.tick + 20,
        "a keeper who spread for a fake stays down (until {}, now {})",
        st.gk_brain[HOME].spread_down_until,
        st.tick
    );
    idle(&mut sim, 14);
    assert!(sim.state().players[HOME][0].vel.len() < Fp::from_milli(200));
    let at = sim.state().players[HOME][0].pos;
    idle(&mut sim, 12);
    assert!(sim.state().players[HOME][0].pos.dist(at) < Fp::from_milli(50), "down keeper cannot move");
}

/// A low 12 m/s shot 1.6 m beside the HOME keeper, struck 2 ticks ago 6 m in front of him: a
/// keeper who is not committed has time to dive for it. `cue` gives him a set spread.
fn slow_wide_shot(cue: bool) -> MatchSimulation {
    let mut sim = lab(false);
    let hl = half_len_mm(&sim);
    edit(&mut sim, |st| {
        let t = st.tick.max(60);
        st.tick = t;
        st.players[HOME][0].pos = Vec2::from_milli(-hl + 3_000, 0);
        st.players[HOME][0].vel = Vec2::ZERO;
        st.ball.pos = Vec3::from_milli(-hl + 9_000, 1_600, 200);
        st.ball.prev_pos = st.ball.pos;
        st.ball.vel = Vec3::from_milli(-12_000, 0, 0);
        st.ball.owner = None;
        st.ball.shot_launched_tick = t - 2;
        st.ball.last_touch_team = Some(TeamSide::Away);
        st.ball.last_touch_player = Some((TeamSide::Away, 2));
        st.gk_brain[HOME].strike_cue_tick = if cue { t - 40 } else { 0 };
    });
    sim
}

#[test]
fn a_set_spread_holds_until_the_shot_is_past_then_the_keeper_gets_up() {
    // Not committed: the keeper dives for it.
    let mut free = slow_wide_shot(false);
    let mut dived = false;
    for _ in 0..40 {
        idle(&mut free, 1);
        dived |= matches!(free.state().players[HOME][0].action, PlayerActionState::Diving { .. });
    }
    assert!(dived, "a keeper who is not in a spread dives for a shot 1.6 m beside him");

    // In a set spread: he neither moves nor dives while the shot is coming at him.
    let mut sim = slow_wide_shot(true);
    let at = sim.state().players[HOME][0].pos;
    let mut passed_at = None;
    for _ in 0..40 {
        idle(&mut sim, 1);
        let st = sim.state();
        let k = &st.players[HOME][0];
        if st.ball.pos.x < k.pos.x {
            passed_at = Some(st.tick);
            break;
        }
        assert!(matches!(k.action, PlayerActionState::Normal), "a set spread does not dive");
        assert!(k.pos.dist(at) < Fp::from_milli(50), "a set spread holds its ground");
        assert!(psfc_sim::ai::gk_spread_set(st, TeamSide::Home));
    }
    let passed_at = passed_at.expect("the shot must pass the keeper");
    // Past him: the save is over and he is down in the same shape for the 0.6 s get-up.
    idle(&mut sim, 2);
    let st = sim.state();
    assert_eq!(st.gk_brain[HOME].strike_cue_tick, 0, "the cue ends once the shot is past him");
    assert!(st.gk_brain[HOME].spread_down_until > passed_at + 30);
    assert!(psfc_sim::ai::gk_in_spread(st, TeamSide::Home), "down, he keeps the spread shape");
    assert!(!psfc_sim::ai::gk_spread_set(st, TeamSide::Home));
    let until = st.gk_brain[HOME].spread_down_until;
    let left = until.saturating_sub(sim.state().tick) + 1;
    idle(&mut sim, left);
    assert!(!psfc_sim::ai::gk_in_spread(sim.state(), TeamSide::Home), "after the get-up he is up");
}

#[test]
fn a_keeper_beaten_in_a_spread_stays_down_through_the_celebration() {
    // Found frame by frame in the browser: beaten in the spread, the keeper was walked by the
    // celebration while still drawn in the split stance. Down he must lie still, as after a dive.
    for off_line in [1_000, 3_000] {
        let mut sim = slow_wide_shot(true);
        let hl = half_len_mm(&sim);
        edit(&mut sim, |st| st.players[HOME][0].pos = Vec2::from_milli(-hl + off_line, 0));
        let mut goal_at = None;
        for _ in 0..120 {
            idle(&mut sim, 1);
            if matches!(sim.state().phase, MatchPhase::GoalScored { .. }) {
                goal_at = Some(sim.state().tick);
                break;
            }
        }
        let goal_at = goal_at.expect("the shot 1.6 m wide of the spread goes in");
        let at = sim.state().players[HOME][0].pos;
        let mut up_at = None;
        for _ in 0..60 {
            idle(&mut sim, 1);
            let st = sim.state();
            if !psfc_sim::ai::gk_in_spread(st, TeamSide::Home) {
                up_at = Some(st.tick);
                break;
            }
            assert_eq!(st.players[HOME][0].pos, at, "down in the spread, he does not drift ({off_line} mm)");
        }
        let up_at = up_at.expect("he gets up during the celebration");
        assert!(up_at <= goal_at + 40, "the get-up is the 0.6 s one ({off_line} mm): {}", up_at - goal_at);
        idle(&mut sim, 30);
        assert!(sim.state().players[HOME][0].pos != at, "then he joins the celebration drift");
    }
}

/// A 22 m/s shot struck from 16 m in front of the HOME goal along the line to `target_y_mm` on the
/// goal line, with `vz_mm_s` of lift, at a keeper standing 2.5 m out at `keeper_y_mm`. Returns whether the keeper dived, whether he touched the
/// ball, and where the ball's own flight crosses the goal line (mm).
fn shot_from_16m(keeper_y_mm: i64, target_y_mm: i64, vz_mm_s: i64) -> (bool, bool, (i64, i64)) {
    let mut sim = lab(true);
    let hl = half_len_mm(&sim);
    edit(&mut sim, |st| {
        let t = st.tick.max(60);
        st.tick = t;
        st.players[HOME][0].pos = Vec2::from_milli(-hl + 2_500, keeper_y_mm);
        st.players[HOME][0].vel = Vec2::ZERO;
        let from = Vec2::from_milli(-hl + 16_000, 0);
        let dir = (Vec2::from_milli(-hl, target_y_mm) - from).normalize_or_zero();
        let v = dir.scale(Fp::from_milli(22_000));
        st.ball.pos = Vec3::from_milli(-hl + 16_000, 0, 200);
        st.ball.prev_pos = st.ball.pos;
        st.ball.vel = Vec3::new(v.x, v.y, Fp::from_milli(vz_mm_s));
        st.ball.spin_side = Fp::ZERO;
        st.ball.spin_top = Fp::ZERO;
        st.ball.owner = None;
        st.ball.shot_launched_tick = t;
        st.ball.shot_origin = from;
        st.ball.last_touch_team = Some(TeamSide::Away);
        st.ball.last_touch_player = Some((TeamSide::Away, 2));
    });
    let b = &sim.state().ball;
    let (cy, cz) = psfc_sim::sim::predict_goal_line_crossing(b.pos, b.vel, b.spin_side, b.spin_top, Fp::from_milli(-hl))
        .expect("the shot reaches the goal line");
    let (mut dived, mut touched) = (false, false);
    for _ in 0..80 {
        idle(&mut sim, 1);
        let st = sim.state();
        // Out of play: the restart that follows moves the ball and its last touch.
        if !matches!(st.phase, MatchPhase::OpenPlay) {
            break;
        }
        dived |= matches!(st.players[HOME][0].action, PlayerActionState::Diving { .. });
        touched |= st.ball.last_touch_team == Some(TeamSide::Home);
    }
    (dived, touched, (cy.to_milli(), cz.to_milli()))
}

/// The keeper goes for a shot inside the frame and leaves one that will miss: in open event data
/// a keeper stops a shot that was going to miss on 0.6% of off-target shots.
#[test]
fn keeper_leaves_a_shot_that_will_miss_the_frame() {
    let hw = FixtureSnapshot::sample_eleven_a_side(1).format.goal_half_width().to_milli();
    let gh = FixtureSnapshot::sample_eleven_a_side(1).format.goal_height().to_milli();

    let (dived, touched, (y, z)) = shot_from_16m(2_000, hw - 500, 1_500);
    assert!(y.abs() < hw && z < gh, "set-up: inside the frame (crosses at y {y} z {z})");
    assert!(dived && touched, "a shot inside the post is his to save (dived {dived}, touched {touched})");

    // The same keeper, the same side, 1.4 m further along the goal line: within his dive, and wide.
    let (dived, touched, (y, z)) = shot_from_16m(2_000, hw + 900, 1_500);
    assert!(y.abs() > hw + 600 && z < gh, "set-up: wide of the post (crosses at y {y} z {z})");
    assert!(!dived && !touched, "a shot going {} mm wide is left (dived {dived}, touched {touched})", y.abs() - hw);

    let (dived, touched, (y, z)) = shot_from_16m(0, 600, 9_500);
    assert!(y.abs() < hw && z > gh + 700, "set-up: over the bar (crosses at y {y} z {z})");
    assert!(!dived && !touched, "a shot going {} mm over the bar is left (dived {dived}, touched {touched})", z - gh);
}
