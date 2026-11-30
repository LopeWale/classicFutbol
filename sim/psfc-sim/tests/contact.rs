//! Round 5 body contact: two-radius body model, outcome ladder and the renderer contact word.
//!
//! `cargo test --release -p psfc-sim --test contact -- --ignored --nocapture contact_measure`
//! prints the core-penetration / stumble table for the `psfc-replay analyze --preset baseline`
//! configurations (same seeds, minutes and controllers).

use psfc_sim::avoidance::{self, Body, ContactResult};
use psfc_sim::{
    ContactInfo, CpuDifficulty, FixtureSnapshot, Fp, InputFrame, MatchEventType, MatchPhase,
    MatchSimulation, PlayerActionState, PlayerAttributes, SideController, TeamSide, Vec2,
};

fn f(v: psfc_sim::Fp) -> f64 {
    v.raw() as f64 / 4_294_967_296.0
}

#[derive(Default, Debug, Clone)]
struct Episode {
    /// 0 jostle (side-by-side), 1 head-on, 2 from behind, 3 crossing, 4 slow (either < 2 m/s).
    class: usize,
    closing: f64,
    ticks: u32,
    corr: [f64; 2],
    strength: [u8; 2],
    dist_sum: f64,
}

#[derive(Default, Debug, Clone)]
struct Measure {
    open_ticks: u64,
    /// Opponent pair-ticks with centres closer than 0.49 m (hard core violated).
    core_opp_pair_ticks: u64,
    /// Teammate pair-ticks with centres closer than 0.49 m.
    core_team_pair_ticks: u64,
    /// Pair-ticks with torso centres closer than 0.47 m (report acceptance: zero).
    torso_lt047: u64,
    min_opp_dist: f64,
    /// Pairs within the 0.81 m shell sum for > 15 ticks at < 0.5 m/s relative speed (open jostle
    /// pairs measured against their 0.58 m radius).
    stuck15: u64,
    /// Longest run (ticks) of an overlap deeper than 10 cm of the pair's radius.
    deep_clear_max: u32,
    /// Open-play transitions into `Stumbled` (any cause).
    stumbles: u64,
    /// Of which the player's Balance budget was empty the tick before (budget-driven).
    stumbles_budget: u64,
    fouls: u64,
    goals: u64,
    /// Jostle pair-ticks and their centre-distance histogram:
    /// `<0.50, 0.50-0.56, 0.56-0.62, 0.62-0.70, 0.70-0.80, >=0.80`.
    jostle_ticks: u64,
    jostle_hist: [u64; 6],
    /// Per-geometry-class opponent contact episodes:
    /// `[count, closing sum, stronger-won count, winner corr sum, loser corr sum, rest dist sum]`.
    episodes: [[f64; 6]; 5],
}

const CLASS_NAMES: [&str; 5] = ["side-by-side", "head-on", "from behind", "crossing", "slow"];

fn geometry_class(pa: Vec2, va: Vec2, pb: Vec2, vb: Vec2) -> usize {
    let (sa, sb) = (f(va.len()), f(vb.len()));
    if sa < 2.0 || sb < 2.0 {
        return 4;
    }
    let (ua, ub) = (va.normalize_or_zero(), vb.normalize_or_zero());
    let par = f(ua.dot(ub));
    let n = (pb - pa).normalize_or_zero();
    let travel = (ua + ub).normalize_or_zero();
    if par >= 0.866 {
        if f(n.dot(travel)).abs() <= 0.766 {
            0
        } else {
            2
        }
    } else if par <= -0.5 {
        1
    } else {
        3
    }
}

