//! Pass diagnostic: one CSV row per open-play pass in CPU-v-CPU matches, with how it was played
//! and how it ended, to find what makes passes fail.
//! Usage: `cargo run --release -p psfc-replay --example passdiag -- <5v5|11v11> <level> <seed_from>
//! <seed_to> [minutes] [away_level]`
//!
//! Columns: kind (1 ground, 2 through, 3 lofted), len_m (passer to target point), speed_ms (ball
//! speed after the kick), fwd_m (gain toward the opponent goal), passer_press_m / recv_press_m
//! (nearest opponent to the passer / to the target point at launch), recv_to_target_m (intended
//! receiver to target point at launch), lane_opp_m (closest opponent to the pass line at launch,
//! from 1 m after the passer to 1 m before the target), outcome (completed / intercepted /
//! miscontrol / out / other), flight_s, land_err_m (ball to target point at the outcome), by_intended
//! (the intended receiver took it), kept_2s (the receiving side still had the ball 2 s later),
//! recv_speed_ms (receiver speed at the outcome), recv_along_ms (the taker's velocity along the
//! ball's direction of travel the tick before the touch: positive = moving with the ball, taking it
//! in stride; negative = running back toward the passer), recv_back_m (how far the taker moved back
//! toward the passer, against the pass direction, between the launch and the touch).
#![allow(clippy::float_arithmetic)]

use psfc_sim::{CpuDifficulty, FixtureSnapshot, InputFrame, MatchEventType, MatchPhase, MatchSimulation, SideController};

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

struct Open {
    side: usize,
    passer: usize,
    recv: usize,
    tick: u32,
    target: (f64, f64),
    dir: (f64, f64),
    launch_pos: Vec<(f64, f64)>,
    row: Vec<String>,
}

