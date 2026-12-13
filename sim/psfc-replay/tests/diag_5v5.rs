//! 5v5 CPU v CPU diagnostic (ignored by default): off-ball speed and sprinting by ball state and
//! role, time on the ball, where and how shots are taken, how many defenders are goal-side of the
//! ball, and where forwards are while their team defends.
//! Run: `cargo test -p psfc-replay --release --test diag_5v5 -- --ignored --nocapture`
//! (`LEVEL=legendary|world_class|amateur`, default professional).
use psfc_sim::{
    CpuDifficulty, FixtureSnapshot, InputFrame, MatchPhase, MatchSimulation, SideController, TeamSide,
};

/// Per-player plan snapshot: (phase, slot, run role, mark, movement class).
type Meta = (u8, u8, u8, u8, u8);

#[derive(Default, Clone)]
struct Acc {
    n: u64,
    speed: f64,
    sprint: u64,
    class: [u64; 4],
    dist: f64,
    tspeed: f64,
    tjump: u64,
    j_owner: u64,
    j_phase: u64,
    j_slot: u64,
    j_run: u64,
    j_mark: u64,
    j_class: u64,
    j_none: u64,
    j_size: f64,
    over7: u64,
    under2: u64,
    by_role: [(u64, f64, u64); 7],
}