fn run_measure(eleven: bool, d: CpuDifficulty, autopilot: bool, seed: u64, m: &mut Measure) {
    let mut snap = if eleven {
        FixtureSnapshot::sample_eleven_a_side(seed)
    } else {
        FixtureSnapshot::sample_five_a_side(seed)
    };
    snap.rules.half_duration_ticks = 10 * 60 * 60 / 2;
    snap.rules.home_controller = if autopilot {
        SideController::Human
    } else {
        SideController::Cpu(d)
    };
    snap.rules.away_controller = SideController::Cpu(d);
    let mut sim = MatchSimulation::new(&snap).unwrap();
    let trace = std::env::var("CONTACT_TRACE").is_ok();
    let mut was_stumbled: Vec<bool> = Vec::new();
    let mut prev_budget: Vec<u16> = Vec::new();
    let mut prev_pos: Vec<Vec2> = Vec::new();
    let mut run15: Vec<u32> = Vec::new();
    let mut deep_run: Vec<u32> = Vec::new();
    let mut ep: Vec<Option<Episode>> = Vec::new();
    let cap = snap.rules.half_duration_ticks * 5 + 6_000;
    while !sim.is_finished() && sim.state().tick < cap {
        let inp = if autopilot {
            psfc_sim::ai::suggest_cpu_input(sim.state(), TeamSide::Home, d)
        } else {
            InputFrame::IDLE
        };
        let was_open = matches!(sim.state().phase, MatchPhase::OpenPlay);
        sim.tick(&[inp, InputFrame::IDLE]);
        for ev in sim.drain_events() {
            match ev.event_type {
                MatchEventType::Foul => m.fouls += 1,
                MatchEventType::Goal => m.goals += 1,
                _ => {}
            }
        }
        let st = sim.state();
        let flat: Vec<_> = st.players.iter().flat_map(|s| s.iter()).collect();
        let n = flat.len();
        if was_stumbled.len() != n {
            was_stumbled = vec![false; n];
            prev_budget = vec![1_000; n];
            run15 = vec![0; n * n];
            deep_run = vec![0; n * n];
            ep = vec![None; n * n];
        }
        let open = was_open && matches!(st.phase, MatchPhase::OpenPlay);
        for (i, p) in flat.iter().enumerate() {
            let s = matches!(p.action, PlayerActionState::Stumbled { .. });
            if open && s && !was_stumbled[i] {
                m.stumbles += 1;
                if std::env::var("STUMBLE_TRACE").is_ok() {
                    let o = flat
                        .iter()
                        .filter(|q| q.team != p.team)
                        .min_by_key(|q| (q.pos - p.pos).len());
                    if let Some(o) = o {
                        println!(
                            "stumble t{} {:?} v{:.1} str{} own{:?} | opp {:?} v{:.1} str{} d{:.2} c{}",
                            st.tick,
                            p.action,
                            f(p.vel.len()),
                            p.attributes.strength,
                            st.ball.owner,
                            o.action,
                            f(o.vel.len()),
                            o.attributes.strength,
                            f((o.pos - p.pos).len()),
                            p.contact.strength_permille
                        );
                    }
                }
                if prev_budget[i] == 0 {
                    m.stumbles_budget += 1;
                }
            }
            was_stumbled[i] = s;
            prev_budget[i] = p.balance_budget;
        }
        let pos: Vec<Vec2> = flat.iter().map(|p| p.pos).collect();
        if !open || prev_pos.len() != n {
            prev_pos = pos;
            run15.iter_mut().for_each(|x| *x = 0);
            deep_run.iter_mut().for_each(|x| *x = 0);
            ep.iter_mut().for_each(|x| *x = None);
            continue;
        }
        m.open_ticks += 1;
        let stride = st.players[0].len().max(st.players[1].len());
        let fid = |i: usize| flat[i].team.index() * stride + flat[i].index;
        let corr: Vec<f64> = (0..n)
            .map(|i| f((pos[i] - prev_pos[i] - flat[i].vel.scale(Fp::from_ratio(1, 60))).len()))
            .collect();
        for a in 0..n {
            for b in (a + 1)..n {
                if flat[a].sent_off || flat[b].sent_off {
                    continue;
                }
                let k = a * n + b;
                let dd = f((pos[a] - pos[b]).len());
                let opp = flat[a].team != flat[b].team;
                let jostle_ticks = flat[a].jostle_ticks.max(flat[b].jostle_ticks);
                let jostling = flat[a].jostle_partner as usize == fid(b) + 1
                    && flat[b].jostle_partner as usize == fid(a) + 1
                    && jostle_ticks < avoidance::JOSTLE_MAX_TICKS + avoidance::JOSTLE_COOLDOWN_TICKS;
                let r = if jostling {
                    avoidance::jostle_pair_dist_mm(jostle_ticks) as f64 / 1000.0
                } else {
                    0.81
                };
                if opp {
                    m.min_opp_dist = m.min_opp_dist.min(dd);
                }
                if dd < 0.47 {
                    m.torso_lt047 += 1;
                }
                if jostling {
                    m.jostle_ticks += 1;
                    let bucket = [0.50, 0.56, 0.62, 0.70, 0.80].iter().filter(|&&e| dd >= e).count();
                    m.jostle_hist[bucket] += 1;
                }
                let rel = f((flat[a].vel - flat[b].vel).len());
                if dd + 0.01 < r && rel < 0.5 {
                    run15[k] += 1;
                    if run15[k] == 16 {
                        m.stuck15 += 1;
                    }
                } else {
                    run15[k] = 0;
                }
                if dd < r - 0.10 {
                    deep_run[k] += 1;
                    m.deep_clear_max = m.deep_clear_max.max(deep_run[k]);
                } else {
                    deep_run[k] = 0;
                }
                if dd < 0.49 {
                    if opp {
                        m.core_opp_pair_ticks += 1;
                    } else {
                        m.core_team_pair_ticks += 1;
                    }
                    if trace {
                        println!(
                            "core t{} d{:.3} {}:{} {:?} v{:.1} | {}:{} {:?} v{:.1} own {:?}",
                            st.tick,
                            dd,
                            flat[a].team.index(),
                            flat[a].index,
                            flat[a].action,
                            f(flat[a].vel.len()),
                            flat[b].team.index(),
                            flat[b].index,
                            flat[b].action,
                            f(flat[b].vel.len()),
                            st.ball.owner
                        );
                    }
                }
                // Opponent contact episodes (centres within 0.82 m).
                if !opp {
                    continue;
                }
                if dd < 0.82 {
                    let e = ep[k].get_or_insert_with(|| Episode {
                        class: geometry_class(prev_pos[a], flat[a].vel, prev_pos[b], flat[b].vel),
                        // Centre approach rate over the onset tick (independent of sim fields).
                        closing: ((f((prev_pos[a] - prev_pos[b]).len()) - dd) * 60.0).max(0.0),
                        strength: [flat[a].attributes.strength, flat[b].attributes.strength],
                        ..Default::default()
                    });
                    e.ticks += 1;
                    e.corr[0] += corr[a];
                    e.corr[1] += corr[b];
                    e.dist_sum += dd;
                } else if let Some(e) = ep[k].take() {
                    let row = &mut m.episodes[e.class];
                    row[0] += 1.0;
                    row[1] += e.closing;
                    let (w, l) = if e.corr[0] <= e.corr[1] { (0, 1) } else { (1, 0) };
                    if e.strength[w] >= e.strength[l] {
                        row[2] += 1.0;
                    }
                    row[3] += e.corr[w];
                    row[4] += e.corr[l];
                    row[5] += e.dist_sum / e.ticks.max(1) as f64;
                }
            }
        }
        prev_pos = pos;
    }
}

