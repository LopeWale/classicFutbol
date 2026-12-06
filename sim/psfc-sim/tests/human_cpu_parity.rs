//! Human / CPU parity (`docs/human-cpu-parity.md`): the person's side and the CPU's side follow
//! the same rules, and the CPU's virtual user presses the buttons a person would.
//!
//! - The team plan treats the controlled player alike on both sides (never planned for).
//! - A keeper who gathered the ball at his feet in a dive distributes once he is up when the
//!   button was already held (a person, the CPU's virtual user, and the auto-pilot).
//! - The virtual user holds the aim on the left stick while it powers up, so a pass played
//!   through the human path goes where the same pass on the CPU path goes.

use psfc_sim::ai::suggest_cpu_input;
use psfc_sim::state::AI_NONE;
use psfc_sim::{
    CpuDifficulty, FixtureSnapshot, Fp, InputFrame, MatchPhase, MatchSimulation, MatchState, PlayerActionState,
    SideController, TeamSide, Vec2, Vec3, DIVE_KIND_FULL, GETUP_TOTAL_TICKS,
};

const HOME: usize = 0;
const AWAY: usize = 1;
const PRO: CpuDifficulty = CpuDifficulty::Professional;

fn edit(sim: &mut MatchSimulation, f: impl FnOnce(&mut MatchState)) {
    let mut st: MatchState = serde_json::from_slice(&sim.save_state().unwrap()).unwrap();
    f(&mut st);
    sim.load_state(&serde_json::to_vec(&st).unwrap()).unwrap();
}

fn sim_with(home: SideController, away: SideController, place: impl Fn(&mut MatchState)) -> MatchSimulation {
    let mut snap = FixtureSnapshot::sample_five_a_side(7_331);
    snap.rules.home_controller = home;
    snap.rules.away_controller = away;
    let mut sim = MatchSimulation::new(&snap).unwrap();
    edit(&mut sim, |st| {
        st.phase = MatchPhase::OpenPlay;
        for side in &mut st.players {
            for p in side.iter_mut() {
                p.vel = Vec2::ZERO;
                p.action = PlayerActionState::Normal;
            }
        }
        st.ball.vel = Vec3::ZERO;
        st.ball.pass_in_flight = None;
        st.restart_touch_state = None;
        st.ball.last_touch_team = None;
        st.ball.last_touch_player = None;
        place(st);
    });
    sim
}

/// One tick: the auto-piloted HOME side (when HOME is human) gets the CPU's suggestion, the other
/// frames are idle (CPU sides ignore theirs).
fn step(sim: &mut MatchSimulation, autopilot: bool) {
    let home = if autopilot { suggest_cpu_input(sim.state(), TeamSide::Home, PRO) } else { InputFrame::IDLE };
    sim.tick(&[home, InputFrame::IDLE]);
}

/// The plan's decisions (who presses, closes lanes, covers, marks, chases, contains).
fn plan_of(st: &MatchState, side: usize) -> (u8, u8, u8, u8, Vec<u8>, u8, u8) {
    let m = &st.ai_memory.borrow()[side];
    (m.presser, m.second_presser, m.third_presser, m.cover, m.mark_of.clone(), m.chaser, m.contain_mate)
}

/// (controlled home idx, home outfield positions, ball (mm), ball owned by the away carrier).
type Case = (usize, [(i64, i64); 4], (i64, i64), bool);

