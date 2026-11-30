//! Round 5 regression: `psfc-replay analyze` reports the goalkeeper dive lifecycle
//! (`gk.dive.*`) and depth-aware overlap (`collisions.depth.*`) metrics, all finite.
//!
//! Runs the real binary on a short CPU-vs-CPU match and reads its `--json` report.

use std::process::Command;

/// Keys every match must report (counters and rates, present even when zero).
const ALWAYS: [&str; 23] = [
    "collisions.depth.running_ticks_gt5cm_per_10min",
    "collisions.depth.running_ticks_gt10cm_per_10min",
    "gk.dive.per_10min",
    "gk.dive.count",
    "gk.dive.duration_max_ticks",
    "gk.dive.down_max_ticks",
    "gk.dive.gt90_count",
    "gk.dive.frozen_ticks",
    "gk.dive.frozen_ticks_per_10min",
    "gk.dive.in_goal_scored_pct",
    "gk.dive.reset_by_kickoff_pct",
    "collisions.depth.max_cm",
    "collisions.depth.ticks_gt5cm_per_10min",
    "collisions.depth.ticks_gt10cm_per_10min",
    "collisions.depth.carrier_ticks_gt5cm_per_10min",
    "collisions.depth.carrier_ticks_gt10cm_per_10min",
    "collisions.depth.restart_onset_episodes_per_10min",
    // Keeper live-ball branch split (sums to live_ball_down_ticks_per_10min).
    "gk.dive.live_ball_down_ticks_per_10min",
    "gk.dive.live_ball_down.dead_ball_ticks_per_10min",
    "gk.dive.live_ball_down.gather_ticks_per_10min",
    "gk.dive.live_ball_down.redive_ticks_per_10min",
    "gk.dive.live_ball_down.scramble_ticks_per_10min",
    "gk.dive.live_ball_down.airborne_ticks_per_10min",
];

/// Conditional means (omitted from a match without samples); a 10-minute hard match always dives.
const MEANS: [&str; 3] = [
    "gk.dive.duration_mean_ticks",
    "gk.dive.down_mean_ticks",
    "gk.dive.to_normal_mean_ticks",
];

/// Conditional means that need an overlap episode of the given kind. Since the round-5 contact
/// solver a short match can have no deep (> 5 cm) or carrier episode at all, so these are only
/// checked for finiteness when present.
const OPTIONAL_MEANS: [&str; 7] = [
    "collisions.depth.mean_cm",
    "collisions.depth.carrier_episode_mean_ticks",
    "collisions.depth.onset_closing_speed_mean_mps",
    "collisions.depth.onset_closing_speed_deep_mean_mps",
    "collisions.depth.onset_closing_speed_shallow_mean_mps",
    // Keeper shares: omitted from a side's match without saves / parries.
    "gk.catch_share_pct",
    "gk.parry_central_rest_pct",
];

