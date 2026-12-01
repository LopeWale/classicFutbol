//! Loose-ball diagnostic: for CPU-v-CPU matches, the longest stretch of open play in which nobody
//! owns the ball, where it lay, and the nearest player of each side at its start and end.
//! Usage: `cargo run --release -p psfc-replay --example loosediag -- <5v5|11v11> <level> <seed_from>
//! <seed_to> [minutes] [away_level] [min_seconds]`
#![allow(clippy::float_arithmetic)]

use psfc_sim::{CpuDifficulty, FixtureSnapshot, InputFrame, MatchPhase, MatchSimulation, SideController};

fn lvl(s: &str) -> CpuDifficulty {
    match s {
        "amateur" => CpuDifficulty::Amateur,
        "semi_pro" => CpuDifficulty::SemiPro,
        "professional" => CpuDifficulty::Professional,
        "world_class" => CpuDifficulty::WorldClass,
        "legendary" => CpuDifficulty::Legendary,
        _ => panic!("level"),
    }
}

fn m(v: psfc_sim::Fp) -> f64 {
    v.to_milli() as f64 / 1000.0
}

fn nearest(sim: &MatchSimulation) -> String {
    let st = sim.state();
    let b = st.ball.pos;
    let mut out = String::new();
    for s in 0..2 {
        let mut best = (f64::MAX, 0usize);
        for (i, p) in st.players[s].iter().enumerate() {
            let d = (m(p.pos.x) - m(b.x)).hypot(m(p.pos.y) - m(b.y));
            if d < best.0 {
                best = (d, i);
            }
        }
        let p = &st.players[s][best.1];
        let sp = m(p.vel.x).hypot(m(p.vel.y));
        out.push_str(&format!(
            " side{s}: #{} d={:.2} v={:.1} ctrl={} {:?};",
            best.1,
            best.0,
            sp,
            st.controlled_idx[s] == best.1,
            p.action
        ));
    }
    out
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let five = a[1] == "5v5";
    let d = lvl(&a[2]);
    let s0: u64 = a[3].parse().unwrap();
    let s1: u64 = a[4].parse().unwrap();
    let minutes: u32 = a.get(5).map_or(10, |m| m.parse().unwrap());
    let d_away = a.get(6).map_or(d, |s| lvl(s));
    let min_s: f64 = a.get(7).map_or(10.0, |m| m.parse().unwrap());
    for seed in s0..=s1 {
        let mut snap = if five {
            FixtureSnapshot::sample_five_a_side(seed)
        } else {
            FixtureSnapshot::sample_eleven_a_side(seed)
        };
        snap.rules.half_duration_ticks = minutes * 60 * 60 / 2;
        snap.rules.home_controller = SideController::Cpu(d);
        snap.rules.away_controller = SideController::Cpu(d_away);
        let mut sim = MatchSimulation::new(&snap).unwrap();
        let cap = snap.rules.half_duration_ticks * 5 + 6000;
        let mut start: Option<(u32, String, f64, f64)> = None;
        let mut longest = 0.0f64;
        let mut total_long = 0.0f64;
        let mut lines = Vec::new();
        let trace: Option<(u32, u32, u32)> = std::env::var("TRACE").ok().map(|t| {
            let v: Vec<u32> = t.split(',').map(|x| x.parse().unwrap()).collect();
            (v[0], v[1], v.get(2).copied().unwrap_or(10))
        });
        let fouls = std::env::var("FOULS").is_ok();
        while !sim.is_finished() && sim.state().tick < cap {
            // The state before the tick: who was where when the offence was judged.
            let pre = if fouls { Some(sim.state().clone()) } else { None };
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            if let Some(pre) = pre {
                for e in sim.drain_events() {
                    let Some(call) = e.call.as_ref() else { continue };
                    if !matches!(e.event_type, psfc_sim::MatchEventType::Foul) {
                        continue;
                    }
                    let s = e.team.index();
                    let Some(i) = pre.players[s].iter().position(|p| Some(&p.footballer_id) == e.footballer_id.as_ref()) else { continue };
                    let p = &pre.players[s][i];
                    let b = pre.ball.pos;
                    let d = (m(p.pos.x) - m(b.x)).hypot(m(p.pos.y) - m(b.y));
                    let sp = m(p.vel.x).hypot(m(p.vel.y));
                    let grip = psfc_sim::avoidance::turn_grip_mm_s2(&p.attributes) as f64 / 1000.0;
                    let r = sp * sp / grip;
                    let chaser = psfc_sim::ai::elected_chaser(&pre, e.team) == Some(i);
                    println!(
                        "FOUL seed {seed} t{} {:?} side{s} #{i} ctrl={} chaser={chaser} loose={} d_ball={d:.2} v={sp:.1} turn_r={r:.2}",
                        e.tick,
                        call.offence,
                        pre.controlled_idx[s] == i,
                        pre.ball.owner.is_none()
                    );
                }
            }
            let st = sim.state();
            if let Some((t0, t1, every)) = trace {
                if st.tick >= t0 && st.tick <= t1 && (st.tick - t0).is_multiple_of(every) {
                    let cls = psfc_sim::avoidance::priority_classes(st);
                    let b = st.ball.pos;
                    let mut line = format!(
                        "t{} ball ({:.2},{:.2},{:.2}) v({:.2},{:.2}) owner {:?} lockout {:?}",
                        st.tick,
                        m(b.x),
                        m(b.y),
                        m(b.z),
                        m(st.ball.vel.x),
                        m(st.ball.vel.y),
                        st.ball.owner,
                        st.ball.kicker_lockout
                    );
                    for (s, side_cls) in cls.iter().enumerate() {
                        for (i, p) in st.players[s].iter().enumerate() {
                            let d = (m(p.pos.x) - m(b.x)).hypot(m(p.pos.y) - m(b.y));
                            if d < 3.0 {
                                line.push_str(&format!(
                                    " | s{s}#{i} cls{} ({:.2},{:.2}) v({:.2},{:.2}) d={:.2} {:?} chaser={:?}",
                                    side_cls[i],
                                    m(p.pos.x),
                                    m(p.pos.y),
                                    m(p.vel.x),
                                    m(p.vel.y),
                                    d,
                                    p.action,
                                    psfc_sim::ai::elected_chaser(st, if s == 0 { psfc_sim::TeamSide::Home } else { psfc_sim::TeamSide::Away }) == Some(i)
                                ));
                            }
                        }
                    }
                    println!("{line}");
                }
            }
            let loose = matches!(st.phase, MatchPhase::OpenPlay) && st.ball.owner.is_none();
            if loose {
                if start.is_none() {
                    start = Some((st.tick, nearest(&sim), m(st.ball.pos.x), m(st.ball.pos.y)));
                }
            } else if let Some((t0, n0, x, y)) = start.take() {
                let dur = (st.tick - t0) as f64 / 60.0;
                longest = longest.max(dur);
                if dur >= min_s {
                    total_long += dur;
                    lines.push(format!(
                        "  tick {t0}-{} ({dur:.1}s) start ball ({x:.1},{y:.1}){n0}\n    end ball ({:.1},{:.1}) {:?}{}",
                        st.tick,
                        m(st.ball.pos.x),
                        m(st.ball.pos.y),
                        st.phase,
                        nearest(&sim)
                    ));
                }
            }
        }
        println!(
            "seed {seed}: longest loose stretch {longest:.1}s, {:.1}s in stretches >= {min_s}s, passes? final tick {}",
            total_long,
            sim.state().tick
        );
        for l in lines {
            println!("{l}");
        }
    }
}
