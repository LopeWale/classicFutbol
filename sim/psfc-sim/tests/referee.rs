//! The referee (`psfc_sim::referee`, `docs/referee-and-laws.md`): Law 12 grading of contact and
//! tackles, sanctions and restarts, DOGSO / SPA, advantage, the keeper's 8 seconds, the Rush
//! profile, determinism and backward-compatible JSON.
//!
//! `cargo test --release -p psfc-sim --test referee -- --ignored --nocapture referee_measure`
//! prints fouls, cards and restarts per team per 10 minutes for the `psfc-replay analyze
//! --preset baseline` configurations (same seeds, minutes and controllers).

use psfc_sim::referee::{CardKind, FoulGrade, Offence, RestartAward, Tactical};
use psfc_sim::{
    CpuDifficulty, FixtureSnapshot, InputFrame, MatchEventType, MatchPhase, MatchSimulation, SideController, TeamSide,
};

use psfc_sim::referee::{
    judge_contact, judge_tackle, scan_contacts, Attrs, Bearing, ContactKind, ContactOnset, PreTick, RefereeDiag,
    RefereeProfile, RulesProfile, Strictness, TackleFacts,
};
use psfc_sim::rng::DeterministicRng;
use psfc_sim::{Fp, MatchEvent, MatchState, PlayerActionState, RuleSet, Vec2, Vec3};

const HOME: usize = 0;
const AWAY: usize = 1;

fn edit(sim: &mut MatchSimulation, f: impl FnOnce(&mut MatchState)) {
    let mut st: MatchState = serde_json::from_slice(&sim.save_state().unwrap()).unwrap();
    f(&mut st);
    sim.load_state(&serde_json::to_vec(&st).unwrap()).unwrap();
}

/// Open-play lab with idle human controllers: every outfielder parked on the far touchline, the
/// keepers on their lines, the ball loose at the centre. Home attacks +x (first half).
fn lab(eleven: bool) -> MatchSimulation {
    let mut snap = if eleven {
        FixtureSnapshot::sample_eleven_a_side(7_331)
    } else {
        FixtureSnapshot::sample_five_a_side(7_331)
    };
    snap.rules.home_controller = SideController::Human;
    snap.rules.away_controller = SideController::Human;
    let mut sim = MatchSimulation::new(&snap).unwrap();
    edit(&mut sim, |st| {
        st.phase = MatchPhase::OpenPlay;
        let hl = st.format.half_length().to_milli();
        let hw = st.format.half_width().to_milli();
        let n = st.players[HOME].len();
        for side in [HOME, AWAY] {
            for idx in 1..n {
                let p = &mut st.players[side][idx];
                p.pos = Vec2::from_milli(-hl + 8_000 + (idx as i64) * 3_000 + side as i64 * 1_500, -(hw - 1_000));
                p.vel = Vec2::ZERO;
                p.facing_bam = 0;
                p.action = PlayerActionState::Normal;
            }
        }
        st.players[HOME][0].pos = Vec2::from_milli(-hl + 1_200, 0);
        st.players[AWAY][0].pos = Vec2::from_milli(hl - 1_200, 0);
        for side in [HOME, AWAY] {
            st.players[side][0].vel = Vec2::ZERO;
            st.players[side][0].action = PlayerActionState::Normal;
        }
        st.ball.owner = None;
        st.ball.pos = Vec3::ZERO;
        st.ball.vel = Vec3::ZERO;
        st.ball.gk_hold_ticks = 0;
        st.ball.pass_in_flight = None;
        st.ball.last_touch_team = None;
        st.ball.last_touch_player = None;
        st.restart_touch_state = None;
        st.pending_advantage = None;
    });
    sim.drain_events();
    sim
}

/// Places a player at `(x, y)` mm moving at `(vx, vy)` mm/s, facing +x.
fn place(st: &mut MatchState, side: usize, idx: usize, x: i64, y: i64, vx: i64, vy: i64) {
    let p = &mut st.players[side][idx];
    p.pos = Vec2::from_milli(x, y);
    p.vel = Vec2::from_milli(vx, vy);
    p.facing_bam = 0;
    p.action = PlayerActionState::Normal;
}

/// Gives the ball to `(side, idx)`, `ahead` mm in front of him (+x).
fn give_ball(st: &mut MatchState, side: usize, idx: usize, ahead: i64) {
    let p = st.players[side][idx].pos;
    let team = if side == HOME { TeamSide::Home } else { TeamSide::Away };
    st.ball.owner = Some((team, idx));
    st.ball.pos = Vec3::new(p.x + Fp::from_milli(ahead), p.y, Fp::ZERO);
    st.ball.vel = Vec3::ZERO;
    st.ball.last_touch_team = Some(team);
    st.ball.last_touch_player = Some((team, idx));
}

/// Neutral attributes for the judgement (aggression 50, tackling 50, balance 50: scale 1.0).
fn neutral(st: &mut MatchState, side: usize, idx: usize) {
    let a = &mut st.players[side][idx].attributes;
    a.aggression = 50;
    a.tackling = 50;
    a.balance = 50;
}

fn tick_n(sim: &mut MatchSimulation, n: u32) -> Vec<MatchEvent> {
    let mut out = Vec::new();
    for _ in 0..n {
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        out.extend(sim.drain_events());
    }
    out
}

fn has(evs: &[MatchEvent], t: MatchEventType) -> bool {
    evs.iter().any(|e| e.event_type == t)
}

fn foul_calls(evs: &[MatchEvent]) -> Vec<psfc_sim::RefereeCall> {
    evs.iter().filter(|e| e.event_type == MatchEventType::Foul).filter_map(|e| e.call.clone()).collect()
}

fn hl(sim: &MatchSimulation) -> i64 {
    sim.state().format.half_length().to_milli()
}

// ---------------------------------------------------------------------------------------------
// Contact judged geometrically, end to end through `tick`
// ---------------------------------------------------------------------------------------------

#[test]
fn fair_shoulder_charge_with_the_ball_in_range_plays_on() {
    let mut sim = lab(true);
    edit(&mut sim, |st| {
        place(st, HOME, 9, -5_000, 0, 5_000, 0);
        give_ball(st, HOME, 9, 450);
        // Side to side, shoulder in at 1.2 m/s, the ball within his reach too.
        place(st, AWAY, 3, -5_000, 800, 5_000, -1_200);
    });
    let evs = tick_n(&mut sim, 6);
    assert!(foul_calls(&evs).is_empty(), "IFAB fair charge: no foul, play continues ({evs:?})");
    assert!(!has(&evs, MatchEventType::FreeKick));
    let d = sim.state().referee.diag;
    assert!(d.onsets_on_ball >= 1, "the referee examined the contact ({d:?})");
}