/// The same defending situations on a person's side (driven through the human path by the CPU's
/// own frame) and on a CPU side: the plan is identical, and it never plans for the controlled
/// player (not the cover, marks nobody, an engager-class body). FIFA runs one AI-teammate logic
/// for the non-controlled players of both teams; the controlled player belongs to his user.
#[test]
fn team_plan_treats_the_controlled_player_alike_on_both_sides() {
    // (controlled home idx, home positions, away carrier position): the controlled player near the
    // carrier, far from it with an AI teammate clearly faster (AI presser), and a loose ball.
    let cases: [Case; 3] = [
        (1, [(-6_000, 0), (-12_000, 8_000), (-12_000, -8_000), (-4_000, 9_000)], (-2_000, 1_000), true),
        (3, [(-7_000, 2_500), (-12_000, 8_000), (-20_000, -12_000), (-15_000, 12_000)], (-3_000, 2_000), true),
        (2, [(-9_000, 3_000), (-6_000, -2_000), (-14_000, 6_000), (-16_000, -8_000)], (-2_500, 0), false),
    ];
    for (case, &(ctrl, home_pos, ball, owned)) in cases.iter().enumerate() {
        let place = |st: &mut MatchState| {
            for (i, &(x, y)) in home_pos.iter().enumerate() {
                st.players[HOME][i + 1].pos = Vec2::from_milli(x, y);
                st.players[HOME][i + 1].facing_bam = 0;
            }
            for i in 1..st.players[AWAY].len() {
                st.players[AWAY][i].pos = Vec2::from_milli(6_000 + i as i64 * 1_500, -8_000 + i as i64 * 4_000);
            }
            st.players[AWAY][2].pos = Vec2::from_milli(ball.0 + 300, ball.1);
            st.players[AWAY][2].facing_bam = 32_768;
            st.ball.pos = Vec3::from_milli(ball.0, ball.1, 0);
            st.ball.owner = owned.then_some((TeamSide::Away, 2));
            st.controlled_idx = [ctrl, 2];
            // No switch this tick, so both paths plan around the same controlled player.
            st.switch_cooldown = [30, 30];
        };
        let mut human = sim_with(SideController::Human, SideController::Cpu(PRO), place);
        let mut cpu = sim_with(SideController::Cpu(PRO), SideController::Cpu(PRO), place);
        step(&mut human, true);
        step(&mut cpu, false);
        let (h, c) = (human.state(), cpu.state());
        assert_eq!(h.controlled_idx[HOME], ctrl, "case {case}: no switch on the human path");
        assert_eq!(c.controlled_idx[HOME], ctrl, "case {case}: no switch on the CPU path");
        let plan_h = plan_of(h, HOME);
        let plan_c = plan_of(c, HOME);
        assert_eq!(plan_h, plan_c, "case {case}: the human-path plan equals the CPU-path plan");
        let (presser, second, third, cover, marks, _, _) = plan_c;
        for (role, who) in [("AI presser", presser), ("second man", second), ("lane closer", third), ("cover", cover)] {
            assert_ne!(who as usize, ctrl, "case {case}: the controlled player is never the {role}");
        }
        assert_eq!(marks[ctrl], AI_NONE, "case {case}: the controlled player marks nobody");
        if case == 1 {
            assert_ne!(presser, AI_NONE, "case 1: an AI teammate clearly faster than the controlled player presses");
        }
    }
}

