//! Round 5 goalkeeper dive lifecycle (`docs/goalkeeper-dive-lifecycle.md`):
//! `Diving { kind }` -> `GettingUp` -> `Normal` on pure tick timeouts, the lifecycle keeps running
//! through the goal celebration, old snapshots still load, and dive saves are not reduced.
//!
//! Coordinates are for the HOME keeper in the first half (own goal at `x = -half_length`).

use psfc_sim::ai::{schedule_dive, select_dive_kind, DivePlan};
use psfc_sim::{
    FixtureSnapshot, Fp, InputFrame, MatchPhase, MatchSimulation, MatchState, PlayerActionState,
    SideController, TeamSide, Vec2, Vec3, DIVE_CONTACT_TICKS, DIVE_GROUND_TICKS, DIVE_KIND_FULL,
    DIVE_KIND_LOW, DIVE_KIND_MID, DIVE_KIND_REFLEX, DIVE_LAUNCH_END_TICKS, DIVE_TOTAL_TICKS,
    GETUP_TOTAL_TICKS,
};

const HOME: usize = 0;
const AWAY: usize = 1;

fn edit(sim: &mut MatchSimulation, f: impl FnOnce(&mut MatchState)) {
    let mut st: MatchState = serde_json::from_slice(&sim.save_state().unwrap()).unwrap();
    f(&mut st);
    sim.load_state(&serde_json::to_vec(&st).unwrap()).unwrap();
}

fn idle(sim: &mut MatchSimulation) {
    sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
}

/// Human-vs-human (idle inputs) open-play lab: outfielders parked deep in the away half, keepers
/// on their lines.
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
        st.ball.pos = Vec3::from_milli(0, 0, 0);
        st.ball.shot_launched_tick = 0;
        st.ball.pass_in_flight = None;
        st.ball.last_touch_team = None;
        st.ball.last_touch_player = None;
        st.restart_touch_state = None;
    });
    sim
}

/// Away striker shot at the HOME goal from `(depth, y0)` aimed at goal-line point `(y_goal, z_goal)`
/// with ground speed `speed_mm_s`; flat trajectory with the vertical velocity solved for `z_goal`.
fn shoot(st: &mut MatchState, depth_mm: i64, y0_mm: i64, y_goal_mm: i64, z_goal_mm: i64, speed_mm_s: i64) {
    let hl = st.format.half_length().to_milli();
    let dx = depth_mm;
    let dy = y_goal_mm - y0_mm;
    let dist = Vec2::from_milli(dx, dy).len().to_milli();
    let t_ms = dist * 1_000 / speed_mm_s;
    let vx = -dx * 1_000 / t_ms;
    let vy = dy * 1_000 / t_ms;
    // z(t) = 200 + vz t - g t^2 / 2  =>  vz = (z_goal - 200 + g t^2 / 2) / t
    let vz = ((z_goal_mm - 200) * 1_000 + 9_810 * t_ms * t_ms / 2_000) / t_ms;
    st.ball.pos = Vec3::from_milli(-hl + depth_mm, y0_mm, 200);
    st.ball.vel = Vec3::from_milli(vx, vy, vz);
    st.ball.spin_side = Fp::ZERO;
    st.ball.spin_top = Fp::ZERO;
    st.ball.owner = None;
    st.ball.last_touch_team = Some(TeamSide::Away);
    st.ball.last_touch_player = Some((TeamSide::Away, 2));
    st.ball.shot_launched_tick = st.tick.max(1);
    st.ball.shot_origin = Vec2::from_milli(-hl + depth_mm, y0_mm);
    st.ball.kicker_lockout = None;
}

fn is_diving(a: PlayerActionState) -> bool {
    matches!(a, PlayerActionState::Diving { .. })
}

fn force_dive(st: &mut MatchState, kind: u8) {
    let gk = &mut st.players[HOME][0];
    gk.action = PlayerActionState::Diving {
        ticks_left: DIVE_TOTAL_TICKS[kind as usize],
        dir: Vec2::from_milli(0, 1_000),
        kind,
        burst_mm_s: 3_000,
        takeoff_vz_mm_s: 0,
    };
    gk.z = Fp::from_milli(600);
    gk.vz = Fp::from_milli(3_000);
}