#[test]
fn charge_into_the_back_of_the_carrier_is_a_direct_free_kick() {
    let mut sim = lab(true);
    edit(&mut sim, |st| {
        // Deep in his own half (no advantage, no promising attack).
        place(st, HOME, 9, -35_000, 0, 1_000, 0);
        give_ball(st, HOME, 9, 500);
        place(st, AWAY, 9, -35_800, 0, 8_140, 0);
        neutral(st, AWAY, 9);
        neutral(st, HOME, 9);
    });
    let evs = tick_n(&mut sim, 2);
    let calls = foul_calls(&evs);
    assert_eq!(calls.len(), 1, "{evs:?}");
    let c = &calls[0];
    assert_eq!(c.offence, Offence::Charge);
    assert_eq!(c.grade, Some(FoulGrade::Careless));
    assert_eq!(c.restart, RestartAward::DirectFreeKick);
    assert_eq!(c.card, None);
    assert!(matches!(
        sim.state().phase,
        MatchPhase::SetPiece { kind: psfc_sim::RestartKind::FreeKick, team: TeamSide::Home, .. }
    ));
    assert!(sim.state().restart_touch_state.is_none_or(|rt| !rt.indirect), "Laws: a direct free kick");
    assert_eq!(sim.state().player_stats[AWAY][9].fouls_committed, 1);
}

fn slide_scenario(slide_ticks: u8, slide_speed: i64, carrier_speed: i64) -> (MatchSimulation, Vec<MatchEvent>) {
    let mut sim = lab(true);
    edit(&mut sim, |st| {
        place(st, HOME, 9, -35_000, 0, carrier_speed, 0);
        // Heavy touch: the ball has gone 1.6 m ahead (the challenge is late).
        give_ball(st, HOME, 9, 1_600);
        place(st, AWAY, 9, -35_700, 200, slide_speed, 0);
        st.players[AWAY][9].action = PlayerActionState::Sliding { ticks_left: slide_ticks, dir: Vec2::from_milli(1_000, 0) };
        neutral(st, AWAY, 9);
        neutral(st, HOME, 9);
    });
    let evs = tick_n(&mut sim, 2);
    (sim, evs)
}

#[test]
fn reckless_late_slide_from_behind_is_a_yellow_card() {
    let (sim, evs) = slide_scenario(8, 6_100, 3_500);
    let calls = foul_calls(&evs);
    assert_eq!(calls.len(), 1, "{evs:?}");
    assert_eq!(calls[0].offence, Offence::SlideTackle);
    assert_eq!(calls[0].grade, Some(FoulGrade::Reckless));
    assert_eq!(calls[0].card, Some(CardKind::Yellow));
    assert!(has(&evs, MatchEventType::YellowCard));
    assert_eq!(sim.state().players[AWAY][9].yellow_cards, 1);
    assert!(!sim.state().players[AWAY][9].sent_off);
    assert!(has(&evs, MatchEventType::FreeKick));
}

#[test]
fn excessive_force_slide_is_a_red_card() {
    let (sim, evs) = slide_scenario(18, 8_350, 1_000);
    let calls = foul_calls(&evs);
    assert_eq!(calls.len(), 1, "{evs:?}");
    assert_eq!(calls[0].grade, Some(FoulGrade::ExcessiveForce));
    assert_eq!(calls[0].card, Some(CardKind::Red));
    assert!(has(&evs, MatchEventType::RedCard));
    assert!(sim.state().players[AWAY][9].sent_off);
    assert_eq!(sim.state().player_stats[AWAY][9].red_cards, 1);
}

#[test]
fn a_keeper_holding_the_ball_is_never_tackled_and_a_hard_charge_on_him_is_a_foul() {
    let mut sim = lab(true);
    let h = hl(&sim);
    edit(&mut sim, |st| {
        place(st, HOME, 0, -h + 6_000, 0, 0, 0);
        give_ball(st, HOME, 0, 300);
        st.ball.gk_hold_ticks = 300;
        st.ball.pos.z = Fp::from_milli(1_150);
        // He has had the ball for a second.
        st.referee.gk_control_ticks = 60;
        place(st, AWAY, 9, -h + 6_800, 0, -6_000, 0);
        st.players[AWAY][9].facing_bam = 32_768;
        neutral(st, AWAY, 9);
    });
    let evs = tick_n(&mut sim, 2);
    let calls = foul_calls(&evs);
    assert_eq!(calls.len(), 1, "{evs:?}");
    assert_eq!(calls[0].offence, Offence::ChallengeOnKeeper);
    assert!(!has(&evs, MatchEventType::Tackle), "a keeper in hand control cannot be tackled");
}

// ---------------------------------------------------------------------------------------------
// Grading (pure functions)
// ---------------------------------------------------------------------------------------------

fn neutral_attrs() -> Attrs {
    Attrs { aggression: 50, tackling: 50, victim_balance: 50 }
}

fn onset(kind: ContactKind, bearing: Bearing, force: i64) -> ContactOnset {
    ContactOnset {
        offender: (TeamSide::Away, 3),
        victim: (TeamSide::Home, 9),
        offence: Offence::Charge,
        force_mm_s: force * bearing.weight_milli() / 1_000,
        bearing,
        on_ball: kind == ContactKind::Contest || kind == ContactKind::OnMan,
        kind,
        contact_pos: Vec2::ZERO,
    }
}

#[test]
fn grading_follows_the_three_manners_and_the_bearing() {
    let r = RefereeProfile::default();
    let mut rng = DeterministicRng::new(3);
    let g = |c: &ContactOnset, rng: &mut DeterministicRng| judge_contact(c, neutral_attrs(), &r, rng);
    // Side-to-side shoulder duel for the ball at sprint pace minus a step: fair.
    assert_eq!(g(&onset(ContactKind::Contest, Bearing::Side, 6_000), &mut rng), None);
    // The same speed into the back of the man with the ball: careless.
    assert_eq!(g(&onset(ContactKind::OnMan, Bearing::Behind, 7_000), &mut rng), Some(FoulGrade::Careless));
    // Harder into the back: reckless; flat out from behind: excessive force. (Every example sits
    // outside the +-6% judgement band of each line, so no opinion roll decides it.)
    assert_eq!(g(&onset(ContactKind::OnMan, Bearing::Behind, 9_000), &mut rng), Some(FoulGrade::Reckless));
    assert_eq!(g(&onset(ContactKind::OnMan, Bearing::Behind, 11_500), &mut rng), Some(FoulGrade::ExcessiveForce));
    // From the front the same 7 m/s plays on (the carrier ran at him too).
    assert_eq!(g(&onset(ContactKind::OnMan, Bearing::Front, 7_000), &mut rng), None);
    // Off the ball, only a hard charge into the back is impeding with contact.
    assert_eq!(g(&onset(ContactKind::OffBall, Bearing::Behind, 6_000), &mut rng), None);
    assert_eq!(g(&onset(ContactKind::OffBall, Bearing::Behind, 7_000), &mut rng), Some(FoulGrade::Careless));
}

