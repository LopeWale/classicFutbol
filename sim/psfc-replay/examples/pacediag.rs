//! Pace diagnostic: how fast a CPU-v-CPU match plays, as one CSV row per format and level.
//! Speeds come from position deltas between ticks, so the tool does not depend on how the sim
//! stores velocity. Usage: `cargo run --release -p psfc-replay --example pacediag --
//! <5v5|11v11> <level> <seed_from> <seed_to> [minutes]`
#![allow(clippy::float_arithmetic)]

use psfc_sim::{
    CpuDifficulty, FixtureSnapshot, InputFrame, MatchEventType, MatchPhase, MatchSimulation,
    PlayerRole, SideController,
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

/// Player positions and the ball position at the previous tick.
type Prev = (Vec<(f64, f64)>, (f64, f64));

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let five = a[1] == "5v5";
    let d = lvl(&a[2]);
    let s0: u64 = a[3].parse().unwrap();
    let s1: u64 = a[4].parse().unwrap();
    let minutes: u32 = a.get(5).map_or(10, |x| x.parse().unwrap());

    let (mut ticks, mut clock, mut open) = (0u64, 0u64, 0u64);
    let (mut of_n, mut of_sum, mut of_sprint, mut of_still) = (0u64, 0.0f64, 0u64, 0u64);
    let (mut car_n, mut car_sum) = (0u64, 0.0f64);
    let (mut ball_n, mut ball_sum, mut ball_free) = (0u64, 0.0f64, 0u64);
    let (mut gk_hold, mut passes, mut shots, mut goals) = (0u64, 0u64, 0u64, 0u64);
    let (mut pass_speed_n, mut pass_speed_sum) = (0u64, 0.0f64);
    let (mut spells, mut spell_ticks) = (0u64, 0u64);
    let (mut adv_sum, mut adv_n) = (0.0f64, 0u64);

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
        let mut prev: Option<Prev> = None;
        let mut prev_open = false;
        let mut prev_owner: Option<(usize, usize)> = None;
        let mut spell_start = 0u32;
        let mut pass_probe: Option<u32> = None;
        while !sim.is_finished() && sim.state().tick < cap {
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            let evs = sim.drain_events();
            let st = sim.state();
            let is_open = matches!(st.phase, MatchPhase::OpenPlay);
            ticks += 1;
            if is_open {
                open += 1;
            }
            for e in &evs {
                match e.event_type {
                    MatchEventType::Pass => {
                        passes += 1;
                        pass_probe = Some(st.tick + 3);
                    }
                    MatchEventType::Shot => shots += 1,
                    MatchEventType::Goal => goals += 1,
                    _ => {}
                }
            }
            let mut cur: Vec<(f64, f64)> = Vec::new();
            for s in 0..2 {
                for p in &st.players[s] {
                    cur.push((m(p.pos.x), m(p.pos.y)));
                }
            }
            let b = (m(st.ball.pos.x), m(st.ball.pos.y));
            let owner = st.ball.owner.map(|(t, i)| (t.index(), i));
            if st.ball.gk_hold_ticks > 0 {
                gk_hold += 1;
            }
            if let (Some((pp, pb)), true, true) = (&prev, is_open, prev_open) {
                if pp.len() == cur.len() {
                    let mut k = 0usize;
                    for s in 0..2 {
                        for (i, p) in st.players[s].iter().enumerate() {
                            let sp = (cur[k].0 - pp[k].0).hypot(cur[k].1 - pp[k].1) * 60.0;
                            if !matches!(p.role, PlayerRole::Goalkeeper) && sp < 15.0 {
                                of_n += 1;
                                of_sum += sp;
                                if sp > 6.0 {
                                    of_sprint += 1;
                                }
                                if sp < 0.5 {
                                    of_still += 1;
                                }
                                if owner == Some((s, i)) {
                                    car_n += 1;
                                    car_sum += sp;
                                }
                            }
                            k += 1;
                        }
                    }
                }
                let bs = (b.0 - pb.0).hypot(b.1 - pb.1) * 60.0;
                if bs < 60.0 {
                    ball_n += 1;
                    ball_sum += bs;
                    adv_sum += (b.0 - pb.0).abs() * 60.0;
                    adv_n += 1;
                    if owner.is_none() {
                        ball_free += 1;
                    }
                    if pass_probe == Some(st.tick) {
                        pass_speed_n += 1;
                        pass_speed_sum += bs;
                    }
                }
            }
            if pass_probe.is_some_and(|t| st.tick >= t) {
                pass_probe = None;
            }
            if owner != prev_owner {
                if prev_owner.is_some() {
                    spells += 1;
                    spell_ticks += u64::from(st.tick - spell_start);
                }
                spell_start = st.tick;
                prev_owner = owner;
            }
            prev = Some((cur, b));
            prev_open = is_open;
        }
        clock += u64::from(sim.state().clock_ticks);
    }
    let n = (s1 - s0 + 1) as f64;
    let open_min = open as f64 / 3600.0;
    println!("format,level,matches,real_s_per_match,clock_s_per_match,open_share,gk_hold_share,outfield_mps,outfield_sprint_share,outfield_still_share,carrier_mps,ball_mps,ball_free_share,ball_x_mps,passes_per_open_min,pass_mps,on_ball_spell_s,shots_per_match,goals_per_match");
    println!(
        "{},{},{},{:.1},{:.1},{:.3},{:.3},{:.2},{:.3},{:.3},{:.2},{:.2},{:.3},{:.2},{:.2},{:.2},{:.2},{:.1},{:.2}",
        a[1],
        a[2],
        n,
        ticks as f64 / 60.0 / n,
        clock as f64 / 60.0 / n,
        open as f64 / ticks as f64,
        gk_hold as f64 / ticks as f64,
        of_sum / of_n.max(1) as f64,
        of_sprint as f64 / of_n.max(1) as f64,
        of_still as f64 / of_n.max(1) as f64,
        car_sum / car_n.max(1) as f64,
        ball_sum / ball_n.max(1) as f64,
        ball_free as f64 / ball_n.max(1) as f64,
        adv_sum / adv_n.max(1) as f64,
        passes as f64 / open_min,
        pass_speed_sum / pass_speed_n.max(1) as f64,
        spell_ticks as f64 / 60.0 / spells.max(1) as f64,
        shots as f64 / n,
        goals as f64 / n
    );
}
