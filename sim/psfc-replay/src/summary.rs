//! Round 6 summaries over a set of [`ConfigReport`]s: level distinctness (same-level CPU vs CPU
//! at several levels), the difficulty ladder (CPU vs CPU at different levels, from the higher
//! level's point of view), human-path parity (one auto-piloted side against a CPU side of the same
//! level) and FIFA / real-football reference bands.
//!
//! Every summary is computed from whatever reports are present, so a combined run of several
//! presets gets all of them and a single preset gets the ones that apply. Floats are used for
//! reporting only.

use crate::analytics::{fmt_num, ConfigReport, FormatKind, Metrics, SeedReport};
use psfc_sim::CpuDifficulty;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// Signature metrics of a difficulty level (the quantities the round-6 research says FIFA's levels
/// differ in: interceptions, closing down, marking, pass ambition, finishing and punishing errors),
/// plus the outcome metrics for reference. All are per side (teams mean).
pub const SIGNATURE: [&str; 24] = [
    "def.tackle_attempts_per_10min",
    "def.tackles_won_per_10min",
    "def.interceptions_per_10min",
    "press.closing_down_mean_s",
    "press.closing_down_median_s",
    "press.closing_down_unpressed_pct",
    "press.pressure_share_pct",
    "pass.attempts_per_10min",
    "pass.through_share_pct",
    "pass.lofted_share_pct",
    "pass.switch_share_pct",
    "pass.forward_share_pct",
    "pass.mean_length_m",
    "pass.completion_pct",
    "shot.per_10min",
    "shot.sot_pct",
    "shot.xg_per_shot",
    "shot.goals_per_shot",
    "punish.high_turnovers_won_per_10min",
    "punish.shot_pct_of_high_turnovers",
    "trans.counterpress_pct",
    "ref.fouls_per_10min",
    "contact.episodes_per_10min",
    "match.goals",
];

/// Parity metrics (human-path side / CPU side). `contact.*` are the per-side contact measures.
pub const PARITY_METRICS: [&str; 11] = [
    "match.shots",
    "match.shots_on_target",
    "match.goals",
    "shot.xg",
    "match.possession_pct",
    "def.tackles_won_per_10min",
    "ref.fouls_per_10min",
    "def.interceptions_per_10min",
    "contact.initiated_per_10min",
    "contact.carrier_episodes_per_10min",
    "contact.controlled_player_episodes_per_10min",
];