#[test]
fn referee_strictness_moves_the_lines() {
    let mut rng = DeterministicRng::new(5);
    let c = onset(ContactKind::OnMan, Bearing::Behind, 6_700); // force 9 380, just over Average's line
    let avg = RefereeProfile::default();
    let lenient = RefereeProfile { foul_strictness: Strictness::Lenient, ..RefereeProfile::default() };
    let strict = RefereeProfile { foul_strictness: Strictness::Strict, card_strictness: Strictness::Strict, ..RefereeProfile::default() };
    assert_eq!(judge_contact(&c, neutral_attrs(), &lenient, &mut rng), None);
    assert!(judge_contact(&c, neutral_attrs(), &strict, &mut rng).is_some());
    let _ = judge_contact(&c, neutral_attrs(), &avg, &mut rng);
    // A strict card referee books what an average one only penalises.
    // 10 948: between the strict reckless line (11 700 x 0.88 = 10 296) and the average one,
    // clear of both judgement bands.
    let hard = onset(ContactKind::OnMan, Bearing::Behind, 7_820);
    assert_eq!(judge_contact(&hard, neutral_attrs(), &avg, &mut rng), Some(FoulGrade::Careless));
    assert_eq!(judge_contact(&hard, neutral_attrs(), &strict, &mut rng), Some(FoulGrade::Reckless));
}

#[test]
fn tackle_grading_ball_first_man_first_late_and_slides() {
    let r = RefereeProfile::default();
    let mut rng = DeterministicRng::new(9);
    let mut d = RefereeDiag::default();
    let t = |slide, man_first, clipped, late, bearing, closing| TackleFacts {
        slide,
        man_first,
        clipped_man: clipped,
        late,
        bearing,
        closing_mm_s: closing,
        attrs: neutral_attrs(),
    };
    // Clean tackle: ball first, no contact with the man.
    assert_eq!(judge_tackle(&t(false, false, false, false, Bearing::Front, 3_000), &r, &mut rng, &mut d), None);
    // Ball first, a brush on the follow-through: plays on.
    assert_eq!(judge_tackle(&t(true, false, true, false, Bearing::Side, 3_000), &r, &mut rng, &mut d), None);
    // Standing tackle through the man from the front: careless.
    assert_eq!(judge_tackle(&t(false, true, true, false, Bearing::Front, 2_500), &r, &mut rng, &mut d), Some(FoulGrade::Careless));
    // Late slide from behind: reckless; flat out: excessive force.
    assert_eq!(judge_tackle(&t(true, true, true, true, Bearing::Behind, 2_300), &r, &mut rng, &mut d), Some(FoulGrade::Reckless));
    assert_eq!(judge_tackle(&t(true, true, true, true, Bearing::Behind, 7_000), &r, &mut rng, &mut d), Some(FoulGrade::ExcessiveForce));
    // A good tackler controls the same challenge better than a poor, aggressive one.
    let careful = TackleFacts { attrs: Attrs { aggression: 30, tackling: 90, victim_balance: 50 }, ..t(true, true, true, false, Bearing::Side, 2_500) };
    let wild = TackleFacts { attrs: Attrs { aggression: 95, tackling: 30, victim_balance: 50 }, ..t(true, true, true, false, Bearing::Side, 2_500) };
    let gc = judge_tackle(&careful, &r, &mut rng, &mut d);
    let gw = judge_tackle(&wild, &r, &mut rng, &mut d);
    assert!(gw > gc, "aggression and poor tackling raise the grade: {gc:?} vs {gw:?}");
}

#[test]
fn impeding_without_contact_is_detected_off_the_ball() {
    let sim = lab(true);
    let mut st: MatchState = serde_json::from_slice(&sim.save_state().unwrap()).unwrap();
    // Runner sprinting at a loose ball; an opponent steps across his line 0.95 m ahead without
    // touching him (not going for the ball), and the runner has to brake.
    place(&mut st, HOME, 9, 0, 0, 5_800, 0);
    place(&mut st, AWAY, 3, 900, 300, 0, -2_000);
    st.ball.pos = Vec3::from_milli(4_000, 0, 0);
    st.ball.owner = None;
    let mut pre = PreTick::capture(&st);
    pre.vel[HOME][9] = Vec2::from_milli(6_000, 0);
    pre.vel[AWAY][3] = Vec2::from_milli(0, -2_000);
    let mut eps = Vec::new();
    let mut diag = RefereeDiag::default();
    let mut found = Vec::new();
    for _ in 0..6 {
        let r = scan_contacts(&st, &pre, &eps, &mut diag);
        eps = r.episodes;
        found.extend(r.candidates);
    }
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].offence, Offence::Impeding);
    assert_eq!(found[0].offender, (TeamSide::Away, 3));
    assert_eq!(found[0].victim, (TeamSide::Home, 9));
    // Standing still in his way is not impeding ("being in the way is not moving into the way").
    let mut pre2 = pre.clone();
    pre2.vel[AWAY][3] = Vec2::ZERO;
    let mut st2 = st.clone();
    st2.players[AWAY][3].vel = Vec2::ZERO;
    let mut eps = Vec::new();
    let mut none = Vec::new();
    for _ in 0..8 {
        let r = scan_contacts(&st2, &pre2, &eps, &mut diag);
        eps = r.episodes;
        none.extend(r.candidates);
    }
    assert!(none.is_empty(), "{none:?}");
}

// ---------------------------------------------------------------------------------------------
// Sanctions and restarts (scripted calls through the same award path)
// ---------------------------------------------------------------------------------------------

#[test]
fn impeding_without_contact_is_an_indirect_free_kick() {
    let mut sim = lab(true);
    edit(&mut sim, |st| {
        place(st, HOME, 9, -20_000, 0, 6_000, 0);
        place(st, AWAY, 3, -19_100, 300, 0, -2_000);
        st.ball.pos = Vec3::from_milli(-16_000, 0, 0);
    });
    sim.referee_whistle((TeamSide::Away, 3), (TeamSide::Home, 9), Offence::Impeding, None, Vec2::from_milli(-19_100, 300));
    let evs = sim.drain_events();
    let calls = foul_calls(&evs);
    assert_eq!(calls[0].restart, RestartAward::IndirectFreeKick);
    assert!(evs.iter().any(|e| e.event_type == MatchEventType::FreeKick && e.detail.contains("Indirect")));
    assert!(sim.state().restart_touch_state.is_some_and(|rt| rt.indirect && rt.taker_side == TeamSide::Home));
}

fn breakaway(sim: &mut MatchSimulation, x: i64, owned: bool) {
    edit(sim, |st| {
        place(st, HOME, 9, x, 0, 7_000, 0);
        if owned {
            give_ball(st, HOME, 9, 450);
        } else {
            st.ball.owner = None;
            st.ball.pos = Vec3::from_milli(x + 600, 0, 0);
            st.ball.vel = Vec3::from_milli(7_000, 0, 0);
            st.ball.last_touch_team = Some(TeamSide::Home);
        }
        place(st, AWAY, 3, x - 700, 300, 7_000, 0);
    });
}

#[test]
fn dogso_outside_the_area_is_a_sending_off_whatever_the_manner() {
    let mut sim = lab(true);
    let x = hl(&sim) - 25_000;
    breakaway(&mut sim, x, true);
    sim.referee_whistle((TeamSide::Away, 3), (TeamSide::Home, 9), Offence::Charge, Some(FoulGrade::Careless), Vec2::from_milli(x, 0));
    let evs = sim.drain_events();
    let c = &foul_calls(&evs)[0];
    assert_eq!(c.tactical, Tactical::DeniedGoalScoringOpportunity);
    assert_eq!(c.card, Some(CardKind::Red));
    assert!(!c.advantage, "no advantage for a sending-off without a clear chance to score");
    assert!(sim.state().players[AWAY][3].sent_off);
    assert_eq!(c.restart, RestartAward::DirectFreeKick);
}

