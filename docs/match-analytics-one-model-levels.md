# Match analytics

Preset: `levels`

## Level distinctness: 11v11 CPU vs CPU, same level both sides (10 min x 3 seeds from 1)

No two levels play an identical match.

Distinguishable signature metrics (|legendary - amateur| >= 2 standard errors of the seed-to-seed noise): **16 of 24**.

Adjacent levels, signature metrics that differ by >= 2 standard errors of the two levels' seed noise: amateur -> semi_pro: **10**, semi_pro -> professional: **2**, professional -> world_class: **10**, world_class -> legendary: **3**.

| metric | amateur | semi_pro | professional | world_class | legendary | trend | top - bottom | seed SD | z | distinct | adjacent-step z |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|---|
| def.tackle_attempts_per_10min | 4.50 | 15.33 | 17.98 | 20.50 | 27.50 | increasing | +23.00 | 2.53 | +11.1 | **yes** | **+5.8** / +1.0 / +1.0 / **+3.7** |
| def.tackles_won_per_10min | 3.33 | 8.50 | 9.99 | 13.33 | 18.17 | increasing | +14.84 | 2.40 | +7.6 | **yes** | **+3.6** / +0.7 / +1.5 / **+2.3** |
| def.interceptions_per_10min | 21.31 | 29 | 32.97 | 34.83 | 32.83 | non-monotone | +11.53 | 2.48 | +5.7 | **yes** | **+3.5** / +2.0 / +1.0 / -1.3 |
| press.closing_down_mean_s | 0.42 | 0.42 | 0.34 | 0.26 | 0.32 | non-monotone | -0.10 | 0.04 | -2.6 | **yes** | -0.1 / -1.5 / -1.6 / **+2.4** |
| press.closing_down_median_s | 0.08 | 0.03 | 0.06 | 0.02 | 0.01 | non-monotone | -0.06 | 0.03 | -2.2 | **yes** | -1.1 / +1.8 / **-2.2** / -0.2 |
| press.closing_down_unpressed_pct | 53.80 | 49.96 | 51.48 | 57.09 | 57.31 | non-monotone | +3.52 | 2.22 | +1.9 | no | -1.6 / +1.4 / **+7.1** / +0.1 |
| press.pressure_share_pct | 33.30 | 32.97 | 29.36 | 25.87 | 25.16 | decreasing | -8.15 | 2.32 | -4.3 | **yes** | -0.2 / **-2.3** / **-2.6** / -0.3 |
| pass.attempts_per_10min | 130.0 | 141.5 | 155.0 | 181.8 | 183.7 | increasing | +53.65 | 7.42 | +8.9 | **yes** | **+2.6** / +1.9 / **+3.5** / +0.3 |
| pass.through_share_pct | 21.20 | 36.06 | 34.77 | 37.10 | 34.24 | non-monotone | +13.04 | 2.34 | +6.8 | **yes** | **+7.8** / -0.6 / +1.0 / -1.8 |
| pass.lofted_share_pct | 15.57 | 25.35 | 26.88 | 23.38 | 23.19 | non-monotone | +7.62 | 1.67 | +5.6 | **yes** | **+6.5** / +1.0 / **-2.4** / -0.2 |
| pass.switch_share_pct | 0.48 | 0.49 | 0.42 | 0.37 | 0.45 | non-monotone | -0.03 | 0.35 | -0.1 | no | +0.0 / -0.2 / -0.2 / +0.4 |
| pass.forward_share_pct | 69.13 | 67.43 | 62.92 | 60.13 | 58.90 | decreasing | -10.23 | 3.28 | -3.8 | **yes** | -0.6 / **-5.1** / **-2.0** / -0.4 |
| pass.mean_length_m | 15.51 | 16.04 | 15.98 | 15.90 | 15.83 | non-monotone | +0.32 | 0.42 | +0.9 | no | **+2.4** / -0.1 / -0.2 / -0.4 |
| pass.completion_pct | 79.67 | 75.44 | 75.15 | 77.00 | 78.50 | non-monotone | -1.17 | 2.11 | -0.7 | no | -1.7 / -0.4 / **+2.3** / +1.7 |
| shot.per_10min | 7.66 | 7.17 | 8.66 | 4 | 4.67 | non-monotone | -2.99 | 1.78 | -2.1 | **yes** | -0.3 / +0.9 / **-4.6** / +0.4 |
| shot.sot_pct | 36.44 | 37.93 | 38.53 | 46.03 | 64.44 | increasing | +28.01 | 14.95 | +2.3 | **yes** | +0.1 / +0.1 / +0.6 / +1.3 |
| shot.xg_per_shot | 0.15 | 0.23 | 0.17 | 0.20 | 0.16 | non-monotone | +0.02 | 0.04 | +0.5 | no | **+3.1** / -1.7 / +0.7 / -1.1 |
| shot.goals_per_shot | 0.09 | 0.19 | 0.15 | 0.13 | 0.19 | non-monotone | +0.10 | 0.10 | +1.2 | no | +1.0 / -0.5 / -0.3 / +0.7 |
| punish.high_turnovers_won_per_10min | 6.66 | 10 | 11.82 | 11.50 | 14.17 | non-monotone | +7.51 | 2.43 | +3.8 | **yes** | +1.5 / +1.0 / -0.2 / +1.5 |
| punish.shot_pct_of_high_turnovers | 22.24 | 32.09 | 33.04 | 15.54 | 17.41 | non-monotone | -4.84 | 10.60 | -0.6 | no | +1.0 / +0.1 / **-2.1** / +0.2 |
| trans.counterpress_pct | 42.94 | 54.15 | 54.54 | 62.36 | 61.95 | non-monotone | +19.01 | 6.24 | +3.7 | **yes** | **+2.3** / +0.1 / +1.2 / -0.2 |
| ref.fouls_per_10min | 0.33 | 1.33 | 1.50 | 2 | 1.83 | non-monotone | +1.50 | 0.71 | +2.6 | **yes** | +1.6 / +0.2 / +0.9 / -0.3 |
| contact.episodes_per_10min | 106.5 | 132.7 | 129.5 | 152.3 | 148.3 | non-monotone | +41.79 | 6.52 | +7.8 | **yes** | **+5.2** / -1.1 / **+4.6** / -0.6 |
| match.goals | 0.67 | 1.50 | 1.17 | 0.67 | 0.83 | non-monotone | +0.17 | 0.72 | +0.3 | no | +1.0 / -0.4 / -1.3 / +0.4 |

## Level distinctness: 5v5 CPU vs CPU, same level both sides (10 min x 3 seeds from 1)

No two levels play an identical match.

Distinguishable signature metrics (|legendary - amateur| >= 2 standard errors of the seed-to-seed noise): **18 of 24**.

Adjacent levels, signature metrics that differ by >= 2 standard errors of the two levels' seed noise: amateur -> semi_pro: **7**, semi_pro -> professional: **7**, professional -> world_class: **8**, world_class -> legendary: **4**.

| metric | amateur | semi_pro | professional | world_class | legendary | trend | top - bottom | seed SD | z | distinct | adjacent-step z |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|---|
| def.tackle_attempts_per_10min | 5.83 | 18.66 | 22.17 | 37.67 | 39.17 | increasing | +33.34 | 3.06 | +13.4 | **yes** | **+7.1** / +1.7 / **+6.3** / +0.5 |
| def.tackles_won_per_10min | 4.50 | 9.16 | 13.00 | 25 | 25.50 | increasing | +21.00 | 2.53 | +10.2 | **yes** | **+4.0** / **+2.5** / **+4.9** / +0.2 |
| def.interceptions_per_10min | 14.33 | 18.99 | 23.67 | 18.33 | 22 | non-monotone | +7.67 | 2.09 | +4.5 | **yes** | **+3.9** / **+2.6** / **-2.6** / +1.9 |
| press.closing_down_mean_s | 0.43 | 0.41 | 0.33 | 0.37 | 0.33 | non-monotone | -0.10 | 0.05 | -2.3 | **yes** | -0.4 / **-2.4** / +1.4 / -1.0 |
| press.closing_down_median_s | 0.19 | 0.14 | 0.13 | 0.10 | 0.09 | decreasing | -0.11 | 0.04 | -3.1 | **yes** | -1.3 / -0.5 / -0.7 / -0.5 |
| press.closing_down_unpressed_pct | 45.13 | 46.69 | 48.18 | 45.93 | 49.46 | non-monotone | +4.33 | 2.18 | +2.4 | **yes** | +0.9 / +1.3 / -1.2 / +1.7 |
| press.pressure_share_pct | 35.08 | 31.39 | 29.85 | 32.13 | 30.08 | non-monotone | -5.00 | 1.91 | -3.2 | **yes** | -2.0 / -0.8 / +1.9 / -1.4 |
| pass.attempts_per_10min | 128.8 | 159.6 | 191.2 | 200 | 217.5 | increasing | +88.70 | 8.49 | +12.8 | **yes** | **+3.8** / **+3.7** / +1.3 / **+2.6** |
| pass.through_share_pct | 18.42 | 39.39 | 40.28 | 40.24 | 39.45 | non-monotone | +21.03 | 2.14 | +12.0 | **yes** | **+11.0** / +0.7 / -0.0 / -0.5 |
| pass.lofted_share_pct | 4.26 | 3.82 | 3.13 | 2.89 | 2.73 | decreasing | -1.53 | 1.42 | -1.3 | no | -0.3 / -0.7 / -0.3 / -0.2 |
| pass.switch_share_pct | 1.79 | 0.99 | 1.21 | 1.23 | 1.89 | non-monotone | +0.11 | 0.65 | +0.2 | no | -1.1 / +1.6 / +0.1 / +1.5 |
| pass.forward_share_pct | 57.05 | 56.51 | 55.90 | 50.53 | 49.20 | decreasing | -7.84 | 1.94 | -4.9 | **yes** | -0.2 / -0.3 / **-5.8** / -1.5 |
| pass.mean_length_m | 12.38 | 12.58 | 12.48 | 12.48 | 12.13 | non-monotone | -0.25 | 0.28 | -1.1 | no | +0.9 / -0.5 / -0.0 / -1.4 |
| pass.completion_pct | 85.91 | 86.07 | 86.08 | 86.67 | 85.49 | non-monotone | -0.43 | 1.14 | -0.5 | no | +0.1 / +0.0 / +0.9 / -1.5 |
| shot.per_10min | 22.83 | 21.32 | 17.33 | 10 | 7.33 | decreasing | -15.49 | 2.73 | -7.0 | **yes** | -0.6 / -1.3 / **-3.8** / **-2.2** |
| shot.sot_pct | 34.99 | 36.34 | 51.19 | 60.59 | 64.05 | increasing | +29.06 | 7.20 | +4.9 | **yes** | +0.4 / **+3.7** / +1.1 / +0.4 |
| shot.xg_per_shot | 0.17 | 0.20 | 0.20 | 0.19 | 0.21 | non-monotone | +0.04 | 0.01 | +4.2 | **yes** | **+2.8** / -0.1 / -0.6 / **+2.0** |
| shot.goals_per_shot | 0.14 | 0.18 | 0.21 | 0.26 | 0.36 | increasing | +0.22 | 0.04 | +6.1 | **yes** | +1.0 / +0.6 / **+2.1** / **+3.1** |
| punish.high_turnovers_won_per_10min | 6.50 | 9.33 | 11.17 | 11 | 9.67 | non-monotone | +3.17 | 1.52 | +2.6 | **yes** | **+3.1** / +1.3 / -0.1 / -1.4 |
| punish.shot_pct_of_high_turnovers | 65.24 | 62.10 | 36.31 | 23.29 | 12.88 | decreasing | -52.36 | 11.54 | -5.6 | **yes** | -0.3 / **-3.8** / -1.3 / -1.2 |
| trans.counterpress_pct | 34.27 | 37.25 | 47.94 | 48.91 | 48.86 | non-monotone | +14.60 | 6.47 | +2.8 | **yes** | +0.6 / **+4.3** / +0.2 / -0.0 |
| ref.fouls_per_10min | 0.67 | 0.83 | 0.33 | 1 | 1.67 | non-monotone | +1.00 | 0.72 | +1.7 | no | +0.4 / -1.1 / **+2.0** / +0.9 |
| contact.episodes_per_10min | 95.31 | 93.61 | 82.66 | 125 | 131 | non-monotone | +35.69 | 13.59 | +3.2 | **yes** | -0.2 / -1.0 / **+2.7** / +0.5 |
| match.goals | 3 | 4 | 3.50 | 2.50 | 2.67 | non-monotone | -0.33 | 1.03 | -0.4 | no | +0.9 / -0.4 / -1.5 / +0.5 |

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
| 5v5_amateur_vs_amateur_10min_3x1 | 24 **high** / 21.67 **high** | 30.21 **low** / 39.77 **low** | 1 / 0.33 | 0.33 / 0 **low** | 0 / 0 | 84.62 / 87.20 |
| 5v5_semi_pro_vs_semi_pro_10min_3x1 | 20.67 **high** / 22 **high** | 36.38 **low** / 36.31 **low** | 1 / 0.67 | 0 **low** / 0 **low** | 0 / 0 | 85.38 / 86.77 |
| 5v5_professional_vs_professional_10min_3x1 | 14.67 **high** / 20 **high** | 57.29 **high** / 45.10 | 0.67 / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 85.50 / 86.66 |
| 5v5_world_class_vs_world_class_10min_3x1 | 9.67 / 10.33 | 66.20 **high** / 54.99 **high** | 1.33 / 0.67 | 0 **low** / 0.33 | 0 / 0 | 85.39 / 87.95 |
| 5v5_legendary_vs_legendary_10min_3x1 | 6 **low** / 8.67 | 71.03 **high** / 57.07 **high** | 1.33 / 2 | 0 **low** / 0.33 | 0 / 0 | 84.33 / 86.64 |
| 11v11_amateur_vs_amateur_10min_3x1 | 8.33 **high** / 7 | 44.09 **low** / 28.79 **low** | 0 **low** / 0.67 | 0 **low** / 0 **low** | 0 / 0 | 80.55 / 78.79 |
| 11v11_semi_pro_vs_semi_pro_10min_3x1 | 8.67 **high** / 5.67 | 23.48 **low** / 52.38 | 1.33 / 1.33 | 0.33 / 0.67 **high** | 0 / 0 | 76.40 **low** / 74.49 **low** |
| 11v11_professional_vs_professional_10min_3x1 | 10.67 **high** / 6.67 | 35 **low** / 42.06 **low** | 1 / 2 | 0 **low** / 0.33 | 0 / 0 | 77.54 **low** / 72.77 **low** |
| 11v11_world_class_vs_world_class_10min_3x1 | 5.33 / 2.67 **low** | 42.06 **low** / 50 | 1.33 / 2.67 **high** | 0.33 / 0.67 **high** | 0 / 0 | 76.79 **low** / 77.20 **low** |
| 11v11_legendary_vs_legendary_10min_3x1 | 3.33 **low** / 6 | 62.50 **high** / 67.22 **high** | 1.33 / 2.33 **high** | 0.67 **high** / 0.33 | 0 / 0 | 79.52 / 77.47 **low** |

## 5v5 amateur vs amateur (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `85ccb6a17dc76f39` | |
| 2 | `fc5fb212f4b472f0` | |
| 3 | `f77703a3529ffa2d` | |

