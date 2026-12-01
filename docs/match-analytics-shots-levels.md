# Match analytics

Preset: `levels`

## Level distinctness: 11v11 CPU vs CPU, same level both sides (10 min x 3 seeds from 1)

No two levels play an identical match.

Distinguishable signature metrics (|legendary - amateur| >= 2 standard errors of the seed-to-seed noise): **18 of 24**.

Adjacent levels, signature metrics that differ by >= 2 standard errors of the two levels' seed noise: amateur -> semi_pro: **10**, semi_pro -> professional: **6**, professional -> world_class: **7**, world_class -> legendary: **6**.

| metric | amateur | semi_pro | professional | world_class | legendary | trend | top - bottom | seed SD | z | distinct | adjacent-step z |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|---|
| def.tackle_attempts_per_10min | 2.83 | 15.83 | 21.83 | 20 | 27 | non-monotone | +24.17 | 2.50 | +11.8 | **yes** | **+8.6** / **+7.1** / -1.4 / **+2.5** |
| def.tackles_won_per_10min | 2.67 | 9.33 | 11.83 | 13.17 | 18 | increasing | +15.33 | 1.55 | +12.1 | **yes** | **+5.3** / **+2.4** / +1.0 / **+3.8** |
| def.interceptions_per_10min | 23.67 | 28.50 | 35.33 | 33.83 | 36.50 | non-monotone | +12.83 | 3.46 | +4.5 | **yes** | **+2.2** / **+2.6** / -0.6 / +0.9 |
| press.closing_down_mean_s | 0.45 | 0.37 | 0.33 | 0.28 | 0.31 | non-monotone | -0.14 | 0.05 | -3.1 | **yes** | -1.7 / -1.1 / -1.5 / +0.7 |
| press.closing_down_median_s | 0.16 | 0.03 | 0.04 | 0.02 | 0.03 | non-monotone | -0.13 | 0.05 | -3.3 | **yes** | **-2.1** / +0.3 / -1.3 / +0.3 |
| press.closing_down_unpressed_pct | 54.08 | 49.36 | 46.92 | 56.65 | 55.07 | non-monotone | +0.98 | 3.10 | +0.4 | no | -1.4 / -1.0 / **+5.5** / -1.0 |
| press.pressure_share_pct | 32.48 | 29.51 | 31.03 | 24.53 | 27.46 | non-monotone | -5.02 | 2.15 | -2.9 | **yes** | **-2.1** / +1.7 / **-5.4** / +1.3 |
| pass.attempts_per_10min | 132.5 | 145 | 161.8 | 178.7 | 178 | non-monotone | +45.50 | 6.36 | +8.8 | **yes** | +1.9 / **+2.5** / **+8.3** / -0.1 |
| pass.through_share_pct | 22.26 | 35.75 | 35.30 | 33.97 | 31.01 | non-monotone | +8.74 | 4.51 | +2.4 | **yes** | **+2.5** / -0.1 / -0.8 / **-2.4** |
| pass.lofted_share_pct | 15.55 | 24.42 | 29.87 | 23.16 | 24.58 | non-monotone | +9.03 | 2.61 | +4.2 | **yes** | **+4.3** / **+2.9** / **-8.5** / +0.6 |
| pass.switch_share_pct | 0 | 0.35 | 0.31 | 0.29 | 0.36 | non-monotone | +0.36 | 0.25 | +1.8 | no | +1.9 / -0.1 / -0.1 / +0.4 |
| pass.forward_share_pct | 68.22 | 67.47 | 60.51 | 60.16 | 58.62 | decreasing | -9.60 | 2.82 | -4.2 | **yes** | -0.3 / **-2.9** / -0.1 / -0.8 |
| pass.mean_length_m | 15.54 | 15.99 | 15.83 | 15.84 | 15.67 | non-monotone | +0.14 | 0.33 | +0.5 | no | **+2.2** / -0.7 / +0.0 / -0.5 |
| pass.completion_pct | 76.42 | 77.04 | 74.60 | 76.79 | 74.90 | non-monotone | -1.51 | 2.18 | -0.9 | no | +0.3 / -1.1 / +1.3 / **-2.3** |
| shot.per_10min | 6 | 6.17 | 5.33 | 3.67 | 2.33 | non-monotone | -3.67 | 1.13 | -4.0 | **yes** | +0.1 / -0.6 / **-2.2** / **-2.8** |
| shot.sot_pct | 32.46 | 49.60 | 50.00 | 50 | 63.89 | increasing (with ties) | +31.43 | 22.85 | +1.7 | no | +1.4 / +0.0 / -0.0 / +0.7 |
| shot.xg_per_shot | 0.19 | 0.24 | 0.23 | 0.24 | 0.33 | non-monotone | +0.14 | 0.05 | +3.7 | **yes** | **+2.0** / -0.3 / +0.4 / +1.7 |
| shot.goals_per_shot | 0.08 | 0.30 | 0.23 | 0.32 | 0.58 | non-monotone | +0.50 | 0.17 | +3.7 | **yes** | +2.0 / -0.6 / +1.3 / +1.5 |
| punish.high_turnovers_won_per_10min | 6.33 | 10 | 12.33 | 9.67 | 11.83 | non-monotone | +5.50 | 1.88 | +3.6 | **yes** | +1.8 / +1.9 / **-2.1** / **+3.9** |
| punish.shot_pct_of_high_turnovers | 32.64 | 23.91 | 20.60 | 10.78 | 9.82 | decreasing | -22.82 | 9.36 | -3.0 | **yes** | -0.9 / -0.5 / -1.5 / -0.2 |
| trans.counterpress_pct | 38.50 | 47.59 | 59.10 | 58.80 | 58.95 | non-monotone | +20.46 | 7.60 | +3.3 | **yes** | +1.4 / +1.7 / -0.0 / +0.1 |
| ref.fouls_per_10min | 1.50 | 1.17 | 2 | 2 | 1.33 | non-monotone | -0.17 | 0.91 | -0.2 | no | -0.4 / +1.1 / +0.0 / -1.3 |
| contact.episodes_per_10min | 106.7 | 130.7 | 134.3 | 155 | 165.3 | increasing | +58.67 | 14.06 | +5.1 | **yes** | +1.4 / +0.3 / **+5.5** / +1.6 |
| match.goals | 0.50 | 1.50 | 1.33 | 1.33 | 1.33 | non-monotone | +0.83 | 0.39 | +2.6 | **yes** | **+2.4** / -0.5 / +0.0 / +0.0 |

## Level distinctness: 5v5 CPU vs CPU, same level both sides (10 min x 3 seeds from 1)

No two levels play an identical match.

Distinguishable signature metrics (|legendary - amateur| >= 2 standard errors of the seed-to-seed noise): **10 of 24**.

Adjacent levels, signature metrics that differ by >= 2 standard errors of the two levels' seed noise: amateur -> semi_pro: **7**, semi_pro -> professional: **5**, professional -> world_class: **5**, world_class -> legendary: **4**.

| metric | amateur | semi_pro | professional | world_class | legendary | trend | top - bottom | seed SD | z | distinct | adjacent-step z |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|---|
| def.tackle_attempts_per_10min | 6.00 | 22.15 | 30.49 | 40.98 | 46.49 | increasing | +40.49 | 3.89 | +12.8 | **yes** | **+11.3** / **+2.7** / **+2.2** / +1.4 |
| def.tackles_won_per_10min | 5.17 | 12.16 | 18.66 | 27.15 | 30.99 | increasing | +25.83 | 3.89 | +8.1 | **yes** | **+4.8** / **+3.0** / +1.8 / +0.8 |
| def.interceptions_per_10min | 19.33 | 21.15 | 21.16 | 20.66 | 20.66 | non-monotone | +1.33 | 2.64 | +0.6 | no | +1.6 / +0.0 / -0.3 / +0.0 |
| press.closing_down_mean_s | 0.36 | 0.32 | 0.29 | 0.29 | 0.28 | decreasing | -0.08 | 0.04 | -2.4 | **yes** | -1.0 / -1.4 / -0.6 / -0.2 |
| press.closing_down_median_s | 0.11 | 0.08 | 0.07 | 0.05 | 0.05 | non-monotone | -0.06 | 0.05 | -1.4 | no | -0.5 / -0.3 / **-2.8** / +0.1 |
| press.closing_down_unpressed_pct | 51.66 | 47.28 | 43.55 | 47.37 | 47.17 | non-monotone | -4.49 | 2.76 | -2.0 | no | **-2.2** / -1.4 / +1.5 / -0.1 |
| press.pressure_share_pct | 33.87 | 35.98 | 33.93 | 31.09 | 33.84 | non-monotone | -0.03 | 3.45 | -0.0 | no | +0.8 / -0.7 / -0.8 / +1.0 |
| pass.attempts_per_10min | 163.5 | 184.2 | 199.5 | 217.6 | 218.3 | increasing | +54.80 | 10.58 | +6.3 | **yes** | **+2.1** / +1.7 / **+2.7** / +0.1 |
| pass.through_share_pct | 17.96 | 35.81 | 40.42 | 36.95 | 36.93 | non-monotone | +18.97 | 2.12 | +10.9 | **yes** | **+7.7** / **+2.4** / **-2.4** / -0.0 |
| pass.lofted_share_pct | 2.73 | 2.04 | 2.71 | 2.83 | 3.72 | non-monotone | +1.00 | 0.87 | +1.4 | no | -0.8 / +0.9 / +0.2 / **+4.5** |
| pass.switch_share_pct | 0.52 | 1.08 | 1.20 | 1.01 | 1.51 | non-monotone | +0.99 | 0.66 | +1.8 | no | +1.3 / +0.5 / -0.4 / +0.7 |
| pass.forward_share_pct | 44.83 | 50.69 | 52.08 | 51.21 | 50.69 | non-monotone | +5.86 | 3.61 | +2.0 | no | +1.7 / +0.7 / -0.3 / -0.2 |
| pass.mean_length_m | 11.98 | 12.08 | 12.07 | 12.20 | 12.35 | non-monotone | +0.37 | 0.31 | +1.5 | no | +0.5 / -0.0 / +0.4 / +0.5 |
| pass.completion_pct | 85.62 | 86.50 | 88.52 | 87.62 | 86.83 | non-monotone | +1.21 | 1.46 | +1.0 | no | +1.0 / +1.6 / -0.7 / -0.6 |
| shot.per_10min | 10.50 | 11.32 | 12.50 | 9.83 | 7.66 | non-monotone | -2.83 | 2.38 | -1.5 | no | +0.4 / +0.9 / -1.4 / -1.4 |
| shot.sot_pct | 43.92 | 52.66 | 52.31 | 63.13 | 48.80 | non-monotone | +4.87 | 11.62 | +0.5 | no | +0.7 / -0.0 / +1.3 / -1.8 |
| shot.xg_per_shot | 0.20 | 0.30 | 0.25 | 0.23 | 0.23 | non-monotone | +0.03 | 0.04 | +1.0 | no | **+2.4** / **-2.0** / -0.5 / -0.1 |
| shot.goals_per_shot | 0.17 | 0.28 | 0.30 | 0.29 | 0.18 | non-monotone | +0.01 | 0.09 | +0.1 | no | +1.6 / +0.2 / -0.1 / -1.3 |
| punish.high_turnovers_won_per_10min | 7.00 | 8.99 | 10.33 | 11.83 | 13.83 | increasing | +6.83 | 1.76 | +4.8 | **yes** | **+2.6** / +0.7 / +0.7 / +1.5 |
| punish.shot_pct_of_high_turnovers | 42.92 | 29.27 | 36.97 | 23.68 | 10.02 | non-monotone | -32.89 | 10.70 | -3.8 | **yes** | -1.2 / +1.2 / **-2.1** / **-4.0** |
| trans.counterpress_pct | 33.34 | 36.86 | 47.92 | 53.66 | 58.56 | increasing | +25.23 | 3.43 | +9.0 | **yes** | +1.4 / **+2.9** / +1.6 / **+5.5** |
| ref.fouls_per_10min | 0.33 | 0.83 | 0.67 | 0.83 | 1.67 | non-monotone | +1.33 | 0.76 | +2.1 | **yes** | +1.1 / -0.3 / +0.3 / +1.1 |
| contact.episodes_per_10min | 99.99 | 85.60 | 97.65 | 128.6 | 148.0 | non-monotone | +47.98 | 16.46 | +3.6 | **yes** | -1.9 / +1.2 / +1.9 / +1.1 |
| match.goals | 1.50 | 3.33 | 3.83 | 2.67 | 1.33 | non-monotone | -0.17 | 1.06 | -0.2 | no | +2.0 / +0.4 / -1.2 / **-2.8** |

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
| 5v5_amateur_vs_amateur_10min_3x1 | 11.33 / 9.67 | 25.35 **low** / 62.50 **high** | 0 **low** / 0.67 | 0 **low** / 0.33 | 0 / 0 | 85.04 / 86.20 |
| 5v5_semi_pro_vs_semi_pro_10min_3x1 | 9 / 13.67 **high** | 49.57 / 55.74 **high** | 0.67 / 1 | 0 **low** / 0 **low** | 0 / 0 | 84.99 / 88.00 |
| 5v5_professional_vs_professional_10min_3x1 | 11.33 / 13.67 **high** | 55.56 **high** / 49.07 | 0.67 / 0.67 | 0.33 / 0 **low** | 0 / 0 | 88.55 / 88.48 |
| 5v5_world_class_vs_world_class_10min_3x1 | 9.33 / 10.33 | 70.51 **high** / 55.74 **high** | 0.33 / 1.33 | 0 **low** / 0 **low** | 0 / 0 | 88.31 / 86.93 |
| 5v5_legendary_vs_legendary_10min_3x1 | 8.67 / 6.67 **low** | 35.45 **low** / 62.14 **high** | 1.33 / 2 | 0.33 / 0 **low** | 0 / 0 | 86.61 / 87.05 |
| 11v11_amateur_vs_amateur_10min_3x1 | 6 / 6 | 21.75 **low** / 43.17 **low** | 1.67 / 1.33 | 0.33 / 0 **low** | 0 / 0 | 77.46 **low** / 75.37 **low** |
| 11v11_semi_pro_vs_semi_pro_10min_3x1 | 6 / 6.33 | 55.56 **high** / 43.65 **low** | 1 / 1.33 | 0.33 / 0.67 **high** | 0 / 0 | 76.22 **low** / 77.87 **low** |
| 11v11_professional_vs_professional_10min_3x1 | 5.67 / 5 | 66.67 **high** / 33.33 **low** | 2.67 **high** / 1.33 | 0.67 **high** / 0 **low** | 0 / 0 | 74.02 **low** / 75.17 **low** |
| 11v11_world_class_vs_world_class_10min_3x1 | 4 / 3.33 **low** | 44.44 **low** / 55.56 **high** | 1.33 / 2.67 **high** | 0.33 / 0.33 | 0 / 0 | 78.00 / 75.58 **low** |
| 11v11_legendary_vs_legendary_10min_3x1 | 1.33 **low** / 3.33 **low** | 50 / 77.78 **high** | 2 / 0.67 | 0 **low** / 0 **low** | 0 / 0 | 75.69 **low** / 74.11 **low** |

## 5v5 amateur vs amateur (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `55c4b0d6b57f3c0e` | |
| 2 | `218a6e6aff3d12c6` | |
| 3 | `b40de725b3566973` | |