#[test]
#[ignore]
fn contact_measure() {
    let presets: [(&str, bool, CpuDifficulty, bool); 5] = [
        ("5v5 hard", false, CpuDifficulty::WorldClass, false),
        ("5v5 normal", false, CpuDifficulty::Professional, false),
        ("11v11 normal", true, CpuDifficulty::Professional, false),
        ("5v5 autopilot-hard", false, CpuDifficulty::WorldClass, true),
        ("11v11 autopilot-normal", true, CpuDifficulty::Professional, true),
    ];
    let mut all = Vec::new();
    println!("| config | core opp pair-ticks/10min | core team pair-ticks/10min | torso < 0.47 m pair-ticks | min opp dist m | stuck > 15 t (< 0.5 m/s) | deep overlap max ticks | stumbles/10min | fouls/match | goals/match |");
    println!("|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|");
    // `CONTACT_PRESETS=03` runs only presets 0 and 3 (tuning).
    let only = std::env::var("CONTACT_PRESETS").ok();
    for (pi, (name, eleven, d, ap)) in presets.into_iter().enumerate() {
        if only.as_ref().is_some_and(|o| !o.contains(&pi.to_string())) {
            continue;
        }
        let mut m = Measure {
            min_opp_dist: 1e9,
            ..Default::default()
        };
        for seed in 1..=3_u64 {
            run_measure(eleven, d, ap, seed, &mut m);
        }
        let per10 = |x: u64| x as f64 * 36_000.0 / m.open_ticks.max(1) as f64;
        println!(
            "| {name} | {:.1} | {:.1} | {} | {:.3} | {} | {} | {:.2} ({:.2} budget) | {:.2} | {:.2} |",
            per10(m.core_opp_pair_ticks),
            per10(m.core_team_pair_ticks),
            m.torso_lt047,
            m.min_opp_dist,
            m.stuck15,
            m.deep_clear_max,
            per10(m.stumbles),
            per10(m.stumbles_budget),
            m.fouls as f64 / 3.0,
            m.goals as f64 / 3.0
        );
        all.push((name, m));
    }
    println!("\nJostle centre distance (pair-ticks): <0.50 | 0.50-0.56 | 0.56-0.62 | 0.62-0.70 | 0.70-0.80 | >=0.80");
    for (name, m) in &all {
        println!("{name}: {} jostle pair-ticks, hist {:?}", m.jostle_ticks, m.jostle_hist);
    }
    println!("\n| config | geometry | episodes | mean closing m/s | stronger won % | winner corr m | loser corr m | mean centre dist m |");
    println!("|---|---|---:|---:|---:|---:|---:|---:|");
    for (name, m) in &all {
        for (c, row) in m.episodes.iter().enumerate() {
            if row[0] == 0.0 {
                continue;
            }
            let k = row[0];
            println!(
                "| {name} | {} | {} | {:.2} | {:.0} | {:.3} | {:.3} | {:.3} |",
                CLASS_NAMES[c],
                k,
                row[1] / k,
                100.0 * row[2] / k,
                row[3] / k,
                row[4] / k,
                row[5] / k
            );
        }
    }
}