#[test]
fn timing_tables_match_the_report() {
    assert_eq!(DIVE_TOTAL_TICKS, [0, 57, 76, 96, 39]);
    assert_eq!(GETUP_TOTAL_TICKS, [0, 54, 72, 90, 36]);
    for k in 1..=4 {
        assert!(DIVE_LAUNCH_END_TICKS[k] < DIVE_CONTACT_TICKS[k]);
        assert!(DIVE_CONTACT_TICKS[k] < DIVE_GROUND_TICKS[k]);
        assert!(DIVE_GROUND_TICKS[k] < DIVE_TOTAL_TICKS[k]);
    }
    assert_eq!(select_dive_kind(2_100, 300), DIVE_KIND_FULL);
    assert_eq!(select_dive_kind(900, 1_700), DIVE_KIND_FULL);
    assert_eq!(select_dive_kind(900, 300), DIVE_KIND_LOW);
    assert_eq!(select_dive_kind(1_300, 300), DIVE_KIND_MID);
    assert_eq!(select_dive_kind(900, 900), DIVE_KIND_MID);
}

#[test]
fn dives_are_scheduled_backward_from_arrival() {
    // Far ball arriving late: wait until the full-extension deadline, then commit on it.
    assert_eq!(schedule_dive(2_400, 1_800, 60, 80), DivePlan::Wait);
    match schedule_dive(2_400, 1_800, 46, 80) {
        DivePlan::Commit { kind, start_offset, .. } => {
            assert_eq!((kind, start_offset), (DIVE_KIND_FULL, 0));
        }
        p => panic!("{p:?}"),
    }
    // Slightly early ball: the launch is compressed (at most ~15 %).
    match schedule_dive(2_400, 1_800, 42, 80) {
        DivePlan::Commit { kind, start_offset, .. } => {
            assert_eq!((kind, start_offset), (DIVE_KIND_FULL, 4));
        }
        p => panic!("{p:?}"),
    }
    // Too late for full extension: the slowest faster kind that still fits.
    assert!(matches!(
        schedule_dive(2_400, 1_800, 36, 80),
        DivePlan::Commit { kind: DIVE_KIND_MID, .. }
    ));
    // Ball within 20 ticks: reflex parry; on a late reaction it starts deep into its push-off.
    assert!(matches!(
        schedule_dive(900, 300, 15, 80),
        DivePlan::Commit { kind: DIVE_KIND_REFLEX, start_offset: 0, .. }
    ));
    assert!(matches!(
        schedule_dive(900, 300, 8, 80),
        DivePlan::Commit { kind: DIVE_KIND_REFLEX, start_offset: 7, .. }
    ));
    assert_eq!(schedule_dive(900, 300, 18, 80), DivePlan::Wait);
    // Beyond the reach the glove can cover in the time left: no futile dive.
    assert_eq!(schedule_dive(2_900, 300, 13, 80), DivePlan::NoDive);
    // Every commit puts hand contact within 2 ticks of arrival.
    for ta in 1..=70u32 {
        for gap in [600_i64, 1_200, 1_800, 2_400] {
            for z in [200_i64, 1_000, 1_900] {
                if let DivePlan::Commit { kind, start_offset, .. } = schedule_dive(gap, z, ta, 80) {
                    let c = i64::from(DIVE_CONTACT_TICKS[kind as usize]) - i64::from(start_offset);
                    assert!((c - i64::from(ta)).abs() <= 2, "gap {gap} z {z} ta {ta} kind {kind}");
                }
            }
        }
    }
}

