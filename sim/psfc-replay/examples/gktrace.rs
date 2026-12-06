//! Keeper trace: prints the away keeper's position and the ball every 6 ticks for the first
//! stretch where the ball stays 11-16.5 m from his goal for 2 seconds. Usage: gktrace <5v5|11v11> <seed>
#![allow(clippy::float_arithmetic)]
use psfc_sim::{CpuDifficulty, FixtureSnapshot, InputFrame, MatchPhase, MatchSimulation, PlayerRole, SideController, TeamSide};
fn m(v: psfc_sim::Fp) -> f64 { v.to_milli() as f64 / 1000.0 }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let seed: u64 = a[2].parse().unwrap();
    let mut snap = if a[1] == "5v5" { FixtureSnapshot::sample_five_a_side(seed) } else { FixtureSnapshot::sample_eleven_a_side(seed) };
    snap.rules.home_controller = SideController::Cpu(CpuDifficulty::Professional);
    snap.rules.away_controller = SideController::Cpu(CpuDifficulty::Professional);
    let mut sim = MatchSimulation::new(&snap).unwrap();
    let mut rows: Vec<String> = Vec::new();
    let mut run = 0u32;
    while !sim.is_finished() {
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        let st = sim.state();
        let hl = m(st.format.half_length());
        let goal_x = -(TeamSide::Away.attack_sign(st.second_half_swapped()) as f64) * hl;
        let gk = st.players[1].iter().find(|p| matches!(p.role, PlayerRole::Goalkeeper)).unwrap();
        let (bx, by) = (m(st.ball.pos.x), m(st.ball.pos.y));
        let d = (bx - goal_x).hypot(by);
        let ok = matches!(st.phase, MatchPhase::OpenPlay) && (11.0..16.5).contains(&d) && st.ball.owner.is_none_or(|(t, _)| t.index() == 0);
        if ok {
            if run.is_multiple_of(6) {
                rows.push(format!("t={:5} ball=({:6.2},{:6.2}) dist={:5.2}  gk depth={:5.2} y={:6.2}  action={:?}", st.tick, (bx - goal_x).abs(), by, d, (m(gk.pos.x) - goal_x).abs(), m(gk.pos.y), gk.action));
            }
            run += 1;
            if run >= 150 { break; }
        } else {
            if run >= 48 { break; }
            run = 0;
            rows.clear();
        }
    }
    for r in rows { println!("{}", r.chars().take(150).collect::<String>()); }
}