/// A keeper who gathered the ball at his feet in a dive (`gk_hold_ticks` 0) and is getting up
/// while his user already holds pass: once he is up, the held button is his press (the keeper's
/// counterpart of the outfield pre-contact buffer), for a person, for the CPU's virtual user, and
/// for the auto-pilot. Before, the edge-only rule left him on the ball for the rest of the half.
#[test]
fn keeper_distributes_after_gathering_at_his_feet_with_the_button_held() {
    let getup = u32::from(GETUP_TOTAL_TICKS[DIVE_KIND_FULL as usize]);
    for mode in ["person", "cpu", "autopilot"] {
        let home = if mode == "cpu" { SideController::Cpu(PRO) } else { SideController::Human };
        let mut sim = sim_with(home, SideController::Cpu(PRO), |st| {
            let hl = st.format.half_length().to_milli();
            let gk_pos = Vec2::from_milli(-hl + 2_000, 0);
            let gk = &mut st.players[HOME][0];
            gk.pos = gk_pos;
            gk.facing_bam = 0;
            gk.action = PlayerActionState::GettingUp {
                ticks_left: GETUP_TOTAL_TICKS[DIVE_KIND_FULL as usize],
                dir: Vec2::from_milli(0, 1_000),
                kind: DIVE_KIND_FULL,
            };
            gk.z = Fp::ZERO;
            gk.vz = Fp::ZERO;
            // Teammates open in front of him; opponents far away (nobody can take the ball).
            for i in 1..st.players[HOME].len() {
                st.players[HOME][i].pos = Vec2::from_milli(-hl + 12_000 + i as i64 * 3_000, -9_000 + i as i64 * 4_000);
            }
            for i in 1..st.players[AWAY].len() {
                st.players[AWAY][i].pos = Vec2::from_milli(hl - 6_000, -8_000 + i as i64 * 4_000);
            }
            st.ball.pos = Vec3::new(gk_pos.x + Fp::from_milli(350), gk_pos.y, Fp::ZERO);
            st.ball.owner = Some((TeamSide::Home, 0));
            st.ball.gk_hold_ticks = 0;
            st.ball.last_touch_team = Some(TeamSide::Home);
            st.ball.last_touch_player = Some((TeamSide::Home, 0));
            st.controlled_idx = [1, 1];
            // The button went down during the dive and is still held.
            st.prev_buttons = [psfc_sim::input::BTN_PASS, 0];
        });
        let mut released_at = None;
        for t in 1..=getup + 90 {
            let frame = match mode {
                // The person keeps holding pass through the get-up and a little after it, then
                // lets go (he never presses it again).
                "person" => InputFrame {
                    move_x: 127,
                    buttons: if t <= getup + 8 { psfc_sim::input::BTN_PASS } else { 0 },
                    ..InputFrame::IDLE
                },
                "autopilot" => suggest_cpu_input(sim.state(), TeamSide::Home, PRO),
                _ => InputFrame::IDLE,
            };
            sim.tick(&[frame, InputFrame::IDLE]);
            if sim.state().ball.owner != Some((TeamSide::Home, 0)) {
                released_at = Some(t);
                break;
            }
        }
        let t = released_at.unwrap_or_else(|| {
            panic!(
                "{mode}: the keeper never distributed the ball at his feet (action {:?})",
                sim.state().players[HOME][0].action
            )
        });
        assert!(t <= getup + 60, "{mode}: distributed {t} ticks after the get-up began ({getup} to get up)");
    }
}

/// The CPU's virtual user aims the way a pad user does: while it powers up a pass, its left
/// stick holds the pass aim (a person aims with the left stick, re-read at the release), not
/// the direction the carrier is gliding.
#[test]
fn virtual_user_holds_the_aim_on_the_left_stick_while_powering_up() {
    for home in [SideController::Human, SideController::Cpu(PRO)] {
        let sim = sim_with(home, SideController::Cpu(PRO), |st| {
            let c = &mut st.players[HOME][2];
            c.pos = Vec2::from_milli(-4_000, 0);
            c.vel = Vec2::from_milli(5_000, 0);
            c.facing_bam = 0;
            c.action = PlayerActionState::Charging {
                button: psfc_sim::input::BTN_PASS,
                ticks: 2,
                finesse: false,
                aim: Vec2::from_milli(0, 1_000),
            };
            st.ball.pos = Vec3::from_milli(-3_600, 0, 0);
            st.ball.owner = Some((TeamSide::Home, 2));
            st.controlled_idx = [2, 1];
            // An opponent at his shoulder: the old frame steered the glide away from him.
            st.players[AWAY][1].pos = Vec2::from_milli(-2_600, 900);
        });
        let frame = suggest_cpu_input(sim.state(), TeamSide::Home, PRO);
        let mv = frame.move_vec();
        assert!(mv.len() > Fp::from_milli(900), "{home:?}: the left stick is held");
        assert!(
            mv.normalize_or_zero().dot(Vec2::from_milli(0, 1_000)) > Fp::from_milli(990),
            "{home:?}: the left stick holds the pass aim, got {mv:?}"
        );
    }
}

