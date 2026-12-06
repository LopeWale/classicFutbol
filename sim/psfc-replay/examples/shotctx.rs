//! Shot context diagnostic: one CSV row per shot (stdout) with where it was struck, the chance
//! quality the sim's own expected-goals proxy gives it, the pressure on the shooter, and what
//! became of the ball, followed tick by tick: `goal`, `caught`, `parried`, `blocked` (last played
//! by an outfield defender), `wide`, `over` (the bar), `woodwork`, `keeper_touch` (the keeper
//! gathers in open play a ball that earned no save), `teammate`, `corner`, `dead`, or `short` of
//! the goal line. A ball that goes behind for a goal kick is `wide` or `over` by where its last
//! flight met the goal line (the restart itself gives the ball to the keeper in the same tick).
//!
//! `pred_y_m` / `pred_z_m` are where the struck ball's own flight would cross the goal line if
//! nothing touched it (empty when it would stop short).
//!
//! "On target" here is the sim's own credit (`shots_on_target` at the strike), so headers are
//! counted the way the match statistics count them.
//!
//! Usage: `cargo run --release -p psfc-replay --example shotctx -- <5v5|11v11> <level or home:away>
//! <seed_from> <seed_to> [minutes]`
#![allow(clippy::float_arithmetic)]

use psfc_sim::{
    CpuDifficulty, FixtureSnapshot, InputFrame, MatchEventType, MatchPhase, MatchSimulation,
    RestartKind, SideController, TeamSide,
};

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

