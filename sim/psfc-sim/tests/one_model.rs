//! One model in every format (`docs/one-player-model.md`): the same footballer, the same ball and
//! the same decision logic play 5v5 and 11v11; the format enters only through the pitch, its
//! markings, the number of players (`MatchFormat`) and the rule book (`RulesProfile`).
//!
//! End-to-end through `MatchSimulation::tick` in both formats, plus a source guard that fails if a
//! player-count branch comes back. Public API only.

use psfc_sim::ai::{generate_cpu_input, shot_quality_pm};
use psfc_sim::config::isqrt_i64;
use psfc_sim::input::{BTN_SHOOT, BTN_SPRINT};
use psfc_sim::{
    AutoSwitchMode, CpuDifficulty, FixtureSnapshot, Fp, InputFrame, MatchFormat, MatchPhase, MatchSimulation,
    MatchState, PlayerActionState, RulesProfile, RulesProfileChoice, SideController, TeamSide, Vec2, Vec3,
};

const HOME: usize = 0;
const AWAY: usize = 1;

fn edit(sim: &mut MatchSimulation, func: impl FnOnce(&mut MatchState)) {
    let mut st: MatchState = serde_json::from_slice(&sim.save_state().unwrap()).unwrap();
    func(&mut st);
    sim.load_state(&serde_json::to_vec(&st).unwrap()).unwrap();
}

/// An open-play lab in `format` with the given rule book where only the keepers and the players in
/// `keep` (home outfield indices) are on the pitch; everyone else is sent off. Both sides are
/// human-controlled with idle input unless a test drives them.
fn lab(eleven: bool, rules: RulesProfileChoice, keep: &[usize]) -> MatchSimulation {
    let mut snap = if eleven {
        FixtureSnapshot::sample_eleven_a_side(9_090)
    } else {
        FixtureSnapshot::sample_five_a_side(9_090)
    };
    snap.rules.home_controller = SideController::Human;
    snap.rules.away_controller = SideController::Human;
    snap.rules.profile = rules;
    let mut sim = MatchSimulation::new(&snap).unwrap();
    let keep = keep.to_vec();
    edit(&mut sim, move |st| {
        st.phase = MatchPhase::OpenPlay;
        for cs in &mut st.control_settings {
            cs.auto_switch_mode = AutoSwitchMode::Manual;
        }
        let half = st.format.half_length().to_milli();
        for side in [HOME, AWAY] {
            let sign = if side == HOME { -1 } else { 1 };
            for (idx, p) in st.players[side].iter_mut().enumerate() {
                p.vel = Vec2::ZERO;
                p.action = PlayerActionState::Normal;
                if idx == 0 {
                    p.pos = Vec2::from_milli(sign * (half - 500), 0);
                } else if !(side == HOME && keep.contains(&idx)) {
                    p.sent_off = true;
                    p.pos = Vec2::from_milli(0, st.format.pitch_width_mm);
                }
            }
        }
        st.ball.owner = None;
        st.ball.vel = Vec3::ZERO;
        st.ball.pass_in_flight = None;
        st.restart_touch_state = None;
    });
    sim
}

fn idle() -> [InputFrame; 2] {
    [InputFrame::IDLE, InputFrame::IDLE]
}

/// The same launch, the same flight, bounce and roll in both formats (ball physics has no format).
#[test]
fn same_ball_launch_travels_the_same_in_both_formats() {
    // A driven ground ball and a lofted ball that bounces, each from the same spot relative to the
    // centre spot, well inside both pitches and away from both keepers.
    for (vel, label) in [(Vec3::from_milli(13_500, 1_200, 0), "ground"), (Vec3::from_milli(12_000, -900, 7_500), "lofted")] {
        let mut track: Vec<Vec<Vec3>> = Vec::new();
        for eleven in [false, true] {
            let mut sim = lab(eleven, RulesProfileChoice::Laws, &[]);
            edit(&mut sim, |st| {
                st.ball.pos = Vec3::from_milli(-14_000, 3_000, if vel.z > Fp::ZERO { 200 } else { 0 });
                st.ball.vel = vel;
                st.ball.spin_top = Fp::from_milli(-800);
                st.ball.spin_side = Fp::from_milli(400);
            });
            let mut pts = Vec::new();
            for _ in 0..150 {
                sim.tick(&idle());
                pts.push(sim.state().ball.pos);
            }
            assert!(sim.state().ball.owner.is_none(), "{label}: nobody touched the ball");
            track.push(pts);
        }
        assert_eq!(track[0], track[1], "{label}: the ball flew differently in 5v5 and 11v11");
        let travelled = track[0][149].xy().dist(Vec2::from_milli(-14_000, 3_000));
        assert!(travelled > Fp::from_milli(12_000), "{label}: the ball travelled {travelled:?}");
    }
}