#[test]
fn round5_metrics_are_present_and_finite() {
    let out = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("round5_metrics.json");
    let status = Command::new(env!("CARGO_BIN_EXE_psfc-replay"))
        .args([
            "analyze",
            "--format",
            "5v5",
            "--seeds",
            "1",
            "--seed-base",
            "1",
            "--minutes",
            "10",
            "--home-difficulty",
            "hard",
            "--away-difficulty",
            "hard",
            "--per-seed",
            "--json",
        ])
        .arg(&out)
        .stdout(std::process::Stdio::null())
        .status()
        .expect("run psfc-replay");
    assert!(status.success(), "psfc-replay analyze failed: {status}");
    let raw = std::fs::read_to_string(&out).expect("read report");
    let v: serde_json::Value = serde_json::from_str(&raw).expect("parse report");
    let rep = &v["reports"][0];
    let seed = &rep["per_seed"][0];
    for map in [&seed["home"], &seed["away"], &rep["mean_teams"]] {
        let get = |k: &str| -> f64 {
            map[k]
                .as_f64()
                .unwrap_or_else(|| panic!("missing or non-numeric metric {k}"))
        };
        for k in ALWAYS.iter().chain(MEANS.iter()) {
            let x = get(k);
            assert!(x.is_finite() && x >= -1e9, "{k} = {x}");
        }
        for k in OPTIONAL_MEANS {
            if let Some(x) = map[k].as_f64() {
                assert!(x.is_finite() && x >= -1e9, "{k} = {x}");
            }
        }
        for k in ALWAYS.iter().filter(|k| !k.contains("speed")) {
            assert!(get(k) >= 0.0, "{k} must be non-negative");
        }
        // The branch split adds up to the live-ball down time; airborne is part of dead-ball.
        let split: f64 = ["dead_ball", "gather", "redive", "scramble"]
            .iter()
            .map(|b| get(&format!("gk.dive.live_ball_down.{b}_ticks_per_10min")))
            .sum();
        assert!((split - get("gk.dive.live_ball_down_ticks_per_10min")).abs() < 1e-6);
        assert!(
            get("gk.dive.live_ball_down.airborne_ticks_per_10min")
                <= get("gk.dive.live_ball_down.dead_ball_ticks_per_10min") + 1e-9
        );
        for k in ["gk.catch_share_pct", "gk.parry_central_rest_pct"] {
            if let Some(x) = map[k].as_f64() {
                assert!((0.0..=100.0).contains(&x), "{k} = {x}");
            }
        }
        // Lifecycle ordering: down <= diving duration <= time back to Normal.
        assert!(get("gk.dive.down_mean_ticks") <= get("gk.dive.duration_mean_ticks") + 1e-9);
        assert!(get("gk.dive.duration_mean_ticks") <= get("gk.dive.to_normal_mean_ticks") + 1e-9);
        assert!(get("gk.dive.down_max_ticks") <= get("gk.dive.duration_max_ticks"));
        assert!(get("gk.dive.count") > 0.0, "a 10-minute hard match has dives");
        for k in ["gk.dive.in_goal_scored_pct", "gk.dive.reset_by_kickoff_pct"] {
            assert!(get(k) <= 100.0);
        }
        // Depth: 10 cm ticks are a subset of 5 cm ticks; carrier ticks a subset of all ticks.
        assert!(
            get("collisions.depth.ticks_gt10cm_per_10min")
                <= get("collisions.depth.ticks_gt5cm_per_10min")
        );
        assert!(
            get("collisions.depth.carrier_ticks_gt5cm_per_10min")
                <= get("collisions.depth.ticks_gt5cm_per_10min")
        );
        assert!(
            get("collisions.depth.running_ticks_gt10cm_per_10min")
                <= get("collisions.depth.running_ticks_gt5cm_per_10min")
        );
        assert!(
            get("collisions.depth.running_ticks_gt5cm_per_10min")
                <= get("collisions.depth.ticks_gt5cm_per_10min")
        );
        assert!(get("collisions.depth.max_cm") <= 80.0);
        if let Some(mean_cm) = map["collisions.depth.mean_cm"].as_f64() {
            assert!(mean_cm <= get("collisions.depth.max_cm"));
        }
    }
    // Depth in cm agrees with the round-3 collision.any depth in metres (both conditional on an
    // overlapping pair-tick; absent together when the match has none).
    let home = &seed["home"];
    let cm = home["collisions.depth.mean_cm"].as_f64();
    let m = home["collision.any.depth_mean_m"].as_f64();
    match (cm, m) {
        (Some(cm), Some(m)) => assert!((cm - 100.0 * m).abs() < 1e-6, "{cm} cm vs {m} m"),
        (None, None) => {}
        // A match with no overlapping pair-tick at all (the one-body round: the non-penetration
        // constraint now holds every pair, the human-controlled player included, at the shell):
        // the round-5 mean is omitted while the round-3 mean reports its empty value 0.
        (None, Some(m)) => assert_eq!(m, 0.0, "depth means present inconsistently: (None, Some({m}))"),
        other => panic!("depth means present inconsistently: {other:?}"),
    }
}