#[test]
fn dogso_in_the_area_with_an_attempt_to_play_the_ball_is_a_caution_and_a_penalty() {
    let mut sim = lab(true);
    let x = hl(&sim) - 9_000;
    breakaway(&mut sim, x, false);
    sim.referee_whistle((TeamSide::Away, 3), (TeamSide::Home, 9), Offence::Tackle, Some(FoulGrade::Careless), Vec2::from_milli(x, 0));
    let evs = sim.drain_events();
    let c = &foul_calls(&evs)[0];
    assert_eq!(c.restart, RestartAward::PenaltyKick);
    assert_eq!(c.tactical, Tactical::DeniedGoalScoringOpportunity);
    assert_eq!(c.card, Some(CardKind::Yellow));
    assert_eq!(sim.state().players[AWAY][3].yellow_cards, 1);
    assert!(!sim.state().players[AWAY][3].sent_off);
    assert!(has(&evs, MatchEventType::PenaltyKick));
    assert!(matches!(sim.state().phase, MatchPhase::SetPiece { kind: psfc_sim::RestartKind::PenaltyKick, team: TeamSide::Home, .. }));
}

#[test]
fn dogso_in_the_area_by_holding_is_a_sending_off_and_a_penalty() {
    let mut sim = lab(true);
    let x = hl(&sim) - 9_000;
    breakaway(&mut sim, x, false);
    sim.referee_whistle((TeamSide::Away, 3), (TeamSide::Home, 9), Offence::Holding, None, Vec2::from_milli(x, 0));
    let evs = sim.drain_events();
    let c = &foul_calls(&evs)[0];
    assert_eq!(c.restart, RestartAward::PenaltyKick);
    assert_eq!(c.card, Some(CardKind::Red));
    assert!(sim.state().players[AWAY][3].sent_off);
}

#[test]
fn stopping_a_promising_attack_is_a_caution_but_not_in_the_area_for_a_challenge() {
    let mut sim = lab(true);
    let x = 10_000;
    breakaway(&mut sim, x, false);
    // One covering defender goal-side: a promising attack, not an obvious chance.
    edit(&mut sim, |st| place(st, AWAY, 5, x + 12_000, 1_000, 0, 0));
    sim.referee_whistle((TeamSide::Away, 3), (TeamSide::Home, 9), Offence::Charge, Some(FoulGrade::Careless), Vec2::from_milli(x, 0));
    let c = foul_calls(&sim.drain_events())[0].clone();
    assert_eq!(c.tactical, Tactical::StoppedPromisingAttack);
    // Caution if play is stopped; none if the advantage is played (Law 12, 2020/21 on).
    if c.advantage {
        assert_eq!(c.card, None);
    } else {
        assert_eq!(c.card, Some(CardKind::Yellow));
    }
    // With the ball lost to the defending team there is no advantage: the caution is shown.
    let mut sim = lab(true);
    breakaway(&mut sim, x, false);
    edit(&mut sim, |st| {
        place(st, AWAY, 5, x + 12_000, 1_000, 0, 0);
        st.ball.last_touch_team = Some(TeamSide::Home);
        st.ball.owner = None;
    });
    sim.referee_whistle((TeamSide::Away, 3), (TeamSide::Home, 9), Offence::Holding, None, Vec2::from_milli(x, 0));
    let evs = sim.drain_events();
    let c = foul_calls(&evs)[0].clone();
    assert_eq!(c.tactical, Tactical::StoppedPromisingAttack);
    assert!(c.card == Some(CardKind::Yellow) || c.advantage);
    // In the area, a careless challenge for the ball that stops a promising attack: penalty, no card.
    let mut sim = lab(true);
    let x = hl(&sim) - 12_000;
    breakaway(&mut sim, x, false);
    edit(&mut sim, |st| place(st, AWAY, 5, x + 6_000, 600, 0, 0));
    sim.referee_whistle((TeamSide::Away, 3), (TeamSide::Home, 9), Offence::Tackle, Some(FoulGrade::Careless), Vec2::from_milli(x, 0));
    let c = foul_calls(&sim.drain_events())[0].clone();
    assert_eq!(c.restart, RestartAward::PenaltyKick);
    assert_eq!(c.tactical, Tactical::StoppedPromisingAttack);
    assert_eq!(c.card, None);
}

#[test]
fn keeper_is_booked_and_sent_off_like_anyone_and_an_outfielder_goes_in_goal() {
    // Reckless challenge by the keeper outside his area: caution.
    let mut sim = lab(true);
    edit(&mut sim, |st| {
        place(st, HOME, 9, 25_000, 0, 6_000, 0);
        place(st, AWAY, 0, 25_600, 0, -3_000, 0);
        // A team-mate has collected the loose ball: no advantage for the attackers.
        place(st, AWAY, 5, 25_900, 1_500, 0, 0);
        give_ball(st, AWAY, 5, 300);
    });
    sim.referee_whistle((TeamSide::Away, 0), (TeamSide::Home, 9), Offence::Charge, Some(FoulGrade::Reckless), Vec2::from_milli(25_300, 0));
    let evs = sim.drain_events();
    assert!(evs.iter().any(|e| e.event_type == MatchEventType::YellowCard));
    assert_eq!(sim.state().players[AWAY][0].yellow_cards, 1);

    // IFAB FAQ: keeper 20 m out recklessly brings down a 1-v-1 attacker -> sent off.
    let mut sim = lab(true);
    let h = hl(&sim);
    let keeper_id = sim.state().players[AWAY][0].footballer_id.clone();
    let x = h - 21_000;
    breakaway(&mut sim, x, false);
    edit(&mut sim, |st| place(st, AWAY, 0, x + 700, 0, -4_000, 0));
    let active_before = sim.state().players[AWAY].iter().filter(|p| !p.sent_off).count();
    sim.referee_whistle((TeamSide::Away, 0), (TeamSide::Home, 9), Offence::Charge, Some(FoulGrade::Reckless), Vec2::from_milli(x, 0));
    let evs = sim.drain_events();
    let c = &foul_calls(&evs)[0];
    assert_eq!(c.tactical, Tactical::DeniedGoalScoringOpportunity);
    assert_eq!(c.card, Some(CardKind::Red));
    assert!(evs.iter().any(|e| e.event_type == MatchEventType::RedCard && e.footballer_id.as_deref() == Some(keeper_id.as_str())));
    let st = sim.state();
    assert!(!st.players[AWAY][0].sent_off, "someone is in goal");
    assert_ne!(st.players[AWAY][0].footballer_id, keeper_id);
    assert_eq!(st.players[AWAY][0].role, psfc_sim::PlayerRole::Goalkeeper);
    assert_eq!(st.players[AWAY].iter().filter(|p| !p.sent_off).count(), active_before - 1, "the team plays one short");
    for (i, p) in st.players[AWAY].iter().enumerate() {
        assert_eq!(p.index, i);
    }
}

