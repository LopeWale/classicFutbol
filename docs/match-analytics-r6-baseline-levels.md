# Match analytics: round-6 baseline, preset `levels`

Round-6 baseline at commit `11c87ab` (gameplay identical to the PR #28 head), 3 seeds x 10-minute matches from seed 1, per team. Overall summary, files and how to rerun: `docs/match-analytics-r6-baseline-summary.md`. Data: `docs/match-analytics-r6-baseline-levels.json`.

**Summary.** CPU vs CPU at the same level on both sides, all five levels, both formats. Three levels exist in play: Semi-Pro plays the identical match to Amateur and Legendary to World Class (same final hashes, expected at `11c87ab`). Amateur to Professional differs in 15 (5v5) and 16 (11v11) of 24 signature metrics (no through or lofted passes, shorter and safer passing, slower closing down, 16.3 goals per team in 5v5); Professional to World Class in 6 (5v5) and 2 (11v11), about chance level in 11v11.

Preset: `levels`

## Level distinctness: 11v11 CPU vs CPU, same level both sides (10 min x 3 seeds from 1)

Levels that play an identical match on every seed (same final hashes or identical metrics): **amateur = semi_pro, world_class = legendary**.

Distinguishable signature metrics (|legendary - amateur| >= 2 standard errors of the seed-to-seed noise): **18 of 24**.

Adjacent levels, signature metrics that differ by >= 2 standard errors of the two levels' seed noise: amateur -> semi_pro: **0**, semi_pro -> professional: **16**, professional -> world_class: **2**, world_class -> legendary: **0**.

| metric | amateur | semi_pro | professional | world_class | legendary | trend | top - bottom | seed SD | z | distinct | adjacent-step z |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|---|
| def.tackle_attempts_per_10min | 6.82 | 6.82 | 4.50 | 7.66 | 7.66 | non-monotone | +0.84 | 2.58 | +0.4 | no | +0.0 / -1.1 / +1.7 / +0.0 |
| def.tackles_won_per_10min | 4.33 | 4.33 | 2.50 | 5.50 | 5.50 | non-monotone | +1.17 | 1.57 | +0.9 | no | +0.0 / -1.4 / **+2.6** / +0.0 |
| def.interceptions_per_10min | 10.15 | 10.15 | 22.33 | 21.33 | 21.33 | non-monotone | +11.18 | 1.17 | +11.7 | **yes** | +0.0 / **+13.0** / -1.3 / +0.0 |
| press.closing_down_mean_s | 0.57 | 0.57 | 0.38 | 0.45 | 0.45 | non-monotone | -0.13 | 0.06 | -2.4 | **yes** | +0.0 / **-3.1** / +1.0 / +0.0 |
| press.closing_down_median_s | 0.29 | 0.29 | 0.08 | 0.10 | 0.10 | non-monotone | -0.20 | 0.06 | -4.3 | **yes** | +0.0 / **-4.6** / +0.3 / +0.0 |
| press.closing_down_unpressed_pct | 51.33 | 51.33 | 60.79 | 68.00 | 68.00 | increasing (with ties) | +16.67 | 2.96 | +6.9 | **yes** | +0.0 / **+5.2** / **+2.9** / +0.0 |
| press.pressure_share_pct | 35.69 | 35.69 | 20.33 | 17.79 | 17.79 | decreasing (with ties) | -17.90 | 3.10 | -7.1 | **yes** | +0.0 / **-5.6** / -1.4 / +0.0 |
| pass.attempts_per_10min | 119.3 | 119.3 | 132.5 | 144.5 | 144.5 | increasing (with ties) | +25.13 | 10.52 | +2.9 | **yes** | +0.0 / +1.9 / +1.8 / +0.0 |
| pass.through_share_pct | 0 | 0 | 38.03 | 32.44 | 32.44 | non-monotone | +32.44 | 3.60 | +11.0 | **yes** | n/a / **+24.7** / -1.6 / +0.0 |
| pass.lofted_share_pct | 0.42 | 0.42 | 26.49 | 23.87 | 23.87 | non-monotone | +23.46 | 2.67 | +10.8 | **yes** | +0.0 / **+21.4** / -1.0 / +0.0 |
| pass.switch_share_pct | 0 | 0 | 1.17 | 1.23 | 1.23 | increasing (with ties) | +1.23 | 0.54 | +2.8 | **yes** | n/a / **+2.9** / +0.1 / +0.0 |
| pass.forward_share_pct | 70.39 | 70.39 | 65.31 | 65.95 | 65.95 | non-monotone | -4.43 | 2.03 | -2.7 | **yes** | +0.0 / **-3.1** / +0.4 / +0.0 |
| pass.mean_length_m | 12.63 | 12.63 | 16.95 | 16.65 | 16.65 | non-monotone | +4.01 | 0.40 | +12.4 | **yes** | +0.0 / **+14.2** / -1.0 / +0.0 |
| pass.completion_pct | 91.13 | 91.13 | 78.82 | 78.29 | 78.29 | decreasing (with ties) | -12.85 | 1.68 | -9.3 | **yes** | +0.0 / **-9.6** / -0.5 / +0.0 |
| shot.per_10min | 22.80 | 22.80 | 11.33 | 9.00 | 9.00 | decreasing (with ties) | -13.81 | 2.28 | -7.4 | **yes** | +0.0 / **-6.0** / -1.3 / +0.0 |
| shot.sot_pct | 78.45 | 78.45 | 64.89 | 65.09 | 65.09 | non-monotone | -13.36 | 13.68 | -1.2 | no | +0.0 / -0.9 / +0.0 / +0.0 |
| shot.xg_per_shot | 0.12 | 0.12 | 0.08 | 0.07 | 0.07 | decreasing (with ties) | -0.04 | 0.01 | -3.7 | **yes** | +0.0 / **-3.2** / -0.8 / +0.0 |
| shot.goals_per_shot | 0.20 | 0.20 | 0.06 | 0.01 | 0.01 | decreasing (with ties) | -0.19 | 0.04 | -5.6 | **yes** | +0.0 / **-3.2** / -1.2 / +0.0 |
| punish.high_turnovers_won_per_10min | 7.49 | 7.49 | 5.33 | 4.50 | 4.50 | decreasing (with ties) | -2.99 | 1.52 | -2.4 | **yes** | +0.0 / -1.4 / -0.7 / +0.0 |
| punish.shot_pct_of_high_turnovers | 80.54 | 80.54 | 41.06 | 35 | 35 | decreasing (with ties) | -45.54 | 16.95 | -3.3 | **yes** | +0.0 / **-10.2** / -0.4 / +0.0 |
| trans.counterpress_pct | 36.82 | 36.82 | 40.41 | 46.13 | 46.13 | increasing (with ties) | +9.31 | 6.70 | +1.7 | no | +0.0 / +0.6 / +1.2 / +0.0 |
| ref.fouls_per_10min | 0 | 0 | 0.17 | 0.17 | 0.17 | non-monotone | +0.17 | 0.22 | +0.9 | no | n/a / +1.0 / -0.0 / +0.0 |
| contact.episodes_per_10min | 101.9 | 101.9 | 107.6 | 105.3 | 105.3 | non-monotone | +3.44 | 10.55 | +0.4 | no | +0.0 / +0.7 / -0.3 / +0.0 |
| match.goals | 4.83 | 4.83 | 0.50 | 0.17 | 0.17 | decreasing (with ties) | -4.67 | 0.85 | -6.8 | **yes** | +0.0 / **-5.5** / -1.0 / +0.0 |

## Level distinctness: 5v5 CPU vs CPU, same level both sides (10 min x 3 seeds from 1)

Levels that play an identical match on every seed (same final hashes or identical metrics): **amateur = semi_pro, world_class = legendary**.

Distinguishable signature metrics (|legendary - amateur| >= 2 standard errors of the seed-to-seed noise): **14 of 24**.

Adjacent levels, signature metrics that differ by >= 2 standard errors of the two levels' seed noise: amateur -> semi_pro: **0**, semi_pro -> professional: **15**, professional -> world_class: **6**, world_class -> legendary: **0**.

| metric | amateur | semi_pro | professional | world_class | legendary | trend | top - bottom | seed SD | z | distinct | adjacent-step z |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|---|
| def.tackle_attempts_per_10min | 6.83 | 6.83 | 4.50 | 8.00 | 8.00 | non-monotone | +1.17 | 2.96 | +0.5 | no | +0.0 / **-3.5** / +1.3 / +0.0 |
| def.tackles_won_per_10min | 4.00 | 4.00 | 1.50 | 5.17 | 5.17 | non-monotone | +1.17 | 1.84 | +0.8 | no | +0.0 / **-3.1** / **+2.4** / +0.0 |
| def.interceptions_per_10min | 8.50 | 8.50 | 12.67 | 11.83 | 11.83 | non-monotone | +3.33 | 2.71 | +1.5 | no | +0.0 / +1.7 / -0.5 / +0.0 |
| press.closing_down_mean_s | 0.57 | 0.57 | 0.48 | 0.37 | 0.37 | decreasing (with ties) | -0.20 | 0.05 | -5.1 | **yes** | +0.0 / -1.9 / **-3.0** / +0.0 |
| press.closing_down_median_s | 0.38 | 0.38 | 0.24 | 0.18 | 0.18 | decreasing (with ties) | -0.20 | 0.07 | -3.5 | **yes** | +0.0 / -2.0 / -1.3 / +0.0 |
| press.closing_down_unpressed_pct | 47.00 | 47.00 | 55.15 | 63.52 | 63.52 | increasing (with ties) | +16.52 | 2.64 | +7.7 | **yes** | +0.0 / **+3.5** / **+3.8** / +0.0 |
| press.pressure_share_pct | 32.61 | 32.61 | 23.53 | 18.29 | 18.29 | decreasing (with ties) | -14.31 | 1.91 | -9.2 | **yes** | +0.0 / **-4.1** / **-2.8** / +0.0 |
| pass.attempts_per_10min | 114.3 | 114.3 | 140.7 | 161.8 | 161.8 | increasing (with ties) | +47.52 | 8.41 | +6.9 | **yes** | +0.0 / **+3.9** / **+2.7** / +0.0 |
| pass.through_share_pct | 0 | 0 | 46.57 | 43.25 | 43.25 | non-monotone | +43.25 | 1.93 | +27.5 | **yes** | n/a / **+21.2** / -1.4 / +0.0 |
| pass.lofted_share_pct | 1.61 | 1.61 | 13.66 | 11.27 | 11.27 | non-monotone | +9.66 | 1.60 | +7.4 | **yes** | +0.0 / **+9.7** / -1.4 / +0.0 |
| pass.switch_share_pct | 0.45 | 0.45 | 5.81 | 5.75 | 5.75 | non-monotone | +5.30 | 0.92 | +7.0 | **yes** | +0.0 / **+5.4** / -0.1 / +0.0 |
| pass.forward_share_pct | 66.41 | 66.41 | 65.17 | 64.76 | 64.76 | decreasing (with ties) | -1.65 | 3.19 | -0.6 | no | +0.0 / -0.5 / -0.2 / +0.0 |
| pass.mean_length_m | 9.26 | 9.26 | 13.39 | 13.70 | 13.70 | increasing (with ties) | +4.44 | 0.34 | +16.0 | **yes** | +0.0 / **+15.3** / +1.0 / +0.0 |
| pass.completion_pct | 92.02 | 92.02 | 87.13 | 87.81 | 87.81 | non-monotone | -4.22 | 2.35 | -2.2 | **yes** | +0.0 / **-2.5** / +0.4 / +0.0 |
| shot.per_10min | 38.15 | 38.15 | 27.17 | 25.49 | 25.49 | decreasing (with ties) | -12.65 | 1.52 | -10.2 | **yes** | +0.0 / **-6.9** / -1.4 / +0.0 |
| shot.sot_pct | 83.08 | 83.08 | 79.01 | 83.86 | 83.86 | non-monotone | +0.78 | 2.67 | +0.4 | no | +0.0 / -1.6 / **+2.2** / +0.0 |
| shot.xg_per_shot | 0.17 | 0.17 | 0.14 | 0.13 | 0.13 | decreasing (with ties) | -0.04 | 0.01 | -5.8 | **yes** | +0.0 / **-2.9** / -1.0 / +0.0 |
| shot.goals_per_shot | 0.43 | 0.43 | 0.05 | 0.07 | 0.07 | non-monotone | -0.36 | 0.03 | -14.7 | **yes** | +0.0 / **-12.9** / +0.6 / +0.0 |
| punish.high_turnovers_won_per_10min | 5.33 | 5.33 | 4.50 | 4.50 | 4.50 | decreasing (with ties) | -0.83 | 1.93 | -0.5 | no | +0.0 / -0.5 / -0.0 / +0.0 |
| punish.shot_pct_of_high_turnovers | 97.62 | 97.62 | 63.43 | 81.94 | 81.94 | non-monotone | -15.67 | 15.00 | -1.3 | no | +0.0 / **-2.5** / +1.1 / +0.0 |
| trans.counterpress_pct | 31.37 | 31.37 | 33.64 | 30.02 | 30.02 | non-monotone | -1.35 | 7.36 | -0.2 | no | +0.0 / +0.3 / -0.9 / +0.0 |
| ref.fouls_per_10min | 0 | 0 | 0 | 0.17 | 0.17 | increasing (with ties) | +0.17 | 0.18 | +1.1 | no | n/a / n/a / +1.0 / +0.0 |
| contact.episodes_per_10min | 99.95 | 99.95 | 104.0 | 97.31 | 97.31 | non-monotone | -2.64 | 9.29 | -0.3 | no | +0.0 / +0.5 / -0.8 / +0.0 |
| match.goals | 16.33 | 16.33 | 1.33 | 1.83 | 1.83 | non-monotone | -14.50 | 1.04 | -17.1 | **yes** | +0.0 / **-14.6** / +0.6 / +0.0 |

## Reference bands (per team)

| band | unit | 5v5 | 11v11 | source |
|---|---|---|---|---|
| shots_per_team_per_10min | shots per team per 10-minute match | 8-12 | 4-7 | reports/FIFA keeper recovery contact and flow.md, match-flow table ('A FIFA match at 10 minutes'): 11v11 4-7 shots per team per 10-minute match, scaled from FIFA 11 / FIFA 14 community match facts and the FIFA 16 product.ini adaptive-difficulty shot thresholds (6-14 shots per match); 5v5 8-12, futsal-anchored: 40.3 attempts per team per 40 minutes at the 2024 FIFA Futsal World Cup (Baek and Moon 2026, J. Sport and Applied Science 10(3)) = 10.1 per 10 minutes, scaled linearly. |
| sot_pct | % of shots on target | 40-50 | 45-55 | Same table: FIFA's on-target share is about 50% (FIFA 14 Career CPU 52%, Operation Sports); real football 33.7% over 9,545 league games (StatPair); 5v5 40-50% against futsal's 35.3% (Baek and Moon 2026). |
| fouls_per_team_per_10min | Foul events per team per 10-minute match | 0.30-2 | 0.30-2 | FIFA 17 CPU-vs-CPU test with 15-minute halves: 1-6 fouls per team (research_notes/Football laws and FIFA engine design/fifa_controls_and_difficulty.md), scaled to a 10-minute match = 0.33-2.0. Cross-checks: Premier League 10.1-11.1 fouls per team per 90 minutes (laws_contact_fouls_and_goalkeeper.md section 8) = 1.1-1.2 per 10 real minutes; 5v5: futsal 11.5-14 fouls per 40-minute match (UEFA Futsal Euro 2016: 230 in 20 matches, Goral 2018, J. Education and Training Studies 6(10); 2016 FIFA Futsal World Cup: 14 per game, FutsalFeed) = 1.4-1.75 per team per 10 minutes, inside the same band. |
| yellows_per_team_per_10min | yellow cards per team per 10-minute match | 0.05-0.40 | 0.05-0.37 | The foul band divided by 5.4-6.8 fouls per yellow (Bundesliga to Serie A 2025/26, Sportingpedia; Premier League 21.6 / 3.83 = 5.6, StatPair), both in laws_contact_fouls_and_goalkeeper.md section 8. Cross-checks: Premier League 1.9-2.1 yellows per team per 90 minutes = 0.21-0.23 per 10 real minutes; futsal 2.9 yellows per 40-minute match (2016 FIFA Futsal World Cup, FutsalFeed) = 0.36 per team per 10 minutes. With 3 seeds x 10 minutes a 0 is often sampling noise. |
| reds_per_team_per_10min | red cards per team per 10-minute match | 0-0.10 | 0-0.10 | Premier League 0.12-0.19 reds per match (0.06-0.1 per team; laws_contact_fouls_and_goalkeeper.md section 8); futsal 0.2 per 40-minute match (FutsalFeed). Upper bound only. |
| pass_completion_pct | % of open-play passes completed (pass.completion_pct) | 79-90 | 78-91 | 11v11: Premier League 78.8-83.7% per season 2016/17-2025/26 (Opta Analyst, premierleague.com, 24 Sep 2025) up to FIFA 17 CPU-vs-CPU default sliders 87-91% (a realistic-slider set averaged 81%, range 68-88%; fifa_controls_and_difficulty.md). 5v5: futsal 84.58 +- 5.09% (Baek and Moon 2026). |

Values are home / away seed means; `low` / `high` mark a value outside the band for the config's format.

| config | shots_per_team_per_10min | sot_pct | fouls_per_team_per_10min | yellows_per_team_per_10min | reds_per_team_per_10min | pass_completion_pct |
|---|---|---|---|---|---|---|
| 5v5_amateur_vs_amateur_10min_3x1 | 35.67 **high** / 40.67 **high** | 83.11 **high** / 83.04 **high** | 0 **low** / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 90.63 **high** / 93.41 **high** |
| 5v5_semi_pro_vs_semi_pro_10min_3x1 | 35.67 **high** / 40.67 **high** | 83.11 **high** / 83.04 **high** | 0 **low** / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 90.63 **high** / 93.41 **high** |
| 5v5_professional_vs_professional_10min_3x1 | 29.33 **high** / 25 **high** | 77.23 **high** / 80.78 **high** | 0 **low** / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 88.45 / 85.82 |
| 5v5_world_class_vs_world_class_10min_3x1 | 24 **high** / 27 **high** | 84.93 **high** / 82.79 **high** | 0.33 / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 88.65 / 86.96 |
| 5v5_legendary_vs_legendary_10min_3x1 | 24 **high** / 27 **high** | 84.93 **high** / 82.79 **high** | 0.33 / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 88.65 / 86.96 |
| 11v11_amateur_vs_amateur_10min_3x1 | 25.33 **high** / 20.33 **high** | 74.14 **high** / 82.76 **high** | 0 **low** / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 93.01 **high** / 89.25 |
| 11v11_semi_pro_vs_semi_pro_10min_3x1 | 25.33 **high** / 20.33 **high** | 74.14 **high** / 82.76 **high** | 0 **low** / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 93.01 **high** / 89.25 |
| 11v11_professional_vs_professional_10min_3x1 | 9 **high** / 13.67 **high** | 60.83 **high** / 68.94 **high** | 0.33 / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 77.99 **low** / 79.66 |
| 11v11_world_class_vs_world_class_10min_3x1 | 7.33 **high** / 10.67 **high** | 54.76 / 75.42 **high** | 0.33 / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 77.94 **low** / 78.64 |
| 11v11_legendary_vs_legendary_10min_3x1 | 7.33 **high** / 10.67 **high** | 54.76 / 75.42 **high** | 0.33 / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 77.94 **low** / 78.64 |

## 5v5 amateur vs amateur (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `2f9f4f164f1bdd51` | |
| 2 | `5853e1094e60b53a` | |
| 3 | `a9cf3306d032e282` | |

Match meta (mean over seeds): goals_total = 32.67, open_play_minutes = 10.01, open_play_pct_of_ticks = 75.92, shots_total = 76.33, ticks_simulated = 47451

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 14 | 18.67 | **16.33** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 91.83 | 93.98 | **92.91** |
| possession_pct | 46.21 | 53.79 | **50** |
| shots | 35.67 | 40.67 | **38.17** |
| shots_on_target | 29.67 | 33.67 | **31.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 35.67 | 40.67 | **38.17** |
| goals_per_shot | 0.40 | 0.46 | **0.43** |
| mean_distance_m | 12.00 | 11.72 | **11.86** |
| outside_box_pct | 41.67 | 37.60 | **39.63** |
| penalties | 0 | 0 | **0** |
| per_10min | 35.65 | 40.65 | **38.15** |
| sot_pct | 83.11 | 83.04 | **83.08** |
| xg | 5.99 | 7.24 | **6.61** |
| xg_per_10min | 5.98 | 7.23 | **6.61** |
| xg_per_shot | 0.17 | 0.18 | **0.17** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 111.6 | 116.9 | **114.3** |
| clearances_per_10min | 1.33 | 1.33 | **1.33** |
| completion.ground_pct | 91.68 | 94.79 | **93.23** |
| completion.lofted_pct | 16.67 | 33.33 | **25** |
| completion.switch_pct | 50 | 100 | **75** |
| completion_pct | 90.63 | 93.41 | **92.02** |
| forward_share_pct | 66.68 | 66.14 | **66.41** |
| ground_share_pct | 98.53 | 98.25 | **98.39** |
| intercepted_pct | 8.47 | 6.29 | **7.38** |
| lofted_share_pct | 1.47 | 1.75 | **1.61** |
| mean_length_m | 9.05 | 9.47 | **9.26** |
| restart_passes_per_10min | 25.99 | 26.32 | **26.15** |
| switch_share_pct | 0.62 | 0.28 | **0.45** |
| through_share_pct | 0 | 0 | **0** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 7.33 | 10.33 | **8.83** |
| interceptions_per_10min | 7.33 | 9.66 | **8.50** |
| tackle_attempts_per_10min | 7.66 | 6.00 | **6.83** |
| tackle_success_pct | 50 | 69.44 | **59.72** |
| tackles_won_per_10min | 4.00 | 4.00 | **4.00** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.61 | 0.52 | **0.57** |
| closing_down_median_s | 0.39 | 0.37 | **0.38** |
| closing_down_unpressed_pct | 44.31 | 49.69 | **47.00** |
| pressure_share_pct | 32.17 | 33.04 | **32.61** |
| receptions_per_10min | 156.3 | 149.9 | **153.1** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 30.95 | 54.72 | **42.84** |
| goals_within_10s_per_10min | 2.33 | 2.67 | **2.50** |
| high_turnovers_won_per_10min | 5.33 | 5.33 | **5.33** |
| shot_pct_of_high_turnovers | 95.24 | 100 | **97.62** |
| shots_within_10s_per_10min | 5.99 | 5.33 | **5.66** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0 | **0** |
| fouls | 0 | 0 | **0** |
| fouls.challenge_per_10min | 0 | 0 | **0** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 19.66 | 17.99 | **18.82** |
| controlled_player_episodes_per_10min | 56.30 | 51.64 | **53.97** |
| episodes_per_10min | 99.95 | 99.95 | **99.95** |
| initiated_per_10min | 54.30 | 45.64 | **49.97** |
| off_ball_episodes_per_10min | 62.30 | 62.30 | **62.30** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 7.14 | 35.56 | **21.35** |
| catches | 1.33 | 6 | **3.67** |
| claims_non_save | 0.33 | 0.67 | **0.50** |
| dive.count | 25.33 | 22 | **23.67** |
| dive.down_max_ticks | 29.67 | 30 | **29.83** |
| dive.down_mean_ticks | 19.74 | 20.90 | **20.32** |
| dive.duration_max_ticks | 37.67 | 38 | **37.83** |
| dive.duration_mean_ticks | 23.66 | 25.53 | **24.59** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 38.83 | 36.25 | **37.54** |
| dive.live_ball_down.airborne_ticks_per_10min | 299.9 | 241.9 | **270.9** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 320.5 | 252.2 | **286.4** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 77.98 | 46.64 | **62.31** |
| dive.live_ball_down_ticks | 398.7 | 299 | **348.8** |
| dive.live_ball_down_ticks_per_10min | 398.5 | 298.8 | **348.7** |
| dive.per_10min | 25.32 | 21.99 | **23.65** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 50.73 | 54.14 | **52.44** |
| excursion_mean_s | 0 | 0.49 | **0.24** |
| excursions_gt1s_per_10min | 0 | 0.33 | **0.17** |
| gathers | 1.67 | 6.67 | **4.17** |
| goals_conceded | 18.67 | 14 | **16.33** |
| goals_conceded_gk_gt3m_off_line | 13.33 | 11 | **12.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.29 | 1.71 | **1.50** |
| hands.hold_mean_s | 1.58 | 1.37 | **1.47** |
| hands.holds | 1.67 | 6.33 | **4** |
| line_dist_at_conceded_shot_mean_m | 3.38 | 3.44 | **3.41** |
| line_dist_max_m | 5.34 | 6.48 | **5.91** |
| line_dist_mean_m | 3.05 | 3.09 | **3.07** |
| parries | 14 | 9.67 | **11.83** |
| parry_central_rest_pct | 5.59 | 0 | **2.80** |
| pct_outside_6yd | 0 | 0.15 | **0.07** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0.67 | **0.50** |
| rush_count | 0 | 1 | **0.50** |
| rush_per_10min | 0 | 1.00 | **0.50** |
| saves | 15.33 | 15.67 | **15.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 6.16 | 7.25 | **6.70** |
| attacking.anchor_dist_m.forward | 14.24 | 14.04 | **14.14** |
| attacking.anchor_dist_m.goalkeeper | 1.20 | 1.18 | **1.19** |
| attacking.anchor_dist_m.midfielder | 14.12 | 14.46 | **14.29** |
| attacking.anchor_dist_shape_m.defender | 6.44 | 6.57 | **6.50** |
| attacking.anchor_dist_shape_m.forward | 9.55 | 10.02 | **9.78** |
| attacking.anchor_dist_shape_m.midfielder | 8.73 | 8.72 | **8.72** |
| attacking.bbox_area_m2 | 347.0 | 315.6 | **331.3** |
| attacking.bbox_depth_m | 20.34 | 20.14 | **20.24** |
| attacking.bbox_width_m | 16.25 | 15.19 | **15.72** |
| attacking.length_m | 20.34 | 20.14 | **20.24** |
| attacking.nearest_mate_mean_m | 10.66 | 10.22 | **10.44** |
| attacking.nearest_mate_p10_m | 3.61 | 3.49 | **3.55** |
| attacking.pct_of_open_play | 48.29 | 51.71 | **50** |
| attacking.stretch_m | 9.65 | 9.37 | **9.51** |
| attacking.width_m | 16.25 | 15.19 | **15.72** |
| defending.anchor_dist_m.defender | 7.02 | 6.61 | **6.81** |
| defending.anchor_dist_m.forward | 16.83 | 16.28 | **16.56** |
| defending.anchor_dist_m.goalkeeper | 1.39 | 1.33 | **1.36** |
| defending.anchor_dist_m.midfielder | 13.50 | 12.42 | **12.96** |
| defending.anchor_dist_shape_m.defender | 9.14 | 8.98 | **9.06** |
| defending.anchor_dist_shape_m.forward | 9.73 | 9.45 | **9.59** |
| defending.anchor_dist_shape_m.midfielder | 8.08 | 6.92 | **7.50** |
| defending.bbox_area_m2 | 283.3 | 293.1 | **288.2** |
| defending.bbox_depth_m | 16.82 | 16.80 | **16.81** |
| defending.bbox_width_m | 16.40 | 16.70 | **16.55** |
| defending.length_m | 16.82 | 16.80 | **16.81** |
| defending.line_x_std_m | 5.06 | 4.98 | **5.02** |
| defending.line_x_variance_m2 | 45.74 | 45.61 | **45.67** |
| defending.nearest_mate_mean_m | 9.77 | 10.07 | **9.92** |
| defending.nearest_mate_p10_m | 3.74 | 4.15 | **3.95** |
| defending.pct_of_open_play | 51.71 | 48.29 | **50** |
| defending.pct_outfield_behind_ball | 67.90 | 70.61 | **69.25** |
| defending.stretch_m | 8.72 | 8.73 | **8.73** |
| defending.swarm2_pct | 0.88 | 0.61 | **0.75** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.40 | 16.70 | **16.55** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 22.32 | 16.32 | **19.32** |
| counterpress_pct | 22.14 | 40.60 | **31.37** |
| forward_recovery_speed_mps_0_5s | 6.57 | 6.64 | **6.60** |
| forward_sprint_share_0_5s | 64.00 | 64.40 | **64.20** |
| forward_sprint_share_0_5s_7mps | 49.05 | 50.26 | **49.66** |
| forwards_staying_high_mean | 0.73 | 0.51 | **0.62** |
| in_shape_at_turnover_pct | 67.17 | 59.28 | **63.23** |
| mid_recovery_speed_mps_0_5s | 6.44 | 6.41 | **6.43** |
| mid_sprint_share_0_5s | 61.35 | 61.21 | **61.28** |
| mid_sprint_share_0_5s_7mps | 49.53 | 48.83 | **49.18** |
| outfield_stamina_end_permille | 959.3 | 950.8 | **955.1** |
| pct_outfield_behind_ball_at_3s | 65.12 | 55.48 | **60.30** |
| pct_outfield_behind_ball_at_6s | 64.08 | 69.72 | **66.90** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 7.20 | 21.79 | **14.50** |
| time_to_shape_s | 0.72 | 1.21 | **0.97** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 26.03 | 43.16 | **34.60** |
| time_to_shape_static_s | 0.34 | 0.68 | **0.51** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 25.09 | 28.28 | **26.69** |
| cluster_pct | 3.74 | 5.25 | **4.49** |
| depth_m | 22.53 | 22.08 | **22.31** |
| forward_options_mean | 0.22 | 0.20 | **0.21** |
| nearest_option_dist_m | 12.20 | 11.79 | **12.00** |
| open_options_mean | 1.35 | 1.31 | **1.33** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 72.39 | 69.85 | **71.12** |
| passes_completed_tracked | 99.67 | 104.7 | **102.2** |
| release_pass_completed_pct | 100 | 96.97 | **98.48** |
| releases_per_10min | 6.33 | 7.66 | **7.00** |
| run_abandon_per_10min | 0 | 0.67 | **0.33** |
| runs_in_behind_per_10min | 2.00 | 4.67 | **3.33** |
| ticks_with_le1_option_pct | 51.69 | 53.40 | **52.55** |
| width_m | 16.53 | 15.11 | **15.82** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.57 | 10.66 | **10.62** |
| accel_gt10_pct | 49.04 | 49.02 | **49.03** |
| accel_mean_mps2 | 10.56 | 10.65 | **10.60** |
| class_time_pct.0 | 11.01 | 11.86 | **11.43** |
| class_time_pct.1 | 8.69 | 7.41 | **8.05** |
| class_time_pct.2 | 63.96 | 64.56 | **64.26** |
| class_time_pct.3 | 16.35 | 16.17 | **16.26** |
| dspeed_max_mps_per_tick | 4.14 | 3.82 | **3.98** |
| heading_change_p95_deg_per_tick_gt3mps | 3.37 | 3.43 | **3.40** |
| heading_change_pct.0_10 | 99.49 | 99.44 | **99.46** |
| heading_change_pct.10_45 | 0.49 | 0.54 | **0.52** |
| heading_change_pct.45_90 | 0.02 | 0.02 | **0.02** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 14.18 | 13.99 | **14.09** |
| lateral_accel_mean_mps2 | 8.09 | 8.10 | **8.10** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 96.92 | 90.16 | **93.54** |
| side_flips_by_class.0_share_pct | 33.04 | 34.48 | **33.76** |
| side_flips_by_class.1_per_player_min | 43.58 | 39.65 | **41.61** |
| side_flips_by_class.1_share_pct | 11.72 | 9.45 | **10.58** |
| side_flips_by_class.2_per_player_min | 22.63 | 22.03 | **22.33** |
| side_flips_by_class.2_share_pct | 44.84 | 45.87 | **45.36** |
| side_flips_by_class.3_per_player_min | 20.51 | 19.53 | **20.02** |
| side_flips_by_class.3_share_pct | 10.40 | 10.20 | **10.30** |
| side_flips_cause.desired_per_player_min | 11.38 | 11.38 | **11.38** |
| side_flips_cause.filter_per_player_min | 17.24 | 16.35 | **16.80** |
| side_flips_cause.limiter_per_player_min | 1.79 | 1.74 | **1.76** |
| side_flips_cause.sampler_per_player_min | 1.86 | 1.53 | **1.70** |
| side_flips_per_player_min | 32.28 | 31.00 | **31.64** |
| side_flips_schmitt_per_player_min | 37.36 | 36.15 | **36.75** |
| side_flips_speed_ge3_per_player_min | 43.57 | 41.33 | **42.45** |
| side_flips_speed_lt3_per_player_min | 8.95 | 9.28 | **9.12** |
| speed_oscillation_pct | 4.26 | 4.26 | **4.26** |
| turn_rate_mean_deg_per_s | 100.1 | 100.7 | **100.4** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 1.27 | 1.27 | **1.27** |
| any.stuck_mean_ticks | 21.49 | 21.49 | **21.49** |
| any.stuck_pairs | 4 | 4 | **4** |
| any.ticks_gt1cm_per_min | 2.00 | 2.00 | **2.00** |
| any.ticks_per_min | 11.69 | 11.69 | **11.69** |
| correction_vel_corrected_p50_mps | 0.44 | 0.45 | **0.45** |
| correction_vel_corrected_p99_mps | 12.98 | 13.04 | **13.01** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 12.98 | 13.04 | **13.01** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.03 | 0.03 | **0.03** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 1.20 | 1.20 | **1.20** |
| opponent.stuck_mean_ticks | 21.49 | 21.49 | **21.49** |
| opponent.stuck_pairs | 4 | 4 | **4** |
| opponent.ticks_gt1cm_per_min | 2.00 | 2.00 | **2.00** |
| opponent.ticks_per_min | 11.66 | 11.66 | **11.66** |
| teammate.depth_max_m | 0.00 | 0 | **0.00** |
| teammate.depth_mean_m | 0.00 | 0 | **0.00** |
| teammate.events_per_min | 0.07 | 0 | **0.03** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0 | **0** |
| teammate.ticks_per_min | 0.07 | 0 | **0.03** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 11.17 | 11.17 | **11.17** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 587.4 | 587.4 | **587.4** |
| depth.max_cm | 1.81 | 1.81 | **1.81** |
| depth.mean_cm | 0.55 | 0.55 | **0.55** |
| depth.onset_closing_speed_mean_mps | 1.53 | 1.53 | **1.53** |
| depth.onset_closing_speed_shallow_mean_mps | 1.53 | 1.53 | **1.53** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 30.55 | 32.25 | **31.40** |
| dual_chaser_pct_of_loose | 19.46 | 18.41 | **18.93** |
| dual_chaser_ticks_per_min | 313.9 | 297.0 | **305.4** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.50 | 0.36 | **0.43** |
| max_simultaneous_chasers | 4.33 | 4.67 | **4.50** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 1 | 1.67 | **1.33** |
| headers_clear | 0 | 1 | **0.50** |
| headers_pass | 0.67 | 0 | **0.33** |
| headers_shot | 0.33 | 0.67 | **0.50** |
| jumps_gk | 11 | 12.67 | **11.83** |
| jumps_outfield | 3.33 | 4.33 | **3.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.24 | 16.81 | 31-46 |
| width_m | 15.72 | 16.55 | 35-48 |
| stretch_m | 9.51 | 8.73 | 7-16 |
| nearest_mate_mean_m | 10.44 | 9.92 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.55 | 3.95 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 semi_pro vs semi_pro (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty semi_pro --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `2f9f4f164f1bdd51` | |
| 2 | `5853e1094e60b53a` | |
| 3 | `a9cf3306d032e282` | |

Match meta (mean over seeds): goals_total = 32.67, open_play_minutes = 10.01, open_play_pct_of_ticks = 75.92, shots_total = 76.33, ticks_simulated = 47451

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 14 | 18.67 | **16.33** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 91.83 | 93.98 | **92.91** |
| possession_pct | 46.21 | 53.79 | **50** |
| shots | 35.67 | 40.67 | **38.17** |
| shots_on_target | 29.67 | 33.67 | **31.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 35.67 | 40.67 | **38.17** |
| goals_per_shot | 0.40 | 0.46 | **0.43** |
| mean_distance_m | 12.00 | 11.72 | **11.86** |
| outside_box_pct | 41.67 | 37.60 | **39.63** |
| penalties | 0 | 0 | **0** |
| per_10min | 35.65 | 40.65 | **38.15** |
| sot_pct | 83.11 | 83.04 | **83.08** |
| xg | 5.99 | 7.24 | **6.61** |
| xg_per_10min | 5.98 | 7.23 | **6.61** |
| xg_per_shot | 0.17 | 0.18 | **0.17** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 111.6 | 116.9 | **114.3** |
| clearances_per_10min | 1.33 | 1.33 | **1.33** |
| completion.ground_pct | 91.68 | 94.79 | **93.23** |
| completion.lofted_pct | 16.67 | 33.33 | **25** |
| completion.switch_pct | 50 | 100 | **75** |
| completion_pct | 90.63 | 93.41 | **92.02** |
| forward_share_pct | 66.68 | 66.14 | **66.41** |
| ground_share_pct | 98.53 | 98.25 | **98.39** |
| intercepted_pct | 8.47 | 6.29 | **7.38** |
| lofted_share_pct | 1.47 | 1.75 | **1.61** |
| mean_length_m | 9.05 | 9.47 | **9.26** |
| restart_passes_per_10min | 25.99 | 26.32 | **26.15** |
| switch_share_pct | 0.62 | 0.28 | **0.45** |
| through_share_pct | 0 | 0 | **0** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 7.33 | 10.33 | **8.83** |
| interceptions_per_10min | 7.33 | 9.66 | **8.50** |
| tackle_attempts_per_10min | 7.66 | 6.00 | **6.83** |
| tackle_success_pct | 50 | 69.44 | **59.72** |
| tackles_won_per_10min | 4.00 | 4.00 | **4.00** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.61 | 0.52 | **0.57** |
| closing_down_median_s | 0.39 | 0.37 | **0.38** |
| closing_down_unpressed_pct | 44.31 | 49.69 | **47.00** |
| pressure_share_pct | 32.17 | 33.04 | **32.61** |
| receptions_per_10min | 156.3 | 149.9 | **153.1** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 30.95 | 54.72 | **42.84** |
| goals_within_10s_per_10min | 2.33 | 2.67 | **2.50** |
| high_turnovers_won_per_10min | 5.33 | 5.33 | **5.33** |
| shot_pct_of_high_turnovers | 95.24 | 100 | **97.62** |
| shots_within_10s_per_10min | 5.99 | 5.33 | **5.66** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0 | **0** |
| fouls | 0 | 0 | **0** |
| fouls.challenge_per_10min | 0 | 0 | **0** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 19.66 | 17.99 | **18.82** |
| controlled_player_episodes_per_10min | 56.30 | 51.64 | **53.97** |
| episodes_per_10min | 99.95 | 99.95 | **99.95** |
| initiated_per_10min | 54.30 | 45.64 | **49.97** |
| off_ball_episodes_per_10min | 62.30 | 62.30 | **62.30** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 7.14 | 35.56 | **21.35** |
| catches | 1.33 | 6 | **3.67** |
| claims_non_save | 0.33 | 0.67 | **0.50** |
| dive.count | 25.33 | 22 | **23.67** |
| dive.down_max_ticks | 29.67 | 30 | **29.83** |
| dive.down_mean_ticks | 19.74 | 20.90 | **20.32** |
| dive.duration_max_ticks | 37.67 | 38 | **37.83** |
| dive.duration_mean_ticks | 23.66 | 25.53 | **24.59** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 38.83 | 36.25 | **37.54** |
| dive.live_ball_down.airborne_ticks_per_10min | 299.9 | 241.9 | **270.9** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 320.5 | 252.2 | **286.4** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 77.98 | 46.64 | **62.31** |
| dive.live_ball_down_ticks | 398.7 | 299 | **348.8** |
| dive.live_ball_down_ticks_per_10min | 398.5 | 298.8 | **348.7** |
| dive.per_10min | 25.32 | 21.99 | **23.65** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 50.73 | 54.14 | **52.44** |
| excursion_mean_s | 0 | 0.49 | **0.24** |
| excursions_gt1s_per_10min | 0 | 0.33 | **0.17** |
| gathers | 1.67 | 6.67 | **4.17** |
| goals_conceded | 18.67 | 14 | **16.33** |
| goals_conceded_gk_gt3m_off_line | 13.33 | 11 | **12.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.29 | 1.71 | **1.50** |
| hands.hold_mean_s | 1.58 | 1.37 | **1.47** |
| hands.holds | 1.67 | 6.33 | **4** |
| line_dist_at_conceded_shot_mean_m | 3.38 | 3.44 | **3.41** |
| line_dist_max_m | 5.34 | 6.48 | **5.91** |
| line_dist_mean_m | 3.05 | 3.09 | **3.07** |
| parries | 14 | 9.67 | **11.83** |
| parry_central_rest_pct | 5.59 | 0 | **2.80** |
| pct_outside_6yd | 0 | 0.15 | **0.07** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0.67 | **0.50** |
| rush_count | 0 | 1 | **0.50** |
| rush_per_10min | 0 | 1.00 | **0.50** |
| saves | 15.33 | 15.67 | **15.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 6.16 | 7.25 | **6.70** |
| attacking.anchor_dist_m.forward | 14.24 | 14.04 | **14.14** |
| attacking.anchor_dist_m.goalkeeper | 1.20 | 1.18 | **1.19** |
| attacking.anchor_dist_m.midfielder | 14.12 | 14.46 | **14.29** |
| attacking.anchor_dist_shape_m.defender | 6.44 | 6.57 | **6.50** |
| attacking.anchor_dist_shape_m.forward | 9.55 | 10.02 | **9.78** |
| attacking.anchor_dist_shape_m.midfielder | 8.73 | 8.72 | **8.72** |
| attacking.bbox_area_m2 | 347.0 | 315.6 | **331.3** |
| attacking.bbox_depth_m | 20.34 | 20.14 | **20.24** |
| attacking.bbox_width_m | 16.25 | 15.19 | **15.72** |
| attacking.length_m | 20.34 | 20.14 | **20.24** |
| attacking.nearest_mate_mean_m | 10.66 | 10.22 | **10.44** |
| attacking.nearest_mate_p10_m | 3.61 | 3.49 | **3.55** |
| attacking.pct_of_open_play | 48.29 | 51.71 | **50** |
| attacking.stretch_m | 9.65 | 9.37 | **9.51** |
| attacking.width_m | 16.25 | 15.19 | **15.72** |
| defending.anchor_dist_m.defender | 7.02 | 6.61 | **6.81** |
| defending.anchor_dist_m.forward | 16.83 | 16.28 | **16.56** |
| defending.anchor_dist_m.goalkeeper | 1.39 | 1.33 | **1.36** |
| defending.anchor_dist_m.midfielder | 13.50 | 12.42 | **12.96** |
| defending.anchor_dist_shape_m.defender | 9.14 | 8.98 | **9.06** |
| defending.anchor_dist_shape_m.forward | 9.73 | 9.45 | **9.59** |
| defending.anchor_dist_shape_m.midfielder | 8.08 | 6.92 | **7.50** |
| defending.bbox_area_m2 | 283.3 | 293.1 | **288.2** |
| defending.bbox_depth_m | 16.82 | 16.80 | **16.81** |
| defending.bbox_width_m | 16.40 | 16.70 | **16.55** |
| defending.length_m | 16.82 | 16.80 | **16.81** |
| defending.line_x_std_m | 5.06 | 4.98 | **5.02** |
| defending.line_x_variance_m2 | 45.74 | 45.61 | **45.67** |
| defending.nearest_mate_mean_m | 9.77 | 10.07 | **9.92** |
| defending.nearest_mate_p10_m | 3.74 | 4.15 | **3.95** |
| defending.pct_of_open_play | 51.71 | 48.29 | **50** |
| defending.pct_outfield_behind_ball | 67.90 | 70.61 | **69.25** |
| defending.stretch_m | 8.72 | 8.73 | **8.73** |
| defending.swarm2_pct | 0.88 | 0.61 | **0.75** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.40 | 16.70 | **16.55** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 22.32 | 16.32 | **19.32** |
| counterpress_pct | 22.14 | 40.60 | **31.37** |
| forward_recovery_speed_mps_0_5s | 6.57 | 6.64 | **6.60** |
| forward_sprint_share_0_5s | 64.00 | 64.40 | **64.20** |
| forward_sprint_share_0_5s_7mps | 49.05 | 50.26 | **49.66** |
| forwards_staying_high_mean | 0.73 | 0.51 | **0.62** |
| in_shape_at_turnover_pct | 67.17 | 59.28 | **63.23** |
| mid_recovery_speed_mps_0_5s | 6.44 | 6.41 | **6.43** |
| mid_sprint_share_0_5s | 61.35 | 61.21 | **61.28** |
| mid_sprint_share_0_5s_7mps | 49.53 | 48.83 | **49.18** |
| outfield_stamina_end_permille | 959.3 | 950.8 | **955.1** |
| pct_outfield_behind_ball_at_3s | 65.12 | 55.48 | **60.30** |
| pct_outfield_behind_ball_at_6s | 64.08 | 69.72 | **66.90** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 7.20 | 21.79 | **14.50** |
| time_to_shape_s | 0.72 | 1.21 | **0.97** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 26.03 | 43.16 | **34.60** |
| time_to_shape_static_s | 0.34 | 0.68 | **0.51** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 25.09 | 28.28 | **26.69** |
| cluster_pct | 3.74 | 5.25 | **4.49** |
| depth_m | 22.53 | 22.08 | **22.31** |
| forward_options_mean | 0.22 | 0.20 | **0.21** |
| nearest_option_dist_m | 12.20 | 11.79 | **12.00** |
| open_options_mean | 1.35 | 1.31 | **1.33** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 72.39 | 69.85 | **71.12** |
| passes_completed_tracked | 99.67 | 104.7 | **102.2** |
| release_pass_completed_pct | 100 | 96.97 | **98.48** |
| releases_per_10min | 6.33 | 7.66 | **7.00** |
| run_abandon_per_10min | 0 | 0.67 | **0.33** |
| runs_in_behind_per_10min | 2.00 | 4.67 | **3.33** |
| ticks_with_le1_option_pct | 51.69 | 53.40 | **52.55** |
| width_m | 16.53 | 15.11 | **15.82** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.57 | 10.66 | **10.62** |
| accel_gt10_pct | 49.04 | 49.02 | **49.03** |
| accel_mean_mps2 | 10.56 | 10.65 | **10.60** |
| class_time_pct.0 | 11.01 | 11.86 | **11.43** |
| class_time_pct.1 | 8.69 | 7.41 | **8.05** |
| class_time_pct.2 | 63.96 | 64.56 | **64.26** |
| class_time_pct.3 | 16.35 | 16.17 | **16.26** |
| dspeed_max_mps_per_tick | 4.14 | 3.82 | **3.98** |
| heading_change_p95_deg_per_tick_gt3mps | 3.37 | 3.43 | **3.40** |
| heading_change_pct.0_10 | 99.49 | 99.44 | **99.46** |
| heading_change_pct.10_45 | 0.49 | 0.54 | **0.52** |
| heading_change_pct.45_90 | 0.02 | 0.02 | **0.02** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 14.18 | 13.99 | **14.09** |
| lateral_accel_mean_mps2 | 8.09 | 8.10 | **8.10** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 96.92 | 90.16 | **93.54** |
| side_flips_by_class.0_share_pct | 33.04 | 34.48 | **33.76** |
| side_flips_by_class.1_per_player_min | 43.58 | 39.65 | **41.61** |
| side_flips_by_class.1_share_pct | 11.72 | 9.45 | **10.58** |
| side_flips_by_class.2_per_player_min | 22.63 | 22.03 | **22.33** |
| side_flips_by_class.2_share_pct | 44.84 | 45.87 | **45.36** |
| side_flips_by_class.3_per_player_min | 20.51 | 19.53 | **20.02** |
| side_flips_by_class.3_share_pct | 10.40 | 10.20 | **10.30** |
| side_flips_cause.desired_per_player_min | 11.38 | 11.38 | **11.38** |
| side_flips_cause.filter_per_player_min | 17.24 | 16.35 | **16.80** |
| side_flips_cause.limiter_per_player_min | 1.79 | 1.74 | **1.76** |
| side_flips_cause.sampler_per_player_min | 1.86 | 1.53 | **1.70** |
| side_flips_per_player_min | 32.28 | 31.00 | **31.64** |
| side_flips_schmitt_per_player_min | 37.36 | 36.15 | **36.75** |
| side_flips_speed_ge3_per_player_min | 43.57 | 41.33 | **42.45** |
| side_flips_speed_lt3_per_player_min | 8.95 | 9.28 | **9.12** |
| speed_oscillation_pct | 4.26 | 4.26 | **4.26** |
| turn_rate_mean_deg_per_s | 100.1 | 100.7 | **100.4** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 1.27 | 1.27 | **1.27** |
| any.stuck_mean_ticks | 21.49 | 21.49 | **21.49** |
| any.stuck_pairs | 4 | 4 | **4** |
| any.ticks_gt1cm_per_min | 2.00 | 2.00 | **2.00** |
| any.ticks_per_min | 11.69 | 11.69 | **11.69** |
| correction_vel_corrected_p50_mps | 0.44 | 0.45 | **0.45** |
| correction_vel_corrected_p99_mps | 12.98 | 13.04 | **13.01** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 12.98 | 13.04 | **13.01** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.03 | 0.03 | **0.03** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 1.20 | 1.20 | **1.20** |
| opponent.stuck_mean_ticks | 21.49 | 21.49 | **21.49** |
| opponent.stuck_pairs | 4 | 4 | **4** |
| opponent.ticks_gt1cm_per_min | 2.00 | 2.00 | **2.00** |
| opponent.ticks_per_min | 11.66 | 11.66 | **11.66** |
| teammate.depth_max_m | 0.00 | 0 | **0.00** |
| teammate.depth_mean_m | 0.00 | 0 | **0.00** |
| teammate.events_per_min | 0.07 | 0 | **0.03** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0 | **0** |
| teammate.ticks_per_min | 0.07 | 0 | **0.03** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 11.17 | 11.17 | **11.17** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 587.4 | 587.4 | **587.4** |
| depth.max_cm | 1.81 | 1.81 | **1.81** |
| depth.mean_cm | 0.55 | 0.55 | **0.55** |
| depth.onset_closing_speed_mean_mps | 1.53 | 1.53 | **1.53** |
| depth.onset_closing_speed_shallow_mean_mps | 1.53 | 1.53 | **1.53** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 30.55 | 32.25 | **31.40** |
| dual_chaser_pct_of_loose | 19.46 | 18.41 | **18.93** |
| dual_chaser_ticks_per_min | 313.9 | 297.0 | **305.4** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.50 | 0.36 | **0.43** |
| max_simultaneous_chasers | 4.33 | 4.67 | **4.50** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 1 | 1.67 | **1.33** |
| headers_clear | 0 | 1 | **0.50** |
| headers_pass | 0.67 | 0 | **0.33** |
| headers_shot | 0.33 | 0.67 | **0.50** |
| jumps_gk | 11 | 12.67 | **11.83** |
| jumps_outfield | 3.33 | 4.33 | **3.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.24 | 16.81 | 31-46 |
| width_m | 15.72 | 16.55 | 35-48 |
| stretch_m | 9.51 | 8.73 | 7-16 |
| nearest_mate_mean_m | 10.44 | 9.92 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.55 | 3.95 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `17536e7cd018c80d` | |
| 2 | `5a2a9ea65d330b85` | |
| 3 | `f5b1b421da098be1` | |

Match meta (mean over seeds): goals_total = 2.67, open_play_minutes = 10.00, open_play_pct_of_ticks = 95.20, shots_total = 54.33, ticks_simulated = 37826

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 1 | 1.67 | **1.33** |
| offsides | 0.33 | 0.67 | **0.50** |
| passes_completed_pct | 91.52 | 86.56 | **89.04** |
| possession_pct | 48.65 | 51.35 | **50** |
| shots | 29.33 | 25 | **27.17** |
| shots_on_target | 22.67 | 20.33 | **21.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 29.33 | 25 | **27.17** |
| goals_per_shot | 0.04 | 0.06 | **0.05** |
| mean_distance_m | 13.00 | 12.89 | **12.95** |
| outside_box_pct | 55.53 | 56.33 | **55.93** |
| penalties | 0 | 0 | **0** |
| per_10min | 29.33 | 25.00 | **27.17** |
| sot_pct | 77.23 | 80.78 | **79.01** |
| xg | 4.13 | 3.60 | **3.86** |
| xg_per_10min | 4.13 | 3.59 | **3.86** |
| xg_per_shot | 0.14 | 0.14 | **0.14** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 129.7 | 151.7 | **140.7** |
| clearances_per_10min | 4.00 | 7.00 | **5.50** |
| completion.ground_pct | 97.54 | 94.27 | **95.90** |
| completion.lofted_pct | 42.13 | 40.01 | **41.07** |
| completion.switch_pct | 71.11 | 60.48 | **65.79** |
| completion.through_pct | 95.31 | 92.05 | **93.68** |
| completion_pct | 88.45 | 85.82 | **87.13** |
| forward_share_pct | 62.51 | 67.83 | **65.17** |
| ground_share_pct | 37.31 | 42.22 | **39.76** |
| intercepted_pct | 7.66 | 10.28 | **8.97** |
| lofted_share_pct | 13.96 | 13.36 | **13.66** |
| mean_length_m | 13.40 | 13.38 | **13.39** |
| restart_passes_per_10min | 11.00 | 15.33 | **13.17** |
| switch_share_pct | 5.31 | 6.31 | **5.81** |
| through_share_pct | 48.73 | 44.41 | **46.57** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 14.33 | 6.67 | **10.50** |
| interceptions_per_10min | 15.33 | 10.00 | **12.67** |
| tackle_attempts_per_10min | 4.00 | 5.00 | **4.50** |
| tackle_success_pct | 38.33 | 31.75 | **35.04** |
| tackles_won_per_10min | 1.67 | 1.33 | **1.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.44 | 0.51 | **0.48** |
| closing_down_median_s | 0.18 | 0.31 | **0.24** |
| closing_down_unpressed_pct | 54.19 | 56.10 | **55.15** |
| pressure_share_pct | 23.04 | 24.01 | **23.53** |
| receptions_per_10min | 165.7 | 151.3 | **158.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 8.93 | 0 | **4.46** |
| goals_within_10s_per_10min | 0.67 | 0 | **0.33** |
| high_turnovers_won_per_10min | 6.67 | 2.33 | **4.50** |
| shot_pct_of_high_turnovers | 71.31 | 55.56 | **63.43** |
| shots_within_10s_per_10min | 4.67 | 2.33 | **3.50** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0 | **0** |
| fouls | 0 | 0 | **0** |
| fouls.challenge_per_10min | 0 | 0 | **0** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 13.67 | 17.00 | **15.33** |
| controlled_player_episodes_per_10min | 54.33 | 62.67 | **58.50** |
| episodes_per_10min | 104.0 | 104.0 | **104.0** |
| initiated_per_10min | 51.67 | 52.33 | **52.00** |
| off_ball_episodes_per_10min | 73.33 | 73.33 | **73.33** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 54.47 | 57.23 | **55.85** |
| catches | 10.33 | 12.67 | **11.50** |
| claims_non_save | 0.33 | 2 | **1.17** |
| dive.count | 17.33 | 18.67 | **18** |
| dive.down_max_ticks | 39 | 42.33 | **40.67** |
| dive.down_mean_ticks | 22.13 | 23.62 | **22.88** |
| dive.duration_max_ticks | 55.33 | 61.33 | **58.33** |
| dive.duration_mean_ticks | 30.03 | 32.28 | **31.16** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 2.08 | 0 | **1.04** |
| dive.live_ball_down.airborne_ticks_per_10min | 222.0 | 226.7 | **224.3** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 230.3 | 234.3 | **232.3** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 45.00 | 46.67 | **45.83** |
| dive.live_ball_down_ticks | 275.3 | 281 | **278.2** |
| dive.live_ball_down_ticks_per_10min | 275.3 | 281.0 | **278.2** |
| dive.per_10min | 17.33 | 18.67 | **18.00** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 58.78 | 63.64 | **61.21** |
| excursion_mean_s | 0.45 | 0.47 | **0.46** |
| excursions_gt1s_per_10min | 0.33 | 0.33 | **0.33** |
| gathers | 10.67 | 14.67 | **12.67** |
| goals_conceded | 1.67 | 1 | **1.33** |
| goals_conceded_gk_gt3m_off_line | 1.33 | 0.33 | **0.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.10 | 2.35 | **2.23** |
| hands.hold_mean_s | 1.29 | 1.22 | **1.25** |
| hands.holds | 10.33 | 14 | **12.17** |
| line_dist_at_conceded_shot_mean_m | 2.15 | 1.73 | **1.94** |
| line_dist_max_m | 6.16 | 6.42 | **6.29** |
| line_dist_mean_m | 3.03 | 3.02 | **3.02** |
| parries | 8.67 | 9.33 | **9** |
| parry_central_rest_pct | 0 | 6.36 | **3.18** |
| pct_outside_6yd | 0.07 | 0.12 | **0.10** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.33 | 1 | **0.67** |
| rush_per_10min | 0.33 | 1 | **0.67** |
| saves | 19 | 22 | **20.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 7.64 | 8.31 | **7.98** |
| attacking.anchor_dist_m.forward | 15.10 | 15.57 | **15.33** |
| attacking.anchor_dist_m.goalkeeper | 1.27 | 1.26 | **1.26** |
| attacking.anchor_dist_m.midfielder | 18.08 | 16.44 | **17.26** |
| attacking.anchor_dist_shape_m.defender | 6.98 | 7.38 | **7.18** |
| attacking.anchor_dist_shape_m.forward | 10.44 | 10.48 | **10.46** |
| attacking.anchor_dist_shape_m.midfielder | 13.26 | 11.34 | **12.30** |
| attacking.bbox_area_m2 | 350.5 | 355.4 | **353.0** |
| attacking.bbox_depth_m | 19.55 | 19.51 | **19.53** |
| attacking.bbox_width_m | 16.91 | 17.24 | **17.08** |
| attacking.length_m | 19.55 | 19.51 | **19.53** |
| attacking.nearest_mate_mean_m | 10.57 | 10.57 | **10.57** |
| attacking.nearest_mate_p10_m | 4.00 | 3.86 | **3.93** |
| attacking.pct_of_open_play | 48.24 | 51.76 | **50** |
| attacking.stretch_m | 9.56 | 9.62 | **9.59** |
| attacking.width_m | 16.91 | 17.24 | **17.08** |
| defending.anchor_dist_m.defender | 7.82 | 7.70 | **7.76** |
| defending.anchor_dist_m.forward | 14.96 | 15.10 | **15.03** |
| defending.anchor_dist_m.goalkeeper | 1.38 | 1.39 | **1.38** |
| defending.anchor_dist_m.midfielder | 16.82 | 15.27 | **16.04** |
| defending.anchor_dist_shape_m.defender | 8.72 | 8.55 | **8.63** |
| defending.anchor_dist_shape_m.forward | 10.04 | 9.81 | **9.92** |
| defending.anchor_dist_shape_m.midfielder | 12.45 | 10.66 | **11.56** |
| defending.bbox_area_m2 | 339.1 | 338.3 | **338.7** |
| defending.bbox_depth_m | 20.20 | 19.57 | **19.88** |
| defending.bbox_width_m | 16.52 | 16.78 | **16.65** |
| defending.length_m | 20.20 | 19.57 | **19.88** |
| defending.line_x_std_m | 6.38 | 5.99 | **6.19** |
| defending.line_x_variance_m2 | 66.83 | 55.95 | **61.39** |
| defending.nearest_mate_mean_m | 10.69 | 10.56 | **10.63** |
| defending.nearest_mate_p10_m | 4.32 | 4.12 | **4.22** |
| defending.pct_of_open_play | 51.76 | 48.24 | **50** |
| defending.pct_outfield_behind_ball | 69.34 | 64.38 | **66.86** |
| defending.stretch_m | 9.69 | 9.61 | **9.65** |
| defending.swarm2_pct | 0.15 | 0.42 | **0.28** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.52 | 16.78 | **16.65** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 25.00 | 26.00 | **25.50** |
| counterpress_pct | 33.65 | 33.63 | **33.64** |
| forward_recovery_speed_mps_0_5s | 6.50 | 6.77 | **6.64** |
| forward_sprint_share_0_5s | 63.88 | 67.17 | **65.53** |
| forward_sprint_share_0_5s_7mps | 50.12 | 53.81 | **51.96** |
| forwards_staying_high_mean | 0.58 | 0.73 | **0.66** |
| in_shape_at_turnover_pct | 87.81 | 77.02 | **82.41** |
| mid_recovery_speed_mps_0_5s | 6.27 | 6.43 | **6.35** |
| mid_sprint_share_0_5s | 59.41 | 62.63 | **61.02** |
| mid_sprint_share_0_5s_7mps | 48.92 | 50.96 | **49.94** |
| outfield_stamina_end_permille | 885.8 | 859.7 | **872.7** |
| pct_outfield_behind_ball_at_3s | 71.88 | 62.46 | **67.17** |
| pct_outfield_behind_ball_at_6s | 74.13 | 70.24 | **72.19** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 10.42 | 17.17 | **13.80** |
| time_to_shape_s | 0.19 | 0.66 | **0.42** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 10.60 | 28.08 | **19.34** |
| time_to_shape_static_s | 0.29 | 0.16 | **0.22** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.47 | 20.01 | **19.74** |
| cluster_pct | 5.41 | 4.87 | **5.14** |
| depth_m | 20.92 | 20.86 | **20.89** |
| forward_options_mean | 0.23 | 0.31 | **0.27** |
| nearest_option_dist_m | 12.29 | 12.35 | **12.32** |
| open_options_mean | 1.40 | 1.39 | **1.39** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 68.11 | 67.82 | **67.97** |
| passes_completed_tracked | 104 | 118.7 | **111.3** |
| release_pass_completed_pct | 87.70 | 74.29 | **81.00** |
| releases_per_10min | 11.33 | 14.00 | **12.67** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 2.00 | 3.67 | **2.83** |
| ticks_with_le1_option_pct | 50.12 | 50.85 | **50.49** |
| width_m | 16.90 | 16.67 | **16.78** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.54 | 10.96 | **10.75** |
| accel_gt10_pct | 48.91 | 50.62 | **49.76** |
| accel_mean_mps2 | 10.53 | 10.95 | **10.74** |
| class_time_pct.0 | 11.88 | 12.65 | **12.27** |
| class_time_pct.1 | 7.84 | 7.15 | **7.49** |
| class_time_pct.2 | 64.87 | 65.80 | **65.34** |
| class_time_pct.3 | 15.40 | 14.40 | **14.90** |
| dspeed_max_mps_per_tick | 3.86 | 3.64 | **3.75** |
| heading_change_p95_deg_per_tick_gt3mps | 3.36 | 3.39 | **3.38** |
| heading_change_pct.0_10 | 99.48 | 99.45 | **99.47** |
| heading_change_pct.10_45 | 0.49 | 0.53 | **0.51** |
| heading_change_pct.45_90 | 0.02 | 0.03 | **0.02** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 15.42 | 16.41 | **15.91** |
| lateral_accel_mean_mps2 | 8.00 | 8.14 | **8.07** |
| reversals_per_player_min | 0.02 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 98.17 | 101.3 | **99.73** |
| side_flips_by_class.0_share_pct | 34.98 | 36.35 | **35.67** |
| side_flips_by_class.1_per_player_min | 45.25 | 44.71 | **44.98** |
| side_flips_by_class.1_share_pct | 10.62 | 9.05 | **9.84** |
| side_flips_by_class.2_per_player_min | 23.06 | 24.21 | **23.64** |
| side_flips_by_class.2_share_pct | 44.92 | 45.21 | **45.07** |
| side_flips_by_class.3_per_player_min | 20.44 | 22.95 | **21.69** |
| side_flips_by_class.3_share_pct | 9.48 | 9.38 | **9.43** |
| side_flips_cause.desired_per_player_min | 12.49 | 14.51 | **13.50** |
| side_flips_cause.filter_per_player_min | 16.79 | 16.97 | **16.88** |
| side_flips_cause.limiter_per_player_min | 2.40 | 2.20 | **2.30** |
| side_flips_cause.sampler_per_player_min | 1.65 | 1.55 | **1.60** |
| side_flips_per_player_min | 33.32 | 35.23 | **34.28** |
| side_flips_schmitt_per_player_min | 38.97 | 39.44 | **39.20** |
| side_flips_speed_ge3_per_player_min | 43.77 | 45.60 | **44.68** |
| side_flips_speed_lt3_per_player_min | 10.64 | 11.29 | **10.97** |
| speed_oscillation_pct | 4.20 | 4.32 | **4.26** |
| turn_rate_mean_deg_per_s | 97.97 | 98.72 | **98.35** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 2.77 | 2.77 | **2.77** |
| any.stuck_mean_ticks | 24.02 | 24.02 | **24.02** |
| any.stuck_pairs | 10.33 | 10.33 | **10.33** |
| any.ticks_gt1cm_per_min | 9.87 | 9.87 | **9.87** |
| any.ticks_per_min | 32.87 | 32.87 | **32.87** |
| correction_vel_corrected_p50_mps | 0.55 | 0.49 | **0.52** |
| correction_vel_corrected_p99_mps | 3.79 | 6.00 | **4.90** |
| correction_vel_corrected_pct | 0.11 | 0.11 | **0.11** |
| correction_vel_max_mps | 10.70 | 6.65 | **8.67** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.08 | 0.09 | **0.09** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 2.77 | 2.77 | **2.77** |
| opponent.stuck_mean_ticks | 24.02 | 24.02 | **24.02** |
| opponent.stuck_pairs | 10.33 | 10.33 | **10.33** |
| opponent.ticks_gt1cm_per_min | 9.87 | 9.87 | **9.87** |
| opponent.ticks_per_min | 32.87 | 32.87 | **32.87** |
| teammate.depth_max_m | 0 | 0 | **0** |
| teammate.depth_mean_m | 0 | 0 | **0** |
| teammate.events_per_min | 0 | 0 | **0** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0 | **0** |
| teammate.ticks_per_min | 0 | 0 | **0** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 13.28 | 13.28 | **13.28** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 1050.3 | 1050.3 | **1050.3** |
| depth.max_cm | 1.78 | 1.78 | **1.78** |
| depth.mean_cm | 0.69 | 0.69 | **0.69** |
| depth.onset_closing_speed_mean_mps | 1.16 | 1.16 | **1.16** |
| depth.onset_closing_speed_shallow_mean_mps | 1.16 | 1.16 | **1.16** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 35.50 | 38.90 | **37.20** |
| dual_chaser_pct_of_loose | 17.15 | 18.72 | **17.94** |
| dual_chaser_ticks_per_min | 341.1 | 372.2 | **356.6** |
| engagers3_pct_of_carrier_ticks | 0.02 | 0 | **0.01** |
| engagers3_ticks_per_min | 0.17 | 0 | **0.08** |
| mark_steal_per_defender_min | 0.22 | 0.24 | **0.23** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 10.67 | 8.67 | **9.67** |
| headers_clear | 1.33 | 0.33 | **0.83** |
| headers_pass | 7 | 6 | **6.50** |
| headers_shot | 2.33 | 2.33 | **2.33** |
| jumps_gk | 15.33 | 17.67 | **16.50** |
| jumps_outfield | 18 | 19.33 | **18.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.53 | 19.88 | 31-46 |
| width_m | 17.08 | 16.65 | 35-48 |
| stretch_m | 9.59 | 9.65 | 7-16 |
| nearest_mate_mean_m | 10.57 | 10.63 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.93 | 4.22 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 world_class vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `f309f71113345a72` | |
| 2 | `d1b504d0370dd76a` | |
| 3 | `ba390afa363878ef` | |

Match meta (mean over seeds): goals_total = 3.67, open_play_minutes = 10.00, open_play_pct_of_ticks = 94.45, shots_total = 51, ticks_simulated = 38124.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 0 | **0.17** |
| goals | 0.33 | 3.33 | **1.83** |
| offsides | 0.67 | 1.33 | **1** |
| passes_completed_pct | 90.59 | 89.54 | **90.06** |
| possession_pct | 47.78 | 52.22 | **50** |
| shots | 24 | 27 | **25.50** |
| shots_on_target | 20.33 | 22.33 | **21.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 24 | 27 | **25.50** |
| goals_per_shot | 0.01 | 0.13 | **0.07** |
| mean_distance_m | 13.75 | 13.40 | **13.57** |
| outside_box_pct | 71.99 | 62.55 | **67.27** |
| penalties | 0 | 0 | **0** |
| per_10min | 24.00 | 26.99 | **25.49** |
| sot_pct | 84.93 | 82.79 | **83.86** |
| xg | 3.02 | 3.73 | **3.38** |
| xg_per_10min | 3.02 | 3.73 | **3.37** |
| xg_per_shot | 0.13 | 0.14 | **0.13** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 162.6 | 161.0 | **161.8** |
| clearances_per_10min | 3.33 | 1.67 | **2.50** |
| completion.ground_pct | 93.10 | 95.21 | **94.15** |
| completion.lofted_pct | 52.22 | 31.97 | **42.10** |
| completion.switch_pct | 75.36 | 64.50 | **69.93** |
| completion.through_pct | 91.90 | 95.11 | **93.50** |
| completion_pct | 88.65 | 86.96 | **87.81** |
| forward_share_pct | 63.46 | 66.06 | **64.76** |
| ground_share_pct | 46.65 | 44.32 | **45.48** |
| intercepted_pct | 7.10 | 7.66 | **7.38** |
| lofted_share_pct | 9.50 | 13.04 | **11.27** |
| mean_length_m | 13.62 | 13.78 | **13.70** |
| restart_passes_per_10min | 13.33 | 13.33 | **13.33** |
| switch_share_pct | 5.50 | 6.00 | **5.75** |
| through_share_pct | 43.85 | 42.65 | **43.25** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 8.33 | 7.00 | **7.66** |
| interceptions_per_10min | 12.33 | 11.33 | **11.83** |
| tackle_attempts_per_10min | 6.00 | 10.00 | **8.00** |
| tackle_success_pct | 65.40 | 68.89 | **67.15** |
| tackles_won_per_10min | 3.67 | 6.67 | **5.17** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.39 | 0.36 | **0.37** |
| closing_down_median_s | 0.26 | 0.09 | **0.18** |
| closing_down_unpressed_pct | 62.18 | 64.85 | **63.52** |
| pressure_share_pct | 17.73 | 18.85 | **18.29** |
| receptions_per_10min | 175.0 | 178.0 | **176.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 33.33 | **16.67** |
| goals_within_10s_per_10min | 0 | 1.33 | **0.67** |
| high_turnovers_won_per_10min | 4.00 | 5.00 | **4.50** |
| shot_pct_of_high_turnovers | 80.56 | 83.33 | **81.94** |
| shots_within_10s_per_10min | 3.00 | 4.33 | **3.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0.33 | **0.17** |
| fouls | 0.33 | 0 | **0.17** |
| fouls.challenge_per_10min | 0.33 | 0 | **0.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 0 | **0.17** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 11.66 | 10.33 | **11.00** |
| controlled_player_episodes_per_10min | 46.99 | 49.32 | **48.16** |
| episodes_per_10min | 97.31 | 97.31 | **97.31** |
| initiated_per_10min | 47.99 | 49.32 | **48.66** |
| off_ball_episodes_per_10min | 75.32 | 75.32 | **75.32** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 53.25 | 60.32 | **56.78** |
| catches | 10.67 | 12.67 | **11.67** |
| claims_non_save | 2.33 | 1 | **1.67** |
| dive.count | 18.33 | 18.33 | **18.33** |
| dive.down_max_ticks | 37 | 34.33 | **35.67** |
| dive.down_mean_ticks | 22.22 | 23.80 | **23.01** |
| dive.duration_max_ticks | 50.33 | 45 | **47.67** |
| dive.duration_mean_ticks | 31.03 | 31.91 | **31.47** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 5.26 | 0 | **2.63** |
| dive.live_ball_down.airborne_ticks_per_10min | 238.9 | 219.6 | **229.3** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 252.9 | 227.3 | **240.1** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 50.99 | 37.99 | **44.49** |
| dive.live_ball_down_ticks | 304 | 265.3 | **284.7** |
| dive.live_ball_down_ticks_per_10min | 303.9 | 265.3 | **284.6** |
| dive.per_10min | 18.33 | 18.33 | **18.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 60.38 | 61.96 | **61.17** |
| excursion_mean_s | 0.26 | 0.54 | **0.40** |
| excursions_gt1s_per_10min | 0 | 0.33 | **0.17** |
| gathers | 13 | 13.67 | **13.33** |
| goals_conceded | 3.33 | 0.33 | **1.83** |
| goals_conceded_gk_gt3m_off_line | 1.67 | 0.33 | **1** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.92 | 1.84 | **1.88** |
| hands.hold_mean_s | 1.12 | 1.23 | **1.18** |
| hands.holds | 12.33 | 13 | **12.67** |
| line_dist_at_conceded_shot_mean_m | 2.87 | 1.08 | **1.98** |
| line_dist_max_m | 5.64 | 6.01 | **5.83** |
| line_dist_mean_m | 3.01 | 3.04 | **3.03** |
| parries | 9.33 | 8.33 | **8.83** |
| parry_central_rest_pct | 6.67 | 0 | **3.33** |
| pct_outside_6yd | 0.04 | 0.09 | **0.07** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 0.33 | 0.33 | **0.33** |
| rush_per_10min | 0.33 | 0.33 | **0.33** |
| saves | 20 | 21 | **20.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 7.11 | 8.55 | **7.83** |
| attacking.anchor_dist_m.forward | 14.79 | 15.24 | **15.01** |
| attacking.anchor_dist_m.goalkeeper | 1.28 | 1.25 | **1.26** |
| attacking.anchor_dist_m.midfielder | 14.69 | 17.68 | **16.19** |
| attacking.anchor_dist_shape_m.defender | 6.56 | 7.20 | **6.88** |
| attacking.anchor_dist_shape_m.forward | 9.87 | 10.62 | **10.24** |
| attacking.anchor_dist_shape_m.midfielder | 9.52 | 12.92 | **11.22** |
| attacking.bbox_area_m2 | 341.6 | 343.9 | **342.7** |
| attacking.bbox_depth_m | 19.37 | 19.00 | **19.19** |
| attacking.bbox_width_m | 16.84 | 17.21 | **17.03** |
| attacking.length_m | 19.37 | 19.00 | **19.19** |
| attacking.nearest_mate_mean_m | 10.58 | 10.54 | **10.56** |
| attacking.nearest_mate_p10_m | 4.01 | 3.91 | **3.96** |
| attacking.pct_of_open_play | 49.32 | 50.68 | **50** |
| attacking.stretch_m | 9.51 | 9.51 | **9.51** |
| attacking.width_m | 16.84 | 17.21 | **17.03** |
| defending.anchor_dist_m.defender | 7.27 | 7.25 | **7.26** |
| defending.anchor_dist_m.forward | 14.89 | 14.21 | **14.55** |
| defending.anchor_dist_m.goalkeeper | 1.39 | 1.32 | **1.35** |
| defending.anchor_dist_m.midfielder | 14.58 | 15.90 | **15.24** |
| defending.anchor_dist_shape_m.defender | 8.05 | 8.07 | **8.06** |
| defending.anchor_dist_shape_m.forward | 9.72 | 9.11 | **9.42** |
| defending.anchor_dist_shape_m.midfielder | 9.88 | 11.78 | **10.83** |
| defending.bbox_area_m2 | 335.0 | 334.2 | **334.6** |
| defending.bbox_depth_m | 20.54 | 19.86 | **20.20** |
| defending.bbox_width_m | 15.98 | 16.40 | **16.19** |
| defending.length_m | 20.54 | 19.86 | **20.20** |
| defending.line_x_std_m | 6.46 | 6.04 | **6.25** |
| defending.line_x_variance_m2 | 64.07 | 56.68 | **60.38** |
| defending.nearest_mate_mean_m | 10.53 | 10.68 | **10.60** |
| defending.nearest_mate_p10_m | 4.05 | 4.61 | **4.33** |
| defending.pct_of_open_play | 50.68 | 49.32 | **50** |
| defending.pct_outfield_behind_ball | 64.60 | 68.52 | **66.56** |
| defending.stretch_m | 9.66 | 9.55 | **9.61** |
| defending.swarm2_pct | 0.12 | 0.11 | **0.11** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.98 | 16.40 | **16.19** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 26.99 | 25.33 | **26.16** |
| counterpress_pct | 23.26 | 36.79 | **30.02** |
| forward_recovery_speed_mps_0_5s | 6.53 | 6.26 | **6.39** |
| forward_sprint_share_0_5s | 66.17 | 58.86 | **62.52** |
| forward_sprint_share_0_5s_7mps | 50.48 | 44.28 | **47.38** |
| forwards_staying_high_mean | 0.79 | 0.77 | **0.78** |
| in_shape_at_turnover_pct | 78.56 | 77.20 | **77.88** |
| mid_recovery_speed_mps_0_5s | 6.31 | 6.36 | **6.33** |
| mid_sprint_share_0_5s | 62.04 | 62.32 | **62.18** |
| mid_sprint_share_0_5s_7mps | 51.15 | 50.48 | **50.82** |
| outfield_stamina_end_permille | 764.8 | 750.8 | **757.8** |
| pct_outfield_behind_ball_at_3s | 63.56 | 69.82 | **66.69** |
| pct_outfield_behind_ball_at_6s | 61.97 | 68.97 | **65.47** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 15.05 | 8.12 | **11.59** |
| time_to_shape_s | 0.60 | 0.49 | **0.55** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 25.07 | 14.55 | **19.81** |
| time_to_shape_static_s | 0.14 | 0.24 | **0.19** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.11 | 19.55 | **18.83** |
| cluster_pct | 2.41 | 6.91 | **4.66** |
| depth_m | 21.20 | 19.93 | **20.56** |
| forward_options_mean | 0.31 | 0.30 | **0.30** |
| nearest_option_dist_m | 12.27 | 12.18 | **12.23** |
| open_options_mean | 1.52 | 1.47 | **1.49** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 75.06 | 74.58 | **74.82** |
| passes_completed_tracked | 132.3 | 127.3 | **129.8** |
| release_pass_completed_pct | 74.33 | 81.64 | **77.99** |
| releases_per_10min | 15.33 | 16.33 | **15.83** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 3.67 | 1.00 | **2.33** |
| ticks_with_le1_option_pct | 46.30 | 48.32 | **47.31** |
| width_m | 16.48 | 16.49 | **16.49** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.75 | 10.98 | **10.86** |
| accel_gt10_pct | 50.22 | 51.29 | **50.76** |
| accel_mean_mps2 | 10.72 | 10.96 | **10.84** |
| class_time_pct.0 | 11.87 | 12.26 | **12.07** |
| class_time_pct.1 | 7.76 | 7.30 | **7.53** |
| class_time_pct.2 | 65.97 | 66.17 | **66.07** |
| class_time_pct.3 | 14.40 | 14.28 | **14.34** |
| dspeed_max_mps_per_tick | 4.04 | 3.67 | **3.85** |
| heading_change_p95_deg_per_tick_gt3mps | 3.41 | 3.41 | **3.41** |
| heading_change_pct.0_10 | 99.46 | 99.44 | **99.45** |
| heading_change_pct.10_45 | 0.52 | 0.54 | **0.53** |
| heading_change_pct.45_90 | 0.02 | 0.02 | **0.02** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 16.53 | 16.88 | **16.71** |
| lateral_accel_mean_mps2 | 8.07 | 8.23 | **8.15** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 113.0 | 107.0 | **110.0** |
| side_flips_by_class.0_share_pct | 37.17 | 36.39 | **36.78** |
| side_flips_by_class.1_per_player_min | 45.20 | 46.19 | **45.69** |
| side_flips_by_class.1_share_pct | 9.71 | 9.35 | **9.53** |
| side_flips_by_class.2_per_player_min | 23.97 | 24.34 | **24.16** |
| side_flips_by_class.2_share_pct | 43.76 | 44.71 | **44.24** |
| side_flips_by_class.3_per_player_min | 23.52 | 24.12 | **23.82** |
| side_flips_by_class.3_share_pct | 9.36 | 9.55 | **9.45** |
| side_flips_cause.desired_per_player_min | 15.20 | 14.38 | **14.79** |
| side_flips_cause.filter_per_player_min | 17.39 | 17.73 | **17.56** |
| side_flips_cause.limiter_per_player_min | 1.85 | 2.33 | **2.09** |
| side_flips_cause.sampler_per_player_min | 1.68 | 1.59 | **1.63** |
| side_flips_per_player_min | 36.13 | 36.03 | **36.08** |
| side_flips_schmitt_per_player_min | 40.23 | 39.83 | **40.03** |
| side_flips_speed_ge3_per_player_min | 46.70 | 46.81 | **46.75** |
| side_flips_speed_lt3_per_player_min | 12.70 | 11.09 | **11.89** |
| speed_oscillation_pct | 4.48 | 4.43 | **4.45** |
| turn_rate_mean_deg_per_s | 100.4 | 100.1 | **100.2** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 1.63 | 1.63 | **1.63** |
| any.stuck_mean_ticks | 24.03 | 24.03 | **24.03** |
| any.stuck_pairs | 6.67 | 6.67 | **6.67** |
| any.ticks_gt1cm_per_min | 4.20 | 4.20 | **4.20** |
| any.ticks_per_min | 19.30 | 19.30 | **19.30** |
| correction_vel_corrected_p50_mps | 0.56 | 0.52 | **0.54** |
| correction_vel_corrected_p99_mps | 13.29 | 12.39 | **12.84** |
| correction_vel_corrected_pct | 0.08 | 0.07 | **0.08** |
| correction_vel_max_mps | 13.51 | 12.82 | **13.17** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.06 | 0.05 | **0.06** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 1.60 | 1.60 | **1.60** |
| opponent.stuck_mean_ticks | 24.03 | 24.03 | **24.03** |
| opponent.stuck_pairs | 6.67 | 6.67 | **6.67** |
| opponent.ticks_gt1cm_per_min | 4.20 | 4.20 | **4.20** |
| opponent.ticks_per_min | 19.10 | 19.10 | **19.10** |
| teammate.depth_max_m | 0.00 | 0 | **0.00** |
| teammate.depth_mean_m | 0.00 | 0 | **0.00** |
| teammate.events_per_min | 0.03 | 0 | **0.02** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0 | **0** |
| teammate.ticks_per_min | 0.20 | 0 | **0.10** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 11.70 | 11.70 | **11.70** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 733.9 | 733.9 | **733.9** |
| depth.max_cm | 1.51 | 1.51 | **1.51** |
| depth.mean_cm | 0.61 | 0.61 | **0.61** |
| depth.onset_closing_speed_mean_mps | 2.23 | 2.23 | **2.23** |
| depth.onset_closing_speed_shallow_mean_mps | 2.23 | 2.23 | **2.23** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 37.22 | 38.45 | **37.84** |
| dual_chaser_pct_of_loose | 16.52 | 15.77 | **16.15** |
| dual_chaser_ticks_per_min | 340.6 | 325.7 | **333.1** |
| engagers3_pct_of_carrier_ticks | 0.02 | 0 | **0.01** |
| engagers3_ticks_per_min | 0.13 | 0 | **0.07** |
| mark_steal_per_defender_min | 0.38 | 0.16 | **0.27** |
| max_simultaneous_chasers | 4.33 | 4.33 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 9.67 | 6.33 | **8** |
| headers_clear | 1 | 0.67 | **0.83** |
| headers_pass | 6 | 3 | **4.50** |
| headers_shot | 2.67 | 2.67 | **2.67** |
| jumps_gk | 17 | 17.67 | **17.33** |
| jumps_outfield | 19.67 | 15.67 | **17.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.19 | 20.20 | 31-46 |
| width_m | 17.03 | 16.19 | 35-48 |
| stretch_m | 9.51 | 9.61 | 7-16 |
| nearest_mate_mean_m | 10.56 | 10.60 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.96 | 4.33 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 legendary vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `f309f71113345a72` | |
| 2 | `d1b504d0370dd76a` | |
| 3 | `ba390afa363878ef` | |

Match meta (mean over seeds): goals_total = 3.67, open_play_minutes = 10.00, open_play_pct_of_ticks = 94.45, shots_total = 51, ticks_simulated = 38124.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 0 | **0.17** |
| goals | 0.33 | 3.33 | **1.83** |
| offsides | 0.67 | 1.33 | **1** |
| passes_completed_pct | 90.59 | 89.54 | **90.06** |
| possession_pct | 47.78 | 52.22 | **50** |
| shots | 24 | 27 | **25.50** |
| shots_on_target | 20.33 | 22.33 | **21.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 24 | 27 | **25.50** |
| goals_per_shot | 0.01 | 0.13 | **0.07** |
| mean_distance_m | 13.75 | 13.40 | **13.57** |
| outside_box_pct | 71.99 | 62.55 | **67.27** |
| penalties | 0 | 0 | **0** |
| per_10min | 24.00 | 26.99 | **25.49** |
| sot_pct | 84.93 | 82.79 | **83.86** |
| xg | 3.02 | 3.73 | **3.38** |
| xg_per_10min | 3.02 | 3.73 | **3.37** |
| xg_per_shot | 0.13 | 0.14 | **0.13** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 162.6 | 161.0 | **161.8** |
| clearances_per_10min | 3.33 | 1.67 | **2.50** |
| completion.ground_pct | 93.10 | 95.21 | **94.15** |
| completion.lofted_pct | 52.22 | 31.97 | **42.10** |
| completion.switch_pct | 75.36 | 64.50 | **69.93** |
| completion.through_pct | 91.90 | 95.11 | **93.50** |
| completion_pct | 88.65 | 86.96 | **87.81** |
| forward_share_pct | 63.46 | 66.06 | **64.76** |
| ground_share_pct | 46.65 | 44.32 | **45.48** |
| intercepted_pct | 7.10 | 7.66 | **7.38** |
| lofted_share_pct | 9.50 | 13.04 | **11.27** |
| mean_length_m | 13.62 | 13.78 | **13.70** |
| restart_passes_per_10min | 13.33 | 13.33 | **13.33** |
| switch_share_pct | 5.50 | 6.00 | **5.75** |
| through_share_pct | 43.85 | 42.65 | **43.25** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 8.33 | 7.00 | **7.66** |
| interceptions_per_10min | 12.33 | 11.33 | **11.83** |
| tackle_attempts_per_10min | 6.00 | 10.00 | **8.00** |
| tackle_success_pct | 65.40 | 68.89 | **67.15** |
| tackles_won_per_10min | 3.67 | 6.67 | **5.17** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.39 | 0.36 | **0.37** |
| closing_down_median_s | 0.26 | 0.09 | **0.18** |
| closing_down_unpressed_pct | 62.18 | 64.85 | **63.52** |
| pressure_share_pct | 17.73 | 18.85 | **18.29** |
| receptions_per_10min | 175.0 | 178.0 | **176.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 33.33 | **16.67** |
| goals_within_10s_per_10min | 0 | 1.33 | **0.67** |
| high_turnovers_won_per_10min | 4.00 | 5.00 | **4.50** |
| shot_pct_of_high_turnovers | 80.56 | 83.33 | **81.94** |
| shots_within_10s_per_10min | 3.00 | 4.33 | **3.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0.33 | **0.17** |
| fouls | 0.33 | 0 | **0.17** |
| fouls.challenge_per_10min | 0.33 | 0 | **0.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 0 | **0.17** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 11.66 | 10.33 | **11.00** |
| controlled_player_episodes_per_10min | 46.99 | 49.32 | **48.16** |
| episodes_per_10min | 97.31 | 97.31 | **97.31** |
| initiated_per_10min | 47.99 | 49.32 | **48.66** |
| off_ball_episodes_per_10min | 75.32 | 75.32 | **75.32** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 53.25 | 60.32 | **56.78** |
| catches | 10.67 | 12.67 | **11.67** |
| claims_non_save | 2.33 | 1 | **1.67** |
| dive.count | 18.33 | 18.33 | **18.33** |
| dive.down_max_ticks | 37 | 34.33 | **35.67** |
| dive.down_mean_ticks | 22.22 | 23.80 | **23.01** |
| dive.duration_max_ticks | 50.33 | 45 | **47.67** |
| dive.duration_mean_ticks | 31.03 | 31.91 | **31.47** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 5.26 | 0 | **2.63** |
| dive.live_ball_down.airborne_ticks_per_10min | 238.9 | 219.6 | **229.3** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 252.9 | 227.3 | **240.1** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 50.99 | 37.99 | **44.49** |
| dive.live_ball_down_ticks | 304 | 265.3 | **284.7** |
| dive.live_ball_down_ticks_per_10min | 303.9 | 265.3 | **284.6** |
| dive.per_10min | 18.33 | 18.33 | **18.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 60.38 | 61.96 | **61.17** |
| excursion_mean_s | 0.26 | 0.54 | **0.40** |
| excursions_gt1s_per_10min | 0 | 0.33 | **0.17** |
| gathers | 13 | 13.67 | **13.33** |
| goals_conceded | 3.33 | 0.33 | **1.83** |
| goals_conceded_gk_gt3m_off_line | 1.67 | 0.33 | **1** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.92 | 1.84 | **1.88** |
| hands.hold_mean_s | 1.12 | 1.23 | **1.18** |
| hands.holds | 12.33 | 13 | **12.67** |
| line_dist_at_conceded_shot_mean_m | 2.87 | 1.08 | **1.98** |
| line_dist_max_m | 5.64 | 6.01 | **5.83** |
| line_dist_mean_m | 3.01 | 3.04 | **3.03** |
| parries | 9.33 | 8.33 | **8.83** |
| parry_central_rest_pct | 6.67 | 0 | **3.33** |
| pct_outside_6yd | 0.04 | 0.09 | **0.07** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 0.33 | 0.33 | **0.33** |
| rush_per_10min | 0.33 | 0.33 | **0.33** |
| saves | 20 | 21 | **20.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 7.11 | 8.55 | **7.83** |
| attacking.anchor_dist_m.forward | 14.79 | 15.24 | **15.01** |
| attacking.anchor_dist_m.goalkeeper | 1.28 | 1.25 | **1.26** |
| attacking.anchor_dist_m.midfielder | 14.69 | 17.68 | **16.19** |
| attacking.anchor_dist_shape_m.defender | 6.56 | 7.20 | **6.88** |
| attacking.anchor_dist_shape_m.forward | 9.87 | 10.62 | **10.24** |
| attacking.anchor_dist_shape_m.midfielder | 9.52 | 12.92 | **11.22** |
| attacking.bbox_area_m2 | 341.6 | 343.9 | **342.7** |
| attacking.bbox_depth_m | 19.37 | 19.00 | **19.19** |
| attacking.bbox_width_m | 16.84 | 17.21 | **17.03** |
| attacking.length_m | 19.37 | 19.00 | **19.19** |
| attacking.nearest_mate_mean_m | 10.58 | 10.54 | **10.56** |
| attacking.nearest_mate_p10_m | 4.01 | 3.91 | **3.96** |
| attacking.pct_of_open_play | 49.32 | 50.68 | **50** |
| attacking.stretch_m | 9.51 | 9.51 | **9.51** |
| attacking.width_m | 16.84 | 17.21 | **17.03** |
| defending.anchor_dist_m.defender | 7.27 | 7.25 | **7.26** |
| defending.anchor_dist_m.forward | 14.89 | 14.21 | **14.55** |
| defending.anchor_dist_m.goalkeeper | 1.39 | 1.32 | **1.35** |
| defending.anchor_dist_m.midfielder | 14.58 | 15.90 | **15.24** |
| defending.anchor_dist_shape_m.defender | 8.05 | 8.07 | **8.06** |
| defending.anchor_dist_shape_m.forward | 9.72 | 9.11 | **9.42** |
| defending.anchor_dist_shape_m.midfielder | 9.88 | 11.78 | **10.83** |
| defending.bbox_area_m2 | 335.0 | 334.2 | **334.6** |
| defending.bbox_depth_m | 20.54 | 19.86 | **20.20** |
| defending.bbox_width_m | 15.98 | 16.40 | **16.19** |
| defending.length_m | 20.54 | 19.86 | **20.20** |
| defending.line_x_std_m | 6.46 | 6.04 | **6.25** |
| defending.line_x_variance_m2 | 64.07 | 56.68 | **60.38** |
| defending.nearest_mate_mean_m | 10.53 | 10.68 | **10.60** |
| defending.nearest_mate_p10_m | 4.05 | 4.61 | **4.33** |
| defending.pct_of_open_play | 50.68 | 49.32 | **50** |
| defending.pct_outfield_behind_ball | 64.60 | 68.52 | **66.56** |
| defending.stretch_m | 9.66 | 9.55 | **9.61** |
| defending.swarm2_pct | 0.12 | 0.11 | **0.11** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.98 | 16.40 | **16.19** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 26.99 | 25.33 | **26.16** |
| counterpress_pct | 23.26 | 36.79 | **30.02** |
| forward_recovery_speed_mps_0_5s | 6.53 | 6.26 | **6.39** |
| forward_sprint_share_0_5s | 66.17 | 58.86 | **62.52** |
| forward_sprint_share_0_5s_7mps | 50.48 | 44.28 | **47.38** |
| forwards_staying_high_mean | 0.79 | 0.77 | **0.78** |
| in_shape_at_turnover_pct | 78.56 | 77.20 | **77.88** |
| mid_recovery_speed_mps_0_5s | 6.31 | 6.36 | **6.33** |
| mid_sprint_share_0_5s | 62.04 | 62.32 | **62.18** |
| mid_sprint_share_0_5s_7mps | 51.15 | 50.48 | **50.82** |
| outfield_stamina_end_permille | 764.8 | 750.8 | **757.8** |
| pct_outfield_behind_ball_at_3s | 63.56 | 69.82 | **66.69** |
| pct_outfield_behind_ball_at_6s | 61.97 | 68.97 | **65.47** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 15.05 | 8.12 | **11.59** |
| time_to_shape_s | 0.60 | 0.49 | **0.55** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 25.07 | 14.55 | **19.81** |
| time_to_shape_static_s | 0.14 | 0.24 | **0.19** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.11 | 19.55 | **18.83** |
| cluster_pct | 2.41 | 6.91 | **4.66** |
| depth_m | 21.20 | 19.93 | **20.56** |
| forward_options_mean | 0.31 | 0.30 | **0.30** |
| nearest_option_dist_m | 12.27 | 12.18 | **12.23** |
| open_options_mean | 1.52 | 1.47 | **1.49** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 75.06 | 74.58 | **74.82** |
| passes_completed_tracked | 132.3 | 127.3 | **129.8** |
| release_pass_completed_pct | 74.33 | 81.64 | **77.99** |
| releases_per_10min | 15.33 | 16.33 | **15.83** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 3.67 | 1.00 | **2.33** |
| ticks_with_le1_option_pct | 46.30 | 48.32 | **47.31** |
| width_m | 16.48 | 16.49 | **16.49** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.75 | 10.98 | **10.86** |
| accel_gt10_pct | 50.22 | 51.29 | **50.76** |
| accel_mean_mps2 | 10.72 | 10.96 | **10.84** |
| class_time_pct.0 | 11.87 | 12.26 | **12.07** |
| class_time_pct.1 | 7.76 | 7.30 | **7.53** |
| class_time_pct.2 | 65.97 | 66.17 | **66.07** |
| class_time_pct.3 | 14.40 | 14.28 | **14.34** |
| dspeed_max_mps_per_tick | 4.04 | 3.67 | **3.85** |
| heading_change_p95_deg_per_tick_gt3mps | 3.41 | 3.41 | **3.41** |
| heading_change_pct.0_10 | 99.46 | 99.44 | **99.45** |
| heading_change_pct.10_45 | 0.52 | 0.54 | **0.53** |
| heading_change_pct.45_90 | 0.02 | 0.02 | **0.02** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 16.53 | 16.88 | **16.71** |
| lateral_accel_mean_mps2 | 8.07 | 8.23 | **8.15** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 113.0 | 107.0 | **110.0** |
| side_flips_by_class.0_share_pct | 37.17 | 36.39 | **36.78** |
| side_flips_by_class.1_per_player_min | 45.20 | 46.19 | **45.69** |
| side_flips_by_class.1_share_pct | 9.71 | 9.35 | **9.53** |
| side_flips_by_class.2_per_player_min | 23.97 | 24.34 | **24.16** |
| side_flips_by_class.2_share_pct | 43.76 | 44.71 | **44.24** |
| side_flips_by_class.3_per_player_min | 23.52 | 24.12 | **23.82** |
| side_flips_by_class.3_share_pct | 9.36 | 9.55 | **9.45** |
| side_flips_cause.desired_per_player_min | 15.20 | 14.38 | **14.79** |
| side_flips_cause.filter_per_player_min | 17.39 | 17.73 | **17.56** |
| side_flips_cause.limiter_per_player_min | 1.85 | 2.33 | **2.09** |
| side_flips_cause.sampler_per_player_min | 1.68 | 1.59 | **1.63** |
| side_flips_per_player_min | 36.13 | 36.03 | **36.08** |
| side_flips_schmitt_per_player_min | 40.23 | 39.83 | **40.03** |
| side_flips_speed_ge3_per_player_min | 46.70 | 46.81 | **46.75** |
| side_flips_speed_lt3_per_player_min | 12.70 | 11.09 | **11.89** |
| speed_oscillation_pct | 4.48 | 4.43 | **4.45** |
| turn_rate_mean_deg_per_s | 100.4 | 100.1 | **100.2** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 1.63 | 1.63 | **1.63** |
| any.stuck_mean_ticks | 24.03 | 24.03 | **24.03** |
| any.stuck_pairs | 6.67 | 6.67 | **6.67** |
| any.ticks_gt1cm_per_min | 4.20 | 4.20 | **4.20** |
| any.ticks_per_min | 19.30 | 19.30 | **19.30** |
| correction_vel_corrected_p50_mps | 0.56 | 0.52 | **0.54** |
| correction_vel_corrected_p99_mps | 13.29 | 12.39 | **12.84** |
| correction_vel_corrected_pct | 0.08 | 0.07 | **0.08** |
| correction_vel_max_mps | 13.51 | 12.82 | **13.17** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.06 | 0.05 | **0.06** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 1.60 | 1.60 | **1.60** |
| opponent.stuck_mean_ticks | 24.03 | 24.03 | **24.03** |
| opponent.stuck_pairs | 6.67 | 6.67 | **6.67** |
| opponent.ticks_gt1cm_per_min | 4.20 | 4.20 | **4.20** |
| opponent.ticks_per_min | 19.10 | 19.10 | **19.10** |
| teammate.depth_max_m | 0.00 | 0 | **0.00** |
| teammate.depth_mean_m | 0.00 | 0 | **0.00** |
| teammate.events_per_min | 0.03 | 0 | **0.02** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0 | **0** |
| teammate.ticks_per_min | 0.20 | 0 | **0.10** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 11.70 | 11.70 | **11.70** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 733.9 | 733.9 | **733.9** |
| depth.max_cm | 1.51 | 1.51 | **1.51** |
| depth.mean_cm | 0.61 | 0.61 | **0.61** |
| depth.onset_closing_speed_mean_mps | 2.23 | 2.23 | **2.23** |
| depth.onset_closing_speed_shallow_mean_mps | 2.23 | 2.23 | **2.23** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 37.22 | 38.45 | **37.84** |
| dual_chaser_pct_of_loose | 16.52 | 15.77 | **16.15** |
| dual_chaser_ticks_per_min | 340.6 | 325.7 | **333.1** |
| engagers3_pct_of_carrier_ticks | 0.02 | 0 | **0.01** |
| engagers3_ticks_per_min | 0.13 | 0 | **0.07** |
| mark_steal_per_defender_min | 0.38 | 0.16 | **0.27** |
| max_simultaneous_chasers | 4.33 | 4.33 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 9.67 | 6.33 | **8** |
| headers_clear | 1 | 0.67 | **0.83** |
| headers_pass | 6 | 3 | **4.50** |
| headers_shot | 2.67 | 2.67 | **2.67** |
| jumps_gk | 17 | 17.67 | **17.33** |
| jumps_outfield | 19.67 | 15.67 | **17.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.19 | 20.20 | 31-46 |
| width_m | 17.03 | 16.19 | 35-48 |
| stretch_m | 9.51 | 9.61 | 7-16 |
| nearest_mate_mean_m | 10.56 | 10.60 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.96 | 4.33 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 11v11 amateur vs amateur (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `5c1729b2ee227af2` | |
| 2 | `66dbd38acd184e8d` | |
| 3 | `20ba2cf190e831ad` | |

Match meta (mean over seeds): goals_total = 9.67, open_play_minutes = 10.01, open_play_pct_of_ticks = 91.02, shots_total = 45.67, ticks_simulated = 39618.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 6 | 3.67 | **4.83** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 93.24 | 90.43 | **91.84** |
| possession_pct | 53.30 | 46.70 | **50** |
| shots | 25.33 | 20.33 | **22.83** |
| shots_on_target | 19 | 17 | **18** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 25.33 | 20.33 | **22.83** |
| goals_per_shot | 0.22 | 0.18 | **0.20** |
| mean_distance_m | 14.96 | 15.62 | **15.29** |
| outside_box_pct | 25.31 | 28.93 | **27.12** |
| penalties | 0 | 0 | **0** |
| per_10min | 25.30 | 20.31 | **22.80** |
| sot_pct | 74.14 | 82.76 | **78.45** |
| xg | 2.97 | 2.33 | **2.65** |
| xg_per_10min | 2.96 | 2.33 | **2.64** |
| xg_per_shot | 0.12 | 0.11 | **0.12** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 118.5 | 120.2 | **119.3** |
| clearances_per_10min | 1.00 | 0.33 | **0.66** |
| completion.ground_pct | 93.01 | 89.99 | **91.50** |
| completion.lofted_pct | NaN | 0 | **0** |
| completion_pct | 93.01 | 89.25 | **91.13** |
| forward_share_pct | 72.24 | 68.54 | **70.39** |
| ground_share_pct | 100 | 99.17 | **99.58** |
| intercepted_pct | 6.99 | 10.17 | **8.58** |
| lofted_share_pct | 0 | 0.83 | **0.42** |
| mean_length_m | 12.72 | 12.55 | **12.63** |
| restart_passes_per_10min | 8.65 | 10.32 | **9.49** |
| switch_share_pct | 0 | 0 | **0** |
| through_share_pct | 0 | 0 | **0** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 11.98 | 8.32 | **10.15** |
| interceptions_per_10min | 11.98 | 8.32 | **10.15** |
| tackle_attempts_per_10min | 4.66 | 8.98 | **6.82** |
| tackle_success_pct | 75 | 59.26 | **67.13** |
| tackles_won_per_10min | 3.33 | 5.33 | **4.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.57 | 0.57 | **0.57** |
| closing_down_median_s | 0.32 | 0.27 | **0.29** |
| closing_down_unpressed_pct | 52.58 | 50.08 | **51.33** |
| pressure_share_pct | 34.47 | 36.91 | **35.69** |
| receptions_per_10min | 137.5 | 145.8 | **141.6** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 25.76 | 20.63 | **23.20** |
| goals_within_10s_per_10min | 2.33 | 1.33 | **1.83** |
| high_turnovers_won_per_10min | 8.65 | 6.33 | **7.49** |
| shot_pct_of_high_turnovers | 87.27 | 73.81 | **80.54** |
| shots_within_10s_per_10min | 9.32 | 4.99 | **7.16** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0 | **0** |
| fouls | 0 | 0 | **0** |
| fouls.challenge_per_10min | 0 | 0 | **0** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 25.63 | 17.31 | **21.47** |
| controlled_player_episodes_per_10min | 52.26 | 50.93 | **51.60** |
| episodes_per_10min | 101.9 | 101.9 | **101.9** |
| initiated_per_10min | 48.93 | 52.93 | **50.93** |
| off_ball_episodes_per_10min | 58.93 | 58.93 | **58.93** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 10.62 | 41.27 | **25.95** |
| catches | 1.67 | 5 | **3.33** |
| claims_non_save | 1 | 1.33 | **1.17** |
| dive.count | 13.67 | 17 | **15.33** |
| dive.down_max_ticks | 38 | 34 | **36** |
| dive.down_mean_ticks | 18.48 | 22.63 | **20.55** |
| dive.duration_max_ticks | 46.67 | 44.67 | **45.67** |
| dive.duration_mean_ticks | 25.74 | 28.37 | **27.06** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 12.02 | 23.32 | **17.67** |
| dive.live_ball_down.airborne_ticks_per_10min | 192.4 | 182.4 | **187.4** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 203.1 | 190.0 | **196.5** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0.33 | 0 | **0.17** |
| dive.live_ball_down.scramble_ticks_per_10min | 51.60 | 43.24 | **47.42** |
| dive.live_ball_down_ticks | 255.3 | 233.7 | **244.5** |
| dive.live_ball_down_ticks_per_10min | 255.0 | 233.3 | **244.1** |
| dive.per_10min | 13.65 | 16.97 | **15.31** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 49.59 | 57.46 | **53.53** |
| excursion_mean_s | 0.90 | 1.13 | **1.02** |
| excursions_gt1s_per_10min | 2.00 | 3.99 | **3.00** |
| gathers | 2.67 | 6.33 | **4.50** |
| goals_conceded | 3.67 | 6 | **4.83** |
| goals_conceded_gk_gt3m_off_line | 2.33 | 4.67 | **3.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.09 | 1.66 | **1.38** |
| hands.hold_mean_s | 0.97 | 1.28 | **1.12** |
| hands.holds | 1.67 | 5.67 | **3.67** |
| line_dist_at_conceded_shot_mean_m | 3.99 | 4.87 | **4.43** |
| line_dist_max_m | 7.50 | 7.81 | **7.65** |
| line_dist_mean_m | 4.50 | 4.54 | **4.52** |
| parries | 11 | 7.67 | **9.33** |
| parry_central_rest_pct | 3.03 | 0 | **1.52** |
| pct_outside_6yd | 0.79 | 1.42 | **1.10** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 5 | 7.67 | **6.33** |
| rush_per_10min | 5.00 | 7.65 | **6.33** |
| saves | 12.67 | 12.67 | **12.67** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 21.03 | 22.33 | **21.68** |
| attacking.anchor_dist_m.forward | 24.72 | 25.26 | **24.99** |
| attacking.anchor_dist_m.goalkeeper | 2.21 | 2.21 | **2.21** |
| attacking.anchor_dist_m.midfielder | 18.94 | 17.83 | **18.39** |
| attacking.anchor_dist_shape_m.defender | 16.56 | 17.06 | **16.81** |
| attacking.anchor_dist_shape_m.forward | 17.14 | 19.40 | **18.27** |
| attacking.anchor_dist_shape_m.midfielder | 10.32 | 9.55 | **9.93** |
| attacking.bbox_area_m2 | 1951.6 | 2011.6 | **1981.6** |
| attacking.bbox_depth_m | 42.83 | 42.76 | **42.79** |
| attacking.bbox_width_m | 44.19 | 45.55 | **44.87** |
| attacking.length_m | 42.83 | 42.76 | **42.79** |
| attacking.nearest_mate_mean_m | 11.97 | 12.06 | **12.02** |
| attacking.nearest_mate_p10_m | 5.49 | 5.40 | **5.44** |
| attacking.pct_of_open_play | 52.84 | 47.16 | **50** |
| attacking.stretch_m | 19.17 | 19.27 | **19.22** |
| attacking.width_m | 44.19 | 45.55 | **44.87** |
| defending.anchor_dist_m.defender | 17.67 | 19.94 | **18.80** |
| defending.anchor_dist_m.forward | 29.43 | 29.60 | **29.52** |
| defending.anchor_dist_m.goalkeeper | 2.44 | 2.51 | **2.48** |
| defending.anchor_dist_m.midfielder | 18.42 | 18.42 | **18.42** |
| defending.anchor_dist_shape_m.defender | 16.48 | 16.78 | **16.63** |
| defending.anchor_dist_shape_m.forward | 19.49 | 20.05 | **19.77** |
| defending.anchor_dist_shape_m.midfielder | 9.56 | 8.96 | **9.26** |
| defending.bbox_area_m2 | 1377.9 | 1351.1 | **1364.5** |
| defending.bbox_depth_m | 36.49 | 35.13 | **35.81** |
| defending.bbox_width_m | 36.02 | 36.22 | **36.12** |
| defending.length_m | 36.49 | 35.13 | **35.81** |
| defending.line_x_std_m | 4.58 | 4.57 | **4.57** |
| defending.line_x_variance_m2 | 49.10 | 47.16 | **48.13** |
| defending.nearest_mate_mean_m | 10.08 | 9.94 | **10.01** |
| defending.nearest_mate_p10_m | 5.24 | 4.77 | **5.00** |
| defending.pct_of_open_play | 47.16 | 52.84 | **50** |
| defending.pct_outfield_behind_ball | 78.64 | 74.88 | **76.76** |
| defending.stretch_m | 15.93 | 15.84 | **15.88** |
| defending.swarm2_pct | 0.43 | 1.57 | **1.00** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 36.02 | 36.22 | **36.12** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 22.97 | 23.30 | **23.13** |
| counterpress_pct | 40.57 | 33.07 | **36.82** |
| forward_recovery_speed_mps_0_5s | 7.41 | 7.32 | **7.36** |
| forward_sprint_share_0_5s | 74.80 | 73.15 | **73.97** |
| forward_sprint_share_0_5s_7mps | 64.29 | 63.30 | **63.80** |
| forwards_staying_high_mean | 1.22 | 1.52 | **1.37** |
| in_shape_at_turnover_pct | 70.60 | 57.21 | **63.91** |
| mid_recovery_speed_mps_0_5s | 6.43 | 6.54 | **6.49** |
| mid_sprint_share_0_5s | 60.32 | 61.26 | **60.79** |
| mid_sprint_share_0_5s_7mps | 48.40 | 48.55 | **48.48** |
| outfield_stamina_end_permille | 942.1 | 940.2 | **941.1** |
| pct_outfield_behind_ball_at_3s | 72.17 | 64.32 | **68.25** |
| pct_outfield_behind_ball_at_6s | 79.05 | 70.61 | **74.83** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 11.80 | 20.02 | **15.91** |
| time_to_shape_s | 0.88 | 1.44 | **1.16** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 24.80 | 37.21 | **31.00** |
| time_to_shape_static_s | 0.33 | 0.79 | **0.56** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 27.59 | 24.78 | **26.19** |
| cluster_pct | 4.93 | 6.46 | **5.69** |
| depth_m | 44.20 | 43.44 | **43.82** |
| forward_options_mean | 0.71 | 0.71 | **0.71** |
| nearest_option_dist_m | 13.42 | 13.16 | **13.29** |
| open_options_mean | 2.97 | 3.25 | **3.11** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 68.08 | 72.08 | **70.08** |
| passes_completed_tracked | 108.3 | 101.3 | **104.8** |
| release_pass_completed_pct | 75 | 100 | **87.50** |
| releases_per_10min | 1.00 | 1.00 | **1.00** |
| run_abandon_per_10min | 0.33 | 0.33 | **0.33** |
| runs_in_behind_per_10min | 4.33 | 2.67 | **3.50** |
| ticks_with_le1_option_pct | 31.77 | 28.38 | **30.07** |
| width_m | 45.38 | 47.52 | **46.45** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.58 | 9.59 | **9.59** |
| accel_gt10_pct | 46.26 | 46.62 | **46.44** |
| accel_mean_mps2 | 9.56 | 9.58 | **9.57** |
| class_time_pct.0 | 5.41 | 4.88 | **5.14** |
| class_time_pct.1 | 3.59 | 4.02 | **3.81** |
| class_time_pct.2 | 69.19 | 70.61 | **69.90** |
| class_time_pct.3 | 21.81 | 20.49 | **21.15** |
| dspeed_max_mps_per_tick | 4.79 | 3.97 | **4.38** |
| heading_change_p95_deg_per_tick_gt3mps | 3.19 | 3.20 | **3.20** |
| heading_change_pct.0_10 | 99.70 | 99.67 | **99.68** |
| heading_change_pct.10_45 | 0.29 | 0.32 | **0.31** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 9.39 | 9.50 | **9.44** |
| lateral_accel_mean_mps2 | 7.30 | 7.38 | **7.34** |
| reversals_per_player_min | 0.01 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 77.75 | 82.69 | **80.22** |
| side_flips_by_class.0_share_pct | 20.34 | 19.17 | **19.76** |
| side_flips_by_class.1_per_player_min | 39.54 | 42.49 | **41.01** |
| side_flips_by_class.1_share_pct | 6.84 | 8.10 | **7.47** |
| side_flips_by_class.2_per_player_min | 16.17 | 16.67 | **16.42** |
| side_flips_by_class.2_share_pct | 54.17 | 55.90 | **55.03** |
| side_flips_by_class.3_per_player_min | 17.61 | 17.30 | **17.46** |
| side_flips_by_class.3_share_pct | 18.65 | 16.83 | **17.74** |
| side_flips_cause.desired_per_player_min | 4.90 | 5.12 | **5.01** |
| side_flips_cause.filter_per_player_min | 13.85 | 14.03 | **13.94** |
| side_flips_cause.limiter_per_player_min | 1.07 | 1.05 | **1.06** |
| side_flips_cause.sampler_per_player_min | 0.83 | 0.84 | **0.84** |
| side_flips_per_player_min | 20.64 | 21.05 | **20.84** |
| side_flips_schmitt_per_player_min | 33.11 | 34.08 | **33.59** |
| side_flips_speed_ge3_per_player_min | 24.32 | 24.27 | **24.30** |
| side_flips_speed_lt3_per_player_min | 10.10 | 11.36 | **10.73** |
| speed_oscillation_pct | 3.18 | 3.23 | **3.20** |
| turn_rate_mean_deg_per_s | 88.20 | 89.32 | **88.76** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 1.20 | 1.20 | **1.20** |
| any.stuck_mean_ticks | 28.56 | 28.56 | **28.56** |
| any.stuck_pairs | 4.67 | 4.67 | **4.67** |
| any.ticks_gt1cm_per_min | 3.79 | 3.79 | **3.79** |
| any.ticks_per_min | 13.87 | 13.87 | **13.87** |
| correction_vel_corrected_p50_mps | 1.39 | 0.50 | **0.94** |
| correction_vel_corrected_p99_mps | 11.42 | 13.41 | **12.42** |
| correction_vel_corrected_pct | 0.19 | 0.03 | **0.11** |
| correction_vel_max_mps | 13.83 | 13.47 | **13.65** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.18 | 0.02 | **0.10** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 1.20 | 1.20 | **1.20** |
| opponent.stuck_mean_ticks | 28.56 | 28.56 | **28.56** |
| opponent.stuck_pairs | 4.67 | 4.67 | **4.67** |
| opponent.ticks_gt1cm_per_min | 3.79 | 3.79 | **3.79** |
| opponent.ticks_per_min | 13.87 | 13.87 | **13.87** |
| teammate.depth_max_m | 0 | 0 | **0** |
| teammate.depth_mean_m | 0 | 0 | **0** |
| teammate.events_per_min | 0 | 0 | **0** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0 | **0** |
| teammate.ticks_per_min | 0 | 0 | **0** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 5.83 | 5.83 | **5.83** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 665.9 | 665.9 | **665.9** |
| depth.max_cm | 1.69 | 1.69 | **1.69** |
| depth.mean_cm | 0.62 | 0.62 | **0.62** |
| depth.onset_closing_speed_mean_mps | 1.51 | 1.51 | **1.51** |
| depth.onset_closing_speed_shallow_mean_mps | 1.51 | 1.51 | **1.51** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 36.90 | 36.70 | **36.80** |
| dual_chaser_pct_of_loose | 15.55 | 14.43 | **14.99** |
| dual_chaser_ticks_per_min | 247.2 | 229.4 | **238.3** |
| engagers3_pct_of_carrier_ticks | 0.19 | 0.44 | **0.31** |
| engagers3_ticks_per_min | 2.07 | 4.46 | **3.26** |
| mark_steal_per_defender_min | 0.24 | 0.23 | **0.23** |
| max_simultaneous_chasers | 5 | 4.33 | **4.67** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 2 | 1.67 | **1.83** |
| headers_clear | 0 | 0 | **0** |
| headers_pass | 0 | 0.33 | **0.17** |
| headers_shot | 2 | 1.33 | **1.67** |
| jumps_gk | 12 | 11 | **11.50** |
| jumps_outfield | 3.33 | 3.33 | **3.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 42.79 | 35.81 | 31-46 |
| width_m | 44.87 | 36.12 | 35-48 |
| stretch_m | 19.22 (outside) | 15.88 | 7-16 |
| nearest_mate_mean_m | 12.02 | 10.01 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.44 | 5.00 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 semi_pro vs semi_pro (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty semi_pro --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `5c1729b2ee227af2` | |
| 2 | `66dbd38acd184e8d` | |
| 3 | `20ba2cf190e831ad` | |

Match meta (mean over seeds): goals_total = 9.67, open_play_minutes = 10.01, open_play_pct_of_ticks = 91.02, shots_total = 45.67, ticks_simulated = 39618.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 6 | 3.67 | **4.83** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 93.24 | 90.43 | **91.84** |
| possession_pct | 53.30 | 46.70 | **50** |
| shots | 25.33 | 20.33 | **22.83** |
| shots_on_target | 19 | 17 | **18** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 25.33 | 20.33 | **22.83** |
| goals_per_shot | 0.22 | 0.18 | **0.20** |
| mean_distance_m | 14.96 | 15.62 | **15.29** |
| outside_box_pct | 25.31 | 28.93 | **27.12** |
| penalties | 0 | 0 | **0** |
| per_10min | 25.30 | 20.31 | **22.80** |
| sot_pct | 74.14 | 82.76 | **78.45** |
| xg | 2.97 | 2.33 | **2.65** |
| xg_per_10min | 2.96 | 2.33 | **2.64** |
| xg_per_shot | 0.12 | 0.11 | **0.12** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 118.5 | 120.2 | **119.3** |
| clearances_per_10min | 1.00 | 0.33 | **0.66** |
| completion.ground_pct | 93.01 | 89.99 | **91.50** |
| completion.lofted_pct | NaN | 0 | **0** |
| completion_pct | 93.01 | 89.25 | **91.13** |
| forward_share_pct | 72.24 | 68.54 | **70.39** |
| ground_share_pct | 100 | 99.17 | **99.58** |
| intercepted_pct | 6.99 | 10.17 | **8.58** |
| lofted_share_pct | 0 | 0.83 | **0.42** |
| mean_length_m | 12.72 | 12.55 | **12.63** |
| restart_passes_per_10min | 8.65 | 10.32 | **9.49** |
| switch_share_pct | 0 | 0 | **0** |
| through_share_pct | 0 | 0 | **0** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 11.98 | 8.32 | **10.15** |
| interceptions_per_10min | 11.98 | 8.32 | **10.15** |
| tackle_attempts_per_10min | 4.66 | 8.98 | **6.82** |
| tackle_success_pct | 75 | 59.26 | **67.13** |
| tackles_won_per_10min | 3.33 | 5.33 | **4.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.57 | 0.57 | **0.57** |
| closing_down_median_s | 0.32 | 0.27 | **0.29** |
| closing_down_unpressed_pct | 52.58 | 50.08 | **51.33** |
| pressure_share_pct | 34.47 | 36.91 | **35.69** |
| receptions_per_10min | 137.5 | 145.8 | **141.6** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 25.76 | 20.63 | **23.20** |
| goals_within_10s_per_10min | 2.33 | 1.33 | **1.83** |
| high_turnovers_won_per_10min | 8.65 | 6.33 | **7.49** |
| shot_pct_of_high_turnovers | 87.27 | 73.81 | **80.54** |
| shots_within_10s_per_10min | 9.32 | 4.99 | **7.16** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0 | **0** |
| fouls | 0 | 0 | **0** |
| fouls.challenge_per_10min | 0 | 0 | **0** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 25.63 | 17.31 | **21.47** |
| controlled_player_episodes_per_10min | 52.26 | 50.93 | **51.60** |
| episodes_per_10min | 101.9 | 101.9 | **101.9** |
| initiated_per_10min | 48.93 | 52.93 | **50.93** |
| off_ball_episodes_per_10min | 58.93 | 58.93 | **58.93** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 10.62 | 41.27 | **25.95** |
| catches | 1.67 | 5 | **3.33** |
| claims_non_save | 1 | 1.33 | **1.17** |
| dive.count | 13.67 | 17 | **15.33** |
| dive.down_max_ticks | 38 | 34 | **36** |
| dive.down_mean_ticks | 18.48 | 22.63 | **20.55** |
| dive.duration_max_ticks | 46.67 | 44.67 | **45.67** |
| dive.duration_mean_ticks | 25.74 | 28.37 | **27.06** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 12.02 | 23.32 | **17.67** |
| dive.live_ball_down.airborne_ticks_per_10min | 192.4 | 182.4 | **187.4** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 203.1 | 190.0 | **196.5** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0.33 | 0 | **0.17** |
| dive.live_ball_down.scramble_ticks_per_10min | 51.60 | 43.24 | **47.42** |
| dive.live_ball_down_ticks | 255.3 | 233.7 | **244.5** |
| dive.live_ball_down_ticks_per_10min | 255.0 | 233.3 | **244.1** |
| dive.per_10min | 13.65 | 16.97 | **15.31** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 49.59 | 57.46 | **53.53** |
| excursion_mean_s | 0.90 | 1.13 | **1.02** |
| excursions_gt1s_per_10min | 2.00 | 3.99 | **3.00** |
| gathers | 2.67 | 6.33 | **4.50** |
| goals_conceded | 3.67 | 6 | **4.83** |
| goals_conceded_gk_gt3m_off_line | 2.33 | 4.67 | **3.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.09 | 1.66 | **1.38** |
| hands.hold_mean_s | 0.97 | 1.28 | **1.12** |
| hands.holds | 1.67 | 5.67 | **3.67** |
| line_dist_at_conceded_shot_mean_m | 3.99 | 4.87 | **4.43** |
| line_dist_max_m | 7.50 | 7.81 | **7.65** |
| line_dist_mean_m | 4.50 | 4.54 | **4.52** |
| parries | 11 | 7.67 | **9.33** |
| parry_central_rest_pct | 3.03 | 0 | **1.52** |
| pct_outside_6yd | 0.79 | 1.42 | **1.10** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 5 | 7.67 | **6.33** |
| rush_per_10min | 5.00 | 7.65 | **6.33** |
| saves | 12.67 | 12.67 | **12.67** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 21.03 | 22.33 | **21.68** |
| attacking.anchor_dist_m.forward | 24.72 | 25.26 | **24.99** |
| attacking.anchor_dist_m.goalkeeper | 2.21 | 2.21 | **2.21** |
| attacking.anchor_dist_m.midfielder | 18.94 | 17.83 | **18.39** |
| attacking.anchor_dist_shape_m.defender | 16.56 | 17.06 | **16.81** |
| attacking.anchor_dist_shape_m.forward | 17.14 | 19.40 | **18.27** |
| attacking.anchor_dist_shape_m.midfielder | 10.32 | 9.55 | **9.93** |
| attacking.bbox_area_m2 | 1951.6 | 2011.6 | **1981.6** |
| attacking.bbox_depth_m | 42.83 | 42.76 | **42.79** |
| attacking.bbox_width_m | 44.19 | 45.55 | **44.87** |
| attacking.length_m | 42.83 | 42.76 | **42.79** |
| attacking.nearest_mate_mean_m | 11.97 | 12.06 | **12.02** |
| attacking.nearest_mate_p10_m | 5.49 | 5.40 | **5.44** |
| attacking.pct_of_open_play | 52.84 | 47.16 | **50** |
| attacking.stretch_m | 19.17 | 19.27 | **19.22** |
| attacking.width_m | 44.19 | 45.55 | **44.87** |
| defending.anchor_dist_m.defender | 17.67 | 19.94 | **18.80** |
| defending.anchor_dist_m.forward | 29.43 | 29.60 | **29.52** |
| defending.anchor_dist_m.goalkeeper | 2.44 | 2.51 | **2.48** |
| defending.anchor_dist_m.midfielder | 18.42 | 18.42 | **18.42** |
| defending.anchor_dist_shape_m.defender | 16.48 | 16.78 | **16.63** |
| defending.anchor_dist_shape_m.forward | 19.49 | 20.05 | **19.77** |
| defending.anchor_dist_shape_m.midfielder | 9.56 | 8.96 | **9.26** |
| defending.bbox_area_m2 | 1377.9 | 1351.1 | **1364.5** |
| defending.bbox_depth_m | 36.49 | 35.13 | **35.81** |
| defending.bbox_width_m | 36.02 | 36.22 | **36.12** |
| defending.length_m | 36.49 | 35.13 | **35.81** |
| defending.line_x_std_m | 4.58 | 4.57 | **4.57** |
| defending.line_x_variance_m2 | 49.10 | 47.16 | **48.13** |
| defending.nearest_mate_mean_m | 10.08 | 9.94 | **10.01** |
| defending.nearest_mate_p10_m | 5.24 | 4.77 | **5.00** |
| defending.pct_of_open_play | 47.16 | 52.84 | **50** |
| defending.pct_outfield_behind_ball | 78.64 | 74.88 | **76.76** |
| defending.stretch_m | 15.93 | 15.84 | **15.88** |
| defending.swarm2_pct | 0.43 | 1.57 | **1.00** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 36.02 | 36.22 | **36.12** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 22.97 | 23.30 | **23.13** |
| counterpress_pct | 40.57 | 33.07 | **36.82** |
| forward_recovery_speed_mps_0_5s | 7.41 | 7.32 | **7.36** |
| forward_sprint_share_0_5s | 74.80 | 73.15 | **73.97** |
| forward_sprint_share_0_5s_7mps | 64.29 | 63.30 | **63.80** |
| forwards_staying_high_mean | 1.22 | 1.52 | **1.37** |
| in_shape_at_turnover_pct | 70.60 | 57.21 | **63.91** |
| mid_recovery_speed_mps_0_5s | 6.43 | 6.54 | **6.49** |
| mid_sprint_share_0_5s | 60.32 | 61.26 | **60.79** |
| mid_sprint_share_0_5s_7mps | 48.40 | 48.55 | **48.48** |
| outfield_stamina_end_permille | 942.1 | 940.2 | **941.1** |
| pct_outfield_behind_ball_at_3s | 72.17 | 64.32 | **68.25** |
| pct_outfield_behind_ball_at_6s | 79.05 | 70.61 | **74.83** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 11.80 | 20.02 | **15.91** |
| time_to_shape_s | 0.88 | 1.44 | **1.16** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 24.80 | 37.21 | **31.00** |
| time_to_shape_static_s | 0.33 | 0.79 | **0.56** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 27.59 | 24.78 | **26.19** |
| cluster_pct | 4.93 | 6.46 | **5.69** |
| depth_m | 44.20 | 43.44 | **43.82** |
| forward_options_mean | 0.71 | 0.71 | **0.71** |
| nearest_option_dist_m | 13.42 | 13.16 | **13.29** |
| open_options_mean | 2.97 | 3.25 | **3.11** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 68.08 | 72.08 | **70.08** |
| passes_completed_tracked | 108.3 | 101.3 | **104.8** |
| release_pass_completed_pct | 75 | 100 | **87.50** |
| releases_per_10min | 1.00 | 1.00 | **1.00** |
| run_abandon_per_10min | 0.33 | 0.33 | **0.33** |
| runs_in_behind_per_10min | 4.33 | 2.67 | **3.50** |
| ticks_with_le1_option_pct | 31.77 | 28.38 | **30.07** |
| width_m | 45.38 | 47.52 | **46.45** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.58 | 9.59 | **9.59** |
| accel_gt10_pct | 46.26 | 46.62 | **46.44** |
| accel_mean_mps2 | 9.56 | 9.58 | **9.57** |
| class_time_pct.0 | 5.41 | 4.88 | **5.14** |
| class_time_pct.1 | 3.59 | 4.02 | **3.81** |
| class_time_pct.2 | 69.19 | 70.61 | **69.90** |
| class_time_pct.3 | 21.81 | 20.49 | **21.15** |
| dspeed_max_mps_per_tick | 4.79 | 3.97 | **4.38** |
| heading_change_p95_deg_per_tick_gt3mps | 3.19 | 3.20 | **3.20** |
| heading_change_pct.0_10 | 99.70 | 99.67 | **99.68** |
| heading_change_pct.10_45 | 0.29 | 0.32 | **0.31** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 9.39 | 9.50 | **9.44** |
| lateral_accel_mean_mps2 | 7.30 | 7.38 | **7.34** |
| reversals_per_player_min | 0.01 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 77.75 | 82.69 | **80.22** |
| side_flips_by_class.0_share_pct | 20.34 | 19.17 | **19.76** |
| side_flips_by_class.1_per_player_min | 39.54 | 42.49 | **41.01** |
| side_flips_by_class.1_share_pct | 6.84 | 8.10 | **7.47** |
| side_flips_by_class.2_per_player_min | 16.17 | 16.67 | **16.42** |
| side_flips_by_class.2_share_pct | 54.17 | 55.90 | **55.03** |
| side_flips_by_class.3_per_player_min | 17.61 | 17.30 | **17.46** |
| side_flips_by_class.3_share_pct | 18.65 | 16.83 | **17.74** |
| side_flips_cause.desired_per_player_min | 4.90 | 5.12 | **5.01** |
| side_flips_cause.filter_per_player_min | 13.85 | 14.03 | **13.94** |
| side_flips_cause.limiter_per_player_min | 1.07 | 1.05 | **1.06** |
| side_flips_cause.sampler_per_player_min | 0.83 | 0.84 | **0.84** |
| side_flips_per_player_min | 20.64 | 21.05 | **20.84** |
| side_flips_schmitt_per_player_min | 33.11 | 34.08 | **33.59** |
| side_flips_speed_ge3_per_player_min | 24.32 | 24.27 | **24.30** |
| side_flips_speed_lt3_per_player_min | 10.10 | 11.36 | **10.73** |
| speed_oscillation_pct | 3.18 | 3.23 | **3.20** |
| turn_rate_mean_deg_per_s | 88.20 | 89.32 | **88.76** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 1.20 | 1.20 | **1.20** |
| any.stuck_mean_ticks | 28.56 | 28.56 | **28.56** |
| any.stuck_pairs | 4.67 | 4.67 | **4.67** |
| any.ticks_gt1cm_per_min | 3.79 | 3.79 | **3.79** |
| any.ticks_per_min | 13.87 | 13.87 | **13.87** |
| correction_vel_corrected_p50_mps | 1.39 | 0.50 | **0.94** |
| correction_vel_corrected_p99_mps | 11.42 | 13.41 | **12.42** |
| correction_vel_corrected_pct | 0.19 | 0.03 | **0.11** |
| correction_vel_max_mps | 13.83 | 13.47 | **13.65** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.18 | 0.02 | **0.10** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 1.20 | 1.20 | **1.20** |
| opponent.stuck_mean_ticks | 28.56 | 28.56 | **28.56** |
| opponent.stuck_pairs | 4.67 | 4.67 | **4.67** |
| opponent.ticks_gt1cm_per_min | 3.79 | 3.79 | **3.79** |
| opponent.ticks_per_min | 13.87 | 13.87 | **13.87** |
| teammate.depth_max_m | 0 | 0 | **0** |
| teammate.depth_mean_m | 0 | 0 | **0** |
| teammate.events_per_min | 0 | 0 | **0** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0 | **0** |
| teammate.ticks_per_min | 0 | 0 | **0** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 5.83 | 5.83 | **5.83** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 665.9 | 665.9 | **665.9** |
| depth.max_cm | 1.69 | 1.69 | **1.69** |
| depth.mean_cm | 0.62 | 0.62 | **0.62** |
| depth.onset_closing_speed_mean_mps | 1.51 | 1.51 | **1.51** |
| depth.onset_closing_speed_shallow_mean_mps | 1.51 | 1.51 | **1.51** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 36.90 | 36.70 | **36.80** |
| dual_chaser_pct_of_loose | 15.55 | 14.43 | **14.99** |
| dual_chaser_ticks_per_min | 247.2 | 229.4 | **238.3** |
| engagers3_pct_of_carrier_ticks | 0.19 | 0.44 | **0.31** |
| engagers3_ticks_per_min | 2.07 | 4.46 | **3.26** |
| mark_steal_per_defender_min | 0.24 | 0.23 | **0.23** |
| max_simultaneous_chasers | 5 | 4.33 | **4.67** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 2 | 1.67 | **1.83** |
| headers_clear | 0 | 0 | **0** |
| headers_pass | 0 | 0.33 | **0.17** |
| headers_shot | 2 | 1.33 | **1.67** |
| jumps_gk | 12 | 11 | **11.50** |
| jumps_outfield | 3.33 | 3.33 | **3.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 42.79 | 35.81 | 31-46 |
| width_m | 44.87 | 36.12 | 35-48 |
| stretch_m | 19.22 (outside) | 15.88 | 7-16 |
| nearest_mate_mean_m | 12.02 | 10.01 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.44 | 5.00 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `9487fde85e1e1623` | |
| 2 | `3e6dbf89a2cb18f9` | |
| 3 | `9f0635684eaace5d` | |

Match meta (mean over seeds): goals_total = 1, open_play_minutes = 10.00, open_play_pct_of_ticks = 97.29, shots_total = 22.67, ticks_simulated = 37014.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 0 | **0.17** |
| goals | 0.33 | 0.67 | **0.50** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 83.00 | 84.11 | **83.55** |
| possession_pct | 47.81 | 52.19 | **50** |
| shots | 9 | 13.67 | **11.33** |
| shots_on_target | 5.67 | 9 | **7.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 9 | 13.67 | **11.33** |
| goals_per_shot | 0.07 | 0.05 | **0.06** |
| mean_distance_m | 18.48 | 18.02 | **18.25** |
| outside_box_pct | 61.94 | 54.55 | **58.24** |
| penalties | 0 | 0 | **0** |
| per_10min | 9.00 | 13.66 | **11.33** |
| sot_pct | 60.83 | 68.94 | **64.89** |
| xg | 0.68 | 1.17 | **0.92** |
| xg_per_10min | 0.68 | 1.17 | **0.92** |
| xg_per_shot | 0.07 | 0.09 | **0.08** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 135.3 | 129.6 | **132.5** |
| clearances_per_10min | 7.67 | 7.33 | **7.50** |
| completion.ground_pct | 93.01 | 97.08 | **95.05** |
| completion.lofted_pct | 40.05 | 38.69 | **39.37** |
| completion.switch_pct | 50 | 75 | **62.50** |
| completion.through_pct | 93.24 | 88.50 | **90.87** |
| completion_pct | 77.99 | 79.66 | **78.82** |
| forward_share_pct | 64.79 | 65.84 | **65.31** |
| ground_share_pct | 35.50 | 35.47 | **35.49** |
| intercepted_pct | 17.56 | 16.22 | **16.89** |
| lofted_share_pct | 28.79 | 24.18 | **26.49** |
| mean_length_m | 16.83 | 17.08 | **16.95** |
| restart_passes_per_10min | 10.00 | 7.33 | **8.66** |
| switch_share_pct | 0.49 | 1.84 | **1.17** |
| through_share_pct | 35.72 | 40.34 | **38.03** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 13.66 | 18.00 | **15.83** |
| interceptions_per_10min | 20.99 | 23.66 | **22.33** |
| tackle_attempts_per_10min | 3.67 | 5.33 | **4.50** |
| tackle_success_pct | 50 | 58.61 | **54.31** |
| tackles_won_per_10min | 1.67 | 3.33 | **2.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.37 | 0.40 | **0.38** |
| closing_down_median_s | 0.07 | 0.10 | **0.08** |
| closing_down_unpressed_pct | 60.29 | 61.29 | **60.79** |
| pressure_share_pct | 19.77 | 20.90 | **20.33** |
| receptions_per_10min | 143.6 | 147.3 | **145.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 0 | **0** |
| goals_within_10s_per_10min | 0 | 0 | **0** |
| high_turnovers_won_per_10min | 3.67 | 7.00 | **5.33** |
| shot_pct_of_high_turnovers | 36.67 | 45.45 | **41.06** |
| shots_within_10s_per_10min | 2.33 | 3.00 | **2.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0.33 | **0.17** |
| fouls | 0.33 | 0 | **0.17** |
| fouls.challenge_per_10min | 0.33 | 0 | **0.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 0 | **0.17** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 15.00 | 10.00 | **12.50** |
| controlled_player_episodes_per_10min | 58.32 | 57.32 | **57.82** |
| episodes_per_10min | 107.6 | 107.6 | **107.6** |
| initiated_per_10min | 51.99 | 55.65 | **53.82** |
| off_ball_episodes_per_10min | 82.65 | 82.65 | **82.65** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 60.71 | 81.67 | **71.19** |
| catches | 5 | 4.33 | **4.67** |
| claims_non_save | 1 | 0 | **0.50** |
| dive.count | 7.67 | 5.67 | **6.67** |
| dive.down_max_ticks | 50.67 | 49.67 | **50.17** |
| dive.down_mean_ticks | 33.47 | 34.20 | **33.84** |
| dive.duration_max_ticks | 76 | 75 | **75.50** |
| dive.duration_mean_ticks | 46.89 | 46.43 | **46.66** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.67 | 0.33 | **0.50** |
| dive.in_goal_scored_pct | 4.17 | 16.67 | **10.42** |
| dive.live_ball_down.airborne_ticks_per_10min | 93.64 | 58.65 | **76.14** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 94.97 | 60.31 | **77.64** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 7.33 | 14.33 | **10.83** |
| dive.live_ball_down_ticks | 102.3 | 74.67 | **88.50** |
| dive.live_ball_down_ticks_per_10min | 102.3 | 74.64 | **88.47** |
| dive.per_10min | 7.66 | 5.67 | **6.66** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 92.62 | 91.77 | **92.19** |
| excursion_mean_s | 1.56 | 0.34 | **0.95** |
| excursions_gt1s_per_10min | 3.67 | 0.33 | **2.00** |
| gathers | 5.67 | 4.33 | **5** |
| goals_conceded | 0.67 | 0.33 | **0.50** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 0.33 | **0.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.96 | 1.70 | **1.83** |
| hands.hold_mean_s | 1.19 | 1.57 | **1.38** |
| hands.holds | 5.67 | 4.33 | **5** |
| line_dist_at_conceded_shot_mean_m | 2.10 | 1.64 | **1.87** |
| line_dist_max_m | 8.65 | 5.93 | **7.29** |
| line_dist_mean_m | 4.45 | 4.54 | **4.50** |
| parries | 3.33 | 1 | **2.17** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 1.38 | 0.17 | **0.78** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 5.33 | 1 | **3.17** |
| rush_per_10min | 5.33 | 1.00 | **3.17** |
| saves | 8.33 | 5.33 | **6.83** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.31 | 21.37 | **20.34** |
| attacking.anchor_dist_m.forward | 25.65 | 25.11 | **25.38** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.25 | **2.25** |
| attacking.anchor_dist_m.midfielder | 18.81 | 18.39 | **18.60** |
| attacking.anchor_dist_shape_m.defender | 16.54 | 16.32 | **16.43** |
| attacking.anchor_dist_shape_m.forward | 19.48 | 21.13 | **20.31** |
| attacking.anchor_dist_shape_m.midfielder | 12.31 | 12.30 | **12.31** |
| attacking.bbox_area_m2 | 1919.1 | 1936.2 | **1927.7** |
| attacking.bbox_depth_m | 42.02 | 41.57 | **41.79** |
| attacking.bbox_width_m | 44.71 | 45.44 | **45.08** |
| attacking.length_m | 42.02 | 41.57 | **41.79** |
| attacking.nearest_mate_mean_m | 11.92 | 11.84 | **11.88** |
| attacking.nearest_mate_p10_m | 5.63 | 5.60 | **5.61** |
| attacking.pct_of_open_play | 50.52 | 49.48 | **50** |
| attacking.stretch_m | 19.28 | 19.31 | **19.30** |
| attacking.width_m | 44.71 | 45.44 | **45.08** |
| defending.anchor_dist_m.defender | 18.55 | 21.63 | **20.09** |
| defending.anchor_dist_m.forward | 27.70 | 26.47 | **27.09** |
| defending.anchor_dist_m.goalkeeper | 2.57 | 2.49 | **2.53** |
| defending.anchor_dist_m.midfielder | 18.55 | 18.37 | **18.46** |
| defending.anchor_dist_shape_m.defender | 17.34 | 17.38 | **17.36** |
| defending.anchor_dist_shape_m.forward | 20.72 | 21.64 | **21.18** |
| defending.anchor_dist_shape_m.midfielder | 11.90 | 12.02 | **11.96** |
| defending.bbox_area_m2 | 1490.7 | 1470.8 | **1480.7** |
| defending.bbox_depth_m | 38.08 | 37.09 | **37.59** |
| defending.bbox_width_m | 37.70 | 37.90 | **37.80** |
| defending.length_m | 38.08 | 37.09 | **37.59** |
| defending.line_x_std_m | 5.85 | 5.70 | **5.78** |
| defending.line_x_variance_m2 | 60.32 | 58.94 | **59.63** |
| defending.nearest_mate_mean_m | 10.46 | 10.08 | **10.27** |
| defending.nearest_mate_p10_m | 5.38 | 4.91 | **5.15** |
| defending.pct_of_open_play | 49.48 | 50.52 | **50** |
| defending.pct_outfield_behind_ball | 71.05 | 74.77 | **72.91** |
| defending.stretch_m | 16.80 | 16.53 | **16.66** |
| defending.swarm2_pct | 0.02 | 0.33 | **0.17** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.70 | 37.90 | **37.80** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 20.66 | 20.66 | **20.66** |
| counterpress_pct | 41.64 | 39.17 | **40.41** |
| forward_recovery_speed_mps_0_5s | 7.10 | 7.37 | **7.24** |
| forward_sprint_share_0_5s | 69.42 | 74.63 | **72.03** |
| forward_sprint_share_0_5s_7mps | 59.35 | 63.78 | **61.56** |
| forwards_staying_high_mean | 1.19 | 1.39 | **1.29** |
| in_shape_at_turnover_pct | 63.88 | 63.41 | **63.65** |
| mid_recovery_speed_mps_0_5s | 6.57 | 6.58 | **6.58** |
| mid_sprint_share_0_5s | 62.29 | 61.36 | **61.83** |
| mid_sprint_share_0_5s_7mps | 50.38 | 49.85 | **50.11** |
| outfield_stamina_end_permille | 896.2 | 892.2 | **894.2** |
| pct_outfield_behind_ball_at_3s | 73.73 | 78.14 | **75.93** |
| pct_outfield_behind_ball_at_6s | 83.49 | 80.73 | **82.11** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 10.97 | 9.68 | **10.32** |
| time_to_shape_s | 0.98 | 0.96 | **0.97** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 26.82 | 16.20 | **21.51** |
| time_to_shape_static_s | 0.63 | 0.67 | **0.65** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 15.19 | 16.79 | **15.99** |
| cluster_pct | 7.82 | 7.03 | **7.43** |
| depth_m | 40.44 | 40.50 | **40.47** |
| forward_options_mean | 0.73 | 0.61 | **0.67** |
| nearest_option_dist_m | 12.49 | 12.84 | **12.66** |
| open_options_mean | 3.52 | 3.41 | **3.47** |
| open_options_p10 | 0 | 0.33 | **0.17** |
| pass_target_open_pct | 74.92 | 68.04 | **71.48** |
| passes_completed_tracked | 103.7 | 102 | **102.8** |
| release_pass_completed_pct | 66.67 | 52.78 | **59.72** |
| releases_per_10min | 2.00 | 5.67 | **3.83** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 2.00 | 2.33 | **2.17** |
| ticks_with_le1_option_pct | 18.83 | 21.02 | **19.92** |
| width_m | 43.82 | 44.70 | **44.26** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.67 | 9.52 | **9.59** |
| accel_gt10_pct | 46.49 | 45.79 | **46.14** |
| accel_mean_mps2 | 9.66 | 9.52 | **9.59** |
| class_time_pct.0 | 5.95 | 6.01 | **5.98** |
| class_time_pct.1 | 2.93 | 2.95 | **2.94** |
| class_time_pct.2 | 71.53 | 72.58 | **72.05** |
| class_time_pct.3 | 19.59 | 18.47 | **19.03** |
| dspeed_max_mps_per_tick | 4.19 | 3.84 | **4.02** |
| heading_change_p95_deg_per_tick_gt3mps | 3.11 | 3.09 | **3.10** |
| heading_change_pct.0_10 | 99.73 | 99.75 | **99.74** |
| heading_change_pct.10_45 | 0.26 | 0.24 | **0.25** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 9.36 | 8.98 | **9.17** |
| lateral_accel_mean_mps2 | 7.06 | 7.12 | **7.09** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 99.64 | 94.70 | **97.17** |
| side_flips_by_class.0_share_pct | 27.29 | 26.28 | **26.78** |
| side_flips_by_class.1_per_player_min | 41.77 | 47.79 | **44.78** |
| side_flips_by_class.1_share_pct | 5.64 | 6.51 | **6.08** |
| side_flips_by_class.2_per_player_min | 15.55 | 15.69 | **15.62** |
| side_flips_by_class.2_share_pct | 51.19 | 52.59 | **51.89** |
| side_flips_by_class.3_per_player_min | 17.62 | 17.14 | **17.38** |
| side_flips_by_class.3_share_pct | 15.88 | 14.62 | **15.25** |
| side_flips_cause.desired_per_player_min | 6.47 | 6.41 | **6.44** |
| side_flips_cause.filter_per_player_min | 13.34 | 13.24 | **13.29** |
| side_flips_cause.limiter_per_player_min | 1.09 | 1.11 | **1.10** |
| side_flips_cause.sampler_per_player_min | 0.84 | 0.90 | **0.87** |
| side_flips_per_player_min | 21.73 | 21.66 | **21.69** |
| side_flips_schmitt_per_player_min | 34.58 | 34.18 | **34.38** |
| side_flips_speed_ge3_per_player_min | 24.75 | 24.43 | **24.59** |
| side_flips_speed_lt3_per_player_min | 10.29 | 10.65 | **10.47** |
| speed_oscillation_pct | 3.06 | 3.12 | **3.09** |
| turn_rate_mean_deg_per_s | 82.25 | 80.97 | **81.61** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 2.17 | 2.17 | **2.17** |
| any.stuck_mean_ticks | 28.50 | 28.50 | **28.50** |
| any.stuck_pairs | 8.67 | 8.67 | **8.67** |
| any.ticks_gt1cm_per_min | 7.36 | 7.36 | **7.36** |
| any.ticks_per_min | 28.96 | 28.96 | **28.96** |
| correction_vel_corrected_p50_mps | 0.84 | 0.91 | **0.87** |
| correction_vel_corrected_p99_mps | 10.40 | 5.79 | **8.10** |
| correction_vel_corrected_pct | 0.04 | 0.04 | **0.04** |
| correction_vel_max_mps | 10.77 | 10.67 | **10.72** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.03 | 0.03 | **0.03** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 2.17 | 2.17 | **2.17** |
| opponent.stuck_mean_ticks | 28.50 | 28.50 | **28.50** |
| opponent.stuck_pairs | 8.67 | 8.67 | **8.67** |
| opponent.ticks_gt1cm_per_min | 7.36 | 7.36 | **7.36** |
| opponent.ticks_per_min | 28.96 | 28.96 | **28.96** |
| teammate.depth_max_m | 0 | 0 | **0** |
| teammate.depth_mean_m | 0 | 0 | **0** |
| teammate.events_per_min | 0 | 0 | **0** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0 | **0** |
| teammate.ticks_per_min | 0 | 0 | **0** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 9.34 | 9.34 | **9.34** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 913.1 | 913.1 | **913.1** |
| depth.max_cm | 1.76 | 1.76 | **1.76** |
| depth.mean_cm | 0.72 | 0.72 | **0.72** |
| depth.onset_closing_speed_mean_mps | 1.60 | 1.60 | **1.60** |
| depth.onset_closing_speed_shallow_mean_mps | 1.60 | 1.60 | **1.60** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 42.36 | 44.09 | **43.23** |
| dual_chaser_pct_of_loose | 13.74 | 12.80 | **13.27** |
| dual_chaser_ticks_per_min | 324.0 | 303.3 | **313.7** |
| engagers3_pct_of_carrier_ticks | 0 | 0.13 | **0.06** |
| engagers3_ticks_per_min | 0 | 0.73 | **0.37** |
| mark_steal_per_defender_min | 0.16 | 0.14 | **0.15** |
| max_simultaneous_chasers | 3.67 | 3.67 | **3.67** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 17.33 | 14.67 | **16** |
| headers_clear | 0.67 | 0 | **0.33** |
| headers_pass | 15 | 12.33 | **13.67** |
| headers_shot | 1.67 | 2.33 | **2** |
| jumps_gk | 7.33 | 5.33 | **6.33** |
| jumps_outfield | 32 | 31 | **31.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.79 | 37.59 | 31-46 |
| width_m | 45.08 | 37.80 | 35-48 |
| stretch_m | 19.30 (outside) | 16.66 (outside) | 7-16 |
| nearest_mate_mean_m | 11.88 | 10.27 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.61 | 5.15 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 world_class vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `3e49d5aa6122d6de` | |
| 2 | `aa49299633de8a2f` | |
| 3 | `8c1af61aa3d9f696` | |

Match meta (mean over seeds): goals_total = 0.33, open_play_minutes = 10.00, open_play_pct_of_ticks = 97.54, shots_total = 18, ticks_simulated = 36919.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 0 | **0.17** |
| goals | 0.33 | 0 | **0.17** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 80.82 | 82.87 | **81.85** |
| possession_pct | 48.01 | 51.99 | **50** |
| shots | 7.33 | 10.67 | **9** |
| shots_on_target | 4.33 | 8 | **6.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 7.33 | 10.67 | **9** |
| goals_per_shot | 0.02 | 0 | **0.01** |
| mean_distance_m | 19.28 | 18.28 | **18.78** |
| outside_box_pct | 58.33 | 61.03 | **59.68** |
| penalties | 0 | 0 | **0** |
| per_10min | 7.33 | 10.66 | **9.00** |
| sot_pct | 54.76 | 75.42 | **65.09** |
| xg | 0.53 | 0.80 | **0.66** |
| xg_per_10min | 0.53 | 0.79 | **0.66** |
| xg_per_shot | 0.07 | 0.08 | **0.07** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 147.3 | 141.6 | **144.5** |
| clearances_per_10min | 5.00 | 3.00 | **4.00** |
| completion.ground_pct | 86.17 | 88.72 | **87.45** |
| completion.lofted_pct | 38.69 | 38.21 | **38.45** |
| completion.switch_pct | 83.33 | 12.50 | **47.92** |
| completion.through_pct | 92.97 | 96.40 | **94.69** |
| completion_pct | 77.94 | 78.64 | **78.29** |
| forward_share_pct | 65.38 | 66.53 | **65.95** |
| ground_share_pct | 43.92 | 43.46 | **43.69** |
| intercepted_pct | 15.31 | 14.56 | **14.94** |
| lofted_share_pct | 22.87 | 24.88 | **23.87** |
| mean_length_m | 16.55 | 16.75 | **16.65** |
| restart_passes_per_10min | 8.33 | 11.66 | **10.00** |
| switch_share_pct | 1.07 | 1.38 | **1.23** |
| through_share_pct | 33.22 | 31.66 | **32.44** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 16.33 | 18.99 | **17.66** |
| interceptions_per_10min | 20.66 | 21.99 | **21.33** |
| tackle_attempts_per_10min | 8.66 | 6.66 | **7.66** |
| tackle_success_pct | 74.75 | 69.26 | **72.00** |
| tackles_won_per_10min | 6.66 | 4.33 | **5.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.42 | 0.48 | **0.45** |
| closing_down_median_s | 0.08 | 0.11 | **0.10** |
| closing_down_unpressed_pct | 67.13 | 68.88 | **68.00** |
| pressure_share_pct | 17.88 | 17.70 | **17.79** |
| receptions_per_10min | 153.6 | 156.3 | **155.0** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 0 | **0** |
| goals_within_10s_per_10min | 0 | 0 | **0** |
| high_turnovers_won_per_10min | 2.33 | 6.67 | **4.50** |
| shot_pct_of_high_turnovers | 33.33 | 36.67 | **35** |
| shots_within_10s_per_10min | 0.33 | 2.33 | **1.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0 | **0** |
| fouls | 0.33 | 0 | **0.17** |
| fouls.challenge_per_10min | 0.33 | 0 | **0.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 0 | **0.17** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 8.33 | 12.33 | **10.33** |
| controlled_player_episodes_per_10min | 48.32 | 54.32 | **51.32** |
| episodes_per_10min | 105.3 | 105.3 | **105.3** |
| initiated_per_10min | 53.32 | 51.98 | **52.65** |
| off_ball_episodes_per_10min | 84.64 | 84.64 | **84.64** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 63.49 | 76.19 | **69.84** |
| catches | 5.33 | 2.33 | **3.83** |
| claims_non_save | 0 | 0.33 | **0.17** |
| dive.count | 6.67 | 5.67 | **6.17** |
| dive.down_max_ticks | 44.33 | 43.33 | **43.83** |
| dive.down_mean_ticks | 30.40 | 30.62 | **30.51** |
| dive.duration_max_ticks | 63.33 | 62.33 | **62.83** |
| dive.duration_mean_ticks | 42.15 | 41.38 | **41.76** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 0 | 3.03 | **1.52** |
| dive.live_ball_down.airborne_ticks_per_10min | 70.31 | 48.66 | **59.48** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 72.64 | 50.33 | **61.48** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 4.33 | 0 | **2.17** |
| dive.live_ball_down.scramble_ticks_per_10min | 15.33 | 8.67 | **12.00** |
| dive.live_ball_down_ticks | 92.33 | 59 | **75.67** |
| dive.live_ball_down_ticks_per_10min | 92.30 | 58.99 | **75.65** |
| dive.per_10min | 6.66 | 5.67 | **6.17** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 79.92 | 79.86 | **79.89** |
| excursion_mean_s | 1.73 | 0.97 | **1.35** |
| excursions_gt1s_per_10min | 1.00 | 2 | **1.50** |
| gathers | 5.33 | 2.67 | **4** |
| goals_conceded | 0 | 0.33 | **0.17** |
| goals_conceded_gk_gt3m_off_line | 0 | 0 | **0** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.16 | 1.84 | **2.00** |
| hands.hold_mean_s | 1.43 | 1.61 | **1.52** |
| hands.holds | 5.33 | 2.67 | **4** |
| line_dist_at_conceded_shot_mean_m | 0 | 0.61 | **0.30** |
| line_dist_max_m | 6.82 | 6.24 | **6.53** |
| line_dist_mean_m | 4.41 | 4.56 | **4.49** |
| parries | 3 | 1.67 | **2.33** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.29 | 0.60 | **0.44** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 1 | 2.67 | **1.83** |
| rush_per_10min | 1.00 | 2.67 | **1.83** |
| saves | 8.33 | 4 | **6.17** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.70 | 22.93 | **21.32** |
| attacking.anchor_dist_m.forward | 25.13 | 22.17 | **23.65** |
| attacking.anchor_dist_m.goalkeeper | 2.25 | 2.27 | **2.26** |
| attacking.anchor_dist_m.midfielder | 17.21 | 18.56 | **17.89** |
| attacking.anchor_dist_shape_m.defender | 17.46 | 17.35 | **17.40** |
| attacking.anchor_dist_shape_m.forward | 18.31 | 18.61 | **18.46** |
| attacking.anchor_dist_shape_m.midfielder | 10.60 | 12.77 | **11.69** |
| attacking.bbox_area_m2 | 1881.8 | 2005.6 | **1943.7** |
| attacking.bbox_depth_m | 41.29 | 42.19 | **41.74** |
| attacking.bbox_width_m | 44.50 | 46.50 | **45.50** |
| attacking.length_m | 41.29 | 42.19 | **41.74** |
| attacking.nearest_mate_mean_m | 11.83 | 12.18 | **12.00** |
| attacking.nearest_mate_p10_m | 5.45 | 5.70 | **5.57** |
| attacking.pct_of_open_play | 48.71 | 51.29 | **50** |
| attacking.stretch_m | 19.08 | 19.84 | **19.46** |
| attacking.width_m | 44.50 | 46.50 | **45.50** |
| defending.anchor_dist_m.defender | 19.23 | 22.47 | **20.85** |
| defending.anchor_dist_m.forward | 27.90 | 25.05 | **26.47** |
| defending.anchor_dist_m.goalkeeper | 2.58 | 2.54 | **2.56** |
| defending.anchor_dist_m.midfielder | 17.22 | 18.35 | **17.78** |
| defending.anchor_dist_shape_m.defender | 18.78 | 18.44 | **18.61** |
| defending.anchor_dist_shape_m.forward | 20.33 | 20.24 | **20.28** |
| defending.anchor_dist_shape_m.midfielder | 10.59 | 12.15 | **11.37** |
| defending.bbox_area_m2 | 1453.5 | 1477.9 | **1465.7** |
| defending.bbox_depth_m | 37.10 | 37.04 | **37.07** |
| defending.bbox_width_m | 37.63 | 38.04 | **37.83** |
| defending.length_m | 37.10 | 37.04 | **37.07** |
| defending.line_x_std_m | 5.80 | 5.73 | **5.77** |
| defending.line_x_variance_m2 | 60.09 | 59.58 | **59.83** |
| defending.nearest_mate_mean_m | 10.22 | 10.34 | **10.28** |
| defending.nearest_mate_p10_m | 5.09 | 5.28 | **5.18** |
| defending.pct_of_open_play | 51.29 | 48.71 | **50** |
| defending.pct_outfield_behind_ball | 69.62 | 74.16 | **71.89** |
| defending.stretch_m | 16.58 | 16.53 | **16.56** |
| defending.swarm2_pct | 0.14 | 0.18 | **0.16** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.63 | 38.04 | **37.83** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 14.33 | 16.33 | **15.33** |
| counterpress_pct | 41.39 | 50.88 | **46.13** |
| forward_recovery_speed_mps_0_5s | 7.29 | 7.17 | **7.23** |
| forward_sprint_share_0_5s | 71.92 | 71.18 | **71.55** |
| forward_sprint_share_0_5s_7mps | 62.80 | 59.41 | **61.10** |
| forwards_staying_high_mean | 1.54 | 1.17 | **1.36** |
| in_shape_at_turnover_pct | 67.22 | 78.36 | **72.79** |
| mid_recovery_speed_mps_0_5s | 6.62 | 6.35 | **6.49** |
| mid_sprint_share_0_5s | 64.11 | 57.42 | **60.76** |
| mid_sprint_share_0_5s_7mps | 52.04 | 46.36 | **49.20** |
| outfield_stamina_end_permille | 892.1 | 896.7 | **894.4** |
| pct_outfield_behind_ball_at_3s | 70.94 | 80.36 | **75.65** |
| pct_outfield_behind_ball_at_6s | 79.47 | 83.97 | **81.72** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 20.79 | 6.67 | **13.73** |
| time_to_shape_s | 1.04 | 0.55 | **0.79** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 25.25 | 15.09 | **20.17** |
| time_to_shape_static_s | 0.67 | 0.24 | **0.45** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 13.14 | 15.05 | **14.10** |
| cluster_pct | 9.26 | 8.31 | **8.79** |
| depth_m | 40.43 | 40.05 | **40.24** |
| forward_options_mean | 0.69 | 0.58 | **0.64** |
| nearest_option_dist_m | 12.40 | 12.79 | **12.60** |
| open_options_mean | 3.62 | 3.32 | **3.47** |
| open_options_p10 | 0.33 | 0 | **0.17** |
| pass_target_open_pct | 79.11 | 76.81 | **77.96** |
| passes_completed_tracked | 112.3 | 109.3 | **110.8** |
| release_pass_completed_pct | 61.11 | 72.22 | **66.67** |
| releases_per_10min | 2.67 | 4.33 | **3.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 2.00 | 1.67 | **1.83** |
| ticks_with_le1_option_pct | 18.44 | 21.08 | **19.76** |
| width_m | 44.22 | 46.16 | **45.19** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.69 | 9.62 | **9.65** |
| accel_gt10_pct | 46.50 | 46.24 | **46.37** |
| accel_mean_mps2 | 9.68 | 9.60 | **9.64** |
| class_time_pct.0 | 6.09 | 6.22 | **6.16** |
| class_time_pct.1 | 2.87 | 2.72 | **2.79** |
| class_time_pct.2 | 72.06 | 71.62 | **71.84** |
| class_time_pct.3 | 18.98 | 19.44 | **19.21** |
| dspeed_max_mps_per_tick | 4.36 | 3.76 | **4.06** |
| heading_change_p95_deg_per_tick_gt3mps | 3.07 | 3.10 | **3.08** |
| heading_change_pct.0_10 | 99.74 | 99.74 | **99.74** |
| heading_change_pct.10_45 | 0.25 | 0.25 | **0.25** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 9.51 | 9.23 | **9.37** |
| lateral_accel_mean_mps2 | 7.04 | 7.06 | **7.05** |
| reversals_per_player_min | 0.01 | 0.00 | **0.01** |
| side_flips_by_class.0_per_player_min | 94.72 | 96.21 | **95.46** |
| side_flips_by_class.0_share_pct | 25.82 | 26.67 | **26.25** |
| side_flips_by_class.1_per_player_min | 52.17 | 53.49 | **52.83** |
| side_flips_by_class.1_share_pct | 6.73 | 6.49 | **6.61** |
| side_flips_by_class.2_per_player_min | 15.79 | 15.96 | **15.88** |
| side_flips_by_class.2_share_pct | 51.10 | 50.89 | **50.99** |
| side_flips_by_class.3_per_player_min | 19.23 | 18.44 | **18.84** |
| side_flips_by_class.3_share_pct | 16.35 | 15.95 | **16.15** |
| side_flips_cause.desired_per_player_min | 6.69 | 6.63 | **6.66** |
| side_flips_cause.filter_per_player_min | 13.65 | 14.00 | **13.83** |
| side_flips_cause.limiter_per_player_min | 1.07 | 0.97 | **1.02** |
| side_flips_cause.sampler_per_player_min | 0.87 | 0.87 | **0.87** |
| side_flips_per_player_min | 22.28 | 22.47 | **22.37** |
| side_flips_schmitt_per_player_min | 34.40 | 34.02 | **34.21** |
| side_flips_speed_ge3_per_player_min | 25.27 | 25.49 | **25.38** |
| side_flips_speed_lt3_per_player_min | 10.52 | 10.78 | **10.65** |
| speed_oscillation_pct | 3.20 | 3.14 | **3.17** |
| turn_rate_mean_deg_per_s | 80.85 | 80.86 | **80.85** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.03 | 0.03 | **0.03** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 2.37 | 2.37 | **2.37** |
| any.stuck_mean_ticks | 25.95 | 25.95 | **25.95** |
| any.stuck_pairs | 8.33 | 8.33 | **8.33** |
| any.ticks_gt1cm_per_min | 8.73 | 8.73 | **8.73** |
| any.ticks_per_min | 28.89 | 28.89 | **28.89** |
| correction_vel_corrected_p50_mps | 1.01 | 1.13 | **1.07** |
| correction_vel_corrected_p99_mps | 8.94 | 12.59 | **10.76** |
| correction_vel_corrected_pct | 0.04 | 0.05 | **0.05** |
| correction_vel_max_mps | 10.63 | 13.81 | **12.22** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.03 | 0.04 | **0.04** |
| opponent.depth_max_m | 0.03 | 0.03 | **0.03** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 2.37 | 2.37 | **2.37** |
| opponent.stuck_mean_ticks | 25.95 | 25.95 | **25.95** |
| opponent.stuck_pairs | 8.33 | 8.33 | **8.33** |
| opponent.ticks_gt1cm_per_min | 8.73 | 8.73 | **8.73** |
| opponent.ticks_per_min | 28.89 | 28.89 | **28.89** |
| teammate.depth_max_m | 0 | 0 | **0** |
| teammate.depth_mean_m | 0 | 0 | **0** |
| teammate.events_per_min | 0 | 0 | **0** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0 | **0** |
| teammate.ticks_per_min | 0 | 0 | **0** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 12.17 | 12.17 | **12.17** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 1081.0 | 1081.0 | **1081.0** |
| depth.max_cm | 2.70 | 2.70 | **2.70** |
| depth.mean_cm | 0.70 | 0.70 | **0.70** |
| depth.onset_closing_speed_mean_mps | 2.10 | 2.10 | **2.10** |
| depth.onset_closing_speed_shallow_mean_mps | 2.10 | 2.10 | **2.10** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 43.66 | 43.86 | **43.76** |
| dual_chaser_pct_of_loose | 13.64 | 11.53 | **12.59** |
| dual_chaser_ticks_per_min | 342.5 | 289.7 | **316.1** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.18 | 0.19 | **0.18** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 16.33 | 16.67 | **16.50** |
| headers_clear | 0.33 | 0 | **0.17** |
| headers_pass | 15 | 15 | **15** |
| headers_shot | 1 | 1.67 | **1.33** |
| jumps_gk | 6.33 | 5 | **5.67** |
| jumps_outfield | 32.33 | 36 | **34.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.74 | 37.07 | 31-46 |
| width_m | 45.50 | 37.83 | 35-48 |
| stretch_m | 19.46 (outside) | 16.56 (outside) | 7-16 |
| nearest_mate_mean_m | 12.00 | 10.28 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.57 | 5.18 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 legendary vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `3e49d5aa6122d6de` | |
| 2 | `aa49299633de8a2f` | |
| 3 | `8c1af61aa3d9f696` | |

Match meta (mean over seeds): goals_total = 0.33, open_play_minutes = 10.00, open_play_pct_of_ticks = 97.54, shots_total = 18, ticks_simulated = 36919.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 0 | **0.17** |
| goals | 0.33 | 0 | **0.17** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 80.82 | 82.87 | **81.85** |
| possession_pct | 48.01 | 51.99 | **50** |
| shots | 7.33 | 10.67 | **9** |
| shots_on_target | 4.33 | 8 | **6.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 7.33 | 10.67 | **9** |
| goals_per_shot | 0.02 | 0 | **0.01** |
| mean_distance_m | 19.28 | 18.28 | **18.78** |
| outside_box_pct | 58.33 | 61.03 | **59.68** |
| penalties | 0 | 0 | **0** |
| per_10min | 7.33 | 10.66 | **9.00** |
| sot_pct | 54.76 | 75.42 | **65.09** |
| xg | 0.53 | 0.80 | **0.66** |
| xg_per_10min | 0.53 | 0.79 | **0.66** |
| xg_per_shot | 0.07 | 0.08 | **0.07** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 147.3 | 141.6 | **144.5** |
| clearances_per_10min | 5.00 | 3.00 | **4.00** |
| completion.ground_pct | 86.17 | 88.72 | **87.45** |
| completion.lofted_pct | 38.69 | 38.21 | **38.45** |
| completion.switch_pct | 83.33 | 12.50 | **47.92** |
| completion.through_pct | 92.97 | 96.40 | **94.69** |
| completion_pct | 77.94 | 78.64 | **78.29** |
| forward_share_pct | 65.38 | 66.53 | **65.95** |
| ground_share_pct | 43.92 | 43.46 | **43.69** |
| intercepted_pct | 15.31 | 14.56 | **14.94** |
| lofted_share_pct | 22.87 | 24.88 | **23.87** |
| mean_length_m | 16.55 | 16.75 | **16.65** |
| restart_passes_per_10min | 8.33 | 11.66 | **10.00** |
| switch_share_pct | 1.07 | 1.38 | **1.23** |
| through_share_pct | 33.22 | 31.66 | **32.44** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 16.33 | 18.99 | **17.66** |
| interceptions_per_10min | 20.66 | 21.99 | **21.33** |
| tackle_attempts_per_10min | 8.66 | 6.66 | **7.66** |
| tackle_success_pct | 74.75 | 69.26 | **72.00** |
| tackles_won_per_10min | 6.66 | 4.33 | **5.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.42 | 0.48 | **0.45** |
| closing_down_median_s | 0.08 | 0.11 | **0.10** |
| closing_down_unpressed_pct | 67.13 | 68.88 | **68.00** |
| pressure_share_pct | 17.88 | 17.70 | **17.79** |
| receptions_per_10min | 153.6 | 156.3 | **155.0** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 0 | **0** |
| goals_within_10s_per_10min | 0 | 0 | **0** |
| high_turnovers_won_per_10min | 2.33 | 6.67 | **4.50** |
| shot_pct_of_high_turnovers | 33.33 | 36.67 | **35** |
| shots_within_10s_per_10min | 0.33 | 2.33 | **1.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0 | **0** |
| fouls | 0.33 | 0 | **0.17** |
| fouls.challenge_per_10min | 0.33 | 0 | **0.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 0 | **0.17** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 8.33 | 12.33 | **10.33** |
| controlled_player_episodes_per_10min | 48.32 | 54.32 | **51.32** |
| episodes_per_10min | 105.3 | 105.3 | **105.3** |
| initiated_per_10min | 53.32 | 51.98 | **52.65** |
| off_ball_episodes_per_10min | 84.64 | 84.64 | **84.64** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 63.49 | 76.19 | **69.84** |
| catches | 5.33 | 2.33 | **3.83** |
| claims_non_save | 0 | 0.33 | **0.17** |
| dive.count | 6.67 | 5.67 | **6.17** |
| dive.down_max_ticks | 44.33 | 43.33 | **43.83** |
| dive.down_mean_ticks | 30.40 | 30.62 | **30.51** |
| dive.duration_max_ticks | 63.33 | 62.33 | **62.83** |
| dive.duration_mean_ticks | 42.15 | 41.38 | **41.76** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 0 | 3.03 | **1.52** |
| dive.live_ball_down.airborne_ticks_per_10min | 70.31 | 48.66 | **59.48** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 72.64 | 50.33 | **61.48** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 4.33 | 0 | **2.17** |
| dive.live_ball_down.scramble_ticks_per_10min | 15.33 | 8.67 | **12.00** |
| dive.live_ball_down_ticks | 92.33 | 59 | **75.67** |
| dive.live_ball_down_ticks_per_10min | 92.30 | 58.99 | **75.65** |
| dive.per_10min | 6.66 | 5.67 | **6.17** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 79.92 | 79.86 | **79.89** |
| excursion_mean_s | 1.73 | 0.97 | **1.35** |
| excursions_gt1s_per_10min | 1.00 | 2 | **1.50** |
| gathers | 5.33 | 2.67 | **4** |
| goals_conceded | 0 | 0.33 | **0.17** |
| goals_conceded_gk_gt3m_off_line | 0 | 0 | **0** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.16 | 1.84 | **2.00** |
| hands.hold_mean_s | 1.43 | 1.61 | **1.52** |
| hands.holds | 5.33 | 2.67 | **4** |
| line_dist_at_conceded_shot_mean_m | 0 | 0.61 | **0.30** |
| line_dist_max_m | 6.82 | 6.24 | **6.53** |
| line_dist_mean_m | 4.41 | 4.56 | **4.49** |
| parries | 3 | 1.67 | **2.33** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.29 | 0.60 | **0.44** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 1 | 2.67 | **1.83** |
| rush_per_10min | 1.00 | 2.67 | **1.83** |
| saves | 8.33 | 4 | **6.17** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.70 | 22.93 | **21.32** |
| attacking.anchor_dist_m.forward | 25.13 | 22.17 | **23.65** |
| attacking.anchor_dist_m.goalkeeper | 2.25 | 2.27 | **2.26** |
| attacking.anchor_dist_m.midfielder | 17.21 | 18.56 | **17.89** |
| attacking.anchor_dist_shape_m.defender | 17.46 | 17.35 | **17.40** |
| attacking.anchor_dist_shape_m.forward | 18.31 | 18.61 | **18.46** |
| attacking.anchor_dist_shape_m.midfielder | 10.60 | 12.77 | **11.69** |
| attacking.bbox_area_m2 | 1881.8 | 2005.6 | **1943.7** |
| attacking.bbox_depth_m | 41.29 | 42.19 | **41.74** |
| attacking.bbox_width_m | 44.50 | 46.50 | **45.50** |
| attacking.length_m | 41.29 | 42.19 | **41.74** |
| attacking.nearest_mate_mean_m | 11.83 | 12.18 | **12.00** |
| attacking.nearest_mate_p10_m | 5.45 | 5.70 | **5.57** |
| attacking.pct_of_open_play | 48.71 | 51.29 | **50** |
| attacking.stretch_m | 19.08 | 19.84 | **19.46** |
| attacking.width_m | 44.50 | 46.50 | **45.50** |
| defending.anchor_dist_m.defender | 19.23 | 22.47 | **20.85** |
| defending.anchor_dist_m.forward | 27.90 | 25.05 | **26.47** |
| defending.anchor_dist_m.goalkeeper | 2.58 | 2.54 | **2.56** |
| defending.anchor_dist_m.midfielder | 17.22 | 18.35 | **17.78** |
| defending.anchor_dist_shape_m.defender | 18.78 | 18.44 | **18.61** |
| defending.anchor_dist_shape_m.forward | 20.33 | 20.24 | **20.28** |
| defending.anchor_dist_shape_m.midfielder | 10.59 | 12.15 | **11.37** |
| defending.bbox_area_m2 | 1453.5 | 1477.9 | **1465.7** |
| defending.bbox_depth_m | 37.10 | 37.04 | **37.07** |
| defending.bbox_width_m | 37.63 | 38.04 | **37.83** |
| defending.length_m | 37.10 | 37.04 | **37.07** |
| defending.line_x_std_m | 5.80 | 5.73 | **5.77** |
| defending.line_x_variance_m2 | 60.09 | 59.58 | **59.83** |
| defending.nearest_mate_mean_m | 10.22 | 10.34 | **10.28** |
| defending.nearest_mate_p10_m | 5.09 | 5.28 | **5.18** |
| defending.pct_of_open_play | 51.29 | 48.71 | **50** |
| defending.pct_outfield_behind_ball | 69.62 | 74.16 | **71.89** |
| defending.stretch_m | 16.58 | 16.53 | **16.56** |
| defending.swarm2_pct | 0.14 | 0.18 | **0.16** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.63 | 38.04 | **37.83** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 14.33 | 16.33 | **15.33** |
| counterpress_pct | 41.39 | 50.88 | **46.13** |
| forward_recovery_speed_mps_0_5s | 7.29 | 7.17 | **7.23** |
| forward_sprint_share_0_5s | 71.92 | 71.18 | **71.55** |
| forward_sprint_share_0_5s_7mps | 62.80 | 59.41 | **61.10** |
| forwards_staying_high_mean | 1.54 | 1.17 | **1.36** |
| in_shape_at_turnover_pct | 67.22 | 78.36 | **72.79** |
| mid_recovery_speed_mps_0_5s | 6.62 | 6.35 | **6.49** |
| mid_sprint_share_0_5s | 64.11 | 57.42 | **60.76** |
| mid_sprint_share_0_5s_7mps | 52.04 | 46.36 | **49.20** |
| outfield_stamina_end_permille | 892.1 | 896.7 | **894.4** |
| pct_outfield_behind_ball_at_3s | 70.94 | 80.36 | **75.65** |
| pct_outfield_behind_ball_at_6s | 79.47 | 83.97 | **81.72** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 20.79 | 6.67 | **13.73** |
| time_to_shape_s | 1.04 | 0.55 | **0.79** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 25.25 | 15.09 | **20.17** |
| time_to_shape_static_s | 0.67 | 0.24 | **0.45** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 13.14 | 15.05 | **14.10** |
| cluster_pct | 9.26 | 8.31 | **8.79** |
| depth_m | 40.43 | 40.05 | **40.24** |
| forward_options_mean | 0.69 | 0.58 | **0.64** |
| nearest_option_dist_m | 12.40 | 12.79 | **12.60** |
| open_options_mean | 3.62 | 3.32 | **3.47** |
| open_options_p10 | 0.33 | 0 | **0.17** |
| pass_target_open_pct | 79.11 | 76.81 | **77.96** |
| passes_completed_tracked | 112.3 | 109.3 | **110.8** |
| release_pass_completed_pct | 61.11 | 72.22 | **66.67** |
| releases_per_10min | 2.67 | 4.33 | **3.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 2.00 | 1.67 | **1.83** |
| ticks_with_le1_option_pct | 18.44 | 21.08 | **19.76** |
| width_m | 44.22 | 46.16 | **45.19** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.69 | 9.62 | **9.65** |
| accel_gt10_pct | 46.50 | 46.24 | **46.37** |
| accel_mean_mps2 | 9.68 | 9.60 | **9.64** |
| class_time_pct.0 | 6.09 | 6.22 | **6.16** |
| class_time_pct.1 | 2.87 | 2.72 | **2.79** |
| class_time_pct.2 | 72.06 | 71.62 | **71.84** |
| class_time_pct.3 | 18.98 | 19.44 | **19.21** |
| dspeed_max_mps_per_tick | 4.36 | 3.76 | **4.06** |
| heading_change_p95_deg_per_tick_gt3mps | 3.07 | 3.10 | **3.08** |
| heading_change_pct.0_10 | 99.74 | 99.74 | **99.74** |
| heading_change_pct.10_45 | 0.25 | 0.25 | **0.25** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 9.51 | 9.23 | **9.37** |
| lateral_accel_mean_mps2 | 7.04 | 7.06 | **7.05** |
| reversals_per_player_min | 0.01 | 0.00 | **0.01** |
| side_flips_by_class.0_per_player_min | 94.72 | 96.21 | **95.46** |
| side_flips_by_class.0_share_pct | 25.82 | 26.67 | **26.25** |
| side_flips_by_class.1_per_player_min | 52.17 | 53.49 | **52.83** |
| side_flips_by_class.1_share_pct | 6.73 | 6.49 | **6.61** |
| side_flips_by_class.2_per_player_min | 15.79 | 15.96 | **15.88** |
| side_flips_by_class.2_share_pct | 51.10 | 50.89 | **50.99** |
| side_flips_by_class.3_per_player_min | 19.23 | 18.44 | **18.84** |
| side_flips_by_class.3_share_pct | 16.35 | 15.95 | **16.15** |
| side_flips_cause.desired_per_player_min | 6.69 | 6.63 | **6.66** |
| side_flips_cause.filter_per_player_min | 13.65 | 14.00 | **13.83** |
| side_flips_cause.limiter_per_player_min | 1.07 | 0.97 | **1.02** |
| side_flips_cause.sampler_per_player_min | 0.87 | 0.87 | **0.87** |
| side_flips_per_player_min | 22.28 | 22.47 | **22.37** |
| side_flips_schmitt_per_player_min | 34.40 | 34.02 | **34.21** |
| side_flips_speed_ge3_per_player_min | 25.27 | 25.49 | **25.38** |
| side_flips_speed_lt3_per_player_min | 10.52 | 10.78 | **10.65** |
| speed_oscillation_pct | 3.20 | 3.14 | **3.17** |
| turn_rate_mean_deg_per_s | 80.85 | 80.86 | **80.85** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.03 | 0.03 | **0.03** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 2.37 | 2.37 | **2.37** |
| any.stuck_mean_ticks | 25.95 | 25.95 | **25.95** |
| any.stuck_pairs | 8.33 | 8.33 | **8.33** |
| any.ticks_gt1cm_per_min | 8.73 | 8.73 | **8.73** |
| any.ticks_per_min | 28.89 | 28.89 | **28.89** |
| correction_vel_corrected_p50_mps | 1.01 | 1.13 | **1.07** |
| correction_vel_corrected_p99_mps | 8.94 | 12.59 | **10.76** |
| correction_vel_corrected_pct | 0.04 | 0.05 | **0.05** |
| correction_vel_max_mps | 10.63 | 13.81 | **12.22** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.03 | 0.04 | **0.04** |
| opponent.depth_max_m | 0.03 | 0.03 | **0.03** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 2.37 | 2.37 | **2.37** |
| opponent.stuck_mean_ticks | 25.95 | 25.95 | **25.95** |
| opponent.stuck_pairs | 8.33 | 8.33 | **8.33** |
| opponent.ticks_gt1cm_per_min | 8.73 | 8.73 | **8.73** |
| opponent.ticks_per_min | 28.89 | 28.89 | **28.89** |
| teammate.depth_max_m | 0 | 0 | **0** |
| teammate.depth_mean_m | 0 | 0 | **0** |
| teammate.events_per_min | 0 | 0 | **0** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0 | **0** |
| teammate.ticks_per_min | 0 | 0 | **0** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 12.17 | 12.17 | **12.17** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 1081.0 | 1081.0 | **1081.0** |
| depth.max_cm | 2.70 | 2.70 | **2.70** |
| depth.mean_cm | 0.70 | 0.70 | **0.70** |
| depth.onset_closing_speed_mean_mps | 2.10 | 2.10 | **2.10** |
| depth.onset_closing_speed_shallow_mean_mps | 2.10 | 2.10 | **2.10** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 43.66 | 43.86 | **43.76** |
| dual_chaser_pct_of_loose | 13.64 | 11.53 | **12.59** |
| dual_chaser_ticks_per_min | 342.5 | 289.7 | **316.1** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.18 | 0.19 | **0.18** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 16.33 | 16.67 | **16.50** |
| headers_clear | 0.33 | 0 | **0.17** |
| headers_pass | 15 | 15 | **15** |
| headers_shot | 1 | 1.67 | **1.33** |
| jumps_gk | 6.33 | 5 | **5.67** |
| jumps_outfield | 32.33 | 36 | **34.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.74 | 37.07 | 31-46 |
| width_m | 45.50 | 37.83 | 35-48 |
| stretch_m | 19.46 (outside) | 16.56 (outside) | 7-16 |
| nearest_mate_mean_m | 12.00 | 10.28 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.57 | 5.18 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## Metric definitions

- **aerial.headers (+ _shot/_clear/_pass)**: Outfielder with z > 0.14 m whose recent_kick_ticks rose versus the previous tick (a new contact); split by recent_kick_kind: 4/5 shot, 3 clearance/lob, else pass/flick.
- **aerial.jumps_outfield / aerial.jumps_gk**: Count of z going from <= 0 to > 0 between consecutive open-play ticks (outfielders / GK; GK dives that leave the ground count).
- **aerial.max_airborne_outfield**: Max number of the side's outfielders with z > 0 on one open-play tick.
- **collision.<class>.depth_mean_m / depth_max_m**: Overlap depth 0.8 m - centre distance over all overlapping pair-ticks of the class: mean, and maximum over the match.
- **collision.<class>.events_per_min**: Overlap episodes per open-play minute: a pair's maximal run of consecutive open-play ticks below 0.8 m counts once (runs are cut when open play stops).
- **collision.<class>.stuck_pairs / stuck_mean_ticks**: Stuck pair = overlap episode lasting more than 10 consecutive open-play ticks (no relative-speed condition). Count per match and mean episode length in ticks (60 ticks = 1 s; 0 when there are none).
- **collision.<class>.ticks_gt1cm_per_min**: Open-play ticks with at least one pair of the class overlapping by more than 1 cm (centre distance < 0.79 m), per open-play minute. The state is sampled after the sim's separation pass, which leaves resolved pairs at 0.8 m minus fixed-point rounding (resting contact); this variant counts only residual penetration the pass did not resolve.
- **collision.<class>.ticks_per_min**: Round 3. Pair classes: any (every on-pitch pair, both teams, GKs included), teammate (pairs of this side's players only), opponent (home-away pairs). An overlap is a pair whose centres are closer than 0.8 m (the sim's min_sep = 2 x 0.4 m body radius) on an open-play tick, sampled after the sim's separation pass. ticks_per_min = open-play ticks with at least one overlapping pair of the class / open-play minutes. 'any' and 'opponent' are match-level and identical in the home and away maps; 'teammate' is the side's own pairs, so match any = home teammate + away teammate + opponent for events.
- **collision.correction_vel_corrected_pct / corrected_p50_mps / corrected_p99_mps / max_mps**: Same samples restricted to corrected ones (> 0.01 m/s; fixed-point noise is ~1e-7 m/s): % of samples corrected, nearest-rank p50 / p99 of the corrected samples, and the match maximum over all samples. Contact is rare, so the unconditional p50/p95 are ~0 and the conditional ones characterise the push-out itself.
- **collision.correction_vel_p50_mps / p95 / p99 / pct_gt_0_3**: Position-correction velocity per player per consecutive open-play tick pair: |(pos_t - pos_t-1) * 60 - vel_t| in m/s, all on-pitch players incl. GK. vel_t is the published end-of-tick velocity, which the sim integrated (pos += vel * dt) before the separation pass, so with no contact the value is 0 apart from touchline clamps; with contact it is push-out displacement / dt minus the separation pass's own velocity impulse/slip (both act along the contact, so this is a lower bound of the pure push-out speed). Nearest-rank percentiles over the match; pct_gt_0_3 = % of samples above 0.3 m/s (the research report's p99 target).
- **collisions.depth.carrier_episode_mean_ticks**: Mean length in ticks of overlap episodes (a pair's maximal run of consecutive open-play ticks below 0.8 m, as collision.<class>.events_per_min) in which one body of the pair was the ball carrier on at least one tick.
- **collisions.depth.carrier_ticks_gt5cm_per_10min / carrier_ticks_gt10cm_per_10min**: Same, counting only pairs one of whose bodies is the ball carrier (MatchState.ball.owner on that tick; no carrier while the ball is loose or in flight).
- **collisions.depth.jostle_pair_ticks_per_10min**: Round 5. Pair-ticks of a mutual jostle (PlayerState::jostle_partner pointing at each other, jostle_ticks < 90: 60 open + 30 cooldown) whose centres are closer than 0.8 m. Such a pair rests at 0.58 m by design (2 x JOSTLE_RADIUS_MM) and ramps back to 0.8 m over the cooldown (avoidance::jostle_pair_dist_mm), so every collision.* and collisions.depth.* measure judges it against that distance instead of 0.8 m; this key shows how much legal shoulder contact was excluded that way.
- **collisions.depth.mean_cm / max_cm**: Round 5. Conditional means in gk.dive.* and collisions.depth.* (*_mean_*) are omitted from a match with no samples, so seed means average over the matches that have them. Match-level (identical in both side maps). Penetration depth = 0.8 m - centre distance, in cm, over every overlapping on-pitch pair (both teams, GKs included) on every open-play tick (the same pair-ticks as collision.any.depth_*): mean and match maximum.
- **collisions.depth.onset_closing_speed_mean_mps / _deep_mean_mps / _shallow_mean_mps**: Closing speed at overlap onset (first tick of an episode): (v_a - v_b) . unit(p_b - p_a) with both bodies' velocities of the previous tick (which must be open play) and this tick's centre line, m/s, > 0 = approaching. Mean over running-play episodes (restart-onset episodes excluded), over those whose deepest tick exceeded 5 cm (deep), and over the others (shallow).
- **collisions.depth.restart_onset_episodes_per_10min**: Overlap episodes already present on the first open-play tick after a stoppage (the restart arrangement placed the pair closer than 0.8 m; no approach velocity exists), per 10 open-play minutes. Excluded from the onset closing-speed means; their depths still count in mean_cm / max_cm / ticks_gt*.
- **collisions.depth.running_ticks_gt5cm_per_10min / running_ticks_gt10cm_per_10min**: Same as ticks_gt5cm / ticks_gt10cm, counting only pairs whose overlap episode began in running play (not on the first open-play tick after a stoppage; see restart_onset_episodes_per_10min): interpenetration produced by movement rather than by the restart arrangement.
- **collisions.depth.ticks_gt5cm_per_10min / ticks_gt10cm_per_10min**: Open-play ticks with at least one pair deeper than 5 cm / 10 cm, per 10 open-play minutes.
- **contact.carrier_episodes_per_10min**: Round 6. Contact episodes whose first tick has this side's player as the ball carrier (the carrier being contacted); off-ball + home carrier + away carrier = all episodes.
- **contact.controlled_player_episodes_per_10min**: Round 6. Contact episodes involving the side's controlled player (MatchState::controlled_idx on the first tick; the human-controlled player on an autopilot side, the CPU's active player otherwise).
- **contact.episodes_per_10min / off_ball_episodes_per_10min**: Round 6. Match-level (identical in both maps). Contact episodes (general.contact_episode) per 10 open-play minutes, and those in which neither body was the ball carrier (ball.owner) on the first tick.
- **contact.initiated_per_10min**: Round 6. Contact episodes initiated by this side: on the first tick, this side's body had the larger closing speed along the centre line (velocity . unit vector toward the other body, using the previous tick's velocities when that tick was open play; ties go to home). Home + away = all episodes.
- **coord.cruise_over72_pct**: Over outfielder-ticks of eligible players (not the ball carrier, more than 8 m from the ball, and not one of the side's two outfielders closest to the ball, ties by slot): % with speed > 0.72 * top speed. Top speed approximates the sim's step_all_players at full stamina with full sprint throttle and no carrier/jockey/direction penalty: (5.45 + 0.026 * pace) m/s * 1.205 (5v5) or * 1.220 (11v11); stamina, the facing-alignment scale and run boosts are ignored, so a tired player's real top speed is lower than assumed (the metric is a lower bound on violations).
- **coord.dual_chaser_ticks_per_min / dual_chaser_pct_of_loose**: Open-play ticks with ball.owner == None (includes passes and shots in flight) on which >= 2 of this side's on-pitch players (GK included) are within 8 m of the ball (xy) and closing on it at > 1.5 m/s (vel . unit(ball - pos)); per open-play minute, and as % of loose-ball ticks.
- **coord.engagers3_ticks_per_min / engagers3_pct_of_carrier_ticks**: Open-play ticks where the opponent owns the ball and >= 3 of this side's outfielders are within 2.5 m of the carrier; per open-play minute, and as % of ticks with an opposing carrier (same denominator as swarm3_pct).
- **coord.mark_steal_per_defender_min**: Round 4 (area T). Changes of a defender's mark target (TeamAiMemory::mark_of goes from opponent A to a different opponent B, both not AI_NONE) while A is still within 1.35 x the marking zone (9 m in 11v11, 7 m in 5v5) of the defender's position, per defender-minute; defender-minutes count on-pitch outfielder ticks of open play while the opponent owns the ball. The FIFA 12 'steal' failure mode.
- **coord.max_simultaneous_chasers**: Maximum number of this side's players meeting the chaser condition on one loose-ball tick.
- **def.interception_events_per_10min**: Round 6. The sim's own MatchEventType::Interception events of the side (a player gaining control while the opponent's pass is in flight), per 10 open-play minutes; for comparison with def.interceptions_per_10min.
- **def.interceptions_per_10min**: Round 6. Opponent tracked passes (general.pass_tracking) that end intercepted by this side: the next owner, or the next player to kick the ball first time, is a player of this side. Per 10 open-play minutes.
- **def.tackle_attempts_per_10min**: Round 6. Onsets of PlayerActionState::Tackling or Sliding (a player whose action is a tackle or slide on an open-play tick and was not on the previous tick), plus won tackles (MatchEventType::Tackle) by a player who was in neither action on that or the previous tick (the AI's step-in claim, which has no tackle action), per 10 open-play minutes.
- **def.tackle_success_pct**: Round 6. 100 * tackles won / tackle attempts (as def.tackle_attempts_per_10min); omitted without attempts.
- **def.tackles_won_per_10min**: Round 6. MatchEventType::Tackle events of the side (the sim emits one when a tackle, slide or step-in wins or pokes the ball away), per 10 open-play minutes.
- **final_hashes**: MatchSimulation::state_hash() after the final tick, one per seed, hex. Identical hashes on a rerun prove determinism; any sim change will change them.
- **general.autopilot**: Round 4. --home-controller / --away-controller autopilot sets that side to SideController::Human and, before every tick, feeds it psfc_sim::ai::suggest_cpu_input(sim.state(), side, difficulty) (the side-effect-free CPU input, computed from the state after the previous tick, i.e. one tick of input latency; the other side's frame is idle and ignored). This drives the human-side paths (auto-switch, controlled player, teammate contain) that CPU-vs-CPU never runs. Config ids/labels name such a side 'autopilot-<difficulty>'; CPU-only ids are unchanged. Final hashes are deterministic: the unit test autopilot_match_is_deterministic runs the same autopilot config twice and asserts identical state_hash.
- **general.contact_episode**: Round 6. A contact episode is a maximal run of consecutive open-play ticks on which a home-away pair of on-pitch players has centres closer than 0.82 m (the sim's 0.81 m contact shell plus 1 cm slop, as human.contact.*; a mutual jostle at 0.58 m counts), counted once on its first tick; a stoppage ends every episode.
- **general.high_turnover**: Round 6. A turnover (general.turnover) won by this side whose new owner stands in his attacking half (x * attack_sign > 0) on the turnover tick t0 opens a 10 s (600-tick) punishing window, closed early by a stoppage (the goal tick itself still counts) or by the side's next high turnover.
- **general.means**: mean_home / mean_away are means over seeds; mean_teams is the mean of mean_home and mean_away (for *_max keys this is a mean of per-match maxima).
- **general.pass_tracking**: Round 6. A tracked pass is a MatchEventType::Pass of the side emitted on an open-play tick whose previous tick was also open play (a kick-off or set-piece delivery is taken on the tick the phase turns OpenPlay, so those are restart passes, pass.restart_passes_per_10min) and launched with a pass in flight (BallState::pass_in_flight of that team, launched this tick, passer = the event's footballer). A Pass event with no pass in flight is a clearance (pass.clearances_per_10min). Its kind is the passer's PlayerState::recent_kick_kind on the launch tick: 1 ground, 2 through, 3 lofted (lob, cross, lofted through). It ends at the first of: a stoppage (incomplete); a Pass or Shot event by another player (a first-time kick: completed if a teammate kicked, intercepted if an opponent did); or an open-play tick with a ball owner (completed if a teammate other than the passer, intercepted if an opponent, incomplete if the passer himself). Deflections without ownership do not end it: the next owner decides, so a pass a defender touches on its way to a teammate counts as completed here, where Opta's completion ('goes to a teammate directly without a touch from an opposition player', Opta Analyst definitions) would not.
- **general.phase**: Per side and open-play tick: 'attacking' if ball.owner is that side, else (ball loose) if ball.last_touch_team is that side; 'defending' if the owner / last toucher is the opponent; ticks with no owner and no last touch are excluded from phase metrics.
- **general.reception**: Round 6. A reception is an open-play tick on which ball.owner is an outfield player (slot != 0) of the opponent who is not the last owner seen in the current open-play stretch (a loose ball between the same player's touches is not a new reception; a stoppage clears the last owner).
- **general.round6**: Round 6 (measurement round). Unless stated otherwise the round-6 keys are per side; *_per_10min = count * 10 / the side's open-play minutes (the match clock only runs in open play, so at --minutes 10 a per-10-minute rate equals the per-match count). Conditional means and shares are omitted from a match without samples, so seed means average over the matches that have them. Events are read on the tick they are emitted (MatchSimulation::drain_events after every tick, all phases); the state is sampled after the same tick.
- **general.sampling**: The sim is ticked at 60 Hz with both controllers set to SideController::Cpu(difficulty) and idle external input; MatchState is sampled after every tick. 'Open play' = MatchPhase::OpenPlay. Per-player deltas only use pairs of consecutive open-play ticks with the same footballer in the slot; sent-off players are skipped. Coordinates are metres, x along the pitch, own goal line at x = -attack_sign(second_half_swapped) * pitch_length/2.
- **general.support**: Round 4. Support metrics are sampled on open-play ticks where an outfielder (slot != 0) of the side is ball.owner (carrier ticks). Open lane to a teammate: no on-pitch opponent (GK included) within 1.5 m of the segment carrier -> teammate. Offside: mirrors the sim's is_player_offside_at_pass: offsides_enabled, teammate (not the GK) past the offside-zone line (halfway in 11v11, +half_length/3 in 5v5 Rush), more than 0.15 m ahead of the ball and more than 0.2 m ahead of the second-last on-pitch opponent (GK included), all along the attacking axis (this is the task's 'ahead of the second-last opponent' rule with the sim's own zone, ball and tolerance conditions, so it matches what the referee would flag). Open option: an outfield teammate 6-30 m from the carrier with an open lane and not offside.
- **general.turnover**: Round 4. A turnover against side L happens on the open-play tick t0 on which the opponent O becomes ball.owner while the previous open-play owner was a player of L whose last owned tick is at most 120 ticks (2 s) earlier, with no stoppage in between (any non-open-play tick clears the last owner). So the ball goes from L to O directly (tackle, interception of a pass, keeper claim of a shot or cross) or after a loose spell of at most 2 s; a loose ball contested for longer, and restarts (throw-ins, goal kicks, free kicks), are not turnovers. A transition episode for L starts at t0 and ends at the first of: a stoppage, L owning the ball again, or t0 + 15 s. All trans.* metrics are in the losing side's map.
- **gk.catch_share_pct**: gk.catches / (gk.catches + gk.parries + gk.tips_over) * 100 (MatchEventType::Save events); omitted from a match without saves. Report target 55-70 % (FIFA 10-14 keepers caught most saves).
- **gk.catches / gk.parries / gk.tips_over**: MatchEventType::Save events for this side classified by detail text: 'catches' -> catch, 'tips' -> tip over, anything else -> parry.
- **gk.claims_non_save**: gk.gathers - gk.catches (possession gains that were not a shot catch: crosses, loose balls, back passes; approximate).
- **gk.dive.down_mean_ticks / down_max_ticks**: Diving ticks with z <= 40 mm (on the turf; before round 5 this was the sim's dive-exit gate, since round 5 the dive runs its kind's table length and lands at its ground-contact edge), per dive; mean and match maximum.
- **gk.dive.duration_mean_ticks / duration_max_ticks**: Dive duration = ticks from the first Diving tick to the first following tick that is not Diving (Cooldown, Normal after the kickoff reset, ...): the time the keeper is committed to the dive. Mean over the side's dives and match maximum. Dives still Diving at full time are closed at the final tick.
- **gk.dive.frozen_ticks / frozen_ticks_per_10min**: Ticks on which a diving player (between his dive start and his return to Normal) is in Diving, GettingUp or Cooldown while the phase is MatchPhase::GoalScored AND his action state is identical to the previous sampled GoalScored tick (the counter did not advance). Before round 5 tick() returned early in that phase so every such tick counted; since round 5 the lifecycle keeps counting down, so this is the frozen-keeper time proper. Per match, and per 10 open-play minutes.
- **gk.dive.gt90_count**: Dives whose duration (as in duration_mean_ticks) exceeds 90 ticks, per match. Before round 5 that was the GoalScored celebration length, so it flagged dives frozen by the celebration; since round 5 a full-extension dive is 96 ticks by design (DIVE_TOTAL_TICKS[3]), so this now counts those and the frozen signals are frozen_ticks and reset_by_kickoff_pct.
- **gk.dive.in_goal_scored_pct**: % of dives with at least one Diving tick sampled while the phase is GoalScored (the dive runs into the goal celebration).
- **gk.dive.live_ball_down.<branch>_ticks_per_10min**: Keeper live-ball branch split of gk.dive.live_ball_down_ticks per 10 open-play minutes, by PlayerState::gk_recovery.branch on the tick: gather (GatherFromGround, hands on the way to a loose ball within reach), redive (a chained reflex dive from the ground at a follow-up shot), scramble (ScrambleUp: live ball within 4 m but out of reach), dead_ball (everything else, mainly the uncut airborne phase of the dive). gather + redive + scramble + dead_ball = live_ball_down_ticks_per_10min; airborne is the subset of dead_ball ticks in the dive proper (Diving before its ground-contact edge: launch, flight and landing, which the branch never cuts).
- **gk.dive.live_ball_down_ticks / live_ball_down_ticks_per_10min**: Round-5 fix. Ticks the keeper spends in Diving or GettingUp while the ball is in open play, not in his hands, and within 4 m of him: time he is out of action with a live ball next to him. Per match and per 10 open-play minutes.
- **gk.dive.per_10min / gk.dive.count**: Round 5. A dive starts on a sampled tick (every phase, not only open play) on which a player of the side (in practice the GK slot) is in PlayerActionState::Diving and was not on the previous tick's dive track. Count per match and per 10 open-play minutes.
- **gk.dive.reset_by_kickoff_pct**: % of dives whose Diving state ended on a tick right after a GoalScored tick (the next phase's kickoff arrangement reset the action to Normal): the keeper never got up on his own during the celebration. Expected to drop to 0 once dives keep running during GoalScored.
- **gk.dive.to_normal_mean_ticks**: Ticks from the first Diving tick until the player is next in PlayerActionState::Normal (Diving + Cooldown + any other non-Normal action in between); mean over dives. A dive not back in Normal at full time counts up to the final tick.
- **gk.excursion_mean_s / gk.excursions_gt1s_per_10min**: Excursion = maximal run of consecutive open-play ticks with the GK outside the goal area (ended by re-entering or by open play stopping; one still open at full time is dropped). Mean duration in seconds, and the rate of excursions longer than 1 s per 10 open-play minutes (filters edge flicker out of rush counts).
- **gk.gathers**: Open-play ticks where ball.owner becomes (side, 0) after not being (side, 0) on the previous open-play tick (any GK gaining possession: catches, claims, picking up loose balls).
- **gk.goals_conceded**: Opponent score increments (includes own goals).
- **gk.goals_conceded_gk_gt3m_off_line**: Conceded goals where the GK's distance from his own goal line at the tick of the scoring side's last Shot event (within 10 s before the goal) was > 3 m.
- **gk.goals_conceded_no_shot_found**: Conceded goals with no Shot event by the scoring side in the preceding 10 s (own goals, deflections); excluded from the line-distance check.
- **gk.hands.gt6s_count / gt8s_count**: Round 6. Holds longer than 6 s (the six-second rule before 2025/26) and 8 s (IFAB Law 12 from 2025/26: a corner to the opponents), per match. Expected 0.
- **gk.hands.holds / hold_mean_s / hold_max_s**: Round 6. A hold is a maximal run of consecutive ticks (any phase) on which ball.owner is this side's slot 0 with BallState::gk_hold_ticks > 0 (ball in the keeper's hands; the Laws' count starts at control, even with the keeper on the ground). Count per match, mean and maximum duration in seconds (mean omitted without holds).
- **gk.line_dist_at_conceded_shot_mean_m**: Mean GK line distance at the attributed shot tick over conceded goals with a shot found.
- **gk.line_dist_mean_m / gk.line_dist_max_m**: GK distance |gk.x - own_goal_x| in metres over open-play ticks (mean / max).
- **gk.parry_central_rest_pct**: % of this keeper's parries (Save events classified as parry, including blocks off his body on the ground) whose ball comes to rest in the central channel, or goes in: the ball is followed from the save until it is owned, touched by anyone, slower than 1 m/s, out of open play or 240 ticks old; central = a goal conceded meanwhile, or at that moment within 6 m of the goal line and between the posts. Omitted without parries. Report target <= 15 %.
- **gk.pct_outside_6yd**: % of open-play ticks where the GK (slot 0) is outside the goal area: depth from own goal line > 5.5 m OR |y| > goal_width/2 + 5.5 m. Same FIFA goal-area geometry for 5v5 and 11v11 (MatchFormat has no goal-area field).
- **gk.pct_outside_box**: % of open-play ticks where the GK is outside the penalty area: depth > penalty_box_depth OR |y| > penalty_box_width/2 (from MatchFormat).
- **gk.rebound_goals_conceded**: Round-5 fix. Goals conceded within 120 ticks (2 s) of this side's keeper's own parry or tip-over (MatchEventType::Save not classified as a catch): the rebound the keeper could not get up for.
- **gk.rush_count / gk.rush_per_10min**: Rush event = open-play tick where the GK was inside the goal area on the previous open-play tick, is outside it now, and dot(gk.vel, ball.xy - gk.pos) > 0 (moving toward the ball). Per 10 min = count * 10 / open-play minutes.
- **gk.saves**: PlayerMatchStats.saves of the GK slot's footballer.
- **gk.scenario_switches_per_10min / gk.scenario_distinct_values**: Only present when a GK scenario field exists in the public state: the first serde key of the GK PlayerState (then of MatchState; per-side arrays indexed by side) containing 'scenario', 'gk_mode', 'keeper_mode' or equal to 'gk_state'. Switches = open-play ticks where the serialized value differs from the previous sample (MatchState fields are sampled every 30 ticks). seed reports also list ticks per value.
- **human.contact.forward_kept_mean**: Steering-authority round. Mean over the same ticks of (end-of-tick velocity . command) / |command|^2: the share of the command's speed kept along its own direction (1 = untouched).
- **human.contact.heading_dev_mean_deg**: Steering-authority round. Over those contact ticks whose pre-contact command (PlayerState::steer_debug.pre_contact: the velocity after the motion limits, before the non-penetration constraint, the hard-core response and the outcome ladder) is at least 0.5 m/s: mean angle in degrees between that command and the end-of-tick velocity. This is the heading change contact induces on the controlled player.
- **human.contact.heading_dev_p95_deg**: Steering-authority round. Nearest-rank 95th percentile of the angle in human.contact.heading_dev_mean_deg.
- **human.contact.reversal_ticks**: Steering-authority round. Count of those contact ticks on which the end-of-tick velocity points against the command (negative dot product): contact reversed the controlled player's heading. Must be 0.
- **human.contact.ticks_per_10min**: Steering-authority round; human (autopilot) sides only. Open-play ticks on which the side's controlled outfield player (MatchState::controlled_idx) had an opponent closer than 0.82 m (the sim's 0.81 m shell plus 1 cm contact slop), per 10 open-play minutes.
- **human.contact_stumbles_per_10min**: Steering-authority round. The part of human.stumbles_per_10min that is a contact stumble from the body-contact outcome ladder (PlayerState::contact_stumble_ticks > 0 at onset; slowed, still steering); the rest are tackle falls (PlayerActionState::Stumbled).
- **human.stumble_mean_ticks**: Steering-authority round. Mean length in ticks of those stumble episodes (open-play ticks from onset until neither stumble state is active).
- **human.stumbles_per_10min**: Steering-authority round; human sides only. Stumble episodes that start while the player is the side's controlled player (PlayerActionState::Stumbled, or the human contact stumble PlayerState::contact_stumble_ticks > 0), per 10 open-play minutes.
- **match(meta).goals_total / shots_total**: Both sides combined.
- **match(meta).open_play_minutes**: Open-play ticks / 3600.
- **match(meta).open_play_pct_of_ticks**: Open-play ticks as % of all simulated ticks (includes kick-offs, set pieces, celebrations, half time).
- **match.fouls**: Sum of PlayerMatchStats.fouls_committed.
- **match.goals**: Final score for the side.
- **match.offsides**: Count of MatchEventType::Offside events whose team is this side (the offending side).
- **match.passes_completed_pct**: 100 * sum(passes_completed) / sum(passes_attempted).
- **match.possession_pct**: 100 * possession_ticks[side] / (possession_ticks[home] + possession_ticks[away]) as kept by the sim.
- **match.shots**: Sum of PlayerMatchStats.shots over all players who appeared (starters + subs).
- **match.shots_on_target**: Sum of PlayerMatchStats.shots_on_target (the sim rolls this back on blocks/woodwork misses).
- **move.accel_from_pos_mean_mps2**: Same as accel_mean_mps2 but from the second difference of positions over three consecutive open-play ticks (|(p_t - p_t-1) - (p_t-1 - p_t-2)| * 3600): what the renderer actually sees, independent of the vel field.
- **move.accel_gt10_pct**: % of those player-tick pairs with |vel_t - vel_t-1| * 60 > 10 m/s^2 (roughly above a sprinter's peak acceleration).
- **move.accel_mean_mps2**: Mean |vel_t - vel_t-1| * 60 over all consecutive open-play player-tick pairs (m/s^2).
- **move.class_time_pct.<c>**: % of consecutive open-play player-tick pairs whose current tick has move_priority c (the exposure behind the per-class rates).
- **move.dspeed_max_mps_per_tick**: Max ||vel_t| - |vel_t-1|| over the match (m/s per tick).
- **move.heading_change_p95_deg_per_tick_gt3mps**: 95th percentile (nearest rank) of the per-tick heading change |angle(vel_t-1, vel_t)| in degrees, over player-tick pairs with speed > 3 m/s on both ticks.
- **move.heading_change_pct.<bucket>**: Per player per consecutive open-play tick pair with speed > 1 m/s on both ticks: |angle between vel_t-1 and vel_t| bucketed 0-10, 10-45, 45-90, >90 degrees; % of samples. All on-pitch players incl. GK.
- **move.heading_sign_flips_per_player_min**: Over the heading-histogram samples (speed > 1 m/s on both ticks): signed heading change theta_t = atan2(cross(vel_t-1, vel_t), dot(vel_t-1, vel_t)) in degrees. A heading sign flip is a sample where |theta_t| > 1 deg and the previous consecutive sample's |theta_t-1| > 1 deg with opposite signs (left-right-left steering wobble, independent of the 0.02 m/s lateral dead band of side flips). Count / player-minutes.
- **move.lateral_accel_mean_mps2**: Mean |cross(vel_t-1, vel_t)| / |vel_t-1| * 60 over the same samples: velocity change perpendicular to the previous heading (m/s^2).
- **move.reversals_per_player_min**: Count of those samples with dot(vel_t, vel_t-1) < 0, divided by player-minutes (all consecutive open-play player-ticks / 3600).
- **move.side_flips_by_class.<c>_per_player_min / _share_pct**: Round 4. Side flips (move.side_flips_per_player_min) split by psfc_sim::ai::move_priority(state, side, idx) on the tick of the flip (0 carrier / elected chaser / committed keeper, 1 engager or human-controlled, 2 tactical mover, 3 idle / cruising / yielding; outside a fresh plan everyone but the carrier reads 2). per_player_min = flips in class c / player-minutes spent in class c (all consecutive open-play player-tick pairs whose current tick is in class c); share_pct = % of all the side's flips that occurred in class c.
- **move.side_flips_cause.<cause>_per_player_min**: Round 5 (WA1). Raw side flips (move.side_flips_per_player_min) split by the earliest steering stage whose own lateral component (versus the same previous-tick velocity) flipped sign with the same 0.02 m/s dead band on the same tick pair: desired = the desired velocity before local avoidance flipped (decision side: intent, target, input); sampler = the avoidance-selected velocity flipped while the desired one did not; filter = only the filtered command flipped; limiter = none of the three flipped (motion limits, turn limiter, contact constraint; also flips without fresh psfc_sim PlayerState::steer_debug diagnostics, e.g. scripted actions). Each divided by all player-minutes, so the four sum to the raw rate.
- **move.side_flips_per_player_min**: Per player, over the heading-histogram samples (speed > 1 m/s on both ticks): lateral component l_t = cross(vel_t-1, vel_t) / |vel_t-1| (m/s, sign = turning left/right of the previous heading). A side flip is a sample whose l_t and the previous tick's l_t-1 are both above 0.02 m/s in magnitude with opposite signs (avoidance oscillation). Count / player-minutes.
- **move.side_flips_schmitt_per_player_min**: Round 5 (WA1). Schmitt-band variant of move.side_flips_per_player_min over the same samples: a per-player debounced side (left/right of the previous heading) changes only after the lateral component l_t has stayed beyond the opposite +-0.05 m/s band for 4 consecutive samples; each change from one side to the other counts one flip (the first side taken after a gap does not count; the state resets when a tick has no heading sample). Ignores sub-quantum tick-to-tick noise and counts weaving whose half-period is >= 4 ticks. Count / player-minutes.
- **move.side_flips_speed_lt3_per_player_min / _ge3_per_player_min**: Side flips split by the current tick's speed |vel_t| < 3 m/s or >= 3 m/s, each divided by the player-minutes spent in that speed band.
- **move.speed_oscillation_pct**: Over three consecutive open-play ticks where both speed changes exceed 0.05 m/s: % where the speed change flips sign (speed up / slow down / speed up sawtooth). A smooth accelerate-cruise-decelerate profile scores near 0.
- **move.turn_rate_mean_deg_per_s**: Mean of the per-tick heading change (degrees) * 60 over the heading-histogram samples (speed > 1 m/s on both ticks).
- **pass.<kind>_share_pct**: Round 6. % of tracked passes by kind: ground (recent_kick_kind 1), through (2), lofted (3).
- **pass.attempts_per_10min**: Round 6. Tracked open-play passes of the side (general.pass_tracking) per 10 open-play minutes.
- **pass.clearances_per_10min / pass.restart_passes_per_10min**: Round 6. Pass events with no pass in flight (the sim's clearances and headed clearances) and Pass events launched from a restart (kick-off, throw-in, corner, free kick, goal kick), per 10 open-play minutes; neither is a tracked pass.
- **pass.completion.<kind>_pct / pass.completion.switch_pct**: Round 6. Completion % of tracked passes of that kind (ground, through, lofted) and of switches; omitted for a kind with no attempts.
- **pass.completion_pct / pass.intercepted_pct**: Round 6. % of tracked passes completed / intercepted (general.pass_tracking). Unlike match.passes_completed_pct (the sim's own PlayerMatchStats counters over every pass, restarts included) this covers open-play passes only.
- **pass.forward_share_pct**: Round 6. % of tracked passes whose passer-to-target direction is within 75 degrees of the attacking direction (dx > 0 along attack_sign and atan2(|dy|, dx) < 75 deg); sideways is 75-105 deg as in the Opta-based augmented possession framework (Liverpool John Moores University research repository, 'Creating an augmented possession framework to evaluate phases of play').
- **pass.mean_length_m**: Round 6. Mean distance (m) from the passer to the pass's intended target_pos over tracked passes (the intended, not the travelled, length).
- **pass.switch_share_pct**: Round 6. % of tracked passes whose intended target (PassInFlight::target_pos) is at least 50% of the pitch width across from the passer (|dy| >= 0.5 * pitch_width): the StatsBomb Open Data switch ('ball transitioned at least 50% of the pitch', StatsBomb Open Data Specification v1.1); scaled to the format's pitch width. Switches are also counted in their kind.
- **press.closing_down_mean_s / closing_down_median_s**: Round 6. Closing-down time: for each opponent reception (general.reception), seconds from the reception tick until the first open-play tick on which the same opponent still owns the ball and at least one of this side's on-pitch players (keeper included) is within 2 m of him (0 if already within 2 m at the reception). Mean and median (nearest rank) over closed-down receptions. Receptions whose carrier lost or released the ball first are press.closing_down_unpressed_pct; episodes cut by a stoppage are dropped.
- **press.closing_down_unpressed_pct**: Round 6. % of resolved receptions (closed down + released) whose carrier released or lost the ball before any of this side's players came within 2 m.
- **press.pressure_share_pct**: Round 6. % of open-play ticks with an opposing outfield carrier (ball.owner, slot != 0) on which at least one of this side's on-pitch players (keeper included) is within 2 m of him.
- **press.receptions_per_10min**: Round 6. Opponent receptions (general.reception) per 10 open-play minutes: the sample size of the closing-down metrics.
- **punish.high_turnovers_won_per_10min**: Round 6. Turnovers won in the opponent's half (general.high_turnover) per 10 open-play minutes.
- **punish.shot_pct_of_high_turnovers / goal_pct_of_high_turnovers**: Round 6. % of high turnovers whose window contains at least one shot / goal by the side ('how often chances after a defensive error are converted').
- **punish.shots_within_10s_per_10min / goals_within_10s_per_10min**: Round 6. The side's Shot events / goals inside an open punishing window (general.high_turnover), per 10 open-play minutes: chances made from errors in the opponent's build-up.
- **ref.advantages_played**: Round 6. MatchEventType::Advantage events whose team is this side (advantage played for this side after an opponent foul), per match.
- **ref.fouls / ref.fouls_per_10min**: Round 6. MatchEventType::Foul events whose team is this side (the offending side), per match and per 10 open-play minutes. Counts every Foul event (match.fouls counts PlayerMatchStats.fouls_committed, which the sim increments only for challenge fouls).
- **ref.fouls.<kind>_per_10min**: Round 6. Foul events by kind (foul_kind in analytics.rs, from the event detail until events carry a kind): challenge ('Foul by ...': tackles, slides and body checks penalised by handle_foul), double_touch (restart double-touch infringement), other (any other Foul detail; new referee offences land here until foul_kind maps them).
- **ref.fouls_per_yellow**: Round 6. ref.fouls / ref.yellow_cards; omitted without a yellow card.
- **ref.penalties_awarded / penalties_conceded**: Round 6. MatchEventType::PenaltyKick events whose team is this side (awarded) / the opponent (conceded), per match.
- **ref.yellow_cards / red_cards (+ _per_10min)**: Round 6. MatchEventType::YellowCard / RedCard events of the side (second yellows emit both), per match and per 10 open-play minutes.
- **shape.<phase>.anchor_dist_m.<role>**: Mean distance in metres between each player and psfc_sim::ai::world_anchor_for_player(state, side, idx, 0) (static formation slot, no shift) by PlayerRole.
- **shape.<phase>.anchor_dist_shape_m.<role>**: Same for outfielders after subtracting the outfield block's mean x-offset from anchors on that tick: measures loss of shape independent of the whole team pushing up / dropping as a unit.
- **shape.<phase>.bbox_area_m2 / bbox_depth_m / bbox_width_m**: Axis-aligned bounding box of on-pitch outfielders (GK excluded): depth = x-extent, width = y-extent, area = depth * width.
- **shape.<phase>.length_m / width_m / stretch_m**: Round 3 team shape over on-pitch outfielders (GK excluded): length = x extent, width = y extent (same numbers as bbox_depth_m / bbox_width_m, named after the literature), stretch index = mean distance of outfielders to their centroid. Phase attacking = in possession, defending = out of possession (general.phase). Peer-reviewed 11v11 envelope: length 31-46 m, width 35-48 m, stretch 7-16 m; there is no published 5v5 envelope.
- **shape.<phase>.nearest_mate_mean_m / nearest_mate_p10_m**: For every on-pitch outfielder and tick of the phase, distance to the nearest other outfielder of the same side; mean and 10th percentile (nearest rank).
- **shape.<phase>.pct_of_open_play**: % of the side's open-play ticks classified in that phase.
- **shape.defending.line_x_variance_m2 / line_x_std_m**: Population variance (and std dev) of x of the back line while defending. Back line = outfielders with role Defender; if fewer than 2 (5v5 1-2-1 has one), the 2 outfielders with the deepest base_anchor_permille.x.
- **shape.defending.pct_outfield_behind_ball**: Mean % of the side's outfielders strictly goal-side of the ball ((x - ball.x) * attack_sign < 0) while defending.
- **shape.defending.swarm2_pct / swarm3_pct**: % of defending ticks where the opponent owns the ball (a carrier exists) with >= 2 (>= 3) of this side's outfielders within 1.6 m of the carrier.
- **shot.count / shot.per_10min**: Round 6. MatchEventType::Shot events of the side (foot shots and headers; penalties included), per match and per 10 open-play minutes.
- **shot.goals_per_shot**: Round 6. The side's goals (final score, own goals by the opponent included) / match.shots; omitted without shots.
- **shot.mean_distance_m**: Round 6. Mean distance (m) from the shot origin (BallState::shot_origin on the shot tick, else the shooter's position) to the centre of the attacked goal.
- **shot.outside_box_pct**: Round 6. % of the side's shots whose origin is outside the attacked penalty area (MatchFormat penalty_box_depth / width).
- **shot.penalties**: Round 6. Shots taken as penalty kicks, per match.
- **shot.sot_pct**: Round 6. 100 * match.shots_on_target / match.shots (the sim's PlayerMatchStats counters, which roll back on blocks and woodwork misses); omitted without shots.
- **shot.xg / xg_per_10min / xg_per_shot**: Round 6. Expected goals summed over the side's Shot events (per match, per 10 open-play minutes, and per shot). Per shot: 0.8 for a penalty (the shot taken from a SetPiece PenaltyKick phase on the previous tick); otherwise the open-play logistic model of D. Sumpter's Soccermatics course, lesson 2 'Fitting the xG model' (soccermatics.readthedocs.io), fitted on the 8,451 non-penalty shots of Wyscout's public Premier League 2017/18 event data (Pappalardo et al. 2019, 'A public data set of spatio-temporal match events in soccer competitions', Scientific Data 6:236): xG = 1 / (1 + exp(-L)), L = 0.5103 + 0.6338 a - 0.2798 d + 0.1243 x - 0.0300 c + 0.0014 x^2 + 0.0041 c^2 - 0.1251 a x, where x = distance from the attacked goal line (m, clamped to 0.1-40 m, the model's fitted region), c = |y| (m from the long axis), d = sqrt(x^2 + c^2) and a = the angle (rad) the goal mouth subtends at the shot (atan(w x / (x^2 + c^2 - w^2 / 4)), + pi when negative, w = goal width 7.32 m). Headers use the same model (the course fits them separately as an exercise), so headed xG is overstated.
- **support.carrier_pct_of_open_play**: Carrier ticks as % of the side's open-play ticks (sample size of the support metrics).
- **support.cluster_pct**: % of carrier ticks where two outfield teammates other than the carrier are within 4 m of each other and both within 15 m of the carrier.
- **support.forward_options_mean**: Mean number of open options at least 3 m ahead of the carrier along the attacking axis ((x_mate - x_carrier) * attack_sign >= 3).
- **support.nearest_option_dist_m**: Mean distance carrier -> nearest open option, over carrier ticks with at least one open option.
- **support.open_options_mean / open_options_p10 / ticks_with_le1_option_pct**: Number of open options per carrier tick: mean, 10th percentile (nearest rank) across carrier ticks, and % of carrier ticks with 0 or 1 open option.
- **support.pass_target_open_pct / passes_completed_tracked**: From the event stream plus owner transitions (the sim's Pass event carries no receiver): a MatchEventType::Pass of the side within 2 ticks after its last carrier tick starts a pass by that carrier, remembering which teammates (GK included, no distance band) had an open, non-offside lane on that last carrier tick. The pass is completed when the next open-play owner is a teammate other than the passer; any other next owner, or a stoppage, ends it. pass_target_open_pct = % of completed passes whose receiver had an open lane at the moment of the pass; passes_completed_tracked = their count per match (open-play passes only; Pass events also cover clearances, which count when a teammate collects them; set-piece passes are not tracked).
- **support.release_pass_completed_pct**: % of passes launched toward a released / committed runner (as counted for releases_per_10min) whose next open-play owner is that runner; an opponent owning it, another teammate collecting it, or a stoppage (offside, out of play) before any owner is a failure.
- **support.releases_per_10min**: Round 4 (work area 3). Releases of committed runners per 10 open-play minutes: a CPU pass decision selecting a committed runner (TeamAiMemory::run_release with a new run_release_tick), or a ground or through pass of the side (the passer's recent_kick_kind 1 or 2; lofted switches excluded) launched toward a penetrate or called runner (run_role 1 or 5) that no CPU release of the same runner preceded within 60 ticks.
- **support.run_abandon_per_10min**: Round 4 (work area 3). Committed runs abandoned per 10 open-play minutes: a run role in the sim's TeamAiMemory (run_role / run_since: penetrate, support-from-behind, box, decoy, called) that ends or is replaced fewer than 60 ticks after it began, on an open-play tick on which the opponent does not own the ball, the ball is not loose (no owner and no pass of the side in flight), and the runner neither owns it nor is the intended receiver of the side's pass in flight. Runs ended by a stoppage (non-open-play tick), by possession loss, or by receiving the ball are not abandons (FIFA 12's 'change their minds three or four times' failure).
- **support.runs_in_behind_per_10min**: Per outfielder other than the owner, on open-play ticks while his side owns the ball (any owner incl. GK), against the line L = second-last opponent's x along the attacking axis on that tick: a run counts when the player was at or behind L on an earlier such tick (armed) and is now ahead of L with |vel| > 5 m/s. Since the work-area-3 second pass, the ticks of the side's own pass in flight also count for the pass's intended receiver (the other players' states are held), and so does the reception tick on which that receiver becomes the owner. After crossing (counted or not) he must drop more than 1 m behind L to be armed again; losing possession or a stoppage disarms everyone. Count per 10 open-play minutes.
- **support.width_m / support.depth_m**: y-extent / x-extent of the side's on-pitch outfielders (carrier included) on carrier ticks, mean.
- **trans.count_per_10min**: Turnovers suffered by the side (general.turnover) per 10 open-play minutes.
- **trans.counterpress_pct**: % of turnovers after which the side owns the ball again within 6 s (t0 + 360 ticks) with no stoppage in between.
- **trans.forward_recovery_speed_mps_0_5s / forward_sprint_share_0_5s**: Over episode ticks t0 .. t0 + 5 s (exclusive) and the side's on-pitch players with PlayerRole::Forward: mean |vel| (m/s), and % of those player-ticks with |vel| > 6 m/s.
- **trans.forward_sprint_share_0_5s_7mps / mid_sprint_share_0_5s_7mps**: Round 4 (area T). Same as forward_sprint_share_0_5s / mid_sprint_share_0_5s with the threshold at 7.0 m/s (25.2 km/h, the literature's sprint band) instead of 6 m/s, which coincides with the sim's 70% class-3 cruise cap and so counted capped jogging as sprinting.
- **trans.forwards_staying_high_mean**: Mean number of the side's on-pitch Forwards ahead of the ball ((x - ball.x) * attack_sign > 0) at t0 + 6 s, over episodes still running then (rest offence kept high).
- **trans.in_shape_at_turnover_pct**: % of scored time_to_shape episodes (defensive_shape_anchor variant) already in shape on the turnover tick t0 (time 0 s). A high value means the criterion is met by position at the moment of the loss (players already goal-side of the ball), not by a recovery run.
- **trans.mid_recovery_speed_mps_0_5s / mid_sprint_share_0_5s**: Same for PlayerRole::Midfielder.
- **trans.outfield_stamina_end_permille**: Round 4 (area T). Mean stamina_permille of the side's on-pitch outfielders on the last open-play tick of the match (the cost guard for pressing / recovery-sprint urgency).
- **trans.pct_outfield_behind_ball_at_3s / _at_6s**: % of the side's on-pitch outfielders strictly goal-side of the ball at exactly t0 + 3 s (180 ticks) and t0 + 6 s (360 ticks), over episodes still running at that tick (no stoppage, not regained).
- **trans.time_to_shape_s / time_to_shape_capped_pct / time_to_shape_excluded_pct**: Seconds from t0 to the first episode tick on which at least 80% of the side's on-pitch outfielders are either within 5 m of psfc_sim::ai::defensive_shape_anchor(state, side, idx) (the defensive-block slot the AI is assigned, ball-relative via the team memory's ref_ball; falls back to the static slot for unassigned players) or strictly goal-side of the ball ((x - ball.x) * attack_sign < 0). Episodes reaching 15 s without it score 15 s and count as capped (capped_pct = % of scored episodes). Episodes that end earlier by a stoppage or by the side regaining the ball, before reaching shape, are not scored (excluded_pct = % of all turnovers). The tick t0 itself is checked (0 s = already in shape).
- **trans.time_to_shape_static_s /_static_capped_pct / _static_excluded_pct**: Same with the static formation slot world_anchor_for_player(state, side, idx, 0) instead of defensive_shape_anchor: a reference that does not depend on the AI's own block logic, for before/after comparisons across AI changes.