// -------------------------------------------------------------------------------------------------
// Scenario harness on the public solver: integrate `x + v dt` (the predicted position), resolve,
// apply the returned core velocity response. Bodies are driven by `motion_step` toward a fixed
// desired velocity and are NOT steered by avoidance nor constrained by `contact_constrain`: the
// worst case (a scripted lunge, a human pushing the stick into the opponent).
// -------------------------------------------------------------------------------------------------

fn attrs() -> PlayerAttributes {
    FixtureSnapshot::sample_five_a_side(1).home.starters[1].attributes
}

struct Driven {
    body: Body,
    desired: Vec2,
}

struct Tick {
    pre: Vec<Vec2>,
    res: ContactResult,
    post: Vec<Vec2>,
}

fn step(ds: &mut [Driven], a: &PlayerAttributes) -> Tick {
    let dt = Fp::from_ratio(1, 60);
    for d in ds.iter_mut() {
        d.body.vel = avoidance::motion_step(d.body.vel, d.desired, a, false);
        d.body.pos += d.body.vel.scale(dt);
    }
    let mut bodies: Vec<Body> = ds.iter().map(|d| d.body).collect();
    let pre: Vec<Vec2> = bodies.iter().map(|b| b.pos).collect();
    let res = avoidance::resolve_contacts(&mut bodies);
    for (i, d) in ds.iter_mut().enumerate() {
        assert_eq!(bodies[i].vel, d.body.vel, "the solver never writes Body::vel");
        d.body.pos = bodies[i].pos;
        d.body.stuck_ticks = bodies[i].stuck_ticks;
        d.body.vel += res.dvel[i];
    }
    let post = ds.iter().map(|d| d.body.pos).collect();
    Tick { pre, res, post }
}

fn driven(x: i64, y: i64, vx: i64, vy: i64, team: u8) -> Driven {
    let v = Vec2::from_milli(vx, vy);
    Driven {
        body: Body {
            pos: Vec2::from_milli(x, y),
            vel: v,
            team,
            ..Body::default()
        },
        desired: v,
    }
}

const CORE_MIN_M: f64 = 0.49;