#[test]
fn a_reserve_keeper_comes_on_for_an_outfielder_when_the_keeper_is_sent_off() {
    let mut snap = FixtureSnapshot::sample_eleven_a_side(11);
    let mut spare = snap.away.starters[0].clone();
    spare.footballer_id = "ars-gk-2".to_string();
    spare.name = "Reserve Keeper".to_string();
    spare.shirt_number = 26;
    snap.away.substitutes.push(spare);
    snap.rules.home_controller = SideController::Human;
    snap.rules.away_controller = SideController::Human;
    let mut sim = MatchSimulation::new(&snap).unwrap();
    edit(&mut sim, |st| st.phase = MatchPhase::OpenPlay);
    sim.referee_whistle((TeamSide::Away, 0), (TeamSide::Home, 9), Offence::Charge, Some(FoulGrade::ExcessiveForce), Vec2::from_milli(30_000, 0));
    let evs = sim.drain_events();
    assert!(has(&evs, MatchEventType::RedCard));
    assert!(evs.iter().any(|e| e.event_type == MatchEventType::Substitution && e.footballer_id.as_deref() == Some("ars-gk-2")));
    let st = sim.state();
    assert_eq!(st.players[AWAY][0].footballer_id, "ars-gk-2");
    assert!(!st.players[AWAY][0].sent_off);
    assert_eq!(st.subs_used[AWAY], 1);
    assert_eq!(st.players[AWAY].iter().filter(|p| !p.sent_off).count(), 10);
}

#[test]
fn keeper_holding_the_ball_over_eight_seconds_concedes_a_corner() {
    let mut sim = lab(true);
    let h = hl(&sim);
    edit(&mut sim, |st| {
        place(st, HOME, 0, -h + 5_000, -3_000, 0, 0);
        give_ball(st, HOME, 0, 300);
        st.ball.pos.z = Fp::from_milli(1_150);
        st.ball.gk_hold_ticks = 900;
    });
    let evs = tick_n(&mut sim, 470);
    assert!(!has(&evs, MatchEventType::KeeperEightSeconds), "7.8 s: still within the Law");
    let evs = tick_n(&mut sim, 20);
    let ev = evs.iter().find(|e| e.event_type == MatchEventType::KeeperEightSeconds).expect("8 s -> corner");
    assert_eq!(ev.call.as_ref().map(|c| c.restart), Some(RestartAward::CornerKick));
    assert_eq!(ev.call.as_ref().and_then(|c| c.card), None, "no card for a first offence");
    match sim.state().phase {
        MatchPhase::SetPiece { kind: psfc_sim::RestartKind::CornerKick, team: TeamSide::Away, spot, .. } => {
            assert!(spot.y < Fp::ZERO, "corner on the keeper's side of the field");
            assert!(spot.x < Fp::ZERO, "at the keeper's goal line");
        }
        p => panic!("expected a corner kick to Away, got {p:?}"),
    }
    assert_eq!(sim.state().player_stats[HOME][0].fouls_committed, 0);
}

#[test]
fn cpu_keepers_release_well_inside_eight_seconds() {
    for (eleven, seed) in [(false, 21_u64), (true, 22)] {
        let mut snap = if eleven { FixtureSnapshot::sample_eleven_a_side(seed) } else { FixtureSnapshot::sample_five_a_side(seed) };
        snap.rules.half_duration_ticks = 3 * 60 * 60 / 2;
        snap.rules.home_controller = SideController::Cpu(CpuDifficulty::Professional);
        snap.rules.away_controller = SideController::Cpu(CpuDifficulty::WorldClass);
        let mut sim = MatchSimulation::new(&snap).unwrap();
        let mut hold = 0_u32;
        let mut max_hold = 0_u32;
        while !sim.is_finished() {
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            let st = sim.state();
            let holding = matches!(st.phase, MatchPhase::OpenPlay)
                && [TeamSide::Home, TeamSide::Away].iter().any(|&s| st.ball.owner == Some((s, 0)) && st.ball.gk_hold_ticks > 0);
            hold = if holding { hold + 1 } else { 0 };
            max_hold = max_hold.max(hold);
            assert!(!sim.drain_events().iter().any(|e| e.event_type == MatchEventType::KeeperEightSeconds));
        }
        assert!(max_hold <= 6 * 60, "CPU keeper held {max_hold} ticks (> 6 s)");
    }
}

#[test]
fn advantage_is_played_in_the_area_and_called_back_to_a_penalty_if_no_shot_comes() {
    let mut sim = lab(true);
    let x = hl(&sim) - 9_000;
    edit(&mut sim, |st| {
        place(st, HOME, 9, x, 4_000, 0, 0);
        give_ball(st, HOME, 9, 450);
        st.controlled_idx[HOME] = 9; // idle human: no shot
        place(st, AWAY, 3, x - 800, 4_000, 0, 0);
        place(st, AWAY, 5, x + 4_000, 2_500, 0, 0);
    });
    sim.referee_whistle((TeamSide::Away, 3), (TeamSide::Home, 9), Offence::Charge, Some(FoulGrade::Careless), Vec2::from_milli(x, 4_000));
    let evs = sim.drain_events();
    let c = &foul_calls(&evs)[0];
    assert!(c.advantage);
    assert_eq!(c.restart, RestartAward::PenaltyKick);
    assert!(has(&evs, MatchEventType::Advantage));
    assert!(matches!(sim.state().phase, MatchPhase::OpenPlay), "play goes on in the area");
    let evs = tick_n(&mut sim, 95);
    assert!(has(&evs, MatchEventType::PenaltyKick), "no shot within the window -> the penalty: {evs:?}");
}

#[test]
fn advantage_that_ends_in_a_shot_in_the_area_needs_no_penalty() {
    let mut sim = lab(true);
    let x = hl(&sim) - 10_000;
    edit(&mut sim, |st| {
        place(st, HOME, 9, x, 0, 2_000, 0);
        give_ball(st, HOME, 9, 450);
        st.controlled_idx[HOME] = 9;
        place(st, AWAY, 3, x - 800, 0, 0, 0);
        place(st, AWAY, 5, x + 6_000, 3_000, 0, 0);
    });
    sim.referee_whistle((TeamSide::Away, 3), (TeamSide::Home, 9), Offence::Charge, Some(FoulGrade::Careless), Vec2::from_milli(x, 0));
    assert!(sim.state().pending_advantage.is_some());
    let shoot = InputFrame { buttons: psfc_sim::input::BTN_SHOOT, move_x: 100, ..InputFrame::IDLE };
    let mut evs = Vec::new();
    for t in 0..120 {
        let inp = if (6..18).contains(&t) { shoot } else { InputFrame::IDLE };
        sim.tick(&[inp, InputFrame::IDLE]);
        evs.extend(sim.drain_events());
    }
    assert!(has(&evs, MatchEventType::Shot), "{evs:?}");
    assert!(!has(&evs, MatchEventType::PenaltyKick), "the advantage ensued: {evs:?}");
}