#[test]
#[ignore]
fn diag_offball_5v5() {
    let level = match std::env::var("LEVEL").as_deref() {
        Ok("legendary") => CpuDifficulty::Legendary,
        Ok("world_class") => CpuDifficulty::WorldClass,
        Ok("amateur") => CpuDifficulty::Amateur,
        _ => CpuDifficulty::Professional,
    };
    let mut acc = vec![Acc::default(); 3]; // 0 own side has ball, 1 opponent has ball, 2 loose
    let mut holds: Vec<u32> = Vec::new();
    let mut fw = [(0u64, 0f64, 0f64, 0f64, 0f64); 7];
    let mut gs_hist = [0u64; 5];
    // Settled forwards (same sample as tests/team_shape.rs): [outlet/other][ball own/opp half][ahead/behind ball] -> (n, dist to anchor, anchor-ball, sprint, speed)
    let mut sf = [[[(0u64, 0f64, 0f64, 0u64, 0f64); 2]; 2]; 2];
    let mut gs_role = [(0u64, 0u64); 7];
    let mut sh_gs = [0u32; 5];
    let mut sh_blk = [0u32; 3];
    let mut sh_dist = [0u32; 5];
    let mut sh_opp = [0u32; 4];
    let mut sh_chain = [0u32; 4];
    let mut sh_pass = [0u32; 4];
    let mut sh_hold = [0u32; 4];
    let mut chains: Vec<(u32, u32)> = Vec::new();
    let mut chain: Option<(TeamSide, u32, u32, usize)> = None;
    let mut early = [0u32; 3];
    let mut early_ticks = [0u32; 6];
    let mut ends: std::collections::BTreeMap<String, (u32, u32)> = std::collections::BTreeMap::new();
    let mut open_ticks = 0u64;
    for seed in 1..=4u64 {
        let mut snap = FixtureSnapshot::sample_five_a_side(seed);
        snap.rules.half_duration_ticks = 2 * 60 * 60;
        snap.rules.home_controller = SideController::Cpu(level);
        snap.rules.away_controller = SideController::Cpu(level);
        let mut sim = MatchSimulation::new(&snap).unwrap();
        let mut prev_t: [Vec<(f64, f64)>; 2] = [vec![(0.0, 0.0); 5], vec![(0.0, 0.0); 5]];
        let mut prev_owner = None;
        let mut prev_meta: [Vec<Meta>; 2] = [vec![(0, 0, 0, 0, 0); 5], vec![(0, 0, 0, 0, 0); 5]];
        let mut hold_run = 0u32;
        let mut streak_side: Option<TeamSide> = None;
        let mut streak = 0u32;
        let mut hold_owner = None;
        while !sim.is_finished() && sim.state().tick < 40_000 {
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            let evs = sim.drain_events();
            let ev_names: Vec<String> = evs.iter().map(|e| format!("{:?}", e.event_type)).collect();
            let st = sim.state();
            if !matches!(st.phase, MatchPhase::OpenPlay) {
                continue;
            }
            open_ticks += 1;
            let owner = st.ball.owner;
            match owner {
                Some((os, _)) if Some(os) == streak_side => streak += 1,
                Some((os, _)) => {
                    streak_side = Some(os);
                    streak = 0;
                }
                None => {}
            }
            if !matches!(st.phase, psfc_sim::MatchPhase::OpenPlay) {
                streak_side = None;
                streak = 0;
            }
            if owner != hold_owner {
                if let Some((hs, hi)) = hold_owner {
                    if hold_run > 0 {
                        holds.push(hold_run);
                        let key = format!(
                            "{}{} -> {}",
                            if hi == 0 { "GK " } else { "" },
                            if ev_names.is_empty() { "no event".to_string() } else { ev_names.join("+") },
                            match owner {
                                None => "loose",
                                Some((os, _)) if os == hs => "teammate",
                                Some(_) => "opponent",
                            }
                        );
                        if hold_run < 30 && hi != 0 && ev_names.iter().any(|n| n == "Pass") {
                            let me = &st.players[hs.index()][hi];
                            let d = st.players[hs.opponent().index()]
                                .iter()
                                .map(|o| {
                                    ((o.pos.x - me.pos.x).to_milli() as f64 / 1000.0)
                                        .hypot((o.pos.y - me.pos.y).to_milli() as f64 / 1000.0)
                                })
                                .fold(99.0, f64::min);
                            let b = if d < 1.95 { 0 } else if d < 3.3 { 1 } else { 2 };
                            early[b] += 1;
                            early_ticks[(hold_run as usize / 5).min(5)] += 1;
                        }
                        if hi != 0 && ev_names.iter().any(|n| n == "Shot") {
                            let me = &st.players[hs.index()][hi];
                            let gx = hs.attack_sign(st.second_half_swapped()) as f64 * st.format.half_length().to_milli() as f64 / 1000.0;
                            let (mx, my) = (me.pos.x.to_milli() as f64 / 1000.0, me.pos.y.to_milli() as f64 / 1000.0);
                            let dg = (gx - mx).hypot(my);
                            let d = st.players[hs.opponent().index()]
                                .iter()
                                .skip(1)
                                .map(|o| (o.pos.x.to_milli() as f64 / 1000.0 - mx).hypot(o.pos.y.to_milli() as f64 / 1000.0 - my))
                                .fold(99.0, f64::min);
                            let (mut gs, mut blk) = (0usize, 0usize);
                            for o in st.players[hs.opponent().index()].iter().skip(1).filter(|o| !o.sent_off) {
                                let (ox, oy) = (o.pos.x.to_milli() as f64 / 1000.0, o.pos.y.to_milli() as f64 / 1000.0);
                                if (gx - ox).abs() < (gx - mx).abs() {
                                    gs += 1;
                                    let (dx, dy) = (gx - mx, -my);
                                    let t = (((ox - mx) * dx + (oy - my) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
                                    if (ox - (mx + t * dx)).hypot(oy - (my + t * dy)) < 1.5 {
                                        blk += 1;
                                    }
                                }
                            }
                            sh_gs[gs.min(4)] += 1;
                            sh_blk[blk.min(2)] += 1;
                            sh_dist[if dg < 8.0 { 0 } else if dg < 12.0 { 1 } else if dg < 16.0 { 2 } else if dg < 22.0 { 3 } else { 4 }] += 1;
                            sh_opp[if d < 1.5 { 0 } else if d < 2.5 { 1 } else if d < 4.0 { 2 } else { 3 }] += 1;
                            sh_hold[if hold_run < 30 { 0 } else if hold_run < 60 { 1 } else if hold_run < 120 { 2 } else { 3 }] += 1;
                            if let Some((_, t0, np, _)) = chain {
                                let dur = (st.tick - t0) as f64 / 60.0;
                                sh_chain[if dur < 3.0 { 0 } else if dur < 6.0 { 1 } else if dur < 10.0 { 2 } else { 3 }] += 1;
                                sh_pass[(np as usize).min(3)] += 1;
                            }
                        }
                        let e = ends.entry(key).or_insert((0u32, 0u32));
                        e.0 += 1;
                        e.1 += u32::from(hold_run < 30);
                    }
                }
                if let Some((os, oi)) = owner {
                    chain = match chain {
                        Some((cs, t0, np, last)) if cs == os => Some((cs, t0, np + u32::from(last != oi), oi)),
                        other => {
                            if let Some((_, t0, np, _)) = other {
                                chains.push((st.tick - t0, np));
                            }
                            Some((os, st.tick, 0, oi))
                        }
                    };
                }
                hold_owner = owner;
                hold_run = 0;
            }
            hold_run += 1;
            let mems = st.ai_memory.borrow();
            let owner_now = owner;
            for side in [TeamSide::Home, TeamSide::Away] {
                let s = side.index();
                let m = &mems[s];
                let k = match owner {
                    Some((os, _)) if os == side => 0,
                    Some(_) => 1,
                    None => 2,
                };
                let sgn = side.attack_sign(st.second_half_swapped());
                let ball_prog = st.ball.pos.x.to_milli() * sgn;
                if k == 1 && streak >= 180 {
                    let (os, oi) = owner.unwrap();
                    let carrier = st.players[os.index()][oi].pos;
                    let ctrl = st.controlled_idx[s];
                    let nearest = st.players[s].iter().enumerate().skip(1).filter(|&(i, p)| !p.sent_off && i != ctrl)
                        .min_by_key(|&(_, p)| p.pos.dist(carrier).to_milli()).map(|(i, _)| i);
                    for (i, p) in st.players[s].iter().enumerate().skip(1) {
                        if p.sent_off || i == ctrl || nearest == Some(i) || p.role != psfc_sim::PlayerRole::Forward {
                            continue;
                        }
                        let a = psfc_sim::ai::defensive_shape_anchor(st, side, i);
                        let e = &mut sf[usize::from(m.rest_offence != i as u8)][usize::from(ball_prog >= 0)][usize::from(p.pos.x.to_milli() * sgn < ball_prog)];
                        e.0 += 1;
                        e.1 += p.pos.dist(a).to_milli() as f64 / 1000.0;
                        e.2 += (a.x.to_milli() * sgn - ball_prog) as f64 / 1000.0;
                        e.3 += u64::from(m.flags.get(i).is_some_and(|f| f & 1 != 0));
                        e.4 += (p.vel.x.to_milli() as f64 / 1000.0).hypot(p.vel.y.to_milli() as f64 / 1000.0);
                    }
                }
                if k == 1 && ball_prog < 0 {
                    let mut gs = 0usize;
                    for (i, p) in st.players[s].iter().enumerate().skip(1) {
                        let behind = p.pos.x.to_milli() * sgn < ball_prog;
                        gs += usize::from(behind);
                        let iu = i as u8;
                        let r = if st.controlled_idx[s] == i {
                            0
                        } else if m.rest_offence == iu {
                            1
                        } else if m.presser == iu {
                            2
                        } else if m.second_presser == iu || m.third_presser == iu {
                            3
                        } else if m.cover == iu {
                            4
                        } else if m.mark_of.get(i).is_some_and(|&x| x != 255) {
                            5
                        } else {
                            6
                        };
                        gs_role[r].0 += 1;
                        gs_role[r].1 += u64::from(behind);
                        if p.role == psfc_sim::PlayerRole::Forward {
                            let a = psfc_sim::ai::defensive_shape_anchor(st, side, i);
                            let t = m.target[i];
                            let e = &mut fw[r];
                            e.0 += 1;
                            e.1 += (a.x.to_milli() * sgn - ball_prog) as f64 / 1000.0;
                            e.2 += (t.x.to_milli() * sgn - ball_prog) as f64 / 1000.0;
                            e.3 += (p.pos.x.to_milli() * sgn - ball_prog) as f64 / 1000.0;
                            e.4 += (p.vel.x.to_milli() as f64 / 1000.0).hypot(p.vel.y.to_milli() as f64 / 1000.0);
                        }
                    }
                    gs_hist[gs.min(4)] += 1;
                }
                for (i, p) in st.players[s].iter().enumerate().skip(1) {
                    if owner == Some((side, i)) || p.sent_off {
                        continue;
                    }
                    let a = &mut acc[k];
                    let v = (p.vel.x.to_milli() as f64 / 1000.0).hypot(p.vel.y.to_milli() as f64 / 1000.0);
                    a.n += 1;
                    a.speed += v;
                    a.over7 += u64::from(v > 7.0);
                    a.under2 += u64::from(v < 2.0);
                    let iu = i as u8;
                    let r = if st.controlled_idx[s] == i {
                        0
                    } else if m.chaser == iu && owner.is_none() {
                        1
                    } else if m.presser == iu {
                        2
                    } else if m.second_presser == iu || m.third_presser == iu {
                        3
                    } else if m.cover == iu {
                        4
                    } else if m.mark_of.get(i).is_some_and(|&x| x != 255) {
                        5
                    } else {
                        6
                    };
                    a.by_role[r].0 += 1;
                    a.by_role[r].1 += v;
                    a.by_role[r].2 += u64::from(v > 7.0);
                    if i < m.flags.len() && m.target_tick[i] == st.tick {
                        a.sprint += u64::from(m.flags[i] & 1 != 0);
                        let c = m.move_class.get(i).copied().unwrap_or(3).min(3) as usize;
                        a.class[c] += 1;
                        let t = (m.target[i].x.to_milli() as f64 / 1000.0, m.target[i].y.to_milli() as f64 / 1000.0);
                        let pp = (p.pos.x.to_milli() as f64 / 1000.0, p.pos.y.to_milli() as f64 / 1000.0);
                        a.dist += (t.0 - pp.0).hypot(t.1 - pp.1);
                        let d = (t.0 - prev_t[s][i].0).hypot(t.1 - prev_t[s][i].1);
                        a.tspeed += d * 60.0;
                        a.tjump += u64::from(d > 1.0);
                        let meta = (
                            m.phase,
                            m.slot_of.get(i).copied().unwrap_or(0),
                            m.run_role.get(i).copied().unwrap_or(0),
                            m.mark_of.get(i).copied().unwrap_or(0),
                            c as u8,
                        );
                        if d > 1.0 {
                            let pm = prev_meta[s][i];
                            a.j_size += d;
                            if owner != prev_owner {
                                a.j_owner += 1;
                            } else if meta.0 != pm.0 {
                                a.j_phase += 1;
                            } else if meta.1 != pm.1 {
                                a.j_slot += 1;
                            } else if meta.2 != pm.2 {
                                a.j_run += 1;
                            } else if meta.3 != pm.3 {
                                a.j_mark += 1;
                            } else if meta.4 != pm.4 {
                                a.j_class += 1;
                            } else {
                                a.j_none += 1;
                            }
                        }
                        prev_meta[s][i] = meta;
                        prev_t[s][i] = t;
                    }
                }
            }
            drop(mems);
            prev_owner = owner_now;
        }
    }
    let names = ["own side has ball", "opponent has ball", "ball loose/in flight"];
    println!("open-play minutes {:.1}", open_ticks as f64 / 3600.0);
    for (k, a) in acc.iter().enumerate() {
        let n = a.n.max(1) as f64;
        println!(
            "{:22} share {:4.1}%  mean speed {:.2} m/s  >7 m/s {:4.1}%  <2 m/s {:4.1}%  sprint flag {:4.1}%  class0/1/2/3 {:.0}/{:.0}/{:.0}/{:.0}%  dist to target {:.1} m  target moves {:.1} m/s  target jumps>1m per player-min {:.1}",
            names[k],
            100.0 * n / acc.iter().map(|x| x.n).sum::<u64>() as f64,
            a.speed / n,
            100.0 * a.over7 as f64 / n,
            100.0 * a.under2 as f64 / n,
            100.0 * a.sprint as f64 / n,
            100.0 * a.class[0] as f64 / n,
            100.0 * a.class[1] as f64 / n,
            100.0 * a.class[2] as f64 / n,
            100.0 * a.class[3] as f64 / n,
            a.dist / n,
            a.tspeed / n,
            a.tjump as f64 / (n / 3600.0),
        );
        let j = a.tjump.max(1) as f64;
        println!(
            "    jumps: mean size {:.1} m; on owner change {:.0}%, team phase change {:.0}%, slot change {:.0}%, run role change {:.0}%, mark change {:.0}%, class change {:.0}%, none of these {:.0}%",
            a.j_size / j,
            100.0 * a.j_owner as f64 / j,
            100.0 * a.j_phase as f64 / j,
            100.0 * a.j_slot as f64 / j,
            100.0 * a.j_run as f64 / j,
            100.0 * a.j_mark as f64 / j,
            100.0 * a.j_class as f64 / j,
            100.0 * a.j_none as f64 / j
        );
    }
    for (k, a) in acc.iter().enumerate() {
        let names = ["controlled", "chaser", "presser", "closer", "cover", "marker", "other"];
        let parts: Vec<String> = (0..7)
            .filter(|&r| a.by_role[r].0 > 0)
            .map(|r| {
                let (n, sp, o7) = a.by_role[r];
                format!("{} {:.0}% {:.1}m/s >7:{:.0}%", names[r], 100.0 * n as f64 / a.n as f64, sp / n as f64, 100.0 * o7 as f64 / n as f64)
            })
            .collect();
        println!("    ROLES state{}: {}", k, parts.join(" | "));
    }
    let mut ev: Vec<_> = ends.into_iter().collect();
    ev.sort_by_key(|(_, v)| std::cmp::Reverse(v.0));
    for (k, (n, short)) in ev.iter().take(12) {
        println!("    spell ends [{}]: {} ({} under 0.5 s)", k, n, short);
    }
    println!("    early passes (<0.5 s) by nearest opponent: <1.95 m {}, 1.95-3.3 m {}, >3.3 m {}; by ticks on ball 0-4/5-9/10-14/15-19/20-24/25-29: {:?}", early[0], early[1], early[2], early_ticks);
    println!("    SHOTS by distance <8/8-12/12-16/16-22/>22 m: {:?}; nearest opp <1.5/1.5-2.5/2.5-4/>4 m: {:?}; shooter hold <0.5/0.5-1/1-2/>2 s: {:?}", sh_dist, sh_opp, sh_hold);
    let gt: u64 = gs_hist.iter().sum::<u64>().max(1);
    println!(
        "    DEFENDING OWN HALF (opponent on the ball): outfielders goal-side of the ball 0/1/2/3/4: {:?} % of ticks; by role (share, goal-side %) controlled/outlet/presser/closer/cover/marker/other: {:?}",
        gs_hist.iter().map(|&v| 100 * v / gt).collect::<Vec<_>>(),
        gs_role.iter().map(|&(n, b)| (100 * n / (gt * 4), 100 * b / n.max(1))).collect::<Vec<_>>()
    );
    println!(
        "    FORWARDS defending own half, by role (n, anchor-ball, target-ball, pos-ball m along pitch, speed): {:?}",
        fw.iter().map(|&(n, a, t, p, v)| { let d = n.max(1) as f64; (n, (a / d).round(), (t / d).round(), (p / d).round(), (v / d * 10.0).round() / 10.0) }).collect::<Vec<_>>()
    );
    for (ri, rn) in ["outlet", "other"].iter().enumerate() {
        for (hi, hn) in ["ball own half", "ball opp half"].iter().enumerate() {
            for (ai, an) in ["ahead of ball", "goal-side"].iter().enumerate() {
                let (n, d, ab, sp, v) = sf[ri][hi][ai];
                let nn = n.max(1) as f64;
                println!("    SETTLED FWD {rn:6} {hn} {an:13}: n {n:5}  dist to anchor {:.1} m  anchor-ball {:+.1} m  sprint {:.0}%  speed {:.1} m/s", d / nn, ab / nn, 100.0 * sp as f64 / nn, v / nn);
            }
        }
    }
    println!("    SHOTS by defenders goal-side of the shooter 0/1/2/3/4: {:?}; defenders within 1.5 m of the line to goal 0/1/2+: {:?}", sh_gs, sh_blk);
    println!("    SHOTS by team-possession age <3/3-6/6-10/>10 s: {:?}; passes before 0/1/2/3+: {:?}", sh_chain, sh_pass);
    chains.sort_unstable();
    let cq = |f: f64| chains[((chains.len() as f64 * f) as usize).min(chains.len() - 1)];
    println!(
        "    TEAM POSSESSIONS {} ({:.1}/min): duration p25 {:.1}s p50 {:.1}s p75 {:.1}s; mean passes {:.2}",
        chains.len(),
        chains.len() as f64 / (open_ticks as f64 / 3600.0),
        cq(0.25).0 as f64 / 60.0,
        cq(0.5).0 as f64 / 60.0,
        cq(0.75).0 as f64 / 60.0,
        chains.iter().map(|c| c.1 as f64).sum::<f64>() / chains.len() as f64
    );
    holds.sort_unstable();
    let q = |f: f64| holds[((holds.len() as f64 * f) as usize).min(holds.len() - 1)] as f64 / 60.0;
    println!(
        "possession spells {} ({:.1} per open-play min): hold p25 {:.2}s p50 {:.2}s p75 {:.2}s p90 {:.2}s; under 0.5 s {:.0}%",
        holds.len(),
        holds.len() as f64 / (open_ticks as f64 / 3600.0),
        q(0.25),
        q(0.5),
        q(0.75),
        q(0.9),
        100.0 * holds.iter().filter(|&&h| h < 30).count() as f64 / holds.len() as f64
    );
}