struct Pending {
    side: usize,
    tick: u32,
    row: Vec<String>,
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let five = a[1] == "5v5";
    let d = lvl(&a[2]);
    let s0: u64 = a[3].parse().unwrap();
    let s1: u64 = a[4].parse().unwrap();
    let minutes: u32 = a.get(5).map_or(10, |m| m.parse().unwrap());
    let d_away = a.get(6).map_or(d, |s| lvl(s));
    println!("seed,side,tick,kind,len_m,speed_ms,fwd_m,passer_press_m,recv_press_m,recv_to_target_m,lane_opp_m,outcome,flight_s,land_err_m,by_intended,kept_2s,recv_speed_ms,arr_ball_ms,arr_rel_ms,arr_z_m,passer_idx,passer_depth_m,launch_z_m,recv_along_ms,recv_back_m");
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
        let mut open: Option<Open> = None;
        let mut pending: Vec<Pending> = Vec::new();
        let mut prev_open = false;
        let mut prev_state: Option<psfc_sim::MatchState> = None;
        while !sim.is_finished() && sim.state().tick < cap {
            let before = open.is_some().then(|| sim.state().clone());
            if before.is_some() {
                prev_state = before;
            }
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            let ev = sim.drain_events();
            let st = sim.state();
            let now_open = matches!(st.phase, MatchPhase::OpenPlay);
            let was_open = std::mem::replace(&mut prev_open, now_open);
            // Retention 2 s after a completed pass.
            pending.retain_mut(|p| {
                if st.tick >= p.tick + 120 || !now_open {
                    let kept = now_open && st.ball.owner.is_some_and(|(s, _)| s.index() == p.side)
                        || st.ball.last_touch_team.is_some_and(|s| s.index() == p.side) && st.ball.owner.is_none() && now_open;
                    p.row[15] = u8::from(kept).to_string();
                    println!("{}", p.row.join(","));
                    false
                } else {
                    true
                }
            });
            // Resolve the open pass.
            if let Some(o) = open.as_ref() {
                let mut outcome: Option<(&str, Option<(usize, usize)>)> = None;
                if !now_open {
                    outcome = Some(("out", None));
                } else if let Some((os, oi)) = st.ball.owner {
                    let s = os.index();
                    outcome = Some((if s == o.side { "completed" } else { "intercepted" }, Some((s, oi))));
                } else {
                    for e in &ev {
                        if matches!(e.event_type, MatchEventType::Pass | MatchEventType::Shot) && st.tick > o.tick {
                            let s = e.team.index();
                            let who = st.players[s].iter().position(|p| Some(&p.footballer_id) == e.footballer_id.as_ref());
                            if who != Some(o.passer) || s != o.side {
                                outcome = Some((if s == o.side { "completed" } else { "intercepted" }, who.map(|i| (s, i))));
                            }
                        }
                    }
                    // A touch by the receiving side without control, then the pass is gone from
                    // flight: a miscontrol (the ball pops off the receiver).
                    if outcome.is_none() && st.ball.pass_in_flight.is_none() {
                        if let Some((ts, ti)) = st.ball.last_touch_player {
                            if ts.index() == o.side && ti != o.passer {
                                outcome = Some(("miscontrol", Some((ts.index(), ti))));
                            } else if ts.index() != o.side {
                                outcome = Some(("intercepted", Some((ts.index(), ti))));
                            }
                        }
                    }
                    if outcome.is_none() && st.tick > o.tick + 360 {
                        outcome = Some(("other", None));
                    }
                }
                if let Some((kind, who)) = outcome {
                    let o = open.take().unwrap();
                    let mut row = o.row;
                    let b = st.ball.pos;
                    let land = (m(b.x) - o.target.0).hypot(m(b.y) - o.target.1);
                    row[11] = kind.to_string();
                    row[12] = format!("{:.2}", f64::from(st.tick - o.tick) / 60.0);
                    row[13] = format!("{land:.2}");
                    row[14] = u8::from(who == Some((o.side, o.recv))).to_string();
                    if let Some((s, i)) = who {
                        let p = &st.players[s][i];
                        row[16] = format!("{:.1}", m(p.vel.x).hypot(m(p.vel.y)));
                        if let Some(ps) = prev_state.as_ref() {
                            let bv = ps.ball.vel;
                            let pv = ps.players[s][i].vel;
                            row[17] = format!("{:.1}", m(bv.x).hypot(m(bv.y)));
                            row[18] = format!("{:.1}", (m(bv.x) - m(pv.x)).hypot(m(bv.y) - m(pv.y)));
                            row[19] = format!("{:.2}", m(ps.ball.pos.z));
                            let bl = m(bv.x).hypot(m(bv.y));
                            if bl > 0.5 {
                                row[23] = format!("{:.2}", (m(pv.x) * m(bv.x) + m(pv.y) * m(bv.y)) / bl);
                            }
                        }
                        if s == o.side {
                            let (lx, ly) = o.launch_pos[i];
                            let back = -((m(p.pos.x) - lx) * o.dir.0 + (m(p.pos.y) - ly) * o.dir.1);
                            row[24] = format!("{back:.2}");
                        }
                    }
                    if kind == "completed" {
                        pending.push(Pending { side: o.side, tick: st.tick, row });
                    } else {
                        row[15] = "0".into();
                        println!("{}", row.join(","));
                    }
                }
            }
            // A new open-play pass launched this tick.
            if now_open && was_open && open.is_none() {
                if let Some(pf) = st.ball.pass_in_flight.as_ref() {
                    if pf.launched_tick == st.tick || pf.launched_tick + 1 == st.tick {
                        let s = pf.team.index();
                        let passer = &st.players[s][pf.passer_idx];
                        let recv = &st.players[s][pf.intended_receiver_idx];
                        let opp = &st.players[1 - s];
                        let tgt = (m(pf.target_pos.x), m(pf.target_pos.y));
                        let pp = (m(passer.pos.x), m(passer.pos.y));
                        let near = |x: f64, y: f64| opp.iter().filter(|o| !o.sent_off).map(|o| (m(o.pos.x) - x).hypot(m(o.pos.y) - y)).fold(f64::MAX, f64::min);
                        let len = (tgt.0 - pp.0).hypot(tgt.1 - pp.1);
                        let (dx, dy) = ((tgt.0 - pp.0) / len.max(0.01), (tgt.1 - pp.1) / len.max(0.01));
                        let mut lane = f64::MAX;
                        for o in opp.iter().skip(1).filter(|o| !o.sent_off) {
                            let (rx, ry) = (m(o.pos.x) - pp.0, m(o.pos.y) - pp.1);
                            let proj = rx * dx + ry * dy;
                            if proj > 1.0 && proj < len - 1.0 {
                                lane = lane.min((rx - proj * dx).hypot(ry - proj * dy));
                            }
                        }
                        let sign = pf.team.attack_sign(st.second_half_swapped()) as f64;
                        let row = vec![
                            seed.to_string(),
                            s.to_string(),
                            st.tick.to_string(),
                            passer.recent_kick_kind.to_string(),
                            format!("{len:.2}"),
                            format!("{:.1}", m(st.ball.vel.x).hypot(m(st.ball.vel.y))),
                            format!("{:.2}", (tgt.0 - pp.0) * sign),
                            format!("{:.2}", near(pp.0, pp.1)),
                            format!("{:.2}", near(tgt.0, tgt.1)),
                            format!("{:.2}", (m(recv.pos.x) - tgt.0).hypot(m(recv.pos.y) - tgt.1)),
                            if lane == f64::MAX { "99".into() } else { format!("{lane:.2}") },
                            String::new(),
                            String::new(),
                            String::new(),
                            String::new(),
                            String::new(),
                            String::new(),
                            String::new(),
                            String::new(),
                            String::new(),
                            pf.passer_idx.to_string(),
                            format!("{:.1}", pp.0 * sign + m(st.format.half_length())),
                            format!("{:.2}", m(st.ball.pos.z)),
                            String::new(),
                            String::new(),
                        ];
                        let launch_pos = st.players[s].iter().map(|p| (m(p.pos.x), m(p.pos.y))).collect();
                        open = Some(Open { side: s, passer: pf.passer_idx, recv: pf.intended_receiver_idx, tick: st.tick, target: tgt, dir: (dx, dy), launch_pos, row });
                    }
                }
            }
        }
    }
}