#[test]
fn head_on_joggers_never_pass_inside_the_core() {
    let a = attrs();
    // Two joggers at 3 m/s each, head-on (6 m/s closing = 10 cm per tick). With the carrier
    // (class 0, never moved by the round-3 shell) against an engager the round-3 shell moved only
    // the engager, at most 3-6 cm per tick, so the bodies sank into each other. Round 5: the
    // carrier shares by effective mass, the shell cap is 8 cm (15 cm deep) per tick and the hard
    // core backs it up. Also equal tactical movers and an offset (glancing) run.
    let cases: [(&str, u8, bool, u8, i64); 3] = [
        ("carrier vs engager", avoidance::CLASS_LOCKED, true, avoidance::CLASS_ENGAGER, 0),
        ("carrier vs engager offset", avoidance::CLASS_LOCKED, true, avoidance::CLASS_ENGAGER, 150),
        ("tactical pair", avoidance::CLASS_TACTICAL, false, avoidance::CLASS_TACTICAL, 0),
    ];
    for (name, ca, carrier, cb, offset) in cases {
        let mut ds = vec![driven(-2_000, 0, 3_000, 0, 0), driven(2_000, offset, -3_000, 0, 1)];
        ds[0].body.class = ca;
        ds[0].body.carrier = carrier;
        ds[1].body.class = cb;
        let mut first_contact: Option<usize> = None;
        let mut min_pre = f64::MAX;
        let mut min_after = f64::MAX;
        for t in 0..120 {
            let tk = step(&mut ds, &a);
            let pre_d = f((tk.pre[1] - tk.pre[0]).len());
            let post_d = f((tk.post[1] - tk.post[0]).len());
            if first_contact.is_none() && pre_d < 0.81 {
                first_contact = Some(t);
            }
            if first_contact.is_some() {
                min_pre = min_pre.min(pre_d);
                min_after = min_after.min(post_d);
            }
        }
        assert!(first_contact.is_some(), "{name}: no contact");
        println!(
            "{name}: first contact tick {first_contact:?}, min predicted {min_pre:.4} m, min resolved {min_after:.4} m"
        );
        assert!(
            min_after >= CORE_MIN_M,
            "{name}: centres {min_after:.4} m < {CORE_MIN_M} m after the first contact tick"
        );
    }
}

#[test]
fn five_mps_contact_is_capped_and_does_not_jitter() {
    let a = attrs();
    let cap = f(Fp::from_milli(avoidance::PUSH_CAP_DEEP_MM + avoidance::CORE_CAP_MM)) + 1e-3;
    // 5 m/s closing: a 5 m/s runner into a standing body, and two 2.5 m/s runners head-on.
    for (name, mut ds) in [
        ("runner into standing", vec![driven(-2_000, 0, 5_000, 0, 0), driven(0, 0, 0, 0, 1)]),
        ("2.5 + 2.5 head-on", vec![driven(-2_000, 0, 2_500, 0, 0), driven(2_000, 0, -2_500, 0, 1)]),
    ] {
        let mut last_sign = [0_i32; 2];
        let mut flips = 0;
        let mut min_post = f64::MAX;
        let mut contact_ticks = 0;
        for _ in 0..150 {
            let tk = step(&mut ds, &a);
            let n = (tk.pre[1] - tk.pre[0]).normalize_or_zero();
            #[allow(clippy::needless_range_loop)]
            for i in 0..2 {
                let dl = f(tk.res.disp[i].len());
                assert!(dl <= cap, "{name}: body {i} displaced {dl:.4} m > cap {cap:.4} m");
                // Separation step along the contact normal: body 0 must only ever move away from
                // body 1 (negative), body 1 away from body 0 (positive).
                let along = f(tk.res.disp[i].dot(n));
                let sign = if along > 1e-4 {
                    1
                } else if along < -1e-4 {
                    -1
                } else {
                    0
                };
                if sign != 0 {
                    if last_sign[i] != 0 && sign != last_sign[i] {
                        flips += 1;
                    }
                    last_sign[i] = sign;
                }
            }
            let pd = f((tk.post[1] - tk.post[0]).len());
            if pd < 0.82 {
                contact_ticks += 1;
                min_post = min_post.min(pd);
            }
        }
        println!("{name}: contact ticks {contact_ticks}, min centre distance {min_post:.4} m, flips {flips}");
        assert!(contact_ticks > 10, "{name}: no sustained contact");
        assert_eq!(flips, 0, "{name}: separation step changed sign");
        assert!(min_post >= CORE_MIN_M, "{name}: centres {min_post:.4} m inside the core");
    }
}

