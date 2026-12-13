//! Direction reversals in CPU v CPU play (ignored by default): a player moving faster than 2 m/s who
//! is moving more than 120 degrees the other way 20 ticks (1/3 s) later. Real players make about
//! 1.3 turns of more than 90 degrees a minute (Bloomfield, Polman & O'Donoghue 2007, J Sports Sci
//! Med 6: 63-70: 726 turns a match, 609 of them 0-90 degrees). Each reversal is put down to its
//! cause: the AI's wanted velocity reversed (its target jumped, or he ran past a target he was
//! close to, or the target stayed put and the path turned), only the avoidance stage's choice
//! reversed, or neither (contact or the motion model).
//! Run: `cargo test -p psfc-replay --release --test diag_reversal -- --ignored --nocapture`
//! (`FORMAT=11v11` for the full-size format, `LEVEL=legendary|world_class|amateur`, and
//! `SHOW=<situation text>`, e.g. `SHOW="own team"`, to print the first four target-jump reversals
//! of that situation tick by tick).
use psfc_sim::{CpuDifficulty, FixtureSnapshot, InputFrame, MatchPhase, MatchSimulation, SideController, Vec2};
use std::collections::BTreeMap;

const W: usize = 20;
/// The plan's decision for a player: (support kind, run role, support carrier, slot, near support).
type Decision = (u8, u8, u8, u8, u8);
static DBG_SHOWN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn ang(a: (f64, f64), b: (f64, f64)) -> f64 {
    let d = (a.1.atan2(a.0) - b.1.atan2(b.0)).to_degrees();
    ((d + 540.0) % 360.0 - 180.0).abs()
}
fn v(p: Vec2) -> (f64, f64) {
    (p.x.to_milli() as f64 / 1000.0, p.y.to_milli() as f64 / 1000.0)
}
fn len(a: (f64, f64)) -> f64 {
    a.0.hypot(a.1)
}

