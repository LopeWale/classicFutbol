//! A loose ball is taken, not orbited (`docs/loose-ball-orbit.md`).
//!
//! Before the arrive rule two matches of the seeds 1-12 same-level sweep held the ball loose for
//! minutes: 5v5 Legendary v Legendary seed 2 (337 s, from tick 16,892 to the final whistle) and
//! 11v11 Professional v Professional seed 9 (292 s). In both, a controlled player (the CPU's
//! virtual user) sprinted at the stationary ball and circled it at about his turning radius
//! (`v^2 / grip`, 1.35 m at 6 m/s), just outside control reach: both sides' chasers in the 5v5
//! match, one alone in the 11v11 one. Every other match of the sweep had no loose stretch longer
//! than 6.6 s.

use psfc_sim::{CpuDifficulty, FixtureSnapshot, InputFrame, MatchPhase, MatchSimulation, SideController};

/// Longest continuous open-play stretch with no ball owner, in ticks, over a CPU-v-CPU match of
/// `minutes` at `level` on both sides.
fn longest_loose_ticks(five: bool, level: CpuDifficulty, seed: u64, minutes: u32) -> u32 {
    let mut snap = if five {
        FixtureSnapshot::sample_five_a_side(seed)
    } else {
        FixtureSnapshot::sample_eleven_a_side(seed)
    };
    snap.rules.half_duration_ticks = minutes * 60 * 60 / 2;
    snap.rules.home_controller = SideController::Cpu(level);
    snap.rules.away_controller = SideController::Cpu(level);
    let mut sim = MatchSimulation::new(&snap).expect("fixture");
    let cap = snap.rules.half_duration_ticks * 5 + 6_000;
    let (mut run, mut longest) = (0_u32, 0_u32);
    while !sim.is_finished() && sim.state().tick < cap {
        sim.tick(&[InputFrame::IDLE, InputFrame::IDLE]);
        let st = sim.state();
        if matches!(st.phase, MatchPhase::OpenPlay) && st.ball.owner.is_none() {
            run += 1;
            longest = longest.max(run);
        } else {
            run = 0;
        }
    }
    longest
}

/// The two matches that held a loose ball for minutes now see it taken within seconds, like every
/// other match of the sweep (bound: 15 s, against 337 s and 292 s before; the rest of the sweep
/// peaked at 6.6 s).
#[test]
fn loose_ball_is_taken_not_orbited() {
    let cases = [
        ("5v5 Legendary seed 2", true, CpuDifficulty::Legendary, 2_u64),
        ("11v11 Professional seed 9", false, CpuDifficulty::Professional, 9_u64),
    ];
    let mut fails = Vec::new();
    for (name, five, level, seed) in cases {
        let ticks = longest_loose_ticks(five, level, seed, 10);
        if ticks >= 15 * 60 {
            fails.push(format!("{name}: ball loose for {:.1} s", f64::from(ticks) / 60.0));
        }
    }
    assert!(fails.is_empty(), "loose ball held: {fails:?}");
}
