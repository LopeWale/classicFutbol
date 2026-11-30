//! Round 6 regression: `psfc-replay analyze` reports the per-level signature metrics (`def.*`,
//! `press.*`, `pass.*`, `shot.*`, `punish.*`, `ref.*`, `contact.*`, `gk.hands.*`) and the round-6
//! summaries, and its output does not depend on the number of worker threads.
//!
//! Runs the real binary on a short auto-piloted match (human code path on the home side) and
//! reads its `--json` and `--md` reports.

use std::path::{Path, PathBuf};
use std::process::Command;

fn run(jobs: &str, json: &Path, md: &Path) {
    let status = Command::new(env!("CARGO_BIN_EXE_psfc-replay"))
        .args([
            "analyze",
            "--format",
            "5v5",
            "--seeds",
            "2",
            "--seed-base",
            "3",
            "--minutes",
            "2",
            "--home-difficulty",
            "world_class",
            "--away-difficulty",
            "world_class",
            "--home-controller",
            "autopilot",
            "--jobs",
            jobs,
            "--json",
        ])
        .arg(json)
        .arg("--md")
        .arg(md)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .expect("run psfc-replay");
    assert!(status.success(), "psfc-replay analyze failed");
}

fn read_json(p: &Path) -> serde_json::Value {
    serde_json::from_str(&std::fs::read_to_string(p).expect("read json")).expect("parse json")
}

fn tmp(name: &str) -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join(name)
}

#[test]
fn round6_metrics_and_summaries_are_reported_and_job_independent() {
    let (j1, m1, j2, m2) = (
        tmp("round6_j1.json"),
        tmp("round6_j1.md"),
        tmp("round6_j2.json"),
        tmp("round6_j2.md"),
    );
    run("1", &j1, &m1);
    run("2", &j2, &m2);
    let (a, b) = (read_json(&j1), read_json(&j2));

    // Same matches, same metrics, same summaries whatever the worker count.
    assert_eq!(a["reports"], b["reports"]);
    assert_eq!(a["summary"], b["summary"]);
    assert!(a["wall_time_s"].as_f64().is_some_and(|w| w > 0.0));

    let r = &a["reports"][0];
    assert_eq!(r["id"], "5v5_autopilot-world_class_vs_world_class_2min_2x3");
    let seeds = r["per_seed"].as_array().expect("per_seed");
    assert_eq!(seeds.len(), 2);
    for s in seeds {
        for side in ["home", "away"] {
            let m = &s[side];
            for k in [
                "def.tackle_attempts_per_10min",
                "def.interceptions_per_10min",
                "press.receptions_per_10min",
                "pass.attempts_per_10min",
                "shot.xg",
                "punish.high_turnovers_won_per_10min",
                "ref.fouls_per_10min",
                "ref.fouls.challenge_per_10min",
                "contact.episodes_per_10min",
                "contact.initiated_per_10min",
                "gk.hands.gt8s_count",
            ] {
                let v = m[k].as_f64().unwrap_or_else(|| panic!("{side} missing {k}"));
                assert!(v.is_finite() && v >= 0.0, "{side} {k} = {v}");
            }
            assert_eq!(m["shot.count"], m["match.shots"], "{side}");
        }
    }

    // One auto-piloted side against a CPU side of the same level: a parity group, no levels or
    // ladder summary, and one reference-band row per band.
    let sum = &a["summary"];
    assert_eq!(sum["levels"].as_array().map(Vec::len), Some(0));
    assert_eq!(sum["ladder"].as_array().map(Vec::len), Some(0));
    let parity = sum["parity"].as_array().expect("parity");
    assert_eq!(parity.len(), 1);
    assert_eq!(parity[0]["level"], "world_class");
    let shots = parity[0]["metrics"]
        .as_array()
        .expect("metrics")
        .iter()
        .find(|m| m["metric"] == "match.shots")
        .expect("shots row");
    let (h, c) = (shots["human"].as_f64().unwrap(), shots["cpu"].as_f64().unwrap());
    if c > 0.0 {
        assert!((shots["ratio"].as_f64().unwrap() - h / c).abs() < 1e-9);
    }
    let bands = sum["bands"].as_array().expect("bands");
    assert_eq!(bands.len(), sum["band_sources"].as_array().expect("sources").len());
    for b in bands {
        for f in ["home_flag", "away_flag"] {
            assert!(["ok", "low", "high", "n/a"].contains(&b[f].as_str().unwrap()), "{b}");
        }
    }

    let md = std::fs::read_to_string(&m1).expect("read md");
    for h in ["## Human-path parity", "## Reference bands", "### Shooting and xG", "### Closing down and pressure"] {
        assert!(md.contains(h), "md missing {h}");
    }
    assert!(md.contains("**shot.xg / xg_per_10min / xg_per_shot**"), "xG definition in md");

    // `summarize` recomputes the same summaries from saved reports; inputs merge by config id.
    let merged = tmp("round6_summarized.json");
    let status = Command::new(env!("CARGO_BIN_EXE_psfc-replay"))
        .arg("summarize")
        .arg("--json")
        .arg(&j1)
        .arg("--json")
        .arg(&j2)
        .arg("--out-json")
        .arg(&merged)
        .stdout(std::process::Stdio::null())
        .status()
        .expect("run psfc-replay summarize");
    assert!(status.success(), "psfc-replay summarize failed");
    let m = read_json(&merged);
    assert_eq!(m["reports"].as_array().map(Vec::len), Some(1));
    assert_eq!(m["summary"], a["summary"]);
}