/// Defender (team 1) drives into a slow carrier (team 0) shoulder-on for 90 ticks. Returns the
/// carrier's and the defender's summed solver displacement (m) and the carrier's worst outcome.
fn shoulder_contest(carrier_str: u8, defender_str: u8) -> (f64, f64, u8) {
    let a = attrs();
    let mut carrier = driven(0, 0, 500, 0, 0);
    carrier.body.carrier = true;
    carrier.body.class = avoidance::CLASS_LOCKED;
    carrier.body.strength = carrier_str;
    carrier.body.mass = 68 + carrier_str as i64 * 3 / 10;
    carrier.body.can_stumble = true;
    let mut def = driven(0, -1_500, 0, 4_000, 1);
    def.body.class = avoidance::CLASS_ENGAGER;
    def.body.strength = defender_str;
    def.body.mass = 68 + defender_str as i64 * 3 / 10;
    def.body.can_stumble = true;
    let mut ds = vec![carrier, def];
    let (mut dc, mut dd, mut worst) = (0.0, 0.0, 0);
    let mut touching = false;
    for _ in 0..90 {
        // The defender keeps driving at the carrier's current position.
        ds[1].desired = (ds[0].body.pos - ds[1].body.pos)
            .normalize_or_zero()
            .scale(Fp::from_milli(4_000));
        let v_before = [ds[0].body.vel, ds[1].body.vel];
        let tk = step(&mut ds, &a);
        dc += f(tk.res.disp[0].len());
        dd += f(tk.res.disp[1].len());
        // Ladder at contact onset, as the sim evaluates it (closing x the carrier's share).
        let in_contact = f((tk.pre[1] - tk.pre[0]).len()) < 0.82;
        if in_contact && !touching {
            let n = (tk.pre[1] - tk.pre[0]).normalize_or_zero();
            let closing = (v_before[1] - v_before[0]).dot(n).abs();
            let share = avoidance::absorbed_share(&ds[0].body, &ds[1].body);
            let absorbed = closing.mul(share).to_milli();
            worst = worst.max(avoidance::stumble_outcome(&ds[0].body, absorbed, false, false).0);
        }
        touching = in_contact;
        assert!(f((tk.post[1] - tk.post[0]).len()) >= CORE_MIN_M);
    }
    (dc, dd, worst)
}

#[test]
fn strength_contest_shielding_carrier_vs_defender() {
    // Strong carrier (85) shielding at 0.5 m/s against a weak defender (45): kinetic shielding
    // (FC 24) makes the carrier the heavy body, he keeps the ball (no outcome) and moves less.
    let (dc, dd, worst) = shoulder_contest(85, 45);
    println!("strong carrier: carrier moved {dc:.3} m, defender {dd:.3} m, outcome {worst}");
    assert_eq!(worst, 0, "strong shielding carrier must keep the ball");
    assert!(dc < dd, "strong carrier moved {dc:.3} m >= defender {dd:.3} m");
    // Reverse pairing: weak carrier (45) against a strong defender (90) is displaced (FIFA 12 PIE:
    // the carrier is not an immovable wall) and moves more than the defender.
    let (dc2, dd2, _) = shoulder_contest(45, 90);
    println!("weak carrier: carrier moved {dc2:.3} m, defender {dd2:.3} m");
    assert!(dc2 > 0.02, "weak carrier was not displaced ({dc2:.3} m)");
    assert!(dc2 > dd2, "weak carrier moved {dc2:.3} m <= defender {dd2:.3} m");
    assert!(dc2 > dc, "Strength made no difference");
}

