//! Keeper positioning diagnostic: where each keeper stands in open play by how far the ball is
//! from his goal, and where he stands (and how fast he is moving) at the moment a shot is struck.
//! Usage: `cargo run --release -p psfc-replay --example gkposdiag -- <5v5|11v11> <level>
//! <seed_from> <seed_to> [minutes]`
#![allow(clippy::float_arithmetic)]

use psfc_sim::{
    CpuDifficulty, FixtureSnapshot, InputFrame, MatchEventType, MatchPhase, MatchSimulation,
    PlayerRole, SideController, TeamSide,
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

fn bin(d: f64) -> usize {
    EDGES.iter().position(|e| d < *e).unwrap()
}

#[derive(Default, Clone, Copy)]
struct Acc {
    n: u64,
    depth: f64,
    depth_max: f64,
    off_line: f64,
    speed: f64,
    moving: u64,
    goals: u64,
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let five = a[1] == "5v5";
    let d = lvl(&a[2]);
    let s0: u64 = a[3].parse().unwrap();
    let s1: u64 = a[4].parse().unwrap();
    let minutes: u32 = a.get(5).map_or(10, |x| x.parse().unwrap());
    let mut play = [Acc::default(); 7];
    let mut shot = [Acc::default(); 7];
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
        // The last shot per defending side, waiting to learn whether it became a goal.
        let mut pending: [Option<(usize, u32)>; 2] = [None, None];
        while !sim.is_finished() && sim.state().tick < cap {
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            let evs = sim.drain_events();
            let st = sim.state();
            let open = matches!(st.phase, MatchPhase::OpenPlay);
            let swapped = st.second_half_swapped();
            let hl = m(st.format.half_length());
            let bx = m(st.ball.pos.x);
            let by = m(st.ball.pos.y);
            let mut row = [(0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64); 2];
            for (s, side) in [TeamSide::Home, TeamSide::Away].into_iter().enumerate() {
                let Some(gk) = st.players[s].iter().find(|p| matches!(p.role, PlayerRole::Goalkeeper)) else {
                    continue;
                };
                let goal_x = -(side.attack_sign(swapped) as f64) * hl;
                let (gx, gy) = (m(gk.pos.x), m(gk.pos.y));
                let depth = (gx - goal_x).abs();
                let ball_depth = (bx - goal_x).abs();
                let ball_dist = ball_depth.hypot(by);
                // Where the line from the ball to the goal centre passes at the keeper's depth.
                let y_line = if ball_depth > 0.1 { by * (depth / ball_depth).min(1.0) } else { by };
                let sp = (gx - prev_gk[s].0).hypot(gy - prev_gk[s].1) * 60.0;
                prev_gk[s] = (gx, gy);
                row[s] = (ball_dist, depth, (gy - y_line).abs(), sp, 0.0);
                let free_or_theirs = st.ball.owner.is_none_or(|(t, _)| t.index() != s);
                if open && free_or_theirs && sp < 15.0 {
                    let b = &mut play[bin(ball_dist)];
                    b.n += 1;
                    b.depth += depth;
                    b.depth_max = b.depth_max.max(depth);
                    b.off_line += (gy - y_line).abs();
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
                        let (bd, depth, off, sp, _) = row[def];
                        let k = bin(bd);
                        let b = &mut shot[k];
                        b.n += 1;
                        b.depth += depth;
                        b.depth_max = b.depth_max.max(depth);
                        b.off_line += off;
                        b.speed += sp;
                        if sp > 1.0 {
                            b.moving += 1;
                        }
                        pending[def] = Some((k, st.tick));
                    }
                    MatchEventType::Goal => {
                        if let Some((k, t)) = pending[def].take() {
                            if st.tick - t < 240 {
                                shot[k].goals += 1;
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    println!("table,format,level,ball_dist_m,n,keeper_depth_mean_m,keeper_depth_max_m,off_ball_line_mean_m,keeper_speed_mps,moving_share,goal_share");
    for (name, t) in [("open_play", &play), ("at_shot", &shot)] {
        for (k, b) in t.iter().enumerate() {
            if b.n == 0 {
                continue;
            }
            let n = b.n as f64;
            println!(
                "{},{},{},{},{},{:.2},{:.2},{:.2},{:.2},{:.3},{:.3}",
                name,
                a[1],
                a[2],
                NAMES[k],
                b.n,
                b.depth / n,
                b.depth_max,
                b.off_line / n,
                b.speed / n,
                b.moving as f64 / n,
                b.goals as f64 / n
            );
        }
    }
}