/// The same pass decision played through the human path (auto-pilot) and through the CPU path
/// launches toward the same teammate: the human path reads the virtual user's aim from the left
/// stick and its planned power, as the CPU path does from its frame.
#[test]
fn auto_piloted_pass_goes_to_the_teammate_the_cpu_pass_goes_to() {
    let place = |st: &mut MatchState| {
        let pos = [(-6_000, 0), (-2_000, 7_000), (2_000, -6_000), (-12_000, -4_000)];
        for (i, &(x, y)) in pos.iter().enumerate() {
            st.players[HOME][i + 1].pos = Vec2::from_milli(x, y);
            st.players[HOME][i + 1].facing_bam = 0;
        }
        for i in 1..st.players[AWAY].len() {
            st.players[AWAY][i].pos = Vec2::from_milli(14_000 + i as i64 * 1_000, -9_000 + i as i64 * 5_000);
        }
        // A presser closing on the carrier makes him pass rather than carry.
        st.players[AWAY][1].pos = Vec2::from_milli(-4_300, 600);
        st.ball.pos = Vec3::from_milli(-5_600, 0, 0);
        st.ball.owner = Some((TeamSide::Home, 1));
        st.controlled_idx = [1, 1];
    };
    let mut receivers = Vec::new();
    for autopilot in [false, true] {
        let home = if autopilot { SideController::Human } else { SideController::Cpu(PRO) };
        let mut sim = sim_with(home, SideController::Cpu(PRO), place);
        let mut got = None;
        for _ in 0..120 {
            step(&mut sim, autopilot);
            if let Some(pf) = sim.state().ball.pass_in_flight.as_ref().filter(|pf| pf.team == TeamSide::Home) {
                got = Some(pf.intended_receiver_idx);
                break;
            }
        }
        receivers.push(got.unwrap_or_else(|| panic!("autopilot={autopilot}: no pass within 2 s")));
    }
    assert_eq!(receivers[0], receivers[1], "CPU path and human path pass to the same teammate");
}

/// The CPU's virtual user drives its controlled player through the same intent layer on a human
/// side (its frame is tagged `RESERVED_VIRTUAL_USER_FLAG`) as on a CPU side: from the identical
/// state the controlled player moves bit-identically. A person's pad (no tag) keeps the stick path.
#[test]
fn virtual_user_frame_moves_the_controlled_player_like_the_cpu() {
    let place = |st: &mut MatchState| {
        let pos = [(-6_000, 1_000), (-12_000, 8_000), (-12_000, -8_000), (-18_000, 2_000)];
        for (i, &(x, y)) in pos.iter().enumerate() {
            st.players[HOME][i + 1].pos = Vec2::from_milli(x, y);
            st.players[HOME][i + 1].vel = Vec2::from_milli(2_000, -1_500);
        }
        for i in 1..st.players[AWAY].len() {
            st.players[AWAY][i].pos = Vec2::from_milli(6_000 + i as i64 * 1_500, -8_000 + i as i64 * 4_000);
        }
        st.players[AWAY][2].pos = Vec2::from_milli(-2_000, 0);
        st.ball.pos = Vec3::from_milli(-2_300, 0, 0);
        st.ball.owner = Some((TeamSide::Away, 2));
        st.controlled_idx = [1, 2];
        st.switch_cooldown = [30, 30];
    };
    let mut cpu = sim_with(SideController::Cpu(PRO), SideController::Cpu(PRO), place);
    let mut human = sim_with(SideController::Human, SideController::Cpu(PRO), place);
    for t in 0..2 {
        // The CPU builds its frame inside `tick`, after advancing the tick counter.
        let mut probe: MatchState = serde_json::from_slice(&cpu.save_state().unwrap()).unwrap();
        probe.tick += 1;
        let frame = suggest_cpu_input(&probe, TeamSide::Home, PRO);
        assert!(frame.is_virtual_user_frame(), "the suggestion is tagged as the virtual user");
        cpu.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        human.tick(&[frame, InputFrame::IDLE]);
        let (a, b) = (&cpu.state().players[HOME][1], &human.state().players[HOME][1]);
        assert_eq!(a.pos, b.pos, "tick {t}: the controlled player's position differs");
        assert_eq!(a.vel, b.vel, "tick {t}: the controlled player's velocity differs");
    }
}