Match meta (mean over seeds): goals_total = 3, open_play_minutes = 10.00, open_play_pct_of_ticks = 95.56, shots_total = 21, ticks_simulated = 37678.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0.67 | **0.33** |
| goals | 1.33 | 1.67 | **1.50** |
| offsides | 1.33 | 0 | **0.67** |
| passes_completed_pct | 87.05 | 88.41 | **87.73** |
| possession_pct | 51.52 | 48.48 | **50** |
| shots | 11.33 | 9.67 | **10.50** |
| shots_on_target | 3 | 4.67 | **3.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 11.33 | 9.67 | **10.50** |
| goals_per_shot | 0.12 | 0.22 | **0.17** |
| mean_distance_m | 11.83 | 12.16 | **12.00** |
| outside_box_pct | 51.35 | 66.39 | **58.87** |
| penalties | 0 | 0 | **0** |
| per_10min | 11.33 | 9.67 | **10.50** |
| sot_pct | 25.35 | 62.50 | **43.92** |
| xg | 2.23 | 1.82 | **2.02** |
| xg_per_10min | 2.23 | 1.82 | **2.02** |
| xg_per_shot | 0.20 | 0.21 | **0.20** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 162.0 | 165.0 | **163.5** |
| clearances_per_10min | 2.33 | 1.67 | **2.00** |
| completion.ground_pct | 85.95 | 86.81 | **86.38** |
| completion.lofted_pct | 63.89 | 25 | **44.44** |
| completion.switch_pct | 50 | 25 | **37.50** |
| completion.through_pct | 84.75 | 88.59 | **86.67** |
| completion_pct | 85.04 | 86.20 | **85.62** |
| forward_share_pct | 46.25 | 43.41 | **44.83** |
| ground_share_pct | 78.61 | 80.02 | **79.31** |
| intercepted_pct | 11.86 | 12.05 | **11.96** |
| lofted_share_pct | 3.50 | 1.95 | **2.73** |
| mean_length_m | 12.42 | 11.54 | **11.98** |
| restart_passes_per_10min | 12.00 | 8.33 | **10.17** |
| switch_share_pct | 0.43 | 0.61 | **0.52** |
| through_share_pct | 17.89 | 18.03 | **17.96** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 16.33 | 17.67 | **17.00** |
| interceptions_per_10min | 19.67 | 19.00 | **19.33** |
| tackle_attempts_per_10min | 4.67 | 7.33 | **6.00** |
| tackle_success_pct | 88.89 | 87.83 | **88.36** |
| tackles_won_per_10min | 4.00 | 6.33 | **5.17** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.35 | 0.36 | **0.36** |
| closing_down_median_s | 0.11 | 0.10 | **0.11** |
| closing_down_unpressed_pct | 56.36 | 46.96 | **51.66** |
| pressure_share_pct | 33.00 | 34.73 | **33.87** |
| receptions_per_10min | 177.7 | 176.7 | **177.2** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 12.50 | 12.22 | **12.36** |
| goals_within_10s_per_10min | 0.67 | 1.00 | **0.83** |
| high_turnovers_won_per_10min | 6.00 | 8.00 | **7.00** |
| shot_pct_of_high_turnovers | 43.06 | 42.78 | **42.92** |
| shots_within_10s_per_10min | 2.67 | 3.67 | **3.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0 | **0.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0 | 0.67 | **0.33** |
| fouls.challenge_per_10min | 0 | 0.67 | **0.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0 | 0.67 | **0.33** |
| fouls_per_yellow | NaN | 2 | **2** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0.33 | **0.17** |
| yellow_cards_per_10min | 0 | 0.33 | **0.17** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 10.67 | 7.33 | **9.00** |
| controlled_player_episodes_per_10min | 67.33 | 64.66 | **66.00** |
| episodes_per_10min | 99.99 | 99.99 | **99.99** |
| initiated_per_10min | 43.66 | 56.33 | **50.00** |
| off_ball_episodes_per_10min | 82.00 | 82.00 | **82.00** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 5.56 | 8.33 | **6.94** |
| catches | 0.33 | 0.33 | **0.33** |
| claims_non_save | 1 | 1.33 | **1.17** |
| dive.count | 4.33 | 3 | **3.67** |
| dive.down_max_ticks | 29 | 32.67 | **30.83** |
| dive.down_mean_ticks | 14.13 | 23.75 | **18.94** |
| dive.duration_max_ticks | 42.67 | 50 | **46.33** |
| dive.duration_mean_ticks | 26.20 | 36.56 | **31.38** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 12.22 | 16.67 | **14.44** |
| dive.live_ball_down.airborne_ticks_per_10min | 60.67 | 38.33 | **49.50** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 68.67 | 46.33 | **57.50** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 14.33 | 7.33 | **10.83** |
| dive.live_ball_down_ticks | 83 | 53.67 | **68.33** |
| dive.live_ball_down_ticks_per_10min | 83.00 | 53.67 | **68.33** |
| dive.per_10min | 4.33 | 3.00 | **3.67** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 53.58 | 68.56 | **61.07** |
| excursion_mean_s | 0.05 | 0.18 | **0.11** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 1.33 | 1.67 | **1.50** |
| goals_conceded | 1.67 | 1.33 | **1.50** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 0.33 | **0.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.34 | 0.91 | **0.62** |
| hands.hold_mean_s | 0.51 | 0.87 | **0.69** |
| hands.holds | 0.67 | 1.33 | **1** |
| line_dist_at_conceded_shot_mean_m | 2.26 | 1.90 | **2.08** |
| line_dist_max_m | 5.30 | 5.31 | **5.31** |
| line_dist_mean_m | 3.06 | 3.08 | **3.07** |
| parries | 3.33 | 1.67 | **2.50** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.01 | 0.05 | **0.03** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0.33 | **0.33** |
| rush_count | 0.33 | 1 | **0.67** |
| rush_per_10min | 0.33 | 1 | **0.67** |
| saves | 3.67 | 2.67 | **3.17** |
| tips_over | 0 | 0.67 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 10.03 | 9.38 | **9.70** |
| attacking.anchor_dist_m.forward | 12.08 | 12.09 | **12.08** |
| attacking.anchor_dist_m.goalkeeper | 1.11 | 1.14 | **1.12** |
| attacking.anchor_dist_m.midfielder | 16.32 | 16.59 | **16.45** |
| attacking.anchor_dist_shape_m.defender | 5.10 | 4.88 | **4.99** |
| attacking.anchor_dist_shape_m.forward | 8.95 | 9.00 | **8.98** |
| attacking.anchor_dist_shape_m.midfielder | 9.48 | 10.15 | **9.81** |
| attacking.bbox_area_m2 | 354.7 | 370.3 | **362.5** |
| attacking.bbox_depth_m | 21.12 | 20.65 | **20.88** |
| attacking.bbox_width_m | 17.00 | 18.04 | **17.52** |
| attacking.length_m | 21.12 | 20.65 | **20.88** |
| attacking.nearest_mate_mean_m | 11.04 | 11.40 | **11.22** |
| attacking.nearest_mate_p10_m | 4.18 | 4.81 | **4.49** |
| attacking.pct_of_open_play | 51.08 | 48.92 | **50** |
| attacking.stretch_m | 10.00 | 10.10 | **10.05** |
| attacking.width_m | 17.00 | 18.04 | **17.52** |
| defending.anchor_dist_m.defender | 8.20 | 8.53 | **8.37** |
| defending.anchor_dist_m.forward | 15.15 | 15.71 | **15.43** |
| defending.anchor_dist_m.goalkeeper | 1.36 | 1.36 | **1.36** |
| defending.anchor_dist_m.midfielder | 14.14 | 14.97 | **14.56** |
| defending.anchor_dist_shape_m.defender | 7.55 | 7.75 | **7.65** |
| defending.anchor_dist_shape_m.forward | 8.21 | 8.67 | **8.44** |
| defending.anchor_dist_shape_m.midfielder | 7.15 | 8.96 | **8.06** |
| defending.bbox_area_m2 | 294.1 | 299.6 | **296.8** |
| defending.bbox_depth_m | 16.72 | 16.31 | **16.52** |
| defending.bbox_width_m | 16.95 | 17.56 | **17.26** |
| defending.length_m | 16.72 | 16.31 | **16.52** |
| defending.line_x_std_m | 4.58 | 4.47 | **4.53** |
| defending.line_x_variance_m2 | 32.53 | 30.06 | **31.29** |
| defending.nearest_mate_mean_m | 10.34 | 10.42 | **10.38** |
| defending.nearest_mate_p10_m | 5.32 | 5.20 | **5.26** |
| defending.pct_of_open_play | 48.92 | 51.08 | **50** |
| defending.pct_outfield_behind_ball | 61.31 | 63.06 | **62.18** |
| defending.stretch_m | 8.68 | 8.68 | **8.68** |
| defending.swarm2_pct | 0.02 | 0.31 | **0.17** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.95 | 17.56 | **17.26** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 23.67 | 23.00 | **23.33** |
| counterpress_pct | 37.67 | 29 | **33.34** |
| forward_recovery_speed_mps_0_5s | 5.99 | 6.28 | **6.14** |
| forward_sprint_share_0_5s | 51.35 | 55.36 | **53.35** |
| forward_sprint_share_0_5s_7mps | 40.15 | 43.69 | **41.92** |
| forwards_staying_high_mean | 0.91 | 0.73 | **0.82** |
| in_shape_at_turnover_pct | 29.63 | 39.56 | **34.59** |
| mid_recovery_speed_mps_0_5s | 6.24 | 6.24 | **6.24** |
| mid_sprint_share_0_5s | 56.46 | 56.14 | **56.30** |
| mid_sprint_share_0_5s_7mps | 45.76 | 46.59 | **46.18** |
| outfield_stamina_end_permille | 986.8 | 988.3 | **987.6** |
| pct_outfield_behind_ball_at_3s | 56.39 | 57.40 | **56.89** |
| pct_outfield_behind_ball_at_6s | 67.03 | 72.66 | **69.84** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 14.48 | 11.56 | **13.02** |
| time_to_shape_s | 1.37 | 1.59 | **1.48** |
| time_to_shape_static_capped_pct | 4.65 | 2.22 | **3.43** |
| time_to_shape_static_excluded_pct | 43.23 | 35.17 | **39.20** |
| time_to_shape_static_s | 2.25 | 2.03 | **2.14** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.71 | 21.24 | **21.97** |
| cluster_pct | 1.79 | 0.52 | **1.15** |
| depth_m | 21.11 | 20.97 | **21.04** |
| forward_options_mean | 0.19 | 0.17 | **0.18** |
| nearest_option_dist_m | 12.89 | 13.10 | **12.99** |
| open_options_mean | 1.20 | 1.29 | **1.25** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 60.01 | 68.10 | **64.05** |
| passes_completed_tracked | 136.3 | 141.3 | **138.8** |
| release_pass_completed_pct | 75.93 | 78.31 | **77.12** |
| releases_per_10min | 9.67 | 14.00 | **11.83** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 4.33 | 1.67 | **3.00** |
| ticks_with_le1_option_pct | 58.88 | 54.10 | **56.49** |
| width_m | 16.85 | 18.32 | **17.59** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.82 | 11.89 | **11.85** |
| accel_gt10_pct | 44.10 | 43.93 | **44.02** |
| accel_mean_mps2 | 11.78 | 11.87 | **11.82** |
| class_time_pct.0 | 12.19 | 11.74 | **11.97** |
| class_time_pct.1 | 7.57 | 7.92 | **7.75** |
| class_time_pct.2 | 60.00 | 59.84 | **59.92** |
| class_time_pct.3 | 20.24 | 20.49 | **20.37** |
| dspeed_max_mps_per_tick | 6.79 | 6.69 | **6.74** |
| heading_change_p95_deg_per_tick_gt3mps | 4.52 | 4.56 | **4.54** |
| heading_change_pct.0_10 | 97.97 | 97.94 | **97.95** |
| heading_change_pct.10_45 | 2.02 | 2.05 | **2.04** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 10.93 | 10.84 | **10.88** |
| lateral_accel_mean_mps2 | 7.75 | 7.87 | **7.81** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 93.48 | 91.55 | **92.52** |
| side_flips_by_class.0_share_pct | 42.59 | 42.10 | **42.35** |
| side_flips_by_class.1_per_player_min | 26.50 | 23.11 | **24.81** |
| side_flips_by_class.1_share_pct | 7.51 | 7.22 | **7.36** |
| side_flips_by_class.2_per_player_min | 17.28 | 17.69 | **17.49** |
| side_flips_by_class.2_share_pct | 38.75 | 41.47 | **40.11** |
| side_flips_by_class.3_per_player_min | 14.78 | 11.58 | **13.18** |
| side_flips_by_class.3_share_pct | 11.15 | 9.22 | **10.19** |
| side_flips_cause.desired_per_player_min | 11.79 | 11.31 | **11.55** |
| side_flips_cause.filter_per_player_min | 12.27 | 11.82 | **12.04** |
| side_flips_cause.limiter_per_player_min | 1.33 | 1.19 | **1.26** |
| side_flips_cause.sampler_per_player_min | 1.38 | 1.24 | **1.31** |
| side_flips_per_player_min | 26.76 | 25.57 | **26.16** |
| side_flips_schmitt_per_player_min | 39.36 | 39.24 | **39.30** |
| side_flips_speed_ge3_per_player_min | 35.88 | 34.54 | **35.21** |
| side_flips_speed_lt3_per_player_min | 10.93 | 9.80 | **10.37** |
| speed_oscillation_pct | 5.04 | 4.94 | **4.99** |
| turn_rate_mean_deg_per_s | 105.4 | 106.5 | **106.0** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0 | 0 | **0** |
| any.depth_mean_m | 0 | 0 | **0** |
| any.events_per_min | 0 | 0 | **0** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0 | 0 | **0** |
| any.ticks_per_min | 0 | 0 | **0** |
| correction_vel_corrected_p50_mps | 0.35 | 0.34 | **0.34** |
| correction_vel_corrected_p99_mps | 11.57 | 10.44 | **11.01** |
| correction_vel_corrected_pct | 0.08 | 0.08 | **0.08** |
| correction_vel_max_mps | 11.76 | 12.21 | **11.98** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.05 | 0.05 | **0.05** |
| opponent.depth_max_m | 0 | 0 | **0** |
| opponent.depth_mean_m | 0 | 0 | **0** |
| opponent.events_per_min | 0 | 0 | **0** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0 | 0 | **0** |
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
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 0 | 0 | **0** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 29.45 | 28.45 | **28.95** |
| dual_chaser_pct_of_loose | 14.59 | 13.16 | **13.87** |
| dual_chaser_ticks_per_min | 293.0 | 264.4 | **278.7** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.07 | 0 | **0.04** |
| max_simultaneous_chasers | 3.67 | 3 | **3.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 3.33 | 3.67 | **3.50** |
| headers_clear | 0.33 | 1.33 | **0.83** |
| headers_pass | 1.33 | 2 | **1.67** |
| headers_shot | 1.67 | 0.33 | **1** |
| jumps_gk | 5.33 | 3.67 | **4.50** |
| jumps_outfield | 8.33 | 10.67 | **9.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.88 | 16.52 | 31-46 |
| width_m | 17.52 | 17.26 | 35-48 |
| stretch_m | 10.05 | 8.68 | 7-16 |
| nearest_mate_mean_m | 11.22 | 10.38 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.49 | 5.26 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 semi_pro vs semi_pro (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty semi_pro --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `371056d3b4afd974` | |
| 2 | `6f27c23147326c87` | |
| 3 | `274c99cf77186eda` | |

Match meta (mean over seeds): goals_total = 6.67, open_play_minutes = 10.01, open_play_pct_of_ticks = 93.04, shots_total = 22.67, ticks_simulated = 38734

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 1 | **0.83** |
| goals | 1 | 5.67 | **3.33** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 86.31 | 88.01 | **87.16** |
| possession_pct | 50.43 | 49.57 | **50** |
| shots | 9 | 13.67 | **11.33** |
| shots_on_target | 3.67 | 7.67 | **5.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 9 | 13.67 | **11.33** |
| goals_per_shot | 0.14 | 0.42 | **0.28** |
| mean_distance_m | 9.74 | 9.06 | **9.40** |
| outside_box_pct | 39.42 | 39.50 | **39.46** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 9.00 | 13.65 | **11.32** |
| sot_pct | 49.57 | 55.74 | **52.66** |
| xg | 2.41 | 4.16 | **3.29** |
| xg_per_10min | 2.41 | 4.16 | **3.28** |
| xg_per_shot | 0.28 | 0.31 | **0.30** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 185.2 | 183.2 | **184.2** |
| clearances_per_10min | 1.66 | 3.33 | **2.50** |
| completion.ground_pct | 88.30 | 91.49 | **89.90** |
| completion.lofted_pct | 33.33 | 61.11 | **47.22** |
| completion.switch_pct | 55.56 | 72.22 | **63.89** |
| completion.through_pct | 81.36 | 84.24 | **82.80** |
| completion_pct | 84.99 | 88.00 | **86.50** |
| forward_share_pct | 50.33 | 51.05 | **50.69** |
| ground_share_pct | 64.79 | 59.52 | **62.16** |
| intercepted_pct | 13.00 | 10.23 | **11.62** |
| lofted_share_pct | 1.60 | 2.47 | **2.04** |
| mean_length_m | 12.06 | 12.09 | **12.08** |
| restart_passes_per_10min | 14.32 | 5.33 | **9.83** |
| switch_share_pct | 1.07 | 1.09 | **1.08** |
| through_share_pct | 33.61 | 38.00 | **35.81** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 19.99 | 24.98 | **22.48** |
| interceptions_per_10min | 18.32 | 23.98 | **21.15** |
| tackle_attempts_per_10min | 19.65 | 24.65 | **22.15** |
| tackle_success_pct | 53.62 | 55.80 | **54.71** |
| tackles_won_per_10min | 10.66 | 13.66 | **12.16** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.33 | 0.32 | **0.32** |
| closing_down_median_s | 0.07 | 0.09 | **0.08** |
| closing_down_unpressed_pct | 47.78 | 46.78 | **47.28** |
| pressure_share_pct | 35.37 | 36.60 | **35.98** |
| receptions_per_10min | 205.5 | 200.5 | **203.0** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 9.44 | 16.19 | **12.82** |
| goals_within_10s_per_10min | 0.67 | 1.66 | **1.17** |
| high_turnovers_won_per_10min | 8.33 | 9.66 | **8.99** |
| shot_pct_of_high_turnovers | 19.17 | 39.37 | **29.27** |
| shots_within_10s_per_10min | 1.67 | 4.00 | **2.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0.33 | **0.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 1 | **0.83** |
| fouls.challenge_per_10min | 0.67 | 1.00 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 1.00 | **0.83** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.33 | 0 | **0.17** |
| penalties_conceded | 0 | 0.33 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 14.32 | 14.99 | **14.66** |
| controlled_player_episodes_per_10min | 56.96 | 59.29 | **58.12** |
| episodes_per_10min | 85.60 | 85.60 | **85.60** |
| initiated_per_10min | 45.30 | 40.30 | **42.80** |
| off_ball_episodes_per_10min | 56.29 | 56.29 | **56.29** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 58.33 | 20 | **39.17** |
| catches | 2 | 1 | **1.50** |
| claims_non_save | 1.33 | 1 | **1.17** |
| dive.count | 4.67 | 4 | **4.33** |
| dive.down_max_ticks | 43 | 23.67 | **33.33** |
| dive.down_mean_ticks | 22.39 | 14.72 | **18.56** |
| dive.duration_max_ticks | 62.33 | 43 | **52.67** |
| dive.duration_mean_ticks | 36.08 | 25.92 | **31.00** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 11.11 | 0 | **5.56** |
| dive.live_ball_down.airborne_ticks_per_10min | 68.94 | 55.62 | **62.28** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 70.60 | 68.61 | **69.61** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 5.99 | 7.66 | **6.82** |
| dive.live_ball_down_ticks | 76.67 | 76.33 | **76.50** |
| dive.live_ball_down_ticks_per_10min | 76.60 | 76.27 | **76.43** |
| dive.per_10min | 4.66 | 4.00 | **4.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 68.67 | 48.78 | **58.72** |
| excursion_mean_s | 0.13 | 0.12 | **0.12** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 3.33 | 2 | **2.67** |
| goals_conceded | 5.67 | 1 | **3.33** |
| goals_conceded_gk_gt3m_off_line | 2.33 | 0 | **1.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.89 | 0.51 | **1.20** |
| hands.hold_mean_s | 1.74 | 1.47 | **1.60** |
| hands.holds | 2.33 | 1 | **1.67** |
| line_dist_at_conceded_shot_mean_m | 2.16 | 0.71 | **1.43** |
| line_dist_max_m | 5.88 | 5.62 | **5.75** |
| line_dist_mean_m | 3.08 | 3.10 | **3.09** |
| parries | 1.67 | 2.33 | **2** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.06 | 0.02 | **0.04** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 1 | 0.33 | **0.67** |
| rush_per_10min | 1.00 | 0.33 | **0.67** |
| saves | 3.67 | 4 | **3.83** |
| tips_over | 0 | 0.67 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.37 | 9.24 | **9.31** |
| attacking.anchor_dist_m.forward | 11.35 | 12.66 | **12.01** |
| attacking.anchor_dist_m.goalkeeper | 1.12 | 1.10 | **1.11** |
| attacking.anchor_dist_m.midfielder | 16.01 | 16.65 | **16.33** |
| attacking.anchor_dist_shape_m.defender | 4.84 | 4.97 | **4.90** |
| attacking.anchor_dist_shape_m.forward | 8.56 | 9.33 | **8.94** |
| attacking.anchor_dist_shape_m.midfielder | 9.61 | 10.44 | **10.03** |
| attacking.bbox_area_m2 | 360.7 | 353.3 | **357.0** |
| attacking.bbox_depth_m | 21.13 | 20.50 | **20.82** |
| attacking.bbox_width_m | 17.07 | 17.17 | **17.12** |
| attacking.length_m | 21.13 | 20.50 | **20.82** |
| attacking.nearest_mate_mean_m | 11.26 | 11.05 | **11.15** |
| attacking.nearest_mate_p10_m | 4.42 | 4.53 | **4.47** |
| attacking.pct_of_open_play | 50.23 | 49.77 | **50** |
| attacking.stretch_m | 10.03 | 9.88 | **9.95** |
| attacking.width_m | 17.07 | 17.17 | **17.12** |
| defending.anchor_dist_m.defender | 8.30 | 7.98 | **8.14** |
| defending.anchor_dist_m.forward | 14.87 | 16.54 | **15.71** |
| defending.anchor_dist_m.goalkeeper | 1.32 | 1.32 | **1.32** |
| defending.anchor_dist_m.midfielder | 14.57 | 14.76 | **14.66** |
| defending.anchor_dist_shape_m.defender | 7.40 | 7.84 | **7.62** |
| defending.anchor_dist_shape_m.forward | 8.33 | 9.09 | **8.71** |
| defending.anchor_dist_shape_m.midfielder | 8.14 | 8.78 | **8.46** |
| defending.bbox_area_m2 | 274.1 | 259.7 | **266.9** |
| defending.bbox_depth_m | 16.46 | 15.52 | **15.99** |
| defending.bbox_width_m | 16.15 | 16.44 | **16.30** |
| defending.length_m | 16.46 | 15.52 | **15.99** |
| defending.line_x_std_m | 4.68 | 4.41 | **4.54** |
| defending.line_x_variance_m2 | 32.38 | 29.23 | **30.80** |
| defending.nearest_mate_mean_m | 9.90 | 9.75 | **9.83** |
| defending.nearest_mate_p10_m | 4.76 | 4.88 | **4.82** |
| defending.pct_of_open_play | 49.77 | 50.23 | **50** |
| defending.pct_outfield_behind_ball | 60.00 | 65.13 | **62.56** |
| defending.stretch_m | 8.44 | 8.25 | **8.35** |
| defending.swarm2_pct | 0 | 0.17 | **0.09** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.15 | 16.44 | **16.30** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 35.97 | 29.98 | **32.97** |
| counterpress_pct | 32.70 | 41.03 | **36.86** |
| forward_recovery_speed_mps_0_5s | 6.01 | 5.94 | **5.98** |
| forward_sprint_share_0_5s | 52.28 | 48.83 | **50.55** |
| forward_sprint_share_0_5s_7mps | 40.04 | 37.99 | **39.01** |
| forwards_staying_high_mean | 0.86 | 0.83 | **0.85** |
| in_shape_at_turnover_pct | 37.37 | 38.52 | **37.94** |
| mid_recovery_speed_mps_0_5s | 6.17 | 6.04 | **6.10** |
| mid_sprint_share_0_5s | 53.98 | 52.13 | **53.05** |
| mid_sprint_share_0_5s_7mps | 43.30 | 41.61 | **42.46** |
| outfield_stamina_end_permille | 978.2 | 984.8 | **981.5** |
| pct_outfield_behind_ball_at_3s | 66.87 | 66.65 | **66.76** |
| pct_outfield_behind_ball_at_6s | 61.96 | 61.39 | **61.67** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 15.49 | 10.02 | **12.76** |
| time_to_shape_s | 1.14 | 1.07 | **1.11** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 27.50 | 25.48 | **26.49** |
| time_to_shape_static_s | 1.16 | 1.08 | **1.12** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 24.68 | 24.61 | **24.65** |
| cluster_pct | 2.18 | 1.42 | **1.80** |
| depth_m | 21.19 | 20.51 | **20.85** |
| forward_options_mean | 0.21 | 0.19 | **0.20** |
| nearest_option_dist_m | 12.97 | 12.60 | **12.78** |
| open_options_mean | 1.25 | 1.21 | **1.23** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 60.91 | 66.72 | **63.82** |
| passes_completed_tracked | 155.3 | 159.7 | **157.5** |
| release_pass_completed_pct | 61.43 | 64.75 | **63.09** |
| releases_per_10min | 21.65 | 21.99 | **21.82** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 5.33 | 6.00 | **5.66** |
| ticks_with_le1_option_pct | 55.46 | 58.02 | **56.74** |
| width_m | 17.06 | 17.47 | **17.27** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.07 | 12.19 | **12.13** |
| accel_gt10_pct | 45.11 | 45.52 | **45.31** |
| accel_mean_mps2 | 12.00 | 12.13 | **12.06** |
| class_time_pct.0 | 12.12 | 11.85 | **11.99** |
| class_time_pct.1 | 7.90 | 7.97 | **7.93** |
| class_time_pct.2 | 60.25 | 61.14 | **60.69** |
| class_time_pct.3 | 19.73 | 19.05 | **19.39** |
| dspeed_max_mps_per_tick | 6.51 | 7.56 | **7.04** |
| heading_change_p95_deg_per_tick_gt3mps | 4.55 | 4.55 | **4.55** |
| heading_change_pct.0_10 | 98.07 | 98.02 | **98.04** |
| heading_change_pct.10_45 | 1.93 | 1.97 | **1.95** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 12.92 | 12.38 | **12.65** |
| lateral_accel_mean_mps2 | 8.14 | 8.20 | **8.17** |
| reversals_per_player_min | 0 | 0.02 | **0.01** |
| side_flips_by_class.0_per_player_min | 100.3 | 106.9 | **103.6** |
| side_flips_by_class.0_share_pct | 40.45 | 43.20 | **41.83** |
| side_flips_by_class.1_per_player_min | 26.20 | 23.34 | **24.77** |
| side_flips_by_class.1_share_pct | 6.89 | 6.37 | **6.63** |
| side_flips_by_class.2_per_player_min | 21.27 | 19.30 | **20.28** |
| side_flips_by_class.2_share_pct | 42.64 | 40.26 | **41.45** |
| side_flips_by_class.3_per_player_min | 15.25 | 15.55 | **15.40** |
| side_flips_by_class.3_share_pct | 10.01 | 10.17 | **10.09** |
| side_flips_cause.desired_per_player_min | 14.05 | 13.54 | **13.79** |
| side_flips_cause.filter_per_player_min | 13.22 | 13.24 | **13.23** |
| side_flips_cause.limiter_per_player_min | 1.09 | 0.91 | **1.00** |
| side_flips_cause.sampler_per_player_min | 1.69 | 1.61 | **1.65** |
| side_flips_per_player_min | 30.05 | 29.30 | **29.68** |
| side_flips_schmitt_per_player_min | 43.15 | 42.23 | **42.69** |
| side_flips_speed_ge3_per_player_min | 40.11 | 38.91 | **39.51** |
| side_flips_speed_lt3_per_player_min | 11.19 | 11.04 | **11.12** |
| speed_oscillation_pct | 5.05 | 5.05 | **5.05** |
| turn_rate_mean_deg_per_s | 107.1 | 107.6 | **107.3** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.08 | 0.08 | **0.08** |
| any.depth_mean_m | 0.08 | 0.08 | **0.08** |
| any.events_per_min | 0.07 | 0.07 | **0.07** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.03 | 0.03 | **0.03** |
| any.ticks_per_min | 0.17 | 0.17 | **0.17** |
| correction_vel_corrected_p50_mps | 0.36 | 0.42 | **0.39** |
| correction_vel_corrected_p99_mps | 12.31 | 12.60 | **12.45** |
| correction_vel_corrected_pct | 0.06 | 0.07 | **0.07** |
| correction_vel_max_mps | 13.39 | 13.13 | **13.26** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.04 | 0.04 | **0.04** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.03 | 0.03 | **0.03** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.13 | 0.13 | **0.13** |
| teammate.depth_max_m | 0 | 0.07 | **0.04** |
| teammate.depth_mean_m | 0 | 0.07 | **0.04** |
| teammate.events_per_min | 0 | 0.03 | **0.02** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.03 | **0.02** |
| teammate.ticks_per_min | 0 | 0.03 | **0.02** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 4 | 4 | **4** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.67 | 7.67 | **7.67** |
| depth.mean_cm | 11.33 | 11.33 | **11.33** |
| depth.onset_closing_speed_mean_mps | 6.05 | 6.05 | **6.05** |
| depth.onset_closing_speed_shallow_mean_mps | 6.05 | 6.05 | **6.05** |
| depth.restart_onset_episodes_per_10min | 0.33 | 0.33 | **0.33** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 29.35 | 29.14 | **29.25** |
| dual_chaser_pct_of_loose | 18.12 | 16.32 | **17.22** |
| dual_chaser_ticks_per_min | 324.7 | 292.6 | **308.7** |
| engagers3_pct_of_carrier_ticks | 0 | 0.05 | **0.02** |
| engagers3_ticks_per_min | 0 | 0.43 | **0.22** |
| mark_steal_per_defender_min | 0.07 | 0.10 | **0.08** |
| max_simultaneous_chasers | 3.33 | 4 | **3.67** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 3.33 | 1.67 | **2.50** |
| headers_clear | 1 | 0.33 | **0.67** |
| headers_pass | 1.33 | 0 | **0.67** |
| headers_shot | 1 | 1.33 | **1.17** |
| jumps_gk | 6.33 | 4.67 | **5.50** |
| jumps_outfield | 7.33 | 6.33 | **6.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.82 | 15.99 | 31-46 |
| width_m | 17.12 | 16.30 | 35-48 |
| stretch_m | 9.95 | 8.35 | 7-16 |
| nearest_mate_mean_m | 11.15 | 9.83 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.47 | 4.82 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `d7da9aae7643b81a` | |
| 2 | `5ce3f8b3270c5f80` | |
| 3 | `b8f9dac6256a284a` | |

Match meta (mean over seeds): goals_total = 7.67, open_play_minutes = 10.00, open_play_pct_of_ticks = 92.16, shots_total = 25, ticks_simulated = 39087.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 0.67 | **0.67** |
| goals | 3 | 4.67 | **3.83** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 88.88 | 88.42 | **88.65** |
| possession_pct | 48.05 | 51.95 | **50** |
| shots | 11.33 | 13.67 | **12.50** |
| shots_on_target | 6.33 | 6.67 | **6.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 11.33 | 13.67 | **12.50** |
| goals_per_shot | 0.27 | 0.33 | **0.30** |
| mean_distance_m | 9.82 | 9.58 | **9.70** |
| outside_box_pct | 32.22 | 35.37 | **33.80** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 11.33 | 13.67 | **12.50** |
| sot_pct | 55.56 | 49.07 | **52.31** |
| xg | 2.83 | 3.39 | **3.11** |
| xg_per_10min | 2.83 | 3.39 | **3.11** |
| xg_per_shot | 0.25 | 0.25 | **0.25** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 199.3 | 199.6 | **199.5** |
| clearances_per_10min | 2.33 | 2.33 | **2.33** |
| completion.ground_pct | 94.27 | 90.84 | **92.56** |
| completion.lofted_pct | 51.39 | 66.67 | **59.03** |
| completion.switch_pct | 25 | 77.78 | **51.39** |
| completion.through_pct | 84.57 | 85.87 | **85.22** |
| completion_pct | 88.55 | 88.48 | **88.52** |
| forward_share_pct | 54.63 | 49.52 | **52.08** |
| ground_share_pct | 53.82 | 59.91 | **56.87** |
| intercepted_pct | 10.62 | 10.86 | **10.74** |
| lofted_share_pct | 3.11 | 2.32 | **2.71** |
| mean_length_m | 12.07 | 12.07 | **12.07** |
| restart_passes_per_10min | 11.33 | 10.33 | **10.83** |
| switch_share_pct | 1.06 | 1.34 | **1.20** |
| through_share_pct | 43.07 | 37.77 | **40.42** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 21.33 | 20.00 | **20.66** |
| interceptions_per_10min | 21.66 | 20.66 | **21.16** |
| tackle_attempts_per_10min | 30.99 | 29.99 | **30.49** |
| tackle_success_pct | 55.56 | 67.65 | **61.60** |
| tackles_won_per_10min | 17.00 | 20.33 | **18.66** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.25 | 0.34 | **0.29** |
| closing_down_median_s | 0.03 | 0.11 | **0.07** |
| closing_down_unpressed_pct | 44.29 | 42.82 | **43.55** |
| pressure_share_pct | 35.96 | 31.90 | **33.93** |
| receptions_per_10min | 227.0 | 225.6 | **226.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 5.56 | 13.25 | **9.40** |
| goals_within_10s_per_10min | 0.33 | 2.00 | **1.17** |
| high_turnovers_won_per_10min | 6.00 | 14.66 | **10.33** |
| shot_pct_of_high_turnovers | 48.15 | 25.78 | **36.97** |
| shots_within_10s_per_10min | 3.00 | 4.67 | **3.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.67 | **0.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 0.67 | **0.67** |
| fouls.challenge_per_10min | 0.67 | 0.67 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 0.67 | **0.67** |
| fouls_per_yellow | 2 | NaN | **2** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.33 | 0 | **0.17** |
| penalties_conceded | 0 | 0.33 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.33 | 0 | **0.17** |
| yellow_cards_per_10min | 0.33 | 0 | **0.17** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 17.33 | 20.00 | **18.66** |
| controlled_player_episodes_per_10min | 69.66 | 69.99 | **69.82** |
| episodes_per_10min | 97.65 | 97.65 | **97.65** |
| initiated_per_10min | 51.99 | 45.66 | **48.83** |
| off_ball_episodes_per_10min | 60.33 | 60.33 | **60.33** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 20.83 | 40.32 | **30.58** |
| catches | 1.33 | 1.67 | **1.50** |
| claims_non_save | 0 | 0.33 | **0.17** |
| dive.count | 6.67 | 6 | **6.33** |
| dive.down_max_ticks | 30.67 | 41 | **35.83** |
| dive.down_mean_ticks | 13.87 | 19.43 | **16.65** |
| dive.duration_max_ticks | 49.67 | 60.33 | **55** |
| dive.duration_mean_ticks | 27.70 | 29.86 | **28.78** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 6.06 | 13.10 | **9.58** |
| dive.live_ball_down.airborne_ticks_per_10min | 91.66 | 82.98 | **87.32** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 113.0 | 95.97 | **104.5** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 20.67 | 20.99 | **20.83** |
| dive.live_ball_down_ticks | 133.7 | 117 | **125.3** |
| dive.live_ball_down_ticks_per_10min | 133.7 | 117.0 | **125.3** |
| dive.per_10min | 6.67 | 6.00 | **6.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 47.41 | 57.57 | **52.49** |
| excursion_mean_s | 0.12 | 0.24 | **0.18** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 1.33 | 2 | **1.67** |
| goals_conceded | 4.67 | 3 | **3.83** |
| goals_conceded_gk_gt3m_off_line | 1.67 | 2 | **1.83** |
| goals_conceded_no_shot_found | 0.33 | 0 | **0.17** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.25 | 2.19 | **1.72** |
| hands.hold_mean_s | 1.71 | 1.89 | **1.80** |
| hands.holds | 1.33 | 2 | **1.67** |
| line_dist_at_conceded_shot_mean_m | 2.24 | 3.14 | **2.69** |
| line_dist_max_m | 5.38 | 5.69 | **5.53** |
| line_dist_mean_m | 3.08 | 3.13 | **3.10** |
| parries | 2 | 2.67 | **2.33** |
| parry_central_rest_pct | 0 | 6.67 | **3.33** |
| pct_outside_6yd | 0.04 | 0.04 | **0.04** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 0.67 | 0.33 | **0.50** |
| rush_per_10min | 0.67 | 0.33 | **0.50** |
| saves | 5 | 5 | **5** |
| tips_over | 1.67 | 0.67 | **1.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.07 | 9.01 | **8.54** |
| attacking.anchor_dist_m.forward | 13.32 | 11.27 | **12.30** |
| attacking.anchor_dist_m.goalkeeper | 1.10 | 1.08 | **1.09** |
| attacking.anchor_dist_m.midfielder | 15.47 | 15.61 | **15.54** |
| attacking.anchor_dist_shape_m.defender | 5.08 | 4.69 | **4.89** |
| attacking.anchor_dist_shape_m.forward | 9.62 | 9.13 | **9.38** |
| attacking.anchor_dist_shape_m.midfielder | 10.22 | 9.67 | **9.94** |
| attacking.bbox_area_m2 | 330.8 | 352.2 | **341.5** |
| attacking.bbox_depth_m | 19.63 | 20.47 | **20.05** |
| attacking.bbox_width_m | 16.49 | 17.20 | **16.84** |
| attacking.length_m | 19.63 | 20.47 | **20.05** |
| attacking.nearest_mate_mean_m | 10.65 | 11.08 | **10.87** |
| attacking.nearest_mate_p10_m | 4.30 | 4.17 | **4.23** |
| attacking.pct_of_open_play | 48.50 | 51.50 | **50** |
| attacking.stretch_m | 9.46 | 9.93 | **9.69** |
| attacking.width_m | 16.49 | 17.20 | **16.84** |
| defending.anchor_dist_m.defender | 7.42 | 8.27 | **7.84** |
| defending.anchor_dist_m.forward | 15.85 | 14.00 | **14.93** |
| defending.anchor_dist_m.goalkeeper | 1.32 | 1.28 | **1.30** |
| defending.anchor_dist_m.midfielder | 14.67 | 14.45 | **14.56** |
| defending.anchor_dist_shape_m.defender | 7.26 | 7.28 | **7.27** |
| defending.anchor_dist_shape_m.forward | 9.11 | 9.16 | **9.13** |
| defending.anchor_dist_shape_m.midfielder | 9.06 | 8.92 | **8.99** |
| defending.bbox_area_m2 | 249.3 | 263.9 | **256.6** |
| defending.bbox_depth_m | 15.56 | 16.43 | **16.00** |
| defending.bbox_width_m | 15.60 | 15.88 | **15.74** |
| defending.length_m | 15.56 | 16.43 | **16.00** |
| defending.line_x_std_m | 4.52 | 5.01 | **4.76** |
| defending.line_x_variance_m2 | 29.03 | 36.22 | **32.62** |
| defending.nearest_mate_mean_m | 9.46 | 9.78 | **9.62** |
| defending.nearest_mate_p10_m | 4.59 | 4.79 | **4.69** |
| defending.pct_of_open_play | 51.50 | 48.50 | **50** |
| defending.pct_outfield_behind_ball | 60.20 | 64.08 | **62.14** |
| defending.stretch_m | 8.08 | 8.36 | **8.22** |
| defending.swarm2_pct | 0.09 | 0.25 | **0.17** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.60 | 15.88 | **15.74** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 39.66 | 37.99 | **38.83** |
| counterpress_pct | 44.49 | 51.35 | **47.92** |
| forward_recovery_speed_mps_0_5s | 5.95 | 5.81 | **5.88** |
| forward_sprint_share_0_5s | 50.80 | 47.58 | **49.19** |
| forward_sprint_share_0_5s_7mps | 39.23 | 35.70 | **37.47** |
| forwards_staying_high_mean | 0.87 | 0.94 | **0.90** |
| in_shape_at_turnover_pct | 40.07 | 32.41 | **36.24** |
| mid_recovery_speed_mps_0_5s | 6.16 | 6.21 | **6.18** |
| mid_sprint_share_0_5s | 55.22 | 55.41 | **55.32** |
| mid_sprint_share_0_5s_7mps | 43.78 | 44.13 | **43.95** |
| outfield_stamina_end_permille | 962.5 | 987.9 | **975.2** |
| pct_outfield_behind_ball_at_3s | 55.35 | 63.96 | **59.66** |
| pct_outfield_behind_ball_at_6s | 53.65 | 56.76 | **55.20** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 17.37 | 15.54 | **16.45** |
| time_to_shape_s | 1.09 | 1.26 | **1.18** |
| time_to_shape_static_capped_pct | 0 | 1.28 | **0.64** |
| time_to_shape_static_excluded_pct | 32.45 | 34.92 | **33.68** |
| time_to_shape_static_s | 0.87 | 1.01 | **0.94** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 23.49 | 25.23 | **24.36** |
| cluster_pct | 2.89 | 2.17 | **2.53** |
| depth_m | 19.62 | 20.04 | **19.83** |
| forward_options_mean | 0.20 | 0.17 | **0.18** |
| nearest_option_dist_m | 12.73 | 13.09 | **12.91** |
| open_options_mean | 1.26 | 1.17 | **1.22** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 54.90 | 62.48 | **58.69** |
| passes_completed_tracked | 175 | 175 | **175** |
| release_pass_completed_pct | 59.49 | 64.78 | **62.14** |
| releases_per_10min | 25.00 | 32.99 | **28.99** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 6.33 | 5.00 | **5.67** |
| ticks_with_le1_option_pct | 56.92 | 59.70 | **58.31** |
| width_m | 16.37 | 17.04 | **16.70** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.40 | 12.22 | **12.31** |
| accel_gt10_pct | 46.44 | 45.27 | **45.86** |
| accel_mean_mps2 | 12.30 | 12.14 | **12.22** |
| class_time_pct.0 | 12.48 | 12.52 | **12.50** |
| class_time_pct.1 | 7.81 | 7.42 | **7.61** |
| class_time_pct.2 | 61.38 | 60.52 | **60.95** |
| class_time_pct.3 | 18.33 | 19.54 | **18.94** |
| dspeed_max_mps_per_tick | 6.60 | 6.55 | **6.57** |
| heading_change_p95_deg_per_tick_gt3mps | 4.50 | 4.52 | **4.51** |
| heading_change_pct.0_10 | 97.96 | 97.98 | **97.97** |
| heading_change_pct.10_45 | 2.04 | 2.01 | **2.02** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 14.42 | 13.74 | **14.08** |
| lateral_accel_mean_mps2 | 8.28 | 8.34 | **8.31** |
| reversals_per_player_min | 0.02 | 0.01 | **0.02** |
| side_flips_by_class.0_per_player_min | 113.6 | 109.3 | **111.4** |
| side_flips_by_class.0_share_pct | 44.66 | 43.03 | **43.84** |
| side_flips_by_class.1_per_player_min | 25.93 | 29.13 | **27.53** |
| side_flips_by_class.1_share_pct | 6.36 | 6.78 | **6.57** |
| side_flips_by_class.2_per_player_min | 20.46 | 21.09 | **20.78** |
| side_flips_by_class.2_share_pct | 39.62 | 40.23 | **39.92** |
| side_flips_by_class.3_per_player_min | 16.22 | 16.18 | **16.20** |
| side_flips_by_class.3_share_pct | 9.37 | 9.96 | **9.67** |
| side_flips_cause.desired_per_player_min | 15.31 | 14.90 | **15.10** |
| side_flips_cause.filter_per_player_min | 13.29 | 13.31 | **13.30** |
| side_flips_cause.limiter_per_player_min | 1.25 | 1.29 | **1.27** |
| side_flips_cause.sampler_per_player_min | 1.88 | 2.24 | **2.06** |
| side_flips_per_player_min | 31.73 | 31.73 | **31.73** |
| side_flips_schmitt_per_player_min | 44.31 | 43.96 | **44.13** |
| side_flips_speed_ge3_per_player_min | 41.04 | 40.96 | **41.00** |
| side_flips_speed_lt3_per_player_min | 13.39 | 13.83 | **13.61** |
| speed_oscillation_pct | 5.24 | 5.19 | **5.22** |
| turn_rate_mean_deg_per_s | 108.8 | 107.7 | **108.3** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0 | 0 | **0** |
| any.depth_mean_m | 0 | 0 | **0** |
| any.events_per_min | 0 | 0 | **0** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0 | 0 | **0** |
| any.ticks_per_min | 0 | 0 | **0** |
| correction_vel_corrected_p50_mps | 0.40 | 0.40 | **0.40** |
| correction_vel_corrected_p99_mps | 12.72 | 13.38 | **13.05** |
| correction_vel_corrected_pct | 0.08 | 0.08 | **0.08** |
| correction_vel_max_mps | 13.27 | 13.47 | **13.37** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.05 | 0.05 | **0.05** |
| opponent.depth_max_m | 0 | 0 | **0** |
| opponent.depth_mean_m | 0 | 0 | **0** |
| opponent.events_per_min | 0 | 0 | **0** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0 | 0 | **0** |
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
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 0 | 0 | **0** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 29.84 | 31.15 | **30.50** |
| dual_chaser_pct_of_loose | 20.78 | 19.63 | **20.21** |
| dual_chaser_ticks_per_min | 376.5 | 356.2 | **366.4** |
| engagers3_pct_of_carrier_ticks | 0.04 | 0 | **0.02** |
| engagers3_ticks_per_min | 0.33 | 0 | **0.17** |
| mark_steal_per_defender_min | 0.15 | 0.07 | **0.11** |
| max_simultaneous_chasers | 4 | 3.67 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4 | 4.33 | **4.17** |
| headers_clear | 0.67 | 0.67 | **0.67** |
| headers_pass | 1.33 | 2 | **1.67** |
| headers_shot | 2 | 1.67 | **1.83** |
| jumps_gk | 6.67 | 6 | **6.33** |
| jumps_outfield | 8 | 8.33 | **8.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.05 | 16.00 | 31-46 |
| width_m | 16.84 | 15.74 | 35-48 |
| stretch_m | 9.69 | 8.22 | 7-16 |
| nearest_mate_mean_m | 10.87 | 9.62 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.23 | 4.69 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 world_class vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `861f05e58a58b340` | |
| 2 | `de2bdaba86ea0e2e` | |
| 3 | `e4d79f97d720c35c` | |

Match meta (mean over seeds): goals_total = 5.33, open_play_minutes = 10.00, open_play_pct_of_ticks = 93.94, shots_total = 19.67, ticks_simulated = 38343

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 1.33 | **0.83** |
| goals | 2.33 | 3 | **2.67** |
| offsides | 0.33 | 0.67 | **0.50** |
| passes_completed_pct | 88.25 | 86.82 | **87.54** |
| possession_pct | 48.09 | 51.91 | **50** |
| shots | 9.33 | 10.33 | **9.83** |
| shots_on_target | 6.33 | 5.67 | **6** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 9.33 | 10.33 | **9.83** |
| goals_per_shot | 0.29 | 0.29 | **0.29** |
| mean_distance_m | 10.10 | 10.80 | **10.45** |
| outside_box_pct | 35.04 | 48.52 | **41.78** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 9.33 | 10.33 | **9.83** |
| sot_pct | 70.51 | 55.74 | **63.13** |
| xg | 2.21 | 2.26 | **2.24** |
| xg_per_10min | 2.21 | 2.26 | **2.24** |
| xg_per_shot | 0.25 | 0.22 | **0.23** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 218.3 | 216.9 | **217.6** |
| clearances_per_10min | 1.33 | 2.33 | **1.83** |
| completion.ground_pct | 92.97 | 90.81 | **91.89** |
| completion.lofted_pct | 52.22 | 46.23 | **49.23** |
| completion.switch_pct | 58.33 | 25 | **41.67** |
| completion.through_pct | 84.10 | 83.29 | **83.70** |
| completion_pct | 88.31 | 86.93 | **87.62** |
| forward_share_pct | 51.69 | 50.73 | **51.21** |
| ground_share_pct | 56.84 | 63.60 | **60.22** |
| intercepted_pct | 9.11 | 9.84 | **9.47** |
| lofted_share_pct | 2.44 | 3.23 | **2.83** |
| mean_length_m | 12.30 | 12.10 | **12.20** |
| restart_passes_per_10min | 10.66 | 9.66 | **10.16** |
| switch_share_pct | 1.09 | 0.93 | **1.01** |
| through_share_pct | 40.73 | 33.17 | **36.95** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 16.66 | 16.99 | **16.83** |
| interceptions_per_10min | 21.33 | 19.99 | **20.66** |
| tackle_attempts_per_10min | 39.65 | 42.31 | **40.98** |
| tackle_success_pct | 67.74 | 63.82 | **65.78** |
| tackles_won_per_10min | 26.99 | 27.32 | **27.15** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.29 | 0.28 | **0.29** |
| closing_down_median_s | 0.05 | 0.04 | **0.05** |
| closing_down_unpressed_pct | 46.60 | 48.13 | **47.37** |
| pressure_share_pct | 30.94 | 31.25 | **31.09** |
| receptions_per_10min | 244.2 | 245.2 | **244.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 6.08 | 6.39 | **6.24** |
| goals_within_10s_per_10min | 0.67 | 0.67 | **0.67** |
| high_turnovers_won_per_10min | 11.33 | 12.33 | **11.83** |
| shot_pct_of_high_turnovers | 20.61 | 26.75 | **23.68** |
| shots_within_10s_per_10min | 3.00 | 3.33 | **3.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 0 | **0.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.33 | 1.33 | **0.83** |
| fouls.challenge_per_10min | 0 | 1.00 | **0.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 1.33 | **0.83** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.33 | 0 | **0.17** |
| penalties_conceded | 0 | 0.33 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 22.66 | 23.66 | **23.16** |
| controlled_player_episodes_per_10min | 87.29 | 81.63 | **84.46** |
| episodes_per_10min | 128.6 | 128.6 | **128.6** |
| initiated_per_10min | 62.97 | 65.64 | **64.31** |
| off_ball_episodes_per_10min | 82.30 | 82.30 | **82.30** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 36.11 | 54.29 | **45.20** |
| catches | 1.67 | 2 | **1.83** |
| claims_non_save | 0.33 | 0.67 | **0.50** |
| dive.count | 6.33 | 5 | **5.67** |
| dive.down_max_ticks | 46.67 | 46.33 | **46.50** |
| dive.down_mean_ticks | 21.93 | 24.26 | **23.10** |
| dive.duration_max_ticks | 69 | 67.33 | **68.17** |
| dive.duration_mean_ticks | 37.18 | 34.64 | **35.91** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.67 | 0.33 | **0.50** |
| dive.in_goal_scored_pct | 9.52 | 16.67 | **13.10** |
| dive.live_ball_down.airborne_ticks_per_10min | 73.31 | 68.31 | **70.81** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 84.31 | 70.64 | **77.47** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 7.33 | 15.66 | **11.49** |
| dive.live_ball_down_ticks | 91.67 | 86.33 | **89** |
| dive.live_ball_down_ticks_per_10min | 91.64 | 86.29 | **88.97** |
| dive.per_10min | 6.33 | 5.00 | **5.66** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 74.19 | 71.09 | **72.64** |
| excursion_mean_s | 0.33 | 0.22 | **0.28** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 2 | 2.67 | **2.33** |
| goals_conceded | 3 | 2.33 | **2.67** |
| goals_conceded_gk_gt3m_off_line | 2 | 1.67 | **1.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2 | 1.56 | **1.78** |
| hands.hold_mean_s | 1.68 | 1.26 | **1.47** |
| hands.holds | 2 | 2 | **2** |
| line_dist_at_conceded_shot_mean_m | 3.31 | 2.90 | **3.10** |
| line_dist_max_m | 5.59 | 5.82 | **5.71** |
| line_dist_mean_m | 3.12 | 3.12 | **3.12** |
| parries | 2.67 | 2.67 | **2.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.06 | 0.06 | **0.06** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.67 | 1 | **0.83** |
| rush_per_10min | 0.67 | 1 | **0.83** |
| saves | 4.67 | 4.67 | **4.67** |
| tips_over | 0.33 | 0 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.71 | 8.74 | **8.73** |
| attacking.anchor_dist_m.forward | 12.10 | 12.86 | **12.48** |
| attacking.anchor_dist_m.goalkeeper | 1.11 | 1.11 | **1.11** |
| attacking.anchor_dist_m.midfielder | 16.19 | 16.97 | **16.58** |
| attacking.anchor_dist_shape_m.defender | 5.35 | 5.46 | **5.40** |
| attacking.anchor_dist_shape_m.forward | 9.49 | 10.15 | **9.82** |
| attacking.anchor_dist_shape_m.midfielder | 11.10 | 11.70 | **11.40** |
| attacking.bbox_area_m2 | 315.2 | 315.5 | **315.4** |
| attacking.bbox_depth_m | 19.09 | 18.75 | **18.92** |
| attacking.bbox_width_m | 16.07 | 16.36 | **16.21** |
| attacking.length_m | 19.09 | 18.75 | **18.92** |
| attacking.nearest_mate_mean_m | 10.36 | 10.31 | **10.33** |
| attacking.nearest_mate_p10_m | 4.08 | 3.94 | **4.01** |
| attacking.pct_of_open_play | 49.49 | 50.51 | **50** |
| attacking.stretch_m | 9.22 | 9.19 | **9.20** |
| attacking.width_m | 16.07 | 16.36 | **16.21** |
| defending.anchor_dist_m.defender | 7.86 | 7.48 | **7.67** |
| defending.anchor_dist_m.forward | 14.95 | 14.79 | **14.87** |
| defending.anchor_dist_m.goalkeeper | 1.32 | 1.32 | **1.32** |
| defending.anchor_dist_m.midfielder | 15.25 | 16.05 | **15.65** |
| defending.anchor_dist_shape_m.defender | 8.00 | 7.68 | **7.84** |
| defending.anchor_dist_shape_m.forward | 9.58 | 9.29 | **9.43** |
| defending.anchor_dist_shape_m.midfielder | 10.30 | 11.34 | **10.82** |
| defending.bbox_area_m2 | 244.9 | 247.5 | **246.2** |
| defending.bbox_depth_m | 15.03 | 15.58 | **15.30** |
| defending.bbox_width_m | 15.69 | 15.20 | **15.44** |
| defending.length_m | 15.03 | 15.58 | **15.30** |
| defending.line_x_std_m | 4.36 | 4.61 | **4.49** |
| defending.line_x_variance_m2 | 29.38 | 32.53 | **30.96** |
| defending.nearest_mate_mean_m | 9.28 | 9.26 | **9.27** |
| defending.nearest_mate_p10_m | 4.06 | 3.87 | **3.97** |
| defending.pct_of_open_play | 50.51 | 49.49 | **50** |
| defending.pct_outfield_behind_ball | 66.09 | 65.92 | **66.00** |
| defending.stretch_m | 7.94 | 7.99 | **7.96** |
| defending.swarm2_pct | 1.46 | 2.04 | **1.75** |
| defending.swarm3_pct | 0.01 | 0 | **0.00** |
| defending.width_m | 15.69 | 15.20 | **15.44** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 42.98 | 43.32 | **43.15** |
| counterpress_pct | 50.41 | 56.92 | **53.66** |
| forward_recovery_speed_mps_0_5s | 5.98 | 5.81 | **5.89** |
| forward_sprint_share_0_5s | 50.53 | 47.50 | **49.01** |
| forward_sprint_share_0_5s_7mps | 38.81 | 35.42 | **37.12** |
| forwards_staying_high_mean | 0.84 | 0.82 | **0.83** |
| in_shape_at_turnover_pct | 47.04 | 51.21 | **49.12** |
| mid_recovery_speed_mps_0_5s | 6.00 | 6.10 | **6.05** |
| mid_sprint_share_0_5s | 51.81 | 53.77 | **52.79** |
| mid_sprint_share_0_5s_7mps | 39.92 | 42.61 | **41.27** |
| outfield_stamina_end_permille | 967.8 | 979.8 | **973.8** |
| pct_outfield_behind_ball_at_3s | 67.15 | 61.82 | **64.49** |
| pct_outfield_behind_ball_at_6s | 64.80 | 62.60 | **63.70** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 18.54 | 12.46 | **15.50** |
| time_to_shape_s | 0.73 | 0.69 | **0.71** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 27.92 | 25.60 | **26.76** |
| time_to_shape_static_s | 0.90 | 0.78 | **0.84** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.36 | 23.10 | **22.23** |
| cluster_pct | 3.26 | 5.02 | **4.14** |
| depth_m | 19.33 | 18.98 | **19.16** |
| forward_options_mean | 0.23 | 0.20 | **0.21** |
| nearest_option_dist_m | 12.55 | 12.31 | **12.43** |
| open_options_mean | 1.25 | 1.27 | **1.26** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 63.99 | 59.14 | **61.56** |
| passes_completed_tracked | 189.3 | 185.7 | **187.5** |
| release_pass_completed_pct | 68.14 | 68.56 | **68.35** |
| releases_per_10min | 42.65 | 35.32 | **38.99** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 7.00 | 5.33 | **6.16** |
| ticks_with_le1_option_pct | 56.99 | 57.42 | **57.21** |
| width_m | 16.16 | 16.14 | **16.15** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.40 | 13.56 | **13.48** |
| accel_gt10_pct | 50.61 | 50.98 | **50.80** |
| accel_mean_mps2 | 13.28 | 13.43 | **13.36** |
| class_time_pct.0 | 12.53 | 12.99 | **12.76** |
| class_time_pct.1 | 9.32 | 8.69 | **9.01** |
| class_time_pct.2 | 59.60 | 59.53 | **59.56** |
| class_time_pct.3 | 18.55 | 18.80 | **18.67** |
| dspeed_max_mps_per_tick | 6.55 | 6.47 | **6.51** |
| heading_change_p95_deg_per_tick_gt3mps | 4.67 | 4.78 | **4.72** |
| heading_change_pct.0_10 | 97.79 | 97.74 | **97.76** |
| heading_change_pct.10_45 | 2.20 | 2.25 | **2.23** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 15.96 | 16.06 | **16.01** |
| lateral_accel_mean_mps2 | 8.96 | 9.12 | **9.04** |
| reversals_per_player_min | 0.01 | 0.02 | **0.02** |
| side_flips_by_class.0_per_player_min | 116.1 | 113.4 | **114.8** |
| side_flips_by_class.0_share_pct | 40.66 | 40.00 | **40.33** |
| side_flips_by_class.1_per_player_min | 34.16 | 35.73 | **34.95** |
| side_flips_by_class.1_share_pct | 8.89 | 8.44 | **8.67** |
| side_flips_by_class.2_per_player_min | 24.55 | 25.23 | **24.89** |
| side_flips_by_class.2_share_pct | 40.84 | 40.84 | **40.84** |
| side_flips_by_class.3_per_player_min | 18.54 | 21.05 | **19.80** |
| side_flips_by_class.3_share_pct | 9.61 | 10.71 | **10.16** |
| side_flips_cause.desired_per_player_min | 16.36 | 16.46 | **16.41** |
| side_flips_cause.filter_per_player_min | 15.73 | 16.49 | **16.11** |
| side_flips_cause.limiter_per_player_min | 1.26 | 1.38 | **1.32** |
| side_flips_cause.sampler_per_player_min | 2.43 | 2.47 | **2.45** |
| side_flips_per_player_min | 35.78 | 36.80 | **36.29** |
| side_flips_schmitt_per_player_min | 47.44 | 48.56 | **48.00** |
| side_flips_speed_ge3_per_player_min | 46.16 | 47.38 | **46.77** |
| side_flips_speed_lt3_per_player_min | 14.72 | 15.52 | **15.12** |
| speed_oscillation_pct | 5.38 | 5.42 | **5.40** |
| turn_rate_mean_deg_per_s | 116.5 | 118.3 | **117.4** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.07 | 0.07 | **0.07** |
| any.events_per_min | 0.03 | 0.03 | **0.03** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.03 | 0.03 | **0.03** |
| any.ticks_per_min | 0.03 | 0.03 | **0.03** |
| correction_vel_corrected_p50_mps | 0.36 | 0.38 | **0.37** |
| correction_vel_corrected_p99_mps | 12.86 | 13.00 | **12.93** |
| correction_vel_corrected_pct | 0.12 | 0.12 | **0.12** |
| correction_vel_max_mps | 14.40 | 14.07 | **14.23** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.07 | 0.07 | **0.07** |
| opponent.depth_max_m | 0 | 0 | **0** |
| opponent.depth_mean_m | 0 | 0 | **0** |
| opponent.events_per_min | 0 | 0 | **0** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0 | 0 | **0** |
| teammate.depth_max_m | 0 | 0.07 | **0.04** |
| teammate.depth_mean_m | 0 | 0.07 | **0.04** |
| teammate.events_per_min | 0 | 0.03 | **0.02** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.03 | **0.02** |
| teammate.ticks_per_min | 0 | 0.03 | **0.02** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.33 | 7.33 | **7.33** |
| depth.mean_cm | 22.00 | 22.00 | **22.00** |
| depth.restart_onset_episodes_per_10min | 0.33 | 0.33 | **0.33** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 30.39 | 31.02 | **30.71** |
| dual_chaser_pct_of_loose | 19.89 | 21.64 | **20.77** |
| dual_chaser_ticks_per_min | 391.5 | 425.8 | **408.6** |
| engagers3_pct_of_carrier_ticks | 0.14 | 0.10 | **0.12** |
| engagers3_ticks_per_min | 1.17 | 0.80 | **0.98** |
| mark_steal_per_defender_min | 0.03 | 0.04 | **0.04** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 2.67 | 3.67 | **3.17** |
| headers_clear | 0.33 | 0.33 | **0.33** |
| headers_pass | 0 | 1.33 | **0.67** |
| headers_shot | 2.33 | 2 | **2.17** |
| jumps_gk | 6 | 3.67 | **4.83** |
| jumps_outfield | 8.33 | 8.67 | **8.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 18.92 | 15.30 | 31-46 |
| width_m | 16.21 | 15.44 | 35-48 |
| stretch_m | 9.20 | 7.96 | 7-16 |
| nearest_mate_mean_m | 10.33 | 9.27 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.01 | 3.97 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 legendary vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `17353cd42ba2c53b` | |
| 2 | `0da2bf017a19c072` | |
| 3 | `ec76332dae0e79d5` | |

Match meta (mean over seeds): goals_total = 2.67, open_play_minutes = 10.00, open_play_pct_of_ticks = 95.62, shots_total = 15.33, ticks_simulated = 37658.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 2 | **1.67** |
| goals | 1 | 1.67 | **1.33** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 86.71 | 87.30 | **87.01** |
| possession_pct | 50.44 | 49.56 | **50** |
| shots | 8.67 | 6.67 | **7.67** |
| shots_on_target | 3.33 | 4.33 | **3.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 8.67 | 6.67 | **7.67** |
| goals_per_shot | 0.09 | 0.26 | **0.18** |
| mean_distance_m | 10.60 | 9.90 | **10.25** |
| outside_box_pct | 28.48 | 23.93 | **26.21** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 8.66 | 6.67 | **7.66** |
| sot_pct | 35.45 | 62.14 | **48.80** |
| xg | 1.70 | 1.62 | **1.66** |
| xg_per_10min | 1.70 | 1.62 | **1.66** |
| xg_per_shot | 0.21 | 0.26 | **0.23** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 208.0 | 228.6 | **218.3** |
| clearances_per_10min | 2.00 | 2.33 | **2.17** |
| completion.ground_pct | 91.69 | 92.96 | **92.32** |
| completion.lofted_pct | 55.40 | 50 | **52.70** |
| completion.switch_pct | 25 | 55.56 | **40.28** |
| completion.through_pct | 81.29 | 81.18 | **81.24** |
| completion_pct | 86.61 | 87.05 | **86.83** |
| forward_share_pct | 50.02 | 51.37 | **50.69** |
| ground_share_pct | 58.77 | 59.93 | **59.35** |
| intercepted_pct | 9.73 | 9.16 | **9.45** |
| lofted_share_pct | 3.67 | 3.78 | **3.72** |
| mean_length_m | 12.46 | 12.25 | **12.35** |
| restart_passes_per_10min | 10.33 | 12.33 | **11.33** |
| switch_share_pct | 0.95 | 2.08 | **1.51** |
| through_share_pct | 37.57 | 36.29 | **36.93** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 19.66 | 15.66 | **17.66** |
| interceptions_per_10min | 21.00 | 20.33 | **20.66** |
| tackle_attempts_per_10min | 49.66 | 43.32 | **46.49** |
| tackle_success_pct | 64.46 | 69.07 | **66.76** |
| tackles_won_per_10min | 31.99 | 29.99 | **30.99** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.26 | 0.30 | **0.28** |
| closing_down_median_s | 0.08 | 0.02 | **0.05** |
| closing_down_unpressed_pct | 46.54 | 47.81 | **47.17** |
| pressure_share_pct | 35.89 | 31.78 | **33.84** |
| receptions_per_10min | 256.3 | 240.0 | **248.1** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 0 | **0** |
| goals_within_10s_per_10min | 0 | 0 | **0** |
| high_turnovers_won_per_10min | 13.33 | 14.33 | **13.83** |
| shot_pct_of_high_turnovers | 12.79 | 7.25 | **10.02** |
| shots_within_10s_per_10min | 1.67 | 1.00 | **1.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.33 | 0.33 | **0.83** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 2 | **1.67** |
| fouls.challenge_per_10min | 1.00 | 1.33 | **1.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.impeding_per_10min | 0 | 0.33 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 2.00 | **1.67** |
| fouls_per_yellow | 1 | NaN | **1** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0.33 | **0.17** |
| penalties_conceded | 0.33 | 0 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.33 | 0 | **0.17** |
| yellow_cards_per_10min | 0.33 | 0 | **0.17** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 26.00 | 28.66 | **27.33** |
| controlled_player_episodes_per_10min | 102.0 | 99.65 | **100.8** |
| episodes_per_10min | 148.0 | 148.0 | **148.0** |
| initiated_per_10min | 74.65 | 73.32 | **73.99** |
| off_ball_episodes_per_10min | 93.32 | 93.32 | **93.32** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 57.50 | 73.33 | **65.42** |
| catches | 1.67 | 2 | **1.83** |
| claims_non_save | 0 | 2 | **1** |
| dive.count | 4.33 | 4.33 | **4.33** |
| dive.down_max_ticks | 38.67 | 40.33 | **39.50** |
| dive.down_mean_ticks | 23.02 | 24.63 | **23.82** |
| dive.duration_max_ticks | 52.33 | 57 | **54.67** |
| dive.duration_mean_ticks | 30.61 | 33.52 | **32.07** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 38.10 | 6.67 | **22.38** |
| dive.live_ball_down.airborne_ticks_per_10min | 45.32 | 44.99 | **45.15** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 48.65 | 50.32 | **49.49** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 6.33 | 9.33 | **7.83** |
| dive.live_ball_down_ticks | 55 | 59.67 | **57.33** |
| dive.live_ball_down_ticks_per_10min | 54.98 | 59.65 | **57.32** |
| dive.per_10min | 4.33 | 4.33 | **4.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 65.51 | 67.96 | **66.74** |
| excursion_mean_s | 0.21 | 0.75 | **0.48** |
| excursions_gt1s_per_10min | 0 | 0.67 | **0.33** |
| gathers | 1.67 | 4 | **2.83** |
| goals_conceded | 1.67 | 1 | **1.33** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 1 | **0.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.48 | 2.01 | **1.74** |
| hands.hold_mean_s | 1.82 | 1.29 | **1.56** |
| hands.holds | 1.67 | 3 | **2.33** |
| line_dist_at_conceded_shot_mean_m | 2.41 | 2.24 | **2.33** |
| line_dist_max_m | 5.61 | 9.10 | **7.35** |
| line_dist_mean_m | 3.08 | 3.12 | **3.10** |
| parries | 1.33 | 1 | **1.17** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.06 | 0.31 | **0.18** |
| pct_outside_box | 0 | 0.02 | **0.01** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 1 | 2.33 | **1.67** |
| rush_per_10min | 1 | 2.33 | **1.67** |
| saves | 3 | 3.33 | **3.17** |
| tips_over | 0 | 0.33 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.08 | 9.49 | **9.29** |
| attacking.anchor_dist_m.forward | 12.52 | 13.35 | **12.93** |
| attacking.anchor_dist_m.goalkeeper | 1.10 | 1.18 | **1.14** |
| attacking.anchor_dist_m.midfielder | 17.01 | 15.50 | **16.25** |
| attacking.anchor_dist_shape_m.defender | 5.70 | 6.38 | **6.04** |
| attacking.anchor_dist_shape_m.forward | 10.10 | 11.00 | **10.55** |
| attacking.anchor_dist_shape_m.midfielder | 12.55 | 10.96 | **11.76** |
| attacking.bbox_area_m2 | 308.8 | 306.2 | **307.5** |
| attacking.bbox_depth_m | 18.39 | 17.96 | **18.17** |
| attacking.bbox_width_m | 16.27 | 16.60 | **16.43** |
| attacking.length_m | 18.39 | 17.96 | **18.17** |
| attacking.nearest_mate_mean_m | 10.20 | 10.05 | **10.12** |
| attacking.nearest_mate_p10_m | 3.74 | 3.68 | **3.71** |
| attacking.pct_of_open_play | 48.93 | 51.07 | **50** |
| attacking.stretch_m | 9.06 | 9.06 | **9.06** |
| attacking.width_m | 16.27 | 16.60 | **16.43** |
| defending.anchor_dist_m.defender | 8.55 | 8.07 | **8.31** |
| defending.anchor_dist_m.forward | 14.98 | 14.68 | **14.83** |
| defending.anchor_dist_m.goalkeeper | 1.38 | 1.34 | **1.36** |
| defending.anchor_dist_m.midfielder | 16.04 | 14.25 | **15.14** |
| defending.anchor_dist_shape_m.defender | 8.14 | 7.89 | **8.02** |
| defending.anchor_dist_shape_m.forward | 10.45 | 10.41 | **10.43** |
| defending.anchor_dist_shape_m.midfielder | 12.11 | 9.94 | **11.03** |
| defending.bbox_area_m2 | 250.9 | 251.6 | **251.3** |
| defending.bbox_depth_m | 15.21 | 15.35 | **15.28** |
| defending.bbox_width_m | 15.80 | 15.80 | **15.80** |
| defending.length_m | 15.21 | 15.35 | **15.28** |
| defending.line_x_std_m | 4.70 | 4.79 | **4.74** |
| defending.line_x_variance_m2 | 32.68 | 33.33 | **33.00** |
| defending.nearest_mate_mean_m | 9.22 | 9.24 | **9.23** |
| defending.nearest_mate_p10_m | 3.27 | 3.34 | **3.31** |
| defending.pct_of_open_play | 51.07 | 48.93 | **50** |
| defending.pct_outfield_behind_ball | 65.01 | 65.69 | **65.35** |
| defending.stretch_m | 8.05 | 8.08 | **8.07** |
| defending.swarm2_pct | 4.48 | 2.69 | **3.58** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.80 | 15.80 | **15.80** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 45.99 | 46.32 | **46.16** |
| counterpress_pct | 57.41 | 59.71 | **58.56** |
| forward_recovery_speed_mps_0_5s | 6.03 | 6.15 | **6.09** |
| forward_sprint_share_0_5s | 52.49 | 54.06 | **53.28** |
| forward_sprint_share_0_5s_7mps | 41.38 | 42.84 | **42.11** |
| forwards_staying_high_mean | 0.74 | 0.75 | **0.74** |
| in_shape_at_turnover_pct | 50.43 | 45.35 | **47.89** |
| mid_recovery_speed_mps_0_5s | 6.11 | 6.14 | **6.13** |
| mid_sprint_share_0_5s | 53.91 | 54.07 | **53.99** |
| mid_sprint_share_0_5s_7mps | 42.81 | 42.86 | **42.84** |
| outfield_stamina_end_permille | 974.8 | 962 | **968.4** |
| pct_outfield_behind_ball_at_3s | 62.16 | 65.80 | **63.98** |
| pct_outfield_behind_ball_at_6s | 70.96 | 61.39 | **66.18** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 17.55 | 15.79 | **16.67** |
| time_to_shape_s | 0.78 | 0.68 | **0.73** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 28.21 | 25.65 | **26.93** |
| time_to_shape_static_s | 0.83 | 0.64 | **0.73** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.23 | 20.73 | **20.98** |
| cluster_pct | 5.63 | 5.17 | **5.40** |
| depth_m | 18.91 | 18.13 | **18.52** |
| forward_options_mean | 0.24 | 0.21 | **0.23** |
| nearest_option_dist_m | 12.43 | 12.42 | **12.43** |
| open_options_mean | 1.17 | 1.15 | **1.16** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 63.03 | 64.49 | **63.76** |
| passes_completed_tracked | 177.7 | 195.7 | **186.7** |
| release_pass_completed_pct | 58.71 | 57.73 | **58.22** |
| releases_per_10min | 36.66 | 33.66 | **35.16** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 6.00 | 5.33 | **5.67** |
| ticks_with_le1_option_pct | 61.50 | 62.36 | **61.93** |
| width_m | 15.87 | 16.11 | **15.99** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.57 | 13.72 | **13.64** |
| accel_gt10_pct | 51.35 | 51.56 | **51.45** |
| accel_mean_mps2 | 13.43 | 13.58 | **13.50** |
| class_time_pct.0 | 12.83 | 12.90 | **12.87** |
| class_time_pct.1 | 9.91 | 9.64 | **9.78** |
| class_time_pct.2 | 60.15 | 59.97 | **60.06** |
| class_time_pct.3 | 17.11 | 17.48 | **17.30** |
| dspeed_max_mps_per_tick | 6.42 | 6.69 | **6.55** |
| heading_change_p95_deg_per_tick_gt3mps | 4.68 | 4.73 | **4.71** |
| heading_change_pct.0_10 | 97.82 | 97.72 | **97.77** |
| heading_change_pct.10_45 | 2.17 | 2.27 | **2.22** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 16.03 | 16.57 | **16.30** |
| lateral_accel_mean_mps2 | 9.03 | 9.18 | **9.11** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 110.6 | 125.2 | **117.9** |
| side_flips_by_class.0_share_pct | 38.71 | 42.32 | **40.51** |
| side_flips_by_class.1_per_player_min | 35.05 | 37.73 | **36.39** |
| side_flips_by_class.1_share_pct | 9.51 | 9.52 | **9.51** |
| side_flips_by_class.2_per_player_min | 25.34 | 24.51 | **24.93** |
| side_flips_by_class.2_share_pct | 41.51 | 38.41 | **39.96** |
| side_flips_by_class.3_per_player_min | 22.01 | 21.37 | **21.69** |
| side_flips_by_class.3_share_pct | 10.27 | 9.75 | **10.01** |
| side_flips_cause.desired_per_player_min | 15.61 | 17.24 | **16.42** |
| side_flips_cause.filter_per_player_min | 16.54 | 16.45 | **16.49** |
| side_flips_cause.limiter_per_player_min | 1.77 | 1.84 | **1.80** |
| side_flips_cause.sampler_per_player_min | 2.79 | 2.71 | **2.75** |
| side_flips_per_player_min | 36.70 | 38.24 | **37.47** |
| side_flips_schmitt_per_player_min | 49.43 | 49.14 | **49.29** |
| side_flips_speed_ge3_per_player_min | 45.70 | 48.72 | **47.21** |
| side_flips_speed_lt3_per_player_min | 17.58 | 15.78 | **16.68** |
| speed_oscillation_pct | 5.33 | 5.33 | **5.33** |
| turn_rate_mean_deg_per_s | 116.6 | 117.7 | **117.2** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.00 | 0.00 | **0.00** |
| any.depth_mean_m | 0.00 | 0.00 | **0.00** |
| any.events_per_min | 0.07 | 0.07 | **0.07** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0 | 0 | **0** |
| any.ticks_per_min | 0.07 | 0.07 | **0.07** |
| correction_vel_corrected_p50_mps | 0.36 | 0.34 | **0.35** |
| correction_vel_corrected_p99_mps | 12.94 | 12.77 | **12.86** |
| correction_vel_corrected_pct | 0.14 | 0.14 | **0.14** |
| correction_vel_max_mps | 13.55 | 13.89 | **13.72** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.08 | 0.09 | **0.08** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.03 | 0.03 | **0.03** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.07 | 0.07 | **0.07** |
| teammate.depth_max_m | 0 | 0.00 | **0.00** |
| teammate.depth_mean_m | 0 | 0.00 | **0.00** |
| teammate.events_per_min | 0 | 0.03 | **0.02** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0 | **0** |
| teammate.ticks_per_min | 0 | 0.07 | **0.03** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 2 | 2 | **2** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 0.23 | 0.23 | **0.23** |
| depth.mean_cm | 0.45 | 0.45 | **0.45** |
| depth.onset_closing_speed_mean_mps | 6.35 | 6.35 | **6.35** |
| depth.onset_closing_speed_shallow_mean_mps | 6.35 | 6.35 | **6.35** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 33.01 | 32.53 | **32.77** |
| dual_chaser_pct_of_loose | 20.20 | 20.45 | **20.32** |
| dual_chaser_ticks_per_min | 412.8 | 418.0 | **415.4** |
| engagers3_pct_of_carrier_ticks | 0.19 | 0 | **0.09** |
| engagers3_ticks_per_min | 1.27 | 0 | **0.63** |
| mark_steal_per_defender_min | 0.11 | 0.19 | **0.15** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 5.67 | 4.67 | **5.17** |
| headers_clear | 0.33 | 1 | **0.67** |
| headers_pass | 3 | 2.33 | **2.67** |
| headers_shot | 2.33 | 1.33 | **1.83** |
| jumps_gk | 3.33 | 4.33 | **3.83** |
| jumps_outfield | 10.33 | 9 | **9.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 18.17 | 15.28 | 31-46 |
| width_m | 16.43 | 15.80 | 35-48 |
| stretch_m | 9.06 | 8.07 | 7-16 |
| nearest_mate_mean_m | 10.12 | 9.23 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.71 | 3.31 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 11v11 amateur vs amateur (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `6ba8d9b4b14c6524` | |
| 2 | `58241ed402a008f6` | |
| 3 | `a0e2e78407e3490f` | |

Match meta (mean over seeds): goals_total = 1, open_play_minutes = 10, open_play_pct_of_ticks = 97.45, shots_total = 12, ticks_simulated = 36943

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.67 | 1.33 | **1.50** |
| goals | 0 | 1 | **0.50** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 82.39 | 80.15 | **81.27** |
| possession_pct | 48.75 | 51.25 | **50** |
| shots | 6 | 6 | **6** |
| shots_on_target | 1.33 | 2.67 | **2** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 6 | 6 | **6** |
| goals_per_shot | 0 | 0.16 | **0.08** |
| mean_distance_m | 14.90 | 11.91 | **13.40** |
| outside_box_pct | 10.32 | 0 | **5.16** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 6 | 6 | **6** |
| sot_pct | 21.75 | 43.17 | **32.46** |
| xg | 0.92 | 1.39 | **1.16** |
| xg_per_10min | 0.92 | 1.39 | **1.16** |
| xg_per_shot | 0.15 | 0.23 | **0.19** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 134.3 | 130.7 | **132.5** |
| clearances_per_10min | 4 | 1 | **2.50** |
| completion.ground_pct | 81.92 | 82.87 | **82.39** |
| completion.lofted_pct | 48.67 | 38.26 | **43.46** |
| completion.through_pct | 83.94 | 82.59 | **83.26** |
| completion_pct | 77.46 | 75.37 | **76.42** |
| forward_share_pct | 66.52 | 69.91 | **68.22** |
| ground_share_pct | 63.75 | 60.63 | **62.19** |
| intercepted_pct | 18.20 | 17.72 | **17.96** |
| lofted_share_pct | 15.15 | 15.95 | **15.55** |
| mean_length_m | 15.53 | 15.54 | **15.54** |
| restart_passes_per_10min | 7.33 | 7.67 | **7.50** |
| switch_share_pct | 0 | 0 | **0** |
| through_share_pct | 21.10 | 23.43 | **22.26** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 20.67 | 20.33 | **20.50** |
| interceptions_per_10min | 23 | 24.33 | **23.67** |
| tackle_attempts_per_10min | 3.33 | 2.33 | **2.83** |
| tackle_success_pct | 94.44 | 100 | **97.22** |
| tackles_won_per_10min | 3 | 2.33 | **2.67** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.46 | 0.44 | **0.45** |
| closing_down_median_s | 0.19 | 0.13 | **0.16** |
| closing_down_unpressed_pct | 50.94 | 57.22 | **54.08** |
| pressure_share_pct | 34.71 | 30.26 | **32.48** |
| receptions_per_10min | 134.3 | 139.3 | **136.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 0 | **0** |
| goals_within_10s_per_10min | 0 | 0 | **0** |
| high_turnovers_won_per_10min | 4.33 | 8.33 | **6.33** |
| shot_pct_of_high_turnovers | 58.33 | 6.94 | **32.64** |
| shots_within_10s_per_10min | 2 | 0.67 | **1.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.67 | **0.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.67 | 1.33 | **1.50** |
| fouls.challenge_per_10min | 1 | 1 | **1** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.67 | 0.33 | **0.50** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.67 | 1.33 | **1.50** |
| fouls_per_yellow | 3 | NaN | **3** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0.33 | **0.17** |
| penalties_conceded | 0.33 | 0 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.33 | 0 | **0.17** |
| yellow_cards_per_10min | 0.33 | 0 | **0.17** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 5.67 | 9.33 | **7.50** |
| controlled_player_episodes_per_10min | 80.67 | 84.67 | **82.67** |
| episodes_per_10min | 106.7 | 106.7 | **106.7** |
| initiated_per_10min | 50 | 56.67 | **53.33** |
| off_ball_episodes_per_10min | 91.67 | 91.67 | **91.67** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 75 | 16.67 | **45.83** |
| catches | 2.33 | 0.33 | **1.33** |
| claims_non_save | 1.33 | 0.67 | **1** |
| dive.count | 2.67 | 2.33 | **2.50** |
| dive.down_max_ticks | 47 | 47.67 | **47.33** |
| dive.down_mean_ticks | 29.22 | 27.61 | **28.42** |
| dive.duration_max_ticks | 69.67 | 69.67 | **69.67** |
| dive.duration_mean_ticks | 48.33 | 47.50 | **47.92** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 11.11 | 0 | **5.56** |
| dive.live_ball_down.airborne_ticks_per_10min | 34 | 27.67 | **30.83** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 39.67 | 33 | **36.33** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 12.33 | 1.33 | **6.83** |
| dive.live_ball_down_ticks | 52 | 34.33 | **43.17** |
| dive.live_ball_down_ticks_per_10min | 52 | 34.33 | **43.17** |
| dive.per_10min | 2.67 | 2.33 | **2.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 95.67 | 94.72 | **95.19** |
| excursion_mean_s | 1.14 | 0.94 | **1.04** |
| excursions_gt1s_per_10min | 3 | 1.33 | **2.17** |
| gathers | 3.67 | 1 | **2.33** |
| goals_conceded | 1 | 0 | **0.50** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 0 | **0.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.24 | 1.26 | **1.75** |
| hands.hold_mean_s | 1.54 | 1.58 | **1.56** |
| hands.holds | 2.33 | 1 | **1.67** |
| line_dist_at_conceded_shot_mean_m | 1.27 | 0 | **0.63** |
| line_dist_max_m | 8.34 | 7.64 | **7.99** |
| line_dist_mean_m | 4.39 | 4.52 | **4.45** |
| parries | 0.67 | 1.33 | **1** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 1.18 | 0.55 | **0.87** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 6.67 | 3.67 | **5.17** |
| rush_per_10min | 6.67 | 3.67 | **5.17** |
| saves | 3 | 1.67 | **2.33** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.05 | 22.69 | **20.87** |
| attacking.anchor_dist_m.forward | 24.06 | 22.44 | **23.25** |
| attacking.anchor_dist_m.goalkeeper | 2.25 | 2.21 | **2.23** |
| attacking.anchor_dist_m.midfielder | 18.26 | 18.79 | **18.53** |
| attacking.anchor_dist_shape_m.defender | 15.28 | 16.78 | **16.03** |
| attacking.anchor_dist_shape_m.forward | 16.14 | 17.48 | **16.81** |
| attacking.anchor_dist_shape_m.midfielder | 10.49 | 12.16 | **11.32** |
| attacking.bbox_area_m2 | 1939.9 | 2001.6 | **1970.8** |
| attacking.bbox_depth_m | 42.58 | 42.18 | **42.38** |
| attacking.bbox_width_m | 44.27 | 45.90 | **45.08** |
| attacking.length_m | 42.58 | 42.18 | **42.38** |
| attacking.nearest_mate_mean_m | 12.15 | 12.35 | **12.25** |
| attacking.nearest_mate_p10_m | 5.85 | 6.13 | **5.99** |
| attacking.pct_of_open_play | 50.09 | 49.91 | **50** |
| attacking.stretch_m | 19.51 | 19.75 | **19.63** |
| attacking.width_m | 44.27 | 45.90 | **45.08** |
| defending.anchor_dist_m.defender | 17.21 | 21.79 | **19.50** |
| defending.anchor_dist_m.forward | 26.41 | 25.77 | **26.09** |
| defending.anchor_dist_m.goalkeeper | 2.58 | 2.51 | **2.55** |
| defending.anchor_dist_m.midfielder | 17.94 | 18.76 | **18.35** |
| defending.anchor_dist_shape_m.defender | 16.14 | 17.83 | **16.99** |
| defending.anchor_dist_shape_m.forward | 17.20 | 19.03 | **18.12** |
| defending.anchor_dist_shape_m.midfielder | 9.83 | 11.11 | **10.47** |
| defending.bbox_area_m2 | 1457.8 | 1455.7 | **1456.7** |
| defending.bbox_depth_m | 37.21 | 36.36 | **36.78** |
| defending.bbox_width_m | 37.55 | 37.85 | **37.70** |
| defending.length_m | 37.21 | 36.36 | **36.78** |
| defending.line_x_std_m | 5.02 | 4.95 | **4.99** |
| defending.line_x_variance_m2 | 49.46 | 49.53 | **49.49** |
| defending.nearest_mate_mean_m | 10.68 | 10.70 | **10.69** |
| defending.nearest_mate_p10_m | 5.67 | 5.95 | **5.81** |
| defending.pct_of_open_play | 49.91 | 50.09 | **50** |
| defending.pct_outfield_behind_ball | 70.53 | 76.16 | **73.35** |
| defending.stretch_m | 16.70 | 16.44 | **16.57** |
| defending.swarm2_pct | 0 | 0.14 | **0.07** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.55 | 37.85 | **37.70** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 18.33 | 18 | **18.17** |
| counterpress_pct | 44.55 | 32.44 | **38.50** |
| forward_recovery_speed_mps_0_5s | 7.02 | 7.11 | **7.07** |
| forward_sprint_share_0_5s | 67.75 | 69.67 | **68.71** |
| forward_sprint_share_0_5s_7mps | 58.35 | 61.25 | **59.80** |
| forwards_staying_high_mean | 1.51 | 1.21 | **1.36** |
| in_shape_at_turnover_pct | 45.87 | 53.33 | **49.60** |
| mid_recovery_speed_mps_0_5s | 6.17 | 5.86 | **6.01** |
| mid_sprint_share_0_5s | 56.69 | 49.87 | **53.28** |
| mid_sprint_share_0_5s_7mps | 45.71 | 40.61 | **43.16** |
| outfield_stamina_end_permille | 939.5 | 936.7 | **938.1** |
| pct_outfield_behind_ball_at_3s | 70.11 | 76.99 | **73.55** |
| pct_outfield_behind_ball_at_6s | 75.58 | 81.96 | **78.77** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 14.42 | 7.24 | **10.83** |
| time_to_shape_s | 1.30 | 1.32 | **1.31** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 22.92 | 16.27 | **19.59** |
| time_to_shape_static_s | 1.50 | 1.01 | **1.25** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 17.35 | 18.70 | **18.02** |
| cluster_pct | 3.10 | 3.76 | **3.43** |
| depth_m | 43.01 | 41.87 | **42.44** |
| forward_options_mean | 0.72 | 0.55 | **0.63** |
| nearest_option_dist_m | 12.78 | 13.72 | **13.25** |
| open_options_mean | 3.19 | 2.92 | **3.06** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 69.58 | 68.21 | **68.89** |
| passes_completed_tracked | 103 | 98 | **100.5** |
| release_pass_completed_pct | 25 | 0 | **12.50** |
| releases_per_10min | 3 | 4 | **3.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.67 | 0.67 | **0.67** |
| ticks_with_le1_option_pct | 26.77 | 30.70 | **28.74** |
| width_m | 44.80 | 46.25 | **45.53** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.72 | 9.58 | **9.65** |
| accel_gt10_pct | 33.62 | 32.91 | **33.27** |
| accel_mean_mps2 | 9.72 | 9.58 | **9.65** |
| class_time_pct.0 | 5.78 | 5.73 | **5.75** |
| class_time_pct.1 | 3.11 | 3.14 | **3.12** |
| class_time_pct.2 | 68.32 | 67.74 | **68.03** |
| class_time_pct.3 | 22.78 | 23.40 | **23.09** |
| dspeed_max_mps_per_tick | 6.56 | 6.51 | **6.53** |
| heading_change_p95_deg_per_tick_gt3mps | 3.74 | 3.75 | **3.75** |
| heading_change_pct.0_10 | 98.63 | 98.65 | **98.64** |
| heading_change_pct.10_45 | 1.36 | 1.34 | **1.35** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0 | **0.00** |
| heading_sign_flips_per_player_min | 4.89 | 4.74 | **4.82** |
| lateral_accel_mean_mps2 | 5.75 | 5.81 | **5.78** |
| reversals_per_player_min | 0.00 | 0 | **0.00** |
| side_flips_by_class.0_per_player_min | 84.25 | 88.67 | **86.46** |
| side_flips_by_class.0_share_pct | 38.14 | 39.36 | **38.75** |
| side_flips_by_class.1_per_player_min | 21.62 | 22.59 | **22.10** |
| side_flips_by_class.1_share_pct | 5.29 | 5.49 | **5.39** |
| side_flips_by_class.2_per_player_min | 8.44 | 8.26 | **8.35** |
| side_flips_by_class.2_share_pct | 45.00 | 43.36 | **44.18** |
| side_flips_by_class.3_per_player_min | 6.51 | 6.53 | **6.52** |
| side_flips_by_class.3_share_pct | 11.56 | 11.79 | **11.68** |
| side_flips_cause.desired_per_player_min | 4.77 | 5.03 | **4.90** |
| side_flips_cause.filter_per_player_min | 6.79 | 6.71 | **6.75** |
| side_flips_cause.limiter_per_player_min | 0.65 | 0.62 | **0.63** |
| side_flips_cause.sampler_per_player_min | 0.60 | 0.53 | **0.57** |
| side_flips_per_player_min | 12.81 | 12.90 | **12.85** |
| side_flips_schmitt_per_player_min | 30.56 | 31.26 | **30.91** |
| side_flips_speed_ge3_per_player_min | 15.56 | 15.63 | **15.59** |
| side_flips_speed_lt3_per_player_min | 6.48 | 6.61 | **6.55** |
| speed_oscillation_pct | 3.42 | 3.37 | **3.39** |
| turn_rate_mean_deg_per_s | 80.25 | 81.43 | **80.84** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.05 | 0.05 | **0.05** |
| any.events_per_min | 0.07 | 0.07 | **0.07** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.07 | 0.07 | **0.07** |
| any.ticks_per_min | 0.07 | 0.07 | **0.07** |
| correction_vel_corrected_p50_mps | 0.34 | 0.37 | **0.36** |
| correction_vel_corrected_p99_mps | 7.98 | 8.55 | **8.27** |
| correction_vel_corrected_pct | 0.04 | 0.05 | **0.05** |
| correction_vel_max_mps | 10.42 | 12.17 | **11.30** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.03 | 0.03 | **0.03** |
| opponent.depth_max_m | 0 | 0 | **0** |
| opponent.depth_mean_m | 0 | 0 | **0** |
| opponent.events_per_min | 0 | 0 | **0** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0 | 0 | **0** |
| teammate.depth_max_m | 0.07 | 0 | **0.04** |
| teammate.depth_mean_m | 0.05 | 0 | **0.02** |
| teammate.events_per_min | 0.07 | 0 | **0.03** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.07 | 0 | **0.03** |
| teammate.ticks_per_min | 0.07 | 0 | **0.03** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.33 | 7.33 | **7.33** |
| depth.mean_cm | 14.37 | 14.37 | **14.37** |
| depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 33.08 | 32.61 | **32.85** |
| dual_chaser_pct_of_loose | 17.42 | 13.92 | **15.67** |
| dual_chaser_ticks_per_min | 394.1 | 315.9 | **355** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.05 | 0.11 | **0.08** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 14 | 14 | **14** |
| headers_clear | 0.67 | 1.67 | **1.17** |
| headers_pass | 10.67 | 10.67 | **10.67** |
| headers_shot | 2.67 | 1.67 | **2.17** |
| jumps_gk | 2.67 | 3 | **2.83** |
| jumps_outfield | 29.33 | 29 | **29.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 42.38 | 36.78 | 31-46 |
| width_m | 45.08 | 37.70 | 35-48 |
| stretch_m | 19.63 (outside) | 16.57 (outside) | 7-16 |
| nearest_mate_mean_m | 12.25 | 10.69 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.99 | 5.81 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 semi_pro vs semi_pro (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty semi_pro --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `de901aeee1436cd9` | |
| 2 | `04350290e0dc4c04` | |
| 3 | `4863017acecca310` | |

Match meta (mean over seeds): goals_total = 3, open_play_minutes = 10, open_play_pct_of_ticks = 96.29, shots_total = 12.33, ticks_simulated = 37389.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 1.33 | **1.17** |
| goals | 2.33 | 0.67 | **1.50** |
| offsides | 0 | 0.67 | **0.33** |
| passes_completed_pct | 77.97 | 79.58 | **78.78** |
| possession_pct | 50.24 | 49.76 | **50** |
| shots | 6 | 6.33 | **6.17** |
| shots_on_target | 3 | 2.67 | **2.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 6 | 6.33 | **6.17** |
| goals_per_shot | 0.49 | 0.11 | **0.30** |
| mean_distance_m | 11.78 | 11.72 | **11.75** |
| outside_box_pct | 0 | 4.76 | **2.38** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 6 | 6.33 | **6.17** |
| sot_pct | 55.56 | 43.65 | **49.60** |
| xg | 1.48 | 1.44 | **1.46** |
| xg_per_10min | 1.48 | 1.44 | **1.46** |
| xg_per_shot | 0.25 | 0.23 | **0.24** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 136.3 | 153.7 | **145** |
| clearances_per_10min | 5 | 6.67 | **5.83** |
| completion.ground_pct | 87.01 | 88.84 | **87.92** |
| completion.lofted_pct | 47.16 | 41.17 | **44.16** |
| completion.switch_pct | 100 | NaN | **100** |
| completion.through_pct | 85.98 | 89.12 | **87.55** |
| completion_pct | 76.22 | 77.87 | **77.04** |
| forward_share_pct | 67.17 | 67.76 | **67.47** |
| ground_share_pct | 40.10 | 39.57 | **39.83** |
| intercepted_pct | 20.83 | 18.85 | **19.84** |
| lofted_share_pct | 26.84 | 21.99 | **24.42** |
| mean_length_m | 16.03 | 15.96 | **15.99** |
| restart_passes_per_10min | 5.33 | 6.67 | **6** |
| switch_share_pct | 0.70 | 0 | **0.35** |
| through_share_pct | 33.06 | 38.44 | **35.75** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 27 | 26.67 | **26.83** |
| interceptions_per_10min | 29 | 28 | **28.50** |
| tackle_attempts_per_10min | 14.33 | 17.33 | **15.83** |
| tackle_success_pct | 60.03 | 57.57 | **58.80** |
| tackles_won_per_10min | 8.67 | 10 | **9.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.39 | 0.35 | **0.37** |
| closing_down_median_s | 0.04 | 0.03 | **0.03** |
| closing_down_unpressed_pct | 52.21 | 46.50 | **49.36** |
| pressure_share_pct | 26.81 | 32.20 | **29.51** |
| receptions_per_10min | 167.3 | 152 | **159.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 17.30 | 2.78 | **10.04** |
| goals_within_10s_per_10min | 1.67 | 0.33 | **1** |
| high_turnovers_won_per_10min | 9.67 | 10.33 | **10** |
| shot_pct_of_high_turnovers | 27.19 | 20.63 | **23.91** |
| shots_within_10s_per_10min | 2.67 | 2 | **2.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.33 | 0.33 | **0.83** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 1.33 | **1.17** |
| fouls.challenge_per_10min | 1 | 1 | **1** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0.33 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1 | 1.33 | **1.17** |
| fouls_per_yellow | 1 | 2 | **1.50** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.33 | 0 | **0.17** |
| penalties_conceded | 0 | 0.33 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.33 | 0.67 | **0.50** |
| yellow_cards_per_10min | 0.33 | 0.67 | **0.50** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 12 | 12.33 | **12.17** |
| controlled_player_episodes_per_10min | 96.33 | 96.67 | **96.50** |
| episodes_per_10min | 130.7 | 130.7 | **130.7** |
| initiated_per_10min | 68.33 | 62.33 | **65.33** |
| off_ball_episodes_per_10min | 106.3 | 106.3 | **106.3** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 33.33 | 33.33 | **33.33** |
| catches | 0.67 | 0.67 | **0.67** |
| claims_non_save | 1.67 | 0.67 | **1.17** |
| dive.count | 2 | 1.67 | **1.83** |
| dive.down_max_ticks | 36.67 | 18 | **27.33** |
| dive.down_mean_ticks | 29.06 | 17 | **23.03** |
| dive.duration_max_ticks | 54.67 | 27.33 | **41** |
| dive.duration_mean_ticks | 48.94 | 25.17 | **37.06** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 0 | 0 | **0** |
| dive.live_ball_down.airborne_ticks_per_10min | 32.67 | 34 | **33.33** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 34.67 | 35.67 | **35.17** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 7.67 | 7.67 | **7.67** |
| dive.live_ball_down_ticks | 42.33 | 43.33 | **42.83** |
| dive.live_ball_down_ticks_per_10min | 42.33 | 43.33 | **42.83** |
| dive.per_10min | 2 | 1.67 | **1.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 83.06 | 45.17 | **64.11** |
| excursion_mean_s | 0.79 | 0.90 | **0.84** |
| excursions_gt1s_per_10min | 1 | 1.67 | **1.33** |
| gathers | 2.33 | 1.33 | **1.83** |
| goals_conceded | 0.67 | 2.33 | **1.50** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 1 | **0.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.81 | 0.36 | **0.58** |
| hands.hold_mean_s | 0.74 | 0.53 | **0.64** |
| hands.holds | 1.67 | 1 | **1.33** |
| line_dist_at_conceded_shot_mean_m | 2.66 | 2.35 | **2.50** |
| line_dist_max_m | 7.84 | 7.45 | **7.65** |
| line_dist_mean_m | 4.49 | 4.56 | **4.53** |
| parries | 1.67 | 0.67 | **1.17** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.65 | 0.74 | **0.70** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 5 | 5 | **5** |
| rush_per_10min | 5 | 5 | **5** |
| saves | 2.33 | 1.33 | **1.83** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.74 | 20.28 | **20.01** |
| attacking.anchor_dist_m.forward | 23.38 | 22.35 | **22.87** |
| attacking.anchor_dist_m.goalkeeper | 2.26 | 2.25 | **2.26** |
| attacking.anchor_dist_m.midfielder | 16.18 | 16.44 | **16.31** |
| attacking.anchor_dist_shape_m.defender | 15.55 | 15.01 | **15.28** |
| attacking.anchor_dist_shape_m.forward | 16.35 | 16.79 | **16.57** |
| attacking.anchor_dist_shape_m.midfielder | 8.30 | 9.19 | **8.75** |
| attacking.bbox_area_m2 | 1820.4 | 1854.1 | **1837.3** |
| attacking.bbox_depth_m | 40.59 | 39.90 | **40.25** |
| attacking.bbox_width_m | 43.67 | 45.03 | **44.35** |
| attacking.length_m | 40.59 | 39.90 | **40.25** |
| attacking.nearest_mate_mean_m | 11.88 | 12.00 | **11.94** |
| attacking.nearest_mate_p10_m | 6.10 | 5.91 | **6.00** |
| attacking.pct_of_open_play | 50.05 | 49.95 | **50** |
| attacking.stretch_m | 18.82 | 18.85 | **18.83** |
| attacking.width_m | 43.67 | 45.03 | **44.35** |
| defending.anchor_dist_m.defender | 17.00 | 18.81 | **17.91** |
| defending.anchor_dist_m.forward | 26.40 | 25.68 | **26.04** |
| defending.anchor_dist_m.goalkeeper | 2.49 | 2.51 | **2.50** |
| defending.anchor_dist_m.midfielder | 16.59 | 17.65 | **17.12** |
| defending.anchor_dist_shape_m.defender | 15.98 | 15.72 | **15.85** |
| defending.anchor_dist_shape_m.forward | 17.34 | 17.43 | **17.38** |
| defending.anchor_dist_shape_m.midfielder | 7.97 | 9.24 | **8.60** |
| defending.bbox_area_m2 | 1404.7 | 1481.7 | **1443.2** |
| defending.bbox_depth_m | 36.15 | 36.47 | **36.31** |
| defending.bbox_width_m | 37.27 | 38.64 | **37.96** |
| defending.length_m | 36.15 | 36.47 | **36.31** |
| defending.line_x_std_m | 4.80 | 5.47 | **5.13** |
| defending.line_x_variance_m2 | 43.92 | 51.84 | **47.88** |
| defending.nearest_mate_mean_m | 10.55 | 10.81 | **10.68** |
| defending.nearest_mate_p10_m | 5.94 | 5.67 | **5.81** |
| defending.pct_of_open_play | 49.95 | 50.05 | **50** |
| defending.pct_outfield_behind_ball | 71.60 | 67.94 | **69.77** |
| defending.stretch_m | 16.39 | 16.67 | **16.53** |
| defending.swarm2_pct | 0.35 | 0.15 | **0.25** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.27 | 38.64 | **37.96** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 26.33 | 26 | **26.17** |
| counterpress_pct | 46.68 | 48.50 | **47.59** |
| forward_recovery_speed_mps_0_5s | 6.72 | 6.83 | **6.78** |
| forward_sprint_share_0_5s | 62.71 | 64.32 | **63.51** |
| forward_sprint_share_0_5s_7mps | 54.15 | 55.87 | **55.01** |
| forwards_staying_high_mean | 1.74 | 1.63 | **1.68** |
| in_shape_at_turnover_pct | 60.07 | 47.56 | **53.81** |
| mid_recovery_speed_mps_0_5s | 5.95 | 6.11 | **6.03** |
| mid_sprint_share_0_5s | 51.95 | 54.02 | **52.99** |
| mid_sprint_share_0_5s_7mps | 41.08 | 42.76 | **41.92** |
| outfield_stamina_end_permille | 906.9 | 901.7 | **904.3** |
| pct_outfield_behind_ball_at_3s | 75.28 | 70.57 | **72.92** |
| pct_outfield_behind_ball_at_6s | 73.52 | 73.09 | **73.30** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 8.02 | 11.24 | **9.63** |
| time_to_shape_s | 0.72 | 1.25 | **0.98** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 21.28 | 23.48 | **22.38** |
| time_to_shape_static_s | 0.64 | 1.13 | **0.88** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.38 | 19.33 | **19.35** |
| cluster_pct | 2.14 | 5.05 | **3.60** |
| depth_m | 40.42 | 38.97 | **39.70** |
| forward_options_mean | 0.52 | 0.56 | **0.54** |
| nearest_option_dist_m | 13.21 | 13.20 | **13.20** |
| open_options_mean | 3.02 | 3.43 | **3.23** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 57.89 | 62.95 | **60.42** |
| passes_completed_tracked | 104.3 | 120.3 | **112.3** |
| release_pass_completed_pct | 58.33 | 17.78 | **38.06** |
| releases_per_10min | 3 | 3.33 | **3.17** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.67 | 1.33 | **1** |
| ticks_with_le1_option_pct | 31.38 | 24.92 | **28.15** |
| width_m | 43.69 | 45.05 | **44.37** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.79 | 9.87 | **9.83** |
| accel_gt10_pct | 34.01 | 34.45 | **34.23** |
| accel_mean_mps2 | 9.77 | 9.85 | **9.81** |
| class_time_pct.0 | 5.99 | 6.02 | **6.00** |
| class_time_pct.1 | 3.06 | 2.97 | **3.01** |
| class_time_pct.2 | 70.40 | 70.82 | **70.61** |
| class_time_pct.3 | 20.55 | 20.19 | **20.37** |
| dspeed_max_mps_per_tick | 7.05 | 7.23 | **7.14** |
| heading_change_p95_deg_per_tick_gt3mps | 3.73 | 3.76 | **3.75** |
| heading_change_pct.0_10 | 98.66 | 98.67 | **98.67** |
| heading_change_pct.10_45 | 1.33 | 1.32 | **1.33** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 5.85 | 6.37 | **6.11** |
| lateral_accel_mean_mps2 | 5.90 | 5.96 | **5.93** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 92.98 | 102.9 | **97.93** |
| side_flips_by_class.0_share_pct | 37.91 | 39.98 | **38.94** |
| side_flips_by_class.1_per_player_min | 30.18 | 27.75 | **28.96** |
| side_flips_by_class.1_share_pct | 6.30 | 5.32 | **5.81** |
| side_flips_by_class.2_per_player_min | 9.67 | 9.67 | **9.67** |
| side_flips_by_class.2_share_pct | 46.40 | 44.24 | **45.32** |
| side_flips_by_class.3_per_player_min | 6.71 | 7.96 | **7.33** |
| side_flips_by_class.3_share_pct | 9.39 | 10.47 | **9.93** |
| side_flips_cause.desired_per_player_min | 5.81 | 6.35 | **6.08** |
| side_flips_cause.filter_per_player_min | 7.38 | 7.47 | **7.43** |
| side_flips_cause.limiter_per_player_min | 0.75 | 0.91 | **0.83** |
| side_flips_cause.sampler_per_player_min | 0.73 | 0.75 | **0.74** |
| side_flips_per_player_min | 14.67 | 15.47 | **15.07** |
| side_flips_schmitt_per_player_min | 33.32 | 33.14 | **33.23** |
| side_flips_speed_ge3_per_player_min | 16.82 | 17.57 | **17.19** |
| side_flips_speed_lt3_per_player_min | 8.44 | 9.15 | **8.79** |
| speed_oscillation_pct | 3.48 | 3.63 | **3.56** |
| turn_rate_mean_deg_per_s | 79.02 | 78.64 | **78.83** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.03 | 0.03 | **0.03** |
| any.events_per_min | 0.10 | 0.10 | **0.10** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.13 | 0.13 | **0.13** |
| any.ticks_per_min | 0.13 | 0.13 | **0.13** |
| correction_vel_corrected_p50_mps | 0.34 | 0.34 | **0.34** |
| correction_vel_corrected_p99_mps | 11.72 | 11.46 | **11.59** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 12.52 | 12.19 | **12.35** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.03 | 0.03 | **0.03** |
| opponent.depth_max_m | 0 | 0 | **0** |
| opponent.depth_mean_m | 0 | 0 | **0** |
| opponent.events_per_min | 0 | 0 | **0** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0 | 0 | **0** |
| teammate.depth_max_m | 0.07 | 0 | **0.04** |
| teammate.depth_mean_m | 0.03 | 0 | **0.02** |
| teammate.events_per_min | 0.10 | 0 | **0.05** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.13 | 0 | **0.07** |
| teammate.ticks_per_min | 0.13 | 0 | **0.07** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.33 | 7.33 | **7.33** |
| depth.mean_cm | 9.77 | 9.77 | **9.77** |
| depth.restart_onset_episodes_per_10min | 1 | 1 | **1** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.67 | 0.67 | **0.67** |
| depth.ticks_gt5cm_per_10min | 1 | 1 | **1** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 36.84 | 38.50 | **37.67** |
| dual_chaser_pct_of_loose | 15.74 | 16.23 | **15.98** |
| dual_chaser_ticks_per_min | 345.5 | 356.0 | **350.7** |
| engagers3_pct_of_carrier_ticks | 0.08 | 0.02 | **0.05** |
| engagers3_ticks_per_min | 0.50 | 0.13 | **0.32** |
| mark_steal_per_defender_min | 0.22 | 0.14 | **0.18** |
| max_simultaneous_chasers | 4.33 | 4.33 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 21 | 20.33 | **20.67** |
| headers_clear | 0.67 | 1.33 | **1** |
| headers_pass | 18.33 | 16.67 | **17.50** |
| headers_shot | 2 | 2.33 | **2.17** |
| jumps_gk | 3 | 1.67 | **2.33** |
| jumps_outfield | 48.33 | 48.33 | **48.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.25 | 36.31 | 31-46 |
| width_m | 44.35 | 37.96 | 35-48 |
| stretch_m | 18.83 (outside) | 16.53 (outside) | 7-16 |
| nearest_mate_mean_m | 11.94 | 10.68 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.00 | 5.81 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `8a20b1816e0542be` | |
| 2 | `879ed1b104a093a7` | |
| 3 | `8f9fc21ade788348` | |

Match meta (mean over seeds): goals_total = 2.67, open_play_minutes = 10, open_play_pct_of_ticks = 96.29, shots_total = 10.67, ticks_simulated = 37389

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 2.67 | 1.33 | **2** |
| goals | 2 | 0.67 | **1.33** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 78.69 | 79.81 | **79.25** |
| possession_pct | 51.12 | 48.88 | **50** |
| shots | 5.67 | 5 | **5.33** |
| shots_on_target | 3.33 | 2 | **2.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5.67 | 5 | **5.33** |
| goals_per_shot | 0.35 | 0.11 | **0.23** |
| mean_distance_m | 10.20 | 12.78 | **11.49** |
| outside_box_pct | 4.76 | 5.56 | **5.16** |
| penalties | 0 | 0 | **0** |
| per_10min | 5.67 | 5 | **5.33** |
| sot_pct | 66.67 | 33.33 | **50** |
| xg | 1.45 | 1.06 | **1.25** |
| xg_per_10min | 1.45 | 1.06 | **1.25** |
| xg_per_shot | 0.25 | 0.21 | **0.23** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 154.7 | 169 | **161.8** |
| clearances_per_10min | 4.67 | 4.33 | **4.50** |
| completion.ground_pct | 93.81 | 96.00 | **94.91** |
| completion.lofted_pct | 32.14 | 34.80 | **33.47** |
| completion.switch_pct | 0 | 0 | **0** |
| completion.through_pct | 87.65 | 90.18 | **88.91** |
| completion_pct | 74.02 | 75.17 | **74.60** |
| forward_share_pct | 63.44 | 57.59 | **60.51** |
| ground_share_pct | 34.96 | 34.70 | **34.83** |
| intercepted_pct | 22.56 | 21.27 | **21.92** |
| lofted_share_pct | 28.77 | 30.97 | **29.87** |
| mean_length_m | 15.28 | 16.39 | **15.83** |
| restart_passes_per_10min | 6.67 | 8.33 | **7.50** |
| switch_share_pct | 0.42 | 0.20 | **0.31** |
| through_share_pct | 36.27 | 34.34 | **35.30** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 29.33 | 28.33 | **28.83** |
| interceptions_per_10min | 36 | 34.67 | **35.33** |
| tackle_attempts_per_10min | 23 | 20.67 | **21.83** |
| tackle_success_pct | 52.98 | 54.00 | **53.49** |
| tackles_won_per_10min | 12.33 | 11.33 | **11.83** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.28 | 0.38 | **0.33** |
| closing_down_median_s | 0.01 | 0.07 | **0.04** |
| closing_down_unpressed_pct | 46.42 | 47.41 | **46.92** |
| pressure_share_pct | 30.22 | 31.85 | **31.03** |
| receptions_per_10min | 185.3 | 171.7 | **178.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 15.74 | 0 | **7.87** |
| goals_within_10s_per_10min | 1.33 | 0 | **0.67** |
| high_turnovers_won_per_10min | 8.33 | 16.33 | **12.33** |
| shot_pct_of_high_turnovers | 31.48 | 9.72 | **20.60** |
| shots_within_10s_per_10min | 2.67 | 1.33 | **2** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 1.67 | **0.83** |
| blue_cards | 0 | 0 | **0** |
| fouls | 2.67 | 1.33 | **2** |
| fouls.challenge_per_10min | 1.33 | 0.67 | **1** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 1.33 | 0.67 | **1** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 2.67 | 1.33 | **2** |
| fouls_per_yellow | 3.50 | NaN | **3.50** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.67 | 0 | **0.33** |
| yellow_cards_per_10min | 0.67 | 0 | **0.33** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 15 | 14.67 | **14.83** |
| controlled_player_episodes_per_10min | 99 | 96.67 | **97.83** |
| episodes_per_10min | 134.3 | 134.3 | **134.3** |
| initiated_per_10min | 68.67 | 65.67 | **67.17** |
| off_ball_episodes_per_10min | 104.7 | 104.7 | **104.7** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 50 | 66.67 | **58.33** |
| catches | 0.67 | 1 | **0.83** |
| claims_non_save | 1 | 0.33 | **0.67** |
| dive.count | 1.67 | 2 | **1.83** |
| dive.down_max_ticks | 25 | 30 | **27.50** |
| dive.down_mean_ticks | 27.33 | 20.67 | **24** |
| dive.duration_max_ticks | 38 | 38 | **38** |
| dive.duration_mean_ticks | 41 | 31.83 | **36.42** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.67 | 0 | **0.33** |
| dive.in_goal_scored_pct | 0 | 16.67 | **8.33** |
| dive.live_ball_down.airborne_ticks_per_10min | 23 | 7.33 | **15.17** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 23.67 | 8 | **15.83** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 1.67 | 7.33 | **4.50** |
| dive.live_ball_down_ticks | 25.33 | 15.33 | **20.33** |
| dive.live_ball_down_ticks_per_10min | 25.33 | 15.33 | **20.33** |
| dive.per_10min | 1.67 | 2 | **1.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 81 | 68.17 | **74.58** |
| excursion_mean_s | 0.79 | 0.96 | **0.88** |
| excursions_gt1s_per_10min | 1 | 1.33 | **1.17** |
| gathers | 1.67 | 1.33 | **1.50** |
| goals_conceded | 0.67 | 2 | **1.33** |
| goals_conceded_gk_gt3m_off_line | 0 | 1 | **0.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.10 | 1.17 | **1.13** |
| hands.hold_mean_s | 1.29 | 1.17 | **1.23** |
| hands.holds | 1.33 | 1 | **1.17** |
| line_dist_at_conceded_shot_mean_m | 0.62 | 3.07 | **1.85** |
| line_dist_max_m | 7.58 | 7.86 | **7.72** |
| line_dist_mean_m | 4.55 | 4.64 | **4.59** |
| parries | 0.67 | 0.67 | **0.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.49 | 0.69 | **0.59** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 3.67 | 4.33 | **4** |
| rush_per_10min | 3.67 | 4.33 | **4** |
| saves | 1.33 | 1.67 | **1.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.68 | 19.22 | **18.45** |
| attacking.anchor_dist_m.forward | 23.96 | 18.85 | **21.40** |
| attacking.anchor_dist_m.goalkeeper | 2.23 | 2.25 | **2.24** |
| attacking.anchor_dist_m.midfielder | 15.43 | 16.02 | **15.72** |
| attacking.anchor_dist_shape_m.defender | 15.06 | 13.68 | **14.37** |
| attacking.anchor_dist_shape_m.forward | 18.09 | 14.72 | **16.41** |
| attacking.anchor_dist_shape_m.midfielder | 8.85 | 10.00 | **9.43** |
| attacking.bbox_area_m2 | 1742.4 | 1866.7 | **1804.5** |
| attacking.bbox_depth_m | 39.31 | 40.21 | **39.76** |
| attacking.bbox_width_m | 43.16 | 45.16 | **44.16** |
| attacking.length_m | 39.31 | 40.21 | **39.76** |
| attacking.nearest_mate_mean_m | 11.68 | 12.25 | **11.97** |
| attacking.nearest_mate_p10_m | 6.01 | 6.15 | **6.08** |
| attacking.pct_of_open_play | 48.80 | 51.20 | **50** |
| attacking.stretch_m | 18.47 | 19.06 | **18.77** |
| attacking.width_m | 43.16 | 45.16 | **44.16** |
| defending.anchor_dist_m.defender | 15.40 | 17.84 | **16.62** |
| defending.anchor_dist_m.forward | 27.95 | 22.17 | **25.06** |
| defending.anchor_dist_m.goalkeeper | 2.47 | 2.45 | **2.46** |
| defending.anchor_dist_m.midfielder | 15.70 | 16.58 | **16.14** |
| defending.anchor_dist_shape_m.defender | 15.50 | 14.72 | **15.11** |
| defending.anchor_dist_shape_m.forward | 19.56 | 16.11 | **17.84** |
| defending.anchor_dist_shape_m.midfielder | 8.39 | 9.87 | **9.13** |
| defending.bbox_area_m2 | 1329.2 | 1455.5 | **1392.3** |
| defending.bbox_depth_m | 35.07 | 36.26 | **35.66** |
| defending.bbox_width_m | 36.63 | 38.39 | **37.51** |
| defending.length_m | 35.07 | 36.26 | **35.66** |
| defending.line_x_std_m | 4.62 | 5.33 | **4.98** |
| defending.line_x_variance_m2 | 41.84 | 47.64 | **44.74** |
| defending.nearest_mate_mean_m | 10.23 | 10.79 | **10.51** |
| defending.nearest_mate_p10_m | 5.99 | 5.91 | **5.95** |
| defending.pct_of_open_play | 51.20 | 48.80 | **50** |
| defending.pct_outfield_behind_ball | 72.55 | 69.55 | **71.05** |
| defending.stretch_m | 15.95 | 16.65 | **16.30** |
| defending.swarm2_pct | 0.01 | 0.31 | **0.16** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 36.63 | 38.39 | **37.51** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 33.67 | 28.33 | **31** |
| counterpress_pct | 57.56 | 60.64 | **59.10** |
| forward_recovery_speed_mps_0_5s | 6.60 | 6.91 | **6.76** |
| forward_sprint_share_0_5s | 60.32 | 65.48 | **62.90** |
| forward_sprint_share_0_5s_7mps | 50.89 | 56.39 | **53.64** |
| forwards_staying_high_mean | 1.46 | 1.95 | **1.70** |
| in_shape_at_turnover_pct | 57.28 | 63.74 | **60.51** |
| mid_recovery_speed_mps_0_5s | 6.03 | 6.29 | **6.16** |
| mid_sprint_share_0_5s | 52.84 | 57.23 | **55.04** |
| mid_sprint_share_0_5s_7mps | 40.28 | 44.08 | **42.18** |
| outfield_stamina_end_permille | 892.2 | 885.1 | **888.6** |
| pct_outfield_behind_ball_at_3s | 75.44 | 70.14 | **72.79** |
| pct_outfield_behind_ball_at_6s | 73.22 | 65.32 | **69.27** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 5.62 | 14.42 | **10.02** |
| time_to_shape_s | 0.88 | 1.00 | **0.94** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 16.42 | 21.68 | **19.05** |
| time_to_shape_static_s | 0.54 | 0.63 | **0.58** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.18 | 17.54 | **17.86** |
| cluster_pct | 3.78 | 4.41 | **4.09** |
| depth_m | 38.93 | 38.25 | **38.59** |
| forward_options_mean | 0.50 | 0.52 | **0.51** |
| nearest_option_dist_m | 13.27 | 13.09 | **13.18** |
| open_options_mean | 3.23 | 3.35 | **3.29** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 63.91 | 65.88 | **64.89** |
| passes_completed_tracked | 114.7 | 127 | **120.8** |
| release_pass_completed_pct | 22.22 | 47.62 | **34.92** |
| releases_per_10min | 2.67 | 5.33 | **4** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 0.67 | 0.33 | **0.50** |
| ticks_with_le1_option_pct | 30.21 | 26.46 | **28.33** |
| width_m | 42.75 | 44.14 | **43.44** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.32 | 10.10 | **10.21** |
| accel_gt10_pct | 36.51 | 35.40 | **35.96** |
| accel_mean_mps2 | 10.29 | 10.07 | **10.18** |
| class_time_pct.0 | 6.33 | 6.39 | **6.36** |
| class_time_pct.1 | 2.87 | 2.77 | **2.82** |
| class_time_pct.2 | 71.40 | 71.64 | **71.52** |
| class_time_pct.3 | 19.40 | 19.21 | **19.30** |
| dspeed_max_mps_per_tick | 6.82 | 7.53 | **7.17** |
| heading_change_p95_deg_per_tick_gt3mps | 3.85 | 3.80 | **3.82** |
| heading_change_pct.0_10 | 98.59 | 98.67 | **98.63** |
| heading_change_pct.10_45 | 1.40 | 1.32 | **1.36** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.80 | 6.33 | **6.56** |
| lateral_accel_mean_mps2 | 6.27 | 6.14 | **6.20** |
| reversals_per_player_min | 0 | 0.02 | **0.01** |
| side_flips_by_class.0_per_player_min | 99.87 | 99.10 | **99.48** |
| side_flips_by_class.0_share_pct | 38.78 | 40.61 | **39.70** |
| side_flips_by_class.1_per_player_min | 32.01 | 28.08 | **30.04** |
| side_flips_by_class.1_share_pct | 5.62 | 4.94 | **5.28** |
| side_flips_by_class.2_per_player_min | 10.22 | 9.70 | **9.96** |
| side_flips_by_class.2_share_pct | 44.77 | 44.54 | **44.66** |
| side_flips_by_class.3_per_player_min | 9.11 | 8.03 | **8.57** |
| side_flips_by_class.3_share_pct | 10.83 | 9.91 | **10.37** |
| side_flips_cause.desired_per_player_min | 6.38 | 6.55 | **6.46** |
| side_flips_cause.filter_per_player_min | 8.24 | 7.61 | **7.93** |
| side_flips_cause.limiter_per_player_min | 0.95 | 0.77 | **0.86** |
| side_flips_cause.sampler_per_player_min | 0.73 | 0.65 | **0.69** |
| side_flips_per_player_min | 16.30 | 15.59 | **15.94** |
| side_flips_schmitt_per_player_min | 34.89 | 33.22 | **34.06** |
| side_flips_speed_ge3_per_player_min | 18.00 | 17.41 | **17.70** |
| side_flips_speed_lt3_per_player_min | 10.80 | 9.68 | **10.24** |
| speed_oscillation_pct | 3.51 | 3.56 | **3.53** |
| turn_rate_mean_deg_per_s | 82.71 | 79.64 | **81.18** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.15 | 0.15 | **0.15** |
| any.depth_mean_m | 0.06 | 0.06 | **0.06** |
| any.events_per_min | 0.20 | 0.20 | **0.20** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.23 | 0.23 | **0.23** |
| any.ticks_per_min | 0.30 | 0.30 | **0.30** |
| correction_vel_corrected_p50_mps | 0.40 | 0.39 | **0.39** |
| correction_vel_corrected_p99_mps | 12.27 | 12.41 | **12.34** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 13.43 | 13.60 | **13.52** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.04 | 0.03 | **0.04** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.03 | 0.03 | **0.03** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.07 | 0.07 | **0.07** |
| teammate.depth_max_m | 0.15 | 0 | **0.07** |
| teammate.depth_mean_m | 0.07 | 0 | **0.03** |
| teammate.events_per_min | 0.17 | 0 | **0.08** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.23 | 0 | **0.12** |
| teammate.ticks_per_min | 0.23 | 0 | **0.12** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 2 | 2 | **2** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 14.67 | 14.67 | **14.67** |
| depth.mean_cm | 9.46 | 9.46 | **9.46** |
| depth.onset_closing_speed_mean_mps | 5.32 | 5.32 | **5.32** |
| depth.onset_closing_speed_shallow_mean_mps | 5.32 | 5.32 | **5.32** |
| depth.restart_onset_episodes_per_10min | 1.67 | 1.67 | **1.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1 | 1 | **1** |
| depth.ticks_gt5cm_per_10min | 1.67 | 1.67 | **1.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 38.34 | 40.32 | **39.33** |
| dual_chaser_pct_of_loose | 15.75 | 15.52 | **15.64** |
| dual_chaser_ticks_per_min | 361.1 | 356.0 | **358.5** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.11 | 0.16 | **0.14** |
| max_simultaneous_chasers | 3.67 | 4 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 26.67 | 26.67 | **26.67** |
| headers_clear | 1 | 0.33 | **0.67** |
| headers_pass | 25 | 24.33 | **24.67** |
| headers_shot | 0.67 | 2 | **1.33** |
| jumps_gk | 1.33 | 2.33 | **1.83** |
| jumps_outfield | 62.33 | 59.67 | **61** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.76 | 35.66 | 31-46 |
| width_m | 44.16 | 37.51 | 35-48 |
| stretch_m | 18.77 (outside) | 16.30 (outside) | 7-16 |
| nearest_mate_mean_m | 11.97 | 10.51 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.08 | 5.95 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 world_class vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `1f329986831e103f` | |
| 2 | `0a3e407a56547633` | |
| 3 | `3a9d0dad7625a77b` | |

Match meta (mean over seeds): goals_total = 2.67, open_play_minutes = 10, open_play_pct_of_ticks = 96.00, shots_total = 7.33, ticks_simulated = 37503

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 2.67 | **2** |
| goals | 1.33 | 1.33 | **1.33** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 80.19 | 80.80 | **80.49** |
| possession_pct | 51.17 | 48.83 | **50** |
| shots | 4 | 3.33 | **3.67** |
| shots_on_target | 2 | 2 | **2** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 4 | 3.33 | **3.67** |
| goals_per_shot | 0.28 | 0.36 | **0.32** |
| mean_distance_m | 10.74 | 11.24 | **10.99** |
| outside_box_pct | 0 | 0 | **0** |
| penalties | 0.33 | 0.33 | **0.33** |
| per_10min | 4 | 3.33 | **3.67** |
| sot_pct | 44.44 | 55.56 | **50.00** |
| xg | 1.02 | 0.86 | **0.94** |
| xg_per_10min | 1.02 | 0.86 | **0.94** |
| xg_per_shot | 0.23 | 0.26 | **0.24** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 186.7 | 170.7 | **178.7** |
| clearances_per_10min | 2.33 | 4.33 | **3.33** |
| completion.ground_pct | 89.32 | 90.59 | **89.95** |
| completion.lofted_pct | 34.95 | 25.18 | **30.07** |
| completion.switch_pct | NaN | 0 | **0** |
| completion.through_pct | 93.31 | 91.22 | **92.26** |
| completion_pct | 78.00 | 75.58 | **76.79** |
| forward_share_pct | 58.84 | 61.49 | **60.16** |
| ground_share_pct | 44.76 | 40.98 | **42.87** |
| intercepted_pct | 17.70 | 20.32 | **19.01** |
| lofted_share_pct | 23.07 | 23.26 | **23.16** |
| mean_length_m | 15.61 | 16.07 | **15.84** |
| restart_passes_per_10min | 8.67 | 8.67 | **8.67** |
| switch_share_pct | 0 | 0.58 | **0.29** |
| through_share_pct | 32.17 | 35.76 | **33.97** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 24.33 | 26.33 | **25.33** |
| interceptions_per_10min | 34.67 | 33 | **33.83** |
| tackle_attempts_per_10min | 20.67 | 19.33 | **20** |
| tackle_success_pct | 63.64 | 67.04 | **65.34** |
| tackles_won_per_10min | 13.33 | 13 | **13.17** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.24 | **0.28** |
| closing_down_median_s | 0.03 | 0.01 | **0.02** |
| closing_down_unpressed_pct | 56.76 | 56.54 | **56.65** |
| pressure_share_pct | 25.26 | 23.81 | **24.53** |
| receptions_per_10min | 185.3 | 200.3 | **192.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 5.56 | 0 | **2.78** |
| goals_within_10s_per_10min | 0.67 | 0 | **0.33** |
| high_turnovers_won_per_10min | 11 | 8.33 | **9.67** |
| shot_pct_of_high_turnovers | 17.86 | 3.70 | **10.78** |
| shots_within_10s_per_10min | 2 | 0.33 | **1.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 1.33 | **1.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 2.67 | **2** |
| fouls.challenge_per_10min | 1 | 1.67 | **1.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.33 | **0.17** |
| fouls.impeding_per_10min | 0.33 | 0.67 | **0.50** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 2.67 | **2** |
| fouls_per_yellow | 2 | 4 | **3** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.33 | 0.33 | **0.33** |
| penalties_conceded | 0.33 | 0.33 | **0.33** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.33 | 0.33 | **0.33** |
| yellow_cards_per_10min | 0.33 | 0.33 | **0.33** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 20.67 | 16 | **18.33** |
| controlled_player_episodes_per_10min | 115 | 110 | **112.5** |
| episodes_per_10min | 155 | 155 | **155** |
| initiated_per_10min | 77.67 | 77.33 | **77.50** |
| off_ball_episodes_per_10min | 118.3 | 118.3 | **118.3** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 33.33 | 50 | **41.67** |
| catches | 0.67 | 0.33 | **0.50** |
| claims_non_save | 0.33 | 0.67 | **0.50** |
| dive.count | 1 | 2.67 | **1.83** |
| dive.down_max_ticks | 13.67 | 50.67 | **32.17** |
| dive.down_mean_ticks | 18.25 | 32.33 | **25.29** |
| dive.duration_max_ticks | 13.67 | 79.33 | **46.50** |
| dive.duration_mean_ticks | 20.25 | 50.39 | **35.32** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.67 | **0.33** |
| dive.in_goal_scored_pct | 16.67 | 22.22 | **19.44** |
| dive.live_ball_down.airborne_ticks_per_10min | 11.33 | 20.67 | **16** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 12 | 25 | **18.50** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 2 | 4 | **3** |
| dive.live_ball_down_ticks | 14 | 29 | **21.50** |
| dive.live_ball_down_ticks_per_10min | 14 | 29 | **21.50** |
| dive.per_10min | 1 | 2.67 | **1.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 44.25 | 93.06 | **68.65** |
| excursion_mean_s | 0.66 | 0.85 | **0.75** |
| excursions_gt1s_per_10min | 1.67 | 1.33 | **1.50** |
| gathers | 1 | 1 | **1** |
| goals_conceded | 1.33 | 1.33 | **1.33** |
| goals_conceded_gk_gt3m_off_line | 1 | 1.33 | **1.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.17 | 1.66 | **0.91** |
| hands.hold_mean_s | 0.50 | 1.66 | **1.08** |
| hands.holds | 0.67 | 1 | **0.83** |
| line_dist_at_conceded_shot_mean_m | 3.41 | 2.37 | **2.89** |
| line_dist_max_m | 7.41 | 7.83 | **7.62** |
| line_dist_mean_m | 4.59 | 4.55 | **4.57** |
| parries | 0.67 | 0.33 | **0.50** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.62 | 0.48 | **0.55** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 3.67 | 3.33 | **3.50** |
| rush_per_10min | 3.67 | 3.33 | **3.50** |
| saves | 1.33 | 1 | **1.17** |
| tips_over | 0 | 0.33 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.92 | 18.64 | **19.28** |
| attacking.anchor_dist_m.forward | 25.51 | 24.65 | **25.08** |
| attacking.anchor_dist_m.goalkeeper | 2.26 | 2.25 | **2.25** |
| attacking.anchor_dist_m.midfielder | 15.70 | 16.04 | **15.87** |
| attacking.anchor_dist_shape_m.defender | 16.22 | 15.13 | **15.67** |
| attacking.anchor_dist_shape_m.forward | 20.30 | 20.23 | **20.26** |
| attacking.anchor_dist_shape_m.midfielder | 9.25 | 10.55 | **9.90** |
| attacking.bbox_area_m2 | 1762.0 | 1733.7 | **1747.9** |
| attacking.bbox_depth_m | 39.55 | 37.91 | **38.73** |
| attacking.bbox_width_m | 43.41 | 44.39 | **43.90** |
| attacking.length_m | 39.55 | 37.91 | **38.73** |
| attacking.nearest_mate_mean_m | 11.60 | 11.59 | **11.60** |
| attacking.nearest_mate_p10_m | 5.66 | 5.66 | **5.66** |
| attacking.pct_of_open_play | 51.17 | 48.83 | **50** |
| attacking.stretch_m | 18.62 | 18.38 | **18.50** |
| attacking.width_m | 43.41 | 44.39 | **43.90** |
| defending.anchor_dist_m.defender | 17.63 | 17.56 | **17.59** |
| defending.anchor_dist_m.forward | 26.81 | 28.10 | **27.45** |
| defending.anchor_dist_m.goalkeeper | 2.49 | 2.51 | **2.50** |
| defending.anchor_dist_m.midfielder | 15.55 | 16.95 | **16.25** |
| defending.anchor_dist_shape_m.defender | 16.41 | 15.92 | **16.16** |
| defending.anchor_dist_shape_m.forward | 20.61 | 21.39 | **21.00** |
| defending.anchor_dist_shape_m.midfielder | 9.26 | 10.39 | **9.83** |
| defending.bbox_area_m2 | 1425.0 | 1365.4 | **1395.2** |
| defending.bbox_depth_m | 36.39 | 34.52 | **35.46** |
| defending.bbox_width_m | 37.78 | 37.72 | **37.75** |
| defending.length_m | 36.39 | 34.52 | **35.46** |
| defending.line_x_std_m | 5.75 | 4.90 | **5.33** |
| defending.line_x_variance_m2 | 57.20 | 44.30 | **50.75** |
| defending.nearest_mate_mean_m | 10.41 | 10.25 | **10.33** |
| defending.nearest_mate_p10_m | 5.64 | 5.35 | **5.50** |
| defending.pct_of_open_play | 48.83 | 51.17 | **50** |
| defending.pct_outfield_behind_ball | 70.34 | 69.04 | **69.69** |
| defending.stretch_m | 16.61 | 16.05 | **16.33** |
| defending.swarm2_pct | 2.18 | 2.33 | **2.25** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.78 | 37.72 | **37.75** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 26.67 | 28.33 | **27.50** |
| counterpress_pct | 62.96 | 54.64 | **58.80** |
| forward_recovery_speed_mps_0_5s | 6.85 | 6.78 | **6.81** |
| forward_sprint_share_0_5s | 64.14 | 63.28 | **63.71** |
| forward_sprint_share_0_5s_7mps | 55.34 | 54.75 | **55.04** |
| forwards_staying_high_mean | 1.60 | 1.33 | **1.47** |
| in_shape_at_turnover_pct | 61.12 | 50.76 | **55.94** |
| mid_recovery_speed_mps_0_5s | 6.26 | 6.31 | **6.28** |
| mid_sprint_share_0_5s | 56.79 | 56.78 | **56.79** |
| mid_sprint_share_0_5s_7mps | 44.58 | 45.68 | **45.13** |
| outfield_stamina_end_permille | 878.3 | 876.6 | **877.4** |
| pct_outfield_behind_ball_at_3s | 76.19 | 70.65 | **73.42** |
| pct_outfield_behind_ball_at_6s | 76.23 | 79.67 | **77.95** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 8.78 | 14.42 | **11.60** |
| time_to_shape_s | 0.72 | 1.22 | **0.97** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 11.08 | 22.61 | **16.84** |
| time_to_shape_static_s | 0.73 | 1.40 | **1.07** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 16.79 | 15.78 | **16.29** |
| cluster_pct | 7.24 | 8.17 | **7.71** |
| depth_m | 39.16 | 36.52 | **37.84** |
| forward_options_mean | 0.52 | 0.46 | **0.49** |
| nearest_option_dist_m | 13.19 | 12.64 | **12.92** |
| open_options_mean | 3.29 | 3.57 | **3.43** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 68.41 | 73.04 | **70.73** |
| passes_completed_tracked | 144.7 | 130 | **137.3** |
| release_pass_completed_pct | 65.71 | 38.33 | **52.02** |
| releases_per_10min | 4.33 | 4 | **4.17** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1 | 0 | **0.50** |
| ticks_with_le1_option_pct | 24.94 | 24.44 | **24.69** |
| width_m | 42.97 | 44.08 | **43.53** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.53 | 10.51 | **10.52** |
| accel_gt10_pct | 37.56 | 37.35 | **37.45** |
| accel_mean_mps2 | 10.50 | 10.48 | **10.49** |
| class_time_pct.0 | 6.52 | 6.41 | **6.47** |
| class_time_pct.1 | 3.05 | 3.17 | **3.11** |
| class_time_pct.2 | 70.78 | 72.10 | **71.44** |
| class_time_pct.3 | 19.66 | 18.32 | **18.99** |
| dspeed_max_mps_per_tick | 7.03 | 6.52 | **6.78** |
| heading_change_p95_deg_per_tick_gt3mps | 3.87 | 3.83 | **3.85** |
| heading_change_pct.0_10 | 98.65 | 98.64 | **98.64** |
| heading_change_pct.10_45 | 1.35 | 1.35 | **1.35** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0 | **0.00** |
| heading_sign_flips_per_player_min | 6.94 | 6.88 | **6.91** |
| lateral_accel_mean_mps2 | 6.43 | 6.35 | **6.39** |
| reversals_per_player_min | 0.01 | 0 | **0.00** |
| side_flips_by_class.0_per_player_min | 98.76 | 97.42 | **98.09** |
| side_flips_by_class.0_share_pct | 37.30 | 36.22 | **36.76** |
| side_flips_by_class.1_per_player_min | 37.10 | 37.37 | **37.24** |
| side_flips_by_class.1_share_pct | 6.55 | 6.87 | **6.71** |
| side_flips_by_class.2_per_player_min | 10.94 | 11.20 | **11.07** |
| side_flips_by_class.2_share_pct | 44.80 | 46.80 | **45.80** |
| side_flips_by_class.3_per_player_min | 9.92 | 9.56 | **9.74** |
| side_flips_by_class.3_share_pct | 11.35 | 10.11 | **10.73** |
| side_flips_cause.desired_per_player_min | 6.54 | 6.74 | **6.64** |
| side_flips_cause.filter_per_player_min | 8.90 | 8.83 | **8.86** |
| side_flips_cause.limiter_per_player_min | 0.93 | 0.86 | **0.90** |
| side_flips_cause.sampler_per_player_min | 0.90 | 0.83 | **0.87** |
| side_flips_per_player_min | 17.27 | 17.25 | **17.26** |
| side_flips_schmitt_per_player_min | 37.64 | 36.00 | **36.82** |
| side_flips_speed_ge3_per_player_min | 18.93 | 18.89 | **18.91** |
| side_flips_speed_lt3_per_player_min | 11.60 | 11.51 | **11.56** |
| speed_oscillation_pct | 3.64 | 3.75 | **3.69** |
| turn_rate_mean_deg_per_s | 82.76 | 81.90 | **82.33** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0 | 0 | **0** |
| any.depth_mean_m | 0 | 0 | **0** |
| any.events_per_min | 0 | 0 | **0** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0 | 0 | **0** |
| any.ticks_per_min | 0 | 0 | **0** |
| correction_vel_corrected_p50_mps | 0.32 | 0.33 | **0.32** |
| correction_vel_corrected_p99_mps | 12.58 | 12.63 | **12.61** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 13.63 | 13.31 | **13.47** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.03 | 0.03 | **0.03** |
| opponent.depth_max_m | 0 | 0 | **0** |
| opponent.depth_mean_m | 0 | 0 | **0** |
| opponent.events_per_min | 0 | 0 | **0** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0 | 0 | **0** |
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
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 0 | 0 | **0** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 40.18 | 40.68 | **40.43** |
| dual_chaser_pct_of_loose | 17.10 | 16.44 | **16.77** |
| dual_chaser_ticks_per_min | 413.1 | 396.5 | **404.8** |
| engagers3_pct_of_carrier_ticks | 0.32 | 0.19 | **0.25** |
| engagers3_ticks_per_min | 1.97 | 1.20 | **1.58** |
| mark_steal_per_defender_min | 0.10 | 0.24 | **0.17** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 25.67 | 24.33 | **25** |
| headers_clear | 0.67 | 1.67 | **1.17** |
| headers_pass | 23.67 | 22.33 | **23** |
| headers_shot | 1.33 | 0.33 | **0.83** |
| jumps_gk | 0.33 | 2 | **1.17** |
| jumps_outfield | 57 | 60.33 | **58.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 38.73 | 35.46 | 31-46 |
| width_m | 43.90 | 37.75 | 35-48 |
| stretch_m | 18.50 (outside) | 16.33 (outside) | 7-16 |
| nearest_mate_mean_m | 11.60 | 10.33 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.66 | 5.50 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 legendary vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `a9ed6737af7577e6` | |
| 2 | `a26a2e5b811651cf` | |
| 3 | `c172edfa67a9daec` | |

Match meta (mean over seeds): goals_total = 2.67, open_play_minutes = 10, open_play_pct_of_ticks = 96.24, shots_total = 4.67, ticks_simulated = 37407.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 2 | 0.67 | **1.33** |
| goals | 1 | 1.67 | **1.33** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 80.01 | 77.38 | **78.69** |
| possession_pct | 47.94 | 52.06 | **50** |
| shots | 1.33 | 3.33 | **2.33** |
| shots_on_target | 0.67 | 2.67 | **1.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 1.33 | 3.33 | **2.33** |
| goals_per_shot | 0.67 | 0.50 | **0.58** |
| mean_distance_m | 6.75 | 11.18 | **8.96** |
| outside_box_pct | 0 | 0 | **0** |
| penalties | 0 | 0.67 | **0.33** |
| per_10min | 1.33 | 3.33 | **2.33** |
| sot_pct | 50 | 77.78 | **63.89** |
| xg | 0.45 | 1.03 | **0.74** |
| xg_per_10min | 0.45 | 1.03 | **0.74** |
| xg_per_shot | 0.35 | 0.31 | **0.33** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 176 | 180 | **178** |
| clearances_per_10min | 5.33 | 3.33 | **4.33** |
| completion.ground_pct | 85.75 | 84.86 | **85.31** |
| completion.lofted_pct | 30.39 | 33.09 | **31.74** |
| completion.switch_pct | 0 | 0 | **0** |
| completion.through_pct | 95.92 | 91.94 | **93.93** |
| completion_pct | 75.69 | 74.11 | **74.90** |
| forward_share_pct | 60.47 | 56.77 | **58.62** |
| ground_share_pct | 43.10 | 45.73 | **44.41** |
| intercepted_pct | 19.51 | 21.39 | **20.45** |
| lofted_share_pct | 24.60 | 24.56 | **24.58** |
| mean_length_m | 15.65 | 15.69 | **15.67** |
| restart_passes_per_10min | 7.33 | 7.67 | **7.50** |
| switch_share_pct | 0.19 | 0.54 | **0.36** |
| through_share_pct | 32.31 | 29.71 | **31.01** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 25.33 | 25.67 | **25.50** |
| interceptions_per_10min | 38.67 | 34.33 | **36.50** |
| tackle_attempts_per_10min | 26.67 | 27.33 | **27** |
| tackle_success_pct | 58.34 | 75.79 | **67.07** |
| tackles_won_per_10min | 15.67 | 20.33 | **18** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.31 | 0.32 | **0.31** |
| closing_down_median_s | 0.03 | 0.02 | **0.03** |
| closing_down_unpressed_pct | 53.77 | 56.36 | **55.07** |
| pressure_share_pct | 30.30 | 24.63 | **27.46** |
| receptions_per_10min | 194 | 195.7 | **194.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 7.50 | 2.56 | **5.03** |
| goals_within_10s_per_10min | 0.67 | 0.33 | **0.50** |
| high_turnovers_won_per_10min | 9.33 | 14.33 | **11.83** |
| shot_pct_of_high_turnovers | 7.50 | 12.14 | **9.82** |
| shots_within_10s_per_10min | 0.67 | 1.67 | **1.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 1.67 | **1.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 2 | 0.67 | **1.33** |
| fouls.challenge_per_10min | 2 | 0.33 | **1.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.33 | **0.17** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 2 | 0.67 | **1.33** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0.67 | **0.33** |
| penalties_conceded | 0.67 | 0 | **0.33** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 18 | 22.67 | **20.33** |
| controlled_player_episodes_per_10min | 117.3 | 125.7 | **121.5** |
| episodes_per_10min | 165.3 | 165.3 | **165.3** |
| initiated_per_10min | 86.67 | 78.67 | **82.67** |
| off_ball_episodes_per_10min | 124.7 | 124.7 | **124.7** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 33.33 | NaN | **33.33** |
| catches | 0.67 | 0 | **0.33** |
| claims_non_save | 0.33 | 0.33 | **0.33** |
| dive.count | 2.33 | 0.33 | **1.33** |
| dive.down_max_ticks | 27 | 0 | **13.50** |
| dive.down_mean_ticks | 20.42 | 0 | **10.21** |
| dive.duration_max_ticks | 49.67 | 9 | **29.33** |
| dive.duration_mean_ticks | 39.67 | 27 | **33.33** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 8.33 | 33.33 | **20.83** |
| dive.live_ball_down.airborne_ticks_per_10min | 32.33 | 2.67 | **17.50** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 38 | 2.67 | **20.33** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 1.33 | 0 | **0.67** |
| dive.live_ball_down_ticks | 39.33 | 2.67 | **21** |
| dive.live_ball_down_ticks_per_10min | 39.33 | 2.67 | **21** |
| dive.per_10min | 2.33 | 0.33 | **1.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 77.17 | 63 | **70.08** |
| excursion_mean_s | 0.93 | 0.96 | **0.95** |
| excursions_gt1s_per_10min | 1.33 | 1.33 | **1.33** |
| gathers | 1 | 0.33 | **0.67** |
| goals_conceded | 1.67 | 1 | **1.33** |
| goals_conceded_gk_gt3m_off_line | 1 | 1 | **1** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.94 | 0.16 | **0.55** |
| hands.hold_mean_s | 1.88 | 0.47 | **1.17** |
| hands.holds | 1 | 0.33 | **0.67** |
| line_dist_at_conceded_shot_mean_m | 3.35 | 2.77 | **3.06** |
| line_dist_max_m | 7.54 | 7.20 | **7.37** |
| line_dist_mean_m | 4.59 | 4.64 | **4.62** |
| parries | 0.67 | 0 | **0.33** |
| parry_central_rest_pct | 0 | NaN | **0** |
| pct_outside_6yd | 0.92 | 0.47 | **0.69** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 6.33 | 2.33 | **4.33** |
| rush_per_10min | 6.33 | 2.33 | **4.33** |
| saves | 1.33 | 0 | **0.67** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 16.86 | 20.09 | **18.47** |
| attacking.anchor_dist_m.forward | 21.16 | 21.56 | **21.36** |
| attacking.anchor_dist_m.goalkeeper | 2.25 | 2.24 | **2.25** |
| attacking.anchor_dist_m.midfielder | 14.81 | 16.44 | **15.63** |
| attacking.anchor_dist_shape_m.defender | 14.66 | 15.62 | **15.14** |
| attacking.anchor_dist_shape_m.forward | 15.50 | 17.95 | **16.72** |
| attacking.anchor_dist_shape_m.midfielder | 9.13 | 11.49 | **10.31** |
| attacking.bbox_area_m2 | 1717.5 | 1794.4 | **1755.9** |
| attacking.bbox_depth_m | 38.88 | 39.05 | **38.96** |
| attacking.bbox_width_m | 42.99 | 44.67 | **43.83** |
| attacking.length_m | 38.88 | 39.05 | **38.96** |
| attacking.nearest_mate_mean_m | 11.59 | 11.71 | **11.65** |
| attacking.nearest_mate_p10_m | 5.74 | 5.68 | **5.71** |
| attacking.pct_of_open_play | 50.36 | 49.64 | **50** |
| attacking.stretch_m | 18.38 | 18.71 | **18.54** |
| attacking.width_m | 42.99 | 44.67 | **43.83** |
| defending.anchor_dist_m.defender | 16.28 | 18.58 | **17.43** |
| defending.anchor_dist_m.forward | 24.01 | 23.84 | **23.93** |
| defending.anchor_dist_m.goalkeeper | 2.54 | 2.49 | **2.52** |
| defending.anchor_dist_m.midfielder | 15.26 | 16.29 | **15.78** |
| defending.anchor_dist_shape_m.defender | 15.80 | 16.18 | **15.99** |
| defending.anchor_dist_shape_m.forward | 17.08 | 18.94 | **18.01** |
| defending.anchor_dist_shape_m.midfielder | 9.39 | 11.13 | **10.26** |
| defending.bbox_area_m2 | 1395.2 | 1406.5 | **1400.9** |
| defending.bbox_depth_m | 35.74 | 34.91 | **35.33** |
| defending.bbox_width_m | 37.72 | 38.66 | **38.19** |
| defending.length_m | 35.74 | 34.91 | **35.33** |
| defending.line_x_std_m | 5.47 | 5.18 | **5.32** |
| defending.line_x_variance_m2 | 51.55 | 45.04 | **48.29** |
| defending.nearest_mate_mean_m | 10.31 | 10.36 | **10.34** |
| defending.nearest_mate_p10_m | 5.15 | 5.60 | **5.38** |
| defending.pct_of_open_play | 49.64 | 50.36 | **50** |
| defending.pct_outfield_behind_ball | 69.21 | 71.60 | **70.40** |
| defending.stretch_m | 16.31 | 16.36 | **16.33** |
| defending.swarm2_pct | 3.81 | 1.94 | **2.88** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.72 | 38.66 | **38.19** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 30.67 | 32.33 | **31.50** |
| counterpress_pct | 63.05 | 54.86 | **58.95** |
| forward_recovery_speed_mps_0_5s | 6.84 | 6.91 | **6.87** |
| forward_sprint_share_0_5s | 65.40 | 64.97 | **65.18** |
| forward_sprint_share_0_5s_7mps | 55.74 | 56.11 | **55.92** |
| forwards_staying_high_mean | 1.61 | 1.86 | **1.73** |
| in_shape_at_turnover_pct | 58.17 | 67.69 | **62.93** |
| mid_recovery_speed_mps_0_5s | 6.30 | 6.24 | **6.27** |
| mid_sprint_share_0_5s | 58.73 | 55.94 | **57.33** |
| mid_sprint_share_0_5s_7mps | 46.18 | 43.98 | **45.08** |
| outfield_stamina_end_permille | 877.1 | 871.7 | **874.4** |
| pct_outfield_behind_ball_at_3s | 71.44 | 75.72 | **73.58** |
| pct_outfield_behind_ball_at_6s | 74.33 | 69 | **71.67** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 19.53 | 10.83 | **15.18** |
| time_to_shape_s | 0.83 | 0.77 | **0.80** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 28.17 | 15.63 | **21.90** |
| time_to_shape_static_s | 0.71 | 0.59 | **0.65** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 14.78 | 16.42 | **15.60** |
| cluster_pct | 6.34 | 7.05 | **6.70** |
| depth_m | 37.97 | 38.45 | **38.21** |
| forward_options_mean | 0.57 | 0.53 | **0.55** |
| nearest_option_dist_m | 13.21 | 13.05 | **13.13** |
| open_options_mean | 3.38 | 3.09 | **3.24** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 72.40 | 66.43 | **69.42** |
| passes_completed_tracked | 135.7 | 134.3 | **135** |
| release_pass_completed_pct | 75 | 50 | **62.50** |
| releases_per_10min | 3 | 2.67 | **2.83** |
| run_abandon_per_10min | 0.33 | 0.33 | **0.33** |
| runs_in_behind_per_10min | 0.33 | 0.67 | **0.50** |
| ticks_with_le1_option_pct | 23.13 | 30.08 | **26.60** |
| width_m | 42.37 | 44.09 | **43.23** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.66 | 10.52 | **10.59** |
| accel_gt10_pct | 38.11 | 37.45 | **37.78** |
| accel_mean_mps2 | 10.62 | 10.49 | **10.55** |
| class_time_pct.0 | 6.49 | 6.50 | **6.49** |
| class_time_pct.1 | 3.63 | 3.30 | **3.46** |
| class_time_pct.2 | 70.74 | 71.43 | **71.08** |
| class_time_pct.3 | 19.15 | 18.78 | **18.96** |
| dspeed_max_mps_per_tick | 6.77 | 6.38 | **6.57** |
| heading_change_p95_deg_per_tick_gt3mps | 3.86 | 3.86 | **3.86** |
| heading_change_pct.0_10 | 98.58 | 98.64 | **98.61** |
| heading_change_pct.10_45 | 1.42 | 1.36 | **1.39** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 7.19 | 6.86 | **7.03** |
| lateral_accel_mean_mps2 | 6.39 | 6.36 | **6.37** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 102.8 | 102.3 | **102.6** |
| side_flips_by_class.0_share_pct | 37.77 | 39.11 | **38.44** |
| side_flips_by_class.1_per_player_min | 36.73 | 35.62 | **36.17** |
| side_flips_by_class.1_share_pct | 7.53 | 6.89 | **7.21** |
| side_flips_by_class.2_per_player_min | 10.86 | 10.30 | **10.58** |
| side_flips_by_class.2_share_pct | 43.49 | 43.28 | **43.38** |
| side_flips_by_class.3_per_player_min | 10.30 | 9.68 | **9.99** |
| side_flips_by_class.3_share_pct | 11.20 | 10.72 | **10.96** |
| side_flips_cause.desired_per_player_min | 6.83 | 6.50 | **6.66** |
| side_flips_cause.filter_per_player_min | 8.99 | 8.79 | **8.89** |
| side_flips_cause.limiter_per_player_min | 0.94 | 0.90 | **0.92** |
| side_flips_cause.sampler_per_player_min | 0.90 | 0.82 | **0.86** |
| side_flips_per_player_min | 17.66 | 17.00 | **17.33** |
| side_flips_schmitt_per_player_min | 37.01 | 35.99 | **36.50** |
| side_flips_speed_ge3_per_player_min | 19.47 | 18.80 | **19.14** |
| side_flips_speed_lt3_per_player_min | 11.40 | 10.81 | **11.11** |
| speed_oscillation_pct | 3.69 | 3.71 | **3.70** |
| turn_rate_mean_deg_per_s | 83.04 | 81.63 | **82.34** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.00 | 0.00 | **0.00** |
| any.depth_mean_m | 0.00 | 0.00 | **0.00** |
| any.events_per_min | 0.07 | 0.07 | **0.07** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0 | 0 | **0** |
| any.ticks_per_min | 0.07 | 0.07 | **0.07** |
| correction_vel_corrected_p50_mps | 0.32 | 0.32 | **0.32** |
| correction_vel_corrected_p99_mps | 12.50 | 12.16 | **12.33** |
| correction_vel_corrected_pct | 0.07 | 0.07 | **0.07** |
| correction_vel_max_mps | 13.03 | 13.39 | **13.21** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.04 | 0.04 | **0.04** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.07 | 0.07 | **0.07** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.07 | 0.07 | **0.07** |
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
| depth.carrier_episode_mean_ticks | 1.50 | 1.50 | **1.50** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 0.21 | 0.21 | **0.21** |
| depth.mean_cm | 0.41 | 0.41 | **0.41** |
| depth.onset_closing_speed_mean_mps | 4.86 | 4.86 | **4.86** |
| depth.onset_closing_speed_shallow_mean_mps | 4.86 | 4.86 | **4.86** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 40.02 | 41.56 | **40.79** |
| dual_chaser_pct_of_loose | 17.09 | 16.65 | **16.87** |
| dual_chaser_ticks_per_min | 421.3 | 409.6 | **415.5** |
| engagers3_pct_of_carrier_ticks | 0.29 | 0 | **0.14** |
| engagers3_ticks_per_min | 1.80 | 0 | **0.90** |
| mark_steal_per_defender_min | 0.14 | 0.09 | **0.11** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 25 | 24.33 | **24.67** |
| headers_clear | 0 | 0.33 | **0.17** |
| headers_pass | 25 | 23.33 | **24.17** |
| headers_shot | 0 | 0.67 | **0.33** |
| jumps_gk | 2 | 0.33 | **1.17** |
| jumps_outfield | 57 | 57.67 | **57.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 38.96 | 35.33 | 31-46 |
| width_m | 43.83 | 38.19 | 35-48 |
| stretch_m | 18.54 (outside) | 16.33 (outside) | 7-16 |
| nearest_mate_mean_m | 11.65 | 10.34 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.71 | 5.38 | none published (in-possession mean near 9-10 m, estimate) |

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
- **coord.cruise_over72_pct**: Over outfielder-ticks of eligible players (not the ball carrier, more than 8 m from the ball, and not one of the side's two outfielders closest to the ball, ties by slot): % with speed > 0.72 * top speed. Top speed approximates the sim's step_all_players at full stamina with full sprint throttle and no carrier/jockey/direction penalty: (5.45 + 0.026 * pace) m/s * 1.220 (every format, avoidance::MAX_SPRINT_BONUS_PM); stamina, the facing-alignment scale and run boosts are ignored, so a tired player's real top speed is lower than assumed (the metric is a lower bound on violations).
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
- **general.autopilot**: Round 4. --home-controller / --away-controller autopilot sets that side to SideController::Human and, before every tick, feeds it psfc_sim::ai::suggest_cpu_input(sim.state(), side, difficulty) (the side-effect-free CPU input, computed from the state after the previous tick, i.e. one tick of input latency; the other side's frame is idle and ignored). This drives the human-side paths (auto-switch, controlled player, teammate contain) that CPU-vs-CPU never runs; the frame is tagged RESERVED_VIRTUAL_USER_FLAG, so the controlled player's movement intent is the virtual user's (AI command filter, full avoidance), as on a CPU side, while a person's stick is never filtered. Config ids/labels name such a side 'autopilot-<difficulty>'; CPU-only ids are unchanged. Final hashes are deterministic: the unit test autopilot_match_is_deterministic runs the same autopilot config twice and asserts identical state_hash.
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
- **ref.blue_cards / keeper_8s**: MatchEventType::BlueCard events (EA FC Rush sin bins) received by this side, and MatchEventType::KeeperEightSeconds events whose team is this side (its keeper held the ball over 8 s; the corner goes to the opponents), per match.
- **ref.fouls / ref.fouls_per_10min**: Round 6. MatchEventType::Foul events whose team is this side (the offending side), per match and per 10 open-play minutes. Counts every Foul event (match.fouls counts PlayerMatchStats.fouls_committed, which the sim increments only for challenge fouls).
- **ref.fouls.<kind>_per_10min**: Round 6. Foul events by kind (foul_kind in analytics.rs): from the referee's call on the event when it has one (MatchEvent::call.offence): challenge (tackle, sliding tackle, charge, challenge on a keeper holding the ball), holding_pushing (holding, sustained push), impeding (impeding with or without contact); otherwise from the detail text: double_touch (restart double-touch infringement), challenge ('Foul by ...' without a call), other.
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