/// Sprints `ticks` ticks in `dir` (stick at full deflection with sprint held) and records the
/// player's speed and facing every tick.
fn run(sim: &mut MatchSimulation, dir: (i8, i8), ticks: u32, out: &mut Vec<(Fp, u16, i32)>) {
    for _ in 0..ticks {
        let input = InputFrame { move_x: dir.0, move_y: dir.1, buttons: BTN_SPRINT, ..InputFrame::IDLE };
        sim.tick(&[input, InputFrame::IDLE]);
        let p = &sim.state().players[HOME][1];
        out.push((p.vel.len(), p.facing_bam, p.stamina_permille));
    }
}

/// The same footballer accelerates, tops out, turns and tires the same in both formats; only the
/// rule book changes how stamina is spent (Rush: short-term only), whatever the format.
#[test]
fn same_player_moves_and_tires_the_same_in_both_formats() {
    let profile_run = |eleven: bool, rules: RulesProfileChoice| -> Vec<(Fp, u16, i32)> {
        let mut sim = lab(eleven, rules, &[1]);
        edit(&mut sim, |st| {
            st.controlled_idx = [1, 0];
            let p = &mut st.players[HOME][1];
            p.pos = Vec2::from_milli(-12_000, 9_000);
            p.facing_bam = 0;
            p.stamina_permille = 1_000;
            // The same footballer in both lineups.
            p.attributes.pace = 84;
            p.attributes.acceleration = 86;
            p.attributes.stamina = 78;
            p.attributes.dribbling = 80;
            p.attributes.strength = 70;
            st.ball.pos = Vec3::from_milli(5_000, -18_000, 0);
        });
        let mut out = Vec::new();
        // From rest: accelerate along +x, turn 90 degrees, then shuttle (stamina drain).
        run(&mut sim, (127, 0), 90, &mut out);
        run(&mut sim, (0, -127), 60, &mut out);
        for k in 0..4 {
            run(&mut sim, if k % 2 == 0 { (-127, 0) } else { (127, 0) }, 75, &mut out);
        }
        out
    };
    for rules in [RulesProfileChoice::Laws, RulesProfileChoice::Rush] {
        let five = profile_run(false, rules);
        let eleven = profile_run(true, rules);
        let top = five.iter().map(|s| s.0).max().unwrap();
        assert!(top > Fp::from_milli(8_000), "{rules:?}: a pace-84 sprinter tops 8 m/s, got {top:?}");
        assert_eq!(five, eleven, "{rules:?}: speed, facing or stamina differ between 5v5 and 11v11");
    }
    // The rule book, not the format, decides which stamina a sprint spends.
    let laws = profile_run(true, RulesProfileChoice::Laws);
    let rush = profile_run(true, RulesProfileChoice::Rush);
    assert_ne!(laws.last().unwrap().2, rush.last().unwrap().2, "long-term vs short-term stamina");
    assert!(RulesProfile::Laws.long_term_stamina() && !RulesProfile::Rush.long_term_stamina());
}

/// The same shot from the same spot relative to the goal is judged the same in both formats, and
/// the CPU makes the same decision with it: the goal and the strike are identical, only the pitch
/// behind the shooter is shorter.
#[test]
fn same_shot_gets_the_same_ai_evaluation_in_both_formats() {
    for (dist_mm, lat_mm) in [(9_000_i64, 1_500_i64), (16_000, -4_000), (24_000, 2_000), (28_000, 0)] {
        let mut q = Vec::new();
        let mut inputs = Vec::new();
        for eleven in [false, true] {
            let mut snap = if eleven {
                FixtureSnapshot::sample_eleven_a_side(7_171)
            } else {
                FixtureSnapshot::sample_five_a_side(7_171)
            };
            snap.rules.home_controller = SideController::Cpu(CpuDifficulty::Professional);
            snap.rules.away_controller = SideController::Human;
            snap.rules.profile = RulesProfileChoice::Laws;
            let mut sim = MatchSimulation::new(&snap).unwrap();
            edit(&mut sim, |st| {
                st.phase = MatchPhase::OpenPlay;
                let sign = TeamSide::Home.attack_sign(st.second_half_swapped());
                let gx = sign * st.format.half_length().to_milli();
                for side in [HOME, AWAY] {
                    for (idx, p) in st.players[side].iter_mut().enumerate() {
                        p.vel = Vec2::ZERO;
                        p.action = PlayerActionState::Normal;
                        if !(idx == 0 || (side == HOME && idx == 1)) {
                            p.sent_off = true;
                            p.pos = Vec2::from_milli(0, st.format.pitch_width_mm);
                        }
                    }
                }
                st.players[AWAY][0].pos = Vec2::from_milli(gx - sign * 600, 0);
                st.players[HOME][0].pos = Vec2::from_milli(-gx + sign * 600, 0);
                let p = &mut st.players[HOME][1];
                p.pos = Vec2::from_milli(gx - sign * dist_mm, lat_mm);
                p.facing_bam = if sign > 0 { 0 } else { 32_768 };
                p.stamina_permille = 1_000;
                st.ball.pos = Vec3::from_milli(gx - sign * (dist_mm - 300), lat_mm, 0);
                st.ball.vel = Vec3::ZERO;
                st.ball.owner = Some((TeamSide::Home, 1));
                st.controlled_idx = [1, 0];
                st.tick = 600;
            });
            let st = sim.state();
            q.push(shot_quality_pm(st, TeamSide::Home, 1, st.players[HOME][1].pos));
            inputs.push(generate_cpu_input(st, TeamSide::Home, CpuDifficulty::Professional));
        }
        assert_eq!(q[0], q[1], "{dist_mm} mm: shot quality differs between formats");
        assert_eq!(
            inputs[0].buttons & BTN_SHOOT,
            inputs[1].buttons & BTN_SHOOT,
            "{dist_mm} mm: the CPU shoots in one format and not the other"
        );
        let frame = |i: &InputFrame| (i.buttons, i.aim_x, i.aim_y, i.move_x, i.move_y);
        assert_eq!(frame(&inputs[0]), frame(&inputs[1]), "{dist_mm} mm: the CPU decides differently");
        if dist_mm <= 9_000 {
            assert_ne!(inputs[0].buttons & BTN_SHOOT, 0, "{dist_mm} mm: an open shot is taken");
        }
    }
}

