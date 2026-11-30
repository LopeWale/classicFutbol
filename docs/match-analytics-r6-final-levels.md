# Match analytics

Preset: `levels`

## Level distinctness: 11v11 CPU vs CPU, same level both sides (10 min x 3 seeds from 1)

No two levels play an identical match.

Distinguishable signature metrics (|legendary - amateur| >= 2 standard errors of the seed-to-seed noise): **16 of 24**.

Adjacent levels, signature metrics that differ by >= 2 standard errors of the two levels' seed noise: amateur -> semi_pro: **13**, semi_pro -> professional: **8**, professional -> world_class: **6**, world_class -> legendary: **4**.

| metric | amateur | semi_pro | professional | world_class | legendary | trend | top - bottom | seed SD | z | distinct | adjacent-step z |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|---|
| def.tackle_attempts_per_10min | 2.50 | 12.83 | 19.67 | 18.32 | 19.50 | non-monotone | +17.00 | 2.98 | +7.0 | **yes** | **+3.7** / **+2.1** / -0.8 / +0.6 |
| def.tackles_won_per_10min | 2.00 | 7.83 | 10.83 | 12.82 | 12.33 | non-monotone | +10.33 | 2.80 | +4.5 | **yes** | **+2.2** / +1.0 / +1.1 / -0.2 |
| def.interceptions_per_10min | 22.99 | 29.33 | 37.17 | 33.30 | 34.50 | non-monotone | +11.51 | 4.78 | +3.0 | **yes** | **+3.8** / **+2.4** / -1.0 / +0.2 |
| press.closing_down_mean_s | 0.46 | 0.36 | 0.28 | 0.46 | 0.25 | non-monotone | -0.20 | 0.06 | -4.4 | **yes** | -1.6 / -1.6 / **+4.5** / **-5.5** |
| press.closing_down_median_s | 0.14 | 0.03 | 0.01 | 0.04 | 0.01 | non-monotone | -0.13 | 0.03 | -4.9 | **yes** | **-2.8** / -1.2 / **+2.3** / **-2.9** |
| press.closing_down_unpressed_pct | 56.79 | 53.37 | 49.79 | 56.17 | 59.31 | non-monotone | +2.52 | 3.21 | +1.0 | no | -1.0 / -1.2 / **+4.9** / +1.7 |
| press.pressure_share_pct | 30.96 | 27.97 | 32.62 | 19.86 | 24.69 | non-monotone | -6.27 | 2.37 | -3.2 | **yes** | **-2.3** / **+2.6** / **-7.6** / +2.0 |
| pass.attempts_per_10min | 130.0 | 154.3 | 163.3 | 164.9 | 175.5 | increasing | +45.54 | 8.66 | +6.4 | **yes** | **+4.2** / +1.4 / +0.2 / +1.2 |
| pass.through_share_pct | 21.29 | 40.07 | 35.55 | 29.94 | 34.15 | non-monotone | +12.86 | 2.68 | +5.9 | **yes** | **+9.5** / -1.5 / **-2.2** / **+2.6** |
| pass.lofted_share_pct | 14.97 | 24.49 | 24.97 | 25.79 | 24.43 | non-monotone | +9.46 | 3.12 | +3.7 | **yes** | **+4.3** / +0.1 / +0.3 / -0.7 |
| pass.switch_share_pct | 0.13 | 0.43 | 0.29 | 0.62 | 0.41 | non-monotone | +0.28 | 0.27 | +1.3 | no | +1.2 / -0.6 / +1.6 / -0.9 |
| pass.forward_share_pct | 72.25 | 68.31 | 62.54 | 59.86 | 61.75 | non-monotone | -10.50 | 2.84 | -4.5 | **yes** | -1.3 / **-2.7** / -1.3 / **+2.3** |
| pass.mean_length_m | 15.33 | 16.18 | 15.44 | 15.84 | 15.94 | non-monotone | +0.61 | 0.43 | +1.7 | no | **+2.8** / **-2.8** / +1.2 / +0.2 |
| pass.completion_pct | 78.72 | 77.00 | 74.21 | 74.38 | 76.26 | non-monotone | -2.45 | 2.37 | -1.3 | no | -1.5 / -1.2 / +0.1 / +1.2 |
| shot.per_10min | 7.83 | 6.50 | 7.83 | 5.50 | 4.67 | non-monotone | -3.16 | 1.60 | -2.4 | **yes** | -0.9 / +1.1 / **-3.0** / -0.7 |
| shot.sot_pct | 43.96 | 40.05 | 45 | 60.79 | 51.11 | non-monotone | +7.15 | 18.77 | +0.5 | no | -0.3 / +0.3 / +0.9 / -0.5 |
| shot.xg_per_shot | 0.18 | 0.23 | 0.21 | 0.19 | 0.19 | non-monotone | +0.01 | 0.05 | +0.1 | no | +0.8 / -0.4 / -0.8 / +0.0 |
| shot.goals_per_shot | 0.16 | 0.29 | 0.15 | 0.17 | 0.36 | non-monotone | +0.20 | 0.13 | +1.9 | no | **+3.1** / **-2.3** / +0.3 / +1.3 |
| punish.high_turnovers_won_per_10min | 5.50 | 9.67 | 14.33 | 13.15 | 12.33 | non-monotone | +6.83 | 2.90 | +2.9 | **yes** | +1.8 / **+2.1** / -0.4 / -0.3 |
| punish.shot_pct_of_high_turnovers | 39.22 | 17.73 | 24.66 | 25.47 | 20.18 | non-monotone | -19.04 | 10.03 | -2.3 | **yes** | **-3.4** / +0.8 / +0.1 / -0.6 |
| trans.counterpress_pct | 35.24 | 53.32 | 62.53 | 55.93 | 59.41 | non-monotone | +24.16 | 8.46 | +3.5 | **yes** | **+3.2** / **+3.8** / -1.2 / +0.4 |
| ref.fouls_per_10min | 1.00 | 1.17 | 1 | 1.83 | 2.50 | non-monotone | +1.50 | 0.73 | +2.5 | **yes** | +0.4 / -0.4 / +1.2 / +0.9 |
| contact.episodes_per_10min | 102.3 | 137.3 | 133.3 | 128.6 | 134.3 | non-monotone | +32.03 | 16.70 | +2.3 | **yes** | **+2.3** / -0.2 / -0.3 / +0.7 |
| match.goals | 1.33 | 1.83 | 1.17 | 0.83 | 1.17 | non-monotone | -0.17 | 0.62 | -0.3 | no | +0.7 / -1.0 / -0.9 / +1.4 |

## Level distinctness: 5v5 CPU vs CPU, same level both sides (10 min x 3 seeds from 1)

No two levels play an identical match.

Distinguishable signature metrics (|legendary - amateur| >= 2 standard errors of the seed-to-seed noise): **15 of 24**.

Adjacent levels, signature metrics that differ by >= 2 standard errors of the two levels' seed noise: amateur -> semi_pro: **10**, semi_pro -> professional: **7**, professional -> world_class: **4**, world_class -> legendary: **1**.

| metric | amateur | semi_pro | professional | world_class | legendary | trend | top - bottom | seed SD | z | distinct | adjacent-step z |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|---|
| def.tackle_attempts_per_10min | 4 | 25.30 | 31.50 | 35.45 | 32.28 | non-monotone | +28.28 | 3.47 | +10.0 | **yes** | **+12.0** / **+3.3** / +1.0 / -0.8 |
| def.tackles_won_per_10min | 2.67 | 9.82 | 16.33 | 22.13 | 20.47 | non-monotone | +17.80 | 3.65 | +6.0 | **yes** | **+3.8** / **+3.2** / +1.5 / -0.4 |
| def.interceptions_per_10min | 16.50 | 20.47 | 22.17 | 19.48 | 19.14 | non-monotone | +2.64 | 2.47 | +1.3 | no | +2.0 / +1.0 / -1.4 / -0.1 |
| press.closing_down_mean_s | 0.39 | 0.34 | 0.32 | 0.32 | 0.33 | non-monotone | -0.06 | 0.04 | -1.7 | no | -1.2 / -0.9 / -0.0 / +0.2 |
| press.closing_down_median_s | 0.16 | 0.14 | 0.08 | 0.08 | 0.06 | decreasing (with ties) | -0.10 | 0.02 | -5.9 | **yes** | -1.2 / **-4.4** / +0.0 / -0.8 |
| press.closing_down_unpressed_pct | 41.33 | 42.91 | 39.85 | 44.35 | 48.58 | non-monotone | +7.25 | 3.17 | +2.8 | **yes** | +0.5 / -1.2 / +1.6 / +1.8 |
| press.pressure_share_pct | 37.32 | 39.15 | 35.60 | 31.14 | 28.35 | non-monotone | -8.96 | 3.45 | -3.2 | **yes** | +0.5 / -1.0 / -1.7 / -1.7 |
| pass.attempts_per_10min | 133 | 173.1 | 181.0 | 194.8 | 200.7 | increasing | +67.70 | 8.04 | +10.3 | **yes** | **+6.3** / +1.5 / **+3.0** / +0.8 |
| pass.through_share_pct | 18.93 | 34.96 | 39.09 | 34.69 | 35.87 | non-monotone | +16.94 | 2.26 | +9.2 | **yes** | **+8.0** / +1.8 / **-3.4** / +0.7 |
| pass.lofted_share_pct | 9.77 | 10.66 | 12.61 | 9.57 | 9.06 | non-monotone | -0.71 | 1.81 | -0.5 | no | +0.5 / +1.1 / -1.9 / -0.4 |
| pass.switch_share_pct | 2.63 | 1.55 | 2.97 | 1.98 | 2.09 | non-monotone | -0.53 | 0.95 | -0.7 | no | -1.6 / **+2.2** / -1.0 / +0.1 |
| pass.forward_share_pct | 58.71 | 54.20 | 54.82 | 52.25 | 53.95 | non-monotone | -4.76 | 2.09 | -2.8 | **yes** | **-2.3** / +0.5 / **-4.2** / +0.9 |
| pass.mean_length_m | 12.53 | 11.72 | 12.05 | 11.41 | 11.51 | non-monotone | -1.02 | 0.39 | -3.2 | **yes** | -1.8 / +1.4 / **-3.0** / +0.7 |
| pass.completion_pct | 84.12 | 84.47 | 84.55 | 86.91 | 87.92 | increasing | +3.79 | 2.09 | +2.2 | **yes** | +0.2 / +0.1 / +1.5 / +0.5 |
| shot.per_10min | 18.67 | 18.81 | 18.33 | 17.48 | 15.82 | non-monotone | -2.85 | 2.05 | -1.7 | no | +0.1 / -0.3 / -0.6 / -1.0 |
| shot.sot_pct | 36.11 | 47.94 | 51.32 | 46.32 | 53.02 | non-monotone | +16.91 | 7.22 | +2.9 | **yes** | **+2.1** / +0.5 / -0.7 / +1.0 |
| shot.xg_per_shot | 0.16 | 0.23 | 0.22 | 0.21 | 0.23 | non-monotone | +0.07 | 0.02 | +4.3 | **yes** | **+3.0** / -0.5 / -0.5 / +1.9 |
| shot.goals_per_shot | 0.09 | 0.27 | 0.14 | 0.20 | 0.20 | non-monotone | +0.11 | 0.08 | +1.8 | no | **+7.0** / **-3.0** / +0.8 / +0.0 |
| punish.high_turnovers_won_per_10min | 7.67 | 9.82 | 11.50 | 12.48 | 12.15 | non-monotone | +4.48 | 1.90 | +2.9 | **yes** | +1.3 / +1.2 / +0.6 / -0.2 |
| punish.shot_pct_of_high_turnovers | 60.42 | 64.07 | 38.05 | 44.41 | 52.01 | non-monotone | -8.41 | 13.77 | -0.7 | no | +0.3 / **-2.8** / +0.5 / +0.7 |
| trans.counterpress_pct | 32.23 | 47.06 | 52.79 | 55.76 | 56.17 | increasing | +23.94 | 5.35 | +5.5 | **yes** | **+2.7** / +1.8 / +0.8 / +0.1 |
| ref.fouls_per_10min | 0.33 | 0.17 | 1.00 | 1.50 | 2 | non-monotone | +1.67 | 0.99 | +2.1 | **yes** | -0.7 / +1.6 / +0.7 / +0.4 |
| contact.episodes_per_10min | 112 | 116.8 | 132.3 | 130.2 | 116.8 | non-monotone | +4.84 | 12.13 | +0.5 | no | +0.4 / +1.1 / -0.2 / **-2.7** |
| match.goals | 2 | 5 | 2.67 | 3.83 | 3 | non-monotone | +1.00 | 1.24 | +1.0 | no | **+4.6** / **-2.5** / +0.9 / -0.7 |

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
| 5v5_amateur_vs_amateur_10min_3x1 | 14.67 **high** / 22.67 **high** | 27.42 **low** / 44.79 | 0 **low** / 0.67 | 0 **low** / 0 **low** | 0 / 0 | 84.02 / 84.22 |
| 5v5_semi_pro_vs_semi_pro_10min_3x1 | 22 **high** / 15.67 **high** | 51.28 **high** / 44.60 | 0.33 / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 86.10 / 82.84 |
| 5v5_professional_vs_professional_10min_3x1 | 19.33 **high** / 17.33 **high** | 55.92 **high** / 46.73 | 1.33 / 0.67 | 0.67 **high** / 0 **low** | 0 / 0 | 85.38 / 83.72 |
| 5v5_world_class_vs_world_class_10min_3x1 | 16 **high** / 19 **high** | 48.41 / 44.22 | 1.33 / 1.67 | 0 **low** / 0.67 **high** | 0 / 0 | 85.63 / 88.20 |
| 5v5_legendary_vs_legendary_10min_3x1 | 16.33 **high** / 15.33 **high** | 55.21 **high** / 50.82 **high** | 1.67 / 2.33 **high** | 0 **low** / 0.67 **high** | 0 / 0 | 87.75 / 88.08 |
| 11v11_amateur_vs_amateur_10min_3x1 | 7.33 **high** / 8.33 **high** | 47.78 / 40.15 **low** | 1.33 / 0.67 | 0.33 / 0.33 | 0 / 0 | 80.40 / 77.03 **low** |
| 11v11_semi_pro_vs_semi_pro_10min_3x1 | 6.33 / 6.67 | 43.92 **low** / 36.19 **low** | 2 / 0.33 | 0.33 / 0 **low** | 0 / 0 | 77.76 **low** / 76.24 **low** |
| 11v11_professional_vs_professional_10min_3x1 | 8.67 **high** / 7 | 44.44 **low** / 45.56 | 1.67 / 0.33 | 0 **low** / 0 **low** | 0 / 0 | 74.77 **low** / 73.64 **low** |
| 11v11_world_class_vs_world_class_10min_3x1 | 5.33 / 5.67 | 75.56 **high** / 46.03 | 2.33 **high** / 1.33 | 0.33 / 0 **low** | 0 / 0 | 75.97 **low** / 72.80 **low** |
| 11v11_legendary_vs_legendary_10min_3x1 | 4 / 5.33 | 68.89 **high** / 33.33 **low** | 1.33 / 3.67 **high** | 0.33 / 0 **low** | 0 / 0 | 78.13 / 74.39 **low** |

## 5v5 amateur vs amateur (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `44d0044a04a0315b` | |
| 2 | `65aacf33fb88dc79` | |
| 3 | `f5799d6d327af545` | |

