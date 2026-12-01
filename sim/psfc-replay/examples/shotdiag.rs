//! Shot diagnostic: per-shot records (origin, chance quality, on target, outcome, how the
//! possession began, its age and passes) as CSV on stdout, and per-possession records (start kind
//! and depth, duration, passes, shots, whether the carrier got within 14 m / 18 m of goal, how it
//! ended, and the closest the carrier came to the goal on the ball) to the file named by `POSS_OUT`, for CPU-v-CPU matches. Used for
//! `docs/shot-volume-diagnosis.md`.
//! Usage: `cargo run --release -p psfc-replay --example shotdiag -- <5v5|11v11> <level> <seed_from>
//! <seed_to> [minutes] [away_level]`
#![allow(clippy::float_arithmetic)]

use psfc_sim::{
    CpuDifficulty, FixtureSnapshot, InputFrame, MatchEventType, MatchPhase, MatchSimulation,
    SideController, TeamSide,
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

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let five = a[1] == "5v5";
    let d = lvl(&a[2]);
    let d_away = a.get(6).map_or(d, |s| lvl(s));
    let s0: u64 = a[3].parse().unwrap();
    let s1: u64 = a[4].parse().unwrap();
    let minutes: u32 = a.get(5).map_or(10, |m| m.parse().unwrap());
    println!("seed,side,tick,depth,y,dist,inbox,q,on_target,label,ctrl,outcome,poss_kind,poss_age_s,poss_start_depth,passes,prev_shot_same_poss,secs_since_prev_shot,shooter");
    let mut poss_total = [0u64; 2];
    let mut poss_with_shot = [0u64; 2];
    let mut poss_reach = [0u64; 2];
    let mut prow: Vec<String> = vec!["seed,side,kind,start_depth,dur,passes,shots,reached,end,min_dist".into()];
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
        // Possession state.
        let mut cur: Option<usize> = None;
        let mut poss_start = 0u32;
        let mut poss_kind = String::new();
        let mut poss_depth = 0.0f64;
        let mut passes = 0u32;
        let mut shots_in_poss = 0u32;
        let mut reached = false;
        let mut min_dist = f64::MAX;
        let mut last_shot: [Option<u32>; 2] = [None, None];
        let mut prev_open = false;
        let mut last_own: [Option<u32>; 2] = [None, None];
        let mut cand: Option<usize> = None;
        let mut cand_since = 0u32;
        let mut prev_phase: Option<(usize, String)> = None;
        // Pending shot outcomes: (row index, side, tick)
        let mut rows: Vec<Vec<String>> = Vec::new();
        let mut pending: Vec<(usize, usize, u32)> = Vec::new();
        let mut prev_score = [0u16; 2];
        while !sim.is_finished() && sim.state().tick < cap {
            sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
            let ev = sim.drain_events();
            let st = sim.state();
            let open = matches!(st.phase, MatchPhase::OpenPlay);
            let was_open = std::mem::replace(&mut prev_open, open);
            let swapped = st.second_half_swapped();
            let hl = st.format.half_length().to_milli() as f64 / 1000.0;
            // Goals.
            for (s, prev) in prev_score.iter().enumerate() {
                if st.score[s] > *prev {
                    if let Some(p) = pending.iter().rposition(|p| p.1 == s) {
                        rows[pending[p].0][11] = "goal".into();
                        pending.remove(p);
                    }
                }
            }
            prev_score = st.score;
            pending.retain(|p| st.tick.saturating_sub(p.2) < 300);
            // Restart: the phase turned open; the restart team starts a possession.
            let mut commit: Option<(usize, String, Option<usize>)> = None;
            if open && !was_open {
                if let Some((t, k)) = prev_phase.take() {
                    commit = Some((t, format!("r_{k}"), None));
                }
            }
            if commit.is_none() {
                for e in &ev {
                    if matches!(e.event_type, MatchEventType::Pass | MatchEventType::Shot) && cur != Some(e.team.index()) && open {
                        commit = Some((e.team.index(), String::new(), None));
                    }
                }
            }
            if let Some((os, oi)) = st.ball.owner {
                let s = os.index();
                if cand != Some(s) {
                    cand = Some(s);
                    cand_since = st.tick;
                }
                if commit.is_none() && cur != Some(s) && open && st.tick - cand_since >= 10 {
                    commit = Some((s, String::new(), Some(oi)));
                }
                if cur == Some(s) {
                    let sign = os.attack_sign(swapped) as f64;
                    let p = st.players[s][oi].pos;
                    let depth = hl - (p.x.to_milli() as f64 / 1000.0) * sign;
                    let dist = depth.hypot(p.y.to_milli() as f64 / 1000.0);
                    if dist < if five { 14.0 } else { 18.0 } {
                        reached = true;
                    }
                    min_dist = min_dist.min(dist);
                }
                last_own[s] = Some(st.tick);
            } else {
                cand = None;
            }
            if let Some((s, kind, oi)) = commit {
                if let Some(c) = cur {
                    poss_total[c] += 1;
                    poss_with_shot[c] += u64::from(shots_in_poss > 0);
                    poss_reach[c] += u64::from(reached);
                    prow.push(format!("{seed},{c},{poss_kind},{poss_depth:.1},{:.2},{passes},{shots_in_poss},{},{},{min_dist:.1}", (st.tick - poss_start) as f64 / 60.0, reached as u8, if s == c { "restart_same" } else if kind.is_empty() { "opp" } else { "restart_opp" }));
                }
                let kind = if !kind.is_empty() {
                    kind
                } else if oi == Some(0) {
                    "gk".to_string()
                } else if last_own[1 - s].is_some_and(|t| st.tick - t <= 120) {
                    "turnover".to_string()
                } else {
                    "loose".to_string()
                };
                cur = Some(s);
                poss_start = st.tick;
                poss_kind = kind;
                let side = if s == 0 { TeamSide::Home } else { TeamSide::Away };
                let sign = side.attack_sign(swapped) as f64;
                let bx = st.ball.pos.x.to_milli() as f64 / 1000.0;
                poss_depth = hl - bx * sign;
                passes = 0;
                shots_in_poss = 0;
                reached = false;
                min_dist = f64::MAX;
            }
            for e in &ev {
                let s = e.team.index();
                match e.event_type {
                    MatchEventType::Save => {
                        if let Some(p) = pending.iter().rposition(|p| p.1 == 1 - s) {
                            rows[pending[p].0][11] = if e.detail.contains("catches") { "caught".into() } else { "parried".into() };
                            pending.remove(p);
                        }
                    }
                    MatchEventType::Pass => {
                        if cur == Some(s) {
                            passes += 1;
                        }
                    }
                    MatchEventType::Shot => {
                        let side = e.team;
                        let sign = side.attack_sign(swapped) as f64;
                        let k = e
                            .footballer_id
                            .as_ref()
                            .and_then(|id| st.players[s].iter().position(|p| &p.footballer_id == id))
                            .unwrap_or(1);
                        let o = if st.ball.shot_launched_tick == e.tick { st.ball.shot_origin } else { st.players[s][k].pos };
                        let ox = o.x.to_milli() as f64 / 1000.0;
                        let oy = o.y.to_milli() as f64 / 1000.0;
                        let depth = hl - ox * sign;
                        let dist = depth.hypot(oy);
                        let inbox = depth <= st.format.penalty_box_depth().to_milli() as f64 / 1000.0
                            && oy.abs() <= st.format.penalty_box_half_width().to_milli() as f64 / 1000.0;
                        let q = psfc_sim::ai::shot_quality_pm(st, side, k, o);
                        let on = e.detail.contains("(on target)");
                        let label = e.detail.split_whitespace().rev().nth(2).unwrap_or("?").to_string();
                        let prev_same = cur == Some(s) && shots_in_poss > 0;
                        let since = last_shot[s].map_or(-1.0, |t| (e.tick - t) as f64 / 60.0);
                        rows.push(vec![
                            seed.to_string(),
                            s.to_string(),
                            e.tick.to_string(),
                            format!("{depth:.2}"),
                            format!("{oy:.2}"),
                            format!("{dist:.2}"),
                            (inbox as u8).to_string(),
                            q.to_string(),
                            (on as u8).to_string(),
                            label,
                            ((st.controlled_idx[s] == k) as u8).to_string(),
                            "miss".into(),
                            if cur == Some(s) { poss_kind.clone() } else { "none".into() },
                            format!("{:.2}", (e.tick.saturating_sub(poss_start)) as f64 / 60.0),
                            format!("{poss_depth:.1}"),
                            passes.to_string(),
                            (prev_same as u8).to_string(),
                            format!("{since:.2}"),
                            k.to_string(),
                        ]);
                        pending.push((rows.len() - 1, s, e.tick));
                        last_shot[s] = Some(e.tick);
                        if cur == Some(s) {
                            shots_in_poss += 1;
                        }
                    }
                    _ => {}
                }
            }
            match st.phase {
                MatchPhase::SetPiece { kind, team, .. } => prev_phase = Some((team.index(), format!("{kind:?}"))),
                MatchPhase::KickOff { team, .. } => prev_phase = Some((team.index(), "KickOff".into())),
                MatchPhase::OpenPlay => {}
                _ => {
                    // goal / half time: possession ends
                    if let Some(c) = cur.take() {
                        poss_total[c] += 1;
                        poss_with_shot[c] += u64::from(shots_in_poss > 0);
                        poss_reach[c] += u64::from(reached);
                        prow.push(format!("{seed},{c},{poss_kind},{poss_depth:.1},{:.2},{passes},{shots_in_poss},{},stop,{min_dist:.1}", (st.tick - poss_start) as f64 / 60.0, reached as u8));
                            }
                }
            }
        }
        for r in rows {
            println!("{}", r.join(","));
        }
    }
    eprintln!(
        "possessions home/away {:?} with shot {:?} reached zone {:?}",
        poss_total, poss_with_shot, poss_reach
    );
    if let Ok(pp) = std::env::var("POSS_OUT") { std::fs::write(pp, prow.join("\n")).unwrap(); }
    let _ = TeamSide::Home;
}