/// Where the shot `sim` has just launched crosses the HOME side's target goal line (mm), from the
/// ball's launch direction (before swerve and dip), or `None` if no HOME shot has been launched.
fn shot_crossing_mm(sim: &MatchSimulation) -> Option<i64> {
    let st = sim.state();
    if st.ball.owner.is_some() || st.ball.shot_launched_tick == 0 || st.ball.last_touch_team != Some(TeamSide::Home) {
        return None;
    }
    let sign = TeamSide::Home.attack_sign(st.second_half_swapped());
    let goal_x = Fp::from_milli(sign * st.format.half_length().to_milli());
    let (p, v) = (st.ball.pos.xy(), st.ball.vel.xy());
    let toward = v.x.mul(Fp::from_int(sign as i32));
    (toward > Fp::ZERO).then(|| (p.y + (goal_x - p.x).abs().mul(v.y).div(toward)).to_milli())
}

/// The auto-pilot (the CPU's virtual user on a human side) shoots through the side's Shot
/// Assistance like a person: it tilts the stick so that the assisted shot goes to the corner it
/// picked, the corner the same decision on the CPU path shoots at. Its old frame pointed the CPU's
/// world-space ray at the corner, which Shot Assistance reads as a person's tilt across the goal
/// frame, and put the shot about a metre nearer the middle of the goal.
#[test]
fn auto_piloted_shot_goes_to_the_corner_the_cpu_shot_goes_to() {
    let place = |st: &mut MatchState| {
        let sign = TeamSide::Home.attack_sign(st.second_half_swapped());
        let gx = st.format.half_length().to_milli() * sign;
        let pos = [(gx - sign * 7_000, 1_500), (-6_000, 6_000), (-6_000, -6_000), (-14_000, 0)];
        for (i, &(x, y)) in pos.iter().enumerate() {
            st.players[HOME][i + 1].pos = Vec2::from_milli(x, y);
            st.players[HOME][i + 1].facing_bam = Vec2::new(Fp::from_int(sign as i32), Fp::ZERO).to_bam();
            // Shooting 105 carries no shot error (`105 - Shooting` points): the test reads the aim.
            st.players[HOME][i + 1].attributes.shooting = 105;
        }
        // Their keeper set off-centre on the shooter's side; every defender far from the play.
        st.players[AWAY][0].pos = Vec2::from_milli(gx - sign * 600, 900);
        for i in 1..st.players[AWAY].len() {
            st.players[AWAY][i].pos = Vec2::from_milli(-gx * 6 / 10, -9_000 + i as i64 * 4_500);
        }
        st.ball.pos = Vec3::from_milli(gx - sign * 6_700, 1_500, 0);
        st.ball.owner = Some((TeamSide::Home, 1));
        st.controlled_idx = [1, 1];
    };
    let probe = sim_with(SideController::Cpu(PRO), SideController::Cpu(PRO), place);
    let st = probe.state();
    // The Professional corner away from the keeper (`LevelProfile::shot_aim_pm`).
    let corner_mm = -(st.format.goal_half_width().to_milli() * psfc_sim::ai::level_profile(PRO).shot_aim_pm / 1_000);
    let mut crossings = Vec::new();
    for autopilot in [false, true] {
        let home = if autopilot { SideController::Human } else { SideController::Cpu(PRO) };
        let mut sim = sim_with(home, SideController::Cpu(PRO), place);
        let mut got = None;
        for _ in 0..90 {
            step(&mut sim, autopilot);
            if let Some(y) = shot_crossing_mm(&sim) {
                got = Some(y);
                break;
            }
        }
        crossings.push(got.unwrap_or_else(|| panic!("autopilot={autopilot}: no shot within 1.5 s")));
    }
    for (path, y) in ["CPU path", "human path"].into_iter().zip(&crossings) {
        assert!((y - corner_mm).abs() <= 450, "{path}: the shot crosses at {y} mm, the corner is {corner_mm} mm");
    }
}