Match meta (mean over seeds): goals_total = 6, open_play_minutes = 10.00, open_play_pct_of_ticks = 91.72, shots_total = 45.67, ticks_simulated = 39271.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 0.33 | **0.67** |
| goals | 3.33 | 2.67 | **3** |
| offsides | 0.67 | 1 | **0.83** |
| passes_completed_pct | 87.05 | 90.48 | **88.76** |
| possession_pct | 50.39 | 49.61 | **50** |
| shots | 24 | 21.67 | **22.83** |
| shots_on_target | 7.33 | 8.33 | **7.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 24 | 21.67 | **22.83** |
| goals_per_shot | 0.14 | 0.13 | **0.14** |
| mean_distance_m | 11.40 | 12.77 | **12.09** |
| outside_box_pct | 52.56 | 63.81 | **58.19** |
| penalties | 0 | 0 | **0** |
| per_10min | 23.99 | 21.66 | **22.83** |
| sot_pct | 30.21 | 39.77 | **34.99** |
| xg | 4.59 | 3.40 | **4.00** |
| xg_per_10min | 4.59 | 3.40 | **4.00** |
| xg_per_shot | 0.19 | 0.16 | **0.17** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 128.0 | 129.6 | **128.8** |
| clearances_per_10min | 4.00 | 1.00 | **2.50** |
| completion.ground_pct | 86.46 | 87.55 | **87.00** |
| completion.lofted_pct | 68.89 | 60.56 | **64.72** |
| completion.switch_pct | 69.44 | 50 | **59.72** |
| completion.through_pct | 84.58 | 90.15 | **87.37** |
| completion_pct | 84.62 | 87.20 | **85.91** |
| forward_share_pct | 58.88 | 55.21 | **57.05** |
| ground_share_pct | 75.77 | 78.86 | **77.32** |
| intercepted_pct | 12.82 | 9.47 | **11.14** |
| lofted_share_pct | 4.49 | 4.04 | **4.26** |
| mean_length_m | 12.76 | 12.00 | **12.38** |
| restart_passes_per_10min | 19.00 | 19.00 | **19.00** |
| switch_share_pct | 2.95 | 0.62 | **1.79** |
| through_share_pct | 19.74 | 17.10 | **18.42** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 12.33 | 14.00 | **13.16** |
| interceptions_per_10min | 12.33 | 16.33 | **14.33** |
| tackle_attempts_per_10min | 7.66 | 4.00 | **5.83** |
| tackle_success_pct | 80.95 | 76.39 | **78.67** |
| tackles_won_per_10min | 6.33 | 2.67 | **4.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.45 | 0.41 | **0.43** |
| closing_down_median_s | 0.24 | 0.15 | **0.19** |
| closing_down_unpressed_pct | 43.74 | 46.52 | **45.13** |
| pressure_share_pct | 33.85 | 36.32 | **35.08** |
| receptions_per_10min | 152.0 | 151.0 | **151.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 14.44 | 3.33 | **8.89** |
| goals_within_10s_per_10min | 0.67 | 0.33 | **0.50** |
| high_turnovers_won_per_10min | 6.66 | 6.33 | **6.50** |
| shot_pct_of_high_turnovers | 54.92 | 75.56 | **65.24** |
| shots_within_10s_per_10min | 4.00 | 5.00 | **4.50** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.33 | **0.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 0.33 | **0.67** |
| fouls.challenge_per_10min | 0.67 | 0.33 | **0.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1 | 0.33 | **0.67** |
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
| carrier_episodes_per_10min | 10.33 | 8.33 | **9.33** |
| controlled_player_episodes_per_10min | 66.65 | 65.98 | **66.32** |
| episodes_per_10min | 95.31 | 95.31 | **95.31** |
| initiated_per_10min | 41.66 | 53.65 | **47.65** |
| off_ball_episodes_per_10min | 76.65 | 76.65 | **76.65** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 16.50 | 29.05 | **22.78** |
| catches | 1.67 | 2.67 | **2.17** |
| claims_non_save | 1.33 | 1 | **1.17** |
| dive.count | 8.33 | 8.67 | **8.50** |
| dive.down_max_ticks | 40.33 | 41 | **40.67** |
| dive.down_mean_ticks | 16.58 | 16.97 | **16.78** |
| dive.duration_max_ticks | 57 | 65 | **61** |
| dive.duration_mean_ticks | 27.46 | 33.58 | **30.52** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 4.17 | 9.72 | **6.94** |
| dive.live_ball_down.airborne_ticks_per_10min | 118.6 | 106.3 | **112.5** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 140.6 | 133.9 | **137.3** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 23.66 | 14.33 | **19.00** |
| dive.live_ball_down_ticks | 164.3 | 148.3 | **156.3** |
| dive.live_ball_down_ticks_per_10min | 164.3 | 148.3 | **156.3** |
| dive.per_10min | 8.33 | 8.66 | **8.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 50.67 | 59.15 | **54.91** |
| excursion_mean_s | 0.16 | 0.52 | **0.34** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 3 | 3.67 | **3.33** |
| goals_conceded | 2.67 | 3.33 | **3** |
| goals_conceded_gk_gt3m_off_line | 1.67 | 2 | **1.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.09 | 2.13 | **1.61** |
| hands.hold_mean_s | 0.81 | 1.51 | **1.16** |
| hands.holds | 2.33 | 3 | **2.67** |
| line_dist_at_conceded_shot_mean_m | 2.78 | 3.07 | **2.93** |
| line_dist_max_m | 5.56 | 5.75 | **5.65** |
| line_dist_mean_m | 3.01 | 3.04 | **3.02** |
| parries | 6 | 3.67 | **4.83** |
| parry_central_rest_pct | 4.76 | 8.33 | **6.55** |
| pct_outside_6yd | 0.03 | 0.09 | **0.06** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0.67 | **0.50** |
| rush_count | 0.33 | 0.67 | **0.50** |
| rush_per_10min | 0.33 | 0.67 | **0.50** |
| saves | 9 | 9 | **9** |
| tips_over | 1.33 | 2.67 | **2** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.77 | 9.58 | **9.67** |
| attacking.anchor_dist_m.forward | 12.50 | 13.03 | **12.77** |
| attacking.anchor_dist_m.goalkeeper | 1.17 | 1.17 | **1.17** |
| attacking.anchor_dist_m.midfielder | 14.84 | 15.61 | **15.23** |
| attacking.anchor_dist_shape_m.defender | 5.37 | 5.45 | **5.41** |
| attacking.anchor_dist_shape_m.forward | 8.72 | 9.28 | **9.00** |
| attacking.anchor_dist_shape_m.midfielder | 8.75 | 9.77 | **9.26** |
| attacking.bbox_area_m2 | 367.7 | 337.7 | **352.7** |
| attacking.bbox_depth_m | 20.85 | 20.09 | **20.47** |
| attacking.bbox_width_m | 17.76 | 16.56 | **17.16** |
| attacking.length_m | 20.85 | 20.09 | **20.47** |
| attacking.nearest_mate_mean_m | 11.33 | 10.81 | **11.07** |
| attacking.nearest_mate_p10_m | 4.71 | 4.29 | **4.50** |
| attacking.pct_of_open_play | 50.71 | 49.29 | **50** |
| attacking.stretch_m | 10.12 | 9.64 | **9.88** |
| attacking.width_m | 17.76 | 16.56 | **17.16** |
| defending.anchor_dist_m.defender | 8.95 | 9.15 | **9.05** |
| defending.anchor_dist_m.forward | 14.29 | 14.01 | **14.15** |
| defending.anchor_dist_m.goalkeeper | 1.35 | 1.37 | **1.36** |
| defending.anchor_dist_m.midfielder | 13.44 | 12.71 | **13.08** |
| defending.anchor_dist_shape_m.defender | 7.54 | 7.68 | **7.61** |
| defending.anchor_dist_shape_m.forward | 8.76 | 8.01 | **8.39** |
| defending.anchor_dist_shape_m.midfielder | 7.17 | 6.93 | **7.05** |
| defending.bbox_area_m2 | 314.4 | 325.7 | **320.0** |
| defending.bbox_depth_m | 17.16 | 17.40 | **17.28** |
| defending.bbox_width_m | 17.61 | 17.83 | **17.72** |
| defending.length_m | 17.16 | 17.40 | **17.28** |
| defending.line_x_std_m | 4.84 | 4.60 | **4.72** |
| defending.line_x_variance_m2 | 35.48 | 31.49 | **33.49** |
| defending.nearest_mate_mean_m | 10.58 | 10.84 | **10.71** |
| defending.nearest_mate_p10_m | 5.10 | 5.23 | **5.16** |
| defending.pct_of_open_play | 49.29 | 50.71 | **50** |
| defending.pct_outfield_behind_ball | 66.41 | 64.82 | **65.62** |
| defending.stretch_m | 8.97 | 9.07 | **9.02** |
| defending.swarm2_pct | 0.27 | 0 | **0.14** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 17.61 | 17.83 | **17.72** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 19.66 | 20.33 | **19.99** |
| counterpress_pct | 35.16 | 33.37 | **34.27** |
| forward_recovery_speed_mps_0_5s | 5.86 | 5.91 | **5.88** |
| forward_sprint_share_0_5s | 49.32 | 50.57 | **49.94** |
| forward_sprint_share_0_5s_7mps | 37.70 | 39.08 | **38.39** |
| forwards_staying_high_mean | 0.79 | 0.86 | **0.82** |
| in_shape_at_turnover_pct | 47.73 | 43.34 | **45.53** |
| mid_recovery_speed_mps_0_5s | 6.00 | 5.94 | **5.97** |
| mid_sprint_share_0_5s | 51.79 | 50.78 | **51.29** |
| mid_sprint_share_0_5s_7mps | 41.77 | 39.52 | **40.65** |
| outfield_stamina_end_permille | 974.9 | 977.4 | **976.2** |
| pct_outfield_behind_ball_at_3s | 71.37 | 63.52 | **67.44** |
| pct_outfield_behind_ball_at_6s | 72.36 | 60.18 | **66.27** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 18.83 | 11.72 | **15.27** |
| time_to_shape_s | 1.16 | 1.10 | **1.13** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 36.99 | 28.91 | **32.95** |
| time_to_shape_static_s | 1.48 | 0.95 | **1.21** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.30 | 20.64 | **20.97** |
| cluster_pct | 1.10 | 2.21 | **1.65** |
| depth_m | 21.33 | 20.08 | **20.70** |
| forward_options_mean | 0.23 | 0.21 | **0.22** |
| nearest_option_dist_m | 13.48 | 12.53 | **13.00** |
| open_options_mean | 1.23 | 1.25 | **1.24** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 63.82 | 65.60 | **64.71** |
| passes_completed_tracked | 106.3 | 109.7 | **108** |
| release_pass_completed_pct | 66.67 | 76.39 | **71.53** |
| releases_per_10min | 7.33 | 5.00 | **6.16** |
| run_abandon_per_10min | 0.33 | 0.33 | **0.33** |
| runs_in_behind_per_10min | 7.33 | 6.33 | **6.83** |
| ticks_with_le1_option_pct | 57.91 | 56.74 | **57.33** |
| width_m | 18.11 | 16.25 | **17.18** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.57 | 11.75 | **11.66** |
| accel_gt10_pct | 43.13 | 43.37 | **43.25** |
| accel_mean_mps2 | 11.56 | 11.72 | **11.64** |
| class_time_pct.0 | 12.27 | 12.09 | **12.18** |
| class_time_pct.1 | 7.27 | 7.20 | **7.23** |
| class_time_pct.2 | 61.01 | 60.34 | **60.67** |
| class_time_pct.3 | 19.46 | 20.38 | **19.92** |
| dspeed_max_mps_per_tick | 6.41 | 6.29 | **6.35** |
| heading_change_p95_deg_per_tick_gt3mps | 4.36 | 4.37 | **4.37** |
| heading_change_pct.0_10 | 98.28 | 98.18 | **98.23** |
| heading_change_pct.10_45 | 1.70 | 1.81 | **1.76** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 9.40 | 8.91 | **9.16** |
| lateral_accel_mean_mps2 | 7.46 | 7.49 | **7.47** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 82.36 | 80.75 | **81.55** |
| side_flips_by_class.0_share_pct | 41.74 | 41.21 | **41.47** |
| side_flips_by_class.1_per_player_min | 24.73 | 23.00 | **23.87** |
| side_flips_by_class.1_share_pct | 7.48 | 7.00 | **7.24** |
| side_flips_by_class.2_per_player_min | 15.96 | 16.52 | **16.24** |
| side_flips_by_class.2_share_pct | 40.26 | 42.05 | **41.15** |
| side_flips_by_class.3_per_player_min | 13.09 | 11.27 | **12.18** |
| side_flips_by_class.3_share_pct | 10.52 | 9.74 | **10.13** |
| side_flips_cause.desired_per_player_min | 10.48 | 9.83 | **10.15** |
| side_flips_cause.filter_per_player_min | 11.36 | 11.34 | **11.35** |
| side_flips_cause.limiter_per_player_min | 1.25 | 1.29 | **1.27** |
| side_flips_cause.sampler_per_player_min | 1.12 | 1.25 | **1.19** |
| side_flips_per_player_min | 24.21 | 23.71 | **23.96** |
| side_flips_schmitt_per_player_min | 37.95 | 37.34 | **37.64** |
| side_flips_speed_ge3_per_player_min | 32.22 | 30.65 | **31.44** |
| side_flips_speed_lt3_per_player_min | 8.87 | 10.55 | **9.71** |
| speed_oscillation_pct | 4.71 | 4.79 | **4.75** |
| turn_rate_mean_deg_per_s | 98.36 | 99.72 | **99.04** |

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
| correction_vel_corrected_p50_mps | 0.35 | 0.35 | **0.35** |
| correction_vel_corrected_p99_mps | 7.60 | 11.59 | **9.60** |
| correction_vel_corrected_pct | 0.08 | 0.08 | **0.08** |
| correction_vel_max_mps | 10.83 | 12.57 | **11.70** |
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
| cruise_over72_pct | 31.28 | 30.52 | **30.90** |
| dual_chaser_pct_of_loose | 14.46 | 13.94 | **14.20** |
| dual_chaser_ticks_per_min | 295.6 | 284.7 | **290.1** |
| engagers3_pct_of_carrier_ticks | 0 | 0.05 | **0.02** |
| engagers3_ticks_per_min | 0 | 0.33 | **0.17** |
| mark_steal_per_defender_min | 0.04 | 0.08 | **0.06** |
| max_simultaneous_chasers | 3 | 4 | **3.50** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 5.67 | 4.67 | **5.17** |
| headers_clear | 1 | 0.67 | **0.83** |
| headers_pass | 1.67 | 2.67 | **2.17** |
| headers_shot | 3 | 1.33 | **2.17** |
| jumps_gk | 8 | 10 | **9** |
| jumps_outfield | 15.67 | 12.67 | **14.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.47 | 17.28 | 31-46 |
| width_m | 17.16 | 17.72 | 35-48 |
| stretch_m | 9.88 | 9.02 | 7-16 |
| nearest_mate_mean_m | 11.07 | 10.71 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.50 | 5.16 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 semi_pro vs semi_pro (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty semi_pro --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `85eafa9d3986eaeb` | |
| 2 | `4dbd1c6f3f62c32d` | |
| 3 | `c6b14627f53944df` | |

Match meta (mean over seeds): goals_total = 8, open_play_minutes = 10.01, open_play_pct_of_ticks = 91.09, shots_total = 42.67, ticks_simulated = 39559

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 0.67 | **0.83** |
| goals | 3.33 | 4.67 | **4** |
| offsides | 1 | 2 | **1.50** |
| passes_completed_pct | 86.50 | 87.59 | **87.05** |
| possession_pct | 47.55 | 52.45 | **50** |
| shots | 20.67 | 22 | **21.33** |
| shots_on_target | 7.33 | 8 | **7.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 20.67 | 22 | **21.33** |
| goals_per_shot | 0.15 | 0.21 | **0.18** |
| mean_distance_m | 11.23 | 10.56 | **10.90** |
| outside_box_pct | 46.93 | 41.07 | **44.00** |
| penalties | 0.33 | 0.33 | **0.33** |
| per_10min | 20.65 | 21.99 | **21.32** |
| sot_pct | 36.38 | 36.31 | **36.34** |
| xg | 4.02 | 4.57 | **4.29** |
| xg_per_10min | 4.02 | 4.56 | **4.29** |
| xg_per_shot | 0.20 | 0.21 | **0.20** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 153.6 | 165.6 | **159.6** |
| clearances_per_10min | 1.67 | 2.00 | **1.83** |
| completion.ground_pct | 88.79 | 90.78 | **89.78** |
| completion.lofted_pct | 28.97 | 32.26 | **30.62** |
| completion.switch_pct | 100 | 38.89 | **69.44** |
| completion.through_pct | 85.01 | 86.27 | **85.64** |
| completion_pct | 85.38 | 86.77 | **86.07** |
| forward_share_pct | 57.50 | 55.53 | **56.51** |
| ground_share_pct | 53.61 | 59.98 | **56.79** |
| intercepted_pct | 12.90 | 11.09 | **11.99** |
| lofted_share_pct | 3.04 | 4.59 | **3.82** |
| mean_length_m | 12.75 | 12.40 | **12.58** |
| restart_passes_per_10min | 16.66 | 12.99 | **14.82** |
| switch_share_pct | 0.40 | 1.58 | **0.99** |
| through_share_pct | 43.36 | 35.43 | **39.39** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 18.99 | 18.32 | **18.66** |
| interceptions_per_10min | 18.32 | 19.66 | **18.99** |
| tackle_attempts_per_10min | 19.66 | 17.66 | **18.66** |
| tackle_success_pct | 44.58 | 53.89 | **49.24** |
| tackles_won_per_10min | 8.66 | 9.66 | **9.16** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.44 | 0.38 | **0.41** |
| closing_down_median_s | 0.17 | 0.12 | **0.14** |
| closing_down_unpressed_pct | 47.13 | 46.24 | **46.69** |
| pressure_share_pct | 32.57 | 30.21 | **31.39** |
| receptions_per_10min | 187.9 | 178.6 | **183.2** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 5.56 | 14.95 | **10.25** |
| goals_within_10s_per_10min | 0.33 | 1.67 | **1.00** |
| high_turnovers_won_per_10min | 6.99 | 11.66 | **9.33** |
| shot_pct_of_high_turnovers | 55.56 | 68.65 | **62.10** |
| shots_within_10s_per_10min | 4.00 | 8.33 | **6.16** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.33 | **0.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 0.67 | **0.83** |
| fouls.challenge_per_10min | 0.67 | 0.67 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.00 | 0.67 | **0.83** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.33 | 0.33 | **0.33** |
| penalties_conceded | 0.33 | 0.33 | **0.33** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 8.00 | 13.33 | **10.66** |
| controlled_player_episodes_per_10min | 57.97 | 59.63 | **58.80** |
| episodes_per_10min | 93.61 | 93.61 | **93.61** |
| initiated_per_10min | 45.30 | 48.31 | **46.81** |
| off_ball_episodes_per_10min | 72.29 | 72.29 | **72.29** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 19.05 | 48.54 | **33.80** |
| catches | 1.33 | 4.67 | **3** |
| claims_non_save | 1 | 1 | **1** |
| dive.count | 10 | 11.33 | **10.67** |
| dive.down_max_ticks | 33.67 | 36.33 | **35** |
| dive.down_mean_ticks | 15.56 | 19.37 | **17.46** |
| dive.duration_max_ticks | 56.33 | 49.67 | **53** |
| dive.duration_mean_ticks | 28.29 | 27.05 | **27.67** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 23.02 | 11.82 | **17.42** |
| dive.live_ball_down.airborne_ticks_per_10min | 101.3 | 109.9 | **105.6** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 132.3 | 141.6 | **136.9** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 22.66 | 12.66 | **17.66** |
| dive.live_ball_down_ticks | 155 | 154.3 | **154.7** |
| dive.live_ball_down_ticks_per_10min | 154.9 | 154.2 | **154.6** |
| dive.per_10min | 10.00 | 11.33 | **10.66** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 49.21 | 51.44 | **50.33** |
| excursion_mean_s | 0.19 | 0.22 | **0.20** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 2.33 | 5.67 | **4** |
| goals_conceded | 4.67 | 3.33 | **4** |
| goals_conceded_gk_gt3m_off_line | 2.33 | 2.33 | **2.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1 | 1.58 | **1.29** |
| hands.hold_mean_s | 1.09 | 1.08 | **1.09** |
| hands.holds | 2.33 | 4.67 | **3.50** |
| line_dist_at_conceded_shot_mean_m | 2.96 | 3.08 | **3.02** |
| line_dist_max_m | 5.73 | 5.40 | **5.56** |
| line_dist_mean_m | 3.08 | 3.11 | **3.09** |
| parries | 4 | 2.67 | **3.33** |
| parry_central_rest_pct | 5.56 | 0 | **2.78** |
| pct_outside_6yd | 0.08 | 0.04 | **0.06** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 1.33 | 0.67 | **1** |
| rush_per_10min | 1.33 | 0.67 | **1.00** |
| saves | 7 | 9.33 | **8.17** |
| tips_over | 1.67 | 2 | **1.83** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.00 | 8.90 | **8.95** |
| attacking.anchor_dist_m.forward | 12.25 | 12.52 | **12.38** |
| attacking.anchor_dist_m.goalkeeper | 1.14 | 1.12 | **1.13** |
| attacking.anchor_dist_m.midfielder | 15.08 | 15.63 | **15.35** |
| attacking.anchor_dist_shape_m.defender | 5.16 | 4.91 | **5.04** |
| attacking.anchor_dist_shape_m.forward | 8.37 | 9.09 | **8.73** |
| attacking.anchor_dist_shape_m.midfielder | 9.33 | 9.81 | **9.57** |
| attacking.bbox_area_m2 | 343.7 | 354.0 | **348.9** |
| attacking.bbox_depth_m | 19.70 | 20.24 | **19.97** |
| attacking.bbox_width_m | 17.33 | 17.28 | **17.30** |
| attacking.length_m | 19.70 | 20.24 | **19.97** |
| attacking.nearest_mate_mean_m | 10.99 | 11.09 | **11.04** |
| attacking.nearest_mate_p10_m | 4.64 | 4.49 | **4.56** |
| attacking.pct_of_open_play | 48.40 | 51.60 | **50** |
| attacking.stretch_m | 9.68 | 9.84 | **9.76** |
| attacking.width_m | 17.33 | 17.28 | **17.30** |
| defending.anchor_dist_m.defender | 8.19 | 8.25 | **8.22** |
| defending.anchor_dist_m.forward | 14.99 | 14.46 | **14.72** |
| defending.anchor_dist_m.goalkeeper | 1.29 | 1.29 | **1.29** |
| defending.anchor_dist_m.midfielder | 14.37 | 13.98 | **14.17** |
| defending.anchor_dist_shape_m.defender | 7.23 | 7.33 | **7.28** |
| defending.anchor_dist_shape_m.forward | 8.58 | 8.48 | **8.53** |
| defending.anchor_dist_shape_m.midfielder | 8.32 | 7.97 | **8.14** |
| defending.bbox_area_m2 | 288.3 | 297.0 | **292.7** |
| defending.bbox_depth_m | 16.37 | 16.75 | **16.56** |
| defending.bbox_width_m | 16.99 | 16.96 | **16.98** |
| defending.length_m | 16.37 | 16.75 | **16.56** |
| defending.line_x_std_m | 4.56 | 4.76 | **4.66** |
| defending.line_x_variance_m2 | 30.25 | 33.57 | **31.91** |
| defending.nearest_mate_mean_m | 10.26 | 10.34 | **10.30** |
| defending.nearest_mate_p10_m | 5.24 | 5.20 | **5.22** |
| defending.pct_of_open_play | 51.60 | 48.40 | **50** |
| defending.pct_outfield_behind_ball | 62.84 | 61.91 | **62.37** |
| defending.stretch_m | 8.58 | 8.71 | **8.65** |
| defending.swarm2_pct | 0.24 | 0.02 | **0.13** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.99 | 16.96 | **16.98** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 31.65 | 28.32 | **29.98** |
| counterpress_pct | 34.61 | 39.89 | **37.25** |
| forward_recovery_speed_mps_0_5s | 6.23 | 6.15 | **6.19** |
| forward_sprint_share_0_5s | 56.42 | 53.78 | **55.10** |
| forward_sprint_share_0_5s_7mps | 43.48 | 41.01 | **42.25** |
| forwards_staying_high_mean | 0.86 | 0.81 | **0.83** |
| in_shape_at_turnover_pct | 45.78 | 38.89 | **42.33** |
| mid_recovery_speed_mps_0_5s | 5.99 | 6.33 | **6.16** |
| mid_sprint_share_0_5s | 51.26 | 57.97 | **54.61** |
| mid_sprint_share_0_5s_7mps | 40.07 | 46.30 | **43.18** |
| outfield_stamina_end_permille | 977.6 | 959 | **968.3** |
| pct_outfield_behind_ball_at_3s | 60.50 | 61.87 | **61.18** |
| pct_outfield_behind_ball_at_6s | 60.92 | 66.10 | **63.51** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 14.11 | 12.04 | **13.07** |
| time_to_shape_s | 1.06 | 1.13 | **1.10** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 28.61 | 28.47 | **28.54** |
| time_to_shape_static_s | 0.89 | 1.14 | **1.02** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 23.23 | 25.05 | **24.14** |
| cluster_pct | 1.13 | 2.11 | **1.62** |
| depth_m | 20.18 | 20.55 | **20.37** |
| forward_options_mean | 0.23 | 0.17 | **0.20** |
| nearest_option_dist_m | 12.94 | 12.63 | **12.79** |
| open_options_mean | 1.29 | 1.25 | **1.27** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 67.45 | 62.44 | **64.95** |
| passes_completed_tracked | 129 | 138.3 | **133.7** |
| release_pass_completed_pct | 63.69 | 59.49 | **61.59** |
| releases_per_10min | 16.99 | 16.66 | **16.82** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 5.00 | 8.66 | **6.83** |
| ticks_with_le1_option_pct | 55.17 | 55.73 | **55.45** |
| width_m | 17.55 | 17.46 | **17.50** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.88 | 11.91 | **11.90** |
| accel_gt10_pct | 44.48 | 44.27 | **44.38** |
| accel_mean_mps2 | 11.82 | 11.86 | **11.84** |
| class_time_pct.0 | 11.59 | 12.32 | **11.96** |
| class_time_pct.1 | 8.11 | 7.36 | **7.73** |
| class_time_pct.2 | 61.45 | 60.95 | **61.20** |
| class_time_pct.3 | 18.85 | 19.37 | **19.11** |
| dspeed_max_mps_per_tick | 7.50 | 6.55 | **7.02** |
| heading_change_p95_deg_per_tick_gt3mps | 4.48 | 4.44 | **4.46** |
| heading_change_pct.0_10 | 98.09 | 98.19 | **98.14** |
| heading_change_pct.10_45 | 1.90 | 1.80 | **1.85** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0 | **0.00** |
| heading_sign_flips_per_player_min | 11.58 | 11.94 | **11.76** |
| lateral_accel_mean_mps2 | 7.91 | 8.05 | **7.98** |
| reversals_per_player_min | 0.01 | 0 | **0.01** |
| side_flips_by_class.0_per_player_min | 99.76 | 95.84 | **97.80** |
| side_flips_by_class.0_share_pct | 41.66 | 42.25 | **41.95** |
| side_flips_by_class.1_per_player_min | 24.76 | 27.45 | **26.10** |
| side_flips_by_class.1_share_pct | 7.26 | 7.22 | **7.24** |
| side_flips_by_class.2_per_player_min | 18.68 | 18.57 | **18.62** |
| side_flips_by_class.2_share_pct | 41.38 | 40.39 | **40.88** |
| side_flips_by_class.3_per_player_min | 14.33 | 14.61 | **14.47** |
| side_flips_by_class.3_share_pct | 9.71 | 10.14 | **9.93** |
| side_flips_cause.desired_per_player_min | 12.62 | 12.94 | **12.78** |
| side_flips_cause.filter_per_player_min | 12.46 | 12.30 | **12.38** |
| side_flips_cause.limiter_per_player_min | 1.08 | 1.15 | **1.12** |
| side_flips_cause.sampler_per_player_min | 1.59 | 1.57 | **1.58** |
| side_flips_per_player_min | 27.75 | 27.96 | **27.86** |
| side_flips_schmitt_per_player_min | 41.84 | 40.76 | **41.30** |
| side_flips_speed_ge3_per_player_min | 36.23 | 36.41 | **36.32** |
| side_flips_speed_lt3_per_player_min | 11.02 | 11.07 | **11.05** |
| speed_oscillation_pct | 4.92 | 4.96 | **4.94** |
| turn_rate_mean_deg_per_s | 104.1 | 102.8 | **103.5** |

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
| correction_vel_corrected_p50_mps | 0.37 | 0.38 | **0.38** |
| correction_vel_corrected_p99_mps | 11.67 | 12.72 | **12.19** |
| correction_vel_corrected_pct | 0.08 | 0.08 | **0.08** |
| correction_vel_max_mps | 12.16 | 13.36 | **12.76** |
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
| cruise_over72_pct | 30.29 | 31.70 | **30.99** |
| dual_chaser_pct_of_loose | 17.00 | 16.45 | **16.73** |
| dual_chaser_ticks_per_min | 307.9 | 297.7 | **302.8** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.13 | 0.04 | **0.08** |
| max_simultaneous_chasers | 4 | 3.67 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 5.67 | 4.67 | **5.17** |
| headers_clear | 1.67 | 0.67 | **1.17** |
| headers_pass | 1.33 | 1.33 | **1.33** |
| headers_shot | 2.67 | 2.67 | **2.67** |
| jumps_gk | 8.67 | 9.33 | **9** |
| jumps_outfield | 12.67 | 12 | **12.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.97 | 16.56 | 31-46 |
| width_m | 17.30 | 16.98 | 35-48 |
| stretch_m | 9.76 | 8.65 | 7-16 |
| nearest_mate_mean_m | 11.04 | 10.30 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.56 | 5.22 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `ed15b0103b17d724` | |
| 2 | `39eba02fb9676239` | |
| 3 | `0dfab704db71c887` | |

Match meta (mean over seeds): goals_total = 7, open_play_minutes = 10.00, open_play_pct_of_ticks = 92.37, shots_total = 34.67, ticks_simulated = 38984

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 0 | **0.33** |
| goals | 4.33 | 2.67 | **3.50** |
| offsides | 0 | 1.33 | **0.67** |
| passes_completed_pct | 85.29 | 87.41 | **86.35** |
| possession_pct | 44.90 | 55.10 | **50** |
| shots | 14.67 | 20 | **17.33** |
| shots_on_target | 8.33 | 9 | **8.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 14.67 | 20 | **17.33** |
| goals_per_shot | 0.28 | 0.13 | **0.21** |
| mean_distance_m | 10.45 | 10.49 | **10.47** |
| outside_box_pct | 28.73 | 33.87 | **31.30** |
| penalties | 0 | 0 | **0** |
| per_10min | 14.67 | 20.00 | **17.33** |
| sot_pct | 57.29 | 45.10 | **51.19** |
| xg | 2.97 | 3.93 | **3.45** |
| xg_per_10min | 2.97 | 3.93 | **3.45** |
| xg_per_shot | 0.21 | 0.20 | **0.20** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 172.3 | 210.0 | **191.2** |
| clearances_per_10min | 3.33 | 3.33 | **3.33** |
| completion.ground_pct | 91.08 | 91.88 | **91.48** |
| completion.lofted_pct | 53.33 | 30.95 | **42.14** |
| completion.switch_pct | 27.78 | 16.67 | **22.22** |
| completion.through_pct | 81.93 | 82.33 | **82.13** |
| completion_pct | 85.50 | 86.66 | **86.08** |
| forward_share_pct | 60.04 | 51.75 | **55.90** |
| ground_share_pct | 52.38 | 60.78 | **56.58** |
| intercepted_pct | 13.15 | 11.75 | **12.45** |
| lofted_share_pct | 3.25 | 3.01 | **3.13** |
| mean_length_m | 12.67 | 12.29 | **12.48** |
| restart_passes_per_10min | 11.00 | 13.67 | **12.33** |
| switch_share_pct | 1.15 | 1.27 | **1.21** |
| through_share_pct | 44.37 | 36.20 | **40.28** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 24.33 | 21.67 | **23.00** |
| interceptions_per_10min | 24.67 | 22.67 | **23.67** |
| tackle_attempts_per_10min | 21.33 | 23.00 | **22.17** |
| tackle_success_pct | 49.43 | 66.75 | **58.09** |
| tackles_won_per_10min | 10.67 | 15.33 | **13.00** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.34 | 0.32 | **0.33** |
| closing_down_median_s | 0.16 | 0.09 | **0.13** |
| closing_down_unpressed_pct | 49.29 | 47.07 | **48.18** |
| pressure_share_pct | 29.95 | 29.74 | **29.85** |
| receptions_per_10min | 238.0 | 200.0 | **219.0** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 14.29 | 4.76 | **9.52** |
| goals_within_10s_per_10min | 1 | 0.67 | **0.83** |
| high_turnovers_won_per_10min | 6.67 | 15.67 | **11.17** |
| shot_pct_of_high_turnovers | 34.13 | 38.49 | **36.31** |
| shots_within_10s_per_10min | 2.33 | 6.00 | **4.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0.33 | **0.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 0 | **0.33** |
| fouls.challenge_per_10min | 0.33 | 0 | **0.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0 | **0.17** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 0 | **0.33** |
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
| carrier_episodes_per_10min | 12.00 | 11.67 | **11.83** |
| controlled_player_episodes_per_10min | 53.67 | 51.33 | **52.50** |
| episodes_per_10min | 82.66 | 82.66 | **82.66** |
| initiated_per_10min | 44.33 | 38.33 | **41.33** |
| off_ball_episodes_per_10min | 59.00 | 59.00 | **59.00** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 18.79 | 36.67 | **27.73** |
| catches | 2 | 2.33 | **2.17** |
| claims_non_save | 1.33 | 0 | **0.67** |
| dive.count | 12 | 10 | **11** |
| dive.down_max_ticks | 26.33 | 39.33 | **32.83** |
| dive.down_mean_ticks | 11.77 | 19.59 | **15.68** |
| dive.duration_max_ticks | 36 | 56.33 | **46.17** |
| dive.duration_mean_ticks | 24.27 | 27.58 | **25.92** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 8.89 | 19.91 | **14.40** |
| dive.live_ball_down.airborne_ticks_per_10min | 142.3 | 113.7 | **128.0** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 192.0 | 134.0 | **163.0** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 25.00 | 18.00 | **21.50** |
| dive.live_ball_down_ticks | 217 | 152 | **184.5** |
| dive.live_ball_down_ticks_per_10min | 217.0 | 152.0 | **184.5** |
| dive.per_10min | 12.00 | 10.00 | **11.00** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 45.90 | 55.06 | **50.48** |
| excursion_mean_s | 0.28 | 0 | **0.14** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 3.33 | 2.33 | **2.83** |
| goals_conceded | 2.67 | 4.33 | **3.50** |
| goals_conceded_gk_gt3m_off_line | 2 | 3 | **2.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.56 | 1.82 | **1.69** |
| hands.hold_mean_s | 1.26 | 1.50 | **1.38** |
| hands.holds | 2.33 | 2.33 | **2.33** |
| line_dist_at_conceded_shot_mean_m | 3.18 | 2.97 | **3.08** |
| line_dist_max_m | 5.43 | 5.10 | **5.26** |
| line_dist_mean_m | 3.08 | 3.12 | **3.10** |
| parries | 6.67 | 4 | **5.33** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.05 | 0 | **0.02** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.33 | 0 | **0.17** |
| rush_per_10min | 0.33 | 0 | **0.17** |
| saves | 10.67 | 7 | **8.83** |
| tips_over | 2 | 0.67 | **1.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.14 | 9.50 | **8.82** |
| attacking.anchor_dist_m.forward | 13.59 | 12.18 | **12.89** |
| attacking.anchor_dist_m.goalkeeper | 1.15 | 1.10 | **1.13** |
| attacking.anchor_dist_m.midfielder | 15.94 | 15.97 | **15.96** |
| attacking.anchor_dist_shape_m.defender | 5.05 | 5.19 | **5.12** |
| attacking.anchor_dist_shape_m.forward | 9.21 | 9.59 | **9.40** |
| attacking.anchor_dist_shape_m.midfielder | 10.83 | 10.00 | **10.42** |
| attacking.bbox_area_m2 | 330.0 | 339.9 | **335.0** |
| attacking.bbox_depth_m | 19.38 | 20.05 | **19.72** |
| attacking.bbox_width_m | 16.79 | 16.90 | **16.84** |
| attacking.length_m | 19.38 | 20.05 | **19.72** |
| attacking.nearest_mate_mean_m | 10.72 | 10.88 | **10.80** |
| attacking.nearest_mate_p10_m | 4.47 | 4.27 | **4.37** |
| attacking.pct_of_open_play | 46.06 | 53.94 | **50** |
| attacking.stretch_m | 9.46 | 9.70 | **9.58** |
| attacking.width_m | 16.79 | 16.90 | **16.84** |
| defending.anchor_dist_m.defender | 7.76 | 8.77 | **8.27** |
| defending.anchor_dist_m.forward | 15.60 | 13.64 | **14.62** |
| defending.anchor_dist_m.goalkeeper | 1.30 | 1.26 | **1.28** |
| defending.anchor_dist_m.midfielder | 14.94 | 14.05 | **14.50** |
| defending.anchor_dist_shape_m.defender | 7.46 | 7.15 | **7.31** |
| defending.anchor_dist_shape_m.forward | 9.11 | 8.93 | **9.02** |
| defending.anchor_dist_shape_m.midfielder | 9.39 | 8.23 | **8.81** |
| defending.bbox_area_m2 | 257.0 | 287.2 | **272.1** |
| defending.bbox_depth_m | 15.76 | 16.95 | **16.36** |
| defending.bbox_width_m | 15.90 | 16.60 | **16.25** |
| defending.length_m | 15.76 | 16.95 | **16.36** |
| defending.line_x_std_m | 4.46 | 5.13 | **4.79** |
| defending.line_x_variance_m2 | 29.21 | 37.26 | **33.24** |
| defending.nearest_mate_mean_m | 9.65 | 10.17 | **9.91** |
| defending.nearest_mate_p10_m | 4.83 | 5.07 | **4.95** |
| defending.pct_of_open_play | 53.94 | 46.06 | **50** |
| defending.pct_outfield_behind_ball | 62.92 | 63.41 | **63.17** |
| defending.stretch_m | 8.18 | 8.69 | **8.43** |
| defending.swarm2_pct | 0.15 | 0.04 | **0.09** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.90 | 16.60 | **16.25** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 40.33 | 41.33 | **40.83** |
| counterpress_pct | 47.48 | 48.41 | **47.94** |
| forward_recovery_speed_mps_0_5s | 5.67 | 6.09 | **5.88** |
| forward_sprint_share_0_5s | 45.51 | 52.96 | **49.24** |
| forward_sprint_share_0_5s_7mps | 32.46 | 41.24 | **36.85** |
| forwards_staying_high_mean | 0.83 | 0.83 | **0.83** |
| in_shape_at_turnover_pct | 48.65 | 38.15 | **43.40** |
| mid_recovery_speed_mps_0_5s | 5.96 | 6.45 | **6.20** |
| mid_sprint_share_0_5s | 51.08 | 59.35 | **55.22** |
| mid_sprint_share_0_5s_7mps | 39.69 | 48.14 | **43.92** |
| outfield_stamina_end_permille | 962.8 | 979.6 | **971.2** |
| pct_outfield_behind_ball_at_3s | 58.93 | 60.33 | **59.63** |
| pct_outfield_behind_ball_at_6s | 68.46 | 66.49 | **67.48** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 12.85 | 16.12 | **14.49** |
| time_to_shape_s | 0.83 | 1.10 | **0.96** |
| time_to_shape_static_capped_pct | 1.45 | 0 | **0.72** |
| time_to_shape_static_excluded_pct | 35.57 | 37.22 | **36.39** |
| time_to_shape_static_s | 0.93 | 0.73 | **0.83** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.30 | 26.15 | **23.73** |
| cluster_pct | 1.96 | 2.45 | **2.20** |
| depth_m | 19.49 | 20.16 | **19.82** |
| forward_options_mean | 0.22 | 0.20 | **0.21** |
| nearest_option_dist_m | 12.71 | 12.73 | **12.72** |
| open_options_mean | 1.29 | 1.28 | **1.29** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 64.39 | 64.30 | **64.34** |
| passes_completed_tracked | 145 | 180 | **162.5** |
| release_pass_completed_pct | 52.38 | 61.33 | **56.85** |
| releases_per_10min | 26.67 | 35.00 | **30.83** |
| run_abandon_per_10min | 0.67 | 0 | **0.33** |
| runs_in_behind_per_10min | 3.67 | 9.00 | **6.33** |
| ticks_with_le1_option_pct | 54.77 | 56.90 | **55.84** |
| width_m | 17.07 | 16.91 | **16.99** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.35 | 12.14 | **12.25** |
| accel_gt10_pct | 46.53 | 45.25 | **45.89** |
| accel_mean_mps2 | 12.26 | 12.08 | **12.17** |
| class_time_pct.0 | 11.73 | 13.09 | **12.41** |
| class_time_pct.1 | 8.23 | 6.87 | **7.55** |
| class_time_pct.2 | 62.00 | 60.88 | **61.44** |
| class_time_pct.3 | 18.04 | 19.17 | **18.61** |
| dspeed_max_mps_per_tick | 7.04 | 6.57 | **6.80** |
| heading_change_p95_deg_per_tick_gt3mps | 4.56 | 4.52 | **4.54** |
| heading_change_pct.0_10 | 97.99 | 98.06 | **98.03** |
| heading_change_pct.10_45 | 2.01 | 1.93 | **1.97** |
| heading_change_pct.45_90 | 0.00 | 0.01 | **0.00** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 12.71 | 13.37 | **13.04** |
| lateral_accel_mean_mps2 | 8.16 | 8.31 | **8.24** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 101.5 | 105.3 | **103.4** |
| side_flips_by_class.0_share_pct | 39.83 | 44.83 | **42.33** |
| side_flips_by_class.1_per_player_min | 28.12 | 27.77 | **27.94** |
| side_flips_by_class.1_share_pct | 7.78 | 6.22 | **7.00** |
| side_flips_by_class.2_per_player_min | 21.01 | 19.57 | **20.29** |
| side_flips_by_class.2_share_pct | 43.52 | 38.67 | **41.09** |
| side_flips_by_class.3_per_player_min | 14.71 | 16.49 | **15.60** |
| side_flips_by_class.3_share_pct | 8.88 | 10.28 | **9.58** |
| side_flips_cause.desired_per_player_min | 13.52 | 14.77 | **14.15** |
| side_flips_cause.filter_per_player_min | 13.60 | 13.22 | **13.41** |
| side_flips_cause.limiter_per_player_min | 0.99 | 0.98 | **0.99** |
| side_flips_cause.sampler_per_player_min | 1.78 | 1.79 | **1.79** |
| side_flips_per_player_min | 29.89 | 30.77 | **30.33** |
| side_flips_schmitt_per_player_min | 42.89 | 43.28 | **43.08** |
| side_flips_speed_ge3_per_player_min | 38.11 | 40.55 | **39.33** |
| side_flips_speed_lt3_per_player_min | 13.27 | 11.69 | **12.48** |
| speed_oscillation_pct | 5.05 | 5.10 | **5.07** |
| turn_rate_mean_deg_per_s | 107.8 | 106.4 | **107.1** |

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
| correction_vel_corrected_p50_mps | 0.48 | 0.49 | **0.48** |
| correction_vel_corrected_p99_mps | 12.83 | 12.12 | **12.48** |
| correction_vel_corrected_pct | 0.08 | 0.08 | **0.08** |
| correction_vel_max_mps | 13.25 | 13.02 | **13.13** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.05 | 0.06 | **0.05** |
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
| cruise_over72_pct | 30.51 | 31.95 | **31.23** |
| dual_chaser_pct_of_loose | 17.98 | 19.46 | **18.72** |
| dual_chaser_ticks_per_min | 333.2 | 360.2 | **346.7** |
| engagers3_pct_of_carrier_ticks | 0 | 0.01 | **0.00** |
| engagers3_ticks_per_min | 0 | 0.07 | **0.03** |
| mark_steal_per_defender_min | 0.10 | 0.07 | **0.09** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4.33 | 5 | **4.67** |
| headers_clear | 1.67 | 0.33 | **1** |
| headers_pass | 1.67 | 2.33 | **2** |
| headers_shot | 1 | 2.33 | **1.67** |
| jumps_gk | 9.67 | 5.33 | **7.50** |
| jumps_outfield | 10.33 | 9 | **9.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.72 | 16.36 | 31-46 |
| width_m | 16.84 | 16.25 | 35-48 |
| stretch_m | 9.58 | 8.43 | 7-16 |
| nearest_mate_mean_m | 10.80 | 9.91 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.37 | 4.95 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 world_class vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `3e1e41d33e8afb73` | |
| 2 | `3944742ebe8b4a83` | |
| 3 | `b96f5ecd43af4be7` | |

Match meta (mean over seeds): goals_total = 5, open_play_minutes = 10, open_play_pct_of_ticks = 93.84, shots_total = 20, ticks_simulated = 38363.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 0.67 | **1** |
| goals | 2.33 | 2.67 | **2.50** |
| offsides | 1.33 | 2 | **1.67** |
| passes_completed_pct | 85.35 | 87.70 | **86.52** |
| possession_pct | 48.92 | 51.08 | **50** |
| shots | 9.67 | 10.33 | **10** |
| shots_on_target | 6.33 | 5.67 | **6** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 9.67 | 10.33 | **10** |
| goals_per_shot | 0.25 | 0.27 | **0.26** |
| mean_distance_m | 10.38 | 10.66 | **10.52** |
| outside_box_pct | 14.81 | 25.07 | **19.94** |
| penalties | 0 | 0 | **0** |
| per_10min | 9.67 | 10.33 | **10** |
| sot_pct | 66.20 | 54.99 | **60.59** |
| xg | 1.92 | 1.97 | **1.94** |
| xg_per_10min | 1.92 | 1.97 | **1.94** |
| xg_per_shot | 0.20 | 0.19 | **0.19** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 195.7 | 204.3 | **200** |
| clearances_per_10min | 2.67 | 2.33 | **2.50** |
| completion.ground_pct | 89.66 | 92.37 | **91.02** |
| completion.lofted_pct | 49.52 | 47.68 | **48.60** |
| completion.switch_pct | 8.33 | 33.33 | **20.83** |
| completion.through_pct | 82.00 | 85.59 | **83.80** |
| completion_pct | 85.39 | 87.95 | **86.67** |
| forward_share_pct | 48.88 | 52.18 | **50.53** |
| ground_share_pct | 57.86 | 55.87 | **56.86** |
| intercepted_pct | 10.18 | 8.13 | **9.15** |
| lofted_share_pct | 2.20 | 3.59 | **2.89** |
| mean_length_m | 12.64 | 12.32 | **12.48** |
| restart_passes_per_10min | 12.67 | 11.33 | **12** |
| switch_share_pct | 1.35 | 1.12 | **1.23** |
| through_share_pct | 39.95 | 40.54 | **40.24** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 16.33 | 19 | **17.67** |
| interceptions_per_10min | 16.67 | 20 | **18.33** |
| tackle_attempts_per_10min | 39 | 36.33 | **37.67** |
| tackle_success_pct | 71.35 | 60.63 | **65.99** |
| tackles_won_per_10min | 28 | 22 | **25** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.39 | 0.36 | **0.37** |
| closing_down_median_s | 0.14 | 0.06 | **0.10** |
| closing_down_unpressed_pct | 45.06 | 46.80 | **45.93** |
| pressure_share_pct | 31.69 | 32.56 | **32.13** |
| receptions_per_10min | 234.3 | 221.3 | **227.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 8.33 | 7.50 | **7.92** |
| goals_within_10s_per_10min | 0.33 | 1 | **0.67** |
| high_turnovers_won_per_10min | 8.67 | 13.33 | **11** |
| shot_pct_of_high_turnovers | 25.87 | 20.71 | **23.29** |
| shots_within_10s_per_10min | 2 | 2.67 | **2.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 1.33 | **0.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 0.67 | **1** |
| fouls.challenge_per_10min | 0.67 | 0.67 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.67 | 0 | **0.33** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 0.67 | **1** |
| fouls_per_yellow | NaN | 1 | **1** |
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
| carrier_episodes_per_10min | 21.33 | 26 | **23.67** |
| controlled_player_episodes_per_10min | 82.67 | 88.67 | **85.67** |
| episodes_per_10min | 125 | 125 | **125** |
| initiated_per_10min | 61 | 64 | **62.50** |
| off_ball_episodes_per_10min | 77.67 | 77.67 | **77.67** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 64.29 | 31.94 | **48.12** |
| catches | 2.67 | 1.67 | **2.17** |
| claims_non_save | 0.33 | 0 | **0.17** |
| dive.count | 7.33 | 6.67 | **7** |
| dive.down_max_ticks | 46.33 | 36.33 | **41.33** |
| dive.down_mean_ticks | 23.44 | 19.95 | **21.70** |
| dive.duration_max_ticks | 68.33 | 49.33 | **58.83** |
| dive.duration_mean_ticks | 33.17 | 27.37 | **30.27** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 15.87 | 16.19 | **16.03** |
| dive.live_ball_down.airborne_ticks_per_10min | 77 | 79 | **78** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 81 | 90.67 | **85.83** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 19.67 | 8.67 | **14.17** |
| dive.live_ball_down_ticks | 100.7 | 99.33 | **100** |
| dive.live_ball_down_ticks_per_10min | 100.7 | 99.33 | **100** |
| dive.per_10min | 7.33 | 6.67 | **7** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 65.21 | 55.46 | **60.34** |
| excursion_mean_s | 0.28 | 0.13 | **0.21** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 3 | 1.67 | **2.33** |
| goals_conceded | 2.67 | 2.33 | **2.50** |
| goals_conceded_gk_gt3m_off_line | 2 | 2 | **2** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.28 | 1.84 | **2.06** |
| hands.hold_mean_s | 1.72 | 1.69 | **1.71** |
| hands.holds | 2.67 | 1.67 | **2.17** |
| line_dist_at_conceded_shot_mean_m | 3.71 | 4.45 | **4.08** |
| line_dist_max_m | 5.77 | 5.81 | **5.79** |
| line_dist_mean_m | 3.09 | 3.13 | **3.11** |
| parries | 2 | 3 | **2.50** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.05 | 0.05 | **0.05** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.67 | 0 | **0.33** |
| rush_count | 0.33 | 1.67 | **1** |
| rush_per_10min | 0.33 | 1.67 | **1** |
| saves | 4.67 | 5 | **4.83** |
| tips_over | 0 | 0.33 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.48 | 8.80 | **8.64** |
| attacking.anchor_dist_m.forward | 13.89 | 12.63 | **13.26** |
| attacking.anchor_dist_m.goalkeeper | 1.17 | 1.12 | **1.15** |
| attacking.anchor_dist_m.midfielder | 17.04 | 16.70 | **16.87** |
| attacking.anchor_dist_shape_m.defender | 5.85 | 5.48 | **5.66** |
| attacking.anchor_dist_shape_m.forward | 10.04 | 10.14 | **10.09** |
| attacking.anchor_dist_shape_m.midfielder | 12.24 | 12.23 | **12.24** |
| attacking.bbox_area_m2 | 316.2 | 308.5 | **312.4** |
| attacking.bbox_depth_m | 18.34 | 18.95 | **18.64** |
| attacking.bbox_width_m | 16.67 | 15.96 | **16.32** |
| attacking.length_m | 18.34 | 18.95 | **18.64** |
| attacking.nearest_mate_mean_m | 10.31 | 10.21 | **10.26** |
| attacking.nearest_mate_p10_m | 4.03 | 3.92 | **3.97** |
| attacking.pct_of_open_play | 50.69 | 49.31 | **50** |
| attacking.stretch_m | 9.10 | 9.15 | **9.13** |
| attacking.width_m | 16.67 | 15.96 | **16.32** |
| defending.anchor_dist_m.defender | 7.69 | 8.25 | **7.97** |
| defending.anchor_dist_m.forward | 14.83 | 13.86 | **14.34** |
| defending.anchor_dist_m.goalkeeper | 1.35 | 1.31 | **1.33** |
| defending.anchor_dist_m.midfielder | 15.47 | 15.41 | **15.44** |
| defending.anchor_dist_shape_m.defender | 7.87 | 7.43 | **7.65** |
| defending.anchor_dist_shape_m.forward | 9.81 | 9.56 | **9.69** |
| defending.anchor_dist_shape_m.midfielder | 10.92 | 10.66 | **10.79** |
| defending.bbox_area_m2 | 254.2 | 286.5 | **270.4** |
| defending.bbox_depth_m | 15.44 | 16.67 | **16.06** |
| defending.bbox_width_m | 15.82 | 16.45 | **16.13** |
| defending.length_m | 15.44 | 16.67 | **16.06** |
| defending.line_x_std_m | 4.58 | 5.11 | **4.84** |
| defending.line_x_variance_m2 | 31.82 | 38.22 | **35.02** |
| defending.nearest_mate_mean_m | 9.45 | 9.92 | **9.68** |
| defending.nearest_mate_p10_m | 3.83 | 3.94 | **3.89** |
| defending.pct_of_open_play | 49.31 | 50.69 | **50** |
| defending.pct_outfield_behind_ball | 62.98 | 66.37 | **64.68** |
| defending.stretch_m | 8.10 | 8.62 | **8.36** |
| defending.swarm2_pct | 2.51 | 2.49 | **2.50** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.82 | 16.45 | **16.13** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 41.33 | 40.67 | **41** |
| counterpress_pct | 47.27 | 50.54 | **48.91** |
| forward_recovery_speed_mps_0_5s | 5.93 | 6.11 | **6.02** |
| forward_sprint_share_0_5s | 50.49 | 52.58 | **51.53** |
| forward_sprint_share_0_5s_7mps | 39.82 | 41.47 | **40.64** |
| forwards_staying_high_mean | 0.83 | 0.95 | **0.89** |
| in_shape_at_turnover_pct | 44.86 | 51.01 | **47.94** |
| mid_recovery_speed_mps_0_5s | 6.11 | 6.08 | **6.09** |
| mid_sprint_share_0_5s | 54.58 | 52.99 | **53.79** |
| mid_sprint_share_0_5s_7mps | 44.45 | 42.20 | **43.32** |
| outfield_stamina_end_permille | 958.6 | 973.8 | **966.2** |
| pct_outfield_behind_ball_at_3s | 63.00 | 64.53 | **63.77** |
| pct_outfield_behind_ball_at_6s | 62.68 | 63.21 | **62.94** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 17.71 | 12.49 | **15.10** |
| time_to_shape_s | 0.95 | 0.61 | **0.78** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 35.59 | 19.99 | **27.79** |
| time_to_shape_static_s | 0.91 | 0.55 | **0.73** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.01 | 23.39 | **22.70** |
| cluster_pct | 5.02 | 4.01 | **4.52** |
| depth_m | 18.84 | 19.08 | **18.96** |
| forward_options_mean | 0.24 | 0.16 | **0.20** |
| nearest_option_dist_m | 12.60 | 12.46 | **12.53** |
| open_options_mean | 1.26 | 1.24 | **1.25** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 65.17 | 61.82 | **63.50** |
| passes_completed_tracked | 164.7 | 177 | **170.8** |
| release_pass_completed_pct | 54.34 | 60.40 | **57.37** |
| releases_per_10min | 31.33 | 36 | **33.67** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 5 | 5 | **5** |
| ticks_with_le1_option_pct | 55.47 | 57.54 | **56.50** |
| width_m | 16.37 | 15.62 | **15.99** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.99 | 12.97 | **12.98** |
| accel_gt10_pct | 48.93 | 48.45 | **48.69** |
| accel_mean_mps2 | 12.87 | 12.85 | **12.86** |
| class_time_pct.0 | 12.68 | 12.87 | **12.78** |
| class_time_pct.1 | 9.26 | 8.46 | **8.86** |
| class_time_pct.2 | 60.31 | 59.99 | **60.15** |
| class_time_pct.3 | 17.75 | 18.68 | **18.22** |
| dspeed_max_mps_per_tick | 6.32 | 6.48 | **6.40** |
| heading_change_p95_deg_per_tick_gt3mps | 4.55 | 4.63 | **4.59** |
| heading_change_pct.0_10 | 97.92 | 97.96 | **97.94** |
| heading_change_pct.10_45 | 2.07 | 2.03 | **2.05** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 15.00 | 14.86 | **14.93** |
| lateral_accel_mean_mps2 | 8.71 | 8.81 | **8.76** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 111.5 | 116.3 | **113.9** |
| side_flips_by_class.0_share_pct | 41.05 | 43.92 | **42.49** |
| side_flips_by_class.1_per_player_min | 33.51 | 28.33 | **30.92** |
| side_flips_by_class.1_share_pct | 9.06 | 7.03 | **8.05** |
| side_flips_by_class.2_per_player_min | 23.20 | 22.22 | **22.71** |
| side_flips_by_class.2_share_pct | 40.64 | 39.14 | **39.89** |
| side_flips_by_class.3_per_player_min | 18.03 | 18.03 | **18.03** |
| side_flips_by_class.3_share_pct | 9.26 | 9.90 | **9.58** |
| side_flips_cause.desired_per_player_min | 15.55 | 15.98 | **15.76** |
| side_flips_cause.filter_per_player_min | 15.14 | 14.46 | **14.80** |
| side_flips_cause.limiter_per_player_min | 1.51 | 1.19 | **1.35** |
| side_flips_cause.sampler_per_player_min | 2.23 | 2.42 | **2.32** |
| side_flips_per_player_min | 34.44 | 34.06 | **34.25** |
| side_flips_schmitt_per_player_min | 45.58 | 46.02 | **45.80** |
| side_flips_speed_ge3_per_player_min | 43.77 | 44.24 | **44.01** |
| side_flips_speed_lt3_per_player_min | 15.15 | 13.30 | **14.22** |
| speed_oscillation_pct | 5.25 | 5.19 | **5.22** |
| turn_rate_mean_deg_per_s | 112.1 | 112.3 | **112.2** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.15 | 0.15 | **0.15** |
| any.depth_mean_m | 0.05 | 0.05 | **0.05** |
| any.events_per_min | 0.17 | 0.17 | **0.17** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.13 | 0.13 | **0.13** |
| any.ticks_per_min | 0.30 | 0.30 | **0.30** |
| correction_vel_corrected_p50_mps | 0.42 | 0.40 | **0.41** |
| correction_vel_corrected_p99_mps | 12.56 | 12.39 | **12.48** |
| correction_vel_corrected_pct | 0.12 | 0.11 | **0.11** |
| correction_vel_max_mps | 13.71 | 12.93 | **13.32** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.07 | 0.07 | **0.07** |
| opponent.depth_max_m | 0.01 | 0.01 | **0.01** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.07 | 0.07 | **0.07** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.17 | 0.17 | **0.17** |
| teammate.depth_max_m | 0.15 | 0 | **0.07** |
| teammate.depth_mean_m | 0.13 | 0 | **0.06** |
| teammate.events_per_min | 0.10 | 0 | **0.05** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.13 | 0 | **0.07** |
| teammate.ticks_per_min | 0.13 | 0 | **0.07** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 2.50 | 2.50 | **2.50** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 14.67 | 14.67 | **14.67** |
| depth.mean_cm | 8.16 | 8.16 | **8.16** |
| depth.onset_closing_speed_mean_mps | 5.93 | 5.93 | **5.93** |
| depth.onset_closing_speed_shallow_mean_mps | 5.93 | 5.93 | **5.93** |
| depth.restart_onset_episodes_per_10min | 1 | 1 | **1** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1 | 1 | **1** |
| depth.ticks_gt5cm_per_10min | 1.33 | 1.33 | **1.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 33.22 | 31.21 | **32.21** |
| dual_chaser_pct_of_loose | 18.56 | 20.39 | **19.48** |
| dual_chaser_ticks_per_min | 356.3 | 392.1 | **374.2** |
| engagers3_pct_of_carrier_ticks | 0.14 | 0.24 | **0.19** |
| engagers3_ticks_per_min | 1.13 | 2 | **1.57** |
| mark_steal_per_defender_min | 0.07 | 0 | **0.04** |
| max_simultaneous_chasers | 4.33 | 4.33 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 3.33 | 3.33 | **3.33** |
| headers_clear | 1 | 0 | **0.50** |
| headers_pass | 1 | 1.33 | **1.17** |
| headers_shot | 1.33 | 2 | **1.67** |
| jumps_gk | 4.67 | 2.67 | **3.67** |
| jumps_outfield | 6.67 | 7.33 | **7** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 18.64 | 16.06 | 31-46 |
| width_m | 16.32 | 16.13 | 35-48 |
| stretch_m | 9.13 | 8.36 | 7-16 |
| nearest_mate_mean_m | 10.26 | 9.68 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.97 | 3.89 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 legendary vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `aed917bb73bbb42f` | |
| 2 | `321432c57ae70edd` | |
| 3 | `984c1d65440425f2` | |

Match meta (mean over seeds): goals_total = 5.33, open_play_minutes = 10, open_play_pct_of_ticks = 93.23, shots_total = 14.67, ticks_simulated = 38617.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 2 | **1.67** |
| goals | 2.67 | 2.67 | **2.67** |
| offsides | 0.33 | 1.33 | **0.83** |
| passes_completed_pct | 84.41 | 87.23 | **85.82** |
| possession_pct | 47.91 | 52.09 | **50** |
| shots | 6 | 8.67 | **7.33** |
| shots_on_target | 4.33 | 5 | **4.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 6 | 8.67 | **7.33** |
| goals_per_shot | 0.43 | 0.29 | **0.36** |
| mean_distance_m | 9.75 | 10.06 | **9.90** |
| outside_box_pct | 4.76 | 19.02 | **11.89** |
| penalties | 0 | 0 | **0** |
| per_10min | 6 | 8.67 | **7.33** |
| sot_pct | 71.03 | 57.07 | **64.05** |
| xg | 1.36 | 1.79 | **1.57** |
| xg_per_10min | 1.36 | 1.79 | **1.57** |
| xg_per_shot | 0.22 | 0.21 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 210 | 225 | **217.5** |
| clearances_per_10min | 2 | 1 | **1.50** |
| completion.ground_pct | 90.21 | 90.37 | **90.29** |
| completion.lofted_pct | 66.67 | 63.30 | **64.98** |
| completion.switch_pct | 45 | 50.95 | **47.98** |
| completion.through_pct | 77.12 | 83.97 | **80.54** |
| completion_pct | 84.33 | 86.64 | **85.49** |
| forward_share_pct | 48.44 | 49.97 | **49.20** |
| ground_share_pct | 57.22 | 58.42 | **57.82** |
| intercepted_pct | 11.50 | 8.73 | **10.11** |
| lofted_share_pct | 1.94 | 3.53 | **2.73** |
| mean_length_m | 12.23 | 12.03 | **12.13** |
| restart_passes_per_10min | 15.33 | 13 | **14.17** |
| switch_share_pct | 1.11 | 2.67 | **1.89** |
| through_share_pct | 40.84 | 38.06 | **39.45** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 16.33 | 21.33 | **18.83** |
| interceptions_per_10min | 19.67 | 24.33 | **22** |
| tackle_attempts_per_10min | 41.67 | 36.67 | **39.17** |
| tackle_success_pct | 64.89 | 65.52 | **65.21** |
| tackles_won_per_10min | 27 | 24 | **25.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.33 | 0.34 | **0.33** |
| closing_down_median_s | 0.09 | 0.08 | **0.09** |
| closing_down_unpressed_pct | 51.84 | 47.08 | **49.46** |
| pressure_share_pct | 28.33 | 31.83 | **30.08** |
| receptions_per_10min | 253 | 233.7 | **243.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 6.67 | 6.06 | **6.36** |
| goals_within_10s_per_10min | 0.67 | 0.67 | **0.67** |
| high_turnovers_won_per_10min | 9 | 10.33 | **9.67** |
| shot_pct_of_high_turnovers | 10 | 15.76 | **12.88** |
| shots_within_10s_per_10min | 1.33 | 2 | **1.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 0.67 | **0.83** |
| blue_cards | 0.33 | 0.33 | **0.33** |
| fouls | 1.33 | 2 | **1.67** |
| fouls.challenge_per_10min | 1 | 1.67 | **1.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 2 | **1.67** |
| fouls_per_yellow | NaN | 4 | **4** |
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
| carrier_episodes_per_10min | 22.33 | 23.33 | **22.83** |
| controlled_player_episodes_per_10min | 87 | 85.33 | **86.17** |
| episodes_per_10min | 131 | 131 | **131** |
| initiated_per_10min | 64.67 | 66.33 | **65.50** |
| off_ball_episodes_per_10min | 85.33 | 85.33 | **85.33** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 41.67 | 58.33 | **50** |
| catches | 1.33 | 1 | **1.17** |
| claims_non_save | 0.67 | 0.67 | **0.67** |
| dive.count | 6 | 3 | **4.50** |
| dive.down_max_ticks | 41.33 | 39.33 | **40.33** |
| dive.down_mean_ticks | 18.76 | 27.89 | **23.32** |
| dive.duration_max_ticks | 59.67 | 53 | **56.33** |
| dive.duration_mean_ticks | 28.55 | 37.58 | **33.06** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 12.50 | 28.89 | **20.69** |
| dive.live_ball_down.airborne_ticks_per_10min | 60.67 | 35.67 | **48.17** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 65.33 | 38 | **51.67** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0.67 | 0 | **0.33** |
| dive.live_ball_down.scramble_ticks_per_10min | 24 | 1.33 | **12.67** |
| dive.live_ball_down_ticks | 90 | 39.33 | **64.67** |
| dive.live_ball_down_ticks_per_10min | 90 | 39.33 | **64.67** |
| dive.per_10min | 6 | 3 | **4.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 55.81 | 78.07 | **66.94** |
| excursion_mean_s | 0.58 | 0.39 | **0.49** |
| excursions_gt1s_per_10min | 0.33 | 0.67 | **0.50** |
| gathers | 2 | 1.67 | **1.83** |
| goals_conceded | 2.67 | 2.67 | **2.67** |
| goals_conceded_gk_gt3m_off_line | 2.67 | 1.67 | **2.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.17 | 1.72 | **1.95** |
| hands.hold_mean_s | 1.75 | 1.67 | **1.71** |
| hands.holds | 1.67 | 1.33 | **1.50** |
| line_dist_at_conceded_shot_mean_m | 4.28 | 3.44 | **3.86** |
| line_dist_max_m | 5.68 | 6.14 | **5.91** |
| line_dist_mean_m | 3.09 | 3.11 | **3.10** |
| parries | 1.67 | 1.33 | **1.50** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.22 | 0.21 | **0.22** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 2.33 | 2.67 | **2.50** |
| rush_per_10min | 2.33 | 2.67 | **2.50** |
| saves | 3.33 | 2.33 | **2.83** |
| tips_over | 0.33 | 0 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.94 | 9.01 | **8.98** |
| attacking.anchor_dist_m.forward | 13.35 | 12.93 | **13.14** |
| attacking.anchor_dist_m.goalkeeper | 1.15 | 1.11 | **1.13** |
| attacking.anchor_dist_m.midfielder | 14.67 | 16.23 | **15.45** |
| attacking.anchor_dist_shape_m.defender | 6.46 | 5.87 | **6.16** |
| attacking.anchor_dist_shape_m.forward | 10.44 | 10.82 | **10.63** |
| attacking.anchor_dist_shape_m.midfielder | 10.14 | 11.66 | **10.90** |
| attacking.bbox_area_m2 | 292.0 | 312.4 | **302.2** |
| attacking.bbox_depth_m | 17.79 | 18.33 | **18.06** |
| attacking.bbox_width_m | 15.81 | 16.34 | **16.08** |
| attacking.length_m | 17.79 | 18.33 | **18.06** |
| attacking.nearest_mate_mean_m | 9.92 | 10.21 | **10.07** |
| attacking.nearest_mate_p10_m | 3.64 | 3.79 | **3.71** |
| attacking.pct_of_open_play | 48.58 | 51.42 | **50** |
| attacking.stretch_m | 8.80 | 9.12 | **8.96** |
| attacking.width_m | 15.81 | 16.34 | **16.08** |
| defending.anchor_dist_m.defender | 8.14 | 8.31 | **8.22** |
| defending.anchor_dist_m.forward | 15.32 | 14.12 | **14.72** |
| defending.anchor_dist_m.goalkeeper | 1.41 | 1.36 | **1.38** |
| defending.anchor_dist_m.midfielder | 12.92 | 14.19 | **13.56** |
| defending.anchor_dist_shape_m.defender | 8.15 | 7.74 | **7.95** |
| defending.anchor_dist_shape_m.forward | 10.37 | 10.03 | **10.20** |
| defending.anchor_dist_shape_m.midfielder | 8.41 | 9.97 | **9.19** |
| defending.bbox_area_m2 | 235.8 | 261.3 | **248.6** |
| defending.bbox_depth_m | 14.69 | 15.66 | **15.18** |
| defending.bbox_width_m | 15.43 | 16.01 | **15.72** |
| defending.length_m | 14.69 | 15.66 | **15.18** |
| defending.line_x_std_m | 4.41 | 4.93 | **4.67** |
| defending.line_x_variance_m2 | 29.39 | 36.03 | **32.71** |
| defending.nearest_mate_mean_m | 9.02 | 9.52 | **9.27** |
| defending.nearest_mate_p10_m | 3.32 | 3.44 | **3.38** |
| defending.pct_of_open_play | 51.42 | 48.58 | **50** |
| defending.pct_outfield_behind_ball | 64.82 | 66.43 | **65.63** |
| defending.stretch_m | 7.88 | 8.28 | **8.08** |
| defending.swarm2_pct | 2.99 | 3.01 | **3.00** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.43 | 16.01 | **15.72** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 42.67 | 40 | **41.33** |
| counterpress_pct | 50.02 | 47.71 | **48.86** |
| forward_recovery_speed_mps_0_5s | 6.14 | 6.06 | **6.10** |
| forward_sprint_share_0_5s | 53.57 | 51.51 | **52.54** |
| forward_sprint_share_0_5s_7mps | 41.30 | 40.37 | **40.83** |
| forwards_staying_high_mean | 0.82 | 0.82 | **0.82** |
| in_shape_at_turnover_pct | 47.40 | 44.56 | **45.98** |
| mid_recovery_speed_mps_0_5s | 6.23 | 6.20 | **6.21** |
| mid_sprint_share_0_5s | 56.40 | 54.94 | **55.67** |
| mid_sprint_share_0_5s_7mps | 45.43 | 44.59 | **45.01** |
| outfield_stamina_end_permille | 961.2 | 962.5 | **961.8** |
| pct_outfield_behind_ball_at_3s | 56.21 | 60.26 | **58.23** |
| pct_outfield_behind_ball_at_6s | 61.56 | 65.70 | **63.63** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 18.03 | 19.36 | **18.70** |
| time_to_shape_s | 0.83 | 0.68 | **0.76** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 26.41 | 29.44 | **27.93** |
| time_to_shape_static_s | 0.75 | 0.68 | **0.72** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.45 | 22.40 | **21.42** |
| cluster_pct | 5.82 | 4.95 | **5.38** |
| depth_m | 18.30 | 18.59 | **18.45** |
| forward_options_mean | 0.26 | 0.22 | **0.24** |
| nearest_option_dist_m | 12.24 | 12.59 | **12.41** |
| open_options_mean | 1.19 | 1.22 | **1.21** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 63.87 | 64.81 | **64.34** |
| passes_completed_tracked | 174.7 | 193 | **183.8** |
| release_pass_completed_pct | 49.20 | 60.30 | **54.75** |
| releases_per_10min | 40.67 | 40 | **40.33** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 4 | 5.67 | **4.83** |
| ticks_with_le1_option_pct | 59.75 | 59.23 | **59.49** |
| width_m | 15.49 | 16.02 | **15.75** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.62 | 13.48 | **13.55** |
| accel_gt10_pct | 51.79 | 50.58 | **51.18** |
| accel_mean_mps2 | 13.52 | 13.36 | **13.44** |
| class_time_pct.0 | 12.49 | 13.23 | **12.86** |
| class_time_pct.1 | 10.46 | 9.23 | **9.85** |
| class_time_pct.2 | 60.27 | 59.44 | **59.86** |
| class_time_pct.3 | 16.77 | 18.09 | **17.43** |
| dspeed_max_mps_per_tick | 6.25 | 6.20 | **6.22** |
| heading_change_p95_deg_per_tick_gt3mps | 4.71 | 4.74 | **4.73** |
| heading_change_pct.0_10 | 97.85 | 97.86 | **97.86** |
| heading_change_pct.10_45 | 2.14 | 2.13 | **2.13** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 16.35 | 16.82 | **16.59** |
| lateral_accel_mean_mps2 | 9.04 | 9.09 | **9.06** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 114.8 | 118.4 | **116.6** |
| side_flips_by_class.0_share_pct | 38.35 | 41.50 | **39.93** |
| side_flips_by_class.1_per_player_min | 36.99 | 37.49 | **37.24** |
| side_flips_by_class.1_share_pct | 10.34 | 9.14 | **9.74** |
| side_flips_by_class.2_per_player_min | 25.51 | 24.65 | **25.08** |
| side_flips_by_class.2_share_pct | 41.18 | 38.91 | **40.04** |
| side_flips_by_class.3_per_player_min | 22.52 | 21.60 | **22.06** |
| side_flips_by_class.3_share_pct | 10.13 | 10.44 | **10.29** |
| side_flips_cause.desired_per_player_min | 16.10 | 17.13 | **16.62** |
| side_flips_cause.filter_per_player_min | 17.11 | 16.34 | **16.72** |
| side_flips_cause.limiter_per_player_min | 1.53 | 1.80 | **1.67** |
| side_flips_cause.sampler_per_player_min | 2.60 | 2.44 | **2.52** |
| side_flips_per_player_min | 37.35 | 37.70 | **37.52** |
| side_flips_schmitt_per_player_min | 48.91 | 48.41 | **48.66** |
| side_flips_speed_ge3_per_player_min | 47.19 | 47.91 | **47.55** |
| side_flips_speed_lt3_per_player_min | 15.95 | 16.04 | **16.00** |
| speed_oscillation_pct | 5.31 | 5.21 | **5.26** |
| turn_rate_mean_deg_per_s | 116.4 | 115.8 | **116.1** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.08 | 0.08 | **0.08** |
| any.depth_mean_m | 0.06 | 0.06 | **0.06** |
| any.events_per_min | 0.17 | 0.17 | **0.17** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.13 | 0.13 | **0.13** |
| any.ticks_per_min | 0.27 | 0.27 | **0.27** |
| correction_vel_corrected_p50_mps | 0.36 | 0.35 | **0.35** |
| correction_vel_corrected_p99_mps | 12.33 | 12.35 | **12.34** |
| correction_vel_corrected_pct | 0.12 | 0.12 | **0.12** |
| correction_vel_max_mps | 13.59 | 13.33 | **13.46** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.07 | 0.07 | **0.07** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.03 | 0.03 | **0.03** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.13 | 0.13 | **0.13** |
| teammate.depth_max_m | 0.08 | 0.07 | **0.07** |
| teammate.depth_mean_m | 0.08 | 0.06 | **0.07** |
| teammate.events_per_min | 0.07 | 0.07 | **0.07** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.03 | 0.10 | **0.07** |
| teammate.ticks_per_min | 0.17 | 0.10 | **0.13** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 4 | 4 | **4** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.55 | 7.55 | **7.55** |
| depth.mean_cm | 9.34 | 9.34 | **9.34** |
| depth.onset_closing_speed_mean_mps | 3.29 | 3.29 | **3.29** |
| depth.onset_closing_speed_shallow_mean_mps | 3.29 | 3.29 | **3.29** |
| depth.restart_onset_episodes_per_10min | 1 | 1 | **1** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1 | 1 | **1** |
| depth.ticks_gt5cm_per_10min | 1.33 | 1.33 | **1.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 33.05 | 32.20 | **32.62** |
| dual_chaser_pct_of_loose | 20.73 | 20.11 | **20.42** |
| dual_chaser_ticks_per_min | 421.4 | 408.3 | **414.8** |
| engagers3_pct_of_carrier_ticks | 0.07 | 0.10 | **0.09** |
| engagers3_ticks_per_min | 0.60 | 0.77 | **0.68** |
| mark_steal_per_defender_min | 0.19 | 0.24 | **0.21** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4.67 | 3.33 | **4** |
| headers_clear | 1.33 | 0 | **0.67** |
| headers_pass | 2.33 | 2 | **2.17** |
| headers_shot | 1 | 1.33 | **1.17** |
| jumps_gk | 4 | 1.67 | **2.83** |
| jumps_outfield | 8.33 | 7.67 | **8** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 18.06 | 15.18 | 31-46 |
| width_m | 16.08 | 15.72 | 35-48 |
| stretch_m | 8.96 | 8.08 | 7-16 |
| nearest_mate_mean_m | 10.07 | 9.27 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.71 | 3.38 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 11v11 amateur vs amateur (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `e20e3fae6f7f9ee5` | |
| 2 | `e95622306ecdd0fc` | |
| 3 | `b223bf76654c0b05` | |

Match meta (mean over seeds): goals_total = 1.33, open_play_minutes = 10.01, open_play_pct_of_ticks = 97.31, shots_total = 15.33, ticks_simulated = 37043.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0.67 | **0.33** |
| goals | 1 | 0.33 | **0.67** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 85.99 | 82.17 | **84.08** |
| possession_pct | 53.62 | 46.38 | **50** |
| shots | 8.33 | 7 | **7.67** |
| shots_on_target | 3 | 2 | **2.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 8.33 | 7 | **7.67** |
| goals_per_shot | 0.15 | 0.03 | **0.09** |
| mean_distance_m | 13.59 | 13.56 | **13.58** |
| outside_box_pct | 9.09 | 8.33 | **8.71** |
| penalties | 0 | 0 | **0** |
| per_10min | 8.33 | 6.99 | **7.66** |
| sot_pct | 44.09 | 28.79 | **36.44** |
| xg | 1.21 | 1.08 | **1.14** |
| xg_per_10min | 1.21 | 1.08 | **1.14** |
| xg_per_shot | 0.15 | 0.14 | **0.15** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 136.8 | 123.2 | **130.0** |
| clearances_per_10min | 3.99 | 4.66 | **4.33** |
| completion.ground_pct | 87.51 | 87.59 | **87.55** |
| completion.lofted_pct | 45.47 | 42.72 | **44.10** |
| completion.switch_pct | 16.67 | NaN | **16.67** |
| completion.through_pct | 83.63 | 81.98 | **82.81** |
| completion_pct | 80.55 | 78.79 | **79.67** |
| forward_share_pct | 65.77 | 72.49 | **69.13** |
| ground_share_pct | 66.18 | 60.28 | **63.23** |
| intercepted_pct | 15.58 | 17.61 | **16.59** |
| lofted_share_pct | 15.06 | 16.08 | **15.57** |
| mean_length_m | 15.56 | 15.45 | **15.51** |
| restart_passes_per_10min | 6.66 | 7.32 | **6.99** |
| switch_share_pct | 0.97 | 0 | **0.48** |
| through_share_pct | 18.76 | 23.64 | **21.20** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 17.65 | 13.65 | **15.65** |
| interceptions_per_10min | 21.31 | 21.30 | **21.31** |
| tackle_attempts_per_10min | 4.33 | 4.66 | **4.50** |
| tackle_success_pct | 76.67 | 58.33 | **67.50** |
| tackles_won_per_10min | 3.33 | 3.33 | **3.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.45 | 0.39 | **0.42** |
| closing_down_median_s | 0.03 | 0.12 | **0.08** |
| closing_down_unpressed_pct | 54.27 | 53.32 | **53.80** |
| pressure_share_pct | 34.19 | 32.42 | **33.30** |
| receptions_per_10min | 132.8 | 146.2 | **139.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 4.17 | 0 | **2.08** |
| goals_within_10s_per_10min | 0.33 | 0 | **0.17** |
| high_turnovers_won_per_10min | 8.66 | 4.66 | **6.66** |
| shot_pct_of_high_turnovers | 25.32 | 19.17 | **22.24** |
| shots_within_10s_per_10min | 2.67 | 1.33 | **2.00** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0 | **0.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0 | 0.67 | **0.33** |
| fouls.challenge_per_10min | 0 | 0 | **0** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0.67 | **0.33** |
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
| carrier_episodes_per_10min | 8.00 | 8.99 | **8.49** |
| controlled_player_episodes_per_10min | 78.92 | 78.92 | **78.92** |
| episodes_per_10min | 106.5 | 106.5 | **106.5** |
| initiated_per_10min | 54.27 | 52.27 | **53.27** |
| off_ball_episodes_per_10min | 89.55 | 89.55 | **89.55** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 45 | 66.67 | **55.83** |
| catches | 1 | 1 | **1** |
| claims_non_save | 0 | 1.33 | **0.67** |
| dive.count | 2 | 3.67 | **2.83** |
| dive.down_max_ticks | 27.33 | 37.67 | **32.50** |
| dive.down_mean_ticks | 26.88 | 24.89 | **25.88** |
| dive.duration_max_ticks | 38.33 | 51 | **44.67** |
| dive.duration_mean_ticks | 41.50 | 34.78 | **38.14** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 0 | 5.56 | **2.78** |
| dive.live_ball_down.airborne_ticks_per_10min | 25.61 | 53.97 | **39.79** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 26.28 | 55.30 | **40.79** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 3.99 | 17.66 | **10.83** |
| dive.live_ball_down_ticks | 30.33 | 73 | **51.67** |
| dive.live_ball_down_ticks_per_10min | 30.27 | 72.96 | **51.62** |
| dive.per_10min | 2.00 | 3.66 | **2.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 77.62 | 64.44 | **71.03** |
| excursion_mean_s | 0.60 | 0.82 | **0.71** |
| excursions_gt1s_per_10min | 0.66 | 0.67 | **0.67** |
| gathers | 1 | 2.33 | **1.67** |
| goals_conceded | 0.33 | 1 | **0.67** |
| goals_conceded_gk_gt3m_off_line | 0 | 0.33 | **0.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.24 | 1.60 | **1.42** |
| hands.hold_mean_s | 1.85 | 1.34 | **1.60** |
| hands.holds | 1 | 1.67 | **1.33** |
| line_dist_at_conceded_shot_mean_m | 0.17 | 1.84 | **1.00** |
| line_dist_max_m | 6.73 | 8.13 | **7.43** |
| line_dist_mean_m | 4.50 | 4.50 | **4.50** |
| parries | 1 | 0.67 | **0.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.39 | 0.69 | **0.54** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 3 | 5.33 | **4.17** |
| rush_per_10min | 2.99 | 5.33 | **4.16** |
| saves | 2.33 | 1.67 | **2** |
| tips_over | 0.33 | 0 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.37 | 18.84 | **18.61** |
| attacking.anchor_dist_m.forward | 21.88 | 23.41 | **22.64** |
| attacking.anchor_dist_m.goalkeeper | 2.21 | 2.24 | **2.23** |
| attacking.anchor_dist_m.midfielder | 16.99 | 17.49 | **17.24** |
| attacking.anchor_dist_shape_m.defender | 13.41 | 14.44 | **13.92** |
| attacking.anchor_dist_shape_m.forward | 15.67 | 17.28 | **16.47** |
| attacking.anchor_dist_shape_m.midfielder | 9.78 | 10.41 | **10.10** |
| attacking.bbox_area_m2 | 1962.7 | 1912.9 | **1937.8** |
| attacking.bbox_depth_m | 42.65 | 41.02 | **41.84** |
| attacking.bbox_width_m | 44.78 | 45.01 | **44.89** |
| attacking.length_m | 42.65 | 41.02 | **41.84** |
| attacking.nearest_mate_mean_m | 12.28 | 11.99 | **12.14** |
| attacking.nearest_mate_p10_m | 6.08 | 5.59 | **5.84** |
| attacking.pct_of_open_play | 53.19 | 46.81 | **50** |
| attacking.stretch_m | 19.77 | 19.26 | **19.51** |
| attacking.width_m | 44.78 | 45.01 | **44.89** |
| defending.anchor_dist_m.defender | 16.71 | 17.95 | **17.33** |
| defending.anchor_dist_m.forward | 25.17 | 26.88 | **26.03** |
| defending.anchor_dist_m.goalkeeper | 2.54 | 2.53 | **2.54** |
| defending.anchor_dist_m.midfielder | 17.16 | 17.88 | **17.52** |
| defending.anchor_dist_shape_m.defender | 14.60 | 15.57 | **15.08** |
| defending.anchor_dist_shape_m.forward | 17.28 | 18.88 | **18.08** |
| defending.anchor_dist_shape_m.midfielder | 9.22 | 9.81 | **9.51** |
| defending.bbox_area_m2 | 1476.2 | 1398.5 | **1437.3** |
| defending.bbox_depth_m | 37.80 | 35.44 | **36.62** |
| defending.bbox_width_m | 37.36 | 37.38 | **37.37** |
| defending.length_m | 37.80 | 35.44 | **36.62** |
| defending.line_x_std_m | 5.18 | 4.63 | **4.90** |
| defending.line_x_variance_m2 | 51.97 | 43.77 | **47.87** |
| defending.nearest_mate_mean_m | 10.81 | 10.46 | **10.64** |
| defending.nearest_mate_p10_m | 6.03 | 5.48 | **5.76** |
| defending.pct_of_open_play | 46.81 | 53.19 | **50** |
| defending.pct_outfield_behind_ball | 74.09 | 73.50 | **73.79** |
| defending.stretch_m | 16.90 | 16.06 | **16.48** |
| defending.swarm2_pct | 0.12 | 0.59 | **0.36** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.36 | 37.38 | **37.37** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 18.64 | 16.98 | **17.81** |
| counterpress_pct | 42.30 | 43.58 | **42.94** |
| forward_recovery_speed_mps_0_5s | 7.09 | 6.95 | **7.02** |
| forward_sprint_share_0_5s | 68.37 | 66.56 | **67.46** |
| forward_sprint_share_0_5s_7mps | 59.24 | 58.08 | **58.66** |
| forwards_staying_high_mean | 1.18 | 1.46 | **1.32** |
| in_shape_at_turnover_pct | 56.25 | 38.58 | **47.42** |
| mid_recovery_speed_mps_0_5s | 6.25 | 5.95 | **6.10** |
| mid_sprint_share_0_5s | 58.01 | 51.21 | **54.61** |
| mid_sprint_share_0_5s_7mps | 46.85 | 39.14 | **43.00** |
| outfield_stamina_end_permille | 929.1 | 933.3 | **931.2** |
| pct_outfield_behind_ball_at_3s | 78.01 | 70.09 | **74.05** |
| pct_outfield_behind_ball_at_6s | 85.08 | 75.97 | **80.53** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 7.60 | 5.96 | **6.78** |
| time_to_shape_s | 0.99 | 1.59 | **1.29** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 12.12 | 25.45 | **18.79** |
| time_to_shape_static_s | 0.83 | 1.31 | **1.07** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.86 | 17.07 | **18.46** |
| cluster_pct | 3.45 | 3.84 | **3.64** |
| depth_m | 42.78 | 41.28 | **42.03** |
| forward_options_mean | 0.63 | 0.71 | **0.67** |
| nearest_option_dist_m | 13.12 | 12.93 | **13.02** |
| open_options_mean | 2.99 | 3.08 | **3.04** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 70.69 | 68.80 | **69.75** |
| passes_completed_tracked | 110.3 | 98 | **104.2** |
| release_pass_completed_pct | 33.33 | 25 | **29.17** |
| releases_per_10min | 2.33 | 1.33 | **1.83** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1.00 | 0.66 | **0.83** |
| ticks_with_le1_option_pct | 28.24 | 30.30 | **29.27** |
| width_m | 45.32 | 45.79 | **45.55** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.62 | 9.69 | **9.65** |
| accel_gt10_pct | 33.11 | 33.54 | **33.32** |
| accel_mean_mps2 | 9.61 | 9.68 | **9.65** |
| class_time_pct.0 | 5.90 | 5.48 | **5.69** |
| class_time_pct.1 | 2.97 | 3.44 | **3.21** |
| class_time_pct.2 | 67.08 | 68.74 | **67.91** |
| class_time_pct.3 | 24.05 | 22.34 | **23.19** |
| dspeed_max_mps_per_tick | 6.45 | 6.75 | **6.60** |
| heading_change_p95_deg_per_tick_gt3mps | 3.77 | 3.75 | **3.76** |
| heading_change_pct.0_10 | 98.65 | 98.65 | **98.65** |
| heading_change_pct.10_45 | 1.35 | 1.35 | **1.35** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 4.88 | 5.06 | **4.97** |
| lateral_accel_mean_mps2 | 5.77 | 5.80 | **5.79** |
| reversals_per_player_min | 0.00 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 82.46 | 85.56 | **84.01** |
| side_flips_by_class.0_share_pct | 37.75 | 35.16 | **36.46** |
| side_flips_by_class.1_per_player_min | 23.84 | 23.97 | **23.91** |
| side_flips_by_class.1_share_pct | 5.47 | 6.22 | **5.84** |
| side_flips_by_class.2_per_player_min | 8.61 | 9.03 | **8.82** |
| side_flips_by_class.2_share_pct | 44.84 | 46.59 | **45.71** |
| side_flips_by_class.3_per_player_min | 6.37 | 7.14 | **6.75** |
| side_flips_by_class.3_share_pct | 11.94 | 12.03 | **11.99** |
| side_flips_cause.desired_per_player_min | 4.71 | 4.82 | **4.77** |
| side_flips_cause.filter_per_player_min | 6.95 | 7.18 | **7.06** |
| side_flips_cause.limiter_per_player_min | 0.66 | 0.65 | **0.66** |
| side_flips_cause.sampler_per_player_min | 0.56 | 0.67 | **0.61** |
| side_flips_per_player_min | 12.88 | 13.32 | **13.10** |
| side_flips_schmitt_per_player_min | 30.68 | 31.46 | **31.07** |
| side_flips_speed_ge3_per_player_min | 15.64 | 15.84 | **15.74** |
| side_flips_speed_lt3_per_player_min | 6.41 | 7.32 | **6.87** |
| speed_oscillation_pct | 3.44 | 3.53 | **3.48** |
| turn_rate_mean_deg_per_s | 80.28 | 80.92 | **80.60** |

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
| correction_vel_corrected_p50_mps | 0.33 | 0.38 | **0.35** |
| correction_vel_corrected_p99_mps | 9.13 | 10.35 | **9.74** |
| correction_vel_corrected_pct | 0.04 | 0.05 | **0.05** |
| correction_vel_max_mps | 10.15 | 12.62 | **11.39** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.02 | 0.03 | **0.03** |
| opponent.depth_max_m | 0 | 0 | **0** |
| opponent.depth_mean_m | 0 | 0 | **0** |
| opponent.events_per_min | 0 | 0 | **0** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0 | 0 | **0** |
| teammate.depth_max_m | 0 | 0.07 | **0.04** |
| teammate.depth_mean_m | 0 | 0.05 | **0.02** |
| teammate.events_per_min | 0 | 0.07 | **0.03** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.07 | **0.03** |
| teammate.ticks_per_min | 0 | 0.07 | **0.03** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.33 | 7.33 | **7.33** |
| depth.mean_cm | 14.33 | 14.33 | **14.33** |
| depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 32.42 | 33.12 | **32.77** |
| dual_chaser_pct_of_loose | 14.78 | 16.46 | **15.62** |
| dual_chaser_ticks_per_min | 331.0 | 369.5 | **350.3** |
| engagers3_pct_of_carrier_ticks | 0 | 0.10 | **0.05** |
| engagers3_ticks_per_min | 0 | 0.73 | **0.37** |
| mark_steal_per_defender_min | 0.07 | 0.08 | **0.08** |
| max_simultaneous_chasers | 3.67 | 4.33 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 16.67 | 13 | **14.83** |
| headers_clear | 0.67 | 1 | **0.83** |
| headers_pass | 13.33 | 10.67 | **12** |
| headers_shot | 2.67 | 1.33 | **2** |
| jumps_gk | 2.67 | 3.33 | **3** |
| jumps_outfield | 28.67 | 33 | **30.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.84 | 36.62 | 31-46 |
| width_m | 44.89 | 37.37 | 35-48 |
| stretch_m | 19.51 (outside) | 16.48 (outside) | 7-16 |
| nearest_mate_mean_m | 12.14 | 10.64 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.84 | 5.76 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 semi_pro vs semi_pro (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty semi_pro --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `a81c2ef912503627` | |
| 2 | `1307f68c54e2f101` | |
| 3 | `76d569e626940504` | |

Match meta (mean over seeds): goals_total = 3, open_play_minutes = 10, open_play_pct_of_ticks = 96.25, shots_total = 14.33, ticks_simulated = 37418

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 1.33 | **1.33** |
| goals | 2 | 1 | **1.50** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 78.90 | 77.35 | **78.12** |
| possession_pct | 50.75 | 49.25 | **50** |
| shots | 8.67 | 5.67 | **7.17** |
| shots_on_target | 2 | 3 | **2.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 8.67 | 5.67 | **7.17** |
| goals_per_shot | 0.23 | 0.14 | **0.19** |
| mean_distance_m | 12.01 | 11.72 | **11.87** |
| outside_box_pct | 3.03 | 0 | **1.52** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 8.67 | 5.67 | **7.17** |
| sot_pct | 23.48 | 52.38 | **37.93** |
| xg | 1.60 | 1.56 | **1.58** |
| xg_per_10min | 1.60 | 1.56 | **1.58** |
| xg_per_shot | 0.19 | 0.26 | **0.23** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 145 | 138 | **141.5** |
| clearances_per_10min | 4 | 4 | **4** |
| completion.ground_pct | 87.19 | 90.75 | **88.97** |
| completion.lofted_pct | 43.44 | 39.12 | **41.28** |
| completion.switch_pct | 50 | 50 | **50** |
| completion.through_pct | 82.82 | 88.30 | **85.56** |
| completion_pct | 76.40 | 74.49 | **75.44** |
| forward_share_pct | 70.28 | 64.58 | **67.43** |
| ground_share_pct | 40.18 | 36.99 | **38.59** |
| intercepted_pct | 20.21 | 21.11 | **20.66** |
| lofted_share_pct | 20.76 | 29.94 | **25.35** |
| mean_length_m | 15.72 | 16.36 | **16.04** |
| restart_passes_per_10min | 7 | 6 | **6.50** |
| switch_share_pct | 0.50 | 0.48 | **0.49** |
| through_share_pct | 39.06 | 33.06 | **36.06** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 25.67 | 26.67 | **26.17** |
| interceptions_per_10min | 29 | 29 | **29** |
| tackle_attempts_per_10min | 12.33 | 18.33 | **15.33** |
| tackle_success_pct | 65.29 | 49.59 | **57.44** |
| tackles_won_per_10min | 8 | 9 | **8.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.41 | 0.42 | **0.42** |
| closing_down_median_s | 0.04 | 0.03 | **0.03** |
| closing_down_unpressed_pct | 47.59 | 52.33 | **49.96** |
| pressure_share_pct | 32.49 | 33.46 | **32.97** |
| receptions_per_10min | 150.3 | 159 | **154.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 18.06 | 5.56 | **11.81** |
| goals_within_10s_per_10min | 1 | 0.67 | **0.83** |
| high_turnovers_won_per_10min | 6 | 14 | **10** |
| shot_pct_of_high_turnovers | 44.44 | 19.74 | **32.09** |
| shots_within_10s_per_10min | 3.33 | 2.67 | **3** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 1 | **1** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 1.33 | **1.33** |
| fouls.challenge_per_10min | 1 | 0.67 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.33 | **0.17** |
| fouls.impeding_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 1.33 | **1.33** |
| fouls_per_yellow | 2 | 1.50 | **1.75** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0.33 | **0.17** |
| penalties_conceded | 0.33 | 0 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.33 | 0.67 | **0.50** |
| yellow_cards_per_10min | 0.33 | 0.67 | **0.50** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 14.33 | 10 | **12.17** |
| controlled_player_episodes_per_10min | 97.67 | 100 | **98.83** |
| episodes_per_10min | 132.7 | 132.7 | **132.7** |
| initiated_per_10min | 58.33 | 74.33 | **66.33** |
| off_ball_episodes_per_10min | 108.3 | 108.3 | **108.3** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 30.56 | 61.11 | **45.83** |
| catches | 1 | 1 | **1** |
| claims_non_save | 0.33 | 0 | **0.17** |
| dive.count | 3 | 2 | **2.50** |
| dive.down_max_ticks | 43.67 | 29 | **36.33** |
| dive.down_mean_ticks | 32.44 | 26.75 | **29.60** |
| dive.duration_max_ticks | 63.33 | 43.33 | **53.33** |
| dive.duration_mean_ticks | 46.47 | 43.33 | **44.90** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 11.11 | 16.67 | **13.89** |
| dive.live_ball_down.airborne_ticks_per_10min | 32.33 | 30 | **31.17** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 38.33 | 35.67 | **37** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 3 | 2.67 | **2.83** |
| dive.live_ball_down_ticks | 41.33 | 38.33 | **39.83** |
| dive.live_ball_down_ticks_per_10min | 41.33 | 38.33 | **39.83** |
| dive.per_10min | 3 | 2 | **2.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 93.44 | 71.08 | **82.26** |
| excursion_mean_s | 0.85 | 0.86 | **0.86** |
| excursions_gt1s_per_10min | 1.33 | 1.33 | **1.33** |
| gathers | 1.33 | 1 | **1.17** |
| goals_conceded | 1 | 2 | **1.50** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 1.33 | **0.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.42 | 1.14 | **1.28** |
| hands.hold_mean_s | 1.86 | 1.14 | **1.50** |
| hands.holds | 1 | 1 | **1** |
| line_dist_at_conceded_shot_mean_m | 0.61 | 3.71 | **2.16** |
| line_dist_max_m | 7.34 | 7.09 | **7.21** |
| line_dist_mean_m | 4.50 | 4.55 | **4.53** |
| parries | 1.33 | 0.67 | **1** |
| parry_central_rest_pct | 33.33 | 0 | **16.67** |
| pct_outside_6yd | 0.58 | 0.86 | **0.72** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 3.67 | 6 | **4.83** |
| rush_per_10min | 3.67 | 6 | **4.83** |
| saves | 2.67 | 2 | **2.33** |
| tips_over | 0.33 | 0.33 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.49 | 20.29 | **19.39** |
| attacking.anchor_dist_m.forward | 23.82 | 23.94 | **23.88** |
| attacking.anchor_dist_m.goalkeeper | 2.25 | 2.25 | **2.25** |
| attacking.anchor_dist_m.midfielder | 17.20 | 17.06 | **17.13** |
| attacking.anchor_dist_shape_m.defender | 14.80 | 14.45 | **14.62** |
| attacking.anchor_dist_shape_m.forward | 16.41 | 18.40 | **17.40** |
| attacking.anchor_dist_shape_m.midfielder | 9.72 | 9.74 | **9.73** |
| attacking.bbox_area_m2 | 1829.6 | 1851.7 | **1840.6** |
| attacking.bbox_depth_m | 40.60 | 39.85 | **40.23** |
| attacking.bbox_width_m | 43.70 | 45.00 | **44.35** |
| attacking.length_m | 40.60 | 39.85 | **40.23** |
| attacking.nearest_mate_mean_m | 11.85 | 11.96 | **11.91** |
| attacking.nearest_mate_p10_m | 5.97 | 5.95 | **5.96** |
| attacking.pct_of_open_play | 50.49 | 49.51 | **50** |
| attacking.stretch_m | 18.92 | 18.85 | **18.88** |
| attacking.width_m | 43.70 | 45.00 | **44.35** |
| defending.anchor_dist_m.defender | 16.72 | 18.71 | **17.72** |
| defending.anchor_dist_m.forward | 27.40 | 26.52 | **26.96** |
| defending.anchor_dist_m.goalkeeper | 2.49 | 2.50 | **2.49** |
| defending.anchor_dist_m.midfielder | 17.57 | 17.89 | **17.73** |
| defending.anchor_dist_shape_m.defender | 15.37 | 15.50 | **15.44** |
| defending.anchor_dist_shape_m.forward | 17.73 | 19.14 | **18.43** |
| defending.anchor_dist_shape_m.midfielder | 8.98 | 9.91 | **9.44** |
| defending.bbox_area_m2 | 1414.3 | 1449.8 | **1432.1** |
| defending.bbox_depth_m | 36.12 | 36.27 | **36.20** |
| defending.bbox_width_m | 37.52 | 38.03 | **37.78** |
| defending.length_m | 36.12 | 36.27 | **36.20** |
| defending.line_x_std_m | 5.08 | 5.40 | **5.24** |
| defending.line_x_variance_m2 | 49.20 | 52.87 | **51.03** |
| defending.nearest_mate_mean_m | 10.54 | 10.62 | **10.58** |
| defending.nearest_mate_p10_m | 5.80 | 5.71 | **5.75** |
| defending.pct_of_open_play | 49.51 | 50.49 | **50** |
| defending.pct_outfield_behind_ball | 70.98 | 69.03 | **70.01** |
| defending.stretch_m | 16.46 | 16.47 | **16.46** |
| defending.swarm2_pct | 0.30 | 0.32 | **0.31** |
| defending.swarm3_pct | 0 | 0.06 | **0.03** |
| defending.width_m | 37.52 | 38.03 | **37.78** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 27 | 19.67 | **23.33** |
| counterpress_pct | 57.39 | 50.90 | **54.15** |
| forward_recovery_speed_mps_0_5s | 6.73 | 6.82 | **6.78** |
| forward_sprint_share_0_5s | 62.59 | 65.36 | **63.97** |
| forward_sprint_share_0_5s_7mps | 53.09 | 56.11 | **54.60** |
| forwards_staying_high_mean | 1.53 | 1.68 | **1.61** |
| in_shape_at_turnover_pct | 62.72 | 54.61 | **58.67** |
| mid_recovery_speed_mps_0_5s | 6.05 | 6.11 | **6.08** |
| mid_sprint_share_0_5s | 53.60 | 53.57 | **53.59** |
| mid_sprint_share_0_5s_7mps | 41.18 | 42.22 | **41.70** |
| outfield_stamina_end_permille | 907.4 | 901.8 | **904.6** |
| pct_outfield_behind_ball_at_3s | 71.55 | 66.54 | **69.04** |
| pct_outfield_behind_ball_at_6s | 76.19 | 70.58 | **73.39** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 10.27 | 6.77 | **8.52** |
| time_to_shape_s | 0.89 | 1.22 | **1.05** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 22.92 | 29.05 | **25.98** |
| time_to_shape_static_s | 0.79 | 0.65 | **0.72** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.50 | 19.12 | **19.31** |
| cluster_pct | 3.68 | 3.26 | **3.47** |
| depth_m | 40.70 | 38.75 | **39.72** |
| forward_options_mean | 0.49 | 0.60 | **0.55** |
| nearest_option_dist_m | 12.89 | 13.33 | **13.11** |
| open_options_mean | 3.05 | 3.16 | **3.11** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 66.05 | 64.90 | **65.47** |
| passes_completed_tracked | 112 | 103 | **107.5** |
| release_pass_completed_pct | 11.11 | 0 | **5.56** |
| releases_per_10min | 4 | 3.33 | **3.67** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.67 | 1.33 | **1** |
| ticks_with_le1_option_pct | 32.42 | 30.41 | **31.41** |
| width_m | 43.98 | 45.13 | **44.55** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.82 | 9.79 | **9.80** |
| accel_gt10_pct | 34.31 | 34.11 | **34.21** |
| accel_mean_mps2 | 9.79 | 9.77 | **9.78** |
| class_time_pct.0 | 6.13 | 5.97 | **6.05** |
| class_time_pct.1 | 2.96 | 3.05 | **3.00** |
| class_time_pct.2 | 69.86 | 71.03 | **70.45** |
| class_time_pct.3 | 21.04 | 19.95 | **20.50** |
| dspeed_max_mps_per_tick | 6.39 | 6.66 | **6.53** |
| heading_change_p95_deg_per_tick_gt3mps | 3.79 | 3.70 | **3.74** |
| heading_change_pct.0_10 | 98.69 | 98.66 | **98.68** |
| heading_change_pct.10_45 | 1.30 | 1.33 | **1.32** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 5.55 | 5.74 | **5.64** |
| lateral_accel_mean_mps2 | 5.95 | 5.87 | **5.91** |
| reversals_per_player_min | 0 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 91.15 | 92.09 | **91.62** |
| side_flips_by_class.0_share_pct | 38.81 | 38.36 | **38.59** |
| side_flips_by_class.1_per_player_min | 27.59 | 26.52 | **27.05** |
| side_flips_by_class.1_share_pct | 5.70 | 5.62 | **5.66** |
| side_flips_by_class.2_per_player_min | 9.29 | 9.25 | **9.27** |
| side_flips_by_class.2_share_pct | 45.07 | 45.85 | **45.46** |
| side_flips_by_class.3_per_player_min | 7.15 | 7.34 | **7.24** |
| side_flips_by_class.3_share_pct | 10.41 | 10.17 | **10.29** |
| side_flips_cause.desired_per_player_min | 5.70 | 5.30 | **5.50** |
| side_flips_cause.filter_per_player_min | 7.28 | 7.53 | **7.40** |
| side_flips_cause.limiter_per_player_min | 0.73 | 0.80 | **0.77** |
| side_flips_cause.sampler_per_player_min | 0.70 | 0.72 | **0.71** |
| side_flips_per_player_min | 14.41 | 14.34 | **14.37** |
| side_flips_schmitt_per_player_min | 33.57 | 32.91 | **33.24** |
| side_flips_speed_ge3_per_player_min | 16.60 | 16.23 | **16.42** |
| side_flips_speed_lt3_per_player_min | 8.07 | 8.79 | **8.43** |
| speed_oscillation_pct | 3.44 | 3.55 | **3.50** |
| turn_rate_mean_deg_per_s | 79.77 | 78.11 | **78.94** |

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
| correction_vel_corrected_p50_mps | 0.33 | 0.32 | **0.32** |
| correction_vel_corrected_p99_mps | 11.83 | 11.39 | **11.61** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 12.66 | 12.35 | **12.50** |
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
| cruise_over72_pct | 36.35 | 38.07 | **37.21** |
| dual_chaser_pct_of_loose | 15.92 | 16.06 | **15.99** |
| dual_chaser_ticks_per_min | 347.9 | 351.5 | **349.7** |
| engagers3_pct_of_carrier_ticks | 0.07 | 0.24 | **0.15** |
| engagers3_ticks_per_min | 0.47 | 1.60 | **1.03** |
| mark_steal_per_defender_min | 0.14 | 0.17 | **0.16** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 19.67 | 20.67 | **20.17** |
| headers_clear | 1 | 2 | **1.50** |
| headers_pass | 16.67 | 17 | **16.83** |
| headers_shot | 2 | 1.67 | **1.83** |
| jumps_gk | 2.67 | 1.67 | **2.17** |
| jumps_outfield | 47 | 50 | **48.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.23 | 36.20 | 31-46 |
| width_m | 44.35 | 37.78 | 35-48 |
| stretch_m | 18.88 (outside) | 16.46 (outside) | 7-16 |
| nearest_mate_mean_m | 11.91 | 10.58 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.96 | 5.75 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `62f30eafcd01c0f9` | |
| 2 | `06aa4d124bbd60ce` | |
| 3 | `88be5dea3850e573` | |

Match meta (mean over seeds): goals_total = 2.33, open_play_minutes = 10.01, open_play_pct_of_ticks = 96.46, shots_total = 17.33, ticks_simulated = 37355

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 2 | **1.50** |
| goals | 1 | 1.33 | **1.17** |
| offsides | 0.33 | 0.67 | **0.50** |
| passes_completed_pct | 79.28 | 77.01 | **78.14** |
| possession_pct | 53.49 | 46.51 | **50** |
| shots | 10.67 | 6.67 | **8.67** |
| shots_on_target | 3.67 | 2.67 | **3.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 10.67 | 6.67 | **8.67** |
| goals_per_shot | 0.09 | 0.21 | **0.15** |
| mean_distance_m | 12.87 | 13.78 | **13.33** |
| outside_box_pct | 2.78 | 20.50 | **11.64** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 10.66 | 6.66 | **8.66** |
| sot_pct | 35 | 42.06 | **38.53** |
| xg | 1.76 | 1.23 | **1.49** |
| xg_per_10min | 1.75 | 1.23 | **1.49** |
| xg_per_shot | 0.16 | 0.18 | **0.17** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 156.9 | 153.2 | **155.0** |
| clearances_per_10min | 5.00 | 11.32 | **8.16** |
| completion.ground_pct | 91.35 | 94.04 | **92.69** |
| completion.lofted_pct | 37.74 | 29.42 | **33.58** |
| completion.switch_pct | 100 | 50 | **75** |
| completion.through_pct | 89.95 | 85.92 | **87.93** |
| completion_pct | 77.54 | 72.77 | **75.15** |
| forward_share_pct | 61.03 | 64.81 | **62.92** |
| ground_share_pct | 39.30 | 37.39 | **38.35** |
| intercepted_pct | 20.14 | 22.37 | **21.26** |
| lofted_share_pct | 24.97 | 28.80 | **26.88** |
| mean_length_m | 15.45 | 16.51 | **15.98** |
| restart_passes_per_10min | 7.66 | 7.33 | **7.49** |
| switch_share_pct | 0.20 | 0.64 | **0.42** |
| through_share_pct | 35.72 | 33.81 | **34.77** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 26.98 | 26.30 | **26.64** |
| interceptions_per_10min | 34.30 | 31.63 | **32.97** |
| tackle_attempts_per_10min | 18.32 | 17.65 | **17.98** |
| tackle_success_pct | 48.25 | 61.80 | **55.03** |
| tackles_won_per_10min | 8.99 | 10.99 | **9.99** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.35 | 0.33 | **0.34** |
| closing_down_median_s | 0.04 | 0.07 | **0.06** |
| closing_down_unpressed_pct | 52.27 | 50.68 | **51.48** |
| pressure_share_pct | 29.64 | 29.07 | **29.36** |
| receptions_per_10min | 169.8 | 177.5 | **173.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 7.30 | 2.78 | **5.04** |
| goals_within_10s_per_10min | 1.00 | 0.33 | **0.67** |
| high_turnovers_won_per_10min | 14.99 | 8.66 | **11.82** |
| shot_pct_of_high_turnovers | 39.68 | 26.39 | **33.04** |
| shots_within_10s_per_10min | 5.99 | 2.33 | **4.16** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 0.33 | **0.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 2 | **1.50** |
| fouls.challenge_per_10min | 0.33 | 0.67 | **0.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.33 | **0.17** |
| fouls.impeding_per_10min | 0.67 | 1.00 | **0.83** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.00 | 2.00 | **1.50** |
| fouls_per_yellow | NaN | 1 | **1** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0.33 | **0.17** |
| penalties_conceded | 0.33 | 0 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0.33 | **0.17** |
| yellow_cards_per_10min | 0 | 0.33 | **0.17** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 15.32 | 10.66 | **12.99** |
| controlled_player_episodes_per_10min | 97.90 | 92.58 | **95.24** |
| episodes_per_10min | 129.5 | 129.5 | **129.5** |
| initiated_per_10min | 60.61 | 68.93 | **64.77** |
| off_ball_episodes_per_10min | 103.6 | 103.6 | **103.6** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 11.11 | 52.78 | **31.94** |
| catches | 0.33 | 2 | **1.17** |
| claims_non_save | 0 | 1.67 | **0.83** |
| dive.count | 3 | 6.33 | **4.67** |
| dive.down_max_ticks | 33 | 39.33 | **36.17** |
| dive.down_mean_ticks | 20.42 | 19.51 | **19.96** |
| dive.duration_max_ticks | 50.67 | 55.67 | **53.17** |
| dive.duration_mean_ticks | 29.94 | 29.54 | **29.74** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 8.33 | 16.39 | **12.36** |
| dive.live_ball_down.airborne_ticks_per_10min | 51.94 | 33.64 | **42.79** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 58.59 | 36.98 | **47.78** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 12.64 | 6 | **9.32** |
| dive.live_ball_down_ticks | 71.33 | 43 | **57.17** |
| dive.live_ball_down_ticks_per_10min | 71.24 | 42.98 | **57.11** |
| dive.per_10min | 3.00 | 6.33 | **4.66** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 57.39 | 57.84 | **57.61** |
| excursion_mean_s | 1.12 | 0.99 | **1.06** |
| excursions_gt1s_per_10min | 1.33 | 3.66 | **2.50** |
| gathers | 0.33 | 3.67 | **2** |
| goals_conceded | 1.33 | 1 | **1.17** |
| goals_conceded_gk_gt3m_off_line | 1 | 1 | **1** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.17 | 1.66 | **0.91** |
| hands.hold_mean_s | 0.50 | 1.17 | **0.83** |
| hands.holds | 0.33 | 2.67 | **1.50** |
| line_dist_at_conceded_shot_mean_m | 3.96 | 6.67 | **5.31** |
| line_dist_max_m | 7.82 | 7.92 | **7.87** |
| line_dist_mean_m | 4.61 | 4.47 | **4.54** |
| parries | 1.67 | 1.67 | **1.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.65 | 1.53 | **1.09** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 4.33 | 9 | **6.67** |
| rush_per_10min | 4.33 | 8.99 | **6.66** |
| saves | 2.33 | 3.67 | **3** |
| tips_over | 0.33 | 0 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.95 | 18.76 | **18.35** |
| attacking.anchor_dist_m.forward | 20.88 | 21.02 | **20.95** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.24 | **2.24** |
| attacking.anchor_dist_m.midfielder | 15.13 | 15.61 | **15.37** |
| attacking.anchor_dist_shape_m.defender | 13.05 | 15.72 | **14.38** |
| attacking.anchor_dist_shape_m.forward | 15.57 | 15.52 | **15.54** |
| attacking.anchor_dist_shape_m.midfielder | 8.50 | 8.89 | **8.69** |
| attacking.bbox_area_m2 | 1826.7 | 1902.4 | **1864.5** |
| attacking.bbox_depth_m | 41.15 | 41.10 | **41.13** |
| attacking.bbox_width_m | 43.46 | 44.83 | **44.14** |
| attacking.length_m | 41.15 | 41.10 | **41.13** |
| attacking.nearest_mate_mean_m | 11.88 | 12.16 | **12.02** |
| attacking.nearest_mate_p10_m | 6.18 | 5.72 | **5.95** |
| attacking.pct_of_open_play | 50.36 | 49.64 | **50** |
| attacking.stretch_m | 18.91 | 19.22 | **19.06** |
| attacking.width_m | 43.46 | 44.83 | **44.14** |
| defending.anchor_dist_m.defender | 16.20 | 17.59 | **16.89** |
| defending.anchor_dist_m.forward | 23.18 | 25.48 | **24.33** |
| defending.anchor_dist_m.goalkeeper | 2.44 | 2.53 | **2.48** |
| defending.anchor_dist_m.midfielder | 14.56 | 16.61 | **15.58** |
| defending.anchor_dist_shape_m.defender | 14.04 | 16.20 | **15.12** |
| defending.anchor_dist_shape_m.forward | 16.76 | 17.69 | **17.22** |
| defending.anchor_dist_shape_m.midfielder | 8.15 | 8.72 | **8.43** |
| defending.bbox_area_m2 | 1477.4 | 1402.1 | **1439.8** |
| defending.bbox_depth_m | 37.84 | 35.26 | **36.55** |
| defending.bbox_width_m | 37.58 | 37.94 | **37.76** |
| defending.length_m | 37.84 | 35.26 | **36.55** |
| defending.line_x_std_m | 4.96 | 4.75 | **4.85** |
| defending.line_x_variance_m2 | 47.29 | 40.68 | **43.99** |
| defending.nearest_mate_mean_m | 10.87 | 10.48 | **10.67** |
| defending.nearest_mate_p10_m | 6.24 | 5.65 | **5.94** |
| defending.pct_of_open_play | 49.64 | 50.36 | **50** |
| defending.pct_outfield_behind_ball | 76.85 | 66.68 | **71.77** |
| defending.stretch_m | 16.77 | 16.10 | **16.43** |
| defending.swarm2_pct | 0.30 | 0.07 | **0.18** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.58 | 37.94 | **37.76** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 31.97 | 30.64 | **31.30** |
| counterpress_pct | 56.03 | 53.06 | **54.54** |
| forward_recovery_speed_mps_0_5s | 7.03 | 6.87 | **6.95** |
| forward_sprint_share_0_5s | 67.50 | 64.64 | **66.07** |
| forward_sprint_share_0_5s_7mps | 58.83 | 55.62 | **57.22** |
| forwards_staying_high_mean | 1.26 | 1.63 | **1.45** |
| in_shape_at_turnover_pct | 74.73 | 54.90 | **64.82** |
| mid_recovery_speed_mps_0_5s | 6.07 | 6.12 | **6.09** |
| mid_sprint_share_0_5s | 53.97 | 54.22 | **54.09** |
| mid_sprint_share_0_5s_7mps | 42.60 | 42.62 | **42.61** |
| outfield_stamina_end_permille | 894.8 | 891.2 | **893.0** |
| pct_outfield_behind_ball_at_3s | 81.92 | 67.57 | **74.75** |
| pct_outfield_behind_ball_at_6s | 79.72 | 73.29 | **76.51** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 9.32 | 18.23 | **13.77** |
| time_to_shape_s | 0.59 | 1.23 | **0.91** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 14.53 | 33.93 | **24.23** |
| time_to_shape_static_s | 0.33 | 0.82 | **0.57** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.20 | 17.01 | **18.61** |
| cluster_pct | 3.24 | 4.65 | **3.95** |
| depth_m | 40.96 | 39.44 | **40.20** |
| forward_options_mean | 0.46 | 0.70 | **0.58** |
| nearest_option_dist_m | 13.88 | 13.09 | **13.49** |
| open_options_mean | 2.95 | 3.47 | **3.21** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 63.26 | 68.82 | **66.04** |
| passes_completed_tracked | 122.7 | 114 | **118.3** |
| release_pass_completed_pct | 25 | 33.33 | **29.17** |
| releases_per_10min | 4.00 | 2.66 | **3.33** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 1.00 | 0.33 | **0.67** |
| ticks_with_le1_option_pct | 29.80 | 25.51 | **27.65** |
| width_m | 43.12 | 44.17 | **43.65** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.03 | 10.27 | **10.15** |
| accel_gt10_pct | 35.25 | 36.26 | **35.76** |
| accel_mean_mps2 | 10.00 | 10.25 | **10.13** |
| class_time_pct.0 | 6.18 | 6.13 | **6.15** |
| class_time_pct.1 | 2.94 | 3.00 | **2.97** |
| class_time_pct.2 | 70.80 | 72.66 | **71.73** |
| class_time_pct.3 | 20.08 | 18.21 | **19.15** |
| dspeed_max_mps_per_tick | 7.03 | 7.21 | **7.12** |
| heading_change_p95_deg_per_tick_gt3mps | 3.82 | 3.77 | **3.80** |
| heading_change_pct.0_10 | 98.65 | 98.63 | **98.64** |
| heading_change_pct.10_45 | 1.35 | 1.36 | **1.35** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.17 | 6.19 | **6.18** |
| lateral_accel_mean_mps2 | 6.13 | 6.09 | **6.11** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 93.61 | 95.40 | **94.51** |
| side_flips_by_class.0_share_pct | 38.35 | 37.38 | **37.86** |
| side_flips_by_class.1_per_player_min | 25.93 | 29.61 | **27.77** |
| side_flips_by_class.1_share_pct | 5.08 | 5.67 | **5.38** |
| side_flips_by_class.2_per_player_min | 9.51 | 9.91 | **9.71** |
| side_flips_by_class.2_share_pct | 44.64 | 46.13 | **45.38** |
| side_flips_by_class.3_per_player_min | 8.97 | 9.27 | **9.12** |
| side_flips_by_class.3_share_pct | 11.93 | 10.83 | **11.38** |
| side_flips_cause.desired_per_player_min | 6.02 | 6.07 | **6.05** |
| side_flips_cause.filter_per_player_min | 7.72 | 8.02 | **7.87** |
| side_flips_cause.limiter_per_player_min | 0.65 | 0.76 | **0.70** |
| side_flips_cause.sampler_per_player_min | 0.70 | 0.76 | **0.73** |
| side_flips_per_player_min | 15.08 | 15.62 | **15.35** |
| side_flips_schmitt_per_player_min | 34.11 | 33.41 | **33.76** |
| side_flips_speed_ge3_per_player_min | 17.14 | 17.22 | **17.18** |
| side_flips_speed_lt3_per_player_min | 8.86 | 10.40 | **9.63** |
| speed_oscillation_pct | 3.42 | 3.64 | **3.53** |
| turn_rate_mean_deg_per_s | 81.03 | 79.66 | **80.34** |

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
| correction_vel_corrected_p50_mps | 0.32 | 0.32 | **0.32** |
| correction_vel_corrected_p99_mps | 12.49 | 11.31 | **11.90** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 13.07 | 11.83 | **12.45** |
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
| teammate.depth_max_m | 0 | 0.07 | **0.04** |
| teammate.depth_mean_m | 0 | 0.05 | **0.02** |
| teammate.events_per_min | 0 | 0.07 | **0.03** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.07 | **0.03** |
| teammate.ticks_per_min | 0 | 0.07 | **0.03** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.33 | 7.33 | **7.33** |
| depth.mean_cm | 14.25 | 14.25 | **14.25** |
| depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 38.13 | 40.31 | **39.22** |
| dual_chaser_pct_of_loose | 13.52 | 16.47 | **15.00** |
| dual_chaser_ticks_per_min | 302.7 | 368.9 | **335.8** |
| engagers3_pct_of_carrier_ticks | 0 | 0.07 | **0.04** |
| engagers3_ticks_per_min | 0 | 0.53 | **0.27** |
| mark_steal_per_defender_min | 0.15 | 0.18 | **0.17** |
| max_simultaneous_chasers | 3.67 | 4.33 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 23.67 | 22.33 | **23** |
| headers_clear | 1 | 1.33 | **1.17** |
| headers_pass | 19.67 | 19 | **19.33** |
| headers_shot | 3 | 2 | **2.50** |
| jumps_gk | 2 | 4.67 | **3.33** |
| jumps_outfield | 56.67 | 57.67 | **57.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.13 | 36.55 | 31-46 |
| width_m | 44.14 | 37.76 | 35-48 |
| stretch_m | 19.06 (outside) | 16.43 (outside) | 7-16 |
| nearest_mate_mean_m | 12.02 | 10.67 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.95 | 5.94 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 world_class vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `ecc396d6f069260e` | |
| 2 | `a08fd985ee167086` | |
| 3 | `0fc3ff8ba8ab387e` | |

Match meta (mean over seeds): goals_total = 1.33, open_play_minutes = 10, open_play_pct_of_ticks = 97.36, shots_total = 8, ticks_simulated = 36977

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 2.67 | **2** |
| goals | 0.67 | 0.67 | **0.67** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 79.26 | 81.03 | **80.14** |
| possession_pct | 49.50 | 50.50 | **50** |
| shots | 5.33 | 2.67 | **4** |
| shots_on_target | 2.33 | 1.67 | **2** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5.33 | 2.67 | **4** |
| goals_per_shot | 0.10 | 0.17 | **0.13** |
| mean_distance_m | 11.97 | 11.33 | **11.65** |
| outside_box_pct | 0 | 0 | **0** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 5.33 | 2.67 | **4** |
| sot_pct | 42.06 | 50 | **46.03** |
| xg | 1.31 | 0.54 | **0.92** |
| xg_per_10min | 1.31 | 0.54 | **0.92** |
| xg_per_shot | 0.23 | 0.18 | **0.20** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 180.7 | 183 | **181.8** |
| clearances_per_10min | 4.33 | 2.33 | **3.33** |
| completion.ground_pct | 89.60 | 89.24 | **89.42** |
| completion.lofted_pct | 33.63 | 31.35 | **32.49** |
| completion.switch_pct | 100 | 0 | **50** |
| completion.through_pct | 89.67 | 94.36 | **92.02** |
| completion_pct | 76.79 | 77.20 | **77.00** |
| forward_share_pct | 60.06 | 60.21 | **60.13** |
| ground_share_pct | 40.94 | 38.10 | **39.52** |
| intercepted_pct | 19.16 | 19.37 | **19.26** |
| lofted_share_pct | 22.92 | 23.85 | **23.38** |
| mean_length_m | 16.17 | 15.63 | **15.90** |
| restart_passes_per_10min | 7.67 | 6.33 | **7** |
| switch_share_pct | 0.20 | 0.55 | **0.37** |
| through_share_pct | 36.14 | 38.05 | **37.10** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 25 | 27.33 | **26.17** |
| interceptions_per_10min | 35.33 | 34.33 | **34.83** |
| tackle_attempts_per_10min | 24.33 | 16.67 | **20.50** |
| tackle_success_pct | 61.48 | 69.94 | **65.71** |
| tackles_won_per_10min | 15 | 11.67 | **13.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.25 | 0.28 | **0.26** |
| closing_down_median_s | 0.03 | 0 | **0.02** |
| closing_down_unpressed_pct | 57.32 | 56.86 | **57.09** |
| pressure_share_pct | 24.44 | 27.31 | **25.87** |
| receptions_per_10min | 196 | 196.3 | **196.2** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 4.76 | 4.76 | **4.76** |
| goals_within_10s_per_10min | 0.33 | 0.67 | **0.50** |
| high_turnovers_won_per_10min | 11.33 | 11.67 | **11.50** |
| shot_pct_of_high_turnovers | 17.86 | 13.23 | **15.54** |
| shots_within_10s_per_10min | 1.67 | 1.67 | **1.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.33 | 1 | **1.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 2.67 | **2** |
| fouls.challenge_per_10min | 0.67 | 1.67 | **1.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.67 | 1 | **0.83** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 2.67 | **2** |
| fouls_per_yellow | 4 | 1 | **2.50** |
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
| carrier_episodes_per_10min | 22 | 17.67 | **19.83** |
| controlled_player_episodes_per_10min | 113.3 | 109.3 | **111.3** |
| episodes_per_10min | 152.3 | 152.3 | **152.3** |
| initiated_per_10min | 70 | 82.33 | **76.17** |
| off_ball_episodes_per_10min | 112.7 | 112.7 | **112.7** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 66.67 | 27.78 | **47.22** |
| catches | 0.67 | 0.67 | **0.67** |
| claims_non_save | 0 | 0.33 | **0.17** |
| dive.count | 2 | 1 | **1.50** |
| dive.down_max_ticks | 37.33 | 4.67 | **21** |
| dive.down_mean_ticks | 30 | 7 | **18.50** |
| dive.duration_max_ticks | 57.33 | 15 | **36.17** |
| dive.duration_mean_ticks | 44.50 | 22.50 | **33.50** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 22.22 | 0 | **11.11** |
| dive.live_ball_down.airborne_ticks_per_10min | 16.33 | 13.33 | **14.83** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 18.33 | 19.33 | **18.83** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 0.67 | 1.33 | **1** |
| dive.live_ball_down_ticks | 19 | 20.67 | **19.83** |
| dive.live_ball_down_ticks_per_10min | 19 | 20.67 | **19.83** |
| dive.per_10min | 2 | 1 | **1.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 92.83 | 33 | **62.92** |
| excursion_mean_s | 0.99 | 0.87 | **0.93** |
| excursions_gt1s_per_10min | 1 | 1.33 | **1.17** |
| gathers | 0.67 | 1 | **0.83** |
| goals_conceded | 0.67 | 0.67 | **0.67** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 0 | **0.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.09 | 0.32 | **0.71** |
| hands.hold_mean_s | 1.63 | 0.48 | **1.06** |
| hands.holds | 0.67 | 1 | **0.83** |
| line_dist_at_conceded_shot_mean_m | 1.17 | 0.60 | **0.88** |
| line_dist_max_m | 7.79 | 8.36 | **8.08** |
| line_dist_mean_m | 4.60 | 4.63 | **4.62** |
| parries | 0.67 | 1.33 | **1** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.53 | 0.77 | **0.65** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 3.67 | 5.33 | **4.50** |
| rush_per_10min | 3.67 | 5.33 | **4.50** |
| saves | 1.33 | 2.33 | **1.83** |
| tips_over | 0 | 0.33 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.15 | 20.60 | **18.87** |
| attacking.anchor_dist_m.forward | 23.62 | 22.56 | **23.09** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.25 | **2.25** |
| attacking.anchor_dist_m.midfielder | 15.89 | 15.91 | **15.90** |
| attacking.anchor_dist_shape_m.defender | 14.22 | 16.88 | **15.55** |
| attacking.anchor_dist_shape_m.forward | 17.79 | 18.37 | **18.08** |
| attacking.anchor_dist_shape_m.midfielder | 9.71 | 10.42 | **10.07** |
| attacking.bbox_area_m2 | 1723.6 | 1748.5 | **1736.0** |
| attacking.bbox_depth_m | 38.80 | 38.32 | **38.56** |
| attacking.bbox_width_m | 43.26 | 44.26 | **43.76** |
| attacking.length_m | 38.80 | 38.32 | **38.56** |
| attacking.nearest_mate_mean_m | 11.65 | 11.66 | **11.65** |
| attacking.nearest_mate_p10_m | 5.72 | 5.80 | **5.76** |
| attacking.pct_of_open_play | 49.83 | 50.17 | **50** |
| attacking.stretch_m | 18.36 | 18.42 | **18.39** |
| attacking.width_m | 43.26 | 44.26 | **43.76** |
| defending.anchor_dist_m.defender | 16.15 | 19.20 | **17.68** |
| defending.anchor_dist_m.forward | 25.13 | 24.47 | **24.80** |
| defending.anchor_dist_m.goalkeeper | 2.50 | 2.51 | **2.50** |
| defending.anchor_dist_m.midfielder | 15.64 | 16.33 | **15.99** |
| defending.anchor_dist_shape_m.defender | 15.15 | 17.14 | **16.15** |
| defending.anchor_dist_shape_m.forward | 18.32 | 18.54 | **18.43** |
| defending.anchor_dist_shape_m.midfielder | 9.53 | 10.13 | **9.83** |
| defending.bbox_area_m2 | 1428.5 | 1406.4 | **1417.5** |
| defending.bbox_depth_m | 36.26 | 35.51 | **35.89** |
| defending.bbox_width_m | 37.87 | 37.90 | **37.88** |
| defending.length_m | 36.26 | 35.51 | **35.89** |
| defending.line_x_std_m | 5.27 | 5.10 | **5.18** |
| defending.line_x_variance_m2 | 49.13 | 45.72 | **47.42** |
| defending.nearest_mate_mean_m | 10.58 | 10.50 | **10.54** |
| defending.nearest_mate_p10_m | 5.59 | 5.63 | **5.61** |
| defending.pct_of_open_play | 50.17 | 49.83 | **50** |
| defending.pct_outfield_behind_ball | 70.09 | 70.79 | **70.44** |
| defending.stretch_m | 16.52 | 16.26 | **16.39** |
| defending.swarm2_pct | 1.66 | 2.81 | **2.23** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.87 | 37.90 | **37.88** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 31 | 31.33 | **31.17** |
| counterpress_pct | 65.67 | 59.04 | **62.36** |
| forward_recovery_speed_mps_0_5s | 6.89 | 6.92 | **6.91** |
| forward_sprint_share_0_5s | 65.47 | 64.48 | **64.98** |
| forward_sprint_share_0_5s_7mps | 56.48 | 56.51 | **56.50** |
| forwards_staying_high_mean | 1.60 | 1.69 | **1.65** |
| in_shape_at_turnover_pct | 58.98 | 55.21 | **57.10** |
| mid_recovery_speed_mps_0_5s | 6.11 | 6.23 | **6.17** |
| mid_sprint_share_0_5s | 54.87 | 56.08 | **55.47** |
| mid_sprint_share_0_5s_7mps | 43.13 | 44.56 | **43.84** |
| outfield_stamina_end_permille | 875.8 | 878.6 | **877.2** |
| pct_outfield_behind_ball_at_3s | 73.85 | 72.44 | **73.14** |
| pct_outfield_behind_ball_at_6s | 73.58 | 77.20 | **75.39** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 15.31 | 9.36 | **12.33** |
| time_to_shape_s | 0.81 | 1.02 | **0.91** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 18.76 | 16.88 | **17.82** |
| time_to_shape_static_s | 0.66 | 0.87 | **0.76** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 16.66 | 17.10 | **16.88** |
| cluster_pct | 6.68 | 6.10 | **6.39** |
| depth_m | 38.27 | 37.90 | **38.08** |
| forward_options_mean | 0.50 | 0.52 | **0.51** |
| nearest_option_dist_m | 13.33 | 13.04 | **13.18** |
| open_options_mean | 3.39 | 3.37 | **3.38** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 69.27 | 72.02 | **70.65** |
| passes_completed_tracked | 139.3 | 141 | **140.2** |
| release_pass_completed_pct | 25.71 | 53.33 | **39.52** |
| releases_per_10min | 6 | 4 | **5** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 0.33 | 0 | **0.17** |
| ticks_with_le1_option_pct | 27.22 | 27.04 | **27.13** |
| width_m | 42.97 | 44.05 | **43.51** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.47 | 10.50 | **10.49** |
| accel_gt10_pct | 37.38 | 37.41 | **37.39** |
| accel_mean_mps2 | 10.45 | 10.47 | **10.46** |
| class_time_pct.0 | 6.35 | 6.46 | **6.40** |
| class_time_pct.1 | 3.28 | 3.14 | **3.21** |
| class_time_pct.2 | 70.91 | 71.67 | **71.29** |
| class_time_pct.3 | 19.46 | 18.73 | **19.09** |
| dspeed_max_mps_per_tick | 6.56 | 6.42 | **6.49** |
| heading_change_p95_deg_per_tick_gt3mps | 3.84 | 3.83 | **3.84** |
| heading_change_pct.0_10 | 98.61 | 98.66 | **98.63** |
| heading_change_pct.10_45 | 1.38 | 1.34 | **1.36** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.82 | 6.71 | **6.77** |
| lateral_accel_mean_mps2 | 6.37 | 6.40 | **6.38** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 100.1 | 98.05 | **99.10** |
| side_flips_by_class.0_share_pct | 36.97 | 37.89 | **37.43** |
| side_flips_by_class.1_per_player_min | 35.58 | 35.37 | **35.47** |
| side_flips_by_class.1_share_pct | 6.80 | 6.65 | **6.73** |
| side_flips_by_class.2_per_player_min | 11.04 | 10.46 | **10.75** |
| side_flips_by_class.2_share_pct | 45.54 | 44.82 | **45.18** |
| side_flips_by_class.3_per_player_min | 9.45 | 9.52 | **9.49** |
| side_flips_by_class.3_share_pct | 10.69 | 10.64 | **10.67** |
| side_flips_cause.desired_per_player_min | 6.73 | 6.55 | **6.64** |
| side_flips_cause.filter_per_player_min | 8.70 | 8.52 | **8.61** |
| side_flips_cause.limiter_per_player_min | 0.84 | 0.83 | **0.84** |
| side_flips_cause.sampler_per_player_min | 0.93 | 0.80 | **0.87** |
| side_flips_per_player_min | 17.20 | 16.71 | **16.95** |
| side_flips_schmitt_per_player_min | 37.35 | 36.58 | **36.97** |
| side_flips_speed_ge3_per_player_min | 18.91 | 18.45 | **18.68** |
| side_flips_speed_lt3_per_player_min | 11.27 | 10.61 | **10.94** |
| speed_oscillation_pct | 3.63 | 3.65 | **3.64** |
| turn_rate_mean_deg_per_s | 82.84 | 81.96 | **82.40** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.00 | 0.00 | **0.00** |
| any.depth_mean_m | 0.00 | 0.00 | **0.00** |
| any.events_per_min | 0.07 | 0.07 | **0.07** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0 | 0 | **0** |
| any.ticks_per_min | 0.03 | 0.03 | **0.03** |
| correction_vel_corrected_p50_mps | 0.32 | 0.33 | **0.32** |
| correction_vel_corrected_p99_mps | 12.19 | 12.47 | **12.33** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 12.99 | 13.50 | **13.25** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.03 | 0.03 | **0.03** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.03 | 0.03 | **0.03** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.03 | 0.03 | **0.03** |
| teammate.depth_max_m | 0.00 | 0 | **0.00** |
| teammate.depth_mean_m | 0.00 | 0 | **0.00** |
| teammate.events_per_min | 0.03 | 0 | **0.02** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0 | **0** |
| teammate.ticks_per_min | 0.03 | 0 | **0.02** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 0.28 | 0.28 | **0.28** |
| depth.mean_cm | 0.83 | 0.83 | **0.83** |
| depth.onset_closing_speed_mean_mps | 5.45 | 5.45 | **5.45** |
| depth.onset_closing_speed_shallow_mean_mps | 5.45 | 5.45 | **5.45** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 39.84 | 40.97 | **40.40** |
| dual_chaser_pct_of_loose | 15.55 | 15.56 | **15.56** |
| dual_chaser_ticks_per_min | 369.3 | 369.6 | **369.4** |
| engagers3_pct_of_carrier_ticks | 0.03 | 0.29 | **0.16** |
| engagers3_ticks_per_min | 0.17 | 1.73 | **0.95** |
| mark_steal_per_defender_min | 0.20 | 0.21 | **0.20** |
| max_simultaneous_chasers | 4 | 4.67 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 22.33 | 26 | **24.17** |
| headers_clear | 0.67 | 1.33 | **1** |
| headers_pass | 20.33 | 24.33 | **22.33** |
| headers_shot | 1.33 | 0.33 | **0.83** |
| jumps_gk | 1.33 | 1 | **1.17** |
| jumps_outfield | 52.67 | 56.33 | **54.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 38.56 | 35.89 | 31-46 |
| width_m | 43.76 | 37.88 | 35-48 |
| stretch_m | 18.39 (outside) | 16.39 (outside) | 7-16 |
| nearest_mate_mean_m | 11.65 | 10.54 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.76 | 5.61 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 legendary vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `fe218ec882123fbf` | |
| 2 | `cb8631fe301516db` | |
| 3 | `d4a92ea1800ed6a0` | |

Match meta (mean over seeds): goals_total = 1.67, open_play_minutes = 10, open_play_pct_of_ticks = 97.60, shots_total = 9.33, ticks_simulated = 36887.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 2.33 | **1.83** |
| goals | 0 | 1.67 | **0.83** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 81.67 | 80.81 | **81.24** |
| possession_pct | 45.34 | 54.66 | **50** |
| shots | 3.33 | 6 | **4.67** |
| shots_on_target | 2 | 4 | **3** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 3.33 | 6 | **4.67** |
| goals_per_shot | 0 | 0.31 | **0.15** |
| mean_distance_m | 14.91 | 12.06 | **13.49** |
| outside_box_pct | 20.83 | 6.67 | **13.75** |
| penalties | 0 | 0 | **0** |
| per_10min | 3.33 | 6 | **4.67** |
| sot_pct | 62.50 | 67.22 | **64.86** |
| xg | 0.44 | 1.11 | **0.77** |
| xg_per_10min | 0.44 | 1.11 | **0.77** |
| xg_per_shot | 0.13 | 0.18 | **0.16** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 185.7 | 181.7 | **183.7** |
| clearances_per_10min | 4.33 | 3.33 | **3.83** |
| completion.ground_pct | 89.54 | 92.88 | **91.21** |
| completion.lofted_pct | 41.81 | 32.48 | **37.15** |
| completion.switch_pct | 100 | 33.33 | **66.67** |
| completion.through_pct | 90.45 | 91.18 | **90.82** |
| completion_pct | 79.52 | 77.47 | **78.50** |
| forward_share_pct | 59.62 | 58.18 | **58.90** |
| ground_share_pct | 44.08 | 41.07 | **42.57** |
| intercepted_pct | 16.59 | 19.40 | **17.99** |
| lofted_share_pct | 21.81 | 24.57 | **23.19** |
| mean_length_m | 15.80 | 15.85 | **15.83** |
| restart_passes_per_10min | 5 | 4.33 | **4.67** |
| switch_share_pct | 0.16 | 0.74 | **0.45** |
| through_share_pct | 34.11 | 34.37 | **34.24** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 25 | 23.67 | **24.33** |
| interceptions_per_10min | 35 | 30.67 | **32.83** |
| tackle_attempts_per_10min | 26.33 | 28.67 | **27.50** |
| tackle_success_pct | 63.24 | 68.03 | **65.63** |
| tackles_won_per_10min | 16.67 | 19.67 | **18.17** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.37 | 0.27 | **0.32** |
| closing_down_median_s | 0.02 | 0.01 | **0.01** |
| closing_down_unpressed_pct | 53.40 | 61.22 | **57.31** |
| pressure_share_pct | 25.28 | 25.04 | **25.16** |
| receptions_per_10min | 197.7 | 205 | **201.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 7.34 | **3.67** |
| goals_within_10s_per_10min | 0 | 1 | **0.50** |
| high_turnovers_won_per_10min | 11.33 | 17 | **14.17** |
| shot_pct_of_high_turnovers | 10.90 | 23.92 | **17.41** |
| shots_within_10s_per_10min | 1 | 4 | **2.50** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 2 | 1.33 | **1.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 2.33 | **1.83** |
| fouls.challenge_per_10min | 1 | 1.33 | **1.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 1 | **0.67** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 2.33 | **1.83** |
| fouls_per_yellow | 2 | 3 | **2.50** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.67 | 0.33 | **0.50** |
| yellow_cards_per_10min | 0.67 | 0.33 | **0.50** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 22.33 | 21 | **21.67** |
| controlled_player_episodes_per_10min | 113.3 | 109 | **111.2** |
| episodes_per_10min | 148.3 | 148.3 | **148.3** |
| initiated_per_10min | 73.33 | 75 | **74.17** |
| off_ball_episodes_per_10min | 105 | 105 | **105** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 83.33 | 100 | **91.67** |
| catches | 1.67 | 1.67 | **1.67** |
| claims_non_save | 0 | 0.67 | **0.33** |
| dive.count | 3.67 | 2.67 | **3.17** |
| dive.down_max_ticks | 52.67 | 33.33 | **43** |
| dive.down_mean_ticks | 31.61 | 24.50 | **28.06** |
| dive.duration_max_ticks | 81.33 | 50.33 | **65.83** |
| dive.duration_mean_ticks | 45.56 | 47.62 | **46.59** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.67 | 0.67 | **0.67** |
| dive.in_goal_scored_pct | 33.33 | 0 | **16.67** |
| dive.live_ball_down.airborne_ticks_per_10min | 36 | 14.33 | **25.17** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 36.67 | 14.67 | **25.67** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 0.67 | 3.67 | **2.17** |
| dive.live_ball_down_ticks | 37.33 | 18.33 | **27.83** |
| dive.live_ball_down_ticks_per_10min | 37.33 | 18.33 | **27.83** |
| dive.per_10min | 3.67 | 2.67 | **3.17** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 93.78 | 97.38 | **95.58** |
| excursion_mean_s | 0.88 | 1.20 | **1.04** |
| excursions_gt1s_per_10min | 1.33 | 1.33 | **1.33** |
| gathers | 1.67 | 2.33 | **2** |
| goals_conceded | 1.67 | 0 | **0.83** |
| goals_conceded_gk_gt3m_off_line | 1.33 | 0 | **0.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.89 | 1.15 | **1.52** |
| hands.hold_mean_s | 1.68 | 1.27 | **1.47** |
| hands.holds | 1.67 | 2.33 | **2** |
| line_dist_at_conceded_shot_mean_m | 5.04 | 0 | **2.52** |
| line_dist_max_m | 8.06 | 7.67 | **7.86** |
| line_dist_mean_m | 4.56 | 4.66 | **4.61** |
| parries | 0.67 | 0 | **0.33** |
| parry_central_rest_pct | 0 | NaN | **0** |
| pct_outside_6yd | 0.88 | 0.56 | **0.72** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 6 | 2.67 | **4.33** |
| rush_per_10min | 6 | 2.67 | **4.33** |
| saves | 2.33 | 1.67 | **2** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.19 | 19.41 | **18.80** |
| attacking.anchor_dist_m.forward | 25.52 | 20.38 | **22.95** |
| attacking.anchor_dist_m.goalkeeper | 2.22 | 2.26 | **2.24** |
| attacking.anchor_dist_m.midfielder | 16.79 | 16.65 | **16.72** |
| attacking.anchor_dist_shape_m.defender | 16.66 | 14.14 | **15.40** |
| attacking.anchor_dist_shape_m.forward | 18.95 | 16.61 | **17.78** |
| attacking.anchor_dist_shape_m.midfielder | 11.11 | 11.49 | **11.30** |
| attacking.bbox_area_m2 | 1725.1 | 1826.2 | **1775.6** |
| attacking.bbox_depth_m | 39.01 | 39.50 | **39.25** |
| attacking.bbox_width_m | 43.04 | 44.97 | **44.01** |
| attacking.length_m | 39.01 | 39.50 | **39.25** |
| attacking.nearest_mate_mean_m | 11.55 | 11.89 | **11.72** |
| attacking.nearest_mate_p10_m | 5.69 | 6.08 | **5.89** |
| attacking.pct_of_open_play | 49.50 | 50.50 | **50** |
| attacking.stretch_m | 18.25 | 18.88 | **18.57** |
| attacking.width_m | 43.04 | 44.97 | **44.01** |
| defending.anchor_dist_m.defender | 17.26 | 17.96 | **17.61** |
| defending.anchor_dist_m.forward | 27.45 | 22.30 | **24.88** |
| defending.anchor_dist_m.goalkeeper | 2.51 | 2.45 | **2.48** |
| defending.anchor_dist_m.midfielder | 16.78 | 16.43 | **16.60** |
| defending.anchor_dist_shape_m.defender | 16.99 | 14.56 | **15.78** |
| defending.anchor_dist_shape_m.forward | 19.73 | 17.31 | **18.52** |
| defending.anchor_dist_shape_m.midfielder | 10.84 | 11.16 | **11.00** |
| defending.bbox_area_m2 | 1367.0 | 1426.5 | **1396.7** |
| defending.bbox_depth_m | 35.34 | 35.84 | **35.59** |
| defending.bbox_width_m | 37.33 | 38.05 | **37.69** |
| defending.length_m | 35.34 | 35.84 | **35.59** |
| defending.line_x_std_m | 4.94 | 4.80 | **4.87** |
| defending.line_x_variance_m2 | 42.70 | 41.25 | **41.97** |
| defending.nearest_mate_mean_m | 10.20 | 10.59 | **10.39** |
| defending.nearest_mate_p10_m | 5.07 | 5.66 | **5.37** |
| defending.pct_of_open_play | 50.50 | 49.50 | **50** |
| defending.pct_outfield_behind_ball | 70.22 | 73.80 | **72.01** |
| defending.stretch_m | 16.07 | 16.40 | **16.24** |
| defending.swarm2_pct | 2.68 | 3.48 | **3.08** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.33 | 38.05 | **37.69** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 37.67 | 33.33 | **35.50** |
| counterpress_pct | 58.07 | 65.83 | **61.95** |
| forward_recovery_speed_mps_0_5s | 6.90 | 7.04 | **6.97** |
| forward_sprint_share_0_5s | 65.78 | 67.43 | **66.61** |
| forward_sprint_share_0_5s_7mps | 56.85 | 58.92 | **57.89** |
| forwards_staying_high_mean | 1.68 | 1.26 | **1.47** |
| in_shape_at_turnover_pct | 52.94 | 69.47 | **61.21** |
| mid_recovery_speed_mps_0_5s | 6.21 | 6.23 | **6.22** |
| mid_sprint_share_0_5s | 56.93 | 55.52 | **56.22** |
| mid_sprint_share_0_5s_7mps | 44.57 | 44.35 | **44.46** |
| outfield_stamina_end_permille | 880.0 | 879.5 | **879.8** |
| pct_outfield_behind_ball_at_3s | 72.72 | 75.83 | **74.28** |
| pct_outfield_behind_ball_at_6s | 72.45 | 78.93 | **75.69** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 12.45 | 18.79 | **15.62** |
| time_to_shape_s | 1.12 | 0.64 | **0.88** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 29.83 | 21.34 | **25.59** |
| time_to_shape_static_s | 0.82 | 0.59 | **0.70** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 14.95 | 18.06 | **16.51** |
| cluster_pct | 6.21 | 4.80 | **5.51** |
| depth_m | 39.12 | 38.21 | **38.67** |
| forward_options_mean | 0.65 | 0.49 | **0.57** |
| nearest_option_dist_m | 12.57 | 13.72 | **13.15** |
| open_options_mean | 3.45 | 3.20 | **3.33** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 75.49 | 70.31 | **72.90** |
| passes_completed_tracked | 147.7 | 139.7 | **143.7** |
| release_pass_completed_pct | 33.33 | 13.33 | **23.33** |
| releases_per_10min | 4.33 | 4 | **4.17** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 1 | 0.67 | **0.83** |
| ticks_with_le1_option_pct | 26.20 | 25.32 | **25.76** |
| width_m | 42.27 | 44.19 | **43.23** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.75 | 10.40 | **10.57** |
| accel_gt10_pct | 38.45 | 36.80 | **37.63** |
| accel_mean_mps2 | 10.70 | 10.36 | **10.53** |
| class_time_pct.0 | 6.31 | 6.41 | **6.36** |
| class_time_pct.1 | 3.92 | 3.38 | **3.65** |
| class_time_pct.2 | 71.15 | 70.93 | **71.04** |
| class_time_pct.3 | 18.62 | 19.28 | **18.95** |
| dspeed_max_mps_per_tick | 6.82 | 6.41 | **6.61** |
| heading_change_p95_deg_per_tick_gt3mps | 3.93 | 3.84 | **3.89** |
| heading_change_pct.0_10 | 98.54 | 98.60 | **98.57** |
| heading_change_pct.10_45 | 1.45 | 1.39 | **1.42** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 7.29 | 6.66 | **6.97** |
| lateral_accel_mean_mps2 | 6.53 | 6.37 | **6.45** |
| reversals_per_player_min | 0.02 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 106.2 | 104.3 | **105.3** |
| side_flips_by_class.0_share_pct | 36.55 | 39.18 | **37.86** |
| side_flips_by_class.1_per_player_min | 37.43 | 39.29 | **38.36** |
| side_flips_by_class.1_share_pct | 7.99 | 7.71 | **7.85** |
| side_flips_by_class.2_per_player_min | 11.52 | 10.41 | **10.96** |
| side_flips_by_class.2_share_pct | 44.78 | 43.24 | **44.01** |
| side_flips_by_class.3_per_player_min | 10.50 | 8.78 | **9.64** |
| side_flips_by_class.3_share_pct | 10.69 | 9.87 | **10.28** |
| side_flips_cause.desired_per_player_min | 7.03 | 6.56 | **6.79** |
| side_flips_cause.filter_per_player_min | 9.41 | 8.80 | **9.10** |
| side_flips_cause.limiter_per_player_min | 0.92 | 0.85 | **0.89** |
| side_flips_cause.sampler_per_player_min | 0.97 | 0.87 | **0.92** |
| side_flips_per_player_min | 18.32 | 17.08 | **17.70** |
| side_flips_schmitt_per_player_min | 38.59 | 36.80 | **37.69** |
| side_flips_speed_ge3_per_player_min | 20.15 | 19.09 | **19.62** |
| side_flips_speed_lt3_per_player_min | 12.15 | 10.30 | **11.22** |
| speed_oscillation_pct | 3.75 | 3.66 | **3.70** |
| turn_rate_mean_deg_per_s | 85.30 | 82.85 | **84.07** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.03 | 0.03 | **0.03** |
| any.events_per_min | 0.10 | 0.10 | **0.10** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.20 | 0.20 | **0.20** |
| any.ticks_per_min | 0.20 | 0.20 | **0.20** |
| correction_vel_corrected_p50_mps | 0.33 | 0.36 | **0.34** |
| correction_vel_corrected_p99_mps | 12.38 | 12.47 | **12.42** |
| correction_vel_corrected_pct | 0.06 | 0.07 | **0.06** |
| correction_vel_max_mps | 12.79 | 13.01 | **12.90** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.04 | 0.04 | **0.04** |
| opponent.depth_max_m | 0 | 0 | **0** |
| opponent.depth_mean_m | 0 | 0 | **0** |
| opponent.events_per_min | 0 | 0 | **0** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0 | 0 | **0** |
| teammate.depth_max_m | 0 | 0.07 | **0.04** |
| teammate.depth_mean_m | 0 | 0.03 | **0.01** |
| teammate.events_per_min | 0 | 0.10 | **0.05** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.20 | **0.10** |
| teammate.ticks_per_min | 0 | 0.20 | **0.10** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.33 | 7.33 | **7.33** |
| depth.mean_cm | 8.66 | 8.66 | **8.66** |
| depth.restart_onset_episodes_per_10min | 1 | 1 | **1** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1 | 1 | **1** |
| depth.ticks_gt5cm_per_10min | 1.67 | 1.67 | **1.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 39.35 | 40.23 | **39.79** |
| dual_chaser_pct_of_loose | 17.91 | 15.46 | **16.69** |
| dual_chaser_ticks_per_min | 426.3 | 366.0 | **396.2** |
| engagers3_pct_of_carrier_ticks | 0.03 | 0.05 | **0.04** |
| engagers3_ticks_per_min | 0.23 | 0.33 | **0.28** |
| mark_steal_per_defender_min | 0.13 | 0.25 | **0.19** |
| max_simultaneous_chasers | 4.33 | 3.67 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 22.67 | 25.33 | **24** |
| headers_clear | 0 | 0.67 | **0.33** |
| headers_pass | 21.33 | 22.67 | **22** |
| headers_shot | 1.33 | 2 | **1.67** |
| jumps_gk | 1.67 | 2.67 | **2.17** |
| jumps_outfield | 58 | 53 | **55.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.25 | 35.59 | 31-46 |
| width_m | 44.01 | 37.69 | 35-48 |
| stretch_m | 18.57 (outside) | 16.24 (outside) | 7-16 |
| nearest_mate_mean_m | 11.72 | 10.39 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.89 | 5.37 | none published (in-possession mean near 9-10 m, estimate) |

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