/// (a) Every dive kind ends within its total and is followed by GettingUp then Normal within the
/// get-up total, even when `z` is artificially held above the old 40 mm exit threshold.
#[test]
fn dive_always_ends_on_its_timeout_even_if_held_airborne() {
    for kind in [DIVE_KIND_LOW, DIVE_KIND_MID, DIVE_KIND_FULL, DIVE_KIND_REFLEX] {
        let mut sim = lab(false);
        edit(&mut sim, |st| force_dive(st, kind));
        let total = u32::from(DIVE_TOTAL_TICKS[kind as usize]);
        let getup = u32::from(GETUP_TOTAL_TICKS[kind as usize]);
        let mut diving_ticks = 0u32;
        let mut prev_left = u32::from(DIVE_TOTAL_TICKS[kind as usize]);
        while is_diving(sim.state().players[HOME][0].action) {
            // Hold the body in the air: the old code never left Diving until z <= 40 mm.
            edit(&mut sim, |st| {
                st.players[HOME][0].z = Fp::from_milli(900);
                st.players[HOME][0].vz = Fp::from_milli(500);
            });
            idle(&mut sim);
            diving_ticks += 1;
            if let PlayerActionState::Diving { ticks_left, kind: k, .. } = sim.state().players[HOME][0].action {
                assert_eq!(k, kind);
                assert_eq!(u32::from(ticks_left) + 1, prev_left, "ticks_left must count down every tick");
                prev_left = u32::from(ticks_left);
            }
            assert!(diving_ticks <= total, "kind {kind}: dive outlived its total {total}");
        }
        assert_eq!(diving_ticks, total, "kind {kind}: dive must last exactly its total");
        let gk = &sim.state().players[HOME][0];
        assert!(
            matches!(gk.action, PlayerActionState::GettingUp { kind: k, .. } if k == kind),
            "kind {kind}: dive must hand over to GettingUp, got {:?}",
            gk.action
        );
        assert_eq!(gk.z, Fp::ZERO, "GettingUp puts the body on the turf");
        assert_eq!(gk.vz, Fp::ZERO);
        let pos0 = gk.pos;
        let mut getup_ticks = 0u32;
        while matches!(sim.state().players[HOME][0].action, PlayerActionState::GettingUp { .. }) {
            idle(&mut sim);
            getup_ticks += 1;
            assert!(getup_ticks <= getup, "kind {kind}: get-up outlived its total {getup}");
            if matches!(sim.state().players[HOME][0].action, PlayerActionState::GettingUp { .. }) {
                assert_eq!(sim.state().players[HOME][0].pos, pos0, "no horizontal movement while getting up");
                assert!(!sim.state().players[HOME][0].can_control_ball());
            }
        }
        assert_eq!(getup_ticks, getup, "kind {kind}: get-up must last exactly its total");
        assert!(
            matches!(sim.state().players[HOME][0].action, PlayerActionState::Normal),
            "{:?}",
            sim.state().players[HOME][0].action
        );
    }
}

/// The HOME keeper has committed a full-extension dive to his left (wrong way, a pre-commit
/// read gone wrong) as a shot goes in low to his right; returns the sim on the goal tick.
fn goal_mid_dive(eleven: bool) -> MatchSimulation {
    let mut sim = lab(eleven);
    edit(&mut sim, |st| {
        let ghw = st.format.goal_half_width().to_milli();
        shoot(st, 10_000, 0, -(ghw - 400), 400, 24_000);
        force_dive(st, DIVE_KIND_FULL);
    });
    for _ in 0..200 {
        idle(&mut sim);
        if matches!(sim.state().phase, MatchPhase::GoalScored { .. }) {
            break;
        }
    }
    assert!(matches!(sim.state().phase, MatchPhase::GoalScored { .. }), "eleven={eleven}: must be a goal");
    assert!(
        sim.state().players[HOME][0].action.is_dive_lifecycle(),
        "eleven={eleven}: keeper must be mid-dive at the goal"
    );
    sim
}