Match meta (mean over seeds): goals_total = 4, open_play_minutes = 10, open_play_pct_of_ticks = 93.50, shots_total = 37.33, ticks_simulated = 38505.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0.67 | **0.33** |
| goals | 1.33 | 2.67 | **2** |
| offsides | 0.67 | 0.67 | **0.67** |
| passes_completed_pct | 88.27 | 87.60 | **87.94** |
| possession_pct | 50.57 | 49.43 | **50** |
| shots | 14.67 | 22.67 | **18.67** |
| shots_on_target | 4 | 10 | **7** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 14.67 | 22.67 | **18.67** |
| goals_per_shot | 0.09 | 0.09 | **0.09** |
| mean_distance_m | 12.56 | 11.49 | **12.02** |
| outside_box_pct | 54.60 | 43.06 | **48.83** |
| penalties | 0 | 0 | **0** |
| per_10min | 14.67 | 22.67 | **18.67** |
| sot_pct | 27.42 | 44.79 | **36.11** |
| xg | 2.22 | 4.09 | **3.16** |
| xg_per_10min | 2.22 | 4.09 | **3.16** |
| xg_per_shot | 0.15 | 0.18 | **0.16** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 141 | 125 | **133** |
| clearances_per_10min | 6 | 2.33 | **4.17** |
| completion.ground_pct | 87.20 | 88.54 | **87.87** |
| completion.lofted_pct | 50.65 | 45.13 | **47.89** |
| completion.switch_pct | 41.67 | 32.50 | **37.08** |
| completion.through_pct | 90.89 | 87.15 | **89.02** |
| completion_pct | 84.02 | 84.22 | **84.12** |
| forward_share_pct | 60.53 | 56.90 | **58.71** |
| ground_share_pct | 71.70 | 70.90 | **71.30** |
| intercepted_pct | 12.89 | 11.77 | **12.33** |
| lofted_share_pct | 10.72 | 8.82 | **9.77** |
| mean_length_m | 12.49 | 12.57 | **12.53** |
| restart_passes_per_10min | 17.33 | 16.33 | **16.83** |
| switch_share_pct | 2.85 | 2.40 | **2.63** |
| through_share_pct | 17.58 | 20.28 | **18.93** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 13 | 15 | **14** |
| interceptions_per_10min | 14.67 | 18.33 | **16.50** |
| tackle_attempts_per_10min | 3.67 | 4.33 | **4** |
| tackle_success_pct | 63.89 | 61.90 | **62.90** |
| tackles_won_per_10min | 2.33 | 3 | **2.67** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.40 | 0.37 | **0.39** |
| closing_down_median_s | 0.19 | 0.14 | **0.16** |
| closing_down_unpressed_pct | 40.61 | 42.05 | **41.33** |
| pressure_share_pct | 36.49 | 38.14 | **37.32** |
| receptions_per_10min | 145 | 157.7 | **151.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 5.56 | 8.61 | **7.08** |
| goals_within_10s_per_10min | 0.33 | 1 | **0.67** |
| high_turnovers_won_per_10min | 5.33 | 10 | **7.67** |
| shot_pct_of_high_turnovers | 63.49 | 57.34 | **60.42** |
| shots_within_10s_per_10min | 3 | 6.67 | **4.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 0 | **0.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0 | 0.67 | **0.33** |
| fouls.challenge_per_10min | 0 | 0.67 | **0.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0 | 0.67 | **0.33** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 8 | 9.67 | **8.83** |
| controlled_player_episodes_per_10min | 77.67 | 84.67 | **81.17** |
| episodes_per_10min | 112 | 112 | **112** |
| initiated_per_10min | 55 | 57 | **56** |
| off_ball_episodes_per_10min | 94.33 | 94.33 | **94.33** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 20.83 | 48.33 | **34.58** |
| catches | 1.67 | 1.67 | **1.67** |
| claims_non_save | 2.67 | 0.33 | **1.50** |
| dive.count | 11.33 | 5 | **8.17** |
| dive.down_max_ticks | 46 | 36 | **41** |
| dive.down_mean_ticks | 19.99 | 23.76 | **21.88** |
| dive.duration_max_ticks | 68.67 | 49.67 | **59.17** |
| dive.duration_mean_ticks | 30.84 | 33.24 | **32.04** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.67 | 0 | **0.33** |
| dive.in_goal_scored_pct | 11.11 | 9.52 | **10.32** |
| dive.live_ball_down.airborne_ticks_per_10min | 145 | 55 | **100** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 159.7 | 62.33 | **111** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 33.33 | 3.33 | **18.33** |
| dive.live_ball_down_ticks | 193 | 65.67 | **129.3** |
| dive.live_ball_down_ticks_per_10min | 193 | 65.67 | **129.3** |
| dive.per_10min | 11.33 | 5 | **8.17** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 60.87 | 64.62 | **62.74** |
| excursion_mean_s | 0.43 | 0 | **0.21** |
| excursions_gt1s_per_10min | 0.33 | 0 | **0.17** |
| gathers | 4.33 | 2 | **3.17** |
| goals_conceded | 2.67 | 1.33 | **2** |
| goals_conceded_gk_gt3m_off_line | 2 | 1 | **1.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.52 | 1.71 | **1.61** |
| hands.hold_mean_s | 1.54 | 1.48 | **1.51** |
| hands.holds | 2 | 1.67 | **1.83** |
| line_dist_at_conceded_shot_mean_m | 2.25 | 3.26 | **2.76** |
| line_dist_max_m | 6.72 | 4.95 | **5.84** |
| line_dist_mean_m | 3.01 | 3.04 | **3.02** |
| parries | 7.67 | 1.67 | **4.67** |
| parry_central_rest_pct | 2.38 | 0 | **1.19** |
| pct_outside_6yd | 0.07 | 0 | **0.04** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.33 | 0 | **0.17** |
| rush_per_10min | 0.33 | 0 | **0.17** |
| saves | 10 | 3.67 | **6.83** |
| tips_over | 0.67 | 0.33 | **0.50** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 6.93 | 6.80 | **6.87** |
| attacking.anchor_dist_m.forward | 13.68 | 12.28 | **12.98** |
| attacking.anchor_dist_m.goalkeeper | 1.22 | 1.17 | **1.19** |
| attacking.anchor_dist_m.midfielder | 15.16 | 13.86 | **14.51** |
| attacking.anchor_dist_shape_m.defender | 6.22 | 6.50 | **6.36** |
| attacking.anchor_dist_shape_m.forward | 9.55 | 8.96 | **9.26** |
| attacking.anchor_dist_shape_m.midfielder | 10.08 | 8.09 | **9.08** |
| attacking.bbox_area_m2 | 392.1 | 408.4 | **400.3** |
| attacking.bbox_depth_m | 21.69 | 23.10 | **22.39** |
| attacking.bbox_width_m | 17.94 | 17.73 | **17.84** |
| attacking.length_m | 21.69 | 23.10 | **22.39** |
| attacking.nearest_mate_mean_m | 11.48 | 11.78 | **11.63** |
| attacking.nearest_mate_p10_m | 4.17 | 4.40 | **4.28** |
| attacking.pct_of_open_play | 51.14 | 48.86 | **50** |
| attacking.stretch_m | 10.45 | 10.83 | **10.64** |
| attacking.width_m | 17.94 | 17.73 | **17.84** |
| defending.anchor_dist_m.defender | 6.96 | 7.56 | **7.26** |
| defending.anchor_dist_m.forward | 15.38 | 14.17 | **14.77** |
| defending.anchor_dist_m.goalkeeper | 1.38 | 1.36 | **1.37** |
| defending.anchor_dist_m.midfielder | 12.96 | 11.65 | **12.31** |
| defending.anchor_dist_shape_m.defender | 8.19 | 8.51 | **8.35** |
| defending.anchor_dist_shape_m.forward | 9.00 | 8.45 | **8.73** |
| defending.anchor_dist_shape_m.midfielder | 7.58 | 6.42 | **7.00** |
| defending.bbox_area_m2 | 321.5 | 340.4 | **330.9** |
| defending.bbox_depth_m | 17.37 | 18.33 | **17.85** |
| defending.bbox_width_m | 17.67 | 17.85 | **17.76** |
| defending.length_m | 17.37 | 18.33 | **17.85** |
| defending.line_x_std_m | 5.32 | 5.11 | **5.21** |
| defending.line_x_variance_m2 | 45.58 | 43.19 | **44.39** |
| defending.nearest_mate_mean_m | 10.60 | 11.00 | **10.80** |
| defending.nearest_mate_p10_m | 4.76 | 5.04 | **4.90** |
| defending.pct_of_open_play | 48.86 | 51.14 | **50** |
| defending.pct_outfield_behind_ball | 65.85 | 72.51 | **69.18** |
| defending.stretch_m | 9.12 | 9.42 | **9.27** |
| defending.swarm2_pct | 0.62 | 0.38 | **0.50** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 17.67 | 17.85 | **17.76** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 19 | 17.33 | **18.17** |
| counterpress_pct | 33.64 | 30.82 | **32.23** |
| forward_recovery_speed_mps_0_5s | 6.58 | 6.60 | **6.59** |
| forward_sprint_share_0_5s | 61.54 | 62.67 | **62.10** |
| forward_sprint_share_0_5s_7mps | 51.44 | 53.10 | **52.27** |
| forwards_staying_high_mean | 0.87 | 0.58 | **0.72** |
| in_shape_at_turnover_pct | 28.35 | 41.12 | **34.74** |
| mid_recovery_speed_mps_0_5s | 6.38 | 6.40 | **6.39** |
| mid_sprint_share_0_5s | 58.18 | 60.16 | **59.17** |
| mid_sprint_share_0_5s_7mps | 48.15 | 51.26 | **49.71** |
| outfield_stamina_end_permille | 984.3 | 995.6 | **990.0** |
| pct_outfield_behind_ball_at_3s | 61.81 | 70.12 | **65.96** |
| pct_outfield_behind_ball_at_6s | 64.58 | 79.30 | **71.94** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 15.80 | 4.55 | **10.17** |
| time_to_shape_s | 1.32 | 1.12 | **1.22** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 32.42 | 18.67 | **25.55** |
| time_to_shape_static_s | 1.26 | 1.19 | **1.23** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.27 | 20.25 | **20.26** |
| cluster_pct | 3.33 | 1.00 | **2.16** |
| depth_m | 22.87 | 23.92 | **23.40** |
| forward_options_mean | 0.31 | 0.24 | **0.27** |
| nearest_option_dist_m | 12.71 | 12.50 | **12.61** |
| open_options_mean | 1.23 | 1.22 | **1.23** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 60.01 | 58.31 | **59.16** |
| passes_completed_tracked | 116 | 103.7 | **109.8** |
| release_pass_completed_pct | 92.59 | 86.04 | **89.32** |
| releases_per_10min | 5.33 | 8.33 | **6.83** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 2.67 | 1.67 | **2.17** |
| ticks_with_le1_option_pct | 57.66 | 57.66 | **57.66** |
| width_m | 17.65 | 17.42 | **17.53** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.15 | 13.07 | **13.11** |
| accel_gt10_pct | 44.64 | 43.94 | **44.29** |
| accel_mean_mps2 | 13.14 | 13.06 | **13.10** |
| class_time_pct.0 | 12.28 | 12.13 | **12.20** |
| class_time_pct.1 | 7.05 | 7.22 | **7.14** |
| class_time_pct.2 | 61.96 | 61.82 | **61.89** |
| class_time_pct.3 | 18.72 | 18.82 | **18.77** |
| dspeed_max_mps_per_tick | 6.30 | 6.45 | **6.38** |
| heading_change_p95_deg_per_tick_gt3mps | 4.84 | 4.86 | **4.85** |
| heading_change_pct.0_10 | 97.63 | 97.64 | **97.63** |
| heading_change_pct.10_45 | 2.36 | 2.35 | **2.35** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0 | **0.00** |
| heading_sign_flips_per_player_min | 10.09 | 9.80 | **9.94** |
| lateral_accel_mean_mps2 | 8.38 | 8.53 | **8.45** |
| reversals_per_player_min | 0.01 | 0 | **0.00** |
| side_flips_by_class.0_per_player_min | 92.94 | 86.13 | **89.53** |
| side_flips_by_class.0_share_pct | 43.68 | 41.23 | **42.46** |
| side_flips_by_class.1_per_player_min | 23.28 | 26.68 | **24.98** |
| side_flips_by_class.1_share_pct | 6.29 | 7.59 | **6.94** |
| side_flips_by_class.2_per_player_min | 17.30 | 16.99 | **17.14** |
| side_flips_by_class.2_share_pct | 40.91 | 41.53 | **41.22** |
| side_flips_by_class.3_per_player_min | 12.73 | 12.92 | **12.82** |
| side_flips_by_class.3_share_pct | 9.12 | 9.65 | **9.38** |
| side_flips_cause.desired_per_player_min | 11.00 | 10.16 | **10.58** |
| side_flips_cause.filter_per_player_min | 12.26 | 12.25 | **12.26** |
| side_flips_cause.limiter_per_player_min | 1.50 | 1.55 | **1.52** |
| side_flips_cause.sampler_per_player_min | 1.37 | 1.33 | **1.35** |
| side_flips_per_player_min | 26.14 | 25.29 | **25.71** |
| side_flips_schmitt_per_player_min | 37.86 | 37.02 | **37.44** |
| side_flips_speed_ge3_per_player_min | 34.43 | 33.39 | **33.91** |
| side_flips_speed_lt3_per_player_min | 9.59 | 9.88 | **9.74** |
| speed_oscillation_pct | 5.39 | 5.42 | **5.40** |
| turn_rate_mean_deg_per_s | 108.6 | 109.0 | **108.8** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.00 | 0.00 | **0.00** |
| any.depth_mean_m | 0.00 | 0.00 | **0.00** |
| any.events_per_min | 0.03 | 0.03 | **0.03** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0 | 0 | **0** |
| any.ticks_per_min | 0.03 | 0.03 | **0.03** |
| correction_vel_corrected_p50_mps | 0.31 | 0.31 | **0.31** |
| correction_vel_corrected_p99_mps | 8.41 | 9.24 | **8.83** |
| correction_vel_corrected_pct | 0.10 | 0.09 | **0.10** |
| correction_vel_max_mps | 11.27 | 11.92 | **11.59** |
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
| teammate.depth_max_m | 0 | 0.00 | **0.00** |
| teammate.depth_mean_m | 0 | 0.00 | **0.00** |
| teammate.events_per_min | 0 | 0.03 | **0.02** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0 | **0** |
| teammate.ticks_per_min | 0 | 0.03 | **0.02** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 0.33 | 0.33 | **0.33** |
| depth.mean_cm | 1.00 | 1.00 | **1.00** |
| depth.onset_closing_speed_mean_mps | 15.47 | 15.47 | **15.47** |
| depth.onset_closing_speed_shallow_mean_mps | 15.47 | 15.47 | **15.47** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 35.56 | 34.42 | **34.99** |
| dual_chaser_pct_of_loose | 17.84 | 16.01 | **16.93** |
| dual_chaser_ticks_per_min | 373.1 | 334.8 | **354.0** |
| engagers3_pct_of_carrier_ticks | 0.03 | 0.06 | **0.04** |
| engagers3_ticks_per_min | 0.20 | 0.40 | **0.30** |
| mark_steal_per_defender_min | 0.16 | 0.26 | **0.21** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 7.67 | 10 | **8.83** |
| headers_clear | 0.67 | 0.67 | **0.67** |
| headers_pass | 6.33 | 7.33 | **6.83** |
| headers_shot | 0.67 | 2 | **1.33** |
| jumps_gk | 8.67 | 4.67 | **6.67** |
| jumps_outfield | 20.67 | 19.33 | **20** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 22.39 | 17.85 | 31-46 |
| width_m | 17.84 | 17.76 | 35-48 |
| stretch_m | 10.64 | 9.27 | 7-16 |
| nearest_mate_mean_m | 11.63 | 10.80 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.28 | 4.90 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 semi_pro vs semi_pro (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty semi_pro --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `9ec35b130e421e3a` | |
| 2 | `39434e3244bed7e0` | |
| 3 | `3737cf24873eed04` | |

Match meta (mean over seeds): goals_total = 10, open_play_minutes = 10.02, open_play_pct_of_ticks = 90.09, shots_total = 37.67, ticks_simulated = 40021.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 0 | **0.17** |
| goals | 6 | 4 | **5** |
| offsides | 1 | 1 | **1** |
| passes_completed_pct | 87.90 | 85.37 | **86.63** |
| possession_pct | 53.43 | 46.57 | **50** |
| shots | 22 | 15.67 | **18.83** |
| shots_on_target | 11.33 | 7 | **9.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 22 | 15.67 | **18.83** |
| goals_per_shot | 0.28 | 0.25 | **0.27** |
| mean_distance_m | 9.77 | 10.10 | **9.94** |
| outside_box_pct | 20.15 | 31.75 | **25.95** |
| penalties | 0 | 0 | **0** |
| per_10min | 21.97 | 15.64 | **18.81** |
| sot_pct | 51.28 | 44.60 | **47.94** |
| xg | 5.07 | 3.44 | **4.25** |
| xg_per_10min | 5.07 | 3.43 | **4.25** |
| xg_per_shot | 0.23 | 0.22 | **0.23** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 170.4 | 175.7 | **173.1** |
| clearances_per_10min | 2.00 | 0.67 | **1.33** |
| completion.ground_pct | 90.95 | 91.34 | **91.15** |
| completion.lofted_pct | 39.52 | 30.56 | **35.04** |
| completion.switch_pct | 58.33 | 22.22 | **40.28** |
| completion.through_pct | 90.57 | 88.08 | **89.33** |
| completion_pct | 86.10 | 82.84 | **84.47** |
| forward_share_pct | 52.49 | 55.90 | **54.20** |
| ground_share_pct | 56.15 | 52.60 | **54.38** |
| intercepted_pct | 10.78 | 12.95 | **11.86** |
| lofted_share_pct | 9.03 | 12.30 | **10.66** |
| mean_length_m | 11.38 | 12.05 | **11.72** |
| restart_passes_per_10min | 14.31 | 13.65 | **13.98** |
| switch_share_pct | 1.38 | 1.71 | **1.55** |
| through_share_pct | 34.82 | 35.09 | **34.96** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 20.30 | 18.97 | **19.64** |
| interceptions_per_10min | 22.63 | 18.30 | **20.47** |
| tackle_attempts_per_10min | 26.29 | 24.30 | **25.30** |
| tackle_success_pct | 37.78 | 40.28 | **39.03** |
| tackles_won_per_10min | 9.99 | 9.65 | **9.82** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.34 | 0.33 | **0.34** |
| closing_down_median_s | 0.14 | 0.14 | **0.14** |
| closing_down_unpressed_pct | 44.56 | 41.26 | **42.91** |
| pressure_share_pct | 36.92 | 41.38 | **39.15** |
| receptions_per_10min | 191.0 | 193.1 | **192.0** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 22.35 | 15 | **18.67** |
| goals_within_10s_per_10min | 2.33 | 1.66 | **2.00** |
| high_turnovers_won_per_10min | 9.98 | 9.65 | **9.82** |
| shot_pct_of_high_turnovers | 67.42 | 60.71 | **64.07** |
| shots_within_10s_per_10min | 6.66 | 6.66 | **6.66** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0 | **0** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.33 | 0 | **0.17** |
| fouls.challenge_per_10min | 0.33 | 0 | **0.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 0 | **0.17** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 20.30 | 16.31 | **18.31** |
| controlled_player_episodes_per_10min | 83.87 | 82.21 | **83.04** |
| episodes_per_10min | 116.8 | 116.8 | **116.8** |
| initiated_per_10min | 54.91 | 61.91 | **58.41** |
| off_ball_episodes_per_10min | 80.21 | 80.21 | **80.21** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 56.11 | 53.33 | **54.72** |
| catches | 3.33 | 4.33 | **3.83** |
| claims_non_save | 1 | 0.67 | **0.83** |
| dive.count | 7 | 11.33 | **9.17** |
| dive.down_max_ticks | 41.67 | 35 | **38.33** |
| dive.down_mean_ticks | 22.54 | 19.41 | **20.97** |
| dive.duration_max_ticks | 60.67 | 50 | **55.33** |
| dive.duration_mean_ticks | 31.51 | 29.46 | **30.49** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 20.04 | 19.94 | **19.99** |
| dive.live_ball_down.airborne_ticks_per_10min | 49.93 | 113.8 | **81.88** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 53.59 | 130.1 | **91.86** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 12.97 | 27.64 | **20.31** |
| dive.live_ball_down_ticks | 66.67 | 158 | **112.3** |
| dive.live_ball_down_ticks_per_10min | 66.56 | 157.8 | **112.2** |
| dive.per_10min | 6.99 | 11.32 | **9.15** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 66.82 | 60.09 | **63.45** |
| excursion_mean_s | 0 | 0 | **0** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 4.33 | 5 | **4.67** |
| goals_conceded | 4 | 6 | **5** |
| goals_conceded_gk_gt3m_off_line | 2 | 2.67 | **2.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.62 | 2.08 | **1.85** |
| hands.hold_mean_s | 1.10 | 1.60 | **1.35** |
| hands.holds | 3.67 | 4.33 | **4** |
| line_dist_at_conceded_shot_mean_m | 3.06 | 2.70 | **2.88** |
| line_dist_max_m | 5.36 | 5.20 | **5.28** |
| line_dist_mean_m | 3.10 | 3.04 | **3.07** |
| parries | 2 | 3 | **2.50** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0 | 0 | **0** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0.33 | **0.33** |
| rush_count | 0 | 0 | **0** |
| rush_per_10min | 0 | 0 | **0** |
| saves | 5.67 | 8.33 | **7** |
| tips_over | 0.33 | 1 | **0.67** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 6.69 | 6.13 | **6.41** |
| attacking.anchor_dist_m.forward | 12.79 | 12.96 | **12.87** |
| attacking.anchor_dist_m.goalkeeper | 1.12 | 1.15 | **1.13** |
| attacking.anchor_dist_m.midfielder | 16.65 | 15.26 | **15.96** |
| attacking.anchor_dist_shape_m.defender | 6.68 | 6.24 | **6.46** |
| attacking.anchor_dist_shape_m.forward | 9.38 | 9.25 | **9.32** |
| attacking.anchor_dist_shape_m.midfielder | 11.06 | 9.83 | **10.44** |
| attacking.bbox_area_m2 | 365.1 | 370.0 | **367.6** |
| attacking.bbox_depth_m | 22.39 | 21.79 | **22.09** |
| attacking.bbox_width_m | 16.33 | 16.91 | **16.62** |
| attacking.length_m | 22.39 | 21.79 | **22.09** |
| attacking.nearest_mate_mean_m | 11.17 | 11.25 | **11.21** |
| attacking.nearest_mate_p10_m | 3.86 | 3.98 | **3.92** |
| attacking.pct_of_open_play | 50.71 | 49.29 | **50** |
| attacking.stretch_m | 10.28 | 10.25 | **10.26** |
| attacking.width_m | 16.33 | 16.91 | **16.62** |
| defending.anchor_dist_m.defender | 6.67 | 6.96 | **6.81** |
| defending.anchor_dist_m.forward | 15.04 | 17.39 | **16.22** |
| defending.anchor_dist_m.goalkeeper | 1.31 | 1.38 | **1.34** |
| defending.anchor_dist_m.midfielder | 14.63 | 13.98 | **14.31** |
| defending.anchor_dist_shape_m.defender | 8.08 | 8.53 | **8.31** |
| defending.anchor_dist_shape_m.forward | 8.85 | 10.04 | **9.45** |
| defending.anchor_dist_shape_m.midfielder | 9.45 | 7.75 | **8.60** |
| defending.bbox_area_m2 | 294.4 | 270.3 | **282.4** |
| defending.bbox_depth_m | 17.56 | 15.61 | **16.59** |
| defending.bbox_width_m | 16.32 | 16.60 | **16.46** |
| defending.length_m | 17.56 | 15.61 | **16.59** |
| defending.line_x_std_m | 5.33 | 4.97 | **5.15** |
| defending.line_x_variance_m2 | 47.28 | 42.97 | **45.12** |
| defending.nearest_mate_mean_m | 10.09 | 9.67 | **9.88** |
| defending.nearest_mate_p10_m | 4.31 | 3.91 | **4.11** |
| defending.pct_of_open_play | 49.29 | 50.71 | **50** |
| defending.pct_outfield_behind_ball | 69.96 | 65.46 | **67.71** |
| defending.stretch_m | 8.90 | 8.40 | **8.65** |
| defending.swarm2_pct | 0.95 | 2.09 | **1.52** |
| defending.swarm3_pct | 0 | 0.01 | **0.00** |
| defending.width_m | 16.32 | 16.60 | **16.46** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 30.29 | 30.29 | **30.29** |
| counterpress_pct | 49.90 | 44.22 | **47.06** |
| forward_recovery_speed_mps_0_5s | 6.28 | 6.45 | **6.37** |
| forward_sprint_share_0_5s | 57.33 | 59.27 | **58.30** |
| forward_sprint_share_0_5s_7mps | 43.85 | 47.78 | **45.81** |
| forwards_staying_high_mean | 0.68 | 0.77 | **0.73** |
| in_shape_at_turnover_pct | 59.84 | 42.61 | **51.22** |
| mid_recovery_speed_mps_0_5s | 6.28 | 6.32 | **6.30** |
| mid_sprint_share_0_5s | 57.30 | 57.55 | **57.42** |
| mid_sprint_share_0_5s_7mps | 47.56 | 48.06 | **47.81** |
| outfield_stamina_end_permille | 984.6 | 982.1 | **983.3** |
| pct_outfield_behind_ball_at_3s | 68.60 | 63.53 | **66.07** |
| pct_outfield_behind_ball_at_6s | 74.44 | 72.82 | **73.63** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 13.17 | 11.26 | **12.22** |
| time_to_shape_s | 0.63 | 0.97 | **0.80** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 24.39 | 29.77 | **27.08** |
| time_to_shape_static_s | 0.74 | 1.08 | **0.91** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 24.86 | 21.17 | **23.02** |
| cluster_pct | 3.86 | 3.20 | **3.53** |
| depth_m | 23.53 | 23.11 | **23.32** |
| forward_options_mean | 0.17 | 0.24 | **0.20** |
| nearest_option_dist_m | 12.59 | 12.51 | **12.55** |
| open_options_mean | 1.01 | 1.17 | **1.09** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 56.59 | 61.23 | **58.91** |
| passes_completed_tracked | 142 | 141 | **141.5** |
| release_pass_completed_pct | 90.11 | 79.74 | **84.93** |
| releases_per_10min | 12.31 | 12.65 | **12.48** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 3.99 | 2.66 | **3.33** |
| ticks_with_le1_option_pct | 67.30 | 60.12 | **63.71** |
| width_m | 16.07 | 16.53 | **16.30** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.68 | 14.05 | **13.86** |
| accel_gt10_pct | 46.51 | 47.56 | **47.03** |
| accel_mean_mps2 | 13.62 | 13.99 | **13.81** |
| class_time_pct.0 | 12.50 | 12.10 | **12.30** |
| class_time_pct.1 | 7.28 | 7.93 | **7.61** |
| class_time_pct.2 | 62.04 | 62.45 | **62.24** |
| class_time_pct.3 | 18.18 | 17.52 | **17.85** |
| dspeed_max_mps_per_tick | 6.40 | 6.66 | **6.53** |
| heading_change_p95_deg_per_tick_gt3mps | 5.03 | 5.10 | **5.07** |
| heading_change_pct.0_10 | 97.43 | 97.35 | **97.39** |
| heading_change_pct.10_45 | 2.56 | 2.64 | **2.60** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 13.56 | 14.20 | **13.88** |
| lateral_accel_mean_mps2 | 9.23 | 9.28 | **9.25** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 106.6 | 117.4 | **112.0** |
| side_flips_by_class.0_share_pct | 41.02 | 43.10 | **42.06** |
| side_flips_by_class.1_per_player_min | 28.24 | 33.24 | **30.74** |
| side_flips_by_class.1_share_pct | 6.32 | 7.97 | **7.15** |
| side_flips_by_class.2_per_player_min | 23.07 | 21.52 | **22.29** |
| side_flips_by_class.2_share_pct | 44.07 | 40.74 | **42.40** |
| side_flips_by_class.3_per_player_min | 15.35 | 15.45 | **15.40** |
| side_flips_by_class.3_share_pct | 8.58 | 8.20 | **8.39** |
| side_flips_cause.desired_per_player_min | 13.86 | 14.54 | **14.20** |
| side_flips_cause.filter_per_player_min | 15.16 | 15.04 | **15.10** |
| side_flips_cause.limiter_per_player_min | 1.35 | 1.54 | **1.44** |
| side_flips_cause.sampler_per_player_min | 2.13 | 1.88 | **2.00** |
| side_flips_per_player_min | 32.49 | 33.00 | **32.74** |
| side_flips_schmitt_per_player_min | 43.40 | 43.87 | **43.64** |
| side_flips_speed_ge3_per_player_min | 42.53 | 42.49 | **42.51** |
| side_flips_speed_lt3_per_player_min | 12.36 | 13.33 | **12.85** |
| speed_oscillation_pct | 5.60 | 5.78 | **5.69** |
| turn_rate_mean_deg_per_s | 117.6 | 118.5 | **118.0** |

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
| correction_vel_corrected_p50_mps | 0.37 | 0.38 | **0.37** |
| correction_vel_corrected_p99_mps | 11.91 | 12.18 | **12.04** |
| correction_vel_corrected_pct | 0.12 | 0.13 | **0.12** |
| correction_vel_max_mps | 13.45 | 12.56 | **13.01** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.07 | 0.08 | **0.07** |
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
| cruise_over72_pct | 35.34 | 35.57 | **35.45** |
| dual_chaser_pct_of_loose | 20.76 | 21.68 | **21.22** |
| dual_chaser_ticks_per_min | 388.5 | 405.4 | **396.9** |
| engagers3_pct_of_carrier_ticks | 0.08 | 0.67 | **0.37** |
| engagers3_ticks_per_min | 0.63 | 6.29 | **3.46** |
| mark_steal_per_defender_min | 0.15 | 0.24 | **0.19** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 10 | 13 | **11.50** |
| headers_clear | 1.67 | 2.67 | **2.17** |
| headers_pass | 4.33 | 9 | **6.67** |
| headers_shot | 4 | 1.33 | **2.67** |
| jumps_gk | 7.33 | 10.67 | **9** |
| jumps_outfield | 25 | 27.67 | **26.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 22.09 | 16.59 | 31-46 |
| width_m | 16.62 | 16.46 | 35-48 |
| stretch_m | 10.26 | 8.65 | 7-16 |
| nearest_mate_mean_m | 11.21 | 9.88 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.92 | 4.11 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `db7565c8faa4511c` | |
| 2 | `1859408d8ce3c1f5` | |
| 3 | `63b2afd3e2512cb2` | |

Match meta (mean over seeds): goals_total = 5.33, open_play_minutes = 10.00, open_play_pct_of_ticks = 93.75, shots_total = 36.67, ticks_simulated = 38421.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 0.67 | **1** |
| goals | 3 | 2.33 | **2.67** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 86.58 | 86.11 | **86.34** |
| possession_pct | 50.46 | 49.54 | **50** |
| shots | 19.33 | 17.33 | **18.33** |
| shots_on_target | 10.67 | 8.33 | **9.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 19.33 | 17.33 | **18.33** |
| goals_per_shot | 0.15 | 0.13 | **0.14** |
| mean_distance_m | 10.19 | 9.96 | **10.07** |
| outside_box_pct | 24.97 | 22.79 | **23.88** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 19.33 | 17.33 | **18.33** |
| sot_pct | 55.92 | 46.73 | **51.32** |
| xg | 4.05 | 3.94 | **3.99** |
| xg_per_10min | 4.05 | 3.94 | **3.99** |
| xg_per_shot | 0.21 | 0.23 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 186.3 | 175.7 | **181.0** |
| clearances_per_10min | 7.00 | 3.33 | **5.17** |
| completion.ground_pct | 93.48 | 93.67 | **93.57** |
| completion.lofted_pct | 35.34 | 37.43 | **36.38** |
| completion.switch_pct | 39.29 | 48.74 | **44.01** |
| completion.through_pct | 90.78 | 86.56 | **88.67** |
| completion_pct | 85.38 | 83.72 | **84.55** |
| forward_share_pct | 53.31 | 56.32 | **54.82** |
| ground_share_pct | 49.08 | 47.52 | **48.30** |
| intercepted_pct | 11.45 | 13.13 | **12.29** |
| lofted_share_pct | 12.14 | 13.08 | **12.61** |
| mean_length_m | 11.76 | 12.35 | **12.05** |
| restart_passes_per_10min | 12.33 | 10.00 | **11.17** |
| switch_share_pct | 2.66 | 3.28 | **2.97** |
| through_share_pct | 38.78 | 39.40 | **39.09** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 22.00 | 21.67 | **21.83** |
| interceptions_per_10min | 23.00 | 21.33 | **22.17** |
| tackle_attempts_per_10min | 32.33 | 30.66 | **31.50** |
| tackle_success_pct | 56.54 | 46.59 | **51.56** |
| tackles_won_per_10min | 18.33 | 14.33 | **16.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.33 | 0.32 | **0.32** |
| closing_down_median_s | 0.07 | 0.08 | **0.08** |
| closing_down_unpressed_pct | 41.50 | 38.21 | **39.85** |
| pressure_share_pct | 35.35 | 35.86 | **35.60** |
| receptions_per_10min | 196.7 | 215.3 | **206.0** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 11.93 | 7.87 | **9.90** |
| goals_within_10s_per_10min | 1.33 | 1 | **1.17** |
| high_turnovers_won_per_10min | 10.33 | 12.67 | **11.50** |
| shot_pct_of_high_turnovers | 42.31 | 33.80 | **38.05** |
| shots_within_10s_per_10min | 5.00 | 4.67 | **4.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 1 | **0.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 0.67 | **1** |
| fouls.challenge_per_10min | 1.33 | 0.67 | **1.00** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 0.67 | **1.00** |
| fouls_per_yellow | 1 | NaN | **1** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0.33 | **0.17** |
| penalties_conceded | 0.33 | 0 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.67 | 0 | **0.33** |
| yellow_cards_per_10min | 0.67 | 0 | **0.33** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 18.00 | 19.66 | **18.83** |
| controlled_player_episodes_per_10min | 87.33 | 91.33 | **89.33** |
| episodes_per_10min | 132.3 | 132.3 | **132.3** |
| initiated_per_10min | 68.33 | 64.00 | **66.16** |
| off_ball_episodes_per_10min | 94.66 | 94.66 | **94.66** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 27.15 | 60.70 | **43.92** |
| catches | 2.33 | 7.33 | **4.83** |
| claims_non_save | 1.33 | 0.33 | **0.83** |
| dive.count | 10 | 13.67 | **11.83** |
| dive.down_max_ticks | 32.67 | 48.67 | **40.67** |
| dive.down_mean_ticks | 18.57 | 18.50 | **18.54** |
| dive.duration_max_ticks | 42.33 | 74 | **58.17** |
| dive.duration_mean_ticks | 26.07 | 30.54 | **28.31** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 13.00 | 9.03 | **11.01** |
| dive.live_ball_down.airborne_ticks_per_10min | 119.0 | 132.7 | **125.8** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 136.3 | 160.3 | **148.3** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0.33 | 0 | **0.17** |
| dive.live_ball_down.scramble_ticks_per_10min | 15.67 | 15.67 | **15.67** |
| dive.live_ball_down_ticks | 152.3 | 176 | **164.2** |
| dive.live_ball_down_ticks_per_10min | 152.3 | 176.0 | **164.2** |
| dive.per_10min | 10.00 | 13.67 | **11.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 51.39 | 63.50 | **57.44** |
| excursion_mean_s | 0.63 | 0 | **0.31** |
| excursions_gt1s_per_10min | 0.33 | 0 | **0.17** |
| gathers | 3.67 | 7.67 | **5.67** |
| goals_conceded | 2.33 | 3 | **2.67** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 1.67 | **1.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.69 | 1.84 | **1.77** |
| hands.hold_mean_s | 1.39 | 1.60 | **1.50** |
| hands.holds | 3 | 7.33 | **5.17** |
| line_dist_at_conceded_shot_mean_m | 2.36 | 2.58 | **2.47** |
| line_dist_max_m | 7.41 | 5.28 | **6.34** |
| line_dist_mean_m | 3.07 | 3.07 | **3.07** |
| parries | 5.33 | 4 | **4.67** |
| parry_central_rest_pct | 11.43 | 0 | **5.71** |
| pct_outside_6yd | 0.10 | 0 | **0.05** |
| pct_outside_box | 0.02 | 0 | **0.01** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.33 | 0 | **0.17** |
| rush_per_10min | 0.33 | 0 | **0.17** |
| saves | 8.33 | 12 | **10.17** |
| tips_over | 0.67 | 0.67 | **0.67** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 6.06 | 6.08 | **6.07** |
| attacking.anchor_dist_m.forward | 12.71 | 12.76 | **12.73** |
| attacking.anchor_dist_m.goalkeeper | 1.13 | 1.16 | **1.15** |
| attacking.anchor_dist_m.midfielder | 16.52 | 15.56 | **16.04** |
| attacking.anchor_dist_shape_m.defender | 6.35 | 6.20 | **6.28** |
| attacking.anchor_dist_shape_m.forward | 8.66 | 9.02 | **8.84** |
| attacking.anchor_dist_shape_m.midfielder | 11.50 | 10.20 | **10.85** |
| attacking.bbox_area_m2 | 359.4 | 385.6 | **372.5** |
| attacking.bbox_depth_m | 22.19 | 22.25 | **22.22** |
| attacking.bbox_width_m | 15.95 | 17.04 | **16.50** |
| attacking.length_m | 22.19 | 22.25 | **22.22** |
| attacking.nearest_mate_mean_m | 11.01 | 11.43 | **11.22** |
| attacking.nearest_mate_p10_m | 3.79 | 4.00 | **3.89** |
| attacking.pct_of_open_play | 51.15 | 48.85 | **50** |
| attacking.stretch_m | 10.14 | 10.39 | **10.26** |
| attacking.width_m | 15.95 | 17.04 | **16.50** |
| defending.anchor_dist_m.defender | 6.62 | 7.05 | **6.83** |
| defending.anchor_dist_m.forward | 16.05 | 15.98 | **16.01** |
| defending.anchor_dist_m.goalkeeper | 1.31 | 1.33 | **1.32** |
| defending.anchor_dist_m.midfielder | 15.84 | 14.49 | **15.17** |
| defending.anchor_dist_shape_m.defender | 8.12 | 8.18 | **8.15** |
| defending.anchor_dist_shape_m.forward | 9.49 | 9.94 | **9.72** |
| defending.anchor_dist_shape_m.midfielder | 10.64 | 9.04 | **9.84** |
| defending.bbox_area_m2 | 285.7 | 273.9 | **279.8** |
| defending.bbox_depth_m | 17.12 | 16.67 | **16.90** |
| defending.bbox_width_m | 16.23 | 15.99 | **16.11** |
| defending.length_m | 17.12 | 16.67 | **16.90** |
| defending.line_x_std_m | 5.57 | 5.20 | **5.39** |
| defending.line_x_variance_m2 | 51.24 | 44.51 | **47.88** |
| defending.nearest_mate_mean_m | 9.88 | 9.70 | **9.79** |
| defending.nearest_mate_p10_m | 4.00 | 4.08 | **4.04** |
| defending.pct_of_open_play | 48.85 | 51.15 | **50** |
| defending.pct_outfield_behind_ball | 66.08 | 67.16 | **66.62** |
| defending.stretch_m | 8.79 | 8.56 | **8.68** |
| defending.swarm2_pct | 0.45 | 0.59 | **0.52** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.23 | 15.99 | **16.11** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 37.33 | 40.33 | **38.83** |
| counterpress_pct | 52.79 | 52.78 | **52.79** |
| forward_recovery_speed_mps_0_5s | 6.41 | 6.57 | **6.49** |
| forward_sprint_share_0_5s | 59.33 | 60.36 | **59.85** |
| forward_sprint_share_0_5s_7mps | 47.32 | 49.28 | **48.30** |
| forwards_staying_high_mean | 0.64 | 0.73 | **0.69** |
| in_shape_at_turnover_pct | 50.12 | 55.52 | **52.82** |
| mid_recovery_speed_mps_0_5s | 6.34 | 6.49 | **6.42** |
| mid_sprint_share_0_5s | 59.74 | 61.19 | **60.47** |
| mid_sprint_share_0_5s_7mps | 49.87 | 51.64 | **50.76** |
| outfield_stamina_end_permille | 963.4 | 967.5 | **965.5** |
| pct_outfield_behind_ball_at_3s | 64.88 | 65.75 | **65.32** |
| pct_outfield_behind_ball_at_6s | 69.36 | 71.03 | **70.20** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 10.74 | 19.76 | **15.25** |
| time_to_shape_s | 0.77 | 0.70 | **0.74** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 23.57 | 29.64 | **26.61** |
| time_to_shape_static_s | 0.76 | 0.83 | **0.80** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.99 | 21.31 | **22.15** |
| cluster_pct | 4.81 | 2.76 | **3.78** |
| depth_m | 23.13 | 23.52 | **23.32** |
| forward_options_mean | 0.23 | 0.20 | **0.22** |
| nearest_option_dist_m | 12.11 | 13.15 | **12.63** |
| open_options_mean | 1.13 | 1.12 | **1.12** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 57.98 | 60.88 | **59.43** |
| passes_completed_tracked | 157 | 140 | **148.5** |
| release_pass_completed_pct | 74.84 | 68.81 | **71.82** |
| releases_per_10min | 21.33 | 19.00 | **20.17** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 5.33 | 4.00 | **4.67** |
| ticks_with_le1_option_pct | 62.99 | 63.01 | **63.00** |
| width_m | 15.32 | 16.53 | **15.93** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.74 | 13.88 | **13.81** |
| accel_gt10_pct | 46.54 | 46.67 | **46.60** |
| accel_mean_mps2 | 13.66 | 13.78 | **13.72** |
| class_time_pct.0 | 12.75 | 12.61 | **12.68** |
| class_time_pct.1 | 7.26 | 7.47 | **7.37** |
| class_time_pct.2 | 62.77 | 62.54 | **62.66** |
| class_time_pct.3 | 17.22 | 17.37 | **17.30** |
| dspeed_max_mps_per_tick | 6.16 | 6.87 | **6.51** |
| heading_change_p95_deg_per_tick_gt3mps | 5.00 | 5.07 | **5.03** |
| heading_change_pct.0_10 | 97.40 | 97.35 | **97.37** |
| heading_change_pct.10_45 | 2.59 | 2.64 | **2.61** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 14.78 | 14.79 | **14.78** |
| lateral_accel_mean_mps2 | 9.15 | 9.16 | **9.15** |
| reversals_per_player_min | 0.01 | 0.02 | **0.02** |
| side_flips_by_class.0_per_player_min | 113.6 | 105.8 | **109.7** |
| side_flips_by_class.0_share_pct | 42.78 | 40.30 | **41.54** |
| side_flips_by_class.1_per_player_min | 36.11 | 32.52 | **34.31** |
| side_flips_by_class.1_share_pct | 7.71 | 7.32 | **7.51** |
| side_flips_by_class.2_per_player_min | 22.23 | 23.09 | **22.66** |
| side_flips_by_class.2_share_pct | 41.19 | 43.56 | **42.37** |
| side_flips_by_class.3_per_player_min | 16.41 | 16.83 | **16.62** |
| side_flips_by_class.3_share_pct | 8.33 | 8.83 | **8.58** |
| side_flips_cause.desired_per_player_min | 15.77 | 14.57 | **15.17** |
| side_flips_cause.filter_per_player_min | 14.35 | 14.86 | **14.61** |
| side_flips_cause.limiter_per_player_min | 1.58 | 1.76 | **1.67** |
| side_flips_cause.sampler_per_player_min | 2.18 | 1.95 | **2.06** |
| side_flips_per_player_min | 33.88 | 33.15 | **33.51** |
| side_flips_schmitt_per_player_min | 43.82 | 43.79 | **43.81** |
| side_flips_speed_ge3_per_player_min | 43.79 | 42.05 | **42.92** |
| side_flips_speed_lt3_per_player_min | 13.52 | 14.62 | **14.07** |
| speed_oscillation_pct | 5.71 | 5.63 | **5.67** |
| turn_rate_mean_deg_per_s | 116.0 | 117.5 | **116.8** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.00 | 0.00 | **0.00** |
| any.depth_mean_m | 0.00 | 0.00 | **0.00** |
| any.events_per_min | 0.03 | 0.03 | **0.03** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0 | 0 | **0** |
| any.ticks_per_min | 0.13 | 0.13 | **0.13** |
| correction_vel_corrected_p50_mps | 0.35 | 0.33 | **0.34** |
| correction_vel_corrected_p99_mps | 12.51 | 12.26 | **12.39** |
| correction_vel_corrected_pct | 0.13 | 0.12 | **0.13** |
| correction_vel_max_mps | 13.73 | 12.88 | **13.30** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.08 | 0.07 | **0.07** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.03 | 0.03 | **0.03** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.13 | 0.13 | **0.13** |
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
| depth.carrier_episode_mean_ticks | 4 | 4 | **4** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 0.33 | 0.33 | **0.33** |
| depth.mean_cm | 0.78 | 0.78 | **0.78** |
| depth.onset_closing_speed_mean_mps | 6.28 | 6.28 | **6.28** |
| depth.onset_closing_speed_shallow_mean_mps | 6.28 | 6.28 | **6.28** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 37.11 | 35.81 | **36.46** |
| dual_chaser_pct_of_loose | 22.06 | 22.63 | **22.35** |
| dual_chaser_ticks_per_min | 420.7 | 431.6 | **426.2** |
| engagers3_pct_of_carrier_ticks | 0.03 | 0 | **0.01** |
| engagers3_ticks_per_min | 0.23 | 0 | **0.12** |
| mark_steal_per_defender_min | 0.21 | 0.38 | **0.30** |
| max_simultaneous_chasers | 4 | 4.67 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 13.33 | 14.33 | **13.83** |
| headers_clear | 2 | 1.33 | **1.67** |
| headers_pass | 9.33 | 10.33 | **9.83** |
| headers_shot | 2 | 2.67 | **2.33** |
| jumps_gk | 7 | 11.33 | **9.17** |
| jumps_outfield | 30.33 | 27.67 | **29** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 22.22 | 16.90 | 31-46 |
| width_m | 16.50 | 16.11 | 35-48 |
| stretch_m | 10.26 | 8.68 | 7-16 |
| nearest_mate_mean_m | 11.22 | 9.79 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.89 | 4.04 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 world_class vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `acdd7b06904112da` | |
| 2 | `de65f6731425549c` | |
| 3 | `87fe3a52fd0b0637` | |

Match meta (mean over seeds): goals_total = 7.67, open_play_minutes = 10.01, open_play_pct_of_ticks = 91.48, shots_total = 35, ticks_simulated = 39418

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 1.67 | **1.50** |
| goals | 3.33 | 4.33 | **3.83** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 87.76 | 91.18 | **89.47** |
| possession_pct | 50.81 | 49.19 | **50** |
| shots | 16 | 19 | **17.50** |
| shots_on_target | 7.67 | 9.33 | **8.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 16 | 19 | **17.50** |
| goals_per_shot | 0.18 | 0.22 | **0.20** |
| mean_distance_m | 10.06 | 9.93 | **10.00** |
| outside_box_pct | 18.18 | 7.31 | **12.74** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 15.98 | 18.97 | **17.48** |
| sot_pct | 48.41 | 44.22 | **46.32** |
| xg | 3.37 | 4.20 | **3.78** |
| xg_per_10min | 3.36 | 4.19 | **3.78** |
| xg_per_shot | 0.20 | 0.22 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 187.1 | 202.4 | **194.8** |
| clearances_per_10min | 4.00 | 3.66 | **3.83** |
| completion.ground_pct | 92.16 | 95.18 | **93.67** |
| completion.lofted_pct | 36.59 | 27.92 | **32.26** |
| completion.switch_pct | 50 | 42.59 | **46.30** |
| completion.through_pct | 89.96 | 92.00 | **90.98** |
| completion_pct | 85.63 | 88.20 | **86.91** |
| forward_share_pct | 51.23 | 53.27 | **52.25** |
| ground_share_pct | 54.26 | 57.22 | **55.74** |
| intercepted_pct | 11.38 | 8.82 | **10.10** |
| lofted_share_pct | 10.30 | 8.84 | **9.57** |
| mean_length_m | 11.73 | 11.10 | **11.41** |
| restart_passes_per_10min | 15.98 | 13.65 | **14.81** |
| switch_share_pct | 1.58 | 2.39 | **1.98** |
| through_share_pct | 35.43 | 33.94 | **34.69** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 12.98 | 16.32 | **14.65** |
| interceptions_per_10min | 17.65 | 21.31 | **19.48** |
| tackle_attempts_per_10min | 36.95 | 33.95 | **35.45** |
| tackle_success_pct | 63.45 | 59.63 | **61.54** |
| tackles_won_per_10min | 23.63 | 20.63 | **22.13** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.34 | 0.30 | **0.32** |
| closing_down_median_s | 0.07 | 0.08 | **0.08** |
| closing_down_unpressed_pct | 46.94 | 41.77 | **44.35** |
| pressure_share_pct | 29.44 | 32.84 | **31.14** |
| receptions_per_10min | 236.7 | 217.1 | **226.9** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 3.51 | 5.16 | **4.33** |
| goals_within_10s_per_10min | 0.67 | 0.67 | **0.67** |
| high_turnovers_won_per_10min | 14.65 | 10.32 | **12.48** |
| shot_pct_of_high_turnovers | 38.65 | 50.16 | **44.41** |
| shots_within_10s_per_10min | 6.33 | 5.32 | **5.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 0.33 | **0.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 1.67 | **1.50** |
| fouls.challenge_per_10min | 1.33 | 1.67 | **1.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 1.67 | **1.50** |
| fouls_per_yellow | NaN | 2 | **2** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0.33 | **0.17** |
| penalties_conceded | 0.33 | 0 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0.67 | **0.33** |
| yellow_cards_per_10min | 0 | 0.67 | **0.33** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 20.30 | 17.65 | **18.97** |
| controlled_player_episodes_per_10min | 87.88 | 86.22 | **87.05** |
| episodes_per_10min | 130.2 | 130.2 | **130.2** |
| initiated_per_10min | 68.59 | 61.58 | **65.08** |
| off_ball_episodes_per_10min | 92.22 | 92.22 | **92.22** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 50.15 | 46.90 | **48.52** |
| catches | 3.67 | 3 | **3.33** |
| claims_non_save | 0.33 | 0.67 | **0.50** |
| dive.count | 12.33 | 11.33 | **11.83** |
| dive.down_max_ticks | 35 | 45.67 | **40.33** |
| dive.down_mean_ticks | 11.85 | 15.69 | **13.77** |
| dive.duration_max_ticks | 50 | 67.67 | **58.83** |
| dive.duration_mean_ticks | 25.90 | 28.85 | **27.37** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 12.78 | 13.89 | **13.33** |
| dive.live_ball_down.airborne_ticks_per_10min | 126.5 | 117.6 | **122.0** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 149.1 | 143.5 | **146.3** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 23.98 | 21.00 | **22.49** |
| dive.live_ball_down_ticks | 173.3 | 164.7 | **169** |
| dive.live_ball_down_ticks_per_10min | 173.1 | 164.5 | **168.8** |
| dive.per_10min | 12.31 | 11.32 | **11.82** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 51.49 | 58.62 | **55.06** |
| excursion_mean_s | 0.05 | 0 | **0.02** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 3.67 | 3.67 | **3.67** |
| goals_conceded | 4.33 | 3.33 | **3.83** |
| goals_conceded_gk_gt3m_off_line | 2.67 | 2.33 | **2.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.99 | 2.51 | **2.25** |
| hands.hold_mean_s | 1.33 | 1.91 | **1.62** |
| hands.holds | 4 | 3 | **3.50** |
| line_dist_at_conceded_shot_mean_m | 3.39 | 2.12 | **2.76** |
| line_dist_max_m | 5.38 | 5.27 | **5.33** |
| line_dist_mean_m | 3.05 | 3.07 | **3.06** |
| parries | 4 | 3.33 | **3.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.01 | 0 | **0.00** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 0.33 | 0 | **0.17** |
| rush_per_10min | 0.33 | 0 | **0.17** |
| saves | 8.33 | 7 | **7.67** |
| tips_over | 0.67 | 0.67 | **0.67** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 6.29 | 6.49 | **6.39** |
| attacking.anchor_dist_m.forward | 12.75 | 13.45 | **13.10** |
| attacking.anchor_dist_m.goalkeeper | 1.15 | 1.15 | **1.15** |
| attacking.anchor_dist_m.midfielder | 15.23 | 15.93 | **15.58** |
| attacking.anchor_dist_shape_m.defender | 6.65 | 6.88 | **6.76** |
| attacking.anchor_dist_shape_m.forward | 9.56 | 9.58 | **9.57** |
| attacking.anchor_dist_shape_m.midfielder | 10.07 | 10.76 | **10.41** |
| attacking.bbox_area_m2 | 354.7 | 350.1 | **352.4** |
| attacking.bbox_depth_m | 21.75 | 21.58 | **21.66** |
| attacking.bbox_width_m | 16.02 | 15.85 | **15.93** |
| attacking.length_m | 21.75 | 21.58 | **21.66** |
| attacking.nearest_mate_mean_m | 10.95 | 10.81 | **10.88** |
| attacking.nearest_mate_p10_m | 3.83 | 3.52 | **3.68** |
| attacking.pct_of_open_play | 49.82 | 50.18 | **50** |
| attacking.stretch_m | 10.01 | 9.95 | **9.98** |
| attacking.width_m | 16.02 | 15.85 | **15.93** |
| defending.anchor_dist_m.defender | 6.76 | 6.93 | **6.85** |
| defending.anchor_dist_m.forward | 16.37 | 16.05 | **16.21** |
| defending.anchor_dist_m.goalkeeper | 1.38 | 1.37 | **1.38** |
| defending.anchor_dist_m.midfielder | 14.16 | 14.05 | **14.10** |
| defending.anchor_dist_shape_m.defender | 8.39 | 8.43 | **8.41** |
| defending.anchor_dist_shape_m.forward | 9.75 | 9.87 | **9.81** |
| defending.anchor_dist_shape_m.midfielder | 8.67 | 9.08 | **8.88** |
| defending.bbox_area_m2 | 275.4 | 269.7 | **272.6** |
| defending.bbox_depth_m | 16.82 | 16.30 | **16.56** |
| defending.bbox_width_m | 15.96 | 16.21 | **16.08** |
| defending.length_m | 16.82 | 16.30 | **16.56** |
| defending.line_x_std_m | 5.24 | 5.07 | **5.15** |
| defending.line_x_variance_m2 | 47.44 | 43.22 | **45.33** |
| defending.nearest_mate_mean_m | 9.66 | 9.73 | **9.69** |
| defending.nearest_mate_p10_m | 3.99 | 3.99 | **3.99** |
| defending.pct_of_open_play | 50.18 | 49.82 | **50** |
| defending.pct_outfield_behind_ball | 66.19 | 67.07 | **66.63** |
| defending.stretch_m | 8.64 | 8.50 | **8.57** |
| defending.swarm2_pct | 0.38 | 0.69 | **0.54** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.96 | 16.21 | **16.08** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 38.94 | 37.95 | **38.45** |
| counterpress_pct | 56.57 | 54.96 | **55.76** |
| forward_recovery_speed_mps_0_5s | 6.39 | 6.34 | **6.36** |
| forward_sprint_share_0_5s | 58.61 | 56.87 | **57.74** |
| forward_sprint_share_0_5s_7mps | 47.68 | 45.12 | **46.40** |
| forwards_staying_high_mean | 0.85 | 0.90 | **0.87** |
| in_shape_at_turnover_pct | 55.97 | 58.15 | **57.06** |
| mid_recovery_speed_mps_0_5s | 6.27 | 6.08 | **6.18** |
| mid_sprint_share_0_5s | 57.17 | 54.24 | **55.70** |
| mid_sprint_share_0_5s_7mps | 47.97 | 44.04 | **46.01** |
| outfield_stamina_end_permille | 964.2 | 951.8 | **958.0** |
| pct_outfield_behind_ball_at_3s | 63.78 | 67.61 | **65.70** |
| pct_outfield_behind_ball_at_6s | 66.76 | 65.85 | **66.30** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 15.41 | 15.48 | **15.45** |
| time_to_shape_s | 0.39 | 0.56 | **0.47** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 28.22 | 25.59 | **26.91** |
| time_to_shape_static_s | 0.50 | 0.79 | **0.65** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.13 | 21.36 | **21.75** |
| cluster_pct | 5.31 | 5.85 | **5.58** |
| depth_m | 22.71 | 22.45 | **22.58** |
| forward_options_mean | 0.21 | 0.18 | **0.20** |
| nearest_option_dist_m | 12.78 | 12.21 | **12.50** |
| open_options_mean | 1.16 | 1.15 | **1.16** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 63.34 | 69.92 | **66.63** |
| passes_completed_tracked | 156.3 | 176 | **166.2** |
| release_pass_completed_pct | 67.94 | 79.12 | **73.53** |
| releases_per_10min | 23.64 | 17.97 | **20.80** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.33 | 4.99 | **2.66** |
| ticks_with_le1_option_pct | 60.26 | 63.18 | **61.72** |
| width_m | 15.27 | 15.16 | **15.22** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 14.56 | 14.57 | **14.56** |
| accel_gt10_pct | 49.77 | 49.39 | **49.58** |
| accel_mean_mps2 | 14.46 | 14.44 | **14.45** |
| class_time_pct.0 | 12.92 | 12.61 | **12.76** |
| class_time_pct.1 | 7.29 | 7.22 | **7.26** |
| class_time_pct.2 | 62.81 | 62.72 | **62.76** |
| class_time_pct.3 | 16.99 | 17.45 | **17.22** |
| dspeed_max_mps_per_tick | 6.23 | 6.50 | **6.37** |
| heading_change_p95_deg_per_tick_gt3mps | 5.10 | 5.13 | **5.11** |
| heading_change_pct.0_10 | 97.26 | 97.27 | **97.27** |
| heading_change_pct.10_45 | 2.73 | 2.72 | **2.73** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 15.81 | 15.57 | **15.69** |
| lateral_accel_mean_mps2 | 9.60 | 9.52 | **9.56** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 113.0 | 118.0 | **115.5** |
| side_flips_by_class.0_share_pct | 40.18 | 41.86 | **41.02** |
| side_flips_by_class.1_per_player_min | 36.20 | 29.80 | **33.00** |
| side_flips_by_class.1_share_pct | 7.30 | 6.10 | **6.70** |
| side_flips_by_class.2_per_player_min | 24.97 | 24.53 | **24.75** |
| side_flips_by_class.2_share_pct | 43.19 | 43.26 | **43.23** |
| side_flips_by_class.3_per_player_min | 19.90 | 17.86 | **18.88** |
| side_flips_by_class.3_share_pct | 9.34 | 8.77 | **9.06** |
| side_flips_cause.desired_per_player_min | 15.71 | 16.01 | **15.86** |
| side_flips_cause.filter_per_player_min | 16.55 | 15.39 | **15.97** |
| side_flips_cause.limiter_per_player_min | 1.89 | 1.75 | **1.82** |
| side_flips_cause.sampler_per_player_min | 2.15 | 2.39 | **2.27** |
| side_flips_per_player_min | 36.30 | 35.54 | **35.92** |
| side_flips_schmitt_per_player_min | 45.44 | 44.99 | **45.21** |
| side_flips_speed_ge3_per_player_min | 46.28 | 45.46 | **45.87** |
| side_flips_speed_lt3_per_player_min | 15.26 | 14.65 | **14.95** |
| speed_oscillation_pct | 5.82 | 6.03 | **5.92** |
| turn_rate_mean_deg_per_s | 122.1 | 120.9 | **121.5** |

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
| correction_vel_corrected_p50_mps | 0.38 | 0.41 | **0.39** |
| correction_vel_corrected_p99_mps | 12.52 | 12.57 | **12.55** |
| correction_vel_corrected_pct | 0.13 | 0.13 | **0.13** |
| correction_vel_max_mps | 14.32 | 14.58 | **14.45** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.08 | 0.09 | **0.08** |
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
| cruise_over72_pct | 36.39 | 36.55 | **36.47** |
| dual_chaser_pct_of_loose | 22.35 | 22.33 | **22.34** |
| dual_chaser_ticks_per_min | 439.6 | 439.2 | **439.4** |
| engagers3_pct_of_carrier_ticks | 0.15 | 0.05 | **0.10** |
| engagers3_ticks_per_min | 1.27 | 0.43 | **0.85** |
| mark_steal_per_defender_min | 0.15 | 0.11 | **0.13** |
| max_simultaneous_chasers | 4.33 | 4.67 | **4.50** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 10.67 | 10.33 | **10.50** |
| headers_clear | 2.33 | 0.67 | **1.50** |
| headers_pass | 5.33 | 7.67 | **6.50** |
| headers_shot | 3 | 2 | **2.50** |
| jumps_gk | 9 | 8.67 | **8.83** |
| jumps_outfield | 23.67 | 25 | **24.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 21.66 | 16.56 | 31-46 |
| width_m | 15.93 | 16.08 | 35-48 |
| stretch_m | 9.98 | 8.57 | 7-16 |
| nearest_mate_mean_m | 10.88 | 9.69 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.68 | 3.99 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 legendary vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `3fffeb68e5928820` | |
| 2 | `4ddc0882e724e219` | |
| 3 | `ecad919565e6ecd7` | |

Match meta (mean over seeds): goals_total = 6, open_play_minutes = 10.01, open_play_pct_of_ticks = 92.82, shots_total = 31.67, ticks_simulated = 38850.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.67 | 2.33 | **2** |
| goals | 2.67 | 3.33 | **3** |
| offsides | 1 | 0.67 | **0.83** |
| passes_completed_pct | 88.85 | 89.87 | **89.36** |
| possession_pct | 50.16 | 49.84 | **50** |
| shots | 16.33 | 15.33 | **15.83** |
| shots_on_target | 9 | 7.67 | **8.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 16.33 | 15.33 | **15.83** |
| goals_per_shot | 0.17 | 0.24 | **0.20** |
| mean_distance_m | 9.65 | 9.24 | **9.44** |
| outside_box_pct | 8.68 | 5.88 | **7.28** |
| penalties | 0.33 | 0.33 | **0.33** |
| per_10min | 16.31 | 15.32 | **15.82** |
| sot_pct | 55.21 | 50.82 | **53.02** |
| xg | 3.76 | 3.68 | **3.72** |
| xg_per_10min | 3.75 | 3.68 | **3.71** |
| xg_per_shot | 0.23 | 0.24 | **0.23** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 203.0 | 198.4 | **200.7** |
| clearances_per_10min | 7.66 | 2.66 | **5.16** |
| completion.ground_pct | 94.52 | 96.04 | **95.28** |
| completion.lofted_pct | 40.50 | 32.63 | **36.56** |
| completion.switch_pct | 43.33 | 38.89 | **41.11** |
| completion.through_pct | 89.81 | 88.90 | **89.36** |
| completion_pct | 87.75 | 88.08 | **87.92** |
| forward_share_pct | 54.75 | 53.15 | **53.95** |
| ground_share_pct | 55.80 | 54.34 | **55.07** |
| intercepted_pct | 9.61 | 9.57 | **9.59** |
| lofted_share_pct | 9.41 | 8.71 | **9.06** |
| mean_length_m | 11.37 | 11.65 | **11.51** |
| restart_passes_per_10min | 15.65 | 10.99 | **13.32** |
| switch_share_pct | 2.32 | 1.86 | **2.09** |
| through_share_pct | 34.79 | 36.95 | **35.87** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 16.97 | 15.98 | **16.47** |
| interceptions_per_10min | 18.97 | 19.30 | **19.14** |
| tackle_attempts_per_10min | 34.95 | 29.62 | **32.28** |
| tackle_success_pct | 61.77 | 65.05 | **63.41** |
| tackles_won_per_10min | 21.63 | 19.30 | **20.47** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.35 | 0.31 | **0.33** |
| closing_down_median_s | 0.09 | 0.04 | **0.06** |
| closing_down_unpressed_pct | 48.72 | 48.43 | **48.58** |
| pressure_share_pct | 26.48 | 30.23 | **28.35** |
| receptions_per_10min | 229.4 | 235.0 | **232.2** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 6.83 | 12.17 | **9.50** |
| goals_within_10s_per_10min | 1.00 | 1.33 | **1.16** |
| high_turnovers_won_per_10min | 13.31 | 10.98 | **12.15** |
| shot_pct_of_high_turnovers | 46.09 | 57.93 | **52.01** |
| shots_within_10s_per_10min | 6.33 | 6.66 | **6.49** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 2 | 1 | **1.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.67 | 2.33 | **2** |
| fouls.challenge_per_10min | 1 | 2.33 | **1.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0 | **0.17** |
| fouls.impeding_per_10min | 0.33 | 0 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.67 | 2.33 | **2** |
| fouls_per_yellow | NaN | 3.50 | **3.50** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.33 | 0.33 | **0.33** |
| penalties_conceded | 0.33 | 0.33 | **0.33** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0.67 | **0.33** |
| yellow_cards_per_10min | 0 | 0.67 | **0.33** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 19.64 | 14.98 | **17.31** |
| controlled_player_episodes_per_10min | 77.56 | 79.55 | **78.56** |
| episodes_per_10min | 116.8 | 116.8 | **116.8** |
| initiated_per_10min | 57.93 | 58.91 | **58.42** |
| off_ball_episodes_per_10min | 82.22 | 82.22 | **82.22** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 38.89 | 37.04 | **37.96** |
| catches | 2.67 | 3.33 | **3** |
| claims_non_save | 2 | 0.67 | **1.33** |
| dive.count | 12 | 10.67 | **11.33** |
| dive.down_max_ticks | 31.67 | 30.67 | **31.17** |
| dive.down_mean_ticks | 12.82 | 14.64 | **13.73** |
| dive.duration_max_ticks | 39.33 | 47.33 | **43.33** |
| dive.duration_mean_ticks | 23.18 | 25.29 | **24.24** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 17.91 | 9.49 | **13.70** |
| dive.live_ball_down.airborne_ticks_per_10min | 122.2 | 122.5 | **122.4** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 136.6 | 140.2 | **138.4** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 23.30 | 23.96 | **23.63** |
| dive.live_ball_down_ticks | 160 | 164.3 | **162.2** |
| dive.live_ball_down_ticks_per_10min | 159.9 | 164.1 | **162.0** |
| dive.per_10min | 11.99 | 10.65 | **11.32** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 49.21 | 53.36 | **51.29** |
| excursion_mean_s | 0.35 | 0.07 | **0.21** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 4.67 | 4 | **4.33** |
| goals_conceded | 3.33 | 2.67 | **3** |
| goals_conceded_gk_gt3m_off_line | 2 | 1.33 | **1.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.76 | 1.93 | **1.84** |
| hands.hold_mean_s | 1.19 | 1.55 | **1.37** |
| hands.holds | 3.67 | 3.67 | **3.67** |
| line_dist_at_conceded_shot_mean_m | 3.64 | 3.22 | **3.43** |
| line_dist_max_m | 5.71 | 5.50 | **5.61** |
| line_dist_mean_m | 3.10 | 3.08 | **3.09** |
| parries | 4.33 | 5 | **4.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.06 | 0.01 | **0.03** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 1 | 0.33 | **0.67** |
| rush_per_10min | 1.00 | 0.33 | **0.67** |
| saves | 7.33 | 9 | **8.17** |
| tips_over | 0.33 | 0.67 | **0.50** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 6.22 | 6.19 | **6.20** |
| attacking.anchor_dist_m.forward | 12.65 | 13.62 | **13.14** |
| attacking.anchor_dist_m.goalkeeper | 1.16 | 1.16 | **1.16** |
| attacking.anchor_dist_m.midfielder | 15.35 | 16.31 | **15.83** |
| attacking.anchor_dist_shape_m.defender | 6.11 | 6.55 | **6.33** |
| attacking.anchor_dist_shape_m.forward | 9.05 | 9.33 | **9.19** |
| attacking.anchor_dist_shape_m.midfielder | 10.33 | 11.43 | **10.88** |
| attacking.bbox_area_m2 | 357.6 | 341.6 | **349.6** |
| attacking.bbox_depth_m | 21.78 | 21.31 | **21.54** |
| attacking.bbox_width_m | 16.18 | 15.73 | **15.96** |
| attacking.length_m | 21.78 | 21.31 | **21.54** |
| attacking.nearest_mate_mean_m | 11.00 | 10.77 | **10.89** |
| attacking.nearest_mate_p10_m | 3.79 | 3.79 | **3.79** |
| attacking.pct_of_open_play | 50.88 | 49.12 | **50** |
| attacking.stretch_m | 10.05 | 9.79 | **9.92** |
| attacking.width_m | 16.18 | 15.73 | **15.96** |
| defending.anchor_dist_m.defender | 6.71 | 6.50 | **6.60** |
| defending.anchor_dist_m.forward | 15.27 | 15.54 | **15.41** |
| defending.anchor_dist_m.goalkeeper | 1.33 | 1.34 | **1.34** |
| defending.anchor_dist_m.midfielder | 14.24 | 14.28 | **14.26** |
| defending.anchor_dist_shape_m.defender | 7.93 | 8.06 | **8.00** |
| defending.anchor_dist_shape_m.forward | 9.52 | 9.48 | **9.50** |
| defending.anchor_dist_shape_m.midfielder | 9.20 | 9.40 | **9.30** |
| defending.bbox_area_m2 | 284.7 | 273.0 | **278.9** |
| defending.bbox_depth_m | 17.51 | 16.60 | **17.05** |
| defending.bbox_width_m | 15.82 | 16.04 | **15.93** |
| defending.length_m | 17.51 | 16.60 | **17.05** |
| defending.line_x_std_m | 5.56 | 4.97 | **5.27** |
| defending.line_x_variance_m2 | 50.62 | 40.94 | **45.78** |
| defending.nearest_mate_mean_m | 9.93 | 9.83 | **9.88** |
| defending.nearest_mate_p10_m | 4.18 | 4.11 | **4.15** |
| defending.pct_of_open_play | 49.12 | 50.88 | **50** |
| defending.pct_outfield_behind_ball | 65.92 | 67.13 | **66.52** |
| defending.stretch_m | 8.74 | 8.52 | **8.63** |
| defending.swarm2_pct | 0.84 | 0.71 | **0.78** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.82 | 16.04 | **15.93** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 37.94 | 38.94 | **38.44** |
| counterpress_pct | 55.95 | 56.39 | **56.17** |
| forward_recovery_speed_mps_0_5s | 6.42 | 6.22 | **6.32** |
| forward_sprint_share_0_5s | 58.61 | 55.41 | **57.01** |
| forward_sprint_share_0_5s_7mps | 48.55 | 45.31 | **46.93** |
| forwards_staying_high_mean | 0.76 | 0.80 | **0.78** |
| in_shape_at_turnover_pct | 54.10 | 50.25 | **52.17** |
| mid_recovery_speed_mps_0_5s | 6.35 | 6.22 | **6.29** |
| mid_sprint_share_0_5s | 59.58 | 57.52 | **58.55** |
| mid_sprint_share_0_5s_7mps | 50.22 | 47.76 | **48.99** |
| outfield_stamina_end_permille | 912.8 | 928.2 | **920.5** |
| pct_outfield_behind_ball_at_3s | 64.90 | 62.23 | **63.56** |
| pct_outfield_behind_ball_at_6s | 68.55 | 69.43 | **68.99** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 17.12 | 16.38 | **16.75** |
| time_to_shape_s | 0.64 | 0.58 | **0.61** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 28.63 | 28.59 | **28.61** |
| time_to_shape_static_s | 0.55 | 0.44 | **0.49** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.45 | 21.22 | **21.33** |
| cluster_pct | 3.49 | 4.22 | **3.86** |
| depth_m | 22.76 | 22.85 | **22.80** |
| forward_options_mean | 0.22 | 0.22 | **0.22** |
| nearest_option_dist_m | 12.41 | 12.15 | **12.28** |
| open_options_mean | 1.17 | 1.20 | **1.19** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 69.16 | 64.41 | **66.78** |
| passes_completed_tracked | 173.7 | 171.7 | **172.7** |
| release_pass_completed_pct | 61.97 | 64.02 | **62.99** |
| releases_per_10min | 15.31 | 18.30 | **16.81** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 4.33 | 2.33 | **3.33** |
| ticks_with_le1_option_pct | 60.93 | 61.85 | **61.39** |
| width_m | 15.91 | 15.27 | **15.59** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 14.29 | 14.55 | **14.42** |
| accel_gt10_pct | 48.68 | 49.23 | **48.96** |
| accel_mean_mps2 | 14.19 | 14.42 | **14.31** |
| class_time_pct.0 | 13.02 | 12.76 | **12.89** |
| class_time_pct.1 | 7.06 | 7.25 | **7.16** |
| class_time_pct.2 | 62.50 | 62.43 | **62.47** |
| class_time_pct.3 | 17.43 | 17.56 | **17.49** |
| dspeed_max_mps_per_tick | 6.46 | 6.79 | **6.63** |
| heading_change_p95_deg_per_tick_gt3mps | 5.15 | 5.16 | **5.15** |
| heading_change_pct.0_10 | 97.27 | 97.15 | **97.21** |
| heading_change_pct.10_45 | 2.72 | 2.84 | **2.78** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 15.40 | 15.55 | **15.47** |
| lateral_accel_mean_mps2 | 9.45 | 9.55 | **9.50** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 111.6 | 108.1 | **109.8** |
| side_flips_by_class.0_share_pct | 41.47 | 39.53 | **40.50** |
| side_flips_by_class.1_per_player_min | 35.06 | 35.13 | **35.09** |
| side_flips_by_class.1_share_pct | 7.08 | 7.32 | **7.20** |
| side_flips_by_class.2_per_player_min | 23.90 | 24.62 | **24.26** |
| side_flips_by_class.2_share_pct | 42.69 | 44.06 | **43.37** |
| side_flips_by_class.3_per_player_min | 17.58 | 18.07 | **17.82** |
| side_flips_by_class.3_share_pct | 8.76 | 9.09 | **8.93** |
| side_flips_cause.desired_per_player_min | 16.24 | 15.30 | **15.77** |
| side_flips_cause.filter_per_player_min | 15.24 | 15.76 | **15.50** |
| side_flips_cause.limiter_per_player_min | 1.51 | 1.60 | **1.55** |
| side_flips_cause.sampler_per_player_min | 2.03 | 2.23 | **2.13** |
| side_flips_per_player_min | 35.02 | 34.88 | **34.95** |
| side_flips_schmitt_per_player_min | 44.87 | 45.13 | **45.00** |
| side_flips_speed_ge3_per_player_min | 44.61 | 44.00 | **44.30** |
| side_flips_speed_lt3_per_player_min | 15.24 | 15.67 | **15.45** |
| speed_oscillation_pct | 5.75 | 5.90 | **5.82** |
| turn_rate_mean_deg_per_s | 120.9 | 122.3 | **121.6** |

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
| correction_vel_corrected_p50_mps | 0.34 | 0.36 | **0.35** |
| correction_vel_corrected_p99_mps | 12.73 | 12.80 | **12.77** |
| correction_vel_corrected_pct | 0.10 | 0.11 | **0.11** |
| correction_vel_max_mps | 13.36 | 14.88 | **14.12** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.06 | 0.07 | **0.06** |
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
| cruise_over72_pct | 36.42 | 36.53 | **36.47** |
| dual_chaser_pct_of_loose | 21.86 | 21.49 | **21.67** |
| dual_chaser_ticks_per_min | 437.6 | 430.4 | **434.0** |
| engagers3_pct_of_carrier_ticks | 0.14 | 0.09 | **0.11** |
| engagers3_ticks_per_min | 1.13 | 0.67 | **0.90** |
| mark_steal_per_defender_min | 0.30 | 0.45 | **0.38** |
| max_simultaneous_chasers | 4.67 | 4.67 | **4.67** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 14 | 12.33 | **13.17** |
| headers_clear | 3.33 | 1.67 | **2.50** |
| headers_pass | 8 | 9.33 | **8.67** |
| headers_shot | 2.67 | 1.33 | **2** |
| jumps_gk | 9.67 | 8 | **8.83** |
| jumps_outfield | 28.33 | 24.33 | **26.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 21.54 | 17.05 | 31-46 |
| width_m | 15.96 | 15.93 | 35-48 |
| stretch_m | 9.92 | 8.63 | 7-16 |
| nearest_mate_mean_m | 10.89 | 9.88 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.79 | 4.15 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 11v11 amateur vs amateur (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `95e36270643c7008` | |
| 2 | `152ea21e1c9898cd` | |
| 3 | `96d9b1cd377692a5` | |

Match meta (mean over seeds): goals_total = 2.67, open_play_minutes = 10.00, open_play_pct_of_ticks = 96.07, shots_total = 15.67, ticks_simulated = 37489.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 0.67 | **1** |
| goals | 1.67 | 1 | **1.33** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 83.37 | 82.62 | **83.00** |
| possession_pct | 51.70 | 48.30 | **50** |
| shots | 7.33 | 8.33 | **7.83** |
| shots_on_target | 3.33 | 3.67 | **3.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 7.33 | 8.33 | **7.83** |
| goals_per_shot | 0.22 | 0.09 | **0.16** |
| mean_distance_m | 11.13 | 12.10 | **11.61** |
| outside_box_pct | 0 | 3.33 | **1.67** |
| penalties | 0 | 0 | **0** |
| per_10min | 7.33 | 8.33 | **7.83** |
| sot_pct | 47.78 | 40.15 | **43.96** |
| xg | 1.61 | 1.32 | **1.46** |
| xg_per_10min | 1.61 | 1.32 | **1.46** |
| xg_per_shot | 0.21 | 0.16 | **0.18** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 127.6 | 132.3 | **130.0** |
| clearances_per_10min | 4.00 | 3.33 | **3.67** |
| completion.ground_pct | 88.61 | 85.88 | **87.24** |
| completion.lofted_pct | 38.42 | 39.75 | **39.08** |
| completion.switch_pct | 100 | NaN | **100** |
| completion.through_pct | 83.83 | 78.56 | **81.20** |
| completion_pct | 80.40 | 77.03 | **78.72** |
| forward_share_pct | 72.56 | 71.95 | **72.25** |
| ground_share_pct | 66.58 | 60.89 | **63.73** |
| intercepted_pct | 18.29 | 17.16 | **17.72** |
| lofted_share_pct | 14.34 | 15.61 | **14.97** |
| mean_length_m | 15.31 | 15.34 | **15.33** |
| restart_passes_per_10min | 7.66 | 9.33 | **8.50** |
| switch_share_pct | 0.26 | 0 | **0.13** |
| through_share_pct | 19.08 | 23.51 | **21.29** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 17.99 | 18.33 | **18.16** |
| interceptions_per_10min | 22.66 | 23.33 | **22.99** |
| tackle_attempts_per_10min | 2.00 | 3.00 | **2.50** |
| tackle_success_pct | 72.22 | 88.89 | **80.56** |
| tackles_won_per_10min | 1.33 | 2.67 | **2.00** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.46 | 0.46 | **0.46** |
| closing_down_median_s | 0.14 | 0.14 | **0.14** |
| closing_down_unpressed_pct | 54.71 | 58.87 | **56.79** |
| pressure_share_pct | 30.74 | 31.17 | **30.96** |
| receptions_per_10min | 139.6 | 138.0 | **138.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 3.70 | **1.85** |
| goals_within_10s_per_10min | 0 | 0.33 | **0.17** |
| high_turnovers_won_per_10min | 4.33 | 6.66 | **5.50** |
| shot_pct_of_high_turnovers | 27.78 | 50.66 | **39.22** |
| shots_within_10s_per_10min | 1.33 | 4.00 | **2.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.67 | **0.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 0.67 | **1** |
| fouls.challenge_per_10min | 0.67 | 0.33 | **0.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.67 | 0.33 | **0.50** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 0.67 | **1.00** |
| fouls_per_yellow | 2 | 1 | **1.50** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.33 | 0.33 | **0.33** |
| yellow_cards_per_10min | 0.33 | 0.33 | **0.33** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 6.66 | 8.00 | **7.33** |
| controlled_player_episodes_per_10min | 73.98 | 74.97 | **74.48** |
| episodes_per_10min | 102.3 | 102.3 | **102.3** |
| initiated_per_10min | 49.32 | 52.98 | **51.15** |
| off_ball_episodes_per_10min | 87.64 | 87.64 | **87.64** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 50 | 41.67 | **45.83** |
| catches | 1.67 | 0.67 | **1.17** |
| claims_non_save | 1 | 0.67 | **0.83** |
| dive.count | 3 | 1 | **2** |
| dive.down_max_ticks | 37.67 | 3 | **20.33** |
| dive.down_mean_ticks | 24.11 | 5.33 | **14.72** |
| dive.duration_max_ticks | 51.33 | 10.67 | **31** |
| dive.duration_mean_ticks | 35.76 | 21.33 | **28.54** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 0 | 0 | **0** |
| dive.live_ball_down.airborne_ticks_per_10min | 39.64 | 9.32 | **24.48** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 43.64 | 9.99 | **26.81** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 7.66 | 2.66 | **5.16** |
| dive.live_ball_down_ticks | 51.33 | 12.67 | **32** |
| dive.live_ball_down_ticks_per_10min | 51.30 | 12.65 | **31.98** |
| dive.per_10min | 3.00 | 1.00 | **2.00** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 71 | 46.67 | **58.83** |
| excursion_mean_s | 0.94 | 0.98 | **0.96** |
| excursions_gt1s_per_10min | 1.67 | 1.67 | **1.67** |
| gathers | 2.67 | 1.33 | **2** |
| goals_conceded | 1 | 1.67 | **1.33** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 0.67 | **0.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.71 | 0.38 | **1.05** |
| hands.hold_mean_s | 1.48 | 0.38 | **0.93** |
| hands.holds | 1.67 | 1 | **1.33** |
| line_dist_at_conceded_shot_mean_m | 3.47 | 3.57 | **3.52** |
| line_dist_max_m | 8.17 | 7.81 | **7.99** |
| line_dist_mean_m | 4.42 | 4.51 | **4.46** |
| parries | 2.67 | 1 | **1.83** |
| parry_central_rest_pct | 10 | 0 | **5** |
| pct_outside_6yd | 0.67 | 0.66 | **0.66** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 4.33 | 4 | **4.17** |
| rush_per_10min | 4.33 | 4.00 | **4.16** |
| saves | 4.67 | 1.67 | **3.17** |
| tips_over | 0.33 | 0 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.56 | 20.26 | **19.41** |
| attacking.anchor_dist_m.forward | 23.87 | 21.24 | **22.56** |
| attacking.anchor_dist_m.goalkeeper | 2.20 | 2.20 | **2.20** |
| attacking.anchor_dist_m.midfielder | 17.43 | 17.43 | **17.43** |
| attacking.anchor_dist_shape_m.defender | 14.38 | 15.24 | **14.81** |
| attacking.anchor_dist_shape_m.forward | 17.47 | 15.52 | **16.49** |
| attacking.anchor_dist_shape_m.midfielder | 10.28 | 10.31 | **10.30** |
| attacking.bbox_area_m2 | 1938.5 | 2022.5 | **1980.5** |
| attacking.bbox_depth_m | 42.25 | 42.64 | **42.44** |
| attacking.bbox_width_m | 44.71 | 46.08 | **45.39** |
| attacking.length_m | 42.25 | 42.64 | **42.44** |
| attacking.nearest_mate_mean_m | 12.16 | 12.38 | **12.27** |
| attacking.nearest_mate_p10_m | 5.97 | 5.70 | **5.84** |
| attacking.pct_of_open_play | 50.19 | 49.81 | **50** |
| attacking.stretch_m | 19.56 | 19.83 | **19.70** |
| attacking.width_m | 44.71 | 46.08 | **45.39** |
| defending.anchor_dist_m.defender | 16.67 | 19.67 | **18.17** |
| defending.anchor_dist_m.forward | 26.35 | 24.79 | **25.57** |
| defending.anchor_dist_m.goalkeeper | 2.50 | 2.52 | **2.51** |
| defending.anchor_dist_m.midfielder | 16.95 | 18.67 | **17.81** |
| defending.anchor_dist_shape_m.defender | 15.03 | 16.79 | **15.91** |
| defending.anchor_dist_shape_m.forward | 18.05 | 17.55 | **17.80** |
| defending.anchor_dist_shape_m.midfielder | 9.35 | 10.68 | **10.01** |
| defending.bbox_area_m2 | 1460.1 | 1434.2 | **1447.1** |
| defending.bbox_depth_m | 37.40 | 36.06 | **36.73** |
| defending.bbox_width_m | 37.35 | 37.58 | **37.46** |
| defending.length_m | 37.40 | 36.06 | **36.73** |
| defending.line_x_std_m | 4.97 | 5.00 | **4.99** |
| defending.line_x_variance_m2 | 50.07 | 51.17 | **50.62** |
| defending.nearest_mate_mean_m | 10.78 | 10.47 | **10.63** |
| defending.nearest_mate_p10_m | 5.98 | 5.61 | **5.80** |
| defending.pct_of_open_play | 49.81 | 50.19 | **50** |
| defending.pct_outfield_behind_ball | 74.16 | 74.06 | **74.11** |
| defending.stretch_m | 16.76 | 16.33 | **16.55** |
| defending.swarm2_pct | 0.03 | 0.32 | **0.18** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.35 | 37.58 | **37.46** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 17.99 | 16.66 | **17.33** |
| counterpress_pct | 30.90 | 39.59 | **35.24** |
| forward_recovery_speed_mps_0_5s | 7.24 | 7.40 | **7.32** |
| forward_sprint_share_0_5s | 69.55 | 71.37 | **70.46** |
| forward_sprint_share_0_5s_7mps | 62.30 | 64.79 | **63.54** |
| forwards_staying_high_mean | 1.17 | 1.44 | **1.31** |
| in_shape_at_turnover_pct | 43.74 | 34.13 | **38.93** |
| mid_recovery_speed_mps_0_5s | 6.44 | 6.71 | **6.57** |
| mid_sprint_share_0_5s | 59.84 | 62.48 | **61.16** |
| mid_sprint_share_0_5s_7mps | 51.14 | 54.55 | **52.85** |
| outfield_stamina_end_permille | 940.6 | 936.6 | **938.6** |
| pct_outfield_behind_ball_at_3s | 72.73 | 73.73 | **73.23** |
| pct_outfield_behind_ball_at_6s | 77.49 | 78.92 | **78.20** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 8.47 | 16.10 | **12.28** |
| time_to_shape_s | 1.48 | 1.72 | **1.60** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 25.04 | 23.91 | **24.47** |
| time_to_shape_static_s | 0.96 | 1.48 | **1.22** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.31 | 18.42 | **18.86** |
| cluster_pct | 2.81 | 6.03 | **4.42** |
| depth_m | 42.85 | 42.12 | **42.48** |
| forward_options_mean | 0.66 | 0.67 | **0.67** |
| nearest_option_dist_m | 12.74 | 13.16 | **12.95** |
| open_options_mean | 3.08 | 3.17 | **3.13** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 71.17 | 67.24 | **69.21** |
| passes_completed_tracked | 102 | 102.7 | **102.3** |
| release_pass_completed_pct | 33.33 | 8.33 | **20.83** |
| releases_per_10min | 2.00 | 3.00 | **2.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.33 | 1.33 | **0.83** |
| ticks_with_le1_option_pct | 29.36 | 25.54 | **27.45** |
| width_m | 45.24 | 46.79 | **46.01** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.83 | 10.88 | **10.85** |
| accel_gt10_pct | 39.94 | 40.30 | **40.12** |
| accel_mean_mps2 | 10.83 | 10.88 | **10.85** |
| class_time_pct.0 | 5.75 | 5.60 | **5.68** |
| class_time_pct.1 | 3.09 | 3.24 | **3.16** |
| class_time_pct.2 | 66.50 | 67.77 | **67.14** |
| class_time_pct.3 | 24.65 | 23.39 | **24.02** |
| dspeed_max_mps_per_tick | 6.32 | 6.44 | **6.38** |
| heading_change_p95_deg_per_tick_gt3mps | 4.05 | 4.09 | **4.07** |
| heading_change_pct.0_10 | 98.56 | 98.45 | **98.50** |
| heading_change_pct.10_45 | 1.43 | 1.55 | **1.49** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0 | **0.00** |
| heading_sign_flips_per_player_min | 4.94 | 5.29 | **5.12** |
| lateral_accel_mean_mps2 | 6.73 | 6.75 | **6.74** |
| reversals_per_player_min | 0.00 | 0 | **0.00** |
| side_flips_by_class.0_per_player_min | 83.20 | 84.05 | **83.62** |
| side_flips_by_class.0_share_pct | 34.59 | 33.87 | **34.23** |
| side_flips_by_class.1_per_player_min | 23.56 | 23.84 | **23.70** |
| side_flips_by_class.1_share_pct | 5.24 | 5.55 | **5.40** |
| side_flips_by_class.2_per_player_min | 9.46 | 9.29 | **9.38** |
| side_flips_by_class.2_share_pct | 45.32 | 45.37 | **45.34** |
| side_flips_by_class.3_per_player_min | 8.36 | 9.01 | **8.68** |
| side_flips_by_class.3_share_pct | 14.85 | 15.21 | **15.03** |
| side_flips_cause.desired_per_player_min | 4.80 | 4.80 | **4.80** |
| side_flips_cause.filter_per_player_min | 7.83 | 7.83 | **7.83** |
| side_flips_cause.limiter_per_player_min | 0.58 | 0.65 | **0.62** |
| side_flips_cause.sampler_per_player_min | 0.65 | 0.61 | **0.63** |
| side_flips_per_player_min | 13.86 | 13.89 | **13.88** |
| side_flips_schmitt_per_player_min | 32.41 | 32.56 | **32.49** |
| side_flips_speed_ge3_per_player_min | 16.21 | 15.72 | **15.97** |
| side_flips_speed_lt3_per_player_min | 7.20 | 8.46 | **7.83** |
| speed_oscillation_pct | 3.48 | 3.59 | **3.54** |
| turn_rate_mean_deg_per_s | 87.50 | 88.70 | **88.10** |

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
| correction_vel_corrected_p50_mps | 0.38 | 0.39 | **0.39** |
| correction_vel_corrected_p99_mps | 8.47 | 6.90 | **7.69** |
| correction_vel_corrected_pct | 0.04 | 0.04 | **0.04** |
| correction_vel_max_mps | 11.17 | 9.41 | **10.29** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.02 | 0.02 | **0.02** |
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
| cruise_over72_pct | 37.29 | 38.33 | **37.81** |
| dual_chaser_pct_of_loose | 16.02 | 16.44 | **16.23** |
| dual_chaser_ticks_per_min | 356.0 | 365.7 | **360.8** |
| engagers3_pct_of_carrier_ticks | 0 | 0.03 | **0.02** |
| engagers3_ticks_per_min | 0 | 0.23 | **0.12** |
| mark_steal_per_defender_min | 0.05 | 0.15 | **0.10** |
| max_simultaneous_chasers | 4.33 | 4.33 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 10 | 15 | **12.50** |
| headers_clear | 0.33 | 0.67 | **0.50** |
| headers_pass | 9.67 | 12 | **10.83** |
| headers_shot | 0 | 2.33 | **1.17** |
| jumps_gk | 4.67 | 1.67 | **3.17** |
| jumps_outfield | 26.67 | 28.67 | **27.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 42.44 | 36.73 | 31-46 |
| width_m | 45.39 | 37.46 | 35-48 |
| stretch_m | 19.70 (outside) | 16.55 (outside) | 7-16 |
| nearest_mate_mean_m | 12.27 | 10.63 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.84 | 5.80 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 semi_pro vs semi_pro (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty semi_pro --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `5f924ed23305348f` | |
| 2 | `daa678bb5923432a` | |
| 3 | `781fc235f993d583` | |

Match meta (mean over seeds): goals_total = 3.67, open_play_minutes = 10, open_play_pct_of_ticks = 95.45, shots_total = 13, ticks_simulated = 37723.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 2 | 0.33 | **1.17** |
| goals | 2 | 1.67 | **1.83** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 78.39 | 81.44 | **79.91** |
| possession_pct | 49.60 | 50.40 | **50** |
| shots | 6.33 | 6.67 | **6.50** |
| shots_on_target | 3 | 3.33 | **3.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 6.33 | 6.67 | **6.50** |
| goals_per_shot | 0.33 | 0.26 | **0.29** |
| mean_distance_m | 12.05 | 13.54 | **12.80** |
| outside_box_pct | 8.47 | 17.78 | **13.12** |
| penalties | 0.33 | 0.33 | **0.33** |
| per_10min | 6.33 | 6.67 | **6.50** |
| sot_pct | 43.92 | 36.19 | **40.05** |
| xg | 1.62 | 1.36 | **1.49** |
| xg_per_10min | 1.62 | 1.36 | **1.49** |
| xg_per_shot | 0.28 | 0.19 | **0.23** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 147.7 | 161 | **154.3** |
| clearances_per_10min | 8.67 | 2 | **5.33** |
| completion.ground_pct | 91.16 | 93.28 | **92.22** |
| completion.lofted_pct | 49.75 | 31.23 | **40.49** |
| completion.switch_pct | 0 | 0 | **0** |
| completion.through_pct | 83.06 | 88.68 | **85.87** |
| completion_pct | 77.76 | 76.24 | **77.00** |
| forward_share_pct | 70.19 | 66.42 | **68.31** |
| ground_share_pct | 36.57 | 34.31 | **35.44** |
| intercepted_pct | 19.81 | 18.82 | **19.31** |
| lofted_share_pct | 24.75 | 24.22 | **24.49** |
| mean_length_m | 16.09 | 16.27 | **16.18** |
| restart_passes_per_10min | 6.67 | 8 | **7.33** |
| switch_share_pct | 0.24 | 0.62 | **0.43** |
| through_share_pct | 38.68 | 41.46 | **40.07** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 24.33 | 26.67 | **25.50** |
| interceptions_per_10min | 29.67 | 29 | **29.33** |
| tackle_attempts_per_10min | 11.67 | 14 | **12.83** |
| tackle_success_pct | 57.87 | 58.52 | **58.19** |
| tackles_won_per_10min | 7.33 | 8.33 | **7.83** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.33 | 0.39 | **0.36** |
| closing_down_median_s | 0.04 | 0.02 | **0.03** |
| closing_down_unpressed_pct | 50.55 | 56.19 | **53.37** |
| pressure_share_pct | 29.76 | 26.19 | **27.97** |
| receptions_per_10min | 170.7 | 163 | **166.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 2.78 | **1.39** |
| goals_within_10s_per_10min | 0 | 0.33 | **0.17** |
| high_turnovers_won_per_10min | 6 | 13.33 | **9.67** |
| shot_pct_of_high_turnovers | 23.61 | 11.84 | **17.73** |
| shots_within_10s_per_10min | 1.67 | 1.67 | **1.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 1 | **0.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 2 | 0.33 | **1.17** |
| fouls.challenge_per_10min | 0.67 | 0 | **0.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 1.33 | 0.33 | **0.83** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 2 | 0.33 | **1.17** |
| fouls_per_yellow | 3 | NaN | **3** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.33 | 0.33 | **0.33** |
| penalties_conceded | 0.33 | 0.33 | **0.33** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.33 | 0 | **0.17** |
| yellow_cards_per_10min | 0.33 | 0 | **0.17** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 13.33 | 10.33 | **11.83** |
| controlled_player_episodes_per_10min | 97.33 | 96.33 | **96.83** |
| episodes_per_10min | 137.3 | 137.3 | **137.3** |
| initiated_per_10min | 69.67 | 67.67 | **68.67** |
| off_ball_episodes_per_10min | 113.7 | 113.7 | **113.7** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 20 | 62.50 | **41.25** |
| catches | 0.67 | 0.67 | **0.67** |
| claims_non_save | 1 | 0 | **0.50** |
| dive.count | 4.33 | 2 | **3.17** |
| dive.down_max_ticks | 34 | 29.33 | **31.67** |
| dive.down_mean_ticks | 21 | 26.12 | **23.56** |
| dive.duration_max_ticks | 52 | 41.67 | **46.83** |
| dive.duration_mean_ticks | 29 | 34.50 | **31.75** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0.33 | **0.33** |
| dive.in_goal_scored_pct | 45.83 | 25 | **35.42** |
| dive.live_ball_down.airborne_ticks_per_10min | 41.67 | 19.67 | **30.67** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 47.33 | 20.33 | **33.83** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 1.33 | 1.67 | **1.50** |
| dive.live_ball_down_ticks | 48.67 | 22 | **35.33** |
| dive.live_ball_down_ticks_per_10min | 48.67 | 22 | **35.33** |
| dive.per_10min | 4.33 | 2 | **3.17** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 56.71 | 73.25 | **64.98** |
| excursion_mean_s | 0.78 | 0.90 | **0.84** |
| excursions_gt1s_per_10min | 1.33 | 1.33 | **1.33** |
| gathers | 1.67 | 0.67 | **1.17** |
| goals_conceded | 1.67 | 2 | **1.83** |
| goals_conceded_gk_gt3m_off_line | 1 | 0.67 | **0.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.56 | 1.09 | **0.82** |
| hands.hold_mean_s | 0.72 | 1.63 | **1.17** |
| hands.holds | 1.33 | 0.67 | **1** |
| line_dist_at_conceded_shot_mean_m | 3.38 | 2.61 | **2.99** |
| line_dist_max_m | 7.20 | 7.52 | **7.36** |
| line_dist_mean_m | 4.47 | 4.59 | **4.53** |
| parries | 1.33 | 1 | **1.17** |
| parry_central_rest_pct | 16.67 | 0 | **8.33** |
| pct_outside_6yd | 0.59 | 0.53 | **0.56** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 3.67 | 3.67 | **3.67** |
| rush_per_10min | 3.67 | 3.67 | **3.67** |
| saves | 2.33 | 1.67 | **2** |
| tips_over | 0.33 | 0 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.06 | 21.42 | **20.24** |
| attacking.anchor_dist_m.forward | 24.59 | 24.12 | **24.35** |
| attacking.anchor_dist_m.goalkeeper | 2.26 | 2.24 | **2.25** |
| attacking.anchor_dist_m.midfielder | 16.45 | 16.86 | **16.65** |
| attacking.anchor_dist_shape_m.defender | 15.57 | 15.29 | **15.43** |
| attacking.anchor_dist_shape_m.forward | 18.20 | 19.13 | **18.67** |
| attacking.anchor_dist_shape_m.midfielder | 9.45 | 9.71 | **9.58** |
| attacking.bbox_area_m2 | 1835.9 | 1864.3 | **1850.1** |
| attacking.bbox_depth_m | 40.71 | 39.99 | **40.35** |
| attacking.bbox_width_m | 43.76 | 45.18 | **44.47** |
| attacking.length_m | 40.71 | 39.99 | **40.35** |
| attacking.nearest_mate_mean_m | 11.84 | 11.81 | **11.82** |
| attacking.nearest_mate_p10_m | 5.77 | 5.54 | **5.66** |
| attacking.pct_of_open_play | 48.72 | 51.28 | **50** |
| attacking.stretch_m | 19.04 | 19.01 | **19.02** |
| attacking.width_m | 43.76 | 45.18 | **44.47** |
| defending.anchor_dist_m.defender | 17.29 | 18.65 | **17.97** |
| defending.anchor_dist_m.forward | 29.17 | 27.00 | **28.09** |
| defending.anchor_dist_m.goalkeeper | 2.52 | 2.50 | **2.51** |
| defending.anchor_dist_m.midfielder | 17.41 | 17.29 | **17.35** |
| defending.anchor_dist_shape_m.defender | 16.70 | 15.95 | **16.33** |
| defending.anchor_dist_shape_m.forward | 19.77 | 19.88 | **19.82** |
| defending.anchor_dist_shape_m.midfielder | 8.75 | 9.38 | **9.06** |
| defending.bbox_area_m2 | 1365.3 | 1409.4 | **1387.3** |
| defending.bbox_depth_m | 35.22 | 35.42 | **35.32** |
| defending.bbox_width_m | 37.17 | 37.82 | **37.49** |
| defending.length_m | 35.22 | 35.42 | **35.32** |
| defending.line_x_std_m | 4.99 | 5.02 | **5.00** |
| defending.line_x_variance_m2 | 48.27 | 48.09 | **48.18** |
| defending.nearest_mate_mean_m | 10.26 | 10.43 | **10.35** |
| defending.nearest_mate_p10_m | 5.66 | 5.66 | **5.66** |
| defending.pct_of_open_play | 51.28 | 48.72 | **50** |
| defending.pct_outfield_behind_ball | 70.11 | 73.36 | **71.73** |
| defending.stretch_m | 16.19 | 16.35 | **16.27** |
| defending.swarm2_pct | 0.08 | 0.08 | **0.08** |
| defending.swarm3_pct | 0.03 | 0 | **0.01** |
| defending.width_m | 37.17 | 37.82 | **37.49** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 27.67 | 20.67 | **24.17** |
| counterpress_pct | 54.14 | 52.50 | **53.32** |
| forward_recovery_speed_mps_0_5s | 6.99 | 7.21 | **7.10** |
| forward_sprint_share_0_5s | 65.03 | 68.37 | **66.70** |
| forward_sprint_share_0_5s_7mps | 57.12 | 60.60 | **58.86** |
| forwards_staying_high_mean | 1.56 | 1.09 | **1.32** |
| in_shape_at_turnover_pct | 47.63 | 54.10 | **50.86** |
| mid_recovery_speed_mps_0_5s | 6.46 | 6.66 | **6.56** |
| mid_sprint_share_0_5s | 59.38 | 62.10 | **60.74** |
| mid_sprint_share_0_5s_7mps | 49.25 | 53.22 | **51.24** |
| outfield_stamina_end_permille | 915.0 | 914.8 | **914.9** |
| pct_outfield_behind_ball_at_3s | 68.88 | 75.88 | **72.38** |
| pct_outfield_behind_ball_at_6s | 75.80 | 82.81 | **79.31** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 11.80 | 13.89 | **12.84** |
| time_to_shape_s | 1.20 | 1.00 | **1.10** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 24.45 | 12.78 | **18.61** |
| time_to_shape_static_s | 0.88 | 0.85 | **0.86** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 17.44 | 17.78 | **17.61** |
| cluster_pct | 5.15 | 6.97 | **6.06** |
| depth_m | 39.96 | 39.37 | **39.67** |
| forward_options_mean | 0.66 | 0.59 | **0.63** |
| nearest_option_dist_m | 13.12 | 12.79 | **12.95** |
| open_options_mean | 3.44 | 3.30 | **3.37** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 69.05 | 66.88 | **67.97** |
| passes_completed_tracked | 116.7 | 122.7 | **119.7** |
| release_pass_completed_pct | 15.87 | 58.33 | **37.10** |
| releases_per_10min | 4.33 | 6 | **5.17** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.67 | 2 | **1.33** |
| ticks_with_le1_option_pct | 24.25 | 26.91 | **25.58** |
| width_m | 43.67 | 44.92 | **44.29** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.37 | 11.20 | **11.28** |
| accel_gt10_pct | 42.57 | 41.68 | **42.13** |
| accel_mean_mps2 | 11.35 | 11.18 | **11.26** |
| class_time_pct.0 | 6.06 | 5.98 | **6.02** |
| class_time_pct.1 | 2.99 | 3.02 | **3.00** |
| class_time_pct.2 | 68.13 | 68.43 | **68.28** |
| class_time_pct.3 | 22.83 | 22.57 | **22.70** |
| dspeed_max_mps_per_tick | 6.47 | 7.22 | **6.85** |
| heading_change_p95_deg_per_tick_gt3mps | 4.11 | 4.13 | **4.12** |
| heading_change_pct.0_10 | 98.54 | 98.60 | **98.57** |
| heading_change_pct.10_45 | 1.45 | 1.39 | **1.42** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.34 | 6.47 | **6.40** |
| lateral_accel_mean_mps2 | 7.14 | 7.12 | **7.13** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 95.45 | 100.1 | **97.79** |
| side_flips_by_class.0_share_pct | 34.75 | 36.48 | **35.61** |
| side_flips_by_class.1_per_player_min | 31.66 | 30.80 | **31.23** |
| side_flips_by_class.1_share_pct | 5.69 | 5.67 | **5.68** |
| side_flips_by_class.2_per_player_min | 11.23 | 10.56 | **10.89** |
| side_flips_by_class.2_share_pct | 45.96 | 43.85 | **44.91** |
| side_flips_by_class.3_per_player_min | 9.93 | 10.18 | **10.05** |
| side_flips_by_class.3_share_pct | 13.61 | 14.00 | **13.80** |
| side_flips_cause.desired_per_player_min | 5.79 | 6.29 | **6.04** |
| side_flips_cause.filter_per_player_min | 9.11 | 8.64 | **8.88** |
| side_flips_cause.limiter_per_player_min | 0.89 | 0.75 | **0.82** |
| side_flips_cause.sampler_per_player_min | 0.86 | 0.76 | **0.81** |
| side_flips_per_player_min | 16.65 | 16.44 | **16.55** |
| side_flips_schmitt_per_player_min | 35.59 | 35.69 | **35.64** |
| side_flips_speed_ge3_per_player_min | 18.25 | 18.30 | **18.28** |
| side_flips_speed_lt3_per_player_min | 11.07 | 10.01 | **10.54** |
| speed_oscillation_pct | 3.55 | 3.60 | **3.57** |
| turn_rate_mean_deg_per_s | 90.19 | 88.44 | **89.32** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.03 | 0.03 | **0.03** |
| any.events_per_min | 0.10 | 0.10 | **0.10** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.17 | 0.17 | **0.17** |
| any.ticks_per_min | 0.20 | 0.20 | **0.20** |
| correction_vel_corrected_p50_mps | 0.31 | 0.30 | **0.31** |
| correction_vel_corrected_p99_mps | 11.94 | 10.15 | **11.05** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 13.23 | 11.58 | **12.41** |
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
| teammate.depth_mean_m | 0.03 | 0 | **0.01** |
| teammate.events_per_min | 0.10 | 0 | **0.05** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.17 | 0 | **0.08** |
| teammate.ticks_per_min | 0.20 | 0 | **0.10** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.33 | 7.33 | **7.33** |
| depth.mean_cm | 8.91 | 8.91 | **8.91** |
| depth.restart_onset_episodes_per_10min | 1 | 1 | **1** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1 | 1 | **1** |
| depth.ticks_gt5cm_per_10min | 1.33 | 1.33 | **1.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 40.01 | 41.21 | **40.61** |
| dual_chaser_pct_of_loose | 17.69 | 16.08 | **16.88** |
| dual_chaser_ticks_per_min | 410.0 | 372.8 | **391.4** |
| engagers3_pct_of_carrier_ticks | 0.20 | 0 | **0.10** |
| engagers3_ticks_per_min | 1.27 | 0 | **0.63** |
| mark_steal_per_defender_min | 0.20 | 0.11 | **0.16** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 22.67 | 22.33 | **22.50** |
| headers_clear | 0 | 0.67 | **0.33** |
| headers_pass | 20.33 | 20 | **20.17** |
| headers_shot | 2.33 | 1.67 | **2** |
| jumps_gk | 3.33 | 2 | **2.67** |
| jumps_outfield | 51.67 | 48.67 | **50.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.35 | 35.32 | 31-46 |
| width_m | 44.47 | 37.49 | 35-48 |
| stretch_m | 19.02 (outside) | 16.27 (outside) | 7-16 |
| nearest_mate_mean_m | 11.82 | 10.35 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.66 | 5.66 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `423f24514e0e104a` | |
| 2 | `0b365b50cc18fbdb` | |
| 3 | `a32fdd183f3b090d` | |

Match meta (mean over seeds): goals_total = 2.33, open_play_minutes = 10, open_play_pct_of_ticks = 96.76, shots_total = 15.67, ticks_simulated = 37209.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.67 | 0.33 | **1** |
| goals | 1.33 | 1 | **1.17** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 78.21 | 76.88 | **77.55** |
| possession_pct | 51.59 | 48.41 | **50** |
| shots | 8.67 | 7 | **7.83** |
| shots_on_target | 4 | 3 | **3.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 8.67 | 7 | **7.83** |
| goals_per_shot | 0.14 | 0.16 | **0.15** |
| mean_distance_m | 10.48 | 11.71 | **11.10** |
| outside_box_pct | 0 | 3.33 | **1.67** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 8.67 | 7 | **7.83** |
| sot_pct | 44.44 | 45.56 | **45** |
| xg | 1.84 | 1.44 | **1.64** |
| xg_per_10min | 1.84 | 1.44 | **1.64** |
| xg_per_shot | 0.21 | 0.21 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 155.7 | 171 | **163.3** |
| clearances_per_10min | 7.67 | 7.33 | **7.50** |
| completion.ground_pct | 91.71 | 92.73 | **92.22** |
| completion.lofted_pct | 26.77 | 28.85 | **27.81** |
| completion.switch_pct | 100 | 50 | **75** |
| completion.through_pct | 86.93 | 86.95 | **86.94** |
| completion_pct | 74.77 | 73.64 | **74.21** |
| forward_share_pct | 63.34 | 61.75 | **62.54** |
| ground_share_pct | 39.74 | 39.21 | **39.47** |
| intercepted_pct | 22.83 | 23.01 | **22.92** |
| lofted_share_pct | 23.45 | 26.50 | **24.97** |
| mean_length_m | 14.95 | 15.93 | **15.44** |
| restart_passes_per_10min | 4.67 | 7.67 | **6.17** |
| switch_share_pct | 0.19 | 0.39 | **0.29** |
| through_share_pct | 36.82 | 34.29 | **35.55** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 32.33 | 30 | **31.17** |
| interceptions_per_10min | 39 | 35.33 | **37.17** |
| tackle_attempts_per_10min | 20.67 | 18.67 | **19.67** |
| tackle_success_pct | 57.15 | 53.30 | **55.22** |
| tackles_won_per_10min | 12 | 9.67 | **10.83** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.28 | 0.27 | **0.28** |
| closing_down_median_s | 0.02 | 0.01 | **0.01** |
| closing_down_unpressed_pct | 52.28 | 47.30 | **49.79** |
| pressure_share_pct | 29.53 | 35.70 | **32.62** |
| receptions_per_10min | 190.7 | 178.3 | **184.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 2.22 | 2.38 | **2.30** |
| goals_within_10s_per_10min | 0.33 | 0.33 | **0.33** |
| high_turnovers_won_per_10min | 16 | 12.67 | **14.33** |
| shot_pct_of_high_turnovers | 24.56 | 24.76 | **24.66** |
| shots_within_10s_per_10min | 4.33 | 3 | **3.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0.33 | **0.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.67 | 0.33 | **1** |
| fouls.challenge_per_10min | 1.33 | 0.33 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.67 | 0.33 | **1** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0.33 | **0.17** |
| penalties_conceded | 0.33 | 0 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 12 | 13.67 | **12.83** |
| controlled_player_episodes_per_10min | 96 | 97 | **96.50** |
| episodes_per_10min | 133.3 | 133.3 | **133.3** |
| initiated_per_10min | 68.67 | 64.67 | **66.67** |
| off_ball_episodes_per_10min | 107.7 | 107.7 | **107.7** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 22.22 | 31.67 | **26.94** |
| catches | 0.67 | 1 | **0.83** |
| claims_non_save | 0 | 0.67 | **0.33** |
| dive.count | 3.33 | 5 | **4.17** |
| dive.down_max_ticks | 25.33 | 32.67 | **29** |
| dive.down_mean_ticks | 11.12 | 18.07 | **14.59** |
| dive.duration_max_ticks | 35 | 49.67 | **42.33** |
| dive.duration_mean_ticks | 26.38 | 24.17 | **25.27** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 6.67 | 10.83 | **8.75** |
| dive.live_ball_down.airborne_ticks_per_10min | 39.33 | 54 | **46.67** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 60.33 | 64.33 | **62.33** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 6.67 | 15.67 | **11.17** |
| dive.live_ball_down_ticks | 67 | 80 | **73.50** |
| dive.live_ball_down_ticks_per_10min | 67 | 80 | **73.50** |
| dive.per_10min | 3.33 | 5 | **4.17** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 43.73 | 50.50 | **47.12** |
| excursion_mean_s | 0.87 | 1.08 | **0.97** |
| excursions_gt1s_per_10min | 1.67 | 2.67 | **2.17** |
| gathers | 0.67 | 1.67 | **1.17** |
| goals_conceded | 1 | 1.33 | **1.17** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 0.67 | **0.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.52 | 1.59 | **1.06** |
| hands.hold_mean_s | 1.01 | 1.15 | **1.08** |
| hands.holds | 0.67 | 1.67 | **1.17** |
| line_dist_at_conceded_shot_mean_m | 3.89 | 2.50 | **3.20** |
| line_dist_max_m | 8.51 | 7.57 | **8.04** |
| line_dist_mean_m | 4.56 | 4.61 | **4.59** |
| parries | 2 | 2.33 | **2.17** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.68 | 1.00 | **0.84** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 4.67 | 5.67 | **5.17** |
| rush_per_10min | 4.67 | 5.67 | **5.17** |
| saves | 3.67 | 3.67 | **3.67** |
| tips_over | 1 | 0.33 | **0.67** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.53 | 20.19 | **19.36** |
| attacking.anchor_dist_m.forward | 23.88 | 24.74 | **24.31** |
| attacking.anchor_dist_m.goalkeeper | 2.22 | 2.22 | **2.22** |
| attacking.anchor_dist_m.midfielder | 16.72 | 16.03 | **16.38** |
| attacking.anchor_dist_shape_m.defender | 15.09 | 15.82 | **15.46** |
| attacking.anchor_dist_shape_m.forward | 18.38 | 19.62 | **19.00** |
| attacking.anchor_dist_shape_m.midfielder | 10.32 | 8.98 | **9.65** |
| attacking.bbox_area_m2 | 1744.3 | 1855.6 | **1799.9** |
| attacking.bbox_depth_m | 39.64 | 39.81 | **39.73** |
| attacking.bbox_width_m | 43.03 | 45.18 | **44.10** |
| attacking.length_m | 39.64 | 39.81 | **39.73** |
| attacking.nearest_mate_mean_m | 11.55 | 11.93 | **11.74** |
| attacking.nearest_mate_p10_m | 5.90 | 5.71 | **5.80** |
| attacking.pct_of_open_play | 49.34 | 50.66 | **50** |
| attacking.stretch_m | 18.43 | 18.85 | **18.64** |
| attacking.width_m | 43.03 | 45.18 | **44.10** |
| defending.anchor_dist_m.defender | 17.01 | 19.25 | **18.13** |
| defending.anchor_dist_m.forward | 26.38 | 26.71 | **26.55** |
| defending.anchor_dist_m.goalkeeper | 2.44 | 2.47 | **2.45** |
| defending.anchor_dist_m.midfielder | 17.15 | 16.67 | **16.91** |
| defending.anchor_dist_shape_m.defender | 15.57 | 16.72 | **16.14** |
| defending.anchor_dist_shape_m.forward | 18.74 | 20.16 | **19.45** |
| defending.anchor_dist_shape_m.midfielder | 10.10 | 9.46 | **9.78** |
| defending.bbox_area_m2 | 1433.0 | 1492.2 | **1462.6** |
| defending.bbox_depth_m | 36.74 | 36.48 | **36.61** |
| defending.bbox_width_m | 37.53 | 39.04 | **38.29** |
| defending.length_m | 36.74 | 36.48 | **36.61** |
| defending.line_x_std_m | 5.13 | 5.65 | **5.39** |
| defending.line_x_variance_m2 | 47.79 | 54.03 | **50.91** |
| defending.nearest_mate_mean_m | 10.56 | 10.71 | **10.63** |
| defending.nearest_mate_p10_m | 5.84 | 5.67 | **5.75** |
| defending.pct_of_open_play | 50.66 | 49.34 | **50** |
| defending.pct_outfield_behind_ball | 73.09 | 67.77 | **70.43** |
| defending.stretch_m | 16.56 | 16.71 | **16.63** |
| defending.swarm2_pct | 0.49 | 0.26 | **0.37** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.53 | 39.04 | **38.29** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 35.33 | 37 | **36.17** |
| counterpress_pct | 58.10 | 66.96 | **62.53** |
| forward_recovery_speed_mps_0_5s | 7.00 | 7.19 | **7.10** |
| forward_sprint_share_0_5s | 65.51 | 68.03 | **66.77** |
| forward_sprint_share_0_5s_7mps | 57.28 | 62.04 | **59.66** |
| forwards_staying_high_mean | 1.57 | 1.55 | **1.56** |
| in_shape_at_turnover_pct | 67.05 | 44.74 | **55.89** |
| mid_recovery_speed_mps_0_5s | 6.55 | 6.49 | **6.52** |
| mid_sprint_share_0_5s | 60.94 | 59.12 | **60.03** |
| mid_sprint_share_0_5s_7mps | 51.45 | 48.95 | **50.20** |
| outfield_stamina_end_permille | 896.8 | 897.2 | **897.0** |
| pct_outfield_behind_ball_at_3s | 77.12 | 67.13 | **72.12** |
| pct_outfield_behind_ball_at_6s | 75.02 | 74.68 | **74.85** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 5.66 | 13.48 | **9.57** |
| time_to_shape_s | 0.65 | 1.32 | **0.99** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 18.51 | 31.20 | **24.85** |
| time_to_shape_static_s | 0.42 | 0.89 | **0.66** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.30 | 17.91 | **18.61** |
| cluster_pct | 4.06 | 5.25 | **4.66** |
| depth_m | 39.17 | 37.94 | **38.55** |
| forward_options_mean | 0.46 | 0.64 | **0.55** |
| nearest_option_dist_m | 13.45 | 12.95 | **13.20** |
| open_options_mean | 2.92 | 3.47 | **3.19** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 58.38 | 64.93 | **61.66** |
| passes_completed_tracked | 119 | 128.3 | **123.7** |
| release_pass_completed_pct | 30 | 55 | **42.50** |
| releases_per_10min | 3.33 | 5.67 | **4.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1.33 | 1 | **1.17** |
| ticks_with_le1_option_pct | 33.45 | 25.26 | **29.36** |
| width_m | 42.20 | 44.37 | **43.29** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.23 | 11.14 | **11.19** |
| accel_gt10_pct | 42.12 | 41.47 | **41.80** |
| accel_mean_mps2 | 11.20 | 11.11 | **11.16** |
| class_time_pct.0 | 6.19 | 6.25 | **6.22** |
| class_time_pct.1 | 2.97 | 2.92 | **2.95** |
| class_time_pct.2 | 70.78 | 70.65 | **70.71** |
| class_time_pct.3 | 20.06 | 20.17 | **20.11** |
| dspeed_max_mps_per_tick | 6.46 | 6.41 | **6.43** |
| heading_change_p95_deg_per_tick_gt3mps | 4.08 | 4.05 | **4.07** |
| heading_change_pct.0_10 | 98.62 | 98.57 | **98.59** |
| heading_change_pct.10_45 | 1.37 | 1.43 | **1.40** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.89 | 6.54 | **6.71** |
| lateral_accel_mean_mps2 | 7.16 | 6.97 | **7.07** |
| reversals_per_player_min | 0.00 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 99.96 | 102.5 | **101.3** |
| side_flips_by_class.0_share_pct | 34.61 | 36.64 | **35.62** |
| side_flips_by_class.1_per_player_min | 36.11 | 32.35 | **34.23** |
| side_flips_by_class.1_share_pct | 6.03 | 5.47 | **5.75** |
| side_flips_by_class.2_per_player_min | 11.92 | 11.09 | **11.50** |
| side_flips_by_class.2_share_pct | 47.18 | 45.12 | **46.15** |
| side_flips_by_class.3_per_player_min | 10.86 | 11.03 | **10.95** |
| side_flips_by_class.3_share_pct | 12.18 | 12.77 | **12.48** |
| side_flips_cause.desired_per_player_min | 6.59 | 6.61 | **6.60** |
| side_flips_cause.filter_per_player_min | 9.64 | 9.26 | **9.45** |
| side_flips_cause.limiter_per_player_min | 0.82 | 0.82 | **0.82** |
| side_flips_cause.sampler_per_player_min | 0.83 | 0.72 | **0.77** |
| side_flips_per_player_min | 17.88 | 17.42 | **17.65** |
| side_flips_schmitt_per_player_min | 37.16 | 35.33 | **36.25** |
| side_flips_speed_ge3_per_player_min | 19.63 | 19.04 | **19.33** |
| side_flips_speed_lt3_per_player_min | 10.97 | 11.03 | **11.00** |
| speed_oscillation_pct | 3.62 | 3.66 | **3.64** |
| turn_rate_mean_deg_per_s | 87.19 | 85.29 | **86.24** |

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
| correction_vel_corrected_p50_mps | 0.34 | 0.36 | **0.35** |
| correction_vel_corrected_p99_mps | 12.65 | 11.91 | **12.28** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 13.35 | 12.75 | **13.05** |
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
| cruise_over72_pct | 44.97 | 46.11 | **45.54** |
| dual_chaser_pct_of_loose | 17.12 | 17.59 | **17.36** |
| dual_chaser_ticks_per_min | 384.4 | 395.0 | **389.7** |
| engagers3_pct_of_carrier_ticks | 0.09 | 0.07 | **0.08** |
| engagers3_ticks_per_min | 0.60 | 0.47 | **0.53** |
| mark_steal_per_defender_min | 0.30 | 0.17 | **0.23** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 22.67 | 22.33 | **22.50** |
| headers_clear | 1.67 | 1.33 | **1.50** |
| headers_pass | 19.67 | 19.67 | **19.67** |
| headers_shot | 1.33 | 1.33 | **1.33** |
| jumps_gk | 2.67 | 2.67 | **2.67** |
| jumps_outfield | 51 | 56.33 | **53.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.73 | 36.61 | 31-46 |
| width_m | 44.10 | 38.29 | 35-48 |
| stretch_m | 18.64 (outside) | 16.63 (outside) | 7-16 |
| nearest_mate_mean_m | 11.74 | 10.63 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.80 | 5.75 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 world_class vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `16b33a398c1fceed` | |
| 2 | `f14f28ba228fd0cf` | |
| 3 | `4bfe815db5ea63f2` | |

Match meta (mean over seeds): goals_total = 1.67, open_play_minutes = 10.01, open_play_pct_of_ticks = 96.86, shots_total = 11, ticks_simulated = 37196.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 2.33 | 1.33 | **1.83** |
| goals | 1.33 | 0.33 | **0.83** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 80.43 | 78.74 | **79.59** |
| possession_pct | 49.30 | 50.70 | **50** |
| shots | 5.33 | 5.67 | **5.50** |
| shots_on_target | 4.33 | 2.33 | **3.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5.33 | 5.67 | **5.50** |
| goals_per_shot | 0.29 | 0.05 | **0.17** |
| mean_distance_m | 12.79 | 11.49 | **12.14** |
| outside_box_pct | 0 | 0 | **0** |
| penalties | 0 | 0.67 | **0.33** |
| per_10min | 5.33 | 5.66 | **5.50** |
| sot_pct | 75.56 | 46.03 | **60.79** |
| xg | 0.83 | 1.41 | **1.12** |
| xg_per_10min | 0.83 | 1.41 | **1.12** |
| xg_per_shot | 0.15 | 0.23 | **0.19** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 171.8 | 157.9 | **164.9** |
| clearances_per_10min | 4.33 | 2.33 | **3.33** |
| completion.ground_pct | 89.57 | 88.61 | **89.09** |
| completion.lofted_pct | 31.22 | 25.67 | **28.44** |
| completion.switch_pct | 33.33 | 0 | **16.67** |
| completion.through_pct | 92.50 | 91.81 | **92.16** |
| completion_pct | 75.97 | 72.80 | **74.38** |
| forward_share_pct | 61.07 | 58.66 | **59.86** |
| ground_share_pct | 46.62 | 41.93 | **44.27** |
| intercepted_pct | 18.48 | 21.95 | **20.21** |
| lofted_share_pct | 24.81 | 26.77 | **25.79** |
| mean_length_m | 15.65 | 16.03 | **15.84** |
| restart_passes_per_10min | 8.66 | 7.33 | **8.00** |
| switch_share_pct | 0.82 | 0.42 | **0.62** |
| through_share_pct | 28.58 | 31.30 | **29.94** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 24.31 | 26.64 | **25.48** |
| interceptions_per_10min | 34.64 | 31.97 | **33.30** |
| tackle_attempts_per_10min | 15.99 | 20.65 | **18.32** |
| tackle_success_pct | 68.86 | 69.22 | **69.04** |
| tackles_won_per_10min | 11.32 | 14.32 | **12.82** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.42 | 0.50 | **0.46** |
| closing_down_median_s | 0.05 | 0.04 | **0.04** |
| closing_down_unpressed_pct | 52.89 | 59.45 | **56.17** |
| pressure_share_pct | 23.05 | 16.67 | **19.86** |
| receptions_per_10min | 169.9 | 187.8 | **178.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 6.85 | 1.75 | **4.30** |
| goals_within_10s_per_10min | 0.67 | 0.33 | **0.50** |
| high_turnovers_won_per_10min | 9.32 | 16.99 | **13.15** |
| shot_pct_of_high_turnovers | 28.93 | 22.02 | **25.47** |
| shots_within_10s_per_10min | 2.00 | 3.66 | **2.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 1.33 | **1.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 2.33 | 1.33 | **1.83** |
| fouls.challenge_per_10min | 1.67 | 0.67 | **1.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.67 | 0.67 | **0.67** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 2.33 | 1.33 | **1.83** |
| fouls_per_yellow | 3 | NaN | **3** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0.67 | **0.33** |
| penalties_conceded | 0.67 | 0 | **0.33** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.33 | 0 | **0.17** |
| yellow_cards_per_10min | 0.33 | 0 | **0.17** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 9.99 | 12.33 | **11.16** |
| controlled_player_episodes_per_10min | 87.27 | 89.60 | **88.44** |
| episodes_per_10min | 128.6 | 128.6 | **128.6** |
| initiated_per_10min | 61.63 | 66.95 | **64.29** |
| off_ball_episodes_per_10min | 106.3 | 106.3 | **106.3** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 83.33 | 90.48 | **86.90** |
| catches | 2.33 | 2.67 | **2.50** |
| claims_non_save | 0 | 0 | **0** |
| dive.count | 3 | 4 | **3.50** |
| dive.down_max_ticks | 37.33 | 52.33 | **44.83** |
| dive.down_mean_ticks | 24.94 | 33.46 | **29.20** |
| dive.duration_max_ticks | 54 | 80.67 | **67.33** |
| dive.duration_mean_ticks | 36.53 | 48.79 | **42.66** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0.33 | **0.33** |
| dive.in_goal_scored_pct | 0 | 37.50 | **18.75** |
| dive.live_ball_down.airborne_ticks_per_10min | 31.63 | 47.98 | **39.80** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 32.63 | 50.31 | **41.47** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 2.33 | 6.67 | **4.50** |
| dive.live_ball_down_ticks | 35 | 57 | **46** |
| dive.live_ball_down_ticks_per_10min | 34.96 | 56.98 | **45.97** |
| dive.per_10min | 3.00 | 4.00 | **3.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 68.19 | 99.96 | **84.08** |
| excursion_mean_s | 1.31 | 1.06 | **1.19** |
| excursions_gt1s_per_10min | 1.67 | 1.33 | **1.50** |
| gathers | 2 | 2.67 | **2.33** |
| goals_conceded | 0.33 | 1.33 | **0.83** |
| goals_conceded_gk_gt3m_off_line | 0 | 1 | **0.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.28 | 2.47 | **1.88** |
| hands.hold_mean_s | 1.00 | 1.89 | **1.45** |
| hands.holds | 2.33 | 2.67 | **2.50** |
| line_dist_at_conceded_shot_mean_m | 0.98 | 3.45 | **2.22** |
| line_dist_max_m | 7.77 | 7.26 | **7.51** |
| line_dist_mean_m | 4.50 | 4.61 | **4.55** |
| parries | 0.67 | 0.67 | **0.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.58 | 0.54 | **0.56** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 2.67 | 2.33 | **2.50** |
| rush_per_10min | 2.67 | 2.33 | **2.50** |
| saves | 3 | 3.33 | **3.17** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.18 | 20.15 | **19.17** |
| attacking.anchor_dist_m.forward | 22.65 | 21.95 | **22.30** |
| attacking.anchor_dist_m.goalkeeper | 2.21 | 2.24 | **2.22** |
| attacking.anchor_dist_m.midfielder | 15.88 | 15.54 | **15.71** |
| attacking.anchor_dist_shape_m.defender | 15.92 | 14.38 | **15.15** |
| attacking.anchor_dist_shape_m.forward | 16.56 | 18.47 | **17.51** |
| attacking.anchor_dist_shape_m.midfielder | 9.70 | 8.99 | **9.34** |
| attacking.bbox_area_m2 | 1812.0 | 1804.0 | **1808.0** |
| attacking.bbox_depth_m | 40.21 | 39.04 | **39.63** |
| attacking.bbox_width_m | 43.95 | 45.05 | **44.50** |
| attacking.length_m | 40.21 | 39.04 | **39.63** |
| attacking.nearest_mate_mean_m | 11.81 | 11.73 | **11.77** |
| attacking.nearest_mate_p10_m | 5.79 | 5.96 | **5.87** |
| attacking.pct_of_open_play | 50.67 | 49.33 | **50** |
| attacking.stretch_m | 18.90 | 18.90 | **18.90** |
| attacking.width_m | 43.95 | 45.05 | **44.50** |
| defending.anchor_dist_m.defender | 16.80 | 19.10 | **17.95** |
| defending.anchor_dist_m.forward | 26.59 | 23.80 | **25.19** |
| defending.anchor_dist_m.goalkeeper | 2.53 | 2.50 | **2.51** |
| defending.anchor_dist_m.midfielder | 16.75 | 16.46 | **16.60** |
| defending.anchor_dist_shape_m.defender | 16.52 | 15.48 | **16.00** |
| defending.anchor_dist_shape_m.forward | 18.26 | 18.95 | **18.60** |
| defending.anchor_dist_shape_m.midfielder | 9.66 | 9.86 | **9.76** |
| defending.bbox_area_m2 | 1410.4 | 1438.9 | **1424.7** |
| defending.bbox_depth_m | 35.84 | 36.41 | **36.13** |
| defending.bbox_width_m | 37.84 | 37.95 | **37.90** |
| defending.length_m | 35.84 | 36.41 | **36.13** |
| defending.line_x_std_m | 5.23 | 5.23 | **5.23** |
| defending.line_x_variance_m2 | 48.41 | 49.42 | **48.91** |
| defending.nearest_mate_mean_m | 10.40 | 10.37 | **10.38** |
| defending.nearest_mate_p10_m | 5.70 | 5.73 | **5.72** |
| defending.pct_of_open_play | 49.33 | 50.67 | **50** |
| defending.pct_outfield_behind_ball | 69.53 | 73.18 | **71.36** |
| defending.stretch_m | 16.34 | 16.55 | **16.45** |
| defending.swarm2_pct | 0.52 | 0.26 | **0.39** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.84 | 37.95 | **37.90** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 34.30 | 27.97 | **31.14** |
| counterpress_pct | 61.93 | 49.93 | **55.93** |
| forward_recovery_speed_mps_0_5s | 6.99 | 7.13 | **7.06** |
| forward_sprint_share_0_5s | 64.21 | 67.21 | **65.71** |
| forward_sprint_share_0_5s_7mps | 57.59 | 59.99 | **58.79** |
| forwards_staying_high_mean | 1.72 | 1.53 | **1.63** |
| in_shape_at_turnover_pct | 48.97 | 58.79 | **53.88** |
| mid_recovery_speed_mps_0_5s | 6.51 | 6.76 | **6.63** |
| mid_sprint_share_0_5s | 60.45 | 62.71 | **61.58** |
| mid_sprint_share_0_5s_7mps | 50.15 | 54.47 | **52.31** |
| outfield_stamina_end_permille | 898.4 | 894.0 | **896.2** |
| pct_outfield_behind_ball_at_3s | 69.22 | 74.34 | **71.78** |
| pct_outfield_behind_ball_at_6s | 76.25 | 78.70 | **77.47** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 12.43 | 11.13 | **11.78** |
| time_to_shape_s | 1.05 | 1.13 | **1.09** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 30.07 | 22.48 | **26.27** |
| time_to_shape_static_s | 0.72 | 0.54 | **0.63** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 16.92 | 17.13 | **17.02** |
| cluster_pct | 4.86 | 4.04 | **4.45** |
| depth_m | 38.87 | 37.74 | **38.30** |
| forward_options_mean | 0.61 | 0.46 | **0.54** |
| nearest_option_dist_m | 12.61 | 13.29 | **12.95** |
| open_options_mean | 3.57 | 3.35 | **3.46** |
| open_options_p10 | 0.33 | 0 | **0.17** |
| pass_target_open_pct | 74.16 | 65.63 | **69.89** |
| passes_completed_tracked | 130.3 | 113.3 | **121.8** |
| release_pass_completed_pct | 44.44 | 26.67 | **35.56** |
| releases_per_10min | 2.66 | 3.67 | **3.17** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 0.67 | 1.00 | **0.83** |
| ticks_with_le1_option_pct | 16.91 | 21.95 | **19.43** |
| width_m | 43.53 | 44.66 | **44.10** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.46 | 11.15 | **11.31** |
| accel_gt10_pct | 43.07 | 41.69 | **42.38** |
| accel_mean_mps2 | 11.42 | 11.13 | **11.27** |
| class_time_pct.0 | 6.42 | 6.18 | **6.30** |
| class_time_pct.1 | 2.80 | 2.97 | **2.89** |
| class_time_pct.2 | 69.59 | 70.53 | **70.06** |
| class_time_pct.3 | 21.19 | 20.31 | **20.75** |
| dspeed_max_mps_per_tick | 6.89 | 6.36 | **6.62** |
| heading_change_p95_deg_per_tick_gt3mps | 4.06 | 4.06 | **4.06** |
| heading_change_pct.0_10 | 98.60 | 98.58 | **98.59** |
| heading_change_pct.10_45 | 1.40 | 1.41 | **1.41** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0 | **0** |
| heading_sign_flips_per_player_min | 6.84 | 6.56 | **6.70** |
| lateral_accel_mean_mps2 | 7.14 | 7.06 | **7.10** |
| reversals_per_player_min | 0 | 0 | **0** |
| side_flips_by_class.0_per_player_min | 96.11 | 96.96 | **96.53** |
| side_flips_by_class.0_share_pct | 34.77 | 35.28 | **35.02** |
| side_flips_by_class.1_per_player_min | 39.60 | 36.59 | **38.10** |
| side_flips_by_class.1_share_pct | 6.26 | 6.39 | **6.33** |
| side_flips_by_class.2_per_player_min | 11.75 | 10.91 | **11.33** |
| side_flips_by_class.2_share_pct | 46.20 | 45.41 | **45.81** |
| side_flips_by_class.3_per_player_min | 10.68 | 10.80 | **10.74** |
| side_flips_by_class.3_share_pct | 12.77 | 12.92 | **12.85** |
| side_flips_cause.desired_per_player_min | 6.53 | 6.16 | **6.35** |
| side_flips_cause.filter_per_player_min | 9.58 | 9.42 | **9.50** |
| side_flips_cause.limiter_per_player_min | 0.81 | 0.69 | **0.75** |
| side_flips_cause.sampler_per_player_min | 0.80 | 0.70 | **0.75** |
| side_flips_per_player_min | 17.72 | 16.97 | **17.35** |
| side_flips_schmitt_per_player_min | 37.20 | 36.76 | **36.98** |
| side_flips_speed_ge3_per_player_min | 19.25 | 18.66 | **18.95** |
| side_flips_speed_lt3_per_player_min | 11.76 | 10.30 | **11.03** |
| speed_oscillation_pct | 3.62 | 3.58 | **3.60** |
| turn_rate_mean_deg_per_s | 87.30 | 85.94 | **86.62** |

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
| correction_vel_corrected_p50_mps | 0.31 | 0.31 | **0.31** |
| correction_vel_corrected_p99_mps | 12.47 | 11.34 | **11.91** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 13.34 | 12.49 | **12.92** |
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
| cruise_over72_pct | 44.25 | 45.81 | **45.03** |
| dual_chaser_pct_of_loose | 18.00 | 14.84 | **16.42** |
| dual_chaser_ticks_per_min | 420.2 | 345.9 | **383.0** |
| engagers3_pct_of_carrier_ticks | 0.05 | 0 | **0.02** |
| engagers3_ticks_per_min | 0.30 | 0 | **0.15** |
| mark_steal_per_defender_min | 0.13 | 0.10 | **0.11** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 23.33 | 29.67 | **26.50** |
| headers_clear | 1 | 0.33 | **0.67** |
| headers_pass | 20.33 | 28.33 | **24.33** |
| headers_shot | 2 | 1 | **1.50** |
| jumps_gk | 1.67 | 2.67 | **2.17** |
| jumps_outfield | 54.33 | 59.33 | **56.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.63 | 36.13 | 31-46 |
| width_m | 44.50 | 37.90 | 35-48 |
| stretch_m | 18.90 (outside) | 16.45 (outside) | 7-16 |
| nearest_mate_mean_m | 11.77 | 10.38 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.87 | 5.72 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 legendary vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `3fb258201002f916` | |
| 2 | `90bab409941231e4` | |
| 3 | `38fc234137a9d91c` | |

Match meta (mean over seeds): goals_total = 2.33, open_play_minutes = 10, open_play_pct_of_ticks = 96.32, shots_total = 9.33, ticks_simulated = 37375

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 3.67 | **2.50** |
| goals | 1.67 | 0.67 | **1.17** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 79.35 | 78.44 | **78.90** |
| possession_pct | 50.60 | 49.40 | **50** |
| shots | 4 | 5.33 | **4.67** |
| shots_on_target | 2.33 | 1.67 | **2** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 4 | 5.33 | **4.67** |
| goals_per_shot | 0.58 | 0.14 | **0.36** |
| mean_distance_m | 10.44 | 11.37 | **10.91** |
| outside_box_pct | 0 | 0 | **0** |
| penalties | 0 | 0 | **0** |
| per_10min | 4 | 5.33 | **4.67** |
| sot_pct | 68.89 | 33.33 | **51.11** |
| xg | 0.80 | 0.95 | **0.87** |
| xg_per_10min | 0.80 | 0.95 | **0.87** |
| xg_per_shot | 0.20 | 0.18 | **0.19** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 188 | 163 | **175.5** |
| clearances_per_10min | 5.33 | 3.33 | **4.33** |
| completion.ground_pct | 89.39 | 89.37 | **89.38** |
| completion.lofted_pct | 38.05 | 24.89 | **31.47** |
| completion.switch_pct | 0 | 25 | **12.50** |
| completion.through_pct | 92.05 | 92.35 | **92.20** |
| completion_pct | 78.13 | 74.39 | **76.26** |
| forward_share_pct | 62.20 | 61.29 | **61.75** |
| ground_share_pct | 42.27 | 40.57 | **41.42** |
| intercepted_pct | 18.11 | 21.31 | **19.71** |
| lofted_share_pct | 23.84 | 25.02 | **24.43** |
| mean_length_m | 16.09 | 15.78 | **15.94** |
| restart_passes_per_10min | 8.33 | 9 | **8.67** |
| switch_share_pct | 0.20 | 0.63 | **0.41** |
| through_share_pct | 33.90 | 34.41 | **34.15** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 26.33 | 27.33 | **26.83** |
| interceptions_per_10min | 34.67 | 34.33 | **34.50** |
| tackle_attempts_per_10min | 17.67 | 21.33 | **19.50** |
| tackle_success_pct | 66.17 | 60.40 | **63.28** |
| tackles_won_per_10min | 11.67 | 13 | **12.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.30 | 0.21 | **0.25** |
| closing_down_median_s | 0.01 | 0.01 | **0.01** |
| closing_down_unpressed_pct | 61.13 | 57.49 | **59.31** |
| pressure_share_pct | 22.27 | 27.10 | **24.69** |
| receptions_per_10min | 178.3 | 205 | **191.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 7.50 | 6.85 | **7.17** |
| goals_within_10s_per_10min | 0.67 | 0.67 | **0.67** |
| high_turnovers_won_per_10min | 13 | 11.67 | **12.33** |
| shot_pct_of_high_turnovers | 14.17 | 26.19 | **20.18** |
| shots_within_10s_per_10min | 1.67 | 3 | **2.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 2.67 | 1 | **1.83** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 3.67 | **2.50** |
| fouls.challenge_per_10min | 0.33 | 2.33 | **1.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0 | **0.17** |
| fouls.impeding_per_10min | 0.67 | 1.33 | **1** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 3.67 | **2.50** |
| fouls_per_yellow | 2 | NaN | **2** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.33 | 0 | **0.17** |
| yellow_cards_per_10min | 0.33 | 0 | **0.17** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 11.67 | 12.67 | **12.17** |
| controlled_player_episodes_per_10min | 97.67 | 99.33 | **98.50** |
| episodes_per_10min | 134.3 | 134.3 | **134.3** |
| initiated_per_10min | 69.33 | 65 | **67.17** |
| off_ball_episodes_per_10min | 110 | 110 | **110** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 61.11 | 50 | **55.56** |
| catches | 2 | 0.67 | **1.33** |
| claims_non_save | 0 | 0.33 | **0.17** |
| dive.count | 3.33 | 3 | **3.17** |
| dive.down_max_ticks | 53 | 29 | **41** |
| dive.down_mean_ticks | 30.31 | 20.72 | **25.51** |
| dive.duration_max_ticks | 81.33 | 49.67 | **65.50** |
| dive.duration_mean_ticks | 51.92 | 33.50 | **42.71** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0.67 | **0.50** |
| dive.in_goal_scored_pct | 11.11 | 33.33 | **22.22** |
| dive.live_ball_down.airborne_ticks_per_10min | 42.33 | 33 | **37.67** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 45.33 | 37.33 | **41.33** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 0 | 0.67 | **0.33** |
| dive.live_ball_down_ticks | 45.33 | 38 | **41.67** |
| dive.live_ball_down_ticks_per_10min | 45.33 | 38 | **41.67** |
| dive.per_10min | 3.33 | 3 | **3.17** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 104.4 | 70.61 | **87.51** |
| excursion_mean_s | 1.36 | 1.48 | **1.42** |
| excursions_gt1s_per_10min | 3.67 | 0.67 | **2.17** |
| gathers | 2 | 1 | **1.50** |
| goals_conceded | 0.67 | 1.67 | **1.17** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 0.33 | **0.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.67 | 0.92 | **1.79** |
| hands.hold_mean_s | 1.76 | 1.22 | **1.49** |
| hands.holds | 2 | 1 | **1.50** |
| line_dist_at_conceded_shot_mean_m | 2.87 | 3.04 | **2.96** |
| line_dist_max_m | 8.22 | 7.23 | **7.72** |
| line_dist_mean_m | 4.60 | 4.60 | **4.60** |
| parries | 1.33 | 0.67 | **1** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 1.26 | 0.43 | **0.84** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 5.67 | 2 | **3.83** |
| rush_per_10min | 5.67 | 2 | **3.83** |
| saves | 3.33 | 1.33 | **2.33** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.97 | 18.58 | **18.77** |
| attacking.anchor_dist_m.forward | 23.52 | 23.21 | **23.36** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.24 | **2.24** |
| attacking.anchor_dist_m.midfielder | 14.71 | 15.55 | **15.13** |
| attacking.anchor_dist_shape_m.defender | 15.65 | 14.71 | **15.18** |
| attacking.anchor_dist_shape_m.forward | 18.91 | 18.66 | **18.79** |
| attacking.anchor_dist_shape_m.midfielder | 8.60 | 9.65 | **9.13** |
| attacking.bbox_area_m2 | 1808.3 | 1709.3 | **1758.8** |
| attacking.bbox_depth_m | 40.08 | 37.55 | **38.82** |
| attacking.bbox_width_m | 44.08 | 44.19 | **44.13** |
| attacking.length_m | 40.08 | 37.55 | **38.82** |
| attacking.nearest_mate_mean_m | 11.89 | 11.36 | **11.63** |
| attacking.nearest_mate_p10_m | 6.05 | 5.60 | **5.82** |
| attacking.pct_of_open_play | 52.57 | 47.43 | **50** |
| attacking.stretch_m | 18.86 | 18.31 | **18.59** |
| attacking.width_m | 44.08 | 44.19 | **44.13** |
| defending.anchor_dist_m.defender | 17.83 | 17.25 | **17.54** |
| defending.anchor_dist_m.forward | 26.35 | 24.85 | **25.60** |
| defending.anchor_dist_m.goalkeeper | 2.54 | 2.48 | **2.51** |
| defending.anchor_dist_m.midfielder | 15.20 | 15.76 | **15.48** |
| defending.anchor_dist_shape_m.defender | 16.56 | 15.36 | **15.96** |
| defending.anchor_dist_shape_m.forward | 19.81 | 19.07 | **19.44** |
| defending.anchor_dist_shape_m.midfielder | 8.70 | 9.69 | **9.19** |
| defending.bbox_area_m2 | 1460.4 | 1362.7 | **1411.5** |
| defending.bbox_depth_m | 36.51 | 34.74 | **35.62** |
| defending.bbox_width_m | 38.49 | 37.62 | **38.05** |
| defending.length_m | 36.51 | 34.74 | **35.62** |
| defending.line_x_std_m | 5.86 | 4.94 | **5.40** |
| defending.line_x_variance_m2 | 58.16 | 44.49 | **51.33** |
| defending.nearest_mate_mean_m | 10.54 | 10.24 | **10.39** |
| defending.nearest_mate_p10_m | 5.70 | 5.68 | **5.69** |
| defending.pct_of_open_play | 47.43 | 52.57 | **50** |
| defending.pct_outfield_behind_ball | 69.76 | 71.74 | **70.75** |
| defending.stretch_m | 16.81 | 16.03 | **16.42** |
| defending.swarm2_pct | 0.49 | 0.44 | **0.47** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 38.49 | 37.62 | **38.05** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 30.33 | 30 | **30.17** |
| counterpress_pct | 66.54 | 52.27 | **59.41** |
| forward_recovery_speed_mps_0_5s | 7.35 | 7.25 | **7.30** |
| forward_sprint_share_0_5s | 70.05 | 69.65 | **69.85** |
| forward_sprint_share_0_5s_7mps | 63.06 | 62.33 | **62.69** |
| forwards_staying_high_mean | 1.65 | 1.32 | **1.49** |
| in_shape_at_turnover_pct | 49.05 | 49.43 | **49.24** |
| mid_recovery_speed_mps_0_5s | 6.67 | 6.60 | **6.64** |
| mid_sprint_share_0_5s | 62.10 | 60.67 | **61.39** |
| mid_sprint_share_0_5s_7mps | 53.84 | 51.22 | **52.53** |
| outfield_stamina_end_permille | 894.8 | 889.1 | **891.9** |
| pct_outfield_behind_ball_at_3s | 68.53 | 74.45 | **71.49** |
| pct_outfield_behind_ball_at_6s | 77.50 | 79.13 | **78.32** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 9.50 | 15.49 | **12.50** |
| time_to_shape_s | 1.14 | 1.20 | **1.17** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 25.75 | 27.37 | **26.56** |
| time_to_shape_static_s | 0.71 | 0.68 | **0.69** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 15.73 | 15.61 | **15.67** |
| cluster_pct | 4.82 | 8.00 | **6.41** |
| depth_m | 39.26 | 36.72 | **37.99** |
| forward_options_mean | 0.55 | 0.53 | **0.54** |
| nearest_option_dist_m | 13.40 | 13.07 | **13.23** |
| open_options_mean | 3.25 | 3.47 | **3.36** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 72.43 | 73.98 | **73.20** |
| passes_completed_tracked | 147.3 | 120 | **133.7** |
| release_pass_completed_pct | 53.97 | 50 | **51.98** |
| releases_per_10min | 4.33 | 2.33 | **3.33** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1 | 0.33 | **0.67** |
| ticks_with_le1_option_pct | 24.18 | 22.41 | **23.29** |
| width_m | 43.11 | 43.96 | **43.54** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.36 | 11.36 | **11.36** |
| accel_gt10_pct | 42.56 | 42.60 | **42.58** |
| accel_mean_mps2 | 11.32 | 11.33 | **11.33** |
| class_time_pct.0 | 6.61 | 6.39 | **6.50** |
| class_time_pct.1 | 2.55 | 2.76 | **2.66** |
| class_time_pct.2 | 69.12 | 71.22 | **70.17** |
| class_time_pct.3 | 21.71 | 19.63 | **20.67** |
| dspeed_max_mps_per_tick | 6.44 | 6.45 | **6.44** |
| heading_change_p95_deg_per_tick_gt3mps | 4.07 | 4.05 | **4.06** |
| heading_change_pct.0_10 | 98.64 | 98.61 | **98.62** |
| heading_change_pct.10_45 | 1.35 | 1.39 | **1.37** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.65 | 6.61 | **6.63** |
| lateral_accel_mean_mps2 | 7.13 | 7.09 | **7.11** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 99.04 | 91.32 | **95.18** |
| side_flips_by_class.0_share_pct | 37.25 | 34.03 | **35.64** |
| side_flips_by_class.1_per_player_min | 34.71 | 38.09 | **36.40** |
| side_flips_by_class.1_share_pct | 5.02 | 6.07 | **5.55** |
| side_flips_by_class.2_per_player_min | 11.46 | 11.32 | **11.39** |
| side_flips_by_class.2_share_pct | 45.07 | 47.07 | **46.07** |
| side_flips_by_class.3_per_player_min | 10.28 | 11.26 | **10.77** |
| side_flips_by_class.3_share_pct | 12.66 | 12.84 | **12.75** |
| side_flips_cause.desired_per_player_min | 6.77 | 6.04 | **6.40** |
| side_flips_cause.filter_per_player_min | 9.39 | 9.44 | **9.42** |
| side_flips_cause.limiter_per_player_min | 0.77 | 0.82 | **0.79** |
| side_flips_cause.sampler_per_player_min | 0.66 | 0.85 | **0.76** |
| side_flips_per_player_min | 17.59 | 17.14 | **17.37** |
| side_flips_schmitt_per_player_min | 37.34 | 37.22 | **37.28** |
| side_flips_speed_ge3_per_player_min | 19.27 | 18.44 | **18.86** |
| side_flips_speed_lt3_per_player_min | 10.89 | 11.75 | **11.32** |
| speed_oscillation_pct | 3.57 | 3.70 | **3.63** |
| turn_rate_mean_deg_per_s | 86.64 | 85.63 | **86.14** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.03 | 0.03 | **0.03** |
| any.events_per_min | 0.07 | 0.07 | **0.07** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.07 | 0.07 | **0.07** |
| any.ticks_per_min | 0.10 | 0.10 | **0.10** |
| correction_vel_corrected_p50_mps | 0.31 | 0.32 | **0.32** |
| correction_vel_corrected_p99_mps | 12.05 | 11.52 | **11.78** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 13.78 | 14.57 | **14.17** |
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
| teammate.events_per_min | 0.07 | 0 | **0.03** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.07 | 0 | **0.03** |
| teammate.ticks_per_min | 0.10 | 0 | **0.05** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.33 | 7.33 | **7.33** |
| depth.mean_cm | 10.13 | 10.13 | **10.13** |
| depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 44.92 | 45.42 | **45.17** |
| dual_chaser_pct_of_loose | 17.11 | 16.70 | **16.91** |
| dual_chaser_ticks_per_min | 416.6 | 408.3 | **412.5** |
| engagers3_pct_of_carrier_ticks | 0.15 | 0.06 | **0.11** |
| engagers3_ticks_per_min | 0.87 | 0.40 | **0.63** |
| mark_steal_per_defender_min | 0.10 | 0.15 | **0.13** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 23.67 | 21.67 | **22.67** |
| headers_clear | 0 | 0.67 | **0.33** |
| headers_pass | 22.67 | 19.67 | **21.17** |
| headers_shot | 1 | 1.33 | **1.17** |
| jumps_gk | 3.67 | 2 | **2.83** |
| jumps_outfield | 57 | 54.33 | **55.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 38.82 | 35.62 | 31-46 |
| width_m | 44.13 | 38.05 | 35-48 |
| stretch_m | 18.59 (outside) | 16.42 (outside) | 7-16 |
| nearest_mate_mean_m | 11.63 | 10.39 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.82 | 5.69 | none published (in-possession mean near 9-10 m, estimate) |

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