/// A level-distinctness verdict needs |z| at least this large (about a two-sided 5% test).
const DISTINCT_Z: f64 = 2.0;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Summaries {
    #[serde(default)]
    pub levels: Vec<LevelDistinctness>,
    #[serde(default)]
    pub ladder: Vec<LadderPairing>,
    #[serde(default)]
    pub parity: Vec<ParityGroup>,
    #[serde(default)]
    pub bands: Vec<BandCheck>,
    #[serde(default)]
    pub band_sources: Vec<BandSource>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LevelDistinctness {
    pub format: String,
    pub minutes: u32,
    pub seeds: u32,
    pub seed_base: u64,
    /// Level labels, lowest first.
    pub levels: Vec<String>,
    /// Level pairs whose matches are identical on every seed (same final hashes, or same per-seed
    /// metrics and scores): those levels play the same match.
    pub identical_levels: Vec<[String; 2]>,
    pub metrics: Vec<LevelMetric>,
    pub distinguishable_count: usize,
    /// Per adjacent level step (levels[i] -> levels[i + 1]): signature metrics whose step is at
    /// least DISTINCT_Z standard errors of the two levels' seed-to-seed noise.
    #[serde(default)]
    pub step_distinct_counts: Vec<usize>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LevelMetric {
    pub metric: String,
    /// Mean over seeds of the per-seed teams mean, one entry per level (None: no samples).
    pub per_level: Vec<Option<f64>>,
    /// flat, increasing, decreasing (each optionally "with ties"), non-monotone or incomplete.
    pub trend: String,
    /// Highest level minus lowest level.
    pub spread: Option<f64>,
    /// Pooled seed-to-seed standard deviation of the per-seed teams mean (sample SD within each
    /// level, variances averaged over levels).
    pub seed_sd: Option<f64>,
    /// spread / (seed_sd * sqrt(2 / seeds)): the spread in standard errors of a difference of means.
    pub z: Option<f64>,
    pub distinguishable: bool,
    /// z of each adjacent step (level i + 1 minus level i) against the two levels' pooled noise.
    #[serde(default)]
    pub step_z: Vec<Option<f64>>,
    #[serde(default)]
    pub step_distinct: Vec<bool>,
}

/// z of a difference of two level means against the pooled within-level sample variances
/// `vars` (n seeds per level), and whether it is distinguishable (|z| >= DISTINCT_Z; with zero
/// noise, any non-zero difference).
fn diff_z(diff: Option<f64>, vars: &[f64], n: f64) -> (Option<f64>, bool) {
    let se = mean(vars).map(|v| v.sqrt() * (2.0 / n).sqrt());
    match (diff, se) {
        (Some(d), Some(se)) if se > 1e-12 => (Some(d / se), (d / se).abs() >= DISTINCT_Z),
        (Some(d), Some(_)) => (None, d.abs() > 1e-9),
        _ => (None, false),
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LadderSeed {
    pub seed: u64,
    pub high_home: bool,
    pub goals_high: u16,
    pub goals_low: u16,
    pub shots_high: f64,
    pub shots_low: f64,
    pub xg_high: f64,
    pub xg_low: f64,
    pub shot_share_pct: Option<f64>,
    pub xg_share_pct: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LadderPairing {
    pub format: String,
    pub minutes: u32,
    pub low: String,
    pub high: String,
    pub matches: usize,
    pub high_wins: usize,
    pub draws: usize,
    pub high_losses: usize,
    pub goal_diff_mean: f64,
    pub goal_diff_sd: Option<f64>,
    pub shot_share_pct_mean: Option<f64>,
    pub xg_share_pct_mean: Option<f64>,
    pub goal_diff_high_home_mean: Option<f64>,
    pub goal_diff_high_away_mean: Option<f64>,
    pub per_seed: Vec<LadderSeed>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ParityMetric {
    pub metric: String,
    /// Mean over the group's configs of the auto-piloted (human code path) side's seed mean.
    pub human: Option<f64>,
    pub cpu: Option<f64>,
    pub ratio: Option<f64>,
    pub ratio_human_home: Option<f64>,
    pub ratio_human_away: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ParityGroup {
    pub format: String,
    pub level: String,
    pub minutes: u32,
    pub configs: Vec<String>,
    pub metrics: Vec<ParityMetric>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BandSource {
    pub band: String,
    pub unit: String,
    pub five: [f64; 2],
    pub eleven: [f64; 2],
    pub source: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BandCheck {
    pub config_id: String,
    pub format: String,
    pub band: String,
    pub lo: f64,
    pub hi: f64,
    pub home: Option<f64>,
    pub away: Option<f64>,
    /// ok, low, high or n/a.
    pub home_flag: String,
    pub away_flag: String,
}

/// A reference band: value extractor from a side's mean map and the match length (minutes).
struct Band {
    key: &'static str,
    unit: &'static str,
    five: [f64; 2],
    eleven: [f64; 2],
    source: &'static str,
    value: fn(&Metrics, u32) -> Option<f64>,
}

fn per_10_match(m: &Metrics, k: &str, minutes: u32) -> Option<f64> {
    m.get(k).map(|v| v * 10.0 / f64::from(minutes.max(1)))
}

const BANDS: [Band; 6] = [
    Band {
        key: "shots_per_team_per_10min",
        unit: "shots per team per 10-minute match",
        eleven: [4.0, 7.0],
        five: [8.0, 12.0],
        source: "reports/FIFA keeper recovery contact and flow.md, match-flow table ('A FIFA match at 10 minutes'): 11v11 4-7 shots per team per 10-minute match, scaled from FIFA 11 / FIFA 14 community match facts and the FIFA 16 product.ini adaptive-difficulty shot thresholds (6-14 shots per match); 5v5 8-12, futsal-anchored: 40.3 attempts per team per 40 minutes at the 2024 FIFA Futsal World Cup (Baek and Moon 2026, J. Sport and Applied Science 10(3)) = 10.1 per 10 minutes, scaled linearly.",
        value: |m, min| per_10_match(m, "match.shots", min),
    },
    Band {
        key: "sot_pct",
        unit: "% of shots on target",
        eleven: [45.0, 55.0],
        five: [40.0, 50.0],
        source: "Same table: FIFA's on-target share is about 50% (FIFA 14 Career CPU 52%, Operation Sports); real football 33.7% over 9,545 league games (StatPair); 5v5 40-50% against futsal's 35.3% (Baek and Moon 2026).",
        value: |m, _| m.get("shot.sot_pct").copied(),
    },
    Band {
        key: "fouls_per_team_per_10min",
        unit: "Foul events per team per 10-minute match",
        eleven: [0.3, 2.0],
        five: [0.3, 2.0],
        source: "FIFA 17 CPU-vs-CPU test with 15-minute halves: 1-6 fouls per team (research_notes/Football laws and FIFA engine design/fifa_controls_and_difficulty.md), scaled to a 10-minute match = 0.33-2.0. Cross-checks: Premier League 10.1-11.1 fouls per team per 90 minutes (laws_contact_fouls_and_goalkeeper.md section 8) = 1.1-1.2 per 10 real minutes; 5v5: futsal 11.5-14 fouls per 40-minute match (UEFA Futsal Euro 2016: 230 in 20 matches, Goral 2018, J. Education and Training Studies 6(10); 2016 FIFA Futsal World Cup: 14 per game, FutsalFeed) = 1.4-1.75 per team per 10 minutes, inside the same band.",
        value: |m, min| per_10_match(m, "ref.fouls", min),
    },
    Band {
        key: "yellows_per_team_per_10min",
        unit: "yellow cards per team per 10-minute match",
        eleven: [0.05, 0.37],
        five: [0.05, 0.40],
        source: "The foul band divided by 5.4-6.8 fouls per yellow (Bundesliga to Serie A 2025/26, Sportingpedia; Premier League 21.6 / 3.83 = 5.6, StatPair), both in laws_contact_fouls_and_goalkeeper.md section 8. Cross-checks: Premier League 1.9-2.1 yellows per team per 90 minutes = 0.21-0.23 per 10 real minutes; futsal 2.9 yellows per 40-minute match (2016 FIFA Futsal World Cup, FutsalFeed) = 0.36 per team per 10 minutes. With 3 seeds x 10 minutes a 0 is often sampling noise.",
        value: |m, min| per_10_match(m, "ref.yellow_cards", min),
    },
    Band {
        key: "reds_per_team_per_10min",
        unit: "red cards per team per 10-minute match",
        eleven: [0.0, 0.1],
        five: [0.0, 0.1],
        source: "Premier League 0.12-0.19 reds per match (0.06-0.1 per team; laws_contact_fouls_and_goalkeeper.md section 8); futsal 0.2 per 40-minute match (FutsalFeed). Upper bound only.",
        value: |m, min| per_10_match(m, "ref.red_cards", min),
    },
    Band {
        key: "pass_completion_pct",
        unit: "% of open-play passes completed (pass.completion_pct)",
        eleven: [78.0, 91.0],
        five: [79.0, 90.0],
        source: "11v11: Premier League 78.8-83.7% per season 2016/17-2025/26 (Opta Analyst, premierleague.com, 24 Sep 2025) up to FIFA 17 CPU-vs-CPU default sliders 87-91% (a realistic-slider set averaged 81%, range 68-88%; fifa_controls_and_difficulty.md). 5v5: futsal 84.58 +- 5.09% (Baek and Moon 2026).",
        value: |m, _| m.get("pass.completion_pct").copied(),
    },
];

fn level_of(label: &str) -> i64 {
    CpuDifficulty::parse(label).map_or(-1, CpuDifficulty::level)
}

fn mean(v: &[f64]) -> Option<f64> {
    (!v.is_empty()).then(|| v.iter().sum::<f64>() / v.len() as f64)
}

fn sample_var(v: &[f64]) -> Option<f64> {
    if v.len() < 2 {
        return None;
    }
    let m = mean(v)?;
    Some(v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (v.len() - 1) as f64)
}

/// Teams mean of one seed: the mean of the home and away values present.
fn seed_team(s: &SeedReport, k: &str) -> Option<f64> {
    match (s.home.get(k), s.away.get(k)) {
        (Some(a), Some(b)) => Some((a + b) / 2.0),
        (Some(a), None) | (None, Some(a)) => Some(*a),
        (None, None) => None,
    }
}

fn identical_play(a: &ConfigReport, b: &ConfigReport) -> bool {
    if !a.final_hashes.is_empty() && a.final_hashes == b.final_hashes {
        return true;
    }
    !a.per_seed.is_empty()
        && a.per_seed.len() == b.per_seed.len()
        && a.per_seed.iter().zip(&b.per_seed).all(|(x, y)| {
            x.score == y.score && x.home == y.home && x.away == y.away && x.match_metrics == y.match_metrics
        })
}

fn trend(vals: &[Option<f64>]) -> String {
    let present: Vec<f64> = vals.iter().flatten().copied().collect();
    if present.len() < 2 {
        return "incomplete".into();
    }
    let scale = present.iter().fold(1.0_f64, |m, v| m.max(v.abs()));
    let eps = 1e-9 * scale;
    let (mut up, mut down, mut tie) = (false, false, false);
    for w in present.windows(2) {
        let d = w[1] - w[0];
        if d > eps {
            up = true;
        } else if d < -eps {
            down = true;
        } else {
            tie = true;
        }
    }
    let ties = if tie { " (with ties)" } else { "" };
    match (up, down) {
        (false, false) => "flat".into(),
        (true, false) => format!("increasing{ties}"),
        (false, true) => format!("decreasing{ties}"),
        (true, true) => "non-monotone".into(),
    }
}

fn level_distinctness(reports: &[ConfigReport]) -> Vec<LevelDistinctness> {
    // Group same-level CPU-vs-CPU configs by format and run shape.
    let mut groups: BTreeMap<(String, u32, u32, u64), Vec<&ConfigReport>> = BTreeMap::new();
    for r in reports {
        let c = &r.config;
        if c.home_autopilot || c.away_autopilot || c.home_difficulty != c.away_difficulty {
            continue;
        }
        groups
            .entry((c.format.label().to_string(), c.minutes, c.seeds, c.seed_base))
            .or_default()
            .push(r);
    }
    let mut out = Vec::new();
    for ((format, minutes, seeds, seed_base), mut rs) in groups {
        rs.sort_by_key(|r| r.config.home_difficulty.level());
        rs.dedup_by_key(|r| r.config.home_difficulty.level());
        if rs.len() < 3 {
            continue;
        }
        let levels: Vec<String> = rs.iter().map(|r| r.config.home_difficulty.label().to_string()).collect();
        let mut identical_levels = Vec::new();
        for i in 0..rs.len() {
            for j in (i + 1)..rs.len() {
                if identical_play(rs[i], rs[j]) {
                    identical_levels.push([levels[i].clone(), levels[j].clone()]);
                }
            }
        }
        let n = f64::from(seeds.max(1));
        let metrics: Vec<LevelMetric> = SIGNATURE
            .iter()
            .map(|&k| {
                let per_seed: Vec<Vec<f64>> = rs
                    .iter()
                    .map(|r| r.per_seed.iter().filter_map(|s| seed_team(s, k)).collect())
                    .collect();
                let per_level: Vec<Option<f64>> = rs
                    .iter()
                    .zip(&per_seed)
                    .map(|(r, v)| mean(v).or_else(|| r.mean_teams.get(k).copied()))
                    .collect();
                let spread = match (per_level.first().copied().flatten(), per_level.last().copied().flatten()) {
                    (Some(lo), Some(hi)) => Some(hi - lo),
                    _ => None,
                };
                let vars: Vec<f64> = per_seed.iter().filter_map(|v| sample_var(v)).collect();
                let seed_sd = mean(&vars).map(f64::sqrt);
                let (z, distinguishable) = diff_z(spread, &vars, n);
                let (step_z, step_distinct): (Vec<Option<f64>>, Vec<bool>) = (0..rs.len() - 1)
                    .map(|i| {
                        let d = per_level[i].zip(per_level[i + 1]).map(|(a, b)| b - a);
                        let v: Vec<f64> = [&per_seed[i], &per_seed[i + 1]]
                            .iter()
                            .filter_map(|v| sample_var(v))
                            .collect();
                        diff_z(d, &v, n)
                    })
                    .unzip();
                LevelMetric {
                    metric: k.to_string(),
                    trend: trend(&per_level),
                    per_level,
                    spread,
                    seed_sd,
                    z,
                    distinguishable,
                    step_z,
                    step_distinct,
                }
            })
            .collect();
        let distinguishable_count = metrics.iter().filter(|m| m.distinguishable).count();
        let step_distinct_counts = (0..levels.len() - 1)
            .map(|i| metrics.iter().filter(|m| m.step_distinct[i]).count())
            .collect();
        out.push(LevelDistinctness {
            format,
            minutes,
            seeds,
            seed_base,
            levels,
            identical_levels,
            metrics,
            distinguishable_count,
            step_distinct_counts,
        });
    }
    out
}

fn ladder(reports: &[ConfigReport]) -> Vec<LadderPairing> {
    let mut groups: BTreeMap<(String, u32, i64, i64), Vec<&ConfigReport>> = BTreeMap::new();
    for r in reports {
        let c = &r.config;
        if c.home_autopilot || c.away_autopilot || c.home_difficulty == c.away_difficulty {
            continue;
        }
        let (h, a) = (c.home_difficulty.level(), c.away_difficulty.level());
        groups
            .entry((c.format.label().to_string(), c.minutes, h.min(a), h.max(a)))
            .or_default()
            .push(r);
    }
    let mut out = Vec::new();
    for ((format, minutes, lo, hi), rs) in groups {
        let mut per_seed = Vec::new();
        for r in &rs {
            let high_home = r.config.home_difficulty.level() == hi;
            for s in &r.per_seed {
                let (hm, lm, gh, gl) = if high_home {
                    (&s.home, &s.away, s.score[0], s.score[1])
                } else {
                    (&s.away, &s.home, s.score[1], s.score[0])
                };
                let g = |m: &Metrics, k: &str| m.get(k).copied().unwrap_or(0.0);
                let (sh, sl) = (g(hm, "match.shots"), g(lm, "match.shots"));
                let (xh, xl) = (g(hm, "shot.xg"), g(lm, "shot.xg"));
                let share = |a: f64, b: f64| (a + b > 0.0).then(|| 100.0 * a / (a + b));
                per_seed.push(LadderSeed {
                    seed: s.seed,
                    high_home,
                    goals_high: gh,
                    goals_low: gl,
                    shots_high: sh,
                    shots_low: sl,
                    xg_high: xh,
                    xg_low: xl,
                    shot_share_pct: share(sh, sl),
                    xg_share_pct: share(xh, xl),
                });
            }
        }
        if per_seed.is_empty() {
            continue;
        }
        let gd: Vec<f64> = per_seed
            .iter()
            .map(|p| f64::from(p.goals_high) - f64::from(p.goals_low))
            .collect();
        let gd_side = |home: bool| -> Vec<f64> {
            per_seed
                .iter()
                .filter(|p| p.high_home == home)
                .map(|p| f64::from(p.goals_high) - f64::from(p.goals_low))
                .collect()
        };
        let shot_shares: Vec<f64> = per_seed.iter().filter_map(|p| p.shot_share_pct).collect();
        let xg_shares: Vec<f64> = per_seed.iter().filter_map(|p| p.xg_share_pct).collect();
        out.push(LadderPairing {
            format,
            minutes,
            low: CpuDifficulty::from_level(lo).label().to_string(),
            high: CpuDifficulty::from_level(hi).label().to_string(),
            matches: per_seed.len(),
            high_wins: gd.iter().filter(|&&d| d > 0.0).count(),
            draws: gd.iter().filter(|&&d| d == 0.0).count(),
            high_losses: gd.iter().filter(|&&d| d < 0.0).count(),
            goal_diff_mean: mean(&gd).unwrap_or(0.0),
            goal_diff_sd: sample_var(&gd).map(f64::sqrt),
            shot_share_pct_mean: mean(&shot_shares),
            xg_share_pct_mean: mean(&xg_shares),
            goal_diff_high_home_mean: mean(&gd_side(true)),
            goal_diff_high_away_mean: mean(&gd_side(false)),
            per_seed,
        });
    }
    // Adjacent pairings first (by level), then the wider ones.
    out.sort_by_key(|p| {
        (
            p.format.clone(),
            level_of(&p.high) - level_of(&p.low),
            level_of(&p.low),
        )
    });
    out
}

fn parity(reports: &[ConfigReport]) -> Vec<ParityGroup> {
    let mut groups: BTreeMap<(String, i64, u32), Vec<&ConfigReport>> = BTreeMap::new();
    for r in reports {
        let c = &r.config;
        if c.home_autopilot == c.away_autopilot || c.home_difficulty != c.away_difficulty {
            continue;
        }
        groups
            .entry((c.format.label().to_string(), c.home_difficulty.level(), c.minutes))
            .or_default()
            .push(r);
    }
    let mut out = Vec::new();
    for ((format, level, minutes), rs) in groups {
        let metrics = PARITY_METRICS
            .iter()
            .map(|&k| {
                let (mut hv, mut cv) = (Vec::new(), Vec::new());
                let (mut ratio_home, mut ratio_away) = (None, None);
                for r in &rs {
                    let (hm, cm) = if r.config.home_autopilot {
                        (&r.mean_home, &r.mean_away)
                    } else {
                        (&r.mean_away, &r.mean_home)
                    };
                    let (h, c) = (hm.get(k).copied(), cm.get(k).copied());
                    if let Some(h) = h {
                        hv.push(h);
                    }
                    if let Some(c) = c {
                        cv.push(c);
                    }
                    let ratio = h.zip(c).and_then(|(h, c)| (c.abs() > 1e-12).then(|| h / c));
                    if r.config.home_autopilot {
                        ratio_home = ratio;
                    } else {
                        ratio_away = ratio;
                    }
                }
                let (human, cpu) = (mean(&hv), mean(&cv));
                ParityMetric {
                    metric: k.to_string(),
                    human,
                    cpu,
                    ratio: human.zip(cpu).and_then(|(h, c)| (c.abs() > 1e-12).then(|| h / c)),
                    ratio_human_home: ratio_home,
                    ratio_human_away: ratio_away,
                }
            })
            .collect();
        out.push(ParityGroup {
            format,
            level: CpuDifficulty::from_level(level).label().to_string(),
            minutes,
            configs: rs.iter().map(|r| r.id.clone()).collect(),
            metrics,
        });
    }
    out
}

fn flag(v: Option<f64>, lo: f64, hi: f64) -> String {
    match v {
        None => "n/a".into(),
        Some(x) if x < lo - 1e-9 => "low".into(),
        Some(x) if x > hi + 1e-9 => "high".into(),
        Some(_) => "ok".into(),
    }
}

fn bands(reports: &[ConfigReport]) -> Vec<BandCheck> {
    let mut out = Vec::new();
    for r in reports {
        let eleven = matches!(r.config.format, FormatKind::ElevenASide);
        for b in &BANDS {
            let [lo, hi] = if eleven { b.eleven } else { b.five };
            let home = (b.value)(&r.mean_home, r.config.minutes);
            let away = (b.value)(&r.mean_away, r.config.minutes);
            out.push(BandCheck {
                config_id: r.id.clone(),
                format: r.config.format.label().to_string(),
                band: b.key.to_string(),
                lo,
                hi,
                home,
                away,
                home_flag: flag(home, lo, hi),
                away_flag: flag(away, lo, hi),
            });
        }
    }
    out
}

fn band_sources() -> Vec<BandSource> {
    BANDS
        .iter()
        .map(|b| BandSource {
            band: b.key.to_string(),
            unit: b.unit.to_string(),
            five: b.five,
            eleven: b.eleven,
            source: b.source.to_string(),
        })
        .collect()
}

/// All round-6 summaries that apply to `reports` (which must carry their per-seed data for the
/// level noise and the ladder's per-seed rows).
pub fn summarize(reports: &[ConfigReport]) -> Summaries {
    Summaries {
        levels: level_distinctness(reports),
        ladder: ladder(reports),
        parity: parity(reports),
        bands: bands(reports),
        band_sources: band_sources(),
    }
}

fn opt(v: Option<f64>) -> String {
    v.map_or_else(|| "n/a".to_string(), fmt_num)
}

fn signed(v: Option<f64>) -> String {
    v.map_or_else(|| "n/a".to_string(), |x| format!("{x:+.2}"))
}

/// Markdown for the summaries (empty sections are skipped).
pub fn render_summaries(s: &Summaries) -> String {
    let mut out = String::new();
    for l in &s.levels {
        let _ = writeln!(
            out,
            "## Level distinctness: {} CPU vs CPU, same level both sides ({} min x {} seeds from {})\n",
            l.format, l.minutes, l.seeds, l.seed_base
        );
        if l.identical_levels.is_empty() {
            let _ = writeln!(out, "No two levels play an identical match.\n");
        } else {
            let pairs: Vec<String> = l.identical_levels.iter().map(|[a, b]| format!("{a} = {b}")).collect();
            let _ = writeln!(
                out,
                "Levels that play an identical match on every seed (same final hashes or identical metrics): **{}**.\n",
                pairs.join(", ")
            );
        }
        let _ = writeln!(
            out,
            "Distinguishable signature metrics (|{} - {}| >= {DISTINCT_Z} standard errors of the seed-to-seed noise): **{} of {}**.\n",
            l.levels.last().map_or("", String::as_str),
            l.levels.first().map_or("", String::as_str),
            l.distinguishable_count,
            l.metrics.len()
        );
        let steps: Vec<String> = l
            .step_distinct_counts
            .iter()
            .enumerate()
            .map(|(i, c)| format!("{} -> {}: **{c}**", l.levels[i], l.levels[i + 1]))
            .collect();
        let _ = writeln!(
            out,
            "Adjacent levels, signature metrics that differ by >= {DISTINCT_Z} standard errors of the two levels' seed noise: {}.\n",
            steps.join(", ")
        );
        let mut hdr = "| metric |".to_string();
        let mut sep = "|---|".to_string();
        for lv in &l.levels {
            let _ = write!(hdr, " {lv} |");
            sep.push_str("---:|");
        }
        let _ = writeln!(
            out,
            "{hdr} trend | top - bottom | seed SD | z | distinct | adjacent-step z |\n{sep}---|---:|---:|---:|---|---|"
        );
        for m in &l.metrics {
            let mut row = format!("| {} |", m.metric);
            for v in &m.per_level {
                let _ = write!(row, " {} |", opt(*v));
            }
            let _ = writeln!(
                out,
                "{row} {} | {} | {} | {} | {} | {} |",
                m.trend,
                signed(m.spread),
                opt(m.seed_sd),
                m.z.map_or_else(|| "n/a".to_string(), |z| format!("{z:+.1}")),
                if m.distinguishable { "**yes**" } else { "no" },
                m.step_z
                    .iter()
                    .zip(&m.step_distinct)
                    .map(|(z, d)| {
                        let v = z.map_or_else(|| "n/a".to_string(), |z| format!("{z:+.1}"));
                        if *d {
                            format!("**{v}**")
                        } else {
                            v
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" / ")
            );
        }
        out.push('\n');
    }
    if !s.ladder.is_empty() {
        let _ = writeln!(
            out,
            "## Difficulty ladder: CPU vs CPU at different levels, higher level's point of view\n\nBoth orientations (higher level at home and away) are pooled, so home advantage cancels.\n"
        );
        let _ = writeln!(
            out,
            "| format | higher vs lower | matches | W-D-L (higher) | goal diff mean (SD) | GD higher at home / away | shot share % | xG share % |\n|---|---|---:|---|---:|---|---:|---:|"
        );
        for p in &s.ladder {
            let _ = writeln!(
                out,
                "| {} | {} vs {} | {} | {}-{}-{} | {} ({}) | {} / {} | {} | {} |",
                p.format,
                p.high,
                p.low,
                p.matches,
                p.high_wins,
                p.draws,
                p.high_losses,
                format_args!("{:+.2}", p.goal_diff_mean),
                opt(p.goal_diff_sd),
                signed(p.goal_diff_high_home_mean),
                signed(p.goal_diff_high_away_mean),
                opt(p.shot_share_pct_mean),
                opt(p.xg_share_pct_mean)
            );
        }
        let _ = writeln!(out, "\nPer seed (higher level first; H = higher level at home):\n");
        let _ = writeln!(
            out,
            "| format | pairing | seed | higher at | score (higher-lower) | shots | xG | shot share % | xG share % |\n|---|---|---:|---|---|---|---|---:|---:|"
        );
        for p in &s.ladder {
            for q in &p.per_seed {
                let _ = writeln!(
                    out,
                    "| {} | {} vs {} | {} | {} | {}-{} | {}-{} | {:.2}-{:.2} | {} | {} |",
                    p.format,
                    p.high,
                    p.low,
                    q.seed,
                    if q.high_home { "H" } else { "A" },
                    q.goals_high,
                    q.goals_low,
                    fmt_num(q.shots_high),
                    fmt_num(q.shots_low),
                    q.xg_high,
                    q.xg_low,
                    opt(q.shot_share_pct),
                    opt(q.xg_share_pct)
                );
            }
        }
        out.push('\n');
    }
    for g in &s.parity {
        let _ = writeln!(
            out,
            "## Human-path parity: {} {}, auto-piloted side vs CPU side ({} min; configs {})\n",
            g.format,
            g.level,
            g.minutes,
            g.configs.join(", ")
        );
        let _ = writeln!(
            out,
            "Ratio = human-path side / CPU side (1 = parity), pooled over the orientations present.\n\n| metric | human-path side | CPU side | ratio | ratio, human at home | ratio, human away |\n|---|---:|---:|---:|---:|---:|"
        );
        for m in &g.metrics {
            let _ = writeln!(
                out,
                "| {} | {} | {} | **{}** | {} | {} |",
                m.metric,
                opt(m.human),
                opt(m.cpu),
                opt(m.ratio),
                opt(m.ratio_human_home),
                opt(m.ratio_human_away)
            );
        }
        out.push('\n');
    }
    if !s.bands.is_empty() {
        let _ = writeln!(out, "## Reference bands (per team)\n");
        let _ = writeln!(out, "| band | unit | 5v5 | 11v11 | source |\n|---|---|---|---|---|");
        for b in &s.band_sources {
            let _ = writeln!(
                out,
                "| {} | {} | {}-{} | {}-{} | {} |",
                b.band,
                b.unit,
                fmt_num(b.five[0]),
                fmt_num(b.five[1]),
                fmt_num(b.eleven[0]),
                fmt_num(b.eleven[1]),
                b.source
            );
        }
        let _ = writeln!(
            out,
            "\nValues are home / away seed means; `low` / `high` mark a value outside the band for the config's format.\n"
        );
        let mut by_config: BTreeMap<&str, Vec<&BandCheck>> = BTreeMap::new();
        let mut order: Vec<&str> = Vec::new();
        for c in &s.bands {
            if !by_config.contains_key(c.config_id.as_str()) {
                order.push(&c.config_id);
            }
            by_config.entry(&c.config_id).or_default().push(c);
        }
        let mut hdr = "| config |".to_string();
        let mut sep = "|---|".to_string();
        for b in &s.band_sources {
            let _ = write!(hdr, " {} |", b.band);
            sep.push_str("---|");
        }
        let _ = writeln!(out, "{hdr}\n{sep}");
        let cell = |v: Option<f64>, f: &str| {
            let v = opt(v);
            if f == "ok" || f == "n/a" {
                v
            } else {
                format!("{v} **{f}**")
            }
        };
        for id in order {
            let mut row = format!("| {id} |");
            for c in &by_config[id] {
                let _ = write!(
                    row,
                    " {} / {} |",
                    cell(c.home, &c.home_flag),
                    cell(c.away, &c.away_flag)
                );
            }
            let _ = writeln!(out, "{row}");
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analytics::AnalyzeConfig;

    fn cfg(f: FormatKind, h: CpuDifficulty, a: CpuDifficulty, hap: bool, aap: bool) -> AnalyzeConfig {
        AnalyzeConfig {
            format: f,
            seeds: 2,
            seed_base: 1,
            minutes: 10,
            home_difficulty: h,
            away_difficulty: a,
            home_autopilot: hap,
            away_autopilot: aap,
        }
    }

    fn seed(seed: u64, score: [u16; 2], home: &[(&str, f64)], away: &[(&str, f64)]) -> SeedReport {
        let m = |kv: &[(&str, f64)]| kv.iter().map(|(k, v)| ((*k).to_string(), *v)).collect::<Metrics>();
        SeedReport {
            seed,
            final_hash_hex: format!("{seed:016x}{}{}", score[0], score[1]),
            ticks_simulated: 0,
            finished: true,
            score,
            match_metrics: Metrics::new(),
            home: m(home),
            away: m(away),
            gk_scenario_field: None,
            gk_scenario_ticks: [BTreeMap::new(), BTreeMap::new()],
        }
    }

    fn report(c: AnalyzeConfig, per_seed: Vec<SeedReport>) -> ConfigReport {
        let mean_of = |f: fn(&SeedReport) -> &Metrics| {
            let mut acc: BTreeMap<String, (f64, u32)> = BTreeMap::new();
            for s in &per_seed {
                for (k, v) in f(s) {
                    let e = acc.entry(k.clone()).or_insert((0.0, 0));
                    e.0 += v;
                    e.1 += 1;
                }
            }
            acc.into_iter().map(|(k, (s, n))| (k, s / f64::from(n))).collect::<Metrics>()
        };
        let mean_home = mean_of(|s| &s.home);
        let mean_away = mean_of(|s| &s.away);
        ConfigReport {
            id: c.id(),
            label: c.label(),
            command: c.command_line(),
            gameplay_version: String::new(),
            final_hashes: per_seed.iter().map(|s| s.final_hash_hex.clone()).collect(),
            mean_match: Metrics::new(),
            mean_teams: mean_home.clone(),
            mean_home,
            mean_away,
            per_seed,
            config: c,
        }
    }

    #[test]
    fn trend_classification() {
        assert_eq!(trend(&[Some(1.0), Some(1.0), Some(1.0)]), "flat");
        assert_eq!(trend(&[Some(1.0), Some(1.0), Some(2.0)]), "increasing (with ties)");
        assert_eq!(trend(&[Some(1.0), Some(2.0), Some(3.0)]), "increasing");
        assert_eq!(trend(&[Some(3.0), Some(2.0), None, Some(1.0)]), "decreasing");
        assert_eq!(trend(&[Some(1.0), Some(3.0), Some(2.0)]), "non-monotone");
        assert_eq!(trend(&[Some(1.0), None, None]), "incomplete");
    }

    #[test]
    fn levels_ladder_parity_and_bands() {
        use CpuDifficulty::*;
        let f = FormatKind::FiveASide;
        let k = "def.tackles_won_per_10min";
        // Same-level runs: amateur and semi_pro identical, a clear rise to legendary.
        let lv = |d: CpuDifficulty, base: f64| {
            let mut r = report(
                cfg(f, d, d, false, false),
                vec![
                    seed(1, [1, 1], &[(k, base), ("match.shots", 10.0)], &[(k, base + 0.2), ("match.shots", 9.0)]),
                    seed(2, [0, 2], &[(k, base + 0.4), ("match.shots", 11.0)], &[(k, base), ("match.shots", 8.0)]),
                ],
            );
            // Levels with the same base play "the same match".
            r.final_hashes = vec![format!("{base}")];
            r
        };
        let mut reports = vec![lv(Amateur, 1.0), lv(SemiPro, 1.0), lv(Professional, 3.0), lv(WorldClass, 5.0), lv(Legendary, 9.0)];
        // Ladder: legendary vs amateur in both orientations.
        reports.push(report(
            cfg(f, Legendary, Amateur, false, false),
            vec![seed(1, [3, 1], &[("match.shots", 12.0), ("shot.xg", 2.0)], &[("match.shots", 4.0), ("shot.xg", 0.5)])],
        ));
        reports.push(report(
            cfg(f, Amateur, Legendary, false, false),
            vec![seed(1, [2, 2], &[("match.shots", 6.0), ("shot.xg", 1.0)], &[("match.shots", 6.0), ("shot.xg", 1.0)])],
        ));
        // Parity: autopilot at home, then away.
        reports.push(report(
            cfg(f, WorldClass, WorldClass, true, false),
            vec![seed(1, [2, 0], &[("match.shots", 20.0)], &[("match.shots", 10.0)])],
        ));
        reports.push(report(
            cfg(f, WorldClass, WorldClass, false, true),
            vec![seed(1, [0, 1], &[("match.shots", 10.0)], &[("match.shots", 30.0)])],
        ));
        let s = summarize(&reports);

        assert_eq!(s.levels.len(), 1);
        let l = &s.levels[0];
        assert_eq!(l.levels, ["amateur", "semi_pro", "professional", "world_class", "legendary"]);
        assert_eq!(l.identical_levels, [["amateur".to_string(), "semi_pro".to_string()]]);
        let m = l.metrics.iter().find(|m| m.metric == k).expect("metric row");
        assert_eq!(m.trend, "increasing (with ties)");
        // Per-seed teams means: base + 0.1 and base + 0.2 -> level mean base + 0.15.
        assert!((m.per_level[0].unwrap() - 1.15).abs() < 1e-9);
        assert!((m.spread.unwrap() - 8.0).abs() < 1e-9);
        // Within-level sample SD of (b+0.1, b+0.2) is 0.0707; z = 8 / (0.0707 * 1) >> 2.
        assert!(m.distinguishable && m.z.unwrap() > 50.0);
        // Amateur -> semi_pro is no step; every other step is many standard errors.
        assert_eq!(m.step_distinct, [false, true, true, true]);
        assert_eq!(m.step_z[0], Some(0.0));
        assert_eq!(l.step_distinct_counts[0], 0);
        let shots = l.metrics.iter().find(|m| m.metric == "shot.per_10min").expect("row");
        assert!(!shots.distinguishable && shots.trend == "incomplete");

        assert_eq!(s.ladder.len(), 1);
        let p = &s.ladder[0];
        assert_eq!((p.high.as_str(), p.low.as_str(), p.matches), ("legendary", "amateur", 2));
        assert_eq!((p.high_wins, p.draws, p.high_losses), (1, 1, 0));
        assert!((p.goal_diff_mean - 1.0).abs() < 1e-9);
        assert_eq!(p.goal_diff_high_home_mean, Some(2.0));
        assert_eq!(p.goal_diff_high_away_mean, Some(0.0));
        // Shot shares 75% (12 of 16) and 50%; xG shares 80% and 50%.
        assert!((p.shot_share_pct_mean.unwrap() - 62.5).abs() < 1e-9);
        assert!((p.xg_share_pct_mean.unwrap() - 65.0).abs() < 1e-9);

        assert_eq!(s.parity.len(), 1);
        let g = &s.parity[0];
        assert_eq!(g.level, "world_class");
        let sh = g.metrics.iter().find(|m| m.metric == "match.shots").expect("shots");
        assert_eq!((sh.human, sh.cpu), (Some(25.0), Some(10.0)));
        assert_eq!((sh.ratio, sh.ratio_human_home, sh.ratio_human_away), (Some(2.5), Some(2.0), Some(3.0)));

        // Bands: 5v5 shots band 8-12 per 10-minute match.
        let b = s
            .bands
            .iter()
            .find(|b| b.band == "shots_per_team_per_10min" && b.config_id == reports[7].id)
            .expect("band row");
        assert_eq!((b.home_flag.as_str(), b.away_flag.as_str()), ("high", "ok"));
        let md = render_summaries(&s);
        for h in ["## Level distinctness", "## Difficulty ladder", "## Human-path parity", "## Reference bands"] {
            assert!(md.contains(h), "missing {h}");
        }
    }
}