/// (b) A goal scored while the keeper is mid-dive: during the celebration he lands, gets up and
/// is Normal with `z = 0` while the celebration is still running.
#[test]
fn keeper_beaten_mid_dive_gets_up_during_the_celebration() {
    for eleven in [false, true] {
        let mut sim = goal_mid_dive(eleven);
        let mut ticks = 0;
        let mut up_in_celebration = false;
        let mut saw_getting_up = false;
        while let MatchPhase::GoalScored { celebration_ticks, .. } = sim.state().phase {
            let gk = &sim.state().players[HOME][0];
            saw_getting_up |= matches!(gk.action, PlayerActionState::GettingUp { .. });
            if matches!(gk.action, PlayerActionState::Normal) {
                assert_eq!(gk.z, Fp::ZERO);
                assert!(celebration_ticks > 1, "upright only at the timeout");
                up_in_celebration = true;
                break;
            }
            idle(&mut sim);
            ticks += 1;
            assert!(ticks < 600, "celebration never ended");
        }
        assert!(saw_getting_up, "eleven={eleven}: keeper must get up during the celebration");
        assert!(up_in_celebration, "eleven={eleven}: keeper must be Normal before the celebration ends");
    }
}

/// (b, cont.) Carry the same goal through to the kick-off: nobody is Diving / GettingUp or off
/// the ground when `arrange_kickoff` runs, and the celebration ends by its timeout.
#[test]
fn no_one_is_grounded_when_kickoff_is_arranged() {
    let mut sim = goal_mid_dive(false);
    let mut restarted = false;
    for _ in 0..=u32::from(psfc_sim::sim::CELEBRATION_TICKS) + 1 {
        idle(&mut sim);
        let st = sim.state();
        if !matches!(st.phase, MatchPhase::GoalScored { .. }) {
            restarted = true;
            for p in st.players.iter().flatten() {
                assert!(!p.action.is_dive_lifecycle(), "{} {:?}", p.name, p.action);
                assert_eq!(p.z, Fp::ZERO, "{}", p.name);
            }
            break;
        }
    }
    assert!(restarted, "celebration must end by its timeout");
}

/// (c) A pre-round-5 snapshot `Diving` without `kind` still loads (kind 0 -> treated as mid) and
/// its lifecycle ends on the timeout.
#[test]
fn old_format_diving_state_round_trips() {
    let old = r#"{"Diving":{"ticks_left":12,"dir":{"x":0,"y":4294967296}}}"#;
    let a: PlayerActionState = serde_json::from_str(old).unwrap();
    assert!(matches!(a, PlayerActionState::Diving { ticks_left: 12, kind: 0, .. }), "{a:?}");
    let back: PlayerActionState = serde_json::from_str(&serde_json::to_string(&a).unwrap()).unwrap();
    assert_eq!(a, back);

    // Inject into a whole saved match state and step it to Normal.
    let mut sim = lab(false);
    let mut v: serde_json::Value = serde_json::from_slice(&sim.save_state().unwrap()).unwrap();
    v["players"][HOME][0]["action"] = serde_json::from_str(old).unwrap();
    sim.load_state(&serde_json::to_vec(&v).unwrap()).unwrap();
    let mut n = 0;
    while !matches!(sim.state().players[HOME][0].action, PlayerActionState::Normal) {
        idle(&mut sim);
        n += 1;
        assert!(n <= 12 + u32::from(GETUP_TOTAL_TICKS[DIVE_KIND_MID as usize]), "{n}");
    }
}

/// New fields take part in the state hash.
#[test]
fn dive_kind_is_hashed() {
    let mut a = lab(false);
    let mut b = lab(false);
    edit(&mut a, |st| force_dive(st, DIVE_KIND_LOW));
    edit(&mut b, |st| {
        force_dive(st, DIVE_KIND_LOW);
        if let PlayerActionState::Diving { ref mut kind, .. } = st.players[HOME][0].action {
            *kind = DIVE_KIND_MID;
        }
    });
    assert_ne!(a.state_hash(), b.state_hash());
}

/// Shot battery for the save-rate guard: `(depth, y0, y_goal, z_goal, speed)` per shot, mirrored.
fn shot_battery() -> Vec<(i64, i64, i64, i64, i64)> {
    let mut v = Vec::new();
    for &depth in &[8_000, 11_000, 15_000] {
        for &y_goal in &[-2_600, -1_700, -900, 900, 1_700, 2_600] {
            for &z_goal in &[250, 1_000, 1_900] {
                for &speed in &[17_000, 22_000] {
                    v.push((depth, (y_goal * 3) / 10, y_goal, z_goal, speed));
                }
            }
        }
    }
    v
}