#[test]
fn outcome_ladder_jostle_stumble_extended() {
    let mk = |strength: u8, balance: u8| Body {
        strength,
        balance,
        can_stumble: true,
        ..Body::default()
    };
    let avg = mk(60, 60);
    // Below the first threshold (2.0 + 0.02 * 60 = 3.2 m/s absorbed): no outcome.
    assert_eq!(avoidance::stumble_outcome(&avg, 3_100, false, false).0, 0);
    let (t1, l1) = avoidance::stumble_outcome(&avg, 3_300, false, false);
    assert_eq!(t1, 1);
    assert!((200..=400).contains(&l1));
    assert_eq!(avoidance::stumble_outcome(&avg, 5_300, false, false), (2, 400));
    // Strength raises the head-on threshold, Balance the glancing one.
    // (95, 30): head-on resist 73 -> 3.46 m/s; (30, 95): glancing resist 73, head-on 51 -> 3.02.
    assert_eq!(avoidance::stumble_outcome(&mk(95, 30), 3_400, false, false).0, 0);
    assert_eq!(avoidance::stumble_outcome(&mk(30, 95), 3_400, true, false).0, 0);
    assert_eq!(avoidance::stumble_outcome(&mk(30, 95), 3_400, false, false).0, 1);
    // Not eligible (keeper, scripted action, dead ball): never.
    assert_eq!(avoidance::stumble_outcome(&Body::default(), 9_000, false, true).0, 0);

    // Balance budget exhausted: the next losing contact above the jostle speed is a stumble.
    assert_eq!(avoidance::stumble_outcome(&avg, 1_200, false, true), (1, 200));

    // The weaker body absorbs the larger share; a 7 m/s crash floors it, a 1 m/s nudge does not.
    let strong = Body {
        strength: 80,
        mass: 92,
        can_stumble: true,
        ..Body::default()
    };
    let weak = Body {
        strength: 40,
        mass: 80,
        team: 1,
        can_stumble: true,
        ..Body::default()
    };
    let s_weak = avoidance::absorbed_share(&weak, &strong);
    assert!(s_weak > Fp::HALF);
    let at = |closing: i64, b: &Body, share: Fp| {
        avoidance::stumble_outcome(b, Fp::from_milli(closing).mul(share).to_milli(), false, false).0
    };
    assert_eq!(at(1_000, &weak, s_weak), 0, "slow closing is a jostle");
    assert!(at(7_000, &weak, s_weak) >= 1, "the weaker body stumbles");
    assert_eq!(at(7_000, &strong, Fp::ONE - s_weak), 0, "the stronger body stays up");
    // Contest ramp replacing the round-3 step at a Strength difference of 8.
    assert_eq!(avoidance::strength_contest_milli(0), 0);
    assert_eq!(avoidance::strength_contest_milli(8), 500);
    assert_eq!(avoidance::strength_contest_milli(16), 1_000);

    // Through the solver: mass-weighted closing removal, the weaker body takes the larger change.
    let mut b = vec![
        Body {
            vel: Vec2::from_milli(7_000, 0),
            ..strong
        },
        Body {
            pos: Vec2::from_milli(50, 0),
            ..weak
        },
    ];
    let hard = avoidance::resolve_contacts(&mut b);
    assert!(hard.core[0] && hard.core[1]);
    assert!(hard.dvel[1].len() > hard.dvel[0].len());
    assert!(hard.dvel[0].x < Fp::ZERO && hard.dvel[1].x > Fp::ZERO);
}

#[test]
fn diving_keeper_is_pinned() {
    let mut b = vec![
        Body {
            pos: Vec2::from_milli(0, 0),
            pinned: true,
            class: avoidance::CLASS_LOCKED,
            ..Body::default()
        },
        Body {
            pos: Vec2::from_milli(300, 0),
            team: 1,
            ..Body::default()
        },
    ];
    avoidance::resolve_contacts(&mut b);
    assert_eq!(b[0].pos, Vec2::ZERO);
    assert!(b[1].pos.x > Fp::from_milli(300));
}

#[test]
fn contact_word_round_trip() {
    let cases = [
        ContactInfo::default(),
        ContactInfo {
            dir_bam: 0xFFFF,
            strength_permille: 1000,
            in_contact: true,
            other_is_carrier: true,
            yielded_this_tick: true,
        },
        ContactInfo {
            dir_bam: 12_345,
            strength_permille: 437,
            in_contact: true,
            other_is_carrier: false,
            yielded_this_tick: true,
        },
    ];
    for c in cases {
        let w = c.pack_word();
        assert_eq!(w >> 29, 0, "reserved bits must be 0");
        let u = ContactInfo::unpack_word(w);
        assert_eq!(
            (u.dir_bam, u.strength_permille, u.in_contact, u.other_is_carrier, u.yielded_this_tick),
            (c.dir_bam, c.strength_permille, c.in_contact, c.other_is_carrier, c.yielded_this_tick)
        );
    }
    // Strength saturates at 1000 within its 10 bits.
    let over = ContactInfo {
        strength_permille: 1023,
        ..Default::default()
    };
    assert_eq!(ContactInfo::unpack_word(over.pack_word()).strength_permille, 1000);
}