/// The format's own measurements: the 11v11 format is the reference pitch (every scaled distance
/// reproduces its reference value), and the Rush pitch's markings come from its own fields.
#[test]
fn format_scaling_reproduces_the_reference_pitch() {
    let e = MatchFormat::eleven_a_side();
    for v in [1_000_i64, 6_500, 14_000, 25_000, 45_000] {
        assert_eq!((e.along(v), e.across(v), e.pitch_scaled(v), e.spacing(v), e.box_deep(v), e.box_wide(v)), (v, v, v, v, v, v));
    }
    assert_eq!((e.penalty_spot_distance_mm(), e.goal_area_depth_mm(), e.restart_distance_mm()), (11_000, 5_500, 9_150));
    let r = MatchFormat::five_a_side();
    assert_eq!(r.restart_distance_mm(), r.center_circle_radius_mm);
    assert_eq!(r.penalty_spot_distance_mm(), r.penalty_box_depth_mm * 2 / 3);
    // Space per outfielder is nearly the same (742 vs 714 m^2 a side), so player spacing is too.
    let sp = r.spacing(10_000);
    assert!((10_100..=10_300).contains(&sp), "Rush spacing of 10 m: {sp}");
    assert_eq!(isqrt_i64(1_000_000), 1_000);
    // The rule book is a property of the rules, never of the head count, once chosen.
    assert_eq!(RulesProfile::resolve(RulesProfileChoice::Rush, &e), RulesProfile::Rush);
    assert_eq!(RulesProfile::resolve(RulesProfileChoice::Laws, &r), RulesProfile::Laws);
    assert_eq!(RulesProfile::Rush.offside_zone_mm(&e), e.pitch_length_mm / 6);
    assert_eq!(RulesProfile::Laws.offside_zone_mm(&r), 0);
}

/// Guard: no player-count branch in the simulation. Format enters only through `MatchFormat`
/// (pitch, markings, player count as a quantity) and `RulesProfile`. The allowlist holds the places
/// that construct those: the `Auto` rule-book choice, the formation vocabulary (a 4-outfield
/// formation has single-player lines: fixo / ala / pivo) and the sample squads.
#[test]
fn no_format_branch_in_sim_source() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let forbidden = ["is_5v5", "is_11v11", "five_a_side: bool", "is_small_sided", "fmt_pick", "RUSH_CONTAIN_ZONE"];
    let allow = [
        // RulesProfile construction: `Auto` picks Rush for small-sided formats.
        ("referee.rs", "if format.players_per_side <= 6 {"),
    ];
    let mut bad = Vec::new();
    let mut files: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).collect();
    files.sort();
    for path in files.into_iter().filter(|p| p.extension().is_some_and(|x| x == "rs")) {
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        let src = std::fs::read_to_string(&path).unwrap();
        for (n, line) in src.lines().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            let pps = code.contains("players_per_side")
                && ["<=", ">=", "==", "!=", " < ", " > "].iter().any(|op| {
                    code.split("players_per_side").skip(1).any(|rest| rest.trim_start().starts_with(op.trim()))
                });
            let hit = forbidden.iter().any(|f| code.contains(f)) || pps;
            if hit && !allow.iter().any(|(f, l)| name == *f && code.trim() == *l) {
                bad.push(format!("{name}:{}: {}", n + 1, line.trim()));
            }
        }
    }
    assert!(bad.is_empty(), "format branches in psfc-sim/src (use MatchFormat geometry or RulesProfile):\n{}", bad.join("\n"));
}