/// Battery outcome: saves, goals, dives, dives whose hand-contact tick was within 2 of the ball's
/// arrival at the keeper's plane, dives with a measured arrival, and the keeper's state at every
/// restart after a goal (must be upright).
#[derive(Debug, Default)]
struct Battery {
    saves: u32,
    goals: u32,
    dives: u32,
    contact_on_time: u32,
    timed: u32,
    grounded_at_restart: u32,
}

fn run_battery() -> Battery {
    let mut out = Battery::default();
    for eleven in [false, true] {
        for &(depth, y0, yg, zg, spd) in &shot_battery() {
            let mut sim = lab(eleven);
            edit(&mut sim, |st| shoot(st, depth, y0, yg, zg, spd));
            // (tick of launch, scheduled contact tick, keeper plane x)
            let mut dive: Option<(i64, i64, i64)> = None;
            let mut arrival: Option<i64> = None;
            let mut celebrating = false;
            for t in 1..=600_i64 {
                idle(&mut sim);
                let st = sim.state();
                let gk = &st.players[HOME][0];
                if dive.is_none() {
                    if let PlayerActionState::Diving { ticks_left, kind, .. } = gk.action {
                        let elapsed = i64::from(DIVE_TOTAL_TICKS[kind as usize] - ticks_left);
                        let contact = i64::from(DIVE_CONTACT_TICKS[kind as usize]);
                        dive = Some((t, t + contact - elapsed, gk.pos.x.to_milli()));
                    }
                }
                if let (Some((_, _, plane)), None) = (dive, arrival) {
                    if st.ball.pos.x.to_milli() <= plane + 700 || st.ball.last_touch_team == Some(TeamSide::Home) {
                        arrival = Some(t);
                    }
                }
                let now_celebrating = matches!(st.phase, MatchPhase::GoalScored { .. });
                if now_celebrating && !celebrating {
                    out.goals += 1;
                }
                if celebrating && !now_celebrating {
                    if gk.action.is_dive_lifecycle() || gk.z != Fp::ZERO {
                        out.grounded_at_restart += 1;
                    }
                    break;
                }
                celebrating = now_celebrating;
                if !celebrating && t > 200 {
                    break;
                }
            }
            out.saves += u32::from(sim.state().player_stats[HOME][0].saves);
            if let Some((_, sched, _)) = dive {
                out.dives += 1;
                if let Some(a) = arrival {
                    out.timed += 1;
                    if std::env::var("DIVE_DEBUG").is_ok() {
                        eprintln!("err {} eleven {eleven} shot {:?}", sched - a, (depth, y0, yg, zg, spd));
                    }
                    if (sched - a).abs() <= 2 {
                        out.contact_on_time += 1;
                    }
                }
            }
        }
    }
    out
}

/// (e) Save-rate guard over a fixed battery of 216 constructed shots (108 per format), plus the
/// report's acceptance signals: hand contact within 2 ticks of arrival on >= 95 % of dives and the
/// keeper upright before every restart.
/// Before round 5 (round-4 head `eeccc24`, same battery): saves = 148, goals = 68 (every shot
/// dived). After (this branch): saves = 204, goals = 12, hand contact on time 216 / 216.
#[test]
fn dive_lifecycle_does_not_reduce_saves() {
    const BEFORE_SAVES: u32 = 148;
    let b = run_battery();
    eprintln!("battery: {b:?}");
    assert!(b.dives > 20, "battery must exercise the dive ({b:?})");
    assert!(b.saves >= BEFORE_SAVES, "saves dropped: {b:?} < {BEFORE_SAVES}");
    assert!(b.contact_on_time * 100 >= b.timed * 95, "hand contact off schedule: {b:?}");
    assert_eq!(b.grounded_at_restart, 0, "{b:?}");
}

