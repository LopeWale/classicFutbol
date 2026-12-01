//! Regression tests for the two round-5 complaints: a grounded keeper lying through a dead-ball
//! get-up budget while a live rebound sat next to him, and the contact contest acting on the
//! human-controlled player. Since the one-body round (`docs/body-contact-and-jostling.md`, "One
//! body") the human-controlled player and every CPU body share one contact model, one locomotion
//! and fatigue model and one reach per action: contact displaces, slows, stumbles or floors any
//! body and can force a touch, but never jostle-locks, turns or reverses it, and a contact stumble
//! keeps the body's own steering (the stick for the human, the AI intent for the CPU).

use psfc_sim::avoidance::{absorbed_share, contact_project, Body};
use psfc_sim::input::BTN_SPRINT;
use psfc_sim::sim::{SCRAMBLE_BALL_RANGE_MM, SCRAMBLE_GETUP_TICKS};
use psfc_sim::{
    CpuDifficulty, FixtureSnapshot, Fp, InputFrame, MatchPhase, MatchSimulation, MatchState,
    PlayerActionState, SideController, TeamSide, Vec2, Vec3, BTN_PACE_CONTROL, DIVE_GROUND_TICKS,
    DIVE_KIND_FULL, DIVE_TOTAL_TICKS, GETUP_TOTAL_TICKS,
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

/// Driven-input human match: the controlled player runs a fixed stick pattern against CPU Hard
/// for `ticks` ticks. Calls `each` after every tick.
fn driven_human_match(seed: u64, ticks: u32, mut each: impl FnMut(u32, &MatchState)) {
    let mut snap = FixtureSnapshot::sample_five_a_side(seed);
    snap.rules.half_duration_ticks = 4 * 60 * 60;
    snap.rules.home_controller = SideController::Human;
    snap.rules.away_controller = SideController::Cpu(CpuDifficulty::WorldClass);
    let mut sim = MatchSimulation::new(&snap).unwrap();
    for t in 0..ticks {
        // Run the controlled player around the pitch so he meets CPU bodies from every angle,
        // protecting the ball on every other leg.
        let phase = (t / 240) % 4;
        let (mx, my): (i8, i8) = match phase {
            0 => (100, 0),
            1 => (70, 70),
            2 => (-100, 0),
            _ => (0, -100),
        };
        let buttons = if (t / 480) % 2 == 1 { BTN_PACE_CONTROL } else { 0 };
        let human = InputFrame {
            move_x: mx,
            move_y: my,
            buttons,
            ..InputFrame::IDLE
        };
        sim.tick(&[human, InputFrame::IDLE]);
        each(t, sim.state());
        if matches!(sim.state().phase, MatchPhase::FullTime) {
            break;
        }
    }
}

#[test]
fn human_controlled_player_keeps_steering_authority_in_contact() {
    let mut contact_ticks = 0u32;
    // Two seeds: how often CPU bodies meet the driven human depends on the CPU's level profile
    // (contain distance, timed tackles); the steering bounds are checked on every contact tick.
    for seed in [11, 12] {
        driven_human_match(seed, 9_000, |t, st| {
            let ctrl = st.controlled_idx[HOME];
            let p = &st.players[HOME][ctrl];
            // No jostle lock opens for anyone (FIFA 12 removed FIFA 11's paired lock for all 22).
            for side in [HOME, AWAY] {
                for (i, q) in st.players[side].iter().enumerate() {
                    assert_eq!(q.jostle_partner, 0, "tick {t}: player {side}/{i} locked in a jostle");
                }
            }
            // A contact stumble keeps him in Normal (the stick stays live); only a fall floors him.
            if p.contact_stumble_ticks > 0 {
                assert!(
                    matches!(p.action, PlayerActionState::Normal | PlayerActionState::Cooldown { .. } | PlayerActionState::Charging { .. }),
                    "tick {t}: contact stumble removed control ({:?})",
                    p.action
                );
                assert!((600..=800).contains(&p.contact_stumble_speed_milli));
            }
            // Steering authority: on every open-play contact tick the end-of-tick velocity keeps
            // the heading of his own command: never reversed, never more than 30 % of the command
            // sideways, never faster than the command (contact may slow him, never steer him).
            let cmd = p.steer_debug.pre_contact;
            if !matches!(st.phase, MatchPhase::OpenPlay)
                || p.steer_debug.tick != st.tick
                || !matches!(p.action, PlayerActionState::Normal)
                || cmd.len() < Fp::from_milli(500)
                || !p.contact.in_contact
            {
                return;
            }
            contact_ticks += 1;
            let u = cmd.normalize_or_zero();
            let along = p.vel.dot(u);
            let lat = (p.vel - u.scale(along)).len();
            assert!(along >= Fp::ZERO, "tick {t}: contact reversed the human (cmd {cmd:?}, vel {:?})", p.vel);
            assert!(
                lat <= cmd.len().mul(Fp::from_milli(300)) + Fp::from_milli(2),
                "tick {t}: contact turned the human (cmd {cmd:?}, vel {:?})",
                p.vel
            );
            assert!(along <= cmd.len() + Fp::from_milli(2), "tick {t}: contact pushed the human past his command");
        });
    }
    assert!(contact_ticks > 50, "the driven matches produced only {contact_ticks} contact ticks");
}

/// Open-play lab: HOME carrier (the controlled player, slot 1) at the centre spot running +x,
/// an AWAY body (not the away side's controlled player) placed `gap_mm` ahead of him running -x.
fn head_on_lab(carrier_mm_s: i64, defender_mm_s: i64, gap_mm: i64) -> MatchSimulation {
    head_on_lab_with(SideController::Human, carrier_mm_s, defender_mm_s, gap_mm)
}

/// [`head_on_lab`] with the HOME side run by `home`. The away side is a human side whose
/// controlled player (slot 3) stands idle far away, so the away body in contact (slot 1) is an
/// AI-driven body in both runs of a human-vs-CPU comparison.
fn head_on_lab_with(home: SideController, carrier_mm_s: i64, defender_mm_s: i64, gap_mm: i64) -> MatchSimulation {
    let mut snap = FixtureSnapshot::sample_five_a_side(4_242);
    snap.rules.home_controller = home;
    snap.rules.away_controller = SideController::Human;
    let mut sim = MatchSimulation::new(&snap).unwrap();
    edit(&mut sim, |st| {
        st.phase = MatchPhase::OpenPlay;
        let hl = st.format.half_length().to_milli();
        let n = st.players[HOME].len();
        for side in [HOME, AWAY] {
            for idx in 0..n {
                let p = &mut st.players[side][idx];
                let x = if side == HOME { -hl + 2_000 } else { hl - 2_000 };
                p.pos = Vec2::from_milli(x, -9_000 + (idx as i64) * 4_000);
                p.vel = Vec2::ZERO;
                p.action = PlayerActionState::Normal;
            }
        }
        st.controlled_idx = [1, 3];
        let c = &mut st.players[HOME][1];
        c.pos = Vec2::ZERO;
        c.vel = Vec2::from_milli(carrier_mm_s, 0);
        c.facing_bam = 0;
        let d = &mut st.players[AWAY][1];
        d.pos = Vec2::from_milli(gap_mm, 0);
        d.vel = Vec2::from_milli(-defender_mm_s, 0);
        d.facing_bam = 0x8000;
        st.ball.owner = Some((TeamSide::Home, 1));
        st.ball.pos = Vec3::from_milli(250, -300, 0);
        st.ball.vel = Vec3::from_milli(carrier_mm_s, 0, 0);
        st.ball.possession_grace_ticks = 0;
        st.ball.pass_in_flight = None;
        st.restart_touch_state = None;
        st.prev_buttons = [0, 0];
    });
    sim
}

fn stick(mx: i8, my: i8) -> InputFrame {
    InputFrame {
        move_x: mx,
        move_y: my,
        ..InputFrame::IDLE
    }
}

#[test]
fn torso_impact_stumbles_the_human_carrier_without_taking_the_stick() {
    // A 5 m/s defender crashes into a 5 m/s carrier, torsos already overlapping (0.10 m apart):
    // after the shell pass the bodies are still inside the 0.50 m hard core, a torso impact in the
    // stumble band of the one-body ladder. (In free movement the non-penetration constraint stops
    // bodies at the 0.81 m shell, so torso impacts come from lunges, slides and pile-ups.)
    let mut sim = head_on_lab(5_000, 5_000, 100);
    let ball_before = sim.state().ball.pos.xy();
    sim.tick(&[stick(127, 0), InputFrame::IDLE]);
    let st = sim.state();
    let c = &st.players[HOME][1];
    assert!(
        (18..=60).contains(&c.contact_stumble_ticks),
        "human carrier stumble ticks {} (action {:?})",
        c.contact_stumble_ticks,
        c.action
    );
    assert!((600..=800).contains(&c.contact_stumble_speed_milli));
    assert!(matches!(c.action, PlayerActionState::Normal), "a stumble must not floor the carrier: {:?}", c.action);
    assert_eq!(st.ball.owner, Some((TeamSide::Home, 1)), "a contact stumble keeps the ball");
    assert!(c.vel.x >= Fp::ZERO, "contact reversed the carrier: {:?}", c.vel);
    // Forced touch: the ball left the carrier's line.
    let off_line = (st.ball.pos.xy() - ball_before).y.abs();
    assert!(off_line >= Fp::from_milli(250), "forced touch moved the ball only {off_line:?} off line");
    // Displaced like a FIFA 12-17 carrier: he lost ground along x to the defender.
    assert!(c.pos.x < Fp::from_milli(5_000 / 60), "the human carrier was not displaced: {:?}", c.pos);
    // The stick still steers during the stumble: turn to +y and the velocity follows within
    // a few ticks, at the stumble's reduced speed.
    let top = {
        let mut free = head_on_lab(5_000, 0, 20_000);
        for _ in 0..40 {
            free.tick(&[stick(0, 127), InputFrame::IDLE]);
        }
        free.state().players[HOME][1].vel.len()
    };
    for _ in 0..8 {
        sim.tick(&[stick(0, 127), InputFrame::IDLE]);
    }
    let c = &sim.state().players[HOME][1];
    assert!(c.contact_stumble_ticks > 0, "the stumble should still run");
    assert!(c.vel.y > c.vel.x.abs(), "stick ignored during the stumble: {:?}", c.vel);
    assert!(c.vel.len() < top, "stumble did not slow him: {:?} vs free {top:?}", c.vel.len());
}

#[test]
fn hard_torso_impact_floors_the_human_carrier_like_any_body() {
    // One outcome ladder for every body (FIFA 12: "both or just one of you may end up in a heap"):
    // a head-on crash at 8 m/s each, torsos overlapping, is in the fall band, so the
    // human-controlled carrier is floored and releases the ball exactly as a CPU carrier would.
    let mut sim = head_on_lab(8_000, 8_000, 100);
    sim.tick(&[stick(127, 0), InputFrame::IDLE]);
    let st = sim.state();
    let c = &st.players[HOME][1];
    let d = &st.players[AWAY][1];
    let floored = |a: &PlayerActionState| matches!(a, PlayerActionState::Stumbled { .. });
    assert!(floored(&c.action) || floored(&d.action), "an 8 m/s torso crash floored nobody: {:?} / {:?}", c.action, d.action);
    if floored(&c.action) {
        assert_ne!(st.ball.owner, Some((TeamSide::Home, 1)), "a floored carrier must release the ball");
    }
}

#[test]
fn human_and_cpu_bodies_get_identical_physics_in_the_identical_situation() {
    // The same torso impact twice: once with the HOME side driven by the user's pad, once by the
    // CPU, with the pad sending exactly the frame the CPU's virtual user sends. Everything below
    // the intent (locomotion, fatigue, contact response, outcome ladder, forced touch) must be
    // bit-identical: the controller only decides where the intent comes from.
    let (mut stumbled, mut fell) = (false, false);
    for (carrier, defender, gap) in [(5_000, 5_000, 100), (8_000, 8_000, 100), (6_500, 2_000, 300), (4_000, 0, 700)] {
        let mut cpu = head_on_lab_with(SideController::Cpu(CpuDifficulty::Professional), carrier, defender, gap);
        let mut human = head_on_lab_with(SideController::Human, carrier, defender, gap);
        // The CPU generates its frame inside `tick` after advancing the tick counter.
        let mut probe: MatchState = serde_json::from_slice(&cpu.save_state().unwrap()).unwrap();
        probe.tick += 1;
        let mut frame = psfc_sim::ai::suggest_cpu_input(&probe, TeamSide::Home, CpuDifficulty::Professional);
        // A person's pad: the same stick and buttons without the virtual-user tag, so the human
        // side keeps the pad's intent layer (the stick is never filtered).
        frame.reserved &= !psfc_sim::input::RESERVED_VIRTUAL_USER_FLAG;
        cpu.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        human.tick(&[frame, InputFrame::IDLE]);
        let (a, b) = (cpu.state(), human.state());
        for (side, idx) in [(HOME, 1), (AWAY, 1)] {
            let (pa, pb) = (&a.players[side][idx], &b.players[side][idx]);
            let tag = format!("{carrier}/{defender} mm/s, player {side}/{idx}");
            assert_eq!(pa.pos, pb.pos, "{tag}: position differs");
            assert_eq!(pa.vel, pb.vel, "{tag}: velocity differs");
            assert_eq!(pa.contact, pb.contact, "{tag}: contact word differs");
            assert_eq!(pa.contact_stumble_ticks, pb.contact_stumble_ticks, "{tag}: stumble differs");
            assert_eq!(pa.contact_stumble_speed_milli, pb.contact_stumble_speed_milli, "{tag}: stumble speed differs");
            assert_eq!(pa.balance_budget, pb.balance_budget, "{tag}: Balance budget differs");
            assert_eq!(
                std::mem::discriminant(&pa.action),
                std::mem::discriminant(&pb.action),
                "{tag}: action differs ({:?} vs {:?})",
                pa.action,
                pb.action
            );
        }
        assert_eq!(a.ball.owner, b.ball.owner, "{carrier}/{defender}: ball owner differs");
        assert_eq!(a.ball.pos, b.ball.pos, "{carrier}/{defender}: forced touch differs");
        let c = &a.players[HOME][1];
        stumbled |= c.contact_stumble_ticks > 0;
        fell |= matches!(c.action, PlayerActionState::Stumbled { .. })
            || matches!(a.players[AWAY][1].action, PlayerActionState::Stumbled { .. });
    }
    assert!(stumbled && fell, "the cases must cover a stumble and a fall (stumble {stumbled}, fall {fell})");
}

#[test]
fn controlled_player_steers_out_of_side_contact_immediately() {
    // Carrier runs +x with an opponent held at 0.70 m on his left (+y, inside the 0.82 m contact
    // distance) at the same velocity. The stick swings to -y (away from the opponent): contact
    // never holds him, so the velocity turns with the stick on the next ticks exactly as it does
    // with nobody nearby.
    let run = |with_opponent: bool| -> Vec<Vec2> {
        let mut sim = head_on_lab(5_000, 0, 30_000);
        let mut out = Vec::new();
        for t in 0..20 {
            if with_opponent {
                edit(&mut sim, |st| {
                    let c = st.players[HOME][1].clone();
                    let d = &mut st.players[AWAY][1];
                    d.pos = c.pos + Vec2::from_milli(0, 700);
                    d.vel = c.vel;
                    d.action = PlayerActionState::Normal;
                });
            }
            let input = if t < 10 { stick(127, 0) } else { stick(0, -127) };
            sim.tick(&[input, InputFrame::IDLE]);
            out.push(sim.state().players[HOME][1].vel);
        }
        out
    };
    let near = run(true);
    let free = run(false);
    // Moving away from the opponent is never held back: the turn toward -y is at least 90 % of
    // the free run's on every tick.
    for t in 11..20 {
        assert!(near[t].y < Fp::ZERO, "tick {t}: stick ignored in contact: {:?}", near[t]);
        assert!(
            near[t].y <= free[t].y.mul(Fp::from_milli(900)),
            "tick {t}: contact held the turn back ({:?} vs free {:?})",
            near[t],
            free[t]
        );
    }
    assert!(near[13].y < Fp::from_milli(-1_000), "no turn within 3 ticks: {:?}", near[13]);
}

#[test]
fn stamina_lowers_the_controlled_players_top_speed() {
    // One fatigue model: the controlled player's sprint top speed scales with
    // `0.76 + 0.24 * stamina` like every CPU body's (no exemption for the human).
    let top = |stamina: i32| -> Fp {
        let mut sim = head_on_lab(0, 0, 30_000);
        let mut best = Fp::ZERO;
        for _ in 0..150 {
            edit(&mut sim, |st| {
                let p = &mut st.players[HOME][1];
                p.stamina_permille = stamina;
                // No dribble knock-on burst (x1.065): compare the fatigue scale alone.
                p.run_boost_ticks = 0;
            });
            let input = InputFrame {
                move_x: 127,
                buttons: BTN_SPRINT,
                ..InputFrame::IDLE
            };
            sim.tick(&[input, InputFrame::IDLE]);
            best = best.max(sim.state().players[HOME][1].vel.len());
        }
        best
    };
    let fresh = top(1_000);
    // 600 permille: just above the 5v5 Rush short-term stamina floor (580), which a sprint tick
    // would otherwise lift a lower value to.
    let tired = top(600);
    let ratio = tired.div(fresh).to_milli();
    // 0.76 + 0.24 * 0.6 = 0.904.
    assert!((890..=920).contains(&ratio), "tired / fresh top speed {ratio} permille ({tired:?} / {fresh:?})");
}

/// Open-play lab for one interception: an AWAY pass rolls at 12 m/s past the HOME body in slot 2
/// (the side's controlled player) at a lateral miss distance of `miss_mm`; returns whether he
/// intercepted it on the first tick.
fn intercept_lab(home: SideController, miss_mm: i64) -> bool {
    let mut snap = FixtureSnapshot::sample_five_a_side(4_242);
    snap.rules.home_controller = home;
    snap.rules.away_controller = SideController::Cpu(CpuDifficulty::Professional);
    let mut sim = MatchSimulation::new(&snap).unwrap();
    edit(&mut sim, |st| {
        st.phase = MatchPhase::OpenPlay;
        let hl = st.format.half_length().to_milli();
        let n = st.players[HOME].len();
        for side in [HOME, AWAY] {
            for idx in 0..n {
                let p = &mut st.players[side][idx];
                let x = if side == HOME { -hl + 2_000 } else { hl - 2_000 };
                p.pos = Vec2::from_milli(x, -9_000 + (idx as i64) * 4_000);
                p.vel = Vec2::ZERO;
                p.action = PlayerActionState::Normal;
            }
        }
        st.controlled_idx = [2, 3];
        let d = &mut st.players[HOME][2];
        d.pos = Vec2::ZERO;
        d.facing_bam = 0;
        st.ball.owner = None;
        st.ball.pos = Vec3::from_milli(-150, miss_mm, 0);
        st.ball.vel = Vec3::from_milli(12_000, 0, 0);
        st.ball.pass_in_flight = None;
        st.ball.shot_launched_tick = 0;
        st.ball.kicker_lockout = None;
        st.ball.last_touch_team = Some(TeamSide::Away);
        st.ball.last_touch_player = Some((TeamSide::Away, 3));
        st.restart_touch_state = None;
        st.prev_buttons = [0, 0];
    });
    sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
    sim.state().ball.owner == Some((TeamSide::Home, 2))
}

#[test]
fn interception_reach_is_the_same_for_the_human_and_the_cpu() {
    // One interception reach for every body (FIFA 10-12: no user reach bonus): the controlled
    // defender reaches a ball 0.40 m away and not one 0.58 m away, whoever controls him (the
    // human-only 0.63 m reach is gone).
    for home in [SideController::Human, SideController::Cpu(CpuDifficulty::Professional)] {
        assert!(intercept_lab(home, 400), "{home:?}: missed a ball 0.40 m away");
        assert!(!intercept_lab(home, 580), "{home:?}: reached a ball 0.58 m away");
    }
    // The reach functions take no controller at all, only the action's base and the attribute.
    use psfc_sim::sim::{defensive_reach_mm, INTERCEPT_REACH_MM, STAND_TACKLE_BOOT_REACH_MM, STEP_IN_REACH_MM};
    assert_eq!(defensive_reach_mm(INTERCEPT_REACH_MM, 90), INTERCEPT_REACH_MM);
    assert_eq!(defensive_reach_mm(STEP_IN_REACH_MM, 90), STEP_IN_REACH_MM);
    assert!(defensive_reach_mm(STAND_TACKLE_BOOT_REACH_MM, 40) < defensive_reach_mm(STAND_TACKLE_BOOT_REACH_MM, 85));
}

#[test]
fn protecting_human_carrier_in_contact_faces_away_and_is_braked() {
    // Carrier runs +x holding protect; an opponent is held 0.7 m to his left (+y) at the same
    // velocity. Compare with the same run and no opponent nearby.
    let run = |with_opponent: bool| -> (Fp, u16) {
        let mut sim = head_on_lab(3_000, 0, 30_000);
        for _ in 0..40 {
            if with_opponent {
                edit(&mut sim, |st| {
                    let c = st.players[HOME][1].clone();
                    let d = &mut st.players[AWAY][1];
                    d.pos = c.pos + Vec2::from_milli(0, 700);
                    d.vel = c.vel;
                    d.action = PlayerActionState::Normal;
                });
            }
            let input = InputFrame {
                move_x: 127,
                buttons: BTN_PACE_CONTROL,
                ..InputFrame::IDLE
            };
            sim.tick(&[input, InputFrame::IDLE]);
        }
        let c = &sim.state().players[HOME][1];
        (c.vel.len(), c.facing_bam)
    };
    let (v_contact, facing) = run(true);
    let (v_free, _) = run(false);
    assert!(
        v_contact.mul(Fp::from_milli(1_000)) < v_free.mul(Fp::from_milli(850)),
        "protect in contact is not a brake: {v_contact:?} vs {v_free:?}"
    );
    assert!(v_contact > Fp::from_milli(1_000), "protect in contact must not be a stop: {v_contact:?}");
    // Facing locked away from the opponent at +y: toward -y (BAM 0xC000), within 45 degrees.
    let diff = facing.wrapping_sub(0xC000) as i16;
    assert!(diff.unsigned_abs() <= 0x2000, "facing {facing:#06x} not away from the opponent");
}

#[test]
fn every_body_is_unpinned_and_its_contact_response_is_projected_onto_its_own_command() {
    // A carrier shares the core displacement by effective mass (FIFA 12-17 carrier).
    let carrier = Body {
        carrier: true,
        ..Default::default()
    };
    let defender = Body::default();
    let share = absorbed_share(&carrier, &defender);
    assert!(share > Fp::ZERO && share < Fp::ONE, "carrier share {share:?}");
    // Projection bounds (every body): contact may slow the body along its command (a head-on
    // block stops it), a sideways shove adds <= 30 % lateral, a reversal never survives, and
    // contact never pushes the body past its own command.
    let cmd = Vec2::from_milli(6_000, 0);
    assert_eq!(contact_project(cmd, Vec2::ZERO), Vec2::ZERO);
    let slowed = contact_project(cmd, Vec2::from_milli(2_000, 0));
    assert_eq!(slowed, Vec2::from_milli(2_000, 0));
    let shove = contact_project(cmd, Vec2::from_milli(6_000, 6_000));
    assert!(shove.y <= Fp::from_milli(1_801) && shove.x == Fp::from_milli(6_000), "{shove:?}");
    let rev = contact_project(cmd, Vec2::from_milli(-4_000, 0));
    assert_eq!(rev.x, Fp::ZERO, "{rev:?}");
    let pushed = contact_project(cmd, Vec2::from_milli(9_000, 0));
    assert_eq!(pushed.x, Fp::from_milli(6_000), "{pushed:?}");
    assert_eq!(contact_project(Vec2::ZERO, Vec2::from_milli(3_000, 0)), Vec2::ZERO);
}

/// Measurement (not a gate): the driven-input human match above, contact heading deviation and
/// stumbles for the controlled player. `cargo test --release --test round5_regressions --
/// --ignored human_contact_measure --nocapture`.
#[test]
#[ignore]
fn human_contact_measure() {
    for seed in [11_u64, 12, 13] {
        let mut dev: Vec<i64> = Vec::new();
        let mut reversals = 0u32;
        let mut stumbles = 0u32;
        let mut stumble_ticks = 0u32;
        let mut was = false;
        let mut fwd_sum = 0i64;
        driven_human_match(seed, 36_000, |_, st| {
            let p = &st.players[HOME][st.controlled_idx[HOME]];
            let now = p.contact_stumble_ticks > 0 || matches!(p.action, PlayerActionState::Stumbled { .. });
            if now && !was {
                stumbles += 1;
            }
            if now {
                stumble_ticks += 1;
            }
            was = now;
            let cmd = p.steer_debug.pre_contact;
            if !matches!(st.phase, MatchPhase::OpenPlay)
                || p.steer_debug.tick != st.tick
                || cmd.len() < Fp::from_milli(500)
                || !p.contact.in_contact
            {
                return;
            }
            let along = p.vel.dot(cmd.normalize_or_zero());
            let lat = (p.vel - cmd.normalize_or_zero().scale(along)).len();
            fwd_sum += along.div(cmd.len()).to_milli();
            if along <= Fp::ZERO {
                reversals += 1;
            }
            // Heading change in milli-radians (small-angle tan, capped), integer only.
            let mrad = if along > Fp::ZERO { (lat.div(along)).to_milli().min(3_142) } else { 3_142 };
            dev.push(mrad);
        });
        dev.sort_unstable();
        let n = dev.len().max(1);
        let mean = dev.iter().sum::<i64>() / n as i64;
        let p95 = dev.get((n * 95 / 100).min(n - 1)).copied().unwrap_or(0);
        println!(
            "seed {seed}: contact ticks {} | forward kept {} permille | heading tan mean {mean} mrad, p95 {p95} mrad | reversals {reversals} | stumbles {stumbles}, mean {} ticks",
            dev.len(),
            fwd_sum / n as i64,
            stumble_ticks.checked_div(stumbles).unwrap_or(0)
        );
    }
}