#[test]
fn card_for_an_advantage_is_shown_at_the_next_stoppage_not_when_it_ensues() {
    let mut sim = lab(true);
    edit(&mut sim, |st| {
        place(st, HOME, 9, 0, 0, 5_000, 0);
        give_ball(st, HOME, 9, 450);
        place(st, AWAY, 4, -800, 0, 0, 0);
        place(st, AWAY, 2, 12_000, 2_000, 0, 0);
        place(st, AWAY, 5, 15_000, -2_000, 0, 0);
    });
    sim.referee_whistle((TeamSide::Away, 4), (TeamSide::Home, 9), Offence::Charge, Some(FoulGrade::Reckless), Vec2::ZERO);
    let evs = sim.drain_events();
    let c = &foul_calls(&evs)[0];
    assert!(c.advantage);
    assert_eq!(c.card, Some(CardKind::Yellow));
    assert!(!has(&evs, MatchEventType::YellowCard), "held while play goes on");
    // The advantage ensues: the attack has gone 8 m further.
    edit(&mut sim, |st| {
        place(st, HOME, 9, 8_500, 0, 5_000, 0);
        give_ball(st, HOME, 9, 450);
    });
    let evs = tick_n(&mut sim, 2);
    assert!(!has(&evs, MatchEventType::YellowCard), "not shown when the advantage materialises: {evs:?}");
    assert!(sim.state().pending_advantage.is_none());
    assert_eq!(sim.state().referee.held_cards.len(), 1);
    // Next stoppage: the ball goes out for a throw-in -> the card.
    edit(&mut sim, |st| {
        let hw = st.format.half_width().to_milli();
        st.ball.owner = None;
        st.ball.pos = Vec3::from_milli(9_000, hw + 300, 0);
        st.ball.vel = Vec3::from_milli(0, 3_000, 0);
        st.ball.last_touch_team = Some(TeamSide::Home);
    });
    let evs = tick_n(&mut sim, 1);
    assert!(has(&evs, MatchEventType::ThrowIn));
    assert!(has(&evs, MatchEventType::YellowCard), "{evs:?}");
    assert_eq!(sim.state().players[AWAY][4].yellow_cards, 1);
    assert!(sim.state().referee.held_cards.is_empty());
}

#[test]
fn dogso_played_as_advantage_that_ends_in_a_goal_earns_no_card() {
    let mut sim = lab(true);
    let x = hl(&sim) - 12_000;
    breakaway(&mut sim, x, true);
    sim.referee_whistle((TeamSide::Away, 3), (TeamSide::Home, 9), Offence::Charge, Some(FoulGrade::Careless), Vec2::from_milli(x, 0));
    let evs = sim.drain_events();
    let c = &foul_calls(&evs)[0];
    assert!(c.advantage, "clear chance to score: advantage even for a DOGSO");
    assert_eq!(c.card, Some(CardKind::Yellow), "DOGSO played as advantage: caution at most");
    // The ball goes in.
    let h = hl(&sim);
    edit(&mut sim, |st| {
        place(st, AWAY, 0, h - 6_000, 15_000, 0, 0);
        st.ball.owner = None;
        st.ball.pos = Vec3::from_milli(h + 50, 0, 500);
        st.ball.prev_pos = Vec3::from_milli(h - 150, 0, 500);
        st.ball.vel = Vec3::from_milli(12_000, 0, 0);
        st.ball.last_touch_team = Some(TeamSide::Home);
        st.ball.last_touch_player = Some((TeamSide::Home, 9));
    });
    let evs = tick_n(&mut sim, 2);
    assert!(has(&evs, MatchEventType::Goal), "{evs:?}");
    assert!(!has(&evs, MatchEventType::YellowCard), "Law 12 (2026/27): no caution when the advantage ends in a goal");
}

// ---------------------------------------------------------------------------------------------
// Rush 5-a-side profile
// ---------------------------------------------------------------------------------------------

#[test]
fn rush_profile_blue_card_sin_bin_indirect_free_kicks_and_exempt_keepers() {
    let mut sim = lab(false);
    assert_eq!(RulesProfile::of(sim.state()), RulesProfile::Rush);
    edit(&mut sim, |st| {
        place(st, HOME, 4, -5_000, 0, 6_000, 0);
        place(st, AWAY, 2, -5_600, 0, 6_000, 0);
        st.ball.owner = None;
        st.ball.pos = Vec3::from_milli(-4_400, 0, 0);
    });
    sim.referee_whistle((TeamSide::Away, 2), (TeamSide::Home, 4), Offence::SlideTackle, Some(FoulGrade::ExcessiveForce), Vec2::from_milli(-5_000, 0));
    let evs = sim.drain_events();
    assert!(has(&evs, MatchEventType::BlueCard), "Rush: a red-card offence is a blue card ({evs:?})");
    assert!(!has(&evs, MatchEventType::RedCard));
    assert_eq!(foul_calls(&evs)[0].restart, RestartAward::IndirectFreeKick, "Rush free kicks are always indirect");
    assert!(sim.state().players[AWAY][2].sent_off, "sidelined");
    assert_eq!(sim.state().referee.sin_bin.len(), 1);
    assert_eq!(sim.state().player_stats[AWAY][2].blue_cards, 1);
    // One minute of open-play clock later he is back.
    edit(&mut sim, |st| {
        st.phase = MatchPhase::OpenPlay;
        st.referee.sin_bin[0].ticks_left = 3;
    });
    let evs = tick_n(&mut sim, 4);
    assert!(has(&evs, MatchEventType::SinBinEnd));
    assert!(!sim.state().players[AWAY][2].sent_off);
    // Rush keepers are exempt from cards.
    let mut sim = lab(false);
    sim.referee_whistle((TeamSide::Away, 0), (TeamSide::Home, 4), Offence::Charge, Some(FoulGrade::Reckless), Vec2::from_milli(20_000, 0));
    let evs = sim.drain_events();
    assert_eq!(foul_calls(&evs)[0].card, None);
    assert!(!has(&evs, MatchEventType::YellowCard));
    assert_eq!(sim.state().players[AWAY][0].yellow_cards, 0);
}

#[test]
fn rush_plays_one_period_and_the_laws_two_halves() {
    for (eleven, expect_half_time) in [(false, false), (true, true)] {
        let mut snap = if eleven { FixtureSnapshot::sample_eleven_a_side(4) } else { FixtureSnapshot::sample_five_a_side(4) };
        snap.rules.half_duration_ticks = 40 * 60;
        snap.rules.home_controller = SideController::Cpu(CpuDifficulty::Professional);
        snap.rules.away_controller = SideController::Cpu(CpuDifficulty::Professional);
        let mut sim = MatchSimulation::new(&snap).unwrap();
        let mut evs = Vec::new();
        while !sim.is_finished() {
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            evs.extend(sim.drain_events());
        }
        assert_eq!(has(&evs, MatchEventType::HalfTime), expect_half_time, "eleven = {eleven}");
        assert!(sim.state().clock_ticks >= 2 * 40 * 60, "the clock runs the full 2 x half either way");
    }
}

// ---------------------------------------------------------------------------------------------
// Determinism and backward compatibility
// ---------------------------------------------------------------------------------------------