#[test]
#[ignore]
fn diag_reversals() {
    let level = match std::env::var("LEVEL").as_deref() {
        Ok("legendary") => CpuDifficulty::Legendary,
        Ok("world_class") => CpuDifficulty::WorldClass,
        Ok("amateur") => CpuDifficulty::Amateur,
        _ => CpuDifficulty::Professional,
    };
    let eleven = std::env::var("FORMAT").as_deref() == Ok("11v11");
    // (situation, cause) -> count; situation -> player-ticks
    let mut cnt: BTreeMap<(String, String), u64> = BTreeMap::new();
    let mut time: BTreeMap<String, u64> = BTreeMap::new();
    for seed in 1..=4u64 {
        let mut snap = if eleven { FixtureSnapshot::sample_eleven_a_side(seed) } else { FixtureSnapshot::sample_five_a_side(seed) };
        snap.rules.half_duration_ticks = 2 * 60 * 60;
        snap.rules.home_controller = SideController::Cpu(level);
        snap.rules.away_controller = SideController::Cpu(level);
        let mut sim = MatchSimulation::new(&snap).unwrap();
        let n = sim.state().players[0].len();
        // per side, player: ring of (vel, desired, selected, target, pos)
        type Rec = ((f64, f64), (f64, f64), (f64, f64), (f64, f64), (f64, f64));
        let mut hist: Vec<Vec<Vec<Rec>>> = vec![vec![Vec::new(); n]; 2];
        let mut cool = vec![vec![0usize; n]; 2];
        let mut dec: Vec<Vec<Vec<Decision>>> = vec![vec![Vec::new(); n]; 2];
        let mut t = 0usize;
        while !sim.is_finished() && sim.state().tick < 40_000 {
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            t += 1;
            let st = sim.state();
            let open = matches!(st.phase, MatchPhase::OpenPlay);
            let mem = st.ai_memory.borrow();
            for s in 0..2 {
                for i in 0..n {
                    let p = &st.players[s][i];
                    let fresh = p.steer_debug.tick == st.tick;
                    let des = if fresh { v(p.steer_debug.desired) } else { (0.0, 0.0) };
                    let sel = if fresh { v(p.steer_debug.selected) } else { (0.0, 0.0) };
                    let tgt = mem[s].target.get(i).map(|&x| v(x)).unwrap_or((0.0, 0.0));
                    let rec: Rec = (v(p.vel), des, sel, tgt, v(p.pos));
                    let h = &mut hist[s][i];
                    h.push(rec);
                    if h.len() > W + 1 {
                        h.remove(0);
                    }
                    let g = |v: &Vec<u8>| v.get(i).copied().unwrap_or(255);
                    let near = if mem[s].near_idx.contains(&(i as u8)) { 1 } else { 0 };
                    let dd = &mut dec[s][i];
                    dd.push((g(&mem[s].sup_kind), g(&mem[s].run_role), g(&mem[s].sup_carrier), g(&mem[s].slot_of), near));
                    if dd.len() > W + 1 {
                        dd.remove(0);
                    }
                    if !open || h.len() < W + 1 || p.sent_off {
                        continue;
                    }
                    let situ = if i == 0 {
                        "keeper".to_string()
                    } else {
                        let who = if st.controlled_idx[s] == i { "controlled" } else { "AI" };
                        let ball = match st.ball.owner {
                            Some((side, idx)) if side as usize == s && idx == i => "carrier",
                            Some((side, _)) if side as usize == s => "own team has ball",
                            Some(_) => "opponents have ball",
                            None => "ball loose/in flight",
                        };
                        format!("{who}, {ball}")
                    };
                    *time.entry(situ.clone()).or_default() += 1;
                    let (a, b) = (h[0], h[W]);
                    if len(a.0) < 2.0 || len(b.0) < 2.0 || ang(a.0, b.0) <= 120.0 || t < cool[s][i] {
                        continue;
                    }
                    cool[s][i] = t + W;
                    let cause = if len(a.1) > 0.5 && len(b.1) > 0.5 && ang(a.1, b.1) > 120.0 {
                        let jump = ((a.3 .0 - b.3 .0).hypot(a.3 .1 - b.3 .1)) > 3.0;
                        let near = ((a.4 .0 - a.3 .0).hypot(a.4 .1 - a.3 .1)) < 3.0;
                        if jump {
                            "wanted velocity reversed: target jumped >3 m"
                        } else if near {
                            "wanted velocity reversed: ran past a target <3 m away"
                        } else {
                            "wanted velocity reversed: target steady, path turned"
                        }
                    } else if len(a.2) > 0.5 && len(b.2) > 0.5 && ang(a.2, b.2) > 120.0 {
                        "avoidance choice reversed"
                    } else {
                        "neither (contact / motion model)"
                    };
                    let show = std::env::var("SHOW").is_ok_and(|w| situ.contains(w.as_str()));
                    if show && cause.contains("jumped") && DBG_SHOWN.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 4 {
                        println!("--- seed {seed} tick {} side {s} idx {i} slot-role {:?} mark {:?} presser {} cover {} phase {}", st.tick, p.role, mem[s].mark_of.get(i), mem[s].presser, mem[s].cover, mem[s].phase);
                        for (k, r) in h.iter().enumerate().step_by(2) {
                            println!("  t-{:2} pos ({:6.1},{:6.1}) vel ({:5.1},{:5.1}) desired ({:5.2},{:5.2}) target ({:6.1},{:6.1})", W - k, r.4 .0, r.4 .1, r.0 .0, r.0 .1, r.1 .0, r.1 .1, r.3 .0, r.3 .1);
                        }
                        let b = st.ball.pos;
                        println!("  ball ({:.1},{:.1}) owner {:?}", b.x.to_milli() as f64 / 1e3, b.y.to_milli() as f64 / 1e3, st.ball.owner);
                    }
                    let cause = if cause.contains("jumped") {
                        let (d0, d1) = (dec[s][i][0], dec[s][i][W]);
                        let what = if d0.1 != d1.1 { "run role changed" }
                            else if d0.4 != d1.4 { "near-support pick changed" }
                            else if d0.2 != d1.2 { "new carrier" }
                            else if d0.0 != d1.0 { "support spot kind changed" }
                            else if d0.3 != d1.3 { "slot changed" }
                            else { "same decision" };
                        format!("{cause} / {what}")
                    } else { cause.to_string() };
                    *cnt.entry((situ, cause)).or_default() += 1;
                }
            }
        }
    }
    let total_t: u64 = time.values().sum();
    let total_c: u64 = cnt.values().sum();
    println!("reversals per player-minute, all: {:.1}", total_c as f64 / (total_t as f64 / 3600.0));
    for (situ, tk) in &time {
        let c: u64 = cnt.iter().filter(|((s, _), _)| s == situ).map(|(_, c)| *c).sum();
        println!("{situ:40} {:5.1} per player-minute ({c} in {:.1} player-min)", c as f64 / (*tk as f64 / 3600.0), *tk as f64 / 3600.0);
        for ((s, cause), c2) in &cnt {
            if s == situ {
                println!("    {cause:56} {:5.1}%", 100.0 * *c2 as f64 / c.max(1) as f64);
            }
        }
    }
}
