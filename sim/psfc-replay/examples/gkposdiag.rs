//! Keeper positioning diagnostic.
//!
//! Stdout: where each keeper stands in open play while the opponent has the ball or it is loose,
//! by how far the ball is from his goal and by his decision state.
//! File named by `SHOTS_OUT` (optional): one CSV row per shot with the keeper's state, depth,
//! distance from the bisector, speed and direction of travel at the strike, how long he had been
//! still, how long the shooter's wind-up gave him, and what became of the shot.
//!
//! Usage: `cargo run --release -p psfc-replay --example gkposdiag -- <5v5|11v11> <level>
//! <seed_from> <seed_to> [minutes]`
#![allow(clippy::float_arithmetic)]

use psfc_sim::{
    CpuDifficulty, FixtureSnapshot, GkScenario, InputFrame, MatchEventType, MatchPhase,
    MatchSimulation, PlayerActionState, PlayerRole, SideController, TeamSide,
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

const EDGES: [f64; 7] = [6.0, 11.0, 16.5, 25.0, 40.0, 60.0, 1e9];
const NAMES: [&str; 7] = ["0-6", "6-11", "11-16.5", "16.5-25", "25-40", "40-60", "60+"];
const GROUPS: [&str; 5] = ["set", "one_v_one", "recover", "race", "other"];

fn bin(d: f64) -> usize {
    EDGES.iter().position(|e| d < *e).unwrap()
}

fn group(sc: GkScenario) -> usize {
    match sc {
        GkScenario::Set | GkScenario::Support => 0,
        GkScenario::OneVOne => 1,
        GkScenario::Recover => 2,
        GkScenario::Collect | GkScenario::Sweep | GkScenario::CrossClaim | GkScenario::HumanRush => 3,
        _ => 4,
    }
}

#[derive(Default, Clone, Copy)]
struct Acc {
    n: u64,
    depth: f64,
    depth_max: f64,
    off: f64,
    speed: f64,
    moving: u64,
}

/// One keeper at one tick.
#[derive(Default, Clone, Copy)]
struct Row {
    depth: f64,
    off_bisector: f64,
    speed: f64,
    /// Speed toward the ball (positive = advancing, negative = retreating).
    radial: f64,
    group: usize,
    still_ticks: u32,
    cue_lead: i64,
    /// Ticks the opposing ball carrier has been winding up a shot (0 when he is not).
    windup: u32,
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let five = a[1] == "5v5";
    let d = lvl(&a[2]);
    let s0: u64 = a[3].parse().unwrap();
    let s1: u64 = a[4].parse().unwrap();
    let minutes: u32 = a.get(5).map_or(10, |x| x.parse().unwrap());
    let mut play = [[Acc::default(); 5]; 7];
    let mut shots: Vec<String> = vec![
        "format,level,seed,tick,shot_dist_m,on_target,state,depth_m,frac_of_dist,off_bisector_m,speed_mps,radial_mps,still_ticks,cue_lead_ticks,windup_ticks,outcome".into(),
    ];
    for seed in s0..=s1 {
        let mut snap = if five {
            FixtureSnapshot::sample_five_a_side(seed)
        } else {
            FixtureSnapshot::sample_eleven_a_side(seed)
        };
        snap.rules.half_duration_ticks = minutes * 60 * 60 / 2;
        snap.rules.home_controller = SideController::Cpu(d);
        snap.rules.away_controller = SideController::Cpu(d);
        let mut sim = MatchSimulation::new(&snap).unwrap();
        let cap = snap.rules.half_duration_ticks * 5 + 6000;
        let mut prev_gk = [(0.0f64, 0.0f64); 2];
        let mut still = [0u32; 2];
        let mut windup = [0u32; 2];
        // The keepers one tick earlier: a shot is read against the tick before the ball left the
        // boot (on the strike tick the keeper is already in his shot state and the ball has moved).
        let mut prev_row = [Row::default(); 2];
        // The last shot per defending side (index into `shots`, tick), waiting for its outcome.
        let mut pending: [Option<(usize, u32)>; 2] = [None, None];
        while !sim.is_finished() && sim.state().tick < cap {
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            let evs = sim.drain_events();
            let st = sim.state();
            let open = matches!(st.phase, MatchPhase::OpenPlay);
            let swapped = st.second_half_swapped();
            let hl = m(st.format.half_length());
            let hw = m(st.format.goal_half_width());
            let (bx, by) = (m(st.ball.pos.x), m(st.ball.pos.y));
            let mut row = [Row::default(); 2];
            for (s, side) in [TeamSide::Home, TeamSide::Away].into_iter().enumerate() {
                let Some(gk) = st.players[s].iter().find(|p| matches!(p.role, PlayerRole::Goalkeeper)) else {
                    continue;
                };
                let goal_x = -(side.attack_sign(swapped) as f64) * hl;
                let (gx, gy) = (m(gk.pos.x), m(gk.pos.y));
                let depth = (gx - goal_x).abs();
                let ball_dist = (bx - goal_x).hypot(by);
                // Foot of the bisector of the angle the ball makes with the two posts.
                let d_neg = (bx - goal_x).hypot(by + hw);
                let d_pos = (bx - goal_x).hypot(by - hw);
                let foot_y = -hw + 2.0 * hw * d_neg / (d_neg + d_pos).max(1e-6);
                let (lx, ly) = (bx - goal_x, by - foot_y);
                let ln = lx.hypot(ly).max(1e-6);
                let off = ((gx - goal_x) * ly - (gy - foot_y) * lx).abs() / ln;
                let (vx, vy) = ((gx - prev_gk[s].0) * 60.0, (gy - prev_gk[s].1) * 60.0);
                let sp = vx.hypot(vy);
                let (tx, ty) = (bx - gx, by - gy);
                let tn = tx.hypot(ty).max(1e-6);
                let radial = (vx * tx + vy * ty) / tn;
                prev_gk[s] = (gx, gy);
                still[s] = if sp > 1.0 { 0 } else { still[s] + 1 };
                let brain = &st.gk_brain[s];
                let g = group(brain.scenario);
                let cue_lead = if brain.strike_cue_tick > 0 { i64::from(st.tick) - i64::from(brain.strike_cue_tick) } else { -1 };
                let winding = st.ball.owner.is_some_and(|(t, i)| {
                    t.index() != s
                        && matches!(st.players[t.index()][i].action, PlayerActionState::Charging { button, .. } if button & (1 << 3) != 0)
                });
                windup[s] = if winding { windup[s] + 1 } else { 0 };
                row[s] = Row { depth, off_bisector: off, speed: sp, radial, group: g, still_ticks: still[s], cue_lead, windup: windup[s] };
                let free_or_theirs = st.ball.owner.is_none_or(|(t, _)| t.index() != s);
                if open && free_or_theirs && sp < 15.0 {
                    let b = &mut play[bin(ball_dist)][g];
                    b.n += 1;
                    b.depth += depth;
                    b.depth_max = b.depth_max.max(depth);
                    b.off += off;
                    b.speed += sp;
                    if sp > 1.0 {
                        b.moving += 1;
                    }
                }
            }
            for e in &evs {
                let att = e.team.index();
                let def = 1 - att;
                match e.event_type {
                    MatchEventType::Shot => {
                        let r = prev_row[def];
                        let goal_x = (e.team.attack_sign(swapped) as f64) * hl;
                        let o = if st.ball.shot_launched_tick == e.tick { st.ball.shot_origin } else { st.ball.pos.xy() };
                        let dist = (m(o.x) - goal_x).hypot(m(o.y));
                        let on = e.detail.contains("(on target)");
                        shots.push(format!(
                            "{},{},{},{},{:.2},{},{},{:.2},{:.3},{:.2},{:.2},{:.2},{},{},{},miss",
                            a[1], a[2], seed, e.tick, dist, on as u8, GROUPS[r.group], r.depth, r.depth / dist.max(0.1), r.off_bisector, r.speed, r.radial, r.still_ticks, r.cue_lead, r.windup
                        ));
                        pending[def] = Some((shots.len() - 1, st.tick));
                    }
                    MatchEventType::Save => {
                        // The save belongs to the keeper's side, so the shot was against `att`.
                        if let Some((k, t)) = pending[att].take() {
                            if st.tick - t < 240 {
                                let n = shots[k].len() - 4;
                                shots[k].replace_range(n.., "save");
                            }
                        }
                    }
                    MatchEventType::Goal => {
                        if let Some((k, t)) = pending[def].take() {
                            if st.tick - t < 240 {
                                let n = shots[k].len() - 4;
                                shots[k].replace_range(n.., "goal");
                            }
                        }
                    }
                    _ => {}
                }
            }
            prev_row = row;
        }
    }
    println!("format,level,ball_dist_m,state,ticks,depth_mean_m,depth_max_m,off_bisector_mean_m,speed_mps,moving_share");
    for (k, row) in play.iter().enumerate() {
        for (g, b) in row.iter().enumerate() {
            if b.n == 0 {
                continue;
            }
            let n = b.n as f64;
            println!(
                "{},{},{},{},{},{:.2},{:.2},{:.2},{:.2},{:.3}",
                a[1], a[2], NAMES[k], GROUPS[g], b.n, b.depth / n, b.depth_max, b.off / n, b.speed / n, b.moving as f64 / n
            );
        }
    }
    if let Ok(path) = std::env::var("SHOTS_OUT") {
        std::fs::write(path, shots.join("\n") + "\n").unwrap();
    }
}