#[test]
fn referee_is_deterministic_across_runs_and_save_load() {
    let run = |split: Option<u32>| {
        let mut snap = FixtureSnapshot::sample_five_a_side(77);
        snap.rules.half_duration_ticks = 2 * 60 * 60 / 2;
        snap.rules.home_controller = SideController::Cpu(CpuDifficulty::WorldClass);
        snap.rules.away_controller = SideController::Cpu(CpuDifficulty::WorldClass);
        let mut sim = MatchSimulation::new(&snap).unwrap();
        let mut hashes = Vec::new();
        let mut t = 0;
        while !sim.is_finished() {
            if split == Some(t) {
                let bytes = sim.save_state().unwrap();
                let mut fresh = MatchSimulation::new(&snap).unwrap();
                fresh.load_state(&bytes).unwrap();
                sim = fresh;
            }
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            hashes.push(sim.state_hash());
            t += 1;
        }
        (hashes, sim.state().recorded_events.clone())
    };
    let (a, ea) = run(None);
    let (b, eb) = run(None);
    let (c, ec) = run(Some(3_000));
    assert_eq!(a, b);
    assert_eq!(a, c, "save/load mid-match replays bit for bit");
    assert_eq!(ea, eb);
    assert_eq!(ea, ec);
}

#[test]
fn old_ruleset_snapshot_and_event_json_still_load() {
    // RuleSet JSON written before the referee profile and rule book existed.
    let old_rules = r#"{"half_duration_ticks":7200,"offsides_enabled":true,"fouls_enabled":true,
        "home_controller":{"kind":"Human"},"away_controller":{"kind":"Cpu","difficulty":"Normal"}}"#;
    let r: RuleSet = serde_json::from_str(old_rules).unwrap();
    assert_eq!(r.referee, RefereeProfile::default());
    assert_eq!(r.profile, psfc_sim::RulesProfileChoice::Auto);
    let strict = r#"{"half_duration_ticks":7200,"offsides_enabled":true,"fouls_enabled":true,
        "home_controller":{"kind":"Human"},"away_controller":{"kind":"Human"},
        "profile":"Laws","referee":{"foul_strictness":"Strict","card_strictness":"Lenient","advantage":"Often"}}"#;
    let r: RuleSet = serde_json::from_str(strict).unwrap();
    assert_eq!(r.referee.foul_strictness, Strictness::Strict);
    assert_eq!(r.referee.card_strictness, Strictness::Lenient);

    // A saved match state from before the referee: strip every new field and load it.
    let mut sim = lab(true);
    edit(&mut sim, |st| {
        place(st, HOME, 9, 0, 0, 5_000, 0);
        give_ball(st, HOME, 9, 450);
    });
    sim.referee_whistle((TeamSide::Away, 4), (TeamSide::Home, 9), Offence::Charge, Some(FoulGrade::Careless), Vec2::ZERO);
    let mut v: serde_json::Value = serde_json::from_slice(&sim.save_state().unwrap()).unwrap();
    let o = v.as_object_mut().unwrap();
    o.remove("referee");
    o["rules"].as_object_mut().unwrap().remove("referee");
    o["rules"].as_object_mut().unwrap().remove("profile");
    if let Some(pa) = o.get_mut("pending_advantage").and_then(|p| p.as_object_mut()) {
        for k in ["restart_code", "pending_red", "dogso", "victim_idx"] {
            pa.remove(k);
        }
    }
    for ev in o["recorded_events"].as_array_mut().unwrap() {
        ev.as_object_mut().unwrap().remove("call");
    }
    for side in o["player_stats"].as_array_mut().unwrap() {
        for st in side.as_array_mut().unwrap() {
            st.as_object_mut().unwrap().remove("blue_cards");
        }
    }
    let mut old = lab(true);
    old.load_state(&serde_json::to_vec(&v).unwrap()).unwrap();
    assert!(old.state().referee.is_default());
    tick_n(&mut old, 30);

    // An event without a call serializes exactly as before (no "call" key).
    let ev = sim.state().recorded_events.iter().find(|e| e.event_type == MatchEventType::KickOff).unwrap();
    assert!(!serde_json::to_string(ev).unwrap().contains("\"call\""));
    let foul = sim.state().recorded_events.iter().find(|e| e.event_type == MatchEventType::Foul).unwrap();
    assert!(serde_json::to_string(foul).unwrap().contains("\"offence\":\"charge\""));
}

#[test]
fn laws_edition_is_declared() {
    assert!(psfc_sim::LAWS_EDITION.contains("2026/27"));
    assert!(psfc_sim::FUTSAL_LAWS_EDITION.contains("2026/27"));
    assert_eq!(RulesProfile::of_rules(&RuleSet::default_eleven_a_side(), &psfc_sim::MatchFormat::eleven_a_side()), RulesProfile::Laws);
    assert_eq!(RulesProfile::of_rules(&RuleSet::default_five_a_side(), &psfc_sim::MatchFormat::five_a_side()), RulesProfile::Rush);
}

// ---------------------------------------------------------------------------------------------
// Measurement harness (ignored)
// ---------------------------------------------------------------------------------------------

#[derive(Default, Debug, Clone)]
struct Tally {
    open_ticks: u64,
    matches: u64,
    fouls: [u64; 2],
    yellow: [u64; 2],
    red: [u64; 2],
    blue: [u64; 2],
    penalties: [u64; 2],
    free_kicks: [u64; 2],
    advantages: [u64; 2],
    keeper_8s: u64,
    by_offence: [u64; 9],
    by_grade: [u64; 4],
    spa: u64,
    dogso: u64,
    gk_hold_max_ticks: u32,
    onsets_on: u64,
    onsets_off: u64,
    onsets_mutual: u64,
    holds: u64,
    cuts: u64,
    tackles_ball_first: u64,
    tackles_man_first: u64,
    hist: [[[u64; 12]; 3]; 3],
    goals: [u64; 2],
}

fn offence_idx(o: Offence) -> usize {
    o as usize
}