#[test]
fn match_contact_state_is_consistent_and_round_trips() {
    let mut snap = FixtureSnapshot::sample_five_a_side(7);
    snap.rules.half_duration_ticks = 2 * 60 * 60;
    snap.rules.home_controller = SideController::Cpu(CpuDifficulty::WorldClass);
    snap.rules.away_controller = SideController::Cpu(CpuDifficulty::WorldClass);
    let mut sim = MatchSimulation::new(&snap).unwrap();
    let mut seen_contact = 0;
    for _ in 0..6_000 {
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        let st = sim.state();
        let flat: Vec<_> = st.players.iter().flat_map(|s| s.iter()).collect();
        for p in &flat {
            // One body for all 22: no jostle lock opens for any pair, CPU pairs included (FIFA 12
            // removed FIFA 11's paired lock for every player).
            assert_eq!((p.jostle_partner, p.jostle_ticks), (0, 0), "tick {}: {} jostle-locked", st.tick, p.name);
            let c = p.contact;
            if !c.in_contact {
                assert_eq!((c.dir_bam, c.strength_permille, c.other_is_carrier), (0, 0, false));
                continue;
            }
            seen_contact += 1;
            assert!(c.strength_permille <= 1000);
            // The direction points at a body within the contact range.
            let dir = Vec2::from_bam(c.dir_bam, Fp::ONE);
            let near = flat.iter().any(|o| {
                let rel = o.pos - p.pos;
                let d = rel.len();
                d > Fp::ZERO
                    && d < Fp::from_milli(820)
                    && rel.normalize_or_zero().dot(dir) > Fp::from_milli(990)
            });
            if !near {
                let mut others: Vec<(f64, f64, usize)> = flat
                    .iter()
                    .enumerate()
                    .filter(|(_, o)| o.pos != p.pos)
                    .map(|(k, o)| {
                        let rel = o.pos - p.pos;
                        (f(rel.len()), f(rel.normalize_or_zero().dot(dir)), k)
                    })
                    .collect();
                others.sort_by(|a, b| a.0.total_cmp(&b.0));
                panic!(
                    "contact direction points at nobody: tick {} phase {:?} action {:?} z {} \
                     contact {:?} nearest (dist m, cos, flat idx) {:?}",
                    st.tick,
                    st.phase,
                    p.action,
                    f(p.z),
                    c,
                    &others[..others.len().min(3)]
                );
            }
        }
    }
    assert!(seen_contact > 0, "no contact in 100 s of 5v5 hard");
    // Contact state is sim state: it round-trips through save/load and the hash, and a rollback
    // replays bit-identically.
    let h = sim.state_hash();
    let bytes = sim.save_state().unwrap();
    let mut other = MatchSimulation::new(&snap).unwrap();
    other.load_state(&bytes).unwrap();
    assert_eq!(other.state_hash(), h);
    assert_eq!(other.state().players, sim.state().players);
    for _ in 0..600 {
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        other.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
    }
    assert_eq!(other.state_hash(), sim.state_hash());
}

#[test]
fn contact_free_state_hash_is_unchanged_by_round5_fields() {
    // The round-5 fields are hashed only when non-default: a state whose players carry the
    // defaults hashes exactly like one serialized before round 5 (fields absent).
    let snap = FixtureSnapshot::sample_five_a_side(3);
    let sim = MatchSimulation::new(&snap).unwrap();
    let h = sim.state_hash();
    let mut v: serde_json::Value = serde_json::from_slice(&sim.save_state().unwrap()).unwrap();
    for side in v["players"].as_array_mut().unwrap() {
        for p in side.as_array_mut().unwrap() {
            let o = p.as_object_mut().unwrap();
            for k in ["contact", "balance_budget", "jostle_partner", "jostle_ticks"] {
                assert!(o.remove(k).is_some(), "missing {k}");
            }
        }
    }
    let mut old = MatchSimulation::new(&snap).unwrap();
    old.load_state(&serde_json::to_vec(&v).unwrap()).unwrap();
    assert_eq!(old.state_hash(), h);
}
