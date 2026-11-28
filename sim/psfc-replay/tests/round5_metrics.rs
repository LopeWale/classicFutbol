//! Round 5 regression: `psfc-replay analyze` reports the goalkeeper dive lifecycle
//! (`gk.dive.*`) and depth-aware overlap (`collisions.depth.*`) metrics, all finite.
//!
//! Runs the real binary on a short CPU-vs-CPU match and reads its `--json` report.

use std::process::Command;

/// Keys every match must report (counters and rates, present even when zero).
const ALWAYS: [&str; 17] = [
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
];

/// Conditional means (omitted from a match without samples); this fixture has samples for all.
const MEANS: [&str; 8] = [
    "gk.dive.duration_mean_ticks",
    "gk.dive.down_mean_ticks",
    "gk.dive.to_normal_mean_ticks",
    "collisions.depth.mean_cm",
    "collisions.depth.carrier_episode_mean_ticks",
    "collisions.depth.onset_closing_speed_mean_mps",
    "collisions.depth.onset_closing_speed_deep_mean_mps",
    "collisions.depth.onset_closing_speed_shallow_mean_mps",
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
        for k in ALWAYS.iter().filter(|k| !k.contains("speed")) {
            assert!(get(k) >= 0.0, "{k} must be non-negative");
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
        assert!(get("collisions.depth.mean_cm") <= get("collisions.depth.max_cm"));
    }
    // Depth in cm agrees with the round-3 collision.any depth in metres.
    let home = &seed["home"];
    let cm = home["collisions.depth.mean_cm"].as_f64().unwrap_or(f64::NAN);
    let m = home["collision.any.depth_mean_m"].as_f64().unwrap_or(f64::NAN);
    assert!((cm - 100.0 * m).abs() < 1e-6, "{cm} cm vs {m} m");
}