fn run(eleven: bool, home: CpuDifficulty, away: CpuDifficulty, autopilot: bool, seed: u64, minutes: u32, t: &mut Tally) {
    let mut snap = if eleven {
        FixtureSnapshot::sample_eleven_a_side(seed)
    } else {
        FixtureSnapshot::sample_five_a_side(seed)
    };
    snap.rules.half_duration_ticks = minutes * 60 * 60 / 2;
    snap.rules.home_controller = if autopilot { SideController::Human } else { SideController::Cpu(home) };
    snap.rules.away_controller = SideController::Cpu(away);
    let trace = std::env::var("REF_TRACE").is_ok();
    if trace {
        snap.rules.fouls_enabled = false;
    }
    let mut sim = MatchSimulation::new(&snap).unwrap();
    let cap = snap.rules.half_duration_ticks * 5 + 6_000;
    let mut hold = 0_u32;
    let mut eps: Vec<psfc_sim::referee::ContactEpisode> = Vec::new();
    let mut tdiag = psfc_sim::referee::RefereeDiag::default();
    while !sim.is_finished() && sim.state().tick < cap {
        let inp = if autopilot {
            psfc_sim::ai::suggest_cpu_input(sim.state(), TeamSide::Home, home)
        } else {
            InputFrame::IDLE
        };
        let pre = psfc_sim::referee::PreTick::capture(sim.state());
        let was_open = matches!(sim.state().phase, MatchPhase::OpenPlay);
        sim.tick(&[inp, InputFrame::IDLE]);
        if trace && was_open && matches!(sim.state().phase, MatchPhase::OpenPlay) {
            let st = sim.state();
            let r = psfc_sim::referee::scan_contacts(st, &pre, &eps, &mut tdiag);
            eps = r.episodes;
            for c in r.candidates {
                let o = &st.players[c.offender.0.index()][c.offender.1];
                let v = &st.players[c.victim.0.index()][c.victim.1];
                let ov = pre.vel[c.offender.0.index()][c.offender.1];
                let vv = pre.vel[c.victim.0.index()][c.victim.1];
                let sp = |x: psfc_sim::Vec2| x.len().to_milli();
                println!(
                    "t{} {:?} {:?} f{} {:?} on_ball {} | off {:?}{} {:?} {:?} v{} | vic {:?}{} {:?} {:?} v{} | owner {:?} ballz {} d_ball_o {} d_ball_v {}",
                    st.tick, c.offence, c.kind, c.force_mm_s, c.bearing, c.on_ball,
                    c.offender.0, c.offender.1, o.role, o.action, sp(ov),
                    c.victim.0, c.victim.1, v.role, v.action, sp(vv),
                    st.ball.owner, st.ball.pos.z.to_milli(),
                    o.pos.dist(st.ball.pos.xy()).to_milli(), v.pos.dist(st.ball.pos.xy()).to_milli()
                );
            }
        } else if trace {
            eps.clear();
        }
        let st = sim.state();
        if matches!(st.phase, MatchPhase::OpenPlay) {
            t.open_ticks += 1;
        }
        let holding = [TeamSide::Home, TeamSide::Away].iter().any(|&s| st.ball.owner == Some((s, 0)) && st.ball.gk_hold_ticks > 0);
        hold = if holding && matches!(st.phase, MatchPhase::OpenPlay) { hold + 1 } else { 0 };
        t.gk_hold_max_ticks = t.gk_hold_max_ticks.max(hold);
        for ev in sim.drain_events() {
            let s = ev.team.index();
            match ev.event_type {
                MatchEventType::Foul => {
                    if let Some(c) = &ev.call {
                        t.fouls[s] += 1;
                        t.by_offence[offence_idx(c.offence)] += 1;
                        let g = match c.grade {
                            None => 0,
                            Some(FoulGrade::Careless) => 1,
                            Some(FoulGrade::Reckless) => 2,
                            Some(FoulGrade::ExcessiveForce) => 3,
                        };
                        t.by_grade[g] += 1;
                        match c.tactical {
                            Tactical::StoppedPromisingAttack => t.spa += 1,
                            Tactical::DeniedGoalScoringOpportunity => t.dogso += 1,
                            Tactical::None => {}
                        }
                    }
                }
                MatchEventType::YellowCard => t.yellow[s] += 1,
                MatchEventType::RedCard => t.red[s] += 1,
                MatchEventType::BlueCard => t.blue[s] += 1,
                MatchEventType::PenaltyKick => t.penalties[s] += 1,
                MatchEventType::FreeKick => t.free_kicks[s] += 1,
                MatchEventType::Advantage => t.advantages[s] += 1,
                MatchEventType::KeeperEightSeconds => t.keeper_8s += 1,
                MatchEventType::Goal => t.goals[s] += 1,
                _ => {}
            }
        }
    }
    let d = sim.state().referee.diag;
    t.onsets_on += u64::from(d.onsets_on_ball);
    t.onsets_off += u64::from(d.onsets_off_ball);
    t.onsets_mutual += u64::from(d.onsets_mutual);
    t.holds += u64::from(d.holds);
    t.cuts += u64::from(d.path_cuts);
    t.tackles_ball_first += u64::from(d.tackles_ball_first);
    t.tackles_man_first += u64::from(d.tackles_man_first);
    for a in 0..3 {
        for b in 0..3 {
            for c in 0..12 {
                t.hist[a][b][c] += u64::from(d.onset_hist[a][b][c]);
            }
        }
    }
    t.matches += 1;
}

#[test]
#[ignore]
fn referee_measure() {
    use CpuDifficulty::{Professional, WorldClass};
    let presets: [(&str, bool, CpuDifficulty, CpuDifficulty, bool); 5] = [
        ("5v5 world_class vs world_class", false, WorldClass, WorldClass, false),
        ("5v5 professional vs professional", false, Professional, Professional, false),
        ("11v11 professional vs professional", true, Professional, Professional, false),
        ("5v5 autopilot-world_class vs world_class", false, WorldClass, WorldClass, true),
        ("11v11 autopilot-professional vs professional", true, Professional, Professional, true),
    ];
    let only = std::env::var("REF_PRESETS").ok();
    let seeds: u64 = std::env::var("REF_SEEDS").ok().and_then(|v| v.parse().ok()).unwrap_or(3);
    let minutes: u32 = std::env::var("REF_MINUTES").ok().and_then(|v| v.parse().ok()).unwrap_or(10);
    println!("| config | fouls/team/10' (H/A) | yellow | red | blue | pens | FK | adv | 8s | gk hold max s | on-ball onsets | off-ball | mutual | holds | tackles ball/man |");
    println!("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|");
    for (pi, (name, eleven, h, a, ap)) in presets.into_iter().enumerate() {
        if only.as_ref().is_some_and(|o| !o.contains(&pi.to_string())) {
            continue;
        }
        let mut t = Tally::default();
        for seed in 1..=seeds {
            run(eleven, h, a, ap, seed, minutes, &mut t);
        }
        let per10 = |x: u64| x as f64 * 36_000.0 / t.open_ticks.max(1) as f64;
        println!(
            "| {name} | {:.2} / {:.2} | {:.2} / {:.2} | {:.2} / {:.2} | {:.2} / {:.2} | {:.2} / {:.2} | {:.2} / {:.2} | {:.2} / {:.2} | {} | {:.2} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} / {:.1} |",
            per10(t.fouls[0]),
            per10(t.fouls[1]),
            per10(t.yellow[0]),
            per10(t.yellow[1]),
            per10(t.red[0]),
            per10(t.red[1]),
            per10(t.blue[0]),
            per10(t.blue[1]),
            per10(t.penalties[0]),
            per10(t.penalties[1]),
            per10(t.free_kicks[0]),
            per10(t.free_kicks[1]),
            per10(t.advantages[0]),
            per10(t.advantages[1]),
            t.keeper_8s,
            f64::from(t.gk_hold_max_ticks) / 60.0,
            per10(t.onsets_on),
            per10(t.onsets_off),
            per10(t.onsets_mutual),
            per10(t.holds),
            per10(t.tackles_ball_first),
            per10(t.tackles_man_first),
        );
        println!(
            "    offences {:?} grades(none,careless,reckless,excessive) {:?} spa {} dogso {} goals {:?} path cuts/10 {:.1}",
            t.by_offence, t.by_grade, t.spa, t.dogso, t.goals, per10(t.cuts)
        );
        if std::env::var("REF_HIST").is_ok() {
            for (oi, on) in ["contest", "on-man", "off-ball"].iter().enumerate() {
                for (bi, b) in ["behind", "side", "front"].iter().enumerate() {
                    println!("    {on} {b}: {:?}", t.hist[oi][bi]);
                }
            }
        }
    }
}