struct Pending {
    row: usize,
    side: usize,
    tick: u32,
    shooter: usize,
    woodwork: bool,
    /// First sign of what became of the ball, and the tick it was seen. A goal or a save that
    /// follows within the settle window replaces it (a block that deflects in, a keeper touch that
    /// the save event follows, a ball that crosses the line a tick before the score changes).
    prov: Option<(&'static str, u32)>,
    cross: (f64, f64),
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let five = a[1] == "5v5";
    // `<level>` for both sides, or `<home level>:<away level>` for a mixed-level match.
    let (dh, da) = match a[2].split_once(':') {
        Some((h, w)) => (lvl(h), lvl(w)),
        None => (lvl(&a[2]), lvl(&a[2])),
    };
    let s0: u64 = a[3].parse().unwrap();
    let s1: u64 = a[4].parse().unwrap();
    let minutes: u32 = a.get(5).map_or(10, |x| x.parse().unwrap());
    let lps = [psfc_sim::ai::level_profile(dh), psfc_sim::ai::level_profile(da)];
    println!(
        "format,level,seed,side,tick,dist_m,depth_m,y_m,mouth_deg,q,q_mouth,label,foot,flag_on,ctrl,restart,nearest_opp_m,opp_in_cone,speed_mps,gk_depth_m,class,outcome,cross_y_m,cross_z_m,shooting,pred_y_m,pred_z_m"
    );
    for seed in s0..=s1 {
        let mut snap = if five {
            FixtureSnapshot::sample_five_a_side(seed)
        } else {
            FixtureSnapshot::sample_eleven_a_side(seed)
        };
        snap.rules.half_duration_ticks = minutes * 60 * 60 / 2;
        snap.rules.home_controller = SideController::Cpu(dh);
        snap.rules.away_controller = SideController::Cpu(da);
        let mut sim = MatchSimulation::new(&snap).unwrap();
        let cap = snap.rules.half_duration_ticks * 5 + 6000;
        let mut rows: Vec<Vec<String>> = Vec::new();
        let mut pending: Option<Pending> = None;
        let mut prev_score = [0u16; 2];
        let mut prev_sot = [0u32; 2];
        let mut prev_vel = [[0.0f64; 32]; 2];
        // Ticks since the phase last was a restart (0 while in one), per the whole match.
        let mut since_restart = 10_000u32;
        let mut prev_ball = (0.0f64, 0.0f64, 0.0f64);
        let mut prev_vel_ball = (0.0f64, 0.0f64, 0.0f64);
        while !sim.is_finished() && sim.state().tick < cap {
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            let evs = sim.drain_events();
            let st = sim.state();
            let open = matches!(st.phase, MatchPhase::OpenPlay);
            since_restart = if open { since_restart.saturating_add(1) } else { 0 };
            let swapped = st.second_half_swapped();
            let hl = m(st.format.half_length());
            let hw = m(st.format.goal_half_width());
            let gh = m(st.format.goal_height());
            let ball = (m(st.ball.pos.x), m(st.ball.pos.y), m(st.ball.pos.z));
            let sot: [u32; 2] = [0, 1].map(|s| st.player_stats[s].iter().map(|p| u32::from(p.shots_on_target)).sum());

            // Resolve the pending shot.
            let mut finished = false;
            if let Some(p) = pending.as_mut() {
                let side = if p.side == 0 { TeamSide::Home } else { TeamSide::Away };
                let goal_x = (side.attack_sign(swapped) as f64) * hl;
                let mut fin: Option<&'static str> = None;
                for e in &evs {
                    match e.event_type {
                        MatchEventType::Woodwork => p.woodwork = true,
                        MatchEventType::Save if e.team.index() != p.side && fin.is_none() => {
                            fin = Some(if e.detail.contains("catches") { "caught" } else { "parried" });
                        }
                        _ => {}
                    }
                }
                if st.score[p.side] > prev_score[p.side] {
                    fin = Some("goal");
                }
                if fin.is_none() && p.prov.is_none() {
                    let mut prov: Option<&'static str> = None;
                    if !open {
                        // The ball went dead this tick. A restart places the ball and hands it to
                        // its taker in the same tick, so neither the ball's position nor its last
                        // touch says what happened: read the restart, and for a goal kick carry
                        // the ball's last flight on to the goal line.
                        prov = Some(match st.phase {
                            MatchPhase::SetPiece { kind: RestartKind::GoalKick, .. } => {
                                let (x0, vx) = (prev_ball.0 * goal_x.signum(), prev_vel_ball.0 * goal_x.signum());
                                if vx > 0.1 {
                                    let t = ((hl - x0) / vx).max(0.0);
                                    let y = prev_ball.1 + prev_vel_ball.1 * t;
                                    let z = (prev_ball.2 + prev_vel_ball.2 * t).max(0.0);
                                    p.cross = (y, z);
                                    if y.abs() > hw { "wide" } else if z > gh { "over" } else { "in_frame" }
                                } else {
                                    "wide"
                                }
                            }
                            MatchPhase::SetPiece { kind: RestartKind::CornerKick, .. } => "corner",
                            _ => "dead",
                        });
                    } else if let Some((t, i)) = st.ball.last_touch_player {
                        if t.index() != p.side && i != 0 {
                            prov = Some("blocked");
                        } else if t.index() != p.side {
                            prov = Some("keeper_touch");
                        } else if i != p.shooter {
                            prov = Some("teammate");
                        }
                    }
                    if prov.is_none() {
                        // Crossing of the goal line between the previous tick and this one.
                        let (x0, x1) = (prev_ball.0 * goal_x.signum(), ball.0 * goal_x.signum());
                        if x0 < hl && x1 >= hl {
                            let f = ((hl - x0) / (x1 - x0).max(1e-9)).clamp(0.0, 1.0);
                            let y = prev_ball.1 + (ball.1 - prev_ball.1) * f;
                            let z = prev_ball.2 + (ball.2 - prev_ball.2) * f;
                            p.cross = (y, z);
                            prov = Some(if y.abs() > hw { "wide" } else if z > gh { "over" } else { "in_frame" });
                        } else if st.tick - p.tick > 300 || st.ball.owner.is_some() {
                            prov = Some("short");
                        }
                    }
                    p.prov = prov.map(|o| (o, st.tick));
                }
                // A provisional outcome stands once the settle window has passed without a goal or save.
                if fin.is_none() {
                    if let Some((o, t)) = p.prov {
                        if st.tick - t >= 90 {
                            fin = Some(o);
                        }
                    }
                }
                if let Some(o) = fin {
                    let o = if p.woodwork && !matches!(o, "goal" | "caught" | "parried") { "woodwork" } else { o };
                    rows[p.row][21] = o.to_string();
                    if !p.cross.0.is_nan() {
                        rows[p.row][22] = format!("{:.2}", p.cross.0);
                        rows[p.row][23] = format!("{:.2}", p.cross.1);
                    }
                    finished = true;
                }
            }
            if finished {
                pending = None;
            }

            for e in &evs {
                if !matches!(e.event_type, MatchEventType::Shot) {
                    continue;
                }
                let s = e.team.index();
                let side = e.team;
                let sign = side.attack_sign(swapped) as f64;
                let k = e
                    .footballer_id
                    .as_ref()
                    .and_then(|id| st.players[s].iter().position(|p| &p.footballer_id == id))
                    .unwrap_or(1);
                let o = if st.ball.shot_launched_tick == e.tick { st.ball.shot_origin } else { st.players[s][k].pos };
                let (ox, oy) = (m(o.x), m(o.y));
                let depth = hl - ox * sign;
                let dist = depth.hypot(oy);
                let a1 = (oy - hw).atan2(depth);
                let a2 = (oy + hw).atan2(depth);
                let mouth = (a2 - a1).abs().to_degrees();
                let q = psfc_sim::ai::shot_quality_pm(st, side, k, o);
                let qm = psfc_sim::ai::goal_mouth_quality_pm(st, side, o);
                let label = if e.detail.contains("header") {
                    "header".to_string()
                } else {
                    e.detail.split(" (").next().unwrap_or("").split_whitespace().last().unwrap_or("?").to_string()
                };
                let foot = !matches!(label.as_str(), "header" | "heads" | "volleys");
                let flag_on = sot[s] > prev_sot[s];
                let opp = &st.players[1 - s];
                let mut nearest = 99.0f64;
                let mut cone = 0;
                let gx = sign * hl;
                for p in opp.iter().skip(1).filter(|p| !p.sent_off) {
                    let (px, py) = (m(p.pos.x), m(p.pos.y));
                    nearest = nearest.min((px - ox).hypot(py - oy));
                    // Inside the triangle shot origin - post - post.
                    let cr = |ax: f64, ay: f64, bx: f64, by: f64| (bx - ax) * (py - ay) - (by - ay) * (px - ax) >= 0.0;
                    let (c1, c2, c3) = (cr(ox, oy, gx, hw), cr(gx, hw, gx, -hw), cr(gx, -hw, ox, oy));
                    if c1 == c2 && c2 == c3 {
                        cone += 1;
                    }
                }
                let gk_depth = (m(opp[0].pos.x) - gx).abs();
                let ctrl = st.controlled_idx[s] == k;
                let restart = since_restart < 20;
                let class = if !foot {
                    "aerial"
                } else if restart {
                    "restart"
                } else if q >= lps[s].shot_sure_quality_pm {
                    "good"
                } else if q >= lps[s].shot_min_quality_pm {
                    "gate"
                } else if (16.0..=22.0).contains(&dist) && nearest >= 2.5 {
                    "long"
                } else if nearest < 2.5 && dist <= 15.0 {
                    "pressed"
                } else {
                    "below_gate"
                };
                if let Some(p) = pending.take() {
                    rows[p.row][21] = p.prov.map_or("superseded", |(o, _)| o).to_string();
                }
                // Where the struck ball's own flight crosses the goal line if nothing touches it.
                let b = &st.ball;
                let pred = psfc_sim::sim::predict_goal_line_crossing(
                    b.pos,
                    b.vel,
                    b.spin_side,
                    b.spin_top,
                    psfc_sim::Fp::from_milli((gx * 1000.0) as i64),
                );
                rows.push(vec![
                    a[1].clone(),
                    a[2].clone(),
                    seed.to_string(),
                    s.to_string(),
                    e.tick.to_string(),
                    format!("{dist:.2}"),
                    format!("{depth:.2}"),
                    format!("{oy:.2}"),
                    format!("{mouth:.1}"),
                    q.to_string(),
                    qm.to_string(),
                    label,
                    (foot as u8).to_string(),
                    (flag_on as u8).to_string(),
                    (ctrl as u8).to_string(),
                    (restart as u8).to_string(),
                    format!("{nearest:.2}"),
                    cone.to_string(),
                    format!("{:.2}", prev_vel[s][k.min(31)]),
                    format!("{gk_depth:.2}"),
                    class.to_string(),
                    "pending".into(),
                    String::new(),
                    String::new(),
                    st.players[s][k].attributes.shooting.to_string(),
                    pred.map_or(String::new(), |(y, _)| format!("{:.2}", m(y))),
                    pred.map_or(String::new(), |(_, z)| format!("{:.2}", m(z))),
                ]);
                pending = Some(Pending { row: rows.len() - 1, side: s, tick: e.tick, shooter: k, woodwork: false, prov: None, cross: (f64::NAN, f64::NAN) });
            }
            for (side_prev, side_players) in prev_vel.iter_mut().zip(st.players.iter()) {
                for (slot, p) in side_prev.iter_mut().zip(side_players.iter()) {
                    *slot = m(p.vel.len());
                }
            }
            prev_score = st.score;
            prev_sot = sot;
            prev_ball = ball;
            prev_vel_ball = (m(st.ball.vel.x), m(st.ball.vel.y), m(st.ball.vel.z));
        }
        if let Some(p) = pending.take() {
            rows[p.row][21] = p.prov.map_or("unresolved", |(o, _)| o).to_string();
        }
        for r in rows {
            println!("{}", r.join(","));
        }
    }
}