/// The virtual user presses Teammate Contain (the second man on the carrier) like a good user:
/// only from World Class, only while its controlled player engages the carrier, and only inside
/// the level's zone in front of its own goal (on this 5v5 pitch two thirds of the 11v11 zone:
/// World Class 14 m, Legendary its own third). The same frame comes out on a CPU side and on an
/// auto-piloted human side.
#[test]
fn virtual_user_calls_teammate_contain_in_its_danger_zone_from_world_class() {
    use psfc_sim::ai::generate_cpu_input;
    use psfc_sim::input::BTN_TEAMMATE_CONTAIN;
    // `x_frac` places the away carrier that share of half the pitch length from the home goal line.
    let place = |x_frac: i64| {
        move |st: &mut MatchState| {
            let sign = TeamSide::Home.attack_sign(st.second_half_swapped());
            let half = st.format.half_length().to_milli();
            let own_x = -sign * half;
            let cx = own_x + sign * half * x_frac / 1_000;
            // The home controlled player goal-side of the carrier, his teammates in their own half
            // but far from the carrier, so no AI teammate is clearly faster to him.
            st.players[HOME][1].pos = Vec2::from_milli(cx - sign * 2_000, 0);
            for (i, y) in [(2, 12_000), (3, -12_000), (4, 0)] {
                st.players[HOME][i].pos = Vec2::from_milli(own_x + sign * 3_000, y);
            }
            st.players[AWAY][2].pos = Vec2::from_milli(cx, 0);
            for i in [1, 3, 4] {
                st.players[AWAY][i].pos = Vec2::from_milli(-own_x * 9 / 10, -12_000 + i as i64 * 5_000);
            }
            st.ball.pos = Vec3::from_milli(cx + sign * 300, 0, 0);
            st.ball.owner = Some((TeamSide::Away, 2));
            st.ball.possession_grace_ticks = 0;
            st.controlled_idx = [1, 2];
        }
    };
    for d in CpuDifficulty::ALL {
        // The zone is a fraction of the half-length from the own goal line on any pitch.
        let zone = psfc_sim::ai::level_profile(d).teammate_contain_zone_pm;
        assert_eq!(zone > 0, d.level() >= CpuDifficulty::WorldClass.level(), "{d:?}: zone {zone}");
        for x_frac in [300, 550, 800, 1_400] {
            let cpu = sim_with(SideController::Cpu(d), SideController::Cpu(d), place(x_frac));
            let human = sim_with(SideController::Human, SideController::Cpu(d), place(x_frac));
            let on_cpu = generate_cpu_input(cpu.state(), TeamSide::Home, d).buttons & BTN_TEAMMATE_CONTAIN != 0;
            let on_human = suggest_cpu_input(human.state(), TeamSide::Home, d).buttons & BTN_TEAMMATE_CONTAIN != 0;
            assert_eq!(on_cpu, x_frac < zone, "{d:?}, carrier at {x_frac} permille: CPU path");
            assert_eq!(on_human, on_cpu, "{d:?}, carrier at {x_frac} permille: the auto-pilot presses what the CPU presses");
        }
    }
}
