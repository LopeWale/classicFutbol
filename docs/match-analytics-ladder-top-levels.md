# Match analytics

Preset: `levels`

## Level distinctness: 11v11 CPU vs CPU, same level both sides (10 min x 3 seeds from 1)

No two levels play an identical match.

Distinguishable signature metrics (|legendary - amateur| >= 2 standard errors of the seed-to-seed noise): **14 of 24**.

Adjacent levels, signature metrics that differ by >= 2 standard errors of the two levels' seed noise: amateur -> semi_pro: **13**, semi_pro -> professional: **8**, professional -> world_class: **6**, world_class -> legendary: **4**.

| metric | amateur | semi_pro | professional | world_class | legendary | trend | top - bottom | seed SD | z | distinct | adjacent-step z |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|---|
| def.tackle_attempts_per_10min | 2.50 | 12.83 | 19.67 | 18.47 | 25.83 | non-monotone | +23.33 | 3.89 | +7.3 | **yes** | **+3.7** / **+2.1** / -0.3 / +1.9 |
| def.tackles_won_per_10min | 2.00 | 7.83 | 10.83 | 11.32 | 16 | increasing | +14.00 | 3.17 | +5.4 | **yes** | **+2.2** / +1.0 / +0.2 / +1.6 |
| def.interceptions_per_10min | 22.99 | 29.33 | 37.17 | 32.28 | 33.83 | non-monotone | +10.84 | 3.77 | +3.5 | **yes** | **+3.8** / **+2.4** / -1.1 / +0.4 |
| press.closing_down_mean_s | 0.46 | 0.36 | 0.28 | 0.31 | 0.26 | non-monotone | -0.20 | 0.05 | -4.6 | **yes** | -1.6 / -1.6 / +1.4 / **-2.1** |
| press.closing_down_median_s | 0.14 | 0.03 | 0.01 | 0.03 | 0.01 | non-monotone | -0.13 | 0.03 | -4.7 | **yes** | **-2.8** / -1.2 / +0.9 / -1.0 |
| press.closing_down_unpressed_pct | 56.79 | 53.37 | 49.79 | 55.62 | 58.27 | non-monotone | +1.48 | 3.72 | +0.5 | no | -1.0 / -1.2 / **+2.3** / +0.9 |
| press.pressure_share_pct | 30.96 | 27.97 | 32.62 | 23.87 | 25.85 | non-monotone | -5.11 | 1.81 | -3.4 | **yes** | **-2.3** / **+2.6** / **-4.8** / +1.3 |
| pass.attempts_per_10min | 130.0 | 154.3 | 163.3 | 166.1 | 180.8 | increasing | +50.88 | 13.16 | +4.7 | **yes** | **+4.2** / +1.4 / +0.2 / +1.0 |
| pass.through_share_pct | 21.29 | 40.07 | 35.55 | 32.44 | 33.12 | non-monotone | +11.83 | 2.62 | +5.5 | **yes** | **+9.5** / -1.5 / -1.3 / +0.5 |
| pass.lofted_share_pct | 14.97 | 24.49 | 24.97 | 25.19 | 24.13 | non-monotone | +9.16 | 3.31 | +3.4 | **yes** | **+4.3** / +0.1 / +0.1 / -0.4 |
| pass.switch_share_pct | 0.13 | 0.43 | 0.29 | 0.91 | 0.57 | non-monotone | +0.44 | 0.30 | +1.8 | no | +1.2 / -0.6 / **+7.8** / -1.2 |
| pass.forward_share_pct | 72.25 | 68.31 | 62.54 | 61.87 | 60.44 | decreasing | -11.81 | 3.39 | -4.3 | **yes** | -1.3 / **-2.7** / -0.3 / -0.6 |
| pass.mean_length_m | 15.33 | 16.18 | 15.44 | 16.28 | 15.68 | non-monotone | +0.35 | 0.38 | +1.1 | no | **+2.8** / **-2.8** / **+2.2** / -1.7 |
| pass.completion_pct | 78.72 | 77.00 | 74.21 | 75.65 | 77.42 | non-monotone | -1.30 | 2.56 | -0.6 | no | -1.5 / -1.2 / +0.5 / +0.9 |
| shot.per_10min | 7.83 | 6.50 | 7.83 | 6.16 | 5.33 | non-monotone | -2.50 | 2.10 | -1.5 | no | -0.9 / +1.1 / -0.8 / -0.4 |
| shot.sot_pct | 43.96 | 40.05 | 45 | 44.95 | 58.93 | non-monotone | +14.96 | 16.23 | +1.1 | no | -0.3 / +0.3 / -0.0 / +1.1 |
| shot.xg_per_shot | 0.18 | 0.23 | 0.21 | 0.18 | 0.18 | non-monotone | -0.00 | 0.06 | -0.1 | no | +0.8 / -0.4 / -0.8 / -0.1 |
| shot.goals_per_shot | 0.16 | 0.29 | 0.15 | 0.09 | 0.26 | non-monotone | +0.10 | 0.07 | +1.8 | no | **+3.1** / **-2.3** / -0.8 / **+2.8** |
| punish.high_turnovers_won_per_10min | 5.50 | 9.67 | 14.33 | 8.49 | 13.33 | non-monotone | +7.83 | 2.63 | +3.7 | **yes** | +1.8 / **+2.1** / **-2.6** / **+2.0** |
| punish.shot_pct_of_high_turnovers | 39.22 | 17.73 | 24.66 | 8.93 | 10.79 | non-monotone | -28.43 | 7.87 | -4.4 | **yes** | **-3.4** / +0.8 / **-2.0** / +0.4 |
| trans.counterpress_pct | 35.24 | 53.32 | 62.53 | 58.45 | 66.96 | non-monotone | +31.72 | 5.41 | +7.2 | **yes** | **+3.2** / **+3.8** / -1.0 / **+2.1** |
| ref.fouls_per_10min | 1.00 | 1.17 | 1 | 1.17 | 1.83 | non-monotone | +0.83 | 0.63 | +1.6 | no | +0.4 / -0.4 / +0.3 / +1.1 |
| contact.episodes_per_10min | 102.3 | 137.3 | 133.3 | 152.1 | 164 | non-monotone | +61.70 | 17.77 | +4.3 | **yes** | **+2.3** / -0.2 / +1.4 / +1.0 |
| match.goals | 1.33 | 1.83 | 1.17 | 0.83 | 1.17 | non-monotone | -0.17 | 0.76 | -0.3 | no | +0.7 / -1.0 / -0.6 / +0.5 |

## Level distinctness: 5v5 CPU vs CPU, same level both sides (10 min x 3 seeds from 1)

No two levels play an identical match.

Distinguishable signature metrics (|legendary - amateur| >= 2 standard errors of the seed-to-seed noise): **18 of 24**.

Adjacent levels, signature metrics that differ by >= 2 standard errors of the two levels' seed noise: amateur -> semi_pro: **10**, semi_pro -> professional: **7**, professional -> world_class: **9**, world_class -> legendary: **4**.

| metric | amateur | semi_pro | professional | world_class | legendary | trend | top - bottom | seed SD | z | distinct | adjacent-step z |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|---|
| def.tackle_attempts_per_10min | 4 | 25.30 | 31.50 | 40.99 | 46.74 | increasing | +42.74 | 3.91 | +13.4 | **yes** | **+12.0** / **+3.3** / **+3.0** / +1.2 |
| def.tackles_won_per_10min | 2.67 | 9.82 | 16.33 | 27.83 | 29.44 | increasing | +26.77 | 3.95 | +8.3 | **yes** | **+3.8** / **+3.2** / **+2.8** / +0.3 |
| def.interceptions_per_10min | 16.50 | 20.47 | 22.17 | 17.99 | 23.12 | non-monotone | +6.62 | 2.59 | +3.1 | **yes** | +2.0 / +1.0 / **-2.1** / +2.0 |
| press.closing_down_mean_s | 0.39 | 0.34 | 0.32 | 0.33 | 0.30 | non-monotone | -0.09 | 0.04 | -2.8 | **yes** | -1.2 / -0.9 / +0.3 / -1.1 |
| press.closing_down_median_s | 0.16 | 0.14 | 0.08 | 0.07 | 0.05 | decreasing | -0.12 | 0.03 | -4.9 | **yes** | -1.2 / **-4.4** / -0.3 / -0.7 |
| press.closing_down_unpressed_pct | 41.33 | 42.91 | 39.85 | 44.12 | 44.43 | non-monotone | +3.10 | 2.83 | +1.3 | no | +0.5 / -1.2 / **+2.1** / +0.2 |
| press.pressure_share_pct | 37.32 | 39.15 | 35.60 | 32.36 | 35.01 | non-monotone | -2.31 | 3.43 | -0.8 | no | +0.5 / -1.0 / -1.3 / +1.7 |
| pass.attempts_per_10min | 133 | 173.1 | 181.0 | 197.6 | 214.9 | increasing | +81.92 | 6.61 | +15.2 | **yes** | **+6.3** / +1.5 / **+2.9** / **+3.5** |
| pass.through_share_pct | 18.93 | 34.96 | 39.09 | 36.63 | 36.12 | non-monotone | +17.19 | 2.54 | +8.3 | **yes** | **+8.0** / +1.8 / -1.0 / -0.2 |
| pass.lofted_share_pct | 9.77 | 10.66 | 12.61 | 8.28 | 9.04 | non-monotone | -0.74 | 1.76 | -0.5 | no | +0.5 / +1.1 / **-3.6** / +0.7 |
| pass.switch_share_pct | 2.63 | 1.55 | 2.97 | 1.04 | 1.63 | non-monotone | -1.00 | 0.74 | -1.7 | no | -1.6 / **+2.2** / **-2.9** / +1.7 |
| pass.forward_share_pct | 58.71 | 54.20 | 54.82 | 54.69 | 51.00 | non-monotone | -7.72 | 1.79 | -5.3 | **yes** | **-2.3** / +0.5 / -0.1 / **-3.2** |
| pass.mean_length_m | 12.53 | 11.72 | 12.05 | 11.55 | 11.06 | non-monotone | -1.47 | 0.39 | -4.7 | **yes** | -1.8 / +1.4 / **-2.8** / **-4.3** |
| pass.completion_pct | 84.12 | 84.47 | 84.55 | 88.25 | 86.57 | non-monotone | +2.44 | 1.73 | +1.7 | no | +0.2 / +0.1 / **+3.2** / -1.3 |
| shot.per_10min | 18.67 | 18.81 | 18.33 | 13.16 | 9.31 | non-monotone | -9.35 | 3.27 | -3.5 | **yes** | +0.1 / -0.3 / -1.5 / -1.0 |
| shot.sot_pct | 36.11 | 47.94 | 51.32 | 60.86 | 76.59 | increasing | +40.48 | 6.59 | +7.5 | **yes** | **+2.1** / +0.5 / +1.9 / **+3.0** |
| shot.xg_per_shot | 0.16 | 0.23 | 0.22 | 0.22 | 0.25 | non-monotone | +0.08 | 0.02 | +4.8 | **yes** | **+3.0** / -0.5 / +0.1 / +1.8 |
| shot.goals_per_shot | 0.09 | 0.27 | 0.14 | 0.21 | 0.38 | non-monotone | +0.28 | 0.09 | +3.9 | **yes** | **+7.0** / **-3.0** / +1.1 / +1.6 |
| punish.high_turnovers_won_per_10min | 7.67 | 9.82 | 11.50 | 13.16 | 12.81 | non-monotone | +5.14 | 2.54 | +2.5 | **yes** | +1.3 / +1.2 / +0.7 / -0.1 |
| punish.shot_pct_of_high_turnovers | 60.42 | 64.07 | 38.05 | 42.73 | 24.87 | non-monotone | -35.54 | 13.02 | -3.3 | **yes** | +0.3 / **-2.8** / +0.5 / -1.9 |
| trans.counterpress_pct | 32.23 | 47.06 | 52.79 | 56.11 | 60.90 | increasing | +28.67 | 6.66 | +5.3 | **yes** | **+2.7** / +1.8 / +0.6 / +0.8 |
| ref.fouls_per_10min | 0.33 | 0.17 | 1.00 | 1.67 | 2.66 | non-monotone | +2.33 | 0.84 | +3.4 | **yes** | -0.7 / +1.6 / +0.9 / +1.1 |
| contact.episodes_per_10min | 112 | 116.8 | 132.3 | 144.3 | 158.3 | increasing | +46.34 | 15.59 | +3.6 | **yes** | +0.4 / +1.1 / +1.2 / +1.0 |
| match.goals | 2 | 5 | 2.67 | 2.67 | 3.50 | non-monotone | +1.50 | 1.34 | +1.4 | no | **+4.6** / **-2.5** / +0.0 / +0.6 |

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
| 5v5_world_class_vs_world_class_10min_3x1 | 10.33 / 16 **high** | 55.32 **high** / 66.40 **high** | 1.33 / 2 | 0.33 / 0.33 | 0 / 0 | 88.34 / 88.17 |
| 5v5_legendary_vs_legendary_10min_3x1 | 8.67 / 10 | 78.04 **high** / 75.14 **high** | 2.67 **high** / 2.67 **high** | 0 **low** / 0.33 | 0 / 0 | 86.06 / 87.07 |
| 11v11_amateur_vs_amateur_10min_3x1 | 7.33 **high** / 8.33 **high** | 47.78 / 40.15 **low** | 1.33 / 0.67 | 0.33 / 0.33 | 0 / 0 | 80.40 / 77.03 **low** |
| 11v11_semi_pro_vs_semi_pro_10min_3x1 | 6.33 / 6.67 | 43.92 **low** / 36.19 **low** | 2 / 0.33 | 0.33 / 0 **low** | 0 / 0 | 77.76 **low** / 76.24 **low** |
| 11v11_professional_vs_professional_10min_3x1 | 8.67 **high** / 7 | 44.44 **low** / 45.56 | 1.67 / 0.33 | 0 **low** / 0 **low** | 0 / 0 | 74.77 **low** / 73.64 **low** |
| 11v11_world_class_vs_world_class_10min_3x1 | 5.67 / 6.67 | 24.07 **low** / 65.83 **high** | 1 / 1.33 | 0 **low** / 0.33 | 0 / 0 | 74.93 **low** / 76.37 **low** |
| 11v11_legendary_vs_legendary_10min_3x1 | 4.33 / 6.33 | 55.95 **high** / 61.90 **high** | 1.33 / 2.33 **high** | 0.67 **high** / 0 **low** | 0 / 0 | 75.94 **low** / 78.89 |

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
| 1 | `b60a692fbbc09b48` | |
| 2 | `91e772230b7ae737` | |
| 3 | `57a0fe053073e29e` | |

Match meta (mean over seeds): goals_total = 5.33, open_play_minutes = 10.00, open_play_pct_of_ticks = 93.27, shots_total = 26.33, ticks_simulated = 38620

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 2 | **1.67** |
| goals | 1.33 | 4 | **2.67** |
| offsides | 0.67 | 0.67 | **0.67** |
| passes_completed_pct | 89.99 | 89.04 | **89.51** |
| possession_pct | 49.67 | 50.33 | **50** |
| shots | 10.33 | 16 | **13.17** |
| shots_on_target | 5.67 | 11 | **8.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 10.33 | 16 | **13.17** |
| goals_per_shot | 0.15 | 0.26 | **0.21** |
| mean_distance_m | 9.60 | 9.83 | **9.71** |
| outside_box_pct | 17.86 | 22.75 | **20.30** |
| penalties | 0 | 0 | **0** |
| per_10min | 10.33 | 15.99 | **13.16** |
| sot_pct | 55.32 | 66.40 | **60.86** |
| xg | 2.28 | 3.51 | **2.90** |
| xg_per_10min | 2.28 | 3.51 | **2.90** |
| xg_per_shot | 0.22 | 0.22 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 193.9 | 201.3 | **197.6** |
| clearances_per_10min | 3.67 | 4.67 | **4.17** |
| completion.ground_pct | 94.59 | 93.83 | **94.21** |
| completion.lofted_pct | 51.55 | 38.61 | **45.08** |
| completion.switch_pct | 44.44 | 91.67 | **68.06** |
| completion.through_pct | 87.10 | 90.69 | **88.90** |
| completion_pct | 88.34 | 88.17 | **88.25** |
| forward_share_pct | 55.23 | 54.15 | **54.69** |
| ground_share_pct | 55.86 | 54.34 | **55.10** |
| intercepted_pct | 9.48 | 8.71 | **9.10** |
| lofted_share_pct | 8.24 | 8.32 | **8.28** |
| mean_length_m | 11.56 | 11.54 | **11.55** |
| restart_passes_per_10min | 15.33 | 12.33 | **13.83** |
| switch_share_pct | 1.06 | 1.02 | **1.04** |
| through_share_pct | 35.91 | 37.35 | **36.63** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 14.66 | 15.33 | **15.00** |
| interceptions_per_10min | 17.66 | 18.33 | **17.99** |
| tackle_attempts_per_10min | 37.99 | 43.99 | **40.99** |
| tackle_success_pct | 64.15 | 70.61 | **67.38** |
| tackles_won_per_10min | 24.33 | 31.33 | **27.83** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.31 | 0.36 | **0.33** |
| closing_down_median_s | 0.04 | 0.09 | **0.07** |
| closing_down_unpressed_pct | 42.95 | 45.30 | **44.12** |
| pressure_share_pct | 35.14 | 29.58 | **32.36** |
| receptions_per_10min | 234.9 | 226.3 | **230.6** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 5.50 | 16.93 | **11.22** |
| goals_within_10s_per_10min | 1.00 | 1.33 | **1.17** |
| high_turnovers_won_per_10min | 17.00 | 9.33 | **13.16** |
| shot_pct_of_high_turnovers | 34 | 51.46 | **42.73** |
| shots_within_10s_per_10min | 5.00 | 4.67 | **4.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 0.33 | **0.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 2 | **1.67** |
| fouls.challenge_per_10min | 1.33 | 1.00 | **1.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.67 | **0.33** |
| fouls.impeding_per_10min | 0 | 0.33 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 2.00 | **1.67** |
| fouls_per_yellow | 3 | 4 | **3.50** |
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
| carrier_episodes_per_10min | 21.99 | 25.66 | **23.83** |
| controlled_player_episodes_per_10min | 98.64 | 98.64 | **98.64** |
| episodes_per_10min | 144.3 | 144.3 | **144.3** |
| initiated_per_10min | 75.31 | 68.98 | **72.15** |
| off_ball_episodes_per_10min | 96.64 | 96.64 | **96.64** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 54.03 | 58.33 | **56.18** |
| catches | 5.67 | 3.33 | **4.50** |
| claims_non_save | 0.33 | 0.33 | **0.33** |
| dive.count | 12.33 | 7 | **9.67** |
| dive.down_max_ticks | 47.67 | 38.67 | **43.17** |
| dive.down_mean_ticks | 19.32 | 21.50 | **20.41** |
| dive.duration_max_ticks | 69.67 | 56 | **62.83** |
| dive.duration_mean_ticks | 31.44 | 31.72 | **31.58** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 17.41 | 4.76 | **11.09** |
| dive.live_ball_down.airborne_ticks_per_10min | 139.0 | 70.65 | **104.8** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 156.3 | 72.99 | **114.6** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 23.33 | 11.33 | **17.33** |
| dive.live_ball_down_ticks | 179.7 | 84.33 | **132** |
| dive.live_ball_down_ticks_per_10min | 179.6 | 84.32 | **132.0** |
| dive.per_10min | 12.33 | 7.00 | **9.66** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 64.14 | 61.27 | **62.70** |
| excursion_mean_s | 0 | 0.06 | **0.03** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 6 | 3.67 | **4.83** |
| goals_conceded | 4 | 1.33 | **2.67** |
| goals_conceded_gk_gt3m_off_line | 2.67 | 1 | **1.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.03 | 1.79 | **1.91** |
| hands.hold_mean_s | 1.65 | 1.66 | **1.66** |
| hands.holds | 5.67 | 3.33 | **4.50** |
| line_dist_at_conceded_shot_mean_m | 3.16 | 2.12 | **2.64** |
| line_dist_max_m | 5.44 | 5.19 | **5.32** |
| line_dist_mean_m | 3.05 | 3.08 | **3.06** |
| parries | 4.33 | 1.67 | **3** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0 | 0.01 | **0.00** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0 | 0.33 | **0.17** |
| rush_per_10min | 0 | 0.33 | **0.17** |
| saves | 10.33 | 5.67 | **8** |
| tips_over | 0.33 | 0.67 | **0.50** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 6.34 | 6.70 | **6.52** |
| attacking.anchor_dist_m.forward | 13.45 | 13.45 | **13.45** |
| attacking.anchor_dist_m.goalkeeper | 1.19 | 1.12 | **1.15** |
| attacking.anchor_dist_m.midfielder | 14.81 | 15.55 | **15.18** |
| attacking.anchor_dist_shape_m.defender | 6.42 | 6.83 | **6.62** |
| attacking.anchor_dist_shape_m.forward | 9.56 | 9.71 | **9.63** |
| attacking.anchor_dist_shape_m.midfielder | 9.71 | 10.64 | **10.17** |
| attacking.bbox_area_m2 | 332.7 | 333.3 | **333.0** |
| attacking.bbox_depth_m | 20.99 | 21.02 | **21.01** |
| attacking.bbox_width_m | 15.46 | 15.47 | **15.46** |
| attacking.length_m | 20.99 | 21.02 | **21.01** |
| attacking.nearest_mate_mean_m | 10.51 | 10.52 | **10.52** |
| attacking.nearest_mate_p10_m | 3.54 | 3.35 | **3.44** |
| attacking.pct_of_open_play | 50.53 | 49.47 | **50** |
| attacking.stretch_m | 9.64 | 9.69 | **9.67** |
| attacking.width_m | 15.46 | 15.47 | **15.46** |
| defending.anchor_dist_m.defender | 7.20 | 6.74 | **6.97** |
| defending.anchor_dist_m.forward | 15.55 | 15.30 | **15.42** |
| defending.anchor_dist_m.goalkeeper | 1.39 | 1.30 | **1.34** |
| defending.anchor_dist_m.midfielder | 14.01 | 13.98 | **14.00** |
| defending.anchor_dist_shape_m.defender | 8.19 | 8.12 | **8.15** |
| defending.anchor_dist_shape_m.forward | 10.29 | 9.49 | **9.89** |
| defending.anchor_dist_shape_m.midfielder | 9.10 | 9.27 | **9.19** |
| defending.bbox_area_m2 | 256.8 | 285.8 | **271.3** |
| defending.bbox_depth_m | 16.58 | 17.46 | **17.02** |
| defending.bbox_width_m | 15.26 | 16.09 | **15.67** |
| defending.length_m | 16.58 | 17.46 | **17.02** |
| defending.line_x_std_m | 5.61 | 5.47 | **5.54** |
| defending.line_x_variance_m2 | 51.48 | 50.65 | **51.06** |
| defending.nearest_mate_mean_m | 9.29 | 9.96 | **9.63** |
| defending.nearest_mate_p10_m | 3.41 | 3.92 | **3.66** |
| defending.pct_of_open_play | 49.47 | 50.53 | **50** |
| defending.pct_outfield_behind_ball | 66.40 | 70.21 | **68.30** |
| defending.stretch_m | 8.37 | 8.81 | **8.59** |
| defending.swarm2_pct | 2.67 | 1.36 | **2.01** |
| defending.swarm3_pct | 0.08 | 0.05 | **0.06** |
| defending.width_m | 15.26 | 16.09 | **15.67** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 43.32 | 40.32 | **41.82** |
| counterpress_pct | 52.31 | 59.91 | **56.11** |
| forward_recovery_speed_mps_0_5s | 6.40 | 6.28 | **6.34** |
| forward_sprint_share_0_5s | 58.79 | 56.44 | **57.62** |
| forward_sprint_share_0_5s_7mps | 48.01 | 45.47 | **46.74** |
| forwards_staying_high_mean | 0.87 | 0.73 | **0.80** |
| in_shape_at_turnover_pct | 58.06 | 63.45 | **60.75** |
| mid_recovery_speed_mps_0_5s | 6.25 | 6.21 | **6.23** |
| mid_sprint_share_0_5s | 57.87 | 55.92 | **56.89** |
| mid_sprint_share_0_5s_7mps | 48.80 | 46.81 | **47.80** |
| outfield_stamina_end_permille | 904.1 | 965.4 | **934.8** |
| pct_outfield_behind_ball_at_3s | 60.97 | 69.77 | **65.37** |
| pct_outfield_behind_ball_at_6s | 65.96 | 77.78 | **71.87** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 19.34 | 14.15 | **16.75** |
| time_to_shape_s | 0.59 | 0.49 | **0.54** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 29.39 | 24.06 | **26.72** |
| time_to_shape_static_s | 0.56 | 0.49 | **0.53** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.15 | 22.10 | **21.63** |
| cluster_pct | 5.55 | 6.16 | **5.86** |
| depth_m | 22.46 | 22.12 | **22.29** |
| forward_options_mean | 0.23 | 0.22 | **0.23** |
| nearest_option_dist_m | 12.22 | 12.38 | **12.30** |
| open_options_mean | 1.21 | 1.07 | **1.14** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 65.21 | 64.95 | **65.08** |
| passes_completed_tracked | 167 | 173 | **170** |
| release_pass_completed_pct | 62.64 | 73.91 | **68.27** |
| releases_per_10min | 25.66 | 19.33 | **22.49** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 5.66 | 4.67 | **5.17** |
| ticks_with_le1_option_pct | 59.89 | 66.32 | **63.11** |
| width_m | 14.91 | 14.88 | **14.89** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 14.41 | 14.52 | **14.47** |
| accel_gt10_pct | 49.01 | 49.19 | **49.10** |
| accel_mean_mps2 | 14.25 | 14.40 | **14.33** |
| class_time_pct.0 | 12.85 | 12.62 | **12.74** |
| class_time_pct.1 | 8.16 | 7.81 | **7.98** |
| class_time_pct.2 | 63.04 | 62.51 | **62.77** |
| class_time_pct.3 | 15.95 | 17.06 | **16.51** |
| dspeed_max_mps_per_tick | 6.06 | 6.41 | **6.24** |
| heading_change_p95_deg_per_tick_gt3mps | 5.10 | 5.16 | **5.13** |
| heading_change_pct.0_10 | 97.36 | 97.24 | **97.30** |
| heading_change_pct.10_45 | 2.63 | 2.75 | **2.69** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 15.81 | 15.79 | **15.80** |
| lateral_accel_mean_mps2 | 9.54 | 9.69 | **9.61** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 111.5 | 113.0 | **112.2** |
| side_flips_by_class.0_share_pct | 39.29 | 40.30 | **39.80** |
| side_flips_by_class.1_per_player_min | 40.07 | 34.11 | **37.09** |
| side_flips_by_class.1_share_pct | 8.98 | 7.53 | **8.25** |
| side_flips_by_class.2_per_player_min | 25.16 | 24.17 | **24.67** |
| side_flips_by_class.2_share_pct | 43.54 | 42.62 | **43.08** |
| side_flips_by_class.3_per_player_min | 18.74 | 19.69 | **19.21** |
| side_flips_by_class.3_share_pct | 8.19 | 9.54 | **8.87** |
| side_flips_cause.desired_per_player_min | 15.64 | 15.63 | **15.64** |
| side_flips_cause.filter_per_player_min | 16.49 | 15.71 | **16.10** |
| side_flips_cause.limiter_per_player_min | 1.88 | 1.67 | **1.78** |
| side_flips_cause.sampler_per_player_min | 2.44 | 2.38 | **2.41** |
| side_flips_per_player_min | 36.45 | 35.40 | **35.92** |
| side_flips_schmitt_per_player_min | 47.50 | 46.16 | **46.83** |
| side_flips_speed_ge3_per_player_min | 45.94 | 44.80 | **45.37** |
| side_flips_speed_lt3_per_player_min | 15.94 | 15.47 | **15.70** |
| speed_oscillation_pct | 5.92 | 5.85 | **5.88** |
| turn_rate_mean_deg_per_s | 120.5 | 121.8 | **121.2** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.07 | 0.07 | **0.07** |
| any.events_per_min | 0.10 | 0.10 | **0.10** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.03 | 0.03 | **0.03** |
| any.ticks_per_min | 0.20 | 0.20 | **0.20** |
| correction_vel_corrected_p50_mps | 0.35 | 0.34 | **0.34** |
| correction_vel_corrected_p99_mps | 12.62 | 12.35 | **12.49** |
| correction_vel_corrected_pct | 0.14 | 0.14 | **0.14** |
| correction_vel_max_mps | 13.76 | 12.49 | **13.13** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.09 | 0.08 | **0.08** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.03 | 0.03 | **0.03** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.10 | 0.10 | **0.10** |
| teammate.depth_max_m | 0 | 0.07 | **0.04** |
| teammate.depth_mean_m | 0 | 0.07 | **0.04** |
| teammate.events_per_min | 0 | 0.07 | **0.03** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.03 | **0.02** |
| teammate.ticks_per_min | 0 | 0.20 | **0.10** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 5 | 5 | **5** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.41 | 7.41 | **7.41** |
| depth.mean_cm | 11.05 | 11.05 | **11.05** |
| depth.onset_closing_speed_mean_mps | 1.66 | 1.66 | **1.66** |
| depth.onset_closing_speed_shallow_mean_mps | 1.66 | 1.66 | **1.66** |
| depth.restart_onset_episodes_per_10min | 0.33 | 0.33 | **0.33** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 37.94 | 37.18 | **37.56** |
| dual_chaser_pct_of_loose | 23.72 | 20.89 | **22.30** |
| dual_chaser_ticks_per_min | 463.1 | 408.0 | **435.5** |
| engagers3_pct_of_carrier_ticks | 1.02 | 0.36 | **0.69** |
| engagers3_ticks_per_min | 8.53 | 2.97 | **5.75** |
| mark_steal_per_defender_min | 0.21 | 0.18 | **0.20** |
| max_simultaneous_chasers | 4.67 | 4 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 12.33 | 10 | **11.17** |
| headers_clear | 1.33 | 0.67 | **1** |
| headers_pass | 7.67 | 6.33 | **7** |
| headers_shot | 3.33 | 3 | **3.17** |
| jumps_gk | 11.33 | 5.67 | **8.50** |
| jumps_outfield | 25.33 | 25.33 | **25.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 21.01 | 17.02 | 31-46 |
| width_m | 15.46 | 15.67 | 35-48 |
| stretch_m | 9.67 | 8.59 | 7-16 |
| nearest_mate_mean_m | 10.52 | 9.63 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.44 | 3.66 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 legendary vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `a68cd49c647300ad` | |
| 2 | `33aadbbe8b9d694a` | |
| 3 | `344580a39b8574c5` | |

Match meta (mean over seeds): goals_total = 7, open_play_minutes = 10.02, open_play_pct_of_ticks = 92.31, shots_total = 18.67, ticks_simulated = 39101.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 2.67 | 2.67 | **2.67** |
| goals | 3 | 4 | **3.50** |
| offsides | 0.67 | 0.33 | **0.50** |
| passes_completed_pct | 87.80 | 87.48 | **87.64** |
| possession_pct | 48.85 | 51.15 | **50** |
| shots | 8.67 | 10 | **9.33** |
| shots_on_target | 7 | 7.33 | **7.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 8.67 | 10 | **9.33** |
| goals_per_shot | 0.33 | 0.42 | **0.38** |
| mean_distance_m | 9.38 | 9.14 | **9.26** |
| outside_box_pct | 3.70 | 5.13 | **4.42** |
| penalties | 0.33 | 0.33 | **0.33** |
| per_10min | 8.65 | 9.98 | **9.31** |
| sot_pct | 78.04 | 75.14 | **76.59** |
| xg | 2.15 | 2.56 | **2.36** |
| xg_per_10min | 2.15 | 2.55 | **2.35** |
| xg_per_shot | 0.24 | 0.25 | **0.25** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 210.6 | 219.3 | **214.9** |
| clearances_per_10min | 5.32 | 4.99 | **5.16** |
| completion.ground_pct | 95.02 | 94.37 | **94.70** |
| completion.lofted_pct | 40.19 | 44.24 | **42.22** |
| completion.switch_pct | 52.38 | 83.33 | **67.86** |
| completion.through_pct | 85.42 | 85.83 | **85.63** |
| completion_pct | 86.06 | 87.07 | **86.57** |
| forward_share_pct | 51.98 | 50.02 | **51.00** |
| ground_share_pct | 54.04 | 55.64 | **54.84** |
| intercepted_pct | 11.73 | 9.92 | **10.82** |
| lofted_share_pct | 10.09 | 7.98 | **9.04** |
| mean_length_m | 11.10 | 11.02 | **11.06** |
| restart_passes_per_10min | 13.31 | 12.31 | **12.81** |
| switch_share_pct | 2.36 | 0.90 | **1.63** |
| through_share_pct | 35.87 | 36.38 | **36.12** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 21.96 | 21.96 | **21.96** |
| interceptions_per_10min | 21.62 | 24.62 | **23.12** |
| tackle_attempts_per_10min | 49.90 | 43.58 | **46.74** |
| tackle_success_pct | 62.66 | 64.30 | **63.48** |
| tackles_won_per_10min | 30.61 | 28.27 | **29.44** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.30 | 0.29 | **0.30** |
| closing_down_median_s | 0.06 | 0.03 | **0.05** |
| closing_down_unpressed_pct | 44.16 | 44.70 | **44.43** |
| pressure_share_pct | 34.79 | 35.23 | **35.01** |
| receptions_per_10min | 252.2 | 243.2 | **247.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 9.70 | 17.58 | **13.64** |
| goals_within_10s_per_10min | 1.33 | 2.33 | **1.83** |
| high_turnovers_won_per_10min | 10.31 | 15.30 | **12.81** |
| shot_pct_of_high_turnovers | 20.20 | 29.55 | **24.87** |
| shots_within_10s_per_10min | 2.99 | 4.66 | **3.82** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 2.33 | 1 | **1.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 2.67 | 2.67 | **2.67** |
| fouls.challenge_per_10min | 2.33 | 1.66 | **2.00** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.67 | **0.33** |
| fouls.impeding_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 2.66 | 2.66 | **2.66** |
| fouls_per_yellow | NaN | 3 | **3** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.33 | 0.33 | **0.33** |
| penalties_conceded | 0.33 | 0.33 | **0.33** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0.33 | **0.17** |
| yellow_cards_per_10min | 0 | 0.33 | **0.17** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 28.60 | 31.60 | **30.10** |
| controlled_player_episodes_per_10min | 107.4 | 110.8 | **109.1** |
| episodes_per_10min | 158.3 | 158.3 | **158.3** |
| initiated_per_10min | 89.16 | 69.18 | **79.17** |
| off_ball_episodes_per_10min | 98.13 | 98.13 | **98.13** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 42.22 | 72.38 | **57.30** |
| catches | 1.67 | 3 | **2.33** |
| claims_non_save | 1 | 1 | **1** |
| dive.count | 6.67 | 7.33 | **7** |
| dive.down_max_ticks | 29.67 | 32.67 | **31.17** |
| dive.down_mean_ticks | 17.12 | 19.89 | **18.51** |
| dive.duration_max_ticks | 39 | 40.67 | **39.83** |
| dive.duration_mean_ticks | 23.70 | 27.10 | **25.40** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 26.19 | 30.43 | **28.31** |
| dive.live_ball_down.airborne_ticks_per_10min | 63.20 | 64.49 | **63.85** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 70.20 | 67.48 | **68.84** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 19.95 | 3.32 | **11.64** |
| dive.live_ball_down_ticks | 90.33 | 71 | **80.67** |
| dive.live_ball_down_ticks_per_10min | 90.15 | 70.81 | **80.48** |
| dive.per_10min | 6.65 | 7.32 | **6.98** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 50.68 | 58.81 | **54.75** |
| excursion_mean_s | 0.18 | 0.25 | **0.22** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 2.67 | 4 | **3.33** |
| goals_conceded | 4 | 3 | **3.50** |
| goals_conceded_gk_gt3m_off_line | 2 | 1.67 | **1.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.13 | 1.74 | **1.44** |
| hands.hold_mean_s | 1.43 | 1.37 | **1.40** |
| hands.holds | 2 | 3.67 | **2.83** |
| line_dist_at_conceded_shot_mean_m | 2.85 | 3.60 | **3.23** |
| line_dist_max_m | 5.74 | 5.59 | **5.66** |
| line_dist_mean_m | 3.10 | 3.10 | **3.10** |
| parries | 1.67 | 1.67 | **1.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.06 | 0.04 | **0.05** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.33 | 0.67 | **0.50** |
| rush_per_10min | 0.33 | 0.66 | **0.50** |
| saves | 3.33 | 4.67 | **4** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 5.81 | 5.75 | **5.78** |
| attacking.anchor_dist_m.forward | 13.62 | 12.75 | **13.19** |
| attacking.anchor_dist_m.goalkeeper | 1.14 | 1.11 | **1.13** |
| attacking.anchor_dist_m.midfielder | 13.76 | 17.85 | **15.81** |
| attacking.anchor_dist_shape_m.defender | 6.21 | 6.20 | **6.21** |
| attacking.anchor_dist_shape_m.forward | 9.75 | 9.70 | **9.73** |
| attacking.anchor_dist_shape_m.midfielder | 9.04 | 14.24 | **11.64** |
| attacking.bbox_area_m2 | 326.9 | 334.1 | **330.5** |
| attacking.bbox_depth_m | 20.13 | 20.79 | **20.46** |
| attacking.bbox_width_m | 15.72 | 15.35 | **15.54** |
| attacking.length_m | 20.13 | 20.79 | **20.46** |
| attacking.nearest_mate_mean_m | 10.41 | 10.46 | **10.44** |
| attacking.nearest_mate_p10_m | 3.29 | 3.34 | **3.32** |
| attacking.pct_of_open_play | 49.65 | 50.35 | **50** |
| attacking.stretch_m | 9.47 | 9.55 | **9.51** |
| attacking.width_m | 15.72 | 15.35 | **15.54** |
| defending.anchor_dist_m.defender | 6.80 | 6.50 | **6.65** |
| defending.anchor_dist_m.forward | 15.41 | 14.65 | **15.03** |
| defending.anchor_dist_m.goalkeeper | 1.35 | 1.30 | **1.32** |
| defending.anchor_dist_m.midfielder | 12.43 | 16.22 | **14.33** |
| defending.anchor_dist_shape_m.defender | 8.40 | 8.01 | **8.21** |
| defending.anchor_dist_shape_m.forward | 10.35 | 10.03 | **10.19** |
| defending.anchor_dist_shape_m.midfielder | 8.03 | 12.47 | **10.25** |
| defending.bbox_area_m2 | 253.8 | 254.3 | **254.0** |
| defending.bbox_depth_m | 15.84 | 16.36 | **16.10** |
| defending.bbox_width_m | 15.77 | 15.16 | **15.46** |
| defending.length_m | 15.84 | 16.36 | **16.10** |
| defending.line_x_std_m | 5.02 | 5.38 | **5.20** |
| defending.line_x_variance_m2 | 41.66 | 46.24 | **43.95** |
| defending.nearest_mate_mean_m | 9.32 | 9.37 | **9.35** |
| defending.nearest_mate_p10_m | 3.22 | 3.29 | **3.26** |
| defending.pct_of_open_play | 50.35 | 49.65 | **50** |
| defending.pct_outfield_behind_ball | 65.97 | 68.44 | **67.21** |
| defending.stretch_m | 8.30 | 8.28 | **8.29** |
| defending.swarm2_pct | 4.12 | 2.99 | **3.56** |
| defending.swarm3_pct | 0.02 | 0.40 | **0.21** |
| defending.width_m | 15.77 | 15.16 | **15.46** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 45.25 | 46.57 | **45.91** |
| counterpress_pct | 61.06 | 60.74 | **60.90** |
| forward_recovery_speed_mps_0_5s | 6.50 | 6.41 | **6.45** |
| forward_sprint_share_0_5s | 59.56 | 58.89 | **59.23** |
| forward_sprint_share_0_5s_7mps | 49.08 | 48.48 | **48.78** |
| forwards_staying_high_mean | 0.81 | 0.81 | **0.81** |
| in_shape_at_turnover_pct | 45.64 | 51.02 | **48.33** |
| mid_recovery_speed_mps_0_5s | 6.32 | 6.41 | **6.36** |
| mid_sprint_share_0_5s | 58.97 | 60.01 | **59.49** |
| mid_sprint_share_0_5s_7mps | 49.24 | 51.34 | **50.29** |
| outfield_stamina_end_permille | 929.1 | 831.7 | **880.4** |
| pct_outfield_behind_ball_at_3s | 58.74 | 67.19 | **62.96** |
| pct_outfield_behind_ball_at_6s | 62.92 | 64.44 | **63.68** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 16.18 | 16.89 | **16.54** |
| time_to_shape_s | 0.62 | 0.57 | **0.59** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 22.87 | 24.81 | **23.84** |
| time_to_shape_static_s | 0.56 | 0.59 | **0.58** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.80 | 21.50 | **21.15** |
| cluster_pct | 6.38 | 5.24 | **5.81** |
| depth_m | 21.08 | 22.32 | **21.70** |
| forward_options_mean | 0.20 | 0.18 | **0.19** |
| nearest_option_dist_m | 12.19 | 12.58 | **12.39** |
| open_options_mean | 1.06 | 1.09 | **1.07** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 64.01 | 62.98 | **63.50** |
| passes_completed_tracked | 178.7 | 187.7 | **183.2** |
| release_pass_completed_pct | 50.82 | 59.85 | **55.33** |
| releases_per_10min | 22.29 | 27.28 | **24.78** |
| run_abandon_per_10min | 0 | 0.66 | **0.33** |
| runs_in_behind_per_10min | 4.99 | 5.99 | **5.49** |
| ticks_with_le1_option_pct | 65.84 | 65.39 | **65.61** |
| width_m | 15.10 | 15.03 | **15.06** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 14.75 | 14.87 | **14.81** |
| accel_gt10_pct | 50.21 | 50.17 | **50.19** |
| accel_mean_mps2 | 14.59 | 14.72 | **14.66** |
| class_time_pct.0 | 12.82 | 13.00 | **12.91** |
| class_time_pct.1 | 8.75 | 8.14 | **8.45** |
| class_time_pct.2 | 62.00 | 62.07 | **62.03** |
| class_time_pct.3 | 16.44 | 16.79 | **16.61** |
| dspeed_max_mps_per_tick | 6.37 | 6.36 | **6.37** |
| heading_change_p95_deg_per_tick_gt3mps | 5.14 | 5.25 | **5.20** |
| heading_change_pct.0_10 | 97.19 | 97.09 | **97.14** |
| heading_change_pct.10_45 | 2.80 | 2.90 | **2.85** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 17.06 | 16.84 | **16.95** |
| lateral_accel_mean_mps2 | 9.72 | 9.92 | **9.82** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 121.2 | 118.9 | **120.0** |
| side_flips_by_class.0_share_pct | 39.50 | 40.25 | **39.88** |
| side_flips_by_class.1_per_player_min | 43.15 | 41.51 | **42.33** |
| side_flips_by_class.1_share_pct | 9.60 | 8.79 | **9.20** |
| side_flips_by_class.2_per_player_min | 26.81 | 26.42 | **26.61** |
| side_flips_by_class.2_share_pct | 42.32 | 42.60 | **42.46** |
| side_flips_by_class.3_per_player_min | 20.49 | 19.11 | **19.80** |
| side_flips_by_class.3_share_pct | 8.58 | 8.36 | **8.47** |
| side_flips_cause.desired_per_player_min | 17.36 | 17.35 | **17.36** |
| side_flips_cause.filter_per_player_min | 16.85 | 16.46 | **16.65** |
| side_flips_cause.limiter_per_player_min | 2.04 | 1.71 | **1.88** |
| side_flips_cause.sampler_per_player_min | 3.02 | 2.90 | **2.96** |
| side_flips_per_player_min | 39.28 | 38.42 | **38.85** |
| side_flips_schmitt_per_player_min | 48.00 | 48.67 | **48.34** |
| side_flips_speed_ge3_per_player_min | 48.83 | 48.59 | **48.71** |
| side_flips_speed_lt3_per_player_min | 18.68 | 16.72 | **17.70** |
| speed_oscillation_pct | 6.09 | 6.03 | **6.06** |
| turn_rate_mean_deg_per_s | 123.5 | 125.8 | **124.7** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.15 | 0.15 | **0.15** |
| any.depth_mean_m | 0.15 | 0.15 | **0.15** |
| any.events_per_min | 0.10 | 0.10 | **0.10** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.10 | 0.10 | **0.10** |
| any.ticks_per_min | 0.10 | 0.10 | **0.10** |
| correction_vel_corrected_p50_mps | 0.36 | 0.38 | **0.37** |
| correction_vel_corrected_p99_mps | 12.44 | 12.78 | **12.61** |
| correction_vel_corrected_pct | 0.14 | 0.15 | **0.14** |
| correction_vel_max_mps | 12.96 | 14.67 | **13.81** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.09 | 0.09 | **0.09** |
| opponent.depth_max_m | 0 | 0 | **0** |
| opponent.depth_mean_m | 0 | 0 | **0** |
| opponent.events_per_min | 0 | 0 | **0** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0 | 0 | **0** |
| teammate.depth_max_m | 0.07 | 0.15 | **0.11** |
| teammate.depth_mean_m | 0.07 | 0.15 | **0.11** |
| teammate.events_per_min | 0.03 | 0.07 | **0.05** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.03 | 0.07 | **0.05** |
| teammate.ticks_per_min | 0.03 | 0.07 | **0.05** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 14.67 | 14.67 | **14.67** |
| depth.mean_cm | 22.00 | 22.00 | **22.00** |
| depth.restart_onset_episodes_per_10min | 1.00 | 1.00 | **1.00** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1.00 | 1.00 | **1.00** |
| depth.ticks_gt5cm_per_10min | 1.00 | 1.00 | **1.00** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 37.94 | 36.03 | **36.99** |
| dual_chaser_pct_of_loose | 22.70 | 23.67 | **23.19** |
| dual_chaser_ticks_per_min | 460.4 | 480.4 | **470.4** |
| engagers3_pct_of_carrier_ticks | 1.61 | 2.00 | **1.81** |
| engagers3_ticks_per_min | 12.90 | 15.37 | **14.14** |
| mark_steal_per_defender_min | 0.18 | 0.19 | **0.19** |
| max_simultaneous_chasers | 5 | 4.67 | **4.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 12 | 8.67 | **10.33** |
| headers_clear | 0.67 | 2.33 | **1.50** |
| headers_pass | 9.33 | 5.33 | **7.33** |
| headers_shot | 2 | 1 | **1.50** |
| jumps_gk | 3.33 | 3.33 | **3.33** |
| jumps_outfield | 25.33 | 21.67 | **23.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.46 | 16.10 | 31-46 |
| width_m | 15.54 | 15.46 | 35-48 |
| stretch_m | 9.51 | 8.29 | 7-16 |
| nearest_mate_mean_m | 10.44 | 9.35 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.32 | 3.26 | none published (in-possession mean near 9-10 m, estimate) |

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
| 1 | `bb7cfccf6ec3a554` | |
| 2 | `c277e6cf1e459594` | |
| 3 | `08e77cd9e1c6484a` | |

Match meta (mean over seeds): goals_total = 1.67, open_play_minutes = 10.02, open_play_pct_of_ticks = 96.95, shots_total = 12.33, ticks_simulated = 37195.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 1.33 | **1.17** |
| goals | 0.33 | 1.33 | **0.83** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 78.86 | 79.86 | **79.36** |
| possession_pct | 51.44 | 48.56 | **50** |
| shots | 5.67 | 6.67 | **6.17** |
| shots_on_target | 1.67 | 3.67 | **2.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5.67 | 6.67 | **6.17** |
| goals_per_shot | 0.04 | 0.14 | **0.09** |
| mean_distance_m | 14.30 | 12.16 | **13.23** |
| outside_box_pct | 0 | 7.50 | **3.75** |
| penalties | 0.33 | 0.33 | **0.33** |
| per_10min | 5.66 | 6.66 | **6.16** |
| sot_pct | 24.07 | 65.83 | **44.95** |
| xg | 1.12 | 1.37 | **1.24** |
| xg_per_10min | 1.12 | 1.37 | **1.24** |
| xg_per_shot | 0.17 | 0.20 | **0.18** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 156.4 | 175.7 | **166.1** |
| clearances_per_10min | 4.00 | 4.66 | **4.33** |
| completion.ground_pct | 93.12 | 90.09 | **91.60** |
| completion.lofted_pct | 28.52 | 30.09 | **29.31** |
| completion.switch_pct | 100 | 27.78 | **63.89** |
| completion.through_pct | 88.34 | 92.90 | **90.62** |
| completion_pct | 74.93 | 76.37 | **75.65** |
| forward_share_pct | 61.89 | 61.84 | **61.87** |
| ground_share_pct | 41.98 | 42.75 | **42.36** |
| intercepted_pct | 20.51 | 18.48 | **19.50** |
| lofted_share_pct | 25.65 | 24.74 | **25.19** |
| mean_length_m | 16.22 | 16.35 | **16.28** |
| restart_passes_per_10min | 8.98 | 5.99 | **7.49** |
| switch_share_pct | 0.60 | 1.22 | **0.91** |
| through_share_pct | 32.37 | 32.51 | **32.44** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 24.29 | 25.62 | **24.96** |
| interceptions_per_10min | 32.28 | 32.27 | **32.28** |
| tackle_attempts_per_10min | 15.31 | 21.64 | **18.47** |
| tackle_success_pct | 57.22 | 65.97 | **61.59** |
| tackles_won_per_10min | 8.65 | 13.98 | **11.32** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.29 | 0.34 | **0.31** |
| closing_down_median_s | 0.01 | 0.05 | **0.03** |
| closing_down_unpressed_pct | 56.54 | 54.71 | **55.62** |
| pressure_share_pct | 22.49 | 25.26 | **23.87** |
| receptions_per_10min | 188.4 | 169.7 | **179.0** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 0 | **0** |
| goals_within_10s_per_10min | 0 | 0 | **0** |
| high_turnovers_won_per_10min | 6.66 | 10.32 | **8.49** |
| shot_pct_of_high_turnovers | 0 | 17.86 | **8.93** |
| shots_within_10s_per_10min | 0 | 2.00 | **1.00** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 0.67 | **0.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 1.33 | **1.17** |
| fouls.challenge_per_10min | 1.00 | 0.33 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.67 | **0.33** |
| fouls.impeding_per_10min | 0 | 0.33 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.00 | 1.33 | **1.17** |
| fouls_per_yellow | NaN | 3 | **3** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.33 | 0.33 | **0.33** |
| penalties_conceded | 0.33 | 0.33 | **0.33** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0.33 | **0.17** |
| yellow_cards_per_10min | 0 | 0.33 | **0.17** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 17.97 | 11.99 | **14.98** |
| controlled_player_episodes_per_10min | 103.8 | 107.2 | **105.5** |
| episodes_per_10min | 152.1 | 152.1 | **152.1** |
| initiated_per_10min | 68.89 | 83.21 | **76.05** |
| off_ball_episodes_per_10min | 122.1 | 122.1 | **122.1** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 52.78 | 62.50 | **57.64** |
| catches | 1.67 | 0.67 | **1.17** |
| claims_non_save | 0.33 | 0.33 | **0.33** |
| dive.count | 4.33 | 2.67 | **3.50** |
| dive.down_max_ticks | 29.33 | 47 | **38.17** |
| dive.down_mean_ticks | 14.78 | 32.22 | **23.50** |
| dive.duration_max_ticks | 53.33 | 69.33 | **61.33** |
| dive.duration_mean_ticks | 34.39 | 44.64 | **39.51** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.67 | 0.33 | **0.50** |
| dive.in_goal_scored_pct | 16.67 | 11.11 | **13.89** |
| dive.live_ball_down.airborne_ticks_per_10min | 34.65 | 24.66 | **29.66** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 50.32 | 24.99 | **37.65** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 15.00 | 1.33 | **8.17** |
| dive.live_ball_down_ticks | 65.33 | 26.33 | **45.83** |
| dive.live_ball_down_ticks_per_10min | 65.31 | 26.32 | **45.82** |
| dive.per_10min | 4.33 | 2.66 | **3.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 69.83 | 82.89 | **76.36** |
| excursion_mean_s | 1.12 | 1.14 | **1.13** |
| excursions_gt1s_per_10min | 2.33 | 2.00 | **2.16** |
| gathers | 2 | 0.67 | **1.33** |
| goals_conceded | 1.33 | 0.33 | **0.83** |
| goals_conceded_gk_gt3m_off_line | 1 | 0.33 | **0.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.91 | 0.19 | **1.05** |
| hands.hold_mean_s | 1.29 | 0.26 | **0.78** |
| hands.holds | 2 | 1 | **1.50** |
| line_dist_at_conceded_shot_mean_m | 3.69 | 1.27 | **2.48** |
| line_dist_max_m | 7.63 | 7.86 | **7.74** |
| line_dist_mean_m | 4.49 | 4.60 | **4.55** |
| parries | 1 | 1 | **1** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.67 | 0.62 | **0.65** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 3.67 | 3.33 | **3.50** |
| rush_per_10min | 3.66 | 3.33 | **3.50** |
| saves | 3 | 1.67 | **2.33** |
| tips_over | 0.33 | 0 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.96 | 21.24 | **20.10** |
| attacking.anchor_dist_m.forward | 25.75 | 22.80 | **24.27** |
| attacking.anchor_dist_m.goalkeeper | 2.26 | 2.25 | **2.25** |
| attacking.anchor_dist_m.midfielder | 15.09 | 17.92 | **16.50** |
| attacking.anchor_dist_shape_m.defender | 15.53 | 16.10 | **15.81** |
| attacking.anchor_dist_shape_m.forward | 20.81 | 17.06 | **18.93** |
| attacking.anchor_dist_shape_m.midfielder | 8.88 | 11.89 | **10.38** |
| attacking.bbox_area_m2 | 1760.8 | 1846.0 | **1803.4** |
| attacking.bbox_depth_m | 39.44 | 39.65 | **39.55** |
| attacking.bbox_width_m | 43.56 | 45.17 | **44.36** |
| attacking.length_m | 39.44 | 39.65 | **39.55** |
| attacking.nearest_mate_mean_m | 11.66 | 12.00 | **11.83** |
| attacking.nearest_mate_p10_m | 5.80 | 5.76 | **5.78** |
| attacking.pct_of_open_play | 48.04 | 51.96 | **50** |
| attacking.stretch_m | 18.74 | 19.02 | **18.88** |
| attacking.width_m | 43.56 | 45.17 | **44.36** |
| defending.anchor_dist_m.defender | 17.43 | 19.19 | **18.31** |
| defending.anchor_dist_m.forward | 29.40 | 23.45 | **26.43** |
| defending.anchor_dist_m.goalkeeper | 2.50 | 2.50 | **2.50** |
| defending.anchor_dist_m.midfielder | 16.33 | 17.27 | **16.80** |
| defending.anchor_dist_shape_m.defender | 15.99 | 16.86 | **16.43** |
| defending.anchor_dist_shape_m.forward | 21.61 | 17.45 | **19.53** |
| defending.anchor_dist_shape_m.midfielder | 9.15 | 11.44 | **10.30** |
| defending.bbox_area_m2 | 1393.9 | 1446.5 | **1420.2** |
| defending.bbox_depth_m | 35.84 | 35.88 | **35.86** |
| defending.bbox_width_m | 37.46 | 38.68 | **38.07** |
| defending.length_m | 35.84 | 35.88 | **35.86** |
| defending.line_x_std_m | 5.02 | 5.46 | **5.24** |
| defending.line_x_variance_m2 | 45.19 | 49.57 | **47.38** |
| defending.nearest_mate_mean_m | 10.35 | 10.42 | **10.39** |
| defending.nearest_mate_p10_m | 5.48 | 5.21 | **5.35** |
| defending.pct_of_open_play | 51.96 | 48.04 | **50** |
| defending.pct_outfield_behind_ball | 70.07 | 68.70 | **69.39** |
| defending.stretch_m | 16.49 | 16.49 | **16.49** |
| defending.swarm2_pct | 1.81 | 1.08 | **1.45** |
| defending.swarm3_pct | 0.02 | 0 | **0.01** |
| defending.width_m | 37.46 | 38.68 | **38.07** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 27.30 | 21.29 | **24.29** |
| counterpress_pct | 53.05 | 63.86 | **58.45** |
| forward_recovery_speed_mps_0_5s | 7.15 | 7.23 | **7.19** |
| forward_sprint_share_0_5s | 68.16 | 68.33 | **68.25** |
| forward_sprint_share_0_5s_7mps | 59.99 | 60.35 | **60.17** |
| forwards_staying_high_mean | 1.43 | 1.30 | **1.37** |
| in_shape_at_turnover_pct | 62.80 | 51.19 | **57.00** |
| mid_recovery_speed_mps_0_5s | 6.57 | 6.77 | **6.67** |
| mid_sprint_share_0_5s | 61.02 | 63.49 | **62.26** |
| mid_sprint_share_0_5s_7mps | 52.17 | 54.82 | **53.49** |
| outfield_stamina_end_permille | 904.7 | 899.9 | **902.3** |
| pct_outfield_behind_ball_at_3s | 76.09 | 74.98 | **75.53** |
| pct_outfield_behind_ball_at_6s | 77.00 | 78.98 | **77.99** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 5.84 | 4.01 | **4.93** |
| time_to_shape_s | 0.84 | 1.18 | **1.01** |
| time_to_shape_static_capped_pct | 1.45 | 0 | **0.72** |
| time_to_shape_static_excluded_pct | 15.11 | 22.01 | **18.56** |
| time_to_shape_static_s | 0.81 | 0.55 | **0.68** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 15.92 | 15.41 | **15.67** |
| cluster_pct | 7.33 | 7.92 | **7.63** |
| depth_m | 38.17 | 38.60 | **38.38** |
| forward_options_mean | 0.47 | 0.67 | **0.57** |
| nearest_option_dist_m | 13.13 | 12.29 | **12.71** |
| open_options_mean | 3.27 | 3.54 | **3.41** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 70.72 | 67.61 | **69.17** |
| passes_completed_tracked | 117.3 | 135.3 | **126.3** |
| release_pass_completed_pct | 47.22 | 22.22 | **34.72** |
| releases_per_10min | 6.32 | 2.66 | **4.49** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1.67 | 0.67 | **1.17** |
| ticks_with_le1_option_pct | 25.03 | 22.81 | **23.92** |
| width_m | 42.92 | 43.82 | **43.37** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.34 | 11.18 | **11.26** |
| accel_gt10_pct | 42.82 | 41.81 | **42.32** |
| accel_mean_mps2 | 11.31 | 11.16 | **11.23** |
| class_time_pct.0 | 6.41 | 6.47 | **6.44** |
| class_time_pct.1 | 3.16 | 3.06 | **3.11** |
| class_time_pct.2 | 69.83 | 68.67 | **69.25** |
| class_time_pct.3 | 20.60 | 21.80 | **21.20** |
| dspeed_max_mps_per_tick | 6.62 | 6.93 | **6.78** |
| heading_change_p95_deg_per_tick_gt3mps | 4.14 | 4.15 | **4.15** |
| heading_change_pct.0_10 | 98.57 | 98.62 | **98.60** |
| heading_change_pct.10_45 | 1.42 | 1.37 | **1.40** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.86 | 7.01 | **6.94** |
| lateral_accel_mean_mps2 | 7.30 | 7.21 | **7.25** |
| reversals_per_player_min | 0.00 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 94.94 | 102.1 | **98.51** |
| side_flips_by_class.0_share_pct | 33.69 | 36.50 | **35.09** |
| side_flips_by_class.1_per_player_min | 42.60 | 38.84 | **40.72** |
| side_flips_by_class.1_share_pct | 7.51 | 6.58 | **7.04** |
| side_flips_by_class.2_per_player_min | 11.90 | 11.78 | **11.84** |
| side_flips_by_class.2_share_pct | 45.97 | 44.80 | **45.38** |
| side_flips_by_class.3_per_player_min | 11.25 | 10.11 | **10.68** |
| side_flips_by_class.3_share_pct | 12.84 | 12.13 | **12.48** |
| side_flips_cause.desired_per_player_min | 6.30 | 6.65 | **6.48** |
| side_flips_cause.filter_per_player_min | 10.04 | 9.65 | **9.85** |
| side_flips_cause.limiter_per_player_min | 0.91 | 0.91 | **0.91** |
| side_flips_cause.sampler_per_player_min | 0.80 | 0.86 | **0.83** |
| side_flips_per_player_min | 18.05 | 18.07 | **18.06** |
| side_flips_schmitt_per_player_min | 38.25 | 36.73 | **37.49** |
| side_flips_speed_ge3_per_player_min | 19.96 | 20.05 | **20.01** |
| side_flips_speed_lt3_per_player_min | 11.09 | 10.90 | **11.00** |
| speed_oscillation_pct | 3.65 | 3.75 | **3.70** |
| turn_rate_mean_deg_per_s | 88.78 | 86.54 | **87.66** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.01 | 0.01 | **0.01** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 0.07 | 0.07 | **0.07** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.23 | 0.23 | **0.23** |
| any.ticks_per_min | 0.30 | 0.30 | **0.30** |
| correction_vel_corrected_p50_mps | 0.33 | 0.32 | **0.32** |
| correction_vel_corrected_p99_mps | 12.77 | 12.55 | **12.66** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 14.55 | 13.23 | **13.89** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.03 | 0.03 | **0.03** |
| opponent.depth_max_m | 0.01 | 0.01 | **0.01** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 0.03 | 0.03 | **0.03** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0.20 | 0.20 | **0.20** |
| opponent.ticks_per_min | 0.27 | 0.27 | **0.27** |
| teammate.depth_max_m | 0.01 | 0 | **0.00** |
| teammate.depth_mean_m | 0.01 | 0 | **0.00** |
| teammate.events_per_min | 0.03 | 0 | **0.02** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.23 | 0 | **0.12** |
| teammate.ticks_per_min | 0.30 | 0 | **0.15** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 9 | 9 | **9** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 0.99 | 0.99 | **0.99** |
| depth.mean_cm | 2.01 | 2.01 | **2.01** |
| depth.onset_closing_speed_mean_mps | 1.62 | 1.62 | **1.62** |
| depth.onset_closing_speed_shallow_mean_mps | 1.62 | 1.62 | **1.62** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 43.27 | 45.19 | **44.23** |
| dual_chaser_pct_of_loose | 15.17 | 16.81 | **15.99** |
| dual_chaser_ticks_per_min | 371.4 | 411.4 | **391.4** |
| engagers3_pct_of_carrier_ticks | 0.35 | 0.16 | **0.26** |
| engagers3_ticks_per_min | 2.20 | 0.97 | **1.58** |
| mark_steal_per_defender_min | 0.17 | 0.14 | **0.15** |
| max_simultaneous_chasers | 4.67 | 4 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 22.67 | 22.33 | **22.50** |
| headers_clear | 0 | 1.33 | **0.67** |
| headers_pass | 20.33 | 19 | **19.67** |
| headers_shot | 2.33 | 2 | **2.17** |
| jumps_gk | 3.33 | 2.67 | **3** |
| jumps_outfield | 58 | 55.33 | **56.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.55 | 35.86 | 31-46 |
| width_m | 44.36 | 38.07 | 35-48 |
| stretch_m | 18.88 (outside) | 16.49 (outside) | 7-16 |
| nearest_mate_mean_m | 11.83 | 10.39 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.78 | 5.35 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 legendary vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `73cb0bcee46bdb10` | |
| 2 | `e0311fad7e36d253` | |
| 3 | `f5a4e7e681d500d3` | |

Match meta (mean over seeds): goals_total = 2.33, open_play_minutes = 10, open_play_pct_of_ticks = 96.69, shots_total = 10.67, ticks_simulated = 37239

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 2.33 | **1.83** |
| goals | 1 | 1.33 | **1.17** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 81.03 | 82.29 | **81.66** |
| possession_pct | 49.14 | 50.86 | **50** |
| shots | 4.33 | 6.33 | **5.33** |
| shots_on_target | 2.33 | 4 | **3.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 4.33 | 6.33 | **5.33** |
| goals_per_shot | 0.30 | 0.23 | **0.26** |
| mean_distance_m | 11.92 | 14.83 | **13.38** |
| outside_box_pct | 0 | 20.83 | **10.42** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 4.33 | 6.33 | **5.33** |
| sot_pct | 55.95 | 61.90 | **58.93** |
| xg | 0.90 | 0.92 | **0.91** |
| xg_per_10min | 0.90 | 0.92 | **0.91** |
| xg_per_shot | 0.22 | 0.14 | **0.18** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 172 | 189.7 | **180.8** |
| clearances_per_10min | 3.67 | 4 | **3.83** |
| completion.ground_pct | 88.26 | 90.86 | **89.56** |
| completion.lofted_pct | 30.14 | 40.05 | **35.09** |
| completion.switch_pct | 50 | 50 | **50** |
| completion.through_pct | 93.03 | 92.74 | **92.88** |
| completion_pct | 75.94 | 78.89 | **77.42** |
| forward_share_pct | 62.47 | 58.41 | **60.44** |
| ground_share_pct | 43.02 | 42.48 | **42.75** |
| intercepted_pct | 20.55 | 17.11 | **18.83** |
| lofted_share_pct | 23.86 | 24.40 | **24.13** |
| mean_length_m | 15.71 | 15.64 | **15.68** |
| restart_passes_per_10min | 7.33 | 6 | **6.67** |
| switch_share_pct | 0.78 | 0.36 | **0.57** |
| through_share_pct | 33.12 | 33.12 | **33.12** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 23.67 | 26 | **24.83** |
| interceptions_per_10min | 32.33 | 35.33 | **33.83** |
| tackle_attempts_per_10min | 25.33 | 26.33 | **25.83** |
| tackle_success_pct | 59.97 | 63.26 | **61.62** |
| tackles_won_per_10min | 15.33 | 16.67 | **16** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.26 | 0.25 | **0.26** |
| closing_down_median_s | 0.01 | 0.02 | **0.01** |
| closing_down_unpressed_pct | 57.89 | 58.66 | **58.27** |
| pressure_share_pct | 25.26 | 26.44 | **25.85** |
| receptions_per_10min | 204.3 | 187 | **195.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 4.95 | **2.47** |
| goals_within_10s_per_10min | 0 | 0.67 | **0.33** |
| high_turnovers_won_per_10min | 10 | 16.67 | **13.33** |
| shot_pct_of_high_turnovers | 4.44 | 17.14 | **10.79** |
| shots_within_10s_per_10min | 0.67 | 3 | **1.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 2.33 | 0.33 | **1.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 2.33 | **1.83** |
| fouls.challenge_per_10min | 0.67 | 1 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.33 | **0.17** |
| fouls.impeding_per_10min | 0.67 | 1 | **0.83** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 2.33 | **1.83** |
| fouls_per_yellow | 1.50 | NaN | **1.50** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.33 | 0 | **0.17** |
| penalties_conceded | 0 | 0.33 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.67 | 0 | **0.33** |
| yellow_cards_per_10min | 0.67 | 0 | **0.33** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 18.33 | 22 | **20.17** |
| controlled_player_episodes_per_10min | 118.7 | 117.7 | **118.2** |
| episodes_per_10min | 164 | 164 | **164** |
| initiated_per_10min | 84.33 | 79.67 | **82** |
| off_ball_episodes_per_10min | 123.7 | 123.7 | **123.7** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 33.33 | 91.67 | **62.50** |
| catches | 0.67 | 2 | **1.33** |
| claims_non_save | 0.67 | 0.33 | **0.50** |
| dive.count | 3.33 | 2.67 | **3** |
| dive.down_max_ticks | 44 | 36.33 | **40.17** |
| dive.down_mean_ticks | 28.42 | 22.75 | **25.58** |
| dive.duration_max_ticks | 63.67 | 65.33 | **64.50** |
| dive.duration_mean_ticks | 38.08 | 45.81 | **41.94** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0.67 | **0.50** |
| dive.in_goal_scored_pct | 25 | 8.33 | **16.67** |
| dive.live_ball_down.airborne_ticks_per_10min | 33 | 24.67 | **28.83** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 33.67 | 25 | **29.33** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 3.33 | 1 | **2.17** |
| dive.live_ball_down_ticks | 37 | 26 | **31.50** |
| dive.live_ball_down_ticks_per_10min | 37 | 26 | **31.50** |
| dive.per_10min | 3.33 | 2.67 | **3** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 77.83 | 93.03 | **85.43** |
| excursion_mean_s | 1.00 | 1.31 | **1.16** |
| excursions_gt1s_per_10min | 1.33 | 3 | **2.17** |
| gathers | 1.33 | 2.33 | **1.83** |
| goals_conceded | 1.33 | 1 | **1.17** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 0.67 | **0.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.24 | 2.26 | **1.75** |
| hands.hold_mean_s | 1.18 | 1.58 | **1.38** |
| hands.holds | 1.33 | 2.33 | **1.83** |
| line_dist_at_conceded_shot_mean_m | 2.09 | 3.19 | **2.64** |
| line_dist_max_m | 7.95 | 8.12 | **8.04** |
| line_dist_mean_m | 4.56 | 4.63 | **4.60** |
| parries | 1.33 | 0.33 | **0.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.58 | 0.96 | **0.77** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 3.33 | 4.67 | **4** |
| rush_per_10min | 3.33 | 4.67 | **4** |
| saves | 2 | 2.33 | **2.17** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.22 | 21.37 | **19.79** |
| attacking.anchor_dist_m.forward | 25.04 | 23.00 | **24.02** |
| attacking.anchor_dist_m.goalkeeper | 2.26 | 2.26 | **2.26** |
| attacking.anchor_dist_m.midfielder | 17.20 | 17.11 | **17.16** |
| attacking.anchor_dist_shape_m.defender | 15.70 | 16.26 | **15.98** |
| attacking.anchor_dist_shape_m.forward | 18.81 | 18.62 | **18.71** |
| attacking.anchor_dist_shape_m.midfielder | 11.20 | 11.26 | **11.23** |
| attacking.bbox_area_m2 | 1697.7 | 1795.3 | **1746.5** |
| attacking.bbox_depth_m | 38.32 | 39.18 | **38.75** |
| attacking.bbox_width_m | 43.15 | 44.63 | **43.89** |
| attacking.length_m | 38.32 | 39.18 | **38.75** |
| attacking.nearest_mate_mean_m | 11.38 | 11.75 | **11.57** |
| attacking.nearest_mate_p10_m | 5.81 | 5.84 | **5.83** |
| attacking.pct_of_open_play | 47.87 | 52.13 | **50** |
| attacking.stretch_m | 18.19 | 18.68 | **18.44** |
| attacking.width_m | 43.15 | 44.63 | **43.89** |
| defending.anchor_dist_m.defender | 16.86 | 19.69 | **18.28** |
| defending.anchor_dist_m.forward | 26.98 | 25.43 | **26.21** |
| defending.anchor_dist_m.goalkeeper | 2.52 | 2.51 | **2.51** |
| defending.anchor_dist_m.midfielder | 17.43 | 17.13 | **17.28** |
| defending.anchor_dist_shape_m.defender | 16.54 | 17.00 | **16.77** |
| defending.anchor_dist_shape_m.forward | 18.98 | 19.41 | **19.20** |
| defending.anchor_dist_shape_m.midfielder | 11.32 | 11.06 | **11.19** |
| defending.bbox_area_m2 | 1382.9 | 1443.3 | **1413.1** |
| defending.bbox_depth_m | 35.52 | 35.81 | **35.67** |
| defending.bbox_width_m | 37.46 | 38.46 | **37.96** |
| defending.length_m | 35.52 | 35.81 | **35.67** |
| defending.line_x_std_m | 4.92 | 5.66 | **5.29** |
| defending.line_x_variance_m2 | 44.56 | 53.92 | **49.24** |
| defending.nearest_mate_mean_m | 10.19 | 10.32 | **10.26** |
| defending.nearest_mate_p10_m | 5.23 | 5.05 | **5.14** |
| defending.pct_of_open_play | 52.13 | 47.87 | **50** |
| defending.pct_outfield_behind_ball | 71.67 | 69.20 | **70.43** |
| defending.stretch_m | 16.21 | 16.46 | **16.34** |
| defending.swarm2_pct | 2.80 | 2.73 | **2.76** |
| defending.swarm3_pct | 0 | 0.01 | **0.00** |
| defending.width_m | 37.46 | 38.46 | **37.96** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 34.67 | 29 | **31.83** |
| counterpress_pct | 67.07 | 66.85 | **66.96** |
| forward_recovery_speed_mps_0_5s | 6.92 | 7.11 | **7.02** |
| forward_sprint_share_0_5s | 64.15 | 67.81 | **65.98** |
| forward_sprint_share_0_5s_7mps | 56.12 | 60.65 | **58.38** |
| forwards_staying_high_mean | 1.36 | 1.13 | **1.24** |
| in_shape_at_turnover_pct | 54.43 | 63.04 | **58.74** |
| mid_recovery_speed_mps_0_5s | 6.48 | 6.53 | **6.51** |
| mid_sprint_share_0_5s | 59.88 | 60.20 | **60.04** |
| mid_sprint_share_0_5s_7mps | 49.74 | 51.39 | **50.57** |
| outfield_stamina_end_permille | 887.1 | 893.8 | **890.4** |
| pct_outfield_behind_ball_at_3s | 71.84 | 72.06 | **71.95** |
| pct_outfield_behind_ball_at_6s | 79.88 | 80.67 | **80.27** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 12.11 | 13.43 | **12.77** |
| time_to_shape_s | 0.94 | 0.84 | **0.89** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 22.90 | 21.78 | **22.34** |
| time_to_shape_static_s | 1.05 | 0.71 | **0.88** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 14.99 | 15.06 | **15.02** |
| cluster_pct | 6.17 | 3.99 | **5.08** |
| depth_m | 37.79 | 38.10 | **37.95** |
| forward_options_mean | 0.51 | 0.62 | **0.57** |
| nearest_option_dist_m | 13.18 | 13.48 | **13.33** |
| open_options_mean | 3.31 | 3.33 | **3.32** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 73.63 | 70.79 | **72.21** |
| passes_completed_tracked | 130 | 147 | **138.5** |
| release_pass_completed_pct | 83.33 | 33.33 | **58.33** |
| releases_per_10min | 3.67 | 3 | **3.33** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.33 | 2 | **1.17** |
| ticks_with_le1_option_pct | 26.53 | 25.81 | **26.17** |
| width_m | 42.31 | 43.65 | **42.98** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.80 | 11.58 | **11.69** |
| accel_gt10_pct | 44.53 | 43.23 | **43.88** |
| accel_mean_mps2 | 11.77 | 11.54 | **11.65** |
| class_time_pct.0 | 6.43 | 6.58 | **6.51** |
| class_time_pct.1 | 3.51 | 3.20 | **3.36** |
| class_time_pct.2 | 69.50 | 69.14 | **69.32** |
| class_time_pct.3 | 20.56 | 21.08 | **20.82** |
| dspeed_max_mps_per_tick | 6.41 | 6.79 | **6.60** |
| heading_change_p95_deg_per_tick_gt3mps | 4.17 | 4.16 | **4.16** |
| heading_change_pct.0_10 | 98.49 | 98.55 | **98.52** |
| heading_change_pct.10_45 | 1.50 | 1.45 | **1.47** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 7.49 | 7.45 | **7.47** |
| lateral_accel_mean_mps2 | 7.46 | 7.33 | **7.39** |
| reversals_per_player_min | 0.00 | 0.01 | **0.00** |
| side_flips_by_class.0_per_player_min | 99.96 | 102.2 | **101.1** |
| side_flips_by_class.0_share_pct | 33.29 | 35.31 | **34.30** |
| side_flips_by_class.1_per_player_min | 43.62 | 43.41 | **43.51** |
| side_flips_by_class.1_share_pct | 7.95 | 7.27 | **7.61** |
| side_flips_by_class.2_per_player_min | 12.74 | 12.39 | **12.56** |
| side_flips_by_class.2_share_pct | 45.86 | 44.99 | **45.42** |
| side_flips_by_class.3_per_player_min | 12.12 | 11.22 | **11.67** |
| side_flips_by_class.3_share_pct | 12.90 | 12.43 | **12.67** |
| side_flips_cause.desired_per_player_min | 6.79 | 7.10 | **6.95** |
| side_flips_cause.filter_per_player_min | 10.66 | 9.99 | **10.33** |
| side_flips_cause.limiter_per_player_min | 0.92 | 0.93 | **0.92** |
| side_flips_cause.sampler_per_player_min | 0.95 | 1.02 | **0.98** |
| side_flips_per_player_min | 19.31 | 19.04 | **19.18** |
| side_flips_schmitt_per_player_min | 39.65 | 38.87 | **39.26** |
| side_flips_speed_ge3_per_player_min | 20.98 | 20.84 | **20.91** |
| side_flips_speed_lt3_per_player_min | 12.46 | 11.86 | **12.16** |
| speed_oscillation_pct | 3.69 | 3.71 | **3.70** |
| turn_rate_mean_deg_per_s | 91.44 | 89.00 | **90.22** |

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
| correction_vel_corrected_p50_mps | 0.33 | 0.32 | **0.33** |
| correction_vel_corrected_p99_mps | 11.92 | 12.08 | **12.00** |
| correction_vel_corrected_pct | 0.08 | 0.08 | **0.08** |
| correction_vel_max_mps | 13.02 | 15.02 | **14.02** |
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
| teammate.depth_mean_m | 0 | 0.03 | **0.02** |
| teammate.events_per_min | 0 | 0.07 | **0.03** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.07 | **0.03** |
| teammate.ticks_per_min | 0 | 0.10 | **0.05** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.33 | 7.33 | **7.33** |
| depth.mean_cm | 9.67 | 9.67 | **9.67** |
| depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 43.78 | 45.68 | **44.73** |
| dual_chaser_pct_of_loose | 16.56 | 17.54 | **17.05** |
| dual_chaser_ticks_per_min | 412.4 | 436.1 | **424.2** |
| engagers3_pct_of_carrier_ticks | 0.12 | 1.28 | **0.70** |
| engagers3_ticks_per_min | 0.73 | 8.40 | **4.57** |
| mark_steal_per_defender_min | 0.11 | 0.24 | **0.18** |
| max_simultaneous_chasers | 4.33 | 4.67 | **4.50** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 27.33 | 30.33 | **28.83** |
| headers_clear | 0.67 | 0.67 | **0.67** |
| headers_pass | 24.67 | 26.33 | **25.50** |
| headers_shot | 2 | 3.33 | **2.67** |
| jumps_gk | 2 | 2.33 | **2.17** |
| jumps_outfield | 61 | 61.67 | **61.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 38.75 | 35.67 | 31-46 |
| width_m | 43.89 | 37.96 | 35-48 |
| stretch_m | 18.44 (outside) | 16.34 (outside) | 7-16 |
| nearest_mate_mean_m | 11.57 | 10.26 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.83 | 5.14 | none published (in-possession mean near 9-10 m, estimate) |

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


# Before (r6-final) vs after

## 5v5 amateur vs amateur (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 8.83 | 8.83 | +0.00 |
| aerial.headers_clear | 0.67 | 0.67 | +0.00 |
| aerial.headers_pass | 6.83 | 6.83 | +0.00 |
| aerial.headers_shot | 1.33 | 1.33 | +0.00 |
| aerial.jumps_gk | 6.67 | 6.67 | +0.00 |
| aerial.jumps_outfield | 20 | 20 | +0.00 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.00 | 0.00 | +0.00 |
| collision.any.depth_mean_m | 0.00 | 0.00 | +0.00 |
| collision.any.events_per_min | 0.03 | 0.03 | +0.00 |
| collision.any.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.any.stuck_pairs | 0 | 0 | +0.00 |
| collision.any.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.any.ticks_per_min | 0.03 | 0.03 | +0.00 |
| collision.correction_vel_corrected_p50_mps | 0.31 | 0.31 | +0.00 |
| collision.correction_vel_corrected_p99_mps | 8.83 | 8.83 | +0.00 |
| collision.correction_vel_corrected_pct | 0.10 | 0.10 | +0.00 |
| collision.correction_vel_max_mps | 11.59 | 11.59 | +0.00 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.05 | 0.05 | +0.00 |
| collision.opponent.depth_max_m | 0 | 0 | +0.00 |
| collision.opponent.depth_mean_m | 0 | 0 | +0.00 |
| collision.opponent.events_per_min | 0 | 0 | +0.00 |
| collision.opponent.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.opponent.stuck_pairs | 0 | 0 | +0.00 |
| collision.opponent.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.opponent.ticks_per_min | 0 | 0 | +0.00 |
| collision.teammate.depth_max_m | 0.00 | 0.00 | +0.00 |
| collision.teammate.depth_mean_m | 0.00 | 0.00 | +0.00 |
| collision.teammate.events_per_min | 0.02 | 0.02 | +0.00 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.teammate.ticks_per_min | 0.02 | 0.02 | +0.00 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 0 | 0 | +0.00 |
| collisions.depth.max_cm | 0.33 | 0.33 | +0.00 |
| collisions.depth.mean_cm | 1.00 | 1.00 | +0.00 |
| collisions.depth.onset_closing_speed_mean_mps | 15.47 | 15.47 | +0.00 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 15.47 | 15.47 | +0.00 |
| collisions.depth.restart_onset_episodes_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| contact.carrier_episodes_per_10min | 8.83 | 8.83 | +0.00 |
| contact.controlled_player_episodes_per_10min | 81.17 | 81.17 | +0.00 |
| contact.episodes_per_10min | 112 | 112 | +0.00 |
| contact.initiated_per_10min | 56 | 56 | +0.00 |
| contact.off_ball_episodes_per_10min | 94.33 | 94.33 | +0.00 |
| coord.cruise_over72_pct | 34.99 | 34.99 | +0.00 |
| coord.dual_chaser_pct_of_loose | 16.93 | 16.93 | +0.00 |
| coord.dual_chaser_ticks_per_min | 354.0 | 354.0 | +0.00 |
| coord.engagers3_pct_of_carrier_ticks | 0.04 | 0.04 | +0.00 |
| coord.engagers3_ticks_per_min | 0.30 | 0.30 | +0.00 |
| coord.mark_steal_per_defender_min | 0.21 | 0.21 | +0.00 |
| coord.max_simultaneous_chasers | 4 | 4 | +0.00 |
| def.interception_events_per_10min | 14 | 14 | +0.00 |
| def.interceptions_per_10min | 16.50 | 16.50 | +0.00 |
| def.tackle_attempts_per_10min | 4 | 4 | +0.00 |
| def.tackle_success_pct | 62.90 | 62.90 | +0.00 |
| def.tackles_won_per_10min | 2.67 | 2.67 | +0.00 |
| gk.catch_share_pct | 34.58 | 34.58 | +0.00 |
| gk.catches | 1.67 | 1.67 | +0.00 |
| gk.claims_non_save | 1.50 | 1.50 | +0.00 |
| gk.dive.count | 8.17 | 8.17 | +0.00 |
| gk.dive.down_max_ticks | 41 | 41 | +0.00 |
| gk.dive.down_mean_ticks | 21.88 | 21.88 | +0.00 |
| gk.dive.duration_max_ticks | 59.17 | 59.17 | +0.00 |
| gk.dive.duration_mean_ticks | 32.04 | 32.04 | +0.00 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0.33 | 0.33 | +0.00 |
| gk.dive.in_goal_scored_pct | 10.32 | 10.32 | +0.00 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 100 | 100 | +0.00 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 111 | 111 | +0.00 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 18.33 | 18.33 | +0.00 |
| gk.dive.live_ball_down_ticks | 129.3 | 129.3 | +0.00 |
| gk.dive.live_ball_down_ticks_per_10min | 129.3 | 129.3 | +0.00 |
| gk.dive.per_10min | 8.17 | 8.17 | +0.00 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 62.74 | 62.74 | +0.00 |
| gk.excursion_mean_s | 0.21 | 0.21 | +0.00 |
| gk.excursions_gt1s_per_10min | 0.17 | 0.17 | +0.00 |
| gk.gathers | 3.17 | 3.17 | +0.00 |
| gk.goals_conceded | 2 | 2 | +0.00 |
| gk.goals_conceded_gk_gt3m_off_line | 1.50 | 1.50 | +0.00 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.61 | 1.61 | +0.00 |
| gk.hands.hold_mean_s | 1.51 | 1.51 | +0.00 |
| gk.hands.holds | 1.83 | 1.83 | +0.00 |
| gk.line_dist_at_conceded_shot_mean_m | 2.76 | 2.76 | +0.00 |
| gk.line_dist_max_m | 5.84 | 5.84 | +0.00 |
| gk.line_dist_mean_m | 3.02 | 3.02 | +0.00 |
| gk.parries | 4.67 | 4.67 | +0.00 |
| gk.parry_central_rest_pct | 1.19 | 1.19 | +0.00 |
| gk.pct_outside_6yd | 0.04 | 0.04 | +0.00 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0 | 0 | +0.00 |
| gk.rush_count | 0.17 | 0.17 | +0.00 |
| gk.rush_per_10min | 0.17 | 0.17 | +0.00 |
| gk.saves | 6.83 | 6.83 | +0.00 |
| gk.tips_over | 0.50 | 0.50 | +0.00 |
| match.fouls | 0.33 | 0.33 | +0.00 |
| match.goals | 2 | 2 | +0.00 |
| match.offsides | 0.67 | 0.67 | +0.00 |
| match.passes_completed_pct | 87.94 | 87.94 | +0.00 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 18.67 | 18.67 | +0.00 |
| match.shots_on_target | 7 | 7 | +0.00 |
| move.accel_from_pos_mean_mps2 | 13.11 | 13.11 | +0.00 |
| move.accel_gt10_pct | 44.29 | 44.29 | +0.00 |
| move.accel_mean_mps2 | 13.10 | 13.10 | +0.00 |
| move.class_time_pct.0 | 12.20 | 12.20 | +0.00 |
| move.class_time_pct.1 | 7.14 | 7.14 | +0.00 |
| move.class_time_pct.2 | 61.89 | 61.89 | +0.00 |
| move.class_time_pct.3 | 18.77 | 18.77 | +0.00 |
| move.dspeed_max_mps_per_tick | 6.38 | 6.38 | +0.00 |
| move.heading_change_p95_deg_per_tick_gt3mps | 4.85 | 4.85 | +0.00 |
| move.heading_change_pct.0_10 | 97.63 | 97.63 | +0.00 |
| move.heading_change_pct.10_45 | 2.35 | 2.35 | +0.00 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | +0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 9.94 | 9.94 | +0.00 |
| move.lateral_accel_mean_mps2 | 8.45 | 8.45 | +0.00 |
| move.reversals_per_player_min | 0.00 | 0.00 | +0.00 |
| move.side_flips_by_class.0_per_player_min | 89.53 | 89.53 | +0.00 |
| move.side_flips_by_class.0_share_pct | 42.46 | 42.46 | +0.00 |
| move.side_flips_by_class.1_per_player_min | 24.98 | 24.98 | +0.00 |
| move.side_flips_by_class.1_share_pct | 6.94 | 6.94 | +0.00 |
| move.side_flips_by_class.2_per_player_min | 17.14 | 17.14 | +0.00 |
| move.side_flips_by_class.2_share_pct | 41.22 | 41.22 | +0.00 |
| move.side_flips_by_class.3_per_player_min | 12.82 | 12.82 | +0.00 |
| move.side_flips_by_class.3_share_pct | 9.38 | 9.38 | +0.00 |
| move.side_flips_cause.desired_per_player_min | 10.58 | 10.58 | +0.00 |
| move.side_flips_cause.filter_per_player_min | 12.26 | 12.26 | +0.00 |
| move.side_flips_cause.limiter_per_player_min | 1.52 | 1.52 | +0.00 |
| move.side_flips_cause.sampler_per_player_min | 1.35 | 1.35 | +0.00 |
| move.side_flips_per_player_min | 25.71 | 25.71 | +0.00 |
| move.side_flips_schmitt_per_player_min | 37.44 | 37.44 | +0.00 |
| move.side_flips_speed_ge3_per_player_min | 33.91 | 33.91 | +0.00 |
| move.side_flips_speed_lt3_per_player_min | 9.74 | 9.74 | +0.00 |
| move.speed_oscillation_pct | 5.40 | 5.40 | +0.00 |
| move.turn_rate_mean_deg_per_s | 108.8 | 108.8 | +0.00 |
| pass.attempts_per_10min | 133 | 133 | +0.00 |
| pass.clearances_per_10min | 4.17 | 4.17 | +0.00 |
| pass.completion.ground_pct | 87.87 | 87.87 | +0.00 |
| pass.completion.lofted_pct | 47.89 | 47.89 | +0.00 |
| pass.completion.switch_pct | 37.08 | 37.08 | +0.00 |
| pass.completion.through_pct | 89.02 | 89.02 | +0.00 |
| pass.completion_pct | 84.12 | 84.12 | +0.00 |
| pass.forward_share_pct | 58.71 | 58.71 | +0.00 |
| pass.ground_share_pct | 71.30 | 71.30 | +0.00 |
| pass.intercepted_pct | 12.33 | 12.33 | +0.00 |
| pass.lofted_share_pct | 9.77 | 9.77 | +0.00 |
| pass.mean_length_m | 12.53 | 12.53 | +0.00 |
| pass.restart_passes_per_10min | 16.83 | 16.83 | +0.00 |
| pass.switch_share_pct | 2.63 | 2.63 | +0.00 |
| pass.through_share_pct | 18.93 | 18.93 | +0.00 |
| press.closing_down_mean_s | 0.39 | 0.39 | +0.00 |
| press.closing_down_median_s | 0.16 | 0.16 | +0.00 |
| press.closing_down_unpressed_pct | 41.33 | 41.33 | +0.00 |
| press.pressure_share_pct | 37.32 | 37.32 | +0.00 |
| press.receptions_per_10min | 151.3 | 151.3 | +0.00 |
| punish.goal_pct_of_high_turnovers | 7.08 | 7.08 | +0.00 |
| punish.goals_within_10s_per_10min | 0.67 | 0.67 | +0.00 |
| punish.high_turnovers_won_per_10min | 7.67 | 7.67 | +0.00 |
| punish.shot_pct_of_high_turnovers | 60.42 | 60.42 | +0.00 |
| punish.shots_within_10s_per_10min | 4.83 | 4.83 | +0.00 |
| ref.advantages_played | 0.33 | 0.33 | +0.00 |
| ref.blue_cards | 0 | 0 | +0.00 |
| ref.fouls | 0.33 | 0.33 | +0.00 |
| ref.fouls.challenge_per_10min | 0.33 | 0.33 | +0.00 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.holding_pushing_per_10min | 0 | 0 | +0.00 |
| ref.fouls.impeding_per_10min | 0 | 0 | +0.00 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 0.33 | 0.33 | +0.00 |
| ref.keeper_8s | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0 | 0 | +0.00 |
| ref.penalties_conceded | 0 | 0 | +0.00 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0 | 0 | +0.00 |
| ref.yellow_cards_per_10min | 0 | 0 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 6.87 | 6.87 | +0.00 |
| shape.attacking.anchor_dist_m.forward | 12.98 | 12.98 | +0.00 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.19 | 1.19 | +0.00 |
| shape.attacking.anchor_dist_m.midfielder | 14.51 | 14.51 | +0.00 |
| shape.attacking.anchor_dist_shape_m.defender | 6.36 | 6.36 | +0.00 |
| shape.attacking.anchor_dist_shape_m.forward | 9.26 | 9.26 | +0.00 |
| shape.attacking.anchor_dist_shape_m.midfielder | 9.08 | 9.08 | +0.00 |
| shape.attacking.bbox_area_m2 | 400.3 | 400.3 | +0.00 |
| shape.attacking.bbox_depth_m | 22.39 | 22.39 | +0.00 |
| shape.attacking.bbox_width_m | 17.84 | 17.84 | +0.00 |
| shape.attacking.length_m | 22.39 | 22.39 | +0.00 |
| shape.attacking.nearest_mate_mean_m | 11.63 | 11.63 | +0.00 |
| shape.attacking.nearest_mate_p10_m | 4.28 | 4.28 | +0.00 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 10.64 | 10.64 | +0.00 |
| shape.attacking.width_m | 17.84 | 17.84 | +0.00 |
| shape.defending.anchor_dist_m.defender | 7.26 | 7.26 | +0.00 |
| shape.defending.anchor_dist_m.forward | 14.77 | 14.77 | +0.00 |
| shape.defending.anchor_dist_m.goalkeeper | 1.37 | 1.37 | +0.00 |
| shape.defending.anchor_dist_m.midfielder | 12.31 | 12.31 | +0.00 |
| shape.defending.anchor_dist_shape_m.defender | 8.35 | 8.35 | +0.00 |
| shape.defending.anchor_dist_shape_m.forward | 8.73 | 8.73 | +0.00 |
| shape.defending.anchor_dist_shape_m.midfielder | 7.00 | 7.00 | +0.00 |
| shape.defending.bbox_area_m2 | 330.9 | 330.9 | +0.00 |
| shape.defending.bbox_depth_m | 17.85 | 17.85 | +0.00 |
| shape.defending.bbox_width_m | 17.76 | 17.76 | +0.00 |
| shape.defending.length_m | 17.85 | 17.85 | +0.00 |
| shape.defending.line_x_std_m | 5.21 | 5.21 | +0.00 |
| shape.defending.line_x_variance_m2 | 44.39 | 44.39 | +0.00 |
| shape.defending.nearest_mate_mean_m | 10.80 | 10.80 | +0.00 |
| shape.defending.nearest_mate_p10_m | 4.90 | 4.90 | +0.00 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 69.18 | 69.18 | +0.00 |
| shape.defending.stretch_m | 9.27 | 9.27 | +0.00 |
| shape.defending.swarm2_pct | 0.50 | 0.50 | +0.00 |
| shape.defending.swarm3_pct | 0 | 0 | +0.00 |
| shape.defending.width_m | 17.76 | 17.76 | +0.00 |
| shot.count | 18.67 | 18.67 | +0.00 |
| shot.goals_per_shot | 0.09 | 0.09 | +0.00 |
| shot.mean_distance_m | 12.02 | 12.02 | +0.00 |
| shot.outside_box_pct | 48.83 | 48.83 | +0.00 |
| shot.penalties | 0 | 0 | +0.00 |
| shot.per_10min | 18.67 | 18.67 | +0.00 |
| shot.sot_pct | 36.11 | 36.11 | +0.00 |
| shot.xg | 3.16 | 3.16 | +0.00 |
| shot.xg_per_10min | 3.16 | 3.16 | +0.00 |
| shot.xg_per_shot | 0.16 | 0.16 | +0.00 |
| support.carrier_pct_of_open_play | 20.26 | 20.26 | +0.00 |
| support.cluster_pct | 2.16 | 2.16 | +0.00 |
| support.depth_m | 23.40 | 23.40 | +0.00 |
| support.forward_options_mean | 0.27 | 0.27 | +0.00 |
| support.nearest_option_dist_m | 12.61 | 12.61 | +0.00 |
| support.open_options_mean | 1.23 | 1.23 | +0.00 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 59.16 | 59.16 | +0.00 |
| support.passes_completed_tracked | 109.8 | 109.8 | +0.00 |
| support.release_pass_completed_pct | 89.32 | 89.32 | +0.00 |
| support.releases_per_10min | 6.83 | 6.83 | +0.00 |
| support.run_abandon_per_10min | 0.17 | 0.17 | +0.00 |
| support.runs_in_behind_per_10min | 2.17 | 2.17 | +0.00 |
| support.ticks_with_le1_option_pct | 57.66 | 57.66 | +0.00 |
| support.width_m | 17.53 | 17.53 | +0.00 |
| trans.count_per_10min | 18.17 | 18.17 | +0.00 |
| trans.counterpress_pct | 32.23 | 32.23 | +0.00 |
| trans.forward_recovery_speed_mps_0_5s | 6.59 | 6.59 | +0.00 |
| trans.forward_sprint_share_0_5s | 62.10 | 62.10 | +0.00 |
| trans.forward_sprint_share_0_5s_7mps | 52.27 | 52.27 | +0.00 |
| trans.forwards_staying_high_mean | 0.72 | 0.72 | +0.00 |
| trans.in_shape_at_turnover_pct | 34.74 | 34.74 | +0.00 |
| trans.mid_recovery_speed_mps_0_5s | 6.39 | 6.39 | +0.00 |
| trans.mid_sprint_share_0_5s | 59.17 | 59.17 | +0.00 |
| trans.mid_sprint_share_0_5s_7mps | 49.71 | 49.71 | +0.00 |
| trans.outfield_stamina_end_permille | 990.0 | 990.0 | +0.00 |
| trans.pct_outfield_behind_ball_at_3s | 65.96 | 65.96 | +0.00 |
| trans.pct_outfield_behind_ball_at_6s | 71.94 | 71.94 | +0.00 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 10.17 | 10.17 | +0.00 |
| trans.time_to_shape_s | 1.22 | 1.22 | +0.00 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 25.55 | 25.55 | +0.00 |
| trans.time_to_shape_static_s | 1.23 | 1.23 | +0.00 |

Final hashes identical to baseline: true

## 5v5 semi_pro vs semi_pro (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 11.50 | 11.50 | +0.00 |
| aerial.headers_clear | 2.17 | 2.17 | +0.00 |
| aerial.headers_pass | 6.67 | 6.67 | +0.00 |
| aerial.headers_shot | 2.67 | 2.67 | +0.00 |
| aerial.jumps_gk | 9 | 9 | +0.00 |
| aerial.jumps_outfield | 26.33 | 26.33 | +0.00 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0 | 0 | +0.00 |
| collision.any.depth_mean_m | 0 | 0 | +0.00 |
| collision.any.events_per_min | 0 | 0 | +0.00 |
| collision.any.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.any.stuck_pairs | 0 | 0 | +0.00 |
| collision.any.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.any.ticks_per_min | 0 | 0 | +0.00 |
| collision.correction_vel_corrected_p50_mps | 0.37 | 0.37 | +0.00 |
| collision.correction_vel_corrected_p99_mps | 12.04 | 12.04 | +0.00 |
| collision.correction_vel_corrected_pct | 0.12 | 0.12 | +0.00 |
| collision.correction_vel_max_mps | 13.01 | 13.01 | +0.00 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.07 | 0.07 | +0.00 |
| collision.opponent.depth_max_m | 0 | 0 | +0.00 |
| collision.opponent.depth_mean_m | 0 | 0 | +0.00 |
| collision.opponent.events_per_min | 0 | 0 | +0.00 |
| collision.opponent.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.opponent.stuck_pairs | 0 | 0 | +0.00 |
| collision.opponent.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.opponent.ticks_per_min | 0 | 0 | +0.00 |
| collision.teammate.depth_max_m | 0 | 0 | +0.00 |
| collision.teammate.depth_mean_m | 0 | 0 | +0.00 |
| collision.teammate.events_per_min | 0 | 0 | +0.00 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.teammate.ticks_per_min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 0 | 0 | +0.00 |
| collisions.depth.max_cm | 0 | 0 | +0.00 |
| collisions.depth.restart_onset_episodes_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| contact.carrier_episodes_per_10min | 18.31 | 18.31 | +0.00 |
| contact.controlled_player_episodes_per_10min | 83.04 | 83.04 | +0.00 |
| contact.episodes_per_10min | 116.8 | 116.8 | +0.00 |
| contact.initiated_per_10min | 58.41 | 58.41 | +0.00 |
| contact.off_ball_episodes_per_10min | 80.21 | 80.21 | +0.00 |
| coord.cruise_over72_pct | 35.45 | 35.45 | +0.00 |
| coord.dual_chaser_pct_of_loose | 21.22 | 21.22 | +0.00 |
| coord.dual_chaser_ticks_per_min | 396.9 | 396.9 | +0.00 |
| coord.engagers3_pct_of_carrier_ticks | 0.37 | 0.37 | +0.00 |
| coord.engagers3_ticks_per_min | 3.46 | 3.46 | +0.00 |
| coord.mark_steal_per_defender_min | 0.19 | 0.19 | +0.00 |
| coord.max_simultaneous_chasers | 4 | 4 | +0.00 |
| def.interception_events_per_10min | 19.64 | 19.64 | +0.00 |
| def.interceptions_per_10min | 20.47 | 20.47 | +0.00 |
| def.tackle_attempts_per_10min | 25.30 | 25.30 | +0.00 |
| def.tackle_success_pct | 39.03 | 39.03 | +0.00 |
| def.tackles_won_per_10min | 9.82 | 9.82 | +0.00 |
| gk.catch_share_pct | 54.72 | 54.72 | +0.00 |
| gk.catches | 3.83 | 3.83 | +0.00 |
| gk.claims_non_save | 0.83 | 0.83 | +0.00 |
| gk.dive.count | 9.17 | 9.17 | +0.00 |
| gk.dive.down_max_ticks | 38.33 | 38.33 | +0.00 |
| gk.dive.down_mean_ticks | 20.97 | 20.97 | +0.00 |
| gk.dive.duration_max_ticks | 55.33 | 55.33 | +0.00 |
| gk.dive.duration_mean_ticks | 30.49 | 30.49 | +0.00 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0 | 0 | +0.00 |
| gk.dive.in_goal_scored_pct | 19.99 | 19.99 | +0.00 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 81.88 | 81.88 | +0.00 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 91.86 | 91.86 | +0.00 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 20.31 | 20.31 | +0.00 |
| gk.dive.live_ball_down_ticks | 112.3 | 112.3 | +0.00 |
| gk.dive.live_ball_down_ticks_per_10min | 112.2 | 112.2 | +0.00 |
| gk.dive.per_10min | 9.15 | 9.15 | +0.00 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 63.45 | 63.45 | +0.00 |
| gk.excursion_mean_s | 0 | 0 | +0.00 |
| gk.excursions_gt1s_per_10min | 0 | 0 | +0.00 |
| gk.gathers | 4.67 | 4.67 | +0.00 |
| gk.goals_conceded | 5 | 5 | +0.00 |
| gk.goals_conceded_gk_gt3m_off_line | 2.33 | 2.33 | +0.00 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.85 | 1.85 | +0.00 |
| gk.hands.hold_mean_s | 1.35 | 1.35 | +0.00 |
| gk.hands.holds | 4 | 4 | +0.00 |
| gk.line_dist_at_conceded_shot_mean_m | 2.88 | 2.88 | +0.00 |
| gk.line_dist_max_m | 5.28 | 5.28 | +0.00 |
| gk.line_dist_mean_m | 3.07 | 3.07 | +0.00 |
| gk.parries | 2.50 | 2.50 | +0.00 |
| gk.parry_central_rest_pct | 0 | 0 | +0.00 |
| gk.pct_outside_6yd | 0 | 0 | +0.00 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0.33 | 0.33 | +0.00 |
| gk.rush_count | 0 | 0 | +0.00 |
| gk.rush_per_10min | 0 | 0 | +0.00 |
| gk.saves | 7 | 7 | +0.00 |
| gk.tips_over | 0.67 | 0.67 | +0.00 |
| match.fouls | 0.17 | 0.17 | +0.00 |
| match.goals | 5 | 5 | +0.00 |
| match.offsides | 1 | 1 | +0.00 |
| match.passes_completed_pct | 86.63 | 86.63 | +0.00 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 18.83 | 18.83 | +0.00 |
| match.shots_on_target | 9.17 | 9.17 | +0.00 |
| move.accel_from_pos_mean_mps2 | 13.86 | 13.86 | +0.00 |
| move.accel_gt10_pct | 47.03 | 47.03 | +0.00 |
| move.accel_mean_mps2 | 13.81 | 13.81 | +0.00 |
| move.class_time_pct.0 | 12.30 | 12.30 | +0.00 |
| move.class_time_pct.1 | 7.61 | 7.61 | +0.00 |
| move.class_time_pct.2 | 62.24 | 62.24 | +0.00 |
| move.class_time_pct.3 | 17.85 | 17.85 | +0.00 |
| move.dspeed_max_mps_per_tick | 6.53 | 6.53 | +0.00 |
| move.heading_change_p95_deg_per_tick_gt3mps | 5.07 | 5.07 | +0.00 |
| move.heading_change_pct.0_10 | 97.39 | 97.39 | +0.00 |
| move.heading_change_pct.10_45 | 2.60 | 2.60 | +0.00 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | +0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 13.88 | 13.88 | +0.00 |
| move.lateral_accel_mean_mps2 | 9.25 | 9.25 | +0.00 |
| move.reversals_per_player_min | 0.01 | 0.01 | +0.00 |
| move.side_flips_by_class.0_per_player_min | 112.0 | 112.0 | +0.00 |
| move.side_flips_by_class.0_share_pct | 42.06 | 42.06 | +0.00 |
| move.side_flips_by_class.1_per_player_min | 30.74 | 30.74 | +0.00 |
| move.side_flips_by_class.1_share_pct | 7.15 | 7.15 | +0.00 |
| move.side_flips_by_class.2_per_player_min | 22.29 | 22.29 | +0.00 |
| move.side_flips_by_class.2_share_pct | 42.40 | 42.40 | +0.00 |
| move.side_flips_by_class.3_per_player_min | 15.40 | 15.40 | +0.00 |
| move.side_flips_by_class.3_share_pct | 8.39 | 8.39 | +0.00 |
| move.side_flips_cause.desired_per_player_min | 14.20 | 14.20 | +0.00 |
| move.side_flips_cause.filter_per_player_min | 15.10 | 15.10 | +0.00 |
| move.side_flips_cause.limiter_per_player_min | 1.44 | 1.44 | +0.00 |
| move.side_flips_cause.sampler_per_player_min | 2.00 | 2.00 | +0.00 |
| move.side_flips_per_player_min | 32.74 | 32.74 | +0.00 |
| move.side_flips_schmitt_per_player_min | 43.64 | 43.64 | +0.00 |
| move.side_flips_speed_ge3_per_player_min | 42.51 | 42.51 | +0.00 |
| move.side_flips_speed_lt3_per_player_min | 12.85 | 12.85 | +0.00 |
| move.speed_oscillation_pct | 5.69 | 5.69 | +0.00 |
| move.turn_rate_mean_deg_per_s | 118.0 | 118.0 | +0.00 |
| pass.attempts_per_10min | 173.1 | 173.1 | +0.00 |
| pass.clearances_per_10min | 1.33 | 1.33 | +0.00 |
| pass.completion.ground_pct | 91.15 | 91.15 | +0.00 |
| pass.completion.lofted_pct | 35.04 | 35.04 | +0.00 |
| pass.completion.switch_pct | 40.28 | 40.28 | +0.00 |
| pass.completion.through_pct | 89.33 | 89.33 | +0.00 |
| pass.completion_pct | 84.47 | 84.47 | +0.00 |
| pass.forward_share_pct | 54.20 | 54.20 | +0.00 |
| pass.ground_share_pct | 54.38 | 54.38 | +0.00 |
| pass.intercepted_pct | 11.86 | 11.86 | +0.00 |
| pass.lofted_share_pct | 10.66 | 10.66 | +0.00 |
| pass.mean_length_m | 11.72 | 11.72 | +0.00 |
| pass.restart_passes_per_10min | 13.98 | 13.98 | +0.00 |
| pass.switch_share_pct | 1.55 | 1.55 | +0.00 |
| pass.through_share_pct | 34.96 | 34.96 | +0.00 |
| press.closing_down_mean_s | 0.34 | 0.34 | +0.00 |
| press.closing_down_median_s | 0.14 | 0.14 | +0.00 |
| press.closing_down_unpressed_pct | 42.91 | 42.91 | +0.00 |
| press.pressure_share_pct | 39.15 | 39.15 | +0.00 |
| press.receptions_per_10min | 192.0 | 192.0 | +0.00 |
| punish.goal_pct_of_high_turnovers | 18.67 | 18.67 | +0.00 |
| punish.goals_within_10s_per_10min | 2.00 | 2.00 | +0.00 |
| punish.high_turnovers_won_per_10min | 9.82 | 9.82 | +0.00 |
| punish.shot_pct_of_high_turnovers | 64.07 | 64.07 | +0.00 |
| punish.shots_within_10s_per_10min | 6.66 | 6.66 | +0.00 |
| ref.advantages_played | 0 | 0 | +0.00 |
| ref.blue_cards | 0 | 0 | +0.00 |
| ref.fouls | 0.17 | 0.17 | +0.00 |
| ref.fouls.challenge_per_10min | 0.17 | 0.17 | +0.00 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.holding_pushing_per_10min | 0 | 0 | +0.00 |
| ref.fouls.impeding_per_10min | 0 | 0 | +0.00 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 0.17 | 0.17 | +0.00 |
| ref.keeper_8s | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0 | 0 | +0.00 |
| ref.penalties_conceded | 0 | 0 | +0.00 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0 | 0 | +0.00 |
| ref.yellow_cards_per_10min | 0 | 0 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 6.41 | 6.41 | +0.00 |
| shape.attacking.anchor_dist_m.forward | 12.87 | 12.87 | +0.00 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.13 | 1.13 | +0.00 |
| shape.attacking.anchor_dist_m.midfielder | 15.96 | 15.96 | +0.00 |
| shape.attacking.anchor_dist_shape_m.defender | 6.46 | 6.46 | +0.00 |
| shape.attacking.anchor_dist_shape_m.forward | 9.32 | 9.32 | +0.00 |
| shape.attacking.anchor_dist_shape_m.midfielder | 10.44 | 10.44 | +0.00 |
| shape.attacking.bbox_area_m2 | 367.6 | 367.6 | +0.00 |
| shape.attacking.bbox_depth_m | 22.09 | 22.09 | +0.00 |
| shape.attacking.bbox_width_m | 16.62 | 16.62 | +0.00 |
| shape.attacking.length_m | 22.09 | 22.09 | +0.00 |
| shape.attacking.nearest_mate_mean_m | 11.21 | 11.21 | +0.00 |
| shape.attacking.nearest_mate_p10_m | 3.92 | 3.92 | +0.00 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 10.26 | 10.26 | +0.00 |
| shape.attacking.width_m | 16.62 | 16.62 | +0.00 |
| shape.defending.anchor_dist_m.defender | 6.81 | 6.81 | +0.00 |
| shape.defending.anchor_dist_m.forward | 16.22 | 16.22 | +0.00 |
| shape.defending.anchor_dist_m.goalkeeper | 1.34 | 1.34 | +0.00 |
| shape.defending.anchor_dist_m.midfielder | 14.31 | 14.31 | +0.00 |
| shape.defending.anchor_dist_shape_m.defender | 8.31 | 8.31 | +0.00 |
| shape.defending.anchor_dist_shape_m.forward | 9.45 | 9.45 | +0.00 |
| shape.defending.anchor_dist_shape_m.midfielder | 8.60 | 8.60 | +0.00 |
| shape.defending.bbox_area_m2 | 282.4 | 282.4 | +0.00 |
| shape.defending.bbox_depth_m | 16.59 | 16.59 | +0.00 |
| shape.defending.bbox_width_m | 16.46 | 16.46 | +0.00 |
| shape.defending.length_m | 16.59 | 16.59 | +0.00 |
| shape.defending.line_x_std_m | 5.15 | 5.15 | +0.00 |
| shape.defending.line_x_variance_m2 | 45.12 | 45.12 | +0.00 |
| shape.defending.nearest_mate_mean_m | 9.88 | 9.88 | +0.00 |
| shape.defending.nearest_mate_p10_m | 4.11 | 4.11 | +0.00 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 67.71 | 67.71 | +0.00 |
| shape.defending.stretch_m | 8.65 | 8.65 | +0.00 |
| shape.defending.swarm2_pct | 1.52 | 1.52 | +0.00 |
| shape.defending.swarm3_pct | 0.00 | 0.00 | +0.00 |
| shape.defending.width_m | 16.46 | 16.46 | +0.00 |
| shot.count | 18.83 | 18.83 | +0.00 |
| shot.goals_per_shot | 0.27 | 0.27 | +0.00 |
| shot.mean_distance_m | 9.94 | 9.94 | +0.00 |
| shot.outside_box_pct | 25.95 | 25.95 | +0.00 |
| shot.penalties | 0 | 0 | +0.00 |
| shot.per_10min | 18.81 | 18.81 | +0.00 |
| shot.sot_pct | 47.94 | 47.94 | +0.00 |
| shot.xg | 4.25 | 4.25 | +0.00 |
| shot.xg_per_10min | 4.25 | 4.25 | +0.00 |
| shot.xg_per_shot | 0.23 | 0.23 | +0.00 |
| support.carrier_pct_of_open_play | 23.02 | 23.02 | +0.00 |
| support.cluster_pct | 3.53 | 3.53 | +0.00 |
| support.depth_m | 23.32 | 23.32 | +0.00 |
| support.forward_options_mean | 0.20 | 0.20 | +0.00 |
| support.nearest_option_dist_m | 12.55 | 12.55 | +0.00 |
| support.open_options_mean | 1.09 | 1.09 | +0.00 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 58.91 | 58.91 | +0.00 |
| support.passes_completed_tracked | 141.5 | 141.5 | +0.00 |
| support.release_pass_completed_pct | 84.93 | 84.93 | +0.00 |
| support.releases_per_10min | 12.48 | 12.48 | +0.00 |
| support.run_abandon_per_10min | 0 | 0 | +0.00 |
| support.runs_in_behind_per_10min | 3.33 | 3.33 | +0.00 |
| support.ticks_with_le1_option_pct | 63.71 | 63.71 | +0.00 |
| support.width_m | 16.30 | 16.30 | +0.00 |
| trans.count_per_10min | 30.29 | 30.29 | +0.00 |
| trans.counterpress_pct | 47.06 | 47.06 | +0.00 |
| trans.forward_recovery_speed_mps_0_5s | 6.37 | 6.37 | +0.00 |
| trans.forward_sprint_share_0_5s | 58.30 | 58.30 | +0.00 |
| trans.forward_sprint_share_0_5s_7mps | 45.81 | 45.81 | +0.00 |
| trans.forwards_staying_high_mean | 0.73 | 0.73 | +0.00 |
| trans.in_shape_at_turnover_pct | 51.22 | 51.22 | +0.00 |
| trans.mid_recovery_speed_mps_0_5s | 6.30 | 6.30 | +0.00 |
| trans.mid_sprint_share_0_5s | 57.42 | 57.42 | +0.00 |
| trans.mid_sprint_share_0_5s_7mps | 47.81 | 47.81 | +0.00 |
| trans.outfield_stamina_end_permille | 983.3 | 983.3 | +0.00 |
| trans.pct_outfield_behind_ball_at_3s | 66.07 | 66.07 | +0.00 |
| trans.pct_outfield_behind_ball_at_6s | 73.63 | 73.63 | +0.00 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 12.22 | 12.22 | +0.00 |
| trans.time_to_shape_s | 0.80 | 0.80 | +0.00 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 27.08 | 27.08 | +0.00 |
| trans.time_to_shape_static_s | 0.91 | 0.91 | +0.00 |

Final hashes identical to baseline: true

## 5v5 professional vs professional (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 13.83 | 13.83 | +0.00 |
| aerial.headers_clear | 1.67 | 1.67 | +0.00 |
| aerial.headers_pass | 9.83 | 9.83 | +0.00 |
| aerial.headers_shot | 2.33 | 2.33 | +0.00 |
| aerial.jumps_gk | 9.17 | 9.17 | +0.00 |
| aerial.jumps_outfield | 29 | 29 | +0.00 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.00 | 0.00 | +0.00 |
| collision.any.depth_mean_m | 0.00 | 0.00 | +0.00 |
| collision.any.events_per_min | 0.03 | 0.03 | +0.00 |
| collision.any.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.any.stuck_pairs | 0 | 0 | +0.00 |
| collision.any.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.any.ticks_per_min | 0.13 | 0.13 | +0.00 |
| collision.correction_vel_corrected_p50_mps | 0.34 | 0.34 | +0.00 |
| collision.correction_vel_corrected_p99_mps | 12.39 | 12.39 | +0.00 |
| collision.correction_vel_corrected_pct | 0.13 | 0.13 | +0.00 |
| collision.correction_vel_max_mps | 13.30 | 13.30 | +0.00 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.07 | 0.07 | +0.00 |
| collision.opponent.depth_max_m | 0.00 | 0.00 | +0.00 |
| collision.opponent.depth_mean_m | 0.00 | 0.00 | +0.00 |
| collision.opponent.events_per_min | 0.03 | 0.03 | +0.00 |
| collision.opponent.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.opponent.stuck_pairs | 0 | 0 | +0.00 |
| collision.opponent.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.opponent.ticks_per_min | 0.13 | 0.13 | +0.00 |
| collision.teammate.depth_max_m | 0 | 0 | +0.00 |
| collision.teammate.depth_mean_m | 0 | 0 | +0.00 |
| collision.teammate.events_per_min | 0 | 0 | +0.00 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.teammate.ticks_per_min | 0 | 0 | +0.00 |
| collisions.depth.carrier_episode_mean_ticks | 4 | 4 | +0.00 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 0 | 0 | +0.00 |
| collisions.depth.max_cm | 0.33 | 0.33 | +0.00 |
| collisions.depth.mean_cm | 0.78 | 0.78 | +0.00 |
| collisions.depth.onset_closing_speed_mean_mps | 6.28 | 6.28 | +0.00 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 6.28 | 6.28 | +0.00 |
| collisions.depth.restart_onset_episodes_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| contact.carrier_episodes_per_10min | 18.83 | 18.83 | +0.00 |
| contact.controlled_player_episodes_per_10min | 89.33 | 89.33 | +0.00 |
| contact.episodes_per_10min | 132.3 | 132.3 | +0.00 |
| contact.initiated_per_10min | 66.16 | 66.16 | +0.00 |
| contact.off_ball_episodes_per_10min | 94.66 | 94.66 | +0.00 |
| coord.cruise_over72_pct | 36.46 | 36.46 | +0.00 |
| coord.dual_chaser_pct_of_loose | 22.35 | 22.35 | +0.00 |
| coord.dual_chaser_ticks_per_min | 426.2 | 426.2 | +0.00 |
| coord.engagers3_pct_of_carrier_ticks | 0.01 | 0.01 | +0.00 |
| coord.engagers3_ticks_per_min | 0.12 | 0.12 | +0.00 |
| coord.mark_steal_per_defender_min | 0.30 | 0.30 | +0.00 |
| coord.max_simultaneous_chasers | 4.33 | 4.33 | +0.00 |
| def.interception_events_per_10min | 21.83 | 21.83 | +0.00 |
| def.interceptions_per_10min | 22.17 | 22.17 | +0.00 |
| def.tackle_attempts_per_10min | 31.50 | 31.50 | +0.00 |
| def.tackle_success_pct | 51.56 | 51.56 | +0.00 |
| def.tackles_won_per_10min | 16.33 | 16.33 | +0.00 |
| gk.catch_share_pct | 43.92 | 43.92 | +0.00 |
| gk.catches | 4.83 | 4.83 | +0.00 |
| gk.claims_non_save | 0.83 | 0.83 | +0.00 |
| gk.dive.count | 11.83 | 11.83 | +0.00 |
| gk.dive.down_max_ticks | 40.67 | 40.67 | +0.00 |
| gk.dive.down_mean_ticks | 18.54 | 18.54 | +0.00 |
| gk.dive.duration_max_ticks | 58.17 | 58.17 | +0.00 |
| gk.dive.duration_mean_ticks | 28.31 | 28.31 | +0.00 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0.17 | 0.17 | +0.00 |
| gk.dive.in_goal_scored_pct | 11.01 | 11.01 | +0.00 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 125.8 | 125.8 | +0.00 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 148.3 | 148.3 | +0.00 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0.17 | 0.17 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 15.67 | 15.67 | +0.00 |
| gk.dive.live_ball_down_ticks | 164.2 | 164.2 | +0.00 |
| gk.dive.live_ball_down_ticks_per_10min | 164.2 | 164.2 | +0.00 |
| gk.dive.per_10min | 11.83 | 11.83 | +0.00 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 57.44 | 57.44 | +0.00 |
| gk.excursion_mean_s | 0.31 | 0.31 | +0.00 |
| gk.excursions_gt1s_per_10min | 0.17 | 0.17 | +0.00 |
| gk.gathers | 5.67 | 5.67 | +0.00 |
| gk.goals_conceded | 2.67 | 2.67 | +0.00 |
| gk.goals_conceded_gk_gt3m_off_line | 1.17 | 1.17 | +0.00 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.77 | 1.77 | +0.00 |
| gk.hands.hold_mean_s | 1.50 | 1.50 | +0.00 |
| gk.hands.holds | 5.17 | 5.17 | +0.00 |
| gk.line_dist_at_conceded_shot_mean_m | 2.47 | 2.47 | +0.00 |
| gk.line_dist_max_m | 6.34 | 6.34 | +0.00 |
| gk.line_dist_mean_m | 3.07 | 3.07 | +0.00 |
| gk.parries | 4.67 | 4.67 | +0.00 |
| gk.parry_central_rest_pct | 5.71 | 5.71 | +0.00 |
| gk.pct_outside_6yd | 0.05 | 0.05 | +0.00 |
| gk.pct_outside_box | 0.01 | 0.01 | +0.00 |
| gk.rebound_goals_conceded | 0 | 0 | +0.00 |
| gk.rush_count | 0.17 | 0.17 | +0.00 |
| gk.rush_per_10min | 0.17 | 0.17 | +0.00 |
| gk.saves | 10.17 | 10.17 | +0.00 |
| gk.tips_over | 0.67 | 0.67 | +0.00 |
| match.fouls | 1 | 1 | +0.00 |
| match.goals | 2.67 | 2.67 | +0.00 |
| match.offsides | 0.33 | 0.33 | +0.00 |
| match.passes_completed_pct | 86.34 | 86.34 | +0.00 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 18.33 | 18.33 | +0.00 |
| match.shots_on_target | 9.50 | 9.50 | +0.00 |
| move.accel_from_pos_mean_mps2 | 13.81 | 13.81 | +0.00 |
| move.accel_gt10_pct | 46.60 | 46.60 | +0.00 |
| move.accel_mean_mps2 | 13.72 | 13.72 | +0.00 |
| move.class_time_pct.0 | 12.68 | 12.68 | +0.00 |
| move.class_time_pct.1 | 7.37 | 7.37 | +0.00 |
| move.class_time_pct.2 | 62.66 | 62.66 | +0.00 |
| move.class_time_pct.3 | 17.30 | 17.30 | +0.00 |
| move.dspeed_max_mps_per_tick | 6.51 | 6.51 | +0.00 |
| move.heading_change_p95_deg_per_tick_gt3mps | 5.03 | 5.03 | +0.00 |
| move.heading_change_pct.0_10 | 97.37 | 97.37 | +0.00 |
| move.heading_change_pct.10_45 | 2.61 | 2.61 | +0.00 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | +0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 14.78 | 14.78 | +0.00 |
| move.lateral_accel_mean_mps2 | 9.15 | 9.15 | +0.00 |
| move.reversals_per_player_min | 0.02 | 0.02 | +0.00 |
| move.side_flips_by_class.0_per_player_min | 109.7 | 109.7 | +0.00 |
| move.side_flips_by_class.0_share_pct | 41.54 | 41.54 | +0.00 |
| move.side_flips_by_class.1_per_player_min | 34.31 | 34.31 | +0.00 |
| move.side_flips_by_class.1_share_pct | 7.51 | 7.51 | +0.00 |
| move.side_flips_by_class.2_per_player_min | 22.66 | 22.66 | +0.00 |
| move.side_flips_by_class.2_share_pct | 42.37 | 42.37 | +0.00 |
| move.side_flips_by_class.3_per_player_min | 16.62 | 16.62 | +0.00 |
| move.side_flips_by_class.3_share_pct | 8.58 | 8.58 | +0.00 |
| move.side_flips_cause.desired_per_player_min | 15.17 | 15.17 | +0.00 |
| move.side_flips_cause.filter_per_player_min | 14.61 | 14.61 | +0.00 |
| move.side_flips_cause.limiter_per_player_min | 1.67 | 1.67 | +0.00 |
| move.side_flips_cause.sampler_per_player_min | 2.06 | 2.06 | +0.00 |
| move.side_flips_per_player_min | 33.51 | 33.51 | +0.00 |
| move.side_flips_schmitt_per_player_min | 43.81 | 43.81 | +0.00 |
| move.side_flips_speed_ge3_per_player_min | 42.92 | 42.92 | +0.00 |
| move.side_flips_speed_lt3_per_player_min | 14.07 | 14.07 | +0.00 |
| move.speed_oscillation_pct | 5.67 | 5.67 | +0.00 |
| move.turn_rate_mean_deg_per_s | 116.8 | 116.8 | +0.00 |
| pass.attempts_per_10min | 181.0 | 181.0 | +0.00 |
| pass.clearances_per_10min | 5.17 | 5.17 | +0.00 |
| pass.completion.ground_pct | 93.57 | 93.57 | +0.00 |
| pass.completion.lofted_pct | 36.38 | 36.38 | +0.00 |
| pass.completion.switch_pct | 44.01 | 44.01 | +0.00 |
| pass.completion.through_pct | 88.67 | 88.67 | +0.00 |
| pass.completion_pct | 84.55 | 84.55 | +0.00 |
| pass.forward_share_pct | 54.82 | 54.82 | +0.00 |
| pass.ground_share_pct | 48.30 | 48.30 | +0.00 |
| pass.intercepted_pct | 12.29 | 12.29 | +0.00 |
| pass.lofted_share_pct | 12.61 | 12.61 | +0.00 |
| pass.mean_length_m | 12.05 | 12.05 | +0.00 |
| pass.restart_passes_per_10min | 11.17 | 11.17 | +0.00 |
| pass.switch_share_pct | 2.97 | 2.97 | +0.00 |
| pass.through_share_pct | 39.09 | 39.09 | +0.00 |
| press.closing_down_mean_s | 0.32 | 0.32 | +0.00 |
| press.closing_down_median_s | 0.08 | 0.08 | +0.00 |
| press.closing_down_unpressed_pct | 39.85 | 39.85 | +0.00 |
| press.pressure_share_pct | 35.60 | 35.60 | +0.00 |
| press.receptions_per_10min | 206.0 | 206.0 | +0.00 |
| punish.goal_pct_of_high_turnovers | 9.90 | 9.90 | +0.00 |
| punish.goals_within_10s_per_10min | 1.17 | 1.17 | +0.00 |
| punish.high_turnovers_won_per_10min | 11.50 | 11.50 | +0.00 |
| punish.shot_pct_of_high_turnovers | 38.05 | 38.05 | +0.00 |
| punish.shots_within_10s_per_10min | 4.83 | 4.83 | +0.00 |
| ref.advantages_played | 0.67 | 0.67 | +0.00 |
| ref.blue_cards | 0 | 0 | +0.00 |
| ref.fouls | 1 | 1 | +0.00 |
| ref.fouls.challenge_per_10min | 1.00 | 1.00 | +0.00 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.holding_pushing_per_10min | 0 | 0 | +0.00 |
| ref.fouls.impeding_per_10min | 0 | 0 | +0.00 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 1.00 | 1.00 | +0.00 |
| ref.fouls_per_yellow | 1 | 1 | +0.00 |
| ref.keeper_8s | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0.17 | 0.17 | +0.00 |
| ref.penalties_conceded | 0.17 | 0.17 | +0.00 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0.33 | 0.33 | +0.00 |
| ref.yellow_cards_per_10min | 0.33 | 0.33 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 6.07 | 6.07 | +0.00 |
| shape.attacking.anchor_dist_m.forward | 12.73 | 12.73 | +0.00 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.15 | 1.15 | +0.00 |
| shape.attacking.anchor_dist_m.midfielder | 16.04 | 16.04 | +0.00 |
| shape.attacking.anchor_dist_shape_m.defender | 6.28 | 6.28 | +0.00 |
| shape.attacking.anchor_dist_shape_m.forward | 8.84 | 8.84 | +0.00 |
| shape.attacking.anchor_dist_shape_m.midfielder | 10.85 | 10.85 | +0.00 |
| shape.attacking.bbox_area_m2 | 372.5 | 372.5 | +0.00 |
| shape.attacking.bbox_depth_m | 22.22 | 22.22 | +0.00 |
| shape.attacking.bbox_width_m | 16.50 | 16.50 | +0.00 |
| shape.attacking.length_m | 22.22 | 22.22 | +0.00 |
| shape.attacking.nearest_mate_mean_m | 11.22 | 11.22 | +0.00 |
| shape.attacking.nearest_mate_p10_m | 3.89 | 3.89 | +0.00 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 10.26 | 10.26 | +0.00 |
| shape.attacking.width_m | 16.50 | 16.50 | +0.00 |
| shape.defending.anchor_dist_m.defender | 6.83 | 6.83 | +0.00 |
| shape.defending.anchor_dist_m.forward | 16.01 | 16.01 | +0.00 |
| shape.defending.anchor_dist_m.goalkeeper | 1.32 | 1.32 | +0.00 |
| shape.defending.anchor_dist_m.midfielder | 15.17 | 15.17 | +0.00 |
| shape.defending.anchor_dist_shape_m.defender | 8.15 | 8.15 | +0.00 |
| shape.defending.anchor_dist_shape_m.forward | 9.72 | 9.72 | +0.00 |
| shape.defending.anchor_dist_shape_m.midfielder | 9.84 | 9.84 | +0.00 |
| shape.defending.bbox_area_m2 | 279.8 | 279.8 | +0.00 |
| shape.defending.bbox_depth_m | 16.90 | 16.90 | +0.00 |
| shape.defending.bbox_width_m | 16.11 | 16.11 | +0.00 |
| shape.defending.length_m | 16.90 | 16.90 | +0.00 |
| shape.defending.line_x_std_m | 5.39 | 5.39 | +0.00 |
| shape.defending.line_x_variance_m2 | 47.88 | 47.88 | +0.00 |
| shape.defending.nearest_mate_mean_m | 9.79 | 9.79 | +0.00 |
| shape.defending.nearest_mate_p10_m | 4.04 | 4.04 | +0.00 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 66.62 | 66.62 | +0.00 |
| shape.defending.stretch_m | 8.68 | 8.68 | +0.00 |
| shape.defending.swarm2_pct | 0.52 | 0.52 | +0.00 |
| shape.defending.swarm3_pct | 0 | 0 | +0.00 |
| shape.defending.width_m | 16.11 | 16.11 | +0.00 |
| shot.count | 18.33 | 18.33 | +0.00 |
| shot.goals_per_shot | 0.14 | 0.14 | +0.00 |
| shot.mean_distance_m | 10.07 | 10.07 | +0.00 |
| shot.outside_box_pct | 23.88 | 23.88 | +0.00 |
| shot.penalties | 0.17 | 0.17 | +0.00 |
| shot.per_10min | 18.33 | 18.33 | +0.00 |
| shot.sot_pct | 51.32 | 51.32 | +0.00 |
| shot.xg | 3.99 | 3.99 | +0.00 |
| shot.xg_per_10min | 3.99 | 3.99 | +0.00 |
| shot.xg_per_shot | 0.22 | 0.22 | +0.00 |
| support.carrier_pct_of_open_play | 22.15 | 22.15 | +0.00 |
| support.cluster_pct | 3.78 | 3.78 | +0.00 |
| support.depth_m | 23.32 | 23.32 | +0.00 |
| support.forward_options_mean | 0.22 | 0.22 | +0.00 |
| support.nearest_option_dist_m | 12.63 | 12.63 | +0.00 |
| support.open_options_mean | 1.12 | 1.12 | +0.00 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 59.43 | 59.43 | +0.00 |
| support.passes_completed_tracked | 148.5 | 148.5 | +0.00 |
| support.release_pass_completed_pct | 71.82 | 71.82 | +0.00 |
| support.releases_per_10min | 20.17 | 20.17 | +0.00 |
| support.run_abandon_per_10min | 0.17 | 0.17 | +0.00 |
| support.runs_in_behind_per_10min | 4.67 | 4.67 | +0.00 |
| support.ticks_with_le1_option_pct | 63.00 | 63.00 | +0.00 |
| support.width_m | 15.93 | 15.93 | +0.00 |
| trans.count_per_10min | 38.83 | 38.83 | +0.00 |
| trans.counterpress_pct | 52.79 | 52.79 | +0.00 |
| trans.forward_recovery_speed_mps_0_5s | 6.49 | 6.49 | +0.00 |
| trans.forward_sprint_share_0_5s | 59.85 | 59.85 | +0.00 |
| trans.forward_sprint_share_0_5s_7mps | 48.30 | 48.30 | +0.00 |
| trans.forwards_staying_high_mean | 0.69 | 0.69 | +0.00 |
| trans.in_shape_at_turnover_pct | 52.82 | 52.82 | +0.00 |
| trans.mid_recovery_speed_mps_0_5s | 6.42 | 6.42 | +0.00 |
| trans.mid_sprint_share_0_5s | 60.47 | 60.47 | +0.00 |
| trans.mid_sprint_share_0_5s_7mps | 50.76 | 50.76 | +0.00 |
| trans.outfield_stamina_end_permille | 965.5 | 965.5 | +0.00 |
| trans.pct_outfield_behind_ball_at_3s | 65.32 | 65.32 | +0.00 |
| trans.pct_outfield_behind_ball_at_6s | 70.20 | 70.20 | +0.00 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 15.25 | 15.25 | +0.00 |
| trans.time_to_shape_s | 0.74 | 0.74 | +0.00 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 26.61 | 26.61 | +0.00 |
| trans.time_to_shape_static_s | 0.80 | 0.80 | +0.00 |

Final hashes identical to baseline: true

## 5v5 world_class vs world_class (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 10.50 | 11.17 | +0.67 |
| aerial.headers_clear | 1.50 | 1 | -0.50 |
| aerial.headers_pass | 6.50 | 7 | +0.50 |
| aerial.headers_shot | 2.50 | 3.17 | +0.67 |
| aerial.jumps_gk | 8.83 | 8.50 | -0.33 |
| aerial.jumps_outfield | 24.33 | 25.33 | +1.00 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0 | 0.07 | +0.07 |
| collision.any.depth_mean_m | 0 | 0.07 | +0.07 |
| collision.any.events_per_min | 0 | 0.10 | +0.10 |
| collision.any.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.any.stuck_pairs | 0 | 0 | +0.00 |
| collision.any.ticks_gt1cm_per_min | 0 | 0.03 | +0.03 |
| collision.any.ticks_per_min | 0 | 0.20 | +0.20 |
| collision.correction_vel_corrected_p50_mps | 0.39 | 0.34 | -0.05 |
| collision.correction_vel_corrected_p99_mps | 12.55 | 12.49 | -0.06 |
| collision.correction_vel_corrected_pct | 0.13 | 0.14 | +0.01 |
| collision.correction_vel_max_mps | 14.45 | 13.13 | -1.32 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.08 | 0.08 | -0.00 |
| collision.opponent.depth_max_m | 0 | 0.00 | +0.00 |
| collision.opponent.depth_mean_m | 0 | 0.00 | +0.00 |
| collision.opponent.events_per_min | 0 | 0.03 | +0.03 |
| collision.opponent.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.opponent.stuck_pairs | 0 | 0 | +0.00 |
| collision.opponent.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.opponent.ticks_per_min | 0 | 0.10 | +0.10 |
| collision.teammate.depth_max_m | 0 | 0.04 | +0.04 |
| collision.teammate.depth_mean_m | 0 | 0.04 | +0.04 |
| collision.teammate.events_per_min | 0 | 0.03 | +0.03 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0 | 0.02 | +0.02 |
| collision.teammate.ticks_per_min | 0 | 0.10 | +0.10 |
| collisions.depth.carrier_episode_mean_ticks | n/a | 5 | n/a |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 0 | 0 | +0.00 |
| collisions.depth.max_cm | 0 | 7.41 | +7.41 |
| collisions.depth.mean_cm | n/a | 11.05 | n/a |
| collisions.depth.onset_closing_speed_mean_mps | n/a | 1.66 | n/a |
| collisions.depth.onset_closing_speed_shallow_mean_mps | n/a | 1.66 | n/a |
| collisions.depth.restart_onset_episodes_per_10min | 0 | 0.33 | +0.33 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0 | 0.33 | +0.33 |
| collisions.depth.ticks_gt5cm_per_10min | 0 | 0.33 | +0.33 |
| contact.carrier_episodes_per_10min | 18.97 | 23.83 | +4.85 |
| contact.controlled_player_episodes_per_10min | 87.05 | 98.64 | +11.59 |
| contact.episodes_per_10min | 130.2 | 144.3 | +14.13 |
| contact.initiated_per_10min | 65.08 | 72.15 | +7.06 |
| contact.off_ball_episodes_per_10min | 92.22 | 96.64 | +4.42 |
| coord.cruise_over72_pct | 36.47 | 37.56 | +1.09 |
| coord.dual_chaser_pct_of_loose | 22.34 | 22.30 | -0.04 |
| coord.dual_chaser_ticks_per_min | 439.4 | 435.5 | -3.88 |
| coord.engagers3_pct_of_carrier_ticks | 0.10 | 0.69 | +0.60 |
| coord.engagers3_ticks_per_min | 0.85 | 5.75 | +4.90 |
| coord.mark_steal_per_defender_min | 0.13 | 0.20 | +0.07 |
| coord.max_simultaneous_chasers | 4.50 | 4.33 | -0.17 |
| def.interception_events_per_10min | 14.65 | 15.00 | +0.35 |
| def.interceptions_per_10min | 19.48 | 17.99 | -1.48 |
| def.tackle_attempts_per_10min | 35.45 | 40.99 | +5.54 |
| def.tackle_success_pct | 61.54 | 67.38 | +5.84 |
| def.tackles_won_per_10min | 22.13 | 27.83 | +5.69 |
| gk.catch_share_pct | 48.52 | 56.18 | +7.66 |
| gk.catches | 3.33 | 4.50 | +1.17 |
| gk.claims_non_save | 0.50 | 0.33 | -0.17 |
| gk.dive.count | 11.83 | 9.67 | -2.17 |
| gk.dive.down_max_ticks | 40.33 | 43.17 | +2.83 |
| gk.dive.down_mean_ticks | 13.77 | 20.41 | +6.64 |
| gk.dive.duration_max_ticks | 58.83 | 62.83 | +4.00 |
| gk.dive.duration_mean_ticks | 27.37 | 31.58 | +4.21 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0 | 0 | +0.00 |
| gk.dive.in_goal_scored_pct | 13.33 | 11.09 | -2.25 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 122.0 | 104.8 | -17.21 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 146.3 | 114.6 | -31.70 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 22.49 | 17.33 | -5.16 |
| gk.dive.live_ball_down_ticks | 169 | 132 | -37.00 |
| gk.dive.live_ball_down_ticks_per_10min | 168.8 | 132.0 | -36.85 |
| gk.dive.per_10min | 11.82 | 9.66 | -2.16 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 55.06 | 62.70 | +7.65 |
| gk.excursion_mean_s | 0.02 | 0.03 | +0.00 |
| gk.excursions_gt1s_per_10min | 0 | 0 | +0.00 |
| gk.gathers | 3.67 | 4.83 | +1.17 |
| gk.goals_conceded | 3.83 | 2.67 | -1.17 |
| gk.goals_conceded_gk_gt3m_off_line | 2.50 | 1.83 | -0.67 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 2.25 | 1.91 | -0.34 |
| gk.hands.hold_mean_s | 1.62 | 1.66 | +0.03 |
| gk.hands.holds | 3.50 | 4.50 | +1.00 |
| gk.line_dist_at_conceded_shot_mean_m | 2.76 | 2.64 | -0.11 |
| gk.line_dist_max_m | 5.33 | 5.32 | -0.01 |
| gk.line_dist_mean_m | 3.06 | 3.06 | +0.00 |
| gk.parries | 3.67 | 3 | -0.67 |
| gk.parry_central_rest_pct | 0 | 0 | +0.00 |
| gk.pct_outside_6yd | 0.00 | 0.00 | +0.00 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0.17 | 0 | -0.17 |
| gk.rush_count | 0.17 | 0.17 | +0.00 |
| gk.rush_per_10min | 0.17 | 0.17 | +0.00 |
| gk.saves | 7.67 | 8 | +0.33 |
| gk.tips_over | 0.67 | 0.50 | -0.17 |
| match.fouls | 1.50 | 1.67 | +0.17 |
| match.goals | 3.83 | 2.67 | -1.17 |
| match.offsides | 0.17 | 0.67 | +0.50 |
| match.passes_completed_pct | 89.47 | 89.51 | +0.04 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 17.50 | 13.17 | -4.33 |
| match.shots_on_target | 8.50 | 8.33 | -0.17 |
| move.accel_from_pos_mean_mps2 | 14.56 | 14.47 | -0.09 |
| move.accel_gt10_pct | 49.58 | 49.10 | -0.48 |
| move.accel_mean_mps2 | 14.45 | 14.33 | -0.12 |
| move.class_time_pct.0 | 12.76 | 12.74 | -0.02 |
| move.class_time_pct.1 | 7.26 | 7.98 | +0.73 |
| move.class_time_pct.2 | 62.76 | 62.77 | +0.01 |
| move.class_time_pct.3 | 17.22 | 16.51 | -0.71 |
| move.dspeed_max_mps_per_tick | 6.37 | 6.24 | -0.13 |
| move.heading_change_p95_deg_per_tick_gt3mps | 5.11 | 5.13 | +0.02 |
| move.heading_change_pct.0_10 | 97.27 | 97.30 | +0.04 |
| move.heading_change_pct.10_45 | 2.73 | 2.69 | -0.04 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | +0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 15.69 | 15.80 | +0.11 |
| move.lateral_accel_mean_mps2 | 9.56 | 9.61 | +0.06 |
| move.reversals_per_player_min | 0.01 | 0.01 | +0.01 |
| move.side_flips_by_class.0_per_player_min | 115.5 | 112.2 | -3.26 |
| move.side_flips_by_class.0_share_pct | 41.02 | 39.80 | -1.22 |
| move.side_flips_by_class.1_per_player_min | 33.00 | 37.09 | +4.09 |
| move.side_flips_by_class.1_share_pct | 6.70 | 8.25 | +1.55 |
| move.side_flips_by_class.2_per_player_min | 24.75 | 24.67 | -0.09 |
| move.side_flips_by_class.2_share_pct | 43.23 | 43.08 | -0.15 |
| move.side_flips_by_class.3_per_player_min | 18.88 | 19.21 | +0.34 |
| move.side_flips_by_class.3_share_pct | 9.06 | 8.87 | -0.19 |
| move.side_flips_cause.desired_per_player_min | 15.86 | 15.64 | -0.23 |
| move.side_flips_cause.filter_per_player_min | 15.97 | 16.10 | +0.13 |
| move.side_flips_cause.limiter_per_player_min | 1.82 | 1.78 | -0.04 |
| move.side_flips_cause.sampler_per_player_min | 2.27 | 2.41 | +0.14 |
| move.side_flips_per_player_min | 35.92 | 35.92 | +0.00 |
| move.side_flips_schmitt_per_player_min | 45.21 | 46.83 | +1.62 |
| move.side_flips_speed_ge3_per_player_min | 45.87 | 45.37 | -0.50 |
| move.side_flips_speed_lt3_per_player_min | 14.95 | 15.70 | +0.75 |
| move.speed_oscillation_pct | 5.92 | 5.88 | -0.04 |
| move.turn_rate_mean_deg_per_s | 121.5 | 121.2 | -0.36 |
| pass.attempts_per_10min | 194.8 | 197.6 | +2.85 |
| pass.clearances_per_10min | 3.83 | 4.17 | +0.34 |
| pass.completion.ground_pct | 93.67 | 94.21 | +0.54 |
| pass.completion.lofted_pct | 32.26 | 45.08 | +12.83 |
| pass.completion.switch_pct | 46.30 | 68.06 | +21.76 |
| pass.completion.through_pct | 90.98 | 88.90 | -2.08 |
| pass.completion_pct | 86.91 | 88.25 | +1.34 |
| pass.forward_share_pct | 52.25 | 54.69 | +2.44 |
| pass.ground_share_pct | 55.74 | 55.10 | -0.64 |
| pass.intercepted_pct | 10.10 | 9.10 | -1.00 |
| pass.lofted_share_pct | 9.57 | 8.28 | -1.30 |
| pass.mean_length_m | 11.41 | 11.55 | +0.14 |
| pass.restart_passes_per_10min | 14.81 | 13.83 | -0.99 |
| pass.switch_share_pct | 1.98 | 1.04 | -0.94 |
| pass.through_share_pct | 34.69 | 36.63 | +1.94 |
| press.closing_down_mean_s | 0.32 | 0.33 | +0.01 |
| press.closing_down_median_s | 0.08 | 0.07 | -0.01 |
| press.closing_down_unpressed_pct | 44.35 | 44.12 | -0.23 |
| press.pressure_share_pct | 31.14 | 32.36 | +1.21 |
| press.receptions_per_10min | 226.9 | 230.6 | +3.72 |
| punish.goal_pct_of_high_turnovers | 4.33 | 11.22 | +6.88 |
| punish.goals_within_10s_per_10min | 0.67 | 1.17 | +0.50 |
| punish.high_turnovers_won_per_10min | 12.48 | 13.16 | +0.68 |
| punish.shot_pct_of_high_turnovers | 44.41 | 42.73 | -1.68 |
| punish.shots_within_10s_per_10min | 5.83 | 4.83 | -0.99 |
| ref.advantages_played | 0.50 | 0.50 | +0.00 |
| ref.blue_cards | 0 | 0 | +0.00 |
| ref.fouls | 1.50 | 1.67 | +0.17 |
| ref.fouls.challenge_per_10min | 1.50 | 1.17 | -0.33 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.holding_pushing_per_10min | 0 | 0.33 | +0.33 |
| ref.fouls.impeding_per_10min | 0 | 0.17 | +0.17 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 1.50 | 1.67 | +0.17 |
| ref.fouls_per_yellow | 2 | 3.50 | +1.50 |
| ref.keeper_8s | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0.17 | 0 | -0.17 |
| ref.penalties_conceded | 0.17 | 0 | -0.17 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0.33 | 0.33 | +0.00 |
| ref.yellow_cards_per_10min | 0.33 | 0.33 | -0.00 |
| shape.attacking.anchor_dist_m.defender | 6.39 | 6.52 | +0.13 |
| shape.attacking.anchor_dist_m.forward | 13.10 | 13.45 | +0.35 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.15 | 1.15 | +0.01 |
| shape.attacking.anchor_dist_m.midfielder | 15.58 | 15.18 | -0.40 |
| shape.attacking.anchor_dist_shape_m.defender | 6.76 | 6.62 | -0.14 |
| shape.attacking.anchor_dist_shape_m.forward | 9.57 | 9.63 | +0.07 |
| shape.attacking.anchor_dist_shape_m.midfielder | 10.41 | 10.17 | -0.24 |
| shape.attacking.bbox_area_m2 | 352.4 | 333.0 | -19.41 |
| shape.attacking.bbox_depth_m | 21.66 | 21.01 | -0.66 |
| shape.attacking.bbox_width_m | 15.93 | 15.46 | -0.47 |
| shape.attacking.length_m | 21.66 | 21.01 | -0.66 |
| shape.attacking.nearest_mate_mean_m | 10.88 | 10.52 | -0.36 |
| shape.attacking.nearest_mate_p10_m | 3.68 | 3.44 | -0.23 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 9.98 | 9.67 | -0.31 |
| shape.attacking.width_m | 15.93 | 15.46 | -0.47 |
| shape.defending.anchor_dist_m.defender | 6.85 | 6.97 | +0.12 |
| shape.defending.anchor_dist_m.forward | 16.21 | 15.42 | -0.79 |
| shape.defending.anchor_dist_m.goalkeeper | 1.38 | 1.34 | -0.03 |
| shape.defending.anchor_dist_m.midfielder | 14.10 | 14.00 | -0.10 |
| shape.defending.anchor_dist_shape_m.defender | 8.41 | 8.15 | -0.26 |
| shape.defending.anchor_dist_shape_m.forward | 9.81 | 9.89 | +0.08 |
| shape.defending.anchor_dist_shape_m.midfielder | 8.88 | 9.19 | +0.31 |
| shape.defending.bbox_area_m2 | 272.6 | 271.3 | -1.27 |
| shape.defending.bbox_depth_m | 16.56 | 17.02 | +0.46 |
| shape.defending.bbox_width_m | 16.08 | 15.67 | -0.41 |
| shape.defending.length_m | 16.56 | 17.02 | +0.46 |
| shape.defending.line_x_std_m | 5.15 | 5.54 | +0.38 |
| shape.defending.line_x_variance_m2 | 45.33 | 51.06 | +5.73 |
| shape.defending.nearest_mate_mean_m | 9.69 | 9.63 | -0.07 |
| shape.defending.nearest_mate_p10_m | 3.99 | 3.66 | -0.33 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 66.63 | 68.30 | +1.68 |
| shape.defending.stretch_m | 8.57 | 8.59 | +0.02 |
| shape.defending.swarm2_pct | 0.54 | 2.01 | +1.48 |
| shape.defending.swarm3_pct | 0 | 0.06 | +0.06 |
| shape.defending.width_m | 16.08 | 15.67 | -0.41 |
| shot.count | 17.50 | 13.17 | -4.33 |
| shot.goals_per_shot | 0.20 | 0.21 | +0.01 |
| shot.mean_distance_m | 10.00 | 9.71 | -0.28 |
| shot.outside_box_pct | 12.74 | 20.30 | +7.56 |
| shot.penalties | 0.17 | 0 | -0.17 |
| shot.per_10min | 17.48 | 13.16 | -4.31 |
| shot.sot_pct | 46.32 | 60.86 | +14.54 |
| shot.xg | 3.78 | 2.90 | -0.88 |
| shot.xg_per_10min | 3.78 | 2.90 | -0.88 |
| shot.xg_per_shot | 0.21 | 0.22 | +0.01 |
| support.carrier_pct_of_open_play | 21.75 | 21.63 | -0.12 |
| support.cluster_pct | 5.58 | 5.86 | +0.28 |
| support.depth_m | 22.58 | 22.29 | -0.29 |
| support.forward_options_mean | 0.20 | 0.23 | +0.03 |
| support.nearest_option_dist_m | 12.50 | 12.30 | -0.20 |
| support.open_options_mean | 1.16 | 1.14 | -0.01 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 66.63 | 65.08 | -1.55 |
| support.passes_completed_tracked | 166.2 | 170 | +3.83 |
| support.release_pass_completed_pct | 73.53 | 68.27 | -5.25 |
| support.releases_per_10min | 20.80 | 22.49 | +1.69 |
| support.run_abandon_per_10min | 0 | 0 | +0.00 |
| support.runs_in_behind_per_10min | 2.66 | 5.17 | +2.50 |
| support.ticks_with_le1_option_pct | 61.72 | 63.11 | +1.39 |
| support.width_m | 15.22 | 14.89 | -0.32 |
| trans.count_per_10min | 38.45 | 41.82 | +3.37 |
| trans.counterpress_pct | 55.76 | 56.11 | +0.35 |
| trans.forward_recovery_speed_mps_0_5s | 6.36 | 6.34 | -0.02 |
| trans.forward_sprint_share_0_5s | 57.74 | 57.62 | -0.13 |
| trans.forward_sprint_share_0_5s_7mps | 46.40 | 46.74 | +0.34 |
| trans.forwards_staying_high_mean | 0.87 | 0.80 | -0.07 |
| trans.in_shape_at_turnover_pct | 57.06 | 60.75 | +3.70 |
| trans.mid_recovery_speed_mps_0_5s | 6.18 | 6.23 | +0.05 |
| trans.mid_sprint_share_0_5s | 55.70 | 56.89 | +1.19 |
| trans.mid_sprint_share_0_5s_7mps | 46.01 | 47.80 | +1.80 |
| trans.outfield_stamina_end_permille | 958.0 | 934.8 | -23.29 |
| trans.pct_outfield_behind_ball_at_3s | 65.70 | 65.37 | -0.33 |
| trans.pct_outfield_behind_ball_at_6s | 66.30 | 71.87 | +5.56 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 15.45 | 16.75 | +1.30 |
| trans.time_to_shape_s | 0.47 | 0.54 | +0.07 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 26.91 | 26.72 | -0.18 |
| trans.time_to_shape_static_s | 0.65 | 0.53 | -0.12 |

Final hashes identical to baseline: false

## 5v5 legendary vs legendary (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 13.17 | 10.33 | -2.83 |
| aerial.headers_clear | 2.50 | 1.50 | -1.00 |
| aerial.headers_pass | 8.67 | 7.33 | -1.33 |
| aerial.headers_shot | 2 | 1.50 | -0.50 |
| aerial.jumps_gk | 8.83 | 3.33 | -5.50 |
| aerial.jumps_outfield | 26.33 | 23.50 | -2.83 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0 | 0.15 | +0.15 |
| collision.any.depth_mean_m | 0 | 0.15 | +0.15 |
| collision.any.events_per_min | 0 | 0.10 | +0.10 |
| collision.any.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.any.stuck_pairs | 0 | 0 | +0.00 |
| collision.any.ticks_gt1cm_per_min | 0 | 0.10 | +0.10 |
| collision.any.ticks_per_min | 0 | 0.10 | +0.10 |
| collision.correction_vel_corrected_p50_mps | 0.35 | 0.37 | +0.02 |
| collision.correction_vel_corrected_p99_mps | 12.77 | 12.61 | -0.15 |
| collision.correction_vel_corrected_pct | 0.11 | 0.14 | +0.04 |
| collision.correction_vel_max_mps | 14.12 | 13.81 | -0.30 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.06 | 0.09 | +0.03 |
| collision.opponent.depth_max_m | 0 | 0 | +0.00 |
| collision.opponent.depth_mean_m | 0 | 0 | +0.00 |
| collision.opponent.events_per_min | 0 | 0 | +0.00 |
| collision.opponent.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.opponent.stuck_pairs | 0 | 0 | +0.00 |
| collision.opponent.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.opponent.ticks_per_min | 0 | 0 | +0.00 |
| collision.teammate.depth_max_m | 0 | 0.11 | +0.11 |
| collision.teammate.depth_mean_m | 0 | 0.11 | +0.11 |
| collision.teammate.events_per_min | 0 | 0.05 | +0.05 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0 | 0.05 | +0.05 |
| collision.teammate.ticks_per_min | 0 | 0.05 | +0.05 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 0 | 0 | +0.00 |
| collisions.depth.max_cm | 0 | 14.67 | +14.67 |
| collisions.depth.mean_cm | n/a | 22.00 | n/a |
| collisions.depth.restart_onset_episodes_per_10min | 0 | 1.00 | +1.00 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0 | 1.00 | +1.00 |
| collisions.depth.ticks_gt5cm_per_10min | 0 | 1.00 | +1.00 |
| contact.carrier_episodes_per_10min | 17.31 | 30.10 | +12.79 |
| contact.controlled_player_episodes_per_10min | 78.56 | 109.1 | +30.55 |
| contact.episodes_per_10min | 116.8 | 158.3 | +41.49 |
| contact.initiated_per_10min | 58.42 | 79.17 | +20.75 |
| contact.off_ball_episodes_per_10min | 82.22 | 98.13 | +15.91 |
| coord.cruise_over72_pct | 36.47 | 36.99 | +0.52 |
| coord.dual_chaser_pct_of_loose | 21.67 | 23.19 | +1.51 |
| coord.dual_chaser_ticks_per_min | 434.0 | 470.4 | +36.37 |
| coord.engagers3_pct_of_carrier_ticks | 0.11 | 1.81 | +1.69 |
| coord.engagers3_ticks_per_min | 0.90 | 14.14 | +13.24 |
| coord.mark_steal_per_defender_min | 0.38 | 0.19 | -0.19 |
| coord.max_simultaneous_chasers | 4.67 | 4.83 | +0.17 |
| def.interception_events_per_10min | 16.47 | 21.96 | +5.48 |
| def.interceptions_per_10min | 19.14 | 23.12 | +3.99 |
| def.tackle_attempts_per_10min | 32.28 | 46.74 | +14.45 |
| def.tackle_success_pct | 63.41 | 63.48 | +0.06 |
| def.tackles_won_per_10min | 20.47 | 29.44 | +8.97 |
| gk.catch_share_pct | 37.96 | 57.30 | +19.34 |
| gk.catches | 3 | 2.33 | -0.67 |
| gk.claims_non_save | 1.33 | 1 | -0.33 |
| gk.dive.count | 11.33 | 7 | -4.33 |
| gk.dive.down_max_ticks | 31.17 | 31.17 | -0.00 |
| gk.dive.down_mean_ticks | 13.73 | 18.51 | +4.78 |
| gk.dive.duration_max_ticks | 43.33 | 39.83 | -3.50 |
| gk.dive.duration_mean_ticks | 24.24 | 25.40 | +1.16 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0 | 0 | +0.00 |
| gk.dive.in_goal_scored_pct | 13.70 | 28.31 | +14.61 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 122.4 | 63.85 | -58.53 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 138.4 | 68.84 | -69.53 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 23.63 | 11.64 | -11.99 |
| gk.dive.live_ball_down_ticks | 162.2 | 80.67 | -81.50 |
| gk.dive.live_ball_down_ticks_per_10min | 162.0 | 80.48 | -81.53 |
| gk.dive.per_10min | 11.32 | 6.98 | -4.34 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 51.29 | 54.75 | +3.46 |
| gk.excursion_mean_s | 0.21 | 0.22 | +0.01 |
| gk.excursions_gt1s_per_10min | 0 | 0 | +0.00 |
| gk.gathers | 4.33 | 3.33 | -1.00 |
| gk.goals_conceded | 3 | 3.50 | +0.50 |
| gk.goals_conceded_gk_gt3m_off_line | 1.67 | 1.83 | +0.17 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.84 | 1.44 | -0.41 |
| gk.hands.hold_mean_s | 1.37 | 1.40 | +0.03 |
| gk.hands.holds | 3.67 | 2.83 | -0.83 |
| gk.line_dist_at_conceded_shot_mean_m | 3.43 | 3.23 | -0.20 |
| gk.line_dist_max_m | 5.61 | 5.66 | +0.06 |
| gk.line_dist_mean_m | 3.09 | 3.10 | +0.01 |
| gk.parries | 4.67 | 1.67 | -3.00 |
| gk.parry_central_rest_pct | 0 | 0 | +0.00 |
| gk.pct_outside_6yd | 0.03 | 0.05 | +0.02 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0.17 | 0 | -0.17 |
| gk.rush_count | 0.67 | 0.50 | -0.17 |
| gk.rush_per_10min | 0.67 | 0.50 | -0.17 |
| gk.saves | 8.17 | 4 | -4.17 |
| gk.tips_over | 0.50 | 0 | -0.50 |
| match.fouls | 2 | 2.67 | +0.67 |
| match.goals | 3 | 3.50 | +0.50 |
| match.offsides | 0.83 | 0.50 | -0.33 |
| match.passes_completed_pct | 89.36 | 87.64 | -1.72 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 15.83 | 9.33 | -6.50 |
| match.shots_on_target | 8.33 | 7.17 | -1.17 |
| move.accel_from_pos_mean_mps2 | 14.42 | 14.81 | +0.39 |
| move.accel_gt10_pct | 48.96 | 50.19 | +1.24 |
| move.accel_mean_mps2 | 14.31 | 14.66 | +0.35 |
| move.class_time_pct.0 | 12.89 | 12.91 | +0.02 |
| move.class_time_pct.1 | 7.16 | 8.45 | +1.29 |
| move.class_time_pct.2 | 62.47 | 62.03 | -0.43 |
| move.class_time_pct.3 | 17.49 | 16.61 | -0.88 |
| move.dspeed_max_mps_per_tick | 6.63 | 6.37 | -0.26 |
| move.heading_change_p95_deg_per_tick_gt3mps | 5.15 | 5.20 | +0.04 |
| move.heading_change_pct.0_10 | 97.21 | 97.14 | -0.07 |
| move.heading_change_pct.10_45 | 2.78 | 2.85 | +0.07 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | +0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | -0.00 |
| move.heading_sign_flips_per_player_min | 15.47 | 16.95 | +1.48 |
| move.lateral_accel_mean_mps2 | 9.50 | 9.82 | +0.32 |
| move.reversals_per_player_min | 0.01 | 0.01 | -0.00 |
| move.side_flips_by_class.0_per_player_min | 109.8 | 120.0 | +10.17 |
| move.side_flips_by_class.0_share_pct | 40.50 | 39.88 | -0.62 |
| move.side_flips_by_class.1_per_player_min | 35.09 | 42.33 | +7.23 |
| move.side_flips_by_class.1_share_pct | 7.20 | 9.20 | +2.00 |
| move.side_flips_by_class.2_per_player_min | 24.26 | 26.61 | +2.35 |
| move.side_flips_by_class.2_share_pct | 43.37 | 42.46 | -0.91 |
| move.side_flips_by_class.3_per_player_min | 17.82 | 19.80 | +1.98 |
| move.side_flips_by_class.3_share_pct | 8.93 | 8.47 | -0.46 |
| move.side_flips_cause.desired_per_player_min | 15.77 | 17.36 | +1.59 |
| move.side_flips_cause.filter_per_player_min | 15.50 | 16.65 | +1.15 |
| move.side_flips_cause.limiter_per_player_min | 1.55 | 1.88 | +0.33 |
| move.side_flips_cause.sampler_per_player_min | 2.13 | 2.96 | +0.83 |
| move.side_flips_per_player_min | 34.95 | 38.85 | +3.90 |
| move.side_flips_schmitt_per_player_min | 45.00 | 48.34 | +3.34 |
| move.side_flips_speed_ge3_per_player_min | 44.30 | 48.71 | +4.41 |
| move.side_flips_speed_lt3_per_player_min | 15.45 | 17.70 | +2.24 |
| move.speed_oscillation_pct | 5.82 | 6.06 | +0.24 |
| move.turn_rate_mean_deg_per_s | 121.6 | 124.7 | +3.07 |
| pass.attempts_per_10min | 200.7 | 214.9 | +14.22 |
| pass.clearances_per_10min | 5.16 | 5.16 | -0.00 |
| pass.completion.ground_pct | 95.28 | 94.70 | -0.58 |
| pass.completion.lofted_pct | 36.56 | 42.22 | +5.65 |
| pass.completion.switch_pct | 41.11 | 67.86 | +26.75 |
| pass.completion.through_pct | 89.36 | 85.63 | -3.73 |
| pass.completion_pct | 87.92 | 86.57 | -1.35 |
| pass.forward_share_pct | 53.95 | 51.00 | -2.95 |
| pass.ground_share_pct | 55.07 | 54.84 | -0.23 |
| pass.intercepted_pct | 9.59 | 10.82 | +1.24 |
| pass.lofted_share_pct | 9.06 | 9.04 | -0.03 |
| pass.mean_length_m | 11.51 | 11.06 | -0.45 |
| pass.restart_passes_per_10min | 13.32 | 12.81 | -0.51 |
| pass.switch_share_pct | 2.09 | 1.63 | -0.46 |
| pass.through_share_pct | 35.87 | 36.12 | +0.25 |
| press.closing_down_mean_s | 0.33 | 0.30 | -0.03 |
| press.closing_down_median_s | 0.06 | 0.05 | -0.02 |
| press.closing_down_unpressed_pct | 48.58 | 44.43 | -4.14 |
| press.pressure_share_pct | 28.35 | 35.01 | +6.65 |
| press.receptions_per_10min | 232.2 | 247.7 | +15.53 |
| punish.goal_pct_of_high_turnovers | 9.50 | 13.64 | +4.14 |
| punish.goals_within_10s_per_10min | 1.16 | 1.83 | +0.67 |
| punish.high_turnovers_won_per_10min | 12.15 | 12.81 | +0.66 |
| punish.shot_pct_of_high_turnovers | 52.01 | 24.87 | -27.14 |
| punish.shots_within_10s_per_10min | 6.49 | 3.82 | -2.67 |
| ref.advantages_played | 1.50 | 1.67 | +0.17 |
| ref.blue_cards | 0 | 0 | +0.00 |
| ref.fouls | 2 | 2.67 | +0.67 |
| ref.fouls.challenge_per_10min | 1.67 | 2.00 | +0.33 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.holding_pushing_per_10min | 0.17 | 0.33 | +0.17 |
| ref.fouls.impeding_per_10min | 0.17 | 0.33 | +0.17 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 2 | 2.66 | +0.66 |
| ref.fouls_per_yellow | 3.50 | 3 | -0.50 |
| ref.keeper_8s | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0.33 | 0.33 | +0.00 |
| ref.penalties_conceded | 0.33 | 0.33 | +0.00 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0.33 | 0.17 | -0.17 |
| ref.yellow_cards_per_10min | 0.33 | 0.17 | -0.17 |
| shape.attacking.anchor_dist_m.defender | 6.20 | 5.78 | -0.42 |
| shape.attacking.anchor_dist_m.forward | 13.14 | 13.19 | +0.05 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.16 | 1.13 | -0.03 |
| shape.attacking.anchor_dist_m.midfielder | 15.83 | 15.81 | -0.02 |
| shape.attacking.anchor_dist_shape_m.defender | 6.33 | 6.21 | -0.13 |
| shape.attacking.anchor_dist_shape_m.forward | 9.19 | 9.73 | +0.54 |
| shape.attacking.anchor_dist_shape_m.midfielder | 10.88 | 11.64 | +0.76 |
| shape.attacking.bbox_area_m2 | 349.6 | 330.5 | -19.15 |
| shape.attacking.bbox_depth_m | 21.54 | 20.46 | -1.08 |
| shape.attacking.bbox_width_m | 15.96 | 15.54 | -0.42 |
| shape.attacking.length_m | 21.54 | 20.46 | -1.08 |
| shape.attacking.nearest_mate_mean_m | 10.89 | 10.44 | -0.45 |
| shape.attacking.nearest_mate_p10_m | 3.79 | 3.32 | -0.47 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 9.92 | 9.51 | -0.41 |
| shape.attacking.width_m | 15.96 | 15.54 | -0.42 |
| shape.defending.anchor_dist_m.defender | 6.60 | 6.65 | +0.04 |
| shape.defending.anchor_dist_m.forward | 15.41 | 15.03 | -0.38 |
| shape.defending.anchor_dist_m.goalkeeper | 1.34 | 1.32 | -0.01 |
| shape.defending.anchor_dist_m.midfielder | 14.26 | 14.33 | +0.07 |
| shape.defending.anchor_dist_shape_m.defender | 8.00 | 8.21 | +0.21 |
| shape.defending.anchor_dist_shape_m.forward | 9.50 | 10.19 | +0.69 |
| shape.defending.anchor_dist_shape_m.midfielder | 9.30 | 10.25 | +0.95 |
| shape.defending.bbox_area_m2 | 278.9 | 254.0 | -24.87 |
| shape.defending.bbox_depth_m | 17.05 | 16.10 | -0.95 |
| shape.defending.bbox_width_m | 15.93 | 15.46 | -0.47 |
| shape.defending.length_m | 17.05 | 16.10 | -0.95 |
| shape.defending.line_x_std_m | 5.27 | 5.20 | -0.07 |
| shape.defending.line_x_variance_m2 | 45.78 | 43.95 | -1.83 |
| shape.defending.nearest_mate_mean_m | 9.88 | 9.35 | -0.53 |
| shape.defending.nearest_mate_p10_m | 4.15 | 3.26 | -0.89 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 66.52 | 67.21 | +0.69 |
| shape.defending.stretch_m | 8.63 | 8.29 | -0.34 |
| shape.defending.swarm2_pct | 0.78 | 3.56 | +2.78 |
| shape.defending.swarm3_pct | 0 | 0.21 | +0.21 |
| shape.defending.width_m | 15.93 | 15.46 | -0.47 |
| shot.count | 15.83 | 9.33 | -6.50 |
| shot.goals_per_shot | 0.20 | 0.38 | +0.18 |
| shot.mean_distance_m | 9.44 | 9.26 | -0.19 |
| shot.outside_box_pct | 7.28 | 4.42 | -2.87 |
| shot.penalties | 0.33 | 0.33 | +0.00 |
| shot.per_10min | 15.82 | 9.31 | -6.50 |
| shot.sot_pct | 53.02 | 76.59 | +23.58 |
| shot.xg | 3.72 | 2.36 | -1.36 |
| shot.xg_per_10min | 3.71 | 2.35 | -1.36 |
| shot.xg_per_shot | 0.23 | 0.25 | +0.01 |
| support.carrier_pct_of_open_play | 21.33 | 21.15 | -0.18 |
| support.cluster_pct | 3.86 | 5.81 | +1.95 |
| support.depth_m | 22.80 | 21.70 | -1.10 |
| support.forward_options_mean | 0.22 | 0.19 | -0.03 |
| support.nearest_option_dist_m | 12.28 | 12.39 | +0.11 |
| support.open_options_mean | 1.19 | 1.07 | -0.11 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 66.78 | 63.50 | -3.29 |
| support.passes_completed_tracked | 172.7 | 183.2 | +10.50 |
| support.release_pass_completed_pct | 62.99 | 55.33 | -7.66 |
| support.releases_per_10min | 16.81 | 24.78 | +7.98 |
| support.run_abandon_per_10min | 0 | 0.33 | +0.33 |
| support.runs_in_behind_per_10min | 3.33 | 5.49 | +2.16 |
| support.ticks_with_le1_option_pct | 61.39 | 65.61 | +4.23 |
| support.width_m | 15.59 | 15.06 | -0.53 |
| trans.count_per_10min | 38.44 | 45.91 | +7.47 |
| trans.counterpress_pct | 56.17 | 60.90 | +4.73 |
| trans.forward_recovery_speed_mps_0_5s | 6.32 | 6.45 | +0.13 |
| trans.forward_sprint_share_0_5s | 57.01 | 59.23 | +2.22 |
| trans.forward_sprint_share_0_5s_7mps | 46.93 | 48.78 | +1.85 |
| trans.forwards_staying_high_mean | 0.78 | 0.81 | +0.03 |
| trans.in_shape_at_turnover_pct | 52.17 | 48.33 | -3.84 |
| trans.mid_recovery_speed_mps_0_5s | 6.29 | 6.36 | +0.08 |
| trans.mid_sprint_share_0_5s | 58.55 | 59.49 | +0.94 |
| trans.mid_sprint_share_0_5s_7mps | 48.99 | 50.29 | +1.30 |
| trans.outfield_stamina_end_permille | 920.5 | 880.4 | -40.17 |
| trans.pct_outfield_behind_ball_at_3s | 63.56 | 62.96 | -0.60 |
| trans.pct_outfield_behind_ball_at_6s | 68.99 | 63.68 | -5.31 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 16.75 | 16.54 | -0.21 |
| trans.time_to_shape_s | 0.61 | 0.59 | -0.02 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 28.61 | 23.84 | -4.77 |
| trans.time_to_shape_static_s | 0.49 | 0.58 | +0.08 |

Final hashes identical to baseline: false

## 11v11 amateur vs amateur (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 12.50 | 12.50 | +0.00 |
| aerial.headers_clear | 0.50 | 0.50 | +0.00 |
| aerial.headers_pass | 10.83 | 10.83 | +0.00 |
| aerial.headers_shot | 1.17 | 1.17 | +0.00 |
| aerial.jumps_gk | 3.17 | 3.17 | +0.00 |
| aerial.jumps_outfield | 27.67 | 27.67 | +0.00 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0 | 0 | +0.00 |
| collision.any.depth_mean_m | 0 | 0 | +0.00 |
| collision.any.events_per_min | 0 | 0 | +0.00 |
| collision.any.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.any.stuck_pairs | 0 | 0 | +0.00 |
| collision.any.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.any.ticks_per_min | 0 | 0 | +0.00 |
| collision.correction_vel_corrected_p50_mps | 0.39 | 0.39 | +0.00 |
| collision.correction_vel_corrected_p99_mps | 7.69 | 7.69 | +0.00 |
| collision.correction_vel_corrected_pct | 0.04 | 0.04 | +0.00 |
| collision.correction_vel_max_mps | 10.29 | 10.29 | +0.00 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.02 | 0.02 | +0.00 |
| collision.opponent.depth_max_m | 0 | 0 | +0.00 |
| collision.opponent.depth_mean_m | 0 | 0 | +0.00 |
| collision.opponent.events_per_min | 0 | 0 | +0.00 |
| collision.opponent.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.opponent.stuck_pairs | 0 | 0 | +0.00 |
| collision.opponent.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.opponent.ticks_per_min | 0 | 0 | +0.00 |
| collision.teammate.depth_max_m | 0 | 0 | +0.00 |
| collision.teammate.depth_mean_m | 0 | 0 | +0.00 |
| collision.teammate.events_per_min | 0 | 0 | +0.00 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.teammate.ticks_per_min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 0 | 0 | +0.00 |
| collisions.depth.max_cm | 0 | 0 | +0.00 |
| collisions.depth.restart_onset_episodes_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| contact.carrier_episodes_per_10min | 7.33 | 7.33 | +0.00 |
| contact.controlled_player_episodes_per_10min | 74.48 | 74.48 | +0.00 |
| contact.episodes_per_10min | 102.3 | 102.3 | +0.00 |
| contact.initiated_per_10min | 51.15 | 51.15 | +0.00 |
| contact.off_ball_episodes_per_10min | 87.64 | 87.64 | +0.00 |
| coord.cruise_over72_pct | 37.81 | 37.81 | +0.00 |
| coord.dual_chaser_pct_of_loose | 16.23 | 16.23 | +0.00 |
| coord.dual_chaser_ticks_per_min | 360.8 | 360.8 | +0.00 |
| coord.engagers3_pct_of_carrier_ticks | 0.02 | 0.02 | +0.00 |
| coord.engagers3_ticks_per_min | 0.12 | 0.12 | +0.00 |
| coord.mark_steal_per_defender_min | 0.10 | 0.10 | +0.00 |
| coord.max_simultaneous_chasers | 4.33 | 4.33 | +0.00 |
| def.interception_events_per_10min | 18.16 | 18.16 | +0.00 |
| def.interceptions_per_10min | 22.99 | 22.99 | +0.00 |
| def.tackle_attempts_per_10min | 2.50 | 2.50 | +0.00 |
| def.tackle_success_pct | 80.56 | 80.56 | +0.00 |
| def.tackles_won_per_10min | 2.00 | 2.00 | +0.00 |
| gk.catch_share_pct | 45.83 | 45.83 | +0.00 |
| gk.catches | 1.17 | 1.17 | +0.00 |
| gk.claims_non_save | 0.83 | 0.83 | +0.00 |
| gk.dive.count | 2 | 2 | +0.00 |
| gk.dive.down_max_ticks | 20.33 | 20.33 | +0.00 |
| gk.dive.down_mean_ticks | 14.72 | 14.72 | +0.00 |
| gk.dive.duration_max_ticks | 31 | 31 | +0.00 |
| gk.dive.duration_mean_ticks | 28.54 | 28.54 | +0.00 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0 | 0 | +0.00 |
| gk.dive.in_goal_scored_pct | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 24.48 | 24.48 | +0.00 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 26.81 | 26.81 | +0.00 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 5.16 | 5.16 | +0.00 |
| gk.dive.live_ball_down_ticks | 32 | 32 | +0.00 |
| gk.dive.live_ball_down_ticks_per_10min | 31.98 | 31.98 | +0.00 |
| gk.dive.per_10min | 2.00 | 2.00 | +0.00 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 58.83 | 58.83 | +0.00 |
| gk.excursion_mean_s | 0.96 | 0.96 | +0.00 |
| gk.excursions_gt1s_per_10min | 1.67 | 1.67 | +0.00 |
| gk.gathers | 2 | 2 | +0.00 |
| gk.goals_conceded | 1.33 | 1.33 | +0.00 |
| gk.goals_conceded_gk_gt3m_off_line | 0.67 | 0.67 | +0.00 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.05 | 1.05 | +0.00 |
| gk.hands.hold_mean_s | 0.93 | 0.93 | +0.00 |
| gk.hands.holds | 1.33 | 1.33 | +0.00 |
| gk.line_dist_at_conceded_shot_mean_m | 3.52 | 3.52 | +0.00 |
| gk.line_dist_max_m | 7.99 | 7.99 | +0.00 |
| gk.line_dist_mean_m | 4.46 | 4.46 | +0.00 |
| gk.parries | 1.83 | 1.83 | +0.00 |
| gk.parry_central_rest_pct | 5 | 5 | +0.00 |
| gk.pct_outside_6yd | 0.66 | 0.66 | +0.00 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0.17 | 0.17 | +0.00 |
| gk.rush_count | 4.17 | 4.17 | +0.00 |
| gk.rush_per_10min | 4.16 | 4.16 | +0.00 |
| gk.saves | 3.17 | 3.17 | +0.00 |
| gk.tips_over | 0.17 | 0.17 | +0.00 |
| match.fouls | 1 | 1 | +0.00 |
| match.goals | 1.33 | 1.33 | +0.00 |
| match.offsides | 0 | 0 | +0.00 |
| match.passes_completed_pct | 83.00 | 83.00 | +0.00 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 7.83 | 7.83 | +0.00 |
| match.shots_on_target | 3.50 | 3.50 | +0.00 |
| move.accel_from_pos_mean_mps2 | 10.85 | 10.85 | +0.00 |
| move.accel_gt10_pct | 40.12 | 40.12 | +0.00 |
| move.accel_mean_mps2 | 10.85 | 10.85 | +0.00 |
| move.class_time_pct.0 | 5.68 | 5.68 | +0.00 |
| move.class_time_pct.1 | 3.16 | 3.16 | +0.00 |
| move.class_time_pct.2 | 67.14 | 67.14 | +0.00 |
| move.class_time_pct.3 | 24.02 | 24.02 | +0.00 |
| move.dspeed_max_mps_per_tick | 6.38 | 6.38 | +0.00 |
| move.heading_change_p95_deg_per_tick_gt3mps | 4.07 | 4.07 | +0.00 |
| move.heading_change_pct.0_10 | 98.50 | 98.50 | +0.00 |
| move.heading_change_pct.10_45 | 1.49 | 1.49 | +0.00 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | +0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 5.12 | 5.12 | +0.00 |
| move.lateral_accel_mean_mps2 | 6.74 | 6.74 | +0.00 |
| move.reversals_per_player_min | 0.00 | 0.00 | +0.00 |
| move.side_flips_by_class.0_per_player_min | 83.62 | 83.62 | +0.00 |
| move.side_flips_by_class.0_share_pct | 34.23 | 34.23 | +0.00 |
| move.side_flips_by_class.1_per_player_min | 23.70 | 23.70 | +0.00 |
| move.side_flips_by_class.1_share_pct | 5.40 | 5.40 | +0.00 |
| move.side_flips_by_class.2_per_player_min | 9.38 | 9.38 | +0.00 |
| move.side_flips_by_class.2_share_pct | 45.34 | 45.34 | +0.00 |
| move.side_flips_by_class.3_per_player_min | 8.68 | 8.68 | +0.00 |
| move.side_flips_by_class.3_share_pct | 15.03 | 15.03 | +0.00 |
| move.side_flips_cause.desired_per_player_min | 4.80 | 4.80 | +0.00 |
| move.side_flips_cause.filter_per_player_min | 7.83 | 7.83 | +0.00 |
| move.side_flips_cause.limiter_per_player_min | 0.62 | 0.62 | +0.00 |
| move.side_flips_cause.sampler_per_player_min | 0.63 | 0.63 | +0.00 |
| move.side_flips_per_player_min | 13.88 | 13.88 | +0.00 |
| move.side_flips_schmitt_per_player_min | 32.49 | 32.49 | +0.00 |
| move.side_flips_speed_ge3_per_player_min | 15.97 | 15.97 | +0.00 |
| move.side_flips_speed_lt3_per_player_min | 7.83 | 7.83 | +0.00 |
| move.speed_oscillation_pct | 3.54 | 3.54 | +0.00 |
| move.turn_rate_mean_deg_per_s | 88.10 | 88.10 | +0.00 |
| pass.attempts_per_10min | 130.0 | 130.0 | +0.00 |
| pass.clearances_per_10min | 3.67 | 3.67 | +0.00 |
| pass.completion.ground_pct | 87.24 | 87.24 | +0.00 |
| pass.completion.lofted_pct | 39.08 | 39.08 | +0.00 |
| pass.completion.switch_pct | 100 | 100 | +0.00 |
| pass.completion.through_pct | 81.20 | 81.20 | +0.00 |
| pass.completion_pct | 78.72 | 78.72 | +0.00 |
| pass.forward_share_pct | 72.25 | 72.25 | +0.00 |
| pass.ground_share_pct | 63.73 | 63.73 | +0.00 |
| pass.intercepted_pct | 17.72 | 17.72 | +0.00 |
| pass.lofted_share_pct | 14.97 | 14.97 | +0.00 |
| pass.mean_length_m | 15.33 | 15.33 | +0.00 |
| pass.restart_passes_per_10min | 8.50 | 8.50 | +0.00 |
| pass.switch_share_pct | 0.13 | 0.13 | +0.00 |
| pass.through_share_pct | 21.29 | 21.29 | +0.00 |
| press.closing_down_mean_s | 0.46 | 0.46 | +0.00 |
| press.closing_down_median_s | 0.14 | 0.14 | +0.00 |
| press.closing_down_unpressed_pct | 56.79 | 56.79 | +0.00 |
| press.pressure_share_pct | 30.96 | 30.96 | +0.00 |
| press.receptions_per_10min | 138.8 | 138.8 | +0.00 |
| punish.goal_pct_of_high_turnovers | 1.85 | 1.85 | +0.00 |
| punish.goals_within_10s_per_10min | 0.17 | 0.17 | +0.00 |
| punish.high_turnovers_won_per_10min | 5.50 | 5.50 | +0.00 |
| punish.shot_pct_of_high_turnovers | 39.22 | 39.22 | +0.00 |
| punish.shots_within_10s_per_10min | 2.67 | 2.67 | +0.00 |
| ref.advantages_played | 0.50 | 0.50 | +0.00 |
| ref.blue_cards | 0 | 0 | +0.00 |
| ref.fouls | 1 | 1 | +0.00 |
| ref.fouls.challenge_per_10min | 0.50 | 0.50 | +0.00 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.holding_pushing_per_10min | 0 | 0 | +0.00 |
| ref.fouls.impeding_per_10min | 0.50 | 0.50 | +0.00 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 1.00 | 1.00 | +0.00 |
| ref.fouls_per_yellow | 1.50 | 1.50 | +0.00 |
| ref.keeper_8s | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0 | 0 | +0.00 |
| ref.penalties_conceded | 0 | 0 | +0.00 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0.33 | 0.33 | +0.00 |
| ref.yellow_cards_per_10min | 0.33 | 0.33 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 19.41 | 19.41 | +0.00 |
| shape.attacking.anchor_dist_m.forward | 22.56 | 22.56 | +0.00 |
| shape.attacking.anchor_dist_m.goalkeeper | 2.20 | 2.20 | +0.00 |
| shape.attacking.anchor_dist_m.midfielder | 17.43 | 17.43 | +0.00 |
| shape.attacking.anchor_dist_shape_m.defender | 14.81 | 14.81 | +0.00 |
| shape.attacking.anchor_dist_shape_m.forward | 16.49 | 16.49 | +0.00 |
| shape.attacking.anchor_dist_shape_m.midfielder | 10.30 | 10.30 | +0.00 |
| shape.attacking.bbox_area_m2 | 1980.5 | 1980.5 | +0.00 |
| shape.attacking.bbox_depth_m | 42.44 | 42.44 | +0.00 |
| shape.attacking.bbox_width_m | 45.39 | 45.39 | +0.00 |
| shape.attacking.length_m | 42.44 | 42.44 | +0.00 |
| shape.attacking.nearest_mate_mean_m | 12.27 | 12.27 | +0.00 |
| shape.attacking.nearest_mate_p10_m | 5.84 | 5.84 | +0.00 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 19.70 | 19.70 | +0.00 |
| shape.attacking.width_m | 45.39 | 45.39 | +0.00 |
| shape.defending.anchor_dist_m.defender | 18.17 | 18.17 | +0.00 |
| shape.defending.anchor_dist_m.forward | 25.57 | 25.57 | +0.00 |
| shape.defending.anchor_dist_m.goalkeeper | 2.51 | 2.51 | +0.00 |
| shape.defending.anchor_dist_m.midfielder | 17.81 | 17.81 | +0.00 |
| shape.defending.anchor_dist_shape_m.defender | 15.91 | 15.91 | +0.00 |
| shape.defending.anchor_dist_shape_m.forward | 17.80 | 17.80 | +0.00 |
| shape.defending.anchor_dist_shape_m.midfielder | 10.01 | 10.01 | +0.00 |
| shape.defending.bbox_area_m2 | 1447.1 | 1447.1 | +0.00 |
| shape.defending.bbox_depth_m | 36.73 | 36.73 | +0.00 |
| shape.defending.bbox_width_m | 37.46 | 37.46 | +0.00 |
| shape.defending.length_m | 36.73 | 36.73 | +0.00 |
| shape.defending.line_x_std_m | 4.99 | 4.99 | +0.00 |
| shape.defending.line_x_variance_m2 | 50.62 | 50.62 | +0.00 |
| shape.defending.nearest_mate_mean_m | 10.63 | 10.63 | +0.00 |
| shape.defending.nearest_mate_p10_m | 5.80 | 5.80 | +0.00 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 74.11 | 74.11 | +0.00 |
| shape.defending.stretch_m | 16.55 | 16.55 | +0.00 |
| shape.defending.swarm2_pct | 0.18 | 0.18 | +0.00 |
| shape.defending.swarm3_pct | 0 | 0 | +0.00 |
| shape.defending.width_m | 37.46 | 37.46 | +0.00 |
| shot.count | 7.83 | 7.83 | +0.00 |
| shot.goals_per_shot | 0.16 | 0.16 | +0.00 |
| shot.mean_distance_m | 11.61 | 11.61 | +0.00 |
| shot.outside_box_pct | 1.67 | 1.67 | +0.00 |
| shot.penalties | 0 | 0 | +0.00 |
| shot.per_10min | 7.83 | 7.83 | +0.00 |
| shot.sot_pct | 43.96 | 43.96 | +0.00 |
| shot.xg | 1.46 | 1.46 | +0.00 |
| shot.xg_per_10min | 1.46 | 1.46 | +0.00 |
| shot.xg_per_shot | 0.18 | 0.18 | +0.00 |
| support.carrier_pct_of_open_play | 18.86 | 18.86 | +0.00 |
| support.cluster_pct | 4.42 | 4.42 | +0.00 |
| support.depth_m | 42.48 | 42.48 | +0.00 |
| support.forward_options_mean | 0.67 | 0.67 | +0.00 |
| support.nearest_option_dist_m | 12.95 | 12.95 | +0.00 |
| support.open_options_mean | 3.13 | 3.13 | +0.00 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 69.21 | 69.21 | +0.00 |
| support.passes_completed_tracked | 102.3 | 102.3 | +0.00 |
| support.release_pass_completed_pct | 20.83 | 20.83 | +0.00 |
| support.releases_per_10min | 2.50 | 2.50 | +0.00 |
| support.run_abandon_per_10min | 0 | 0 | +0.00 |
| support.runs_in_behind_per_10min | 0.83 | 0.83 | +0.00 |
| support.ticks_with_le1_option_pct | 27.45 | 27.45 | +0.00 |
| support.width_m | 46.01 | 46.01 | +0.00 |
| trans.count_per_10min | 17.33 | 17.33 | +0.00 |
| trans.counterpress_pct | 35.24 | 35.24 | +0.00 |
| trans.forward_recovery_speed_mps_0_5s | 7.32 | 7.32 | +0.00 |
| trans.forward_sprint_share_0_5s | 70.46 | 70.46 | +0.00 |
| trans.forward_sprint_share_0_5s_7mps | 63.54 | 63.54 | +0.00 |
| trans.forwards_staying_high_mean | 1.31 | 1.31 | +0.00 |
| trans.in_shape_at_turnover_pct | 38.93 | 38.93 | +0.00 |
| trans.mid_recovery_speed_mps_0_5s | 6.57 | 6.57 | +0.00 |
| trans.mid_sprint_share_0_5s | 61.16 | 61.16 | +0.00 |
| trans.mid_sprint_share_0_5s_7mps | 52.85 | 52.85 | +0.00 |
| trans.outfield_stamina_end_permille | 938.6 | 938.6 | +0.00 |
| trans.pct_outfield_behind_ball_at_3s | 73.23 | 73.23 | +0.00 |
| trans.pct_outfield_behind_ball_at_6s | 78.20 | 78.20 | +0.00 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 12.28 | 12.28 | +0.00 |
| trans.time_to_shape_s | 1.60 | 1.60 | +0.00 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 24.47 | 24.47 | +0.00 |
| trans.time_to_shape_static_s | 1.22 | 1.22 | +0.00 |

Final hashes identical to baseline: true

## 11v11 semi_pro vs semi_pro (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 22.50 | 22.50 | +0.00 |
| aerial.headers_clear | 0.33 | 0.33 | +0.00 |
| aerial.headers_pass | 20.17 | 20.17 | +0.00 |
| aerial.headers_shot | 2 | 2 | +0.00 |
| aerial.jumps_gk | 2.67 | 2.67 | +0.00 |
| aerial.jumps_outfield | 50.17 | 50.17 | +0.00 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.07 | 0.07 | +0.00 |
| collision.any.depth_mean_m | 0.03 | 0.03 | +0.00 |
| collision.any.events_per_min | 0.10 | 0.10 | +0.00 |
| collision.any.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.any.stuck_pairs | 0 | 0 | +0.00 |
| collision.any.ticks_gt1cm_per_min | 0.17 | 0.17 | +0.00 |
| collision.any.ticks_per_min | 0.20 | 0.20 | +0.00 |
| collision.correction_vel_corrected_p50_mps | 0.31 | 0.31 | +0.00 |
| collision.correction_vel_corrected_p99_mps | 11.05 | 11.05 | +0.00 |
| collision.correction_vel_corrected_pct | 0.06 | 0.06 | +0.00 |
| collision.correction_vel_max_mps | 12.41 | 12.41 | +0.00 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.03 | 0.03 | +0.00 |
| collision.opponent.depth_max_m | 0 | 0 | +0.00 |
| collision.opponent.depth_mean_m | 0 | 0 | +0.00 |
| collision.opponent.events_per_min | 0 | 0 | +0.00 |
| collision.opponent.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.opponent.stuck_pairs | 0 | 0 | +0.00 |
| collision.opponent.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.opponent.ticks_per_min | 0 | 0 | +0.00 |
| collision.teammate.depth_max_m | 0.04 | 0.04 | +0.00 |
| collision.teammate.depth_mean_m | 0.01 | 0.01 | +0.00 |
| collision.teammate.events_per_min | 0.05 | 0.05 | +0.00 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0.08 | 0.08 | +0.00 |
| collision.teammate.ticks_per_min | 0.10 | 0.10 | +0.00 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 0 | 0 | +0.00 |
| collisions.depth.max_cm | 7.33 | 7.33 | +0.00 |
| collisions.depth.mean_cm | 8.91 | 8.91 | +0.00 |
| collisions.depth.restart_onset_episodes_per_10min | 1 | 1 | +0.00 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 1 | 1 | +0.00 |
| collisions.depth.ticks_gt5cm_per_10min | 1.33 | 1.33 | +0.00 |
| contact.carrier_episodes_per_10min | 11.83 | 11.83 | +0.00 |
| contact.controlled_player_episodes_per_10min | 96.83 | 96.83 | +0.00 |
| contact.episodes_per_10min | 137.3 | 137.3 | +0.00 |
| contact.initiated_per_10min | 68.67 | 68.67 | +0.00 |
| contact.off_ball_episodes_per_10min | 113.7 | 113.7 | +0.00 |
| coord.cruise_over72_pct | 40.61 | 40.61 | +0.00 |
| coord.dual_chaser_pct_of_loose | 16.88 | 16.88 | +0.00 |
| coord.dual_chaser_ticks_per_min | 391.4 | 391.4 | +0.00 |
| coord.engagers3_pct_of_carrier_ticks | 0.10 | 0.10 | +0.00 |
| coord.engagers3_ticks_per_min | 0.63 | 0.63 | +0.00 |
| coord.mark_steal_per_defender_min | 0.16 | 0.16 | +0.00 |
| coord.max_simultaneous_chasers | 4 | 4 | +0.00 |
| def.interception_events_per_10min | 25.50 | 25.50 | +0.00 |
| def.interceptions_per_10min | 29.33 | 29.33 | +0.00 |
| def.tackle_attempts_per_10min | 12.83 | 12.83 | +0.00 |
| def.tackle_success_pct | 58.19 | 58.19 | +0.00 |
| def.tackles_won_per_10min | 7.83 | 7.83 | +0.00 |
| gk.catch_share_pct | 41.25 | 41.25 | +0.00 |
| gk.catches | 0.67 | 0.67 | +0.00 |
| gk.claims_non_save | 0.50 | 0.50 | +0.00 |
| gk.dive.count | 3.17 | 3.17 | +0.00 |
| gk.dive.down_max_ticks | 31.67 | 31.67 | +0.00 |
| gk.dive.down_mean_ticks | 23.56 | 23.56 | +0.00 |
| gk.dive.duration_max_ticks | 46.83 | 46.83 | +0.00 |
| gk.dive.duration_mean_ticks | 31.75 | 31.75 | +0.00 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0.33 | 0.33 | +0.00 |
| gk.dive.in_goal_scored_pct | 35.42 | 35.42 | +0.00 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 30.67 | 30.67 | +0.00 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 33.83 | 33.83 | +0.00 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 1.50 | 1.50 | +0.00 |
| gk.dive.live_ball_down_ticks | 35.33 | 35.33 | +0.00 |
| gk.dive.live_ball_down_ticks_per_10min | 35.33 | 35.33 | +0.00 |
| gk.dive.per_10min | 3.17 | 3.17 | +0.00 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 64.98 | 64.98 | +0.00 |
| gk.excursion_mean_s | 0.84 | 0.84 | +0.00 |
| gk.excursions_gt1s_per_10min | 1.33 | 1.33 | +0.00 |
| gk.gathers | 1.17 | 1.17 | +0.00 |
| gk.goals_conceded | 1.83 | 1.83 | +0.00 |
| gk.goals_conceded_gk_gt3m_off_line | 0.83 | 0.83 | +0.00 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 0.82 | 0.82 | +0.00 |
| gk.hands.hold_mean_s | 1.17 | 1.17 | +0.00 |
| gk.hands.holds | 1 | 1 | +0.00 |
| gk.line_dist_at_conceded_shot_mean_m | 2.99 | 2.99 | +0.00 |
| gk.line_dist_max_m | 7.36 | 7.36 | +0.00 |
| gk.line_dist_mean_m | 4.53 | 4.53 | +0.00 |
| gk.parries | 1.17 | 1.17 | +0.00 |
| gk.parry_central_rest_pct | 8.33 | 8.33 | +0.00 |
| gk.pct_outside_6yd | 0.56 | 0.56 | +0.00 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0 | 0 | +0.00 |
| gk.rush_count | 3.67 | 3.67 | +0.00 |
| gk.rush_per_10min | 3.67 | 3.67 | +0.00 |
| gk.saves | 2 | 2 | +0.00 |
| gk.tips_over | 0.17 | 0.17 | +0.00 |
| match.fouls | 1.17 | 1.17 | +0.00 |
| match.goals | 1.83 | 1.83 | +0.00 |
| match.offsides | 0 | 0 | +0.00 |
| match.passes_completed_pct | 79.91 | 79.91 | +0.00 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 6.50 | 6.50 | +0.00 |
| match.shots_on_target | 3.17 | 3.17 | +0.00 |
| move.accel_from_pos_mean_mps2 | 11.28 | 11.28 | +0.00 |
| move.accel_gt10_pct | 42.13 | 42.13 | +0.00 |
| move.accel_mean_mps2 | 11.26 | 11.26 | +0.00 |
| move.class_time_pct.0 | 6.02 | 6.02 | +0.00 |
| move.class_time_pct.1 | 3.00 | 3.00 | +0.00 |
| move.class_time_pct.2 | 68.28 | 68.28 | +0.00 |
| move.class_time_pct.3 | 22.70 | 22.70 | +0.00 |
| move.dspeed_max_mps_per_tick | 6.85 | 6.85 | +0.00 |
| move.heading_change_p95_deg_per_tick_gt3mps | 4.12 | 4.12 | +0.00 |
| move.heading_change_pct.0_10 | 98.57 | 98.57 | +0.00 |
| move.heading_change_pct.10_45 | 1.42 | 1.42 | +0.00 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | +0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 6.40 | 6.40 | +0.00 |
| move.lateral_accel_mean_mps2 | 7.13 | 7.13 | +0.00 |
| move.reversals_per_player_min | 0.01 | 0.01 | +0.00 |
| move.side_flips_by_class.0_per_player_min | 97.79 | 97.79 | +0.00 |
| move.side_flips_by_class.0_share_pct | 35.61 | 35.61 | +0.00 |
| move.side_flips_by_class.1_per_player_min | 31.23 | 31.23 | +0.00 |
| move.side_flips_by_class.1_share_pct | 5.68 | 5.68 | +0.00 |
| move.side_flips_by_class.2_per_player_min | 10.89 | 10.89 | +0.00 |
| move.side_flips_by_class.2_share_pct | 44.91 | 44.91 | +0.00 |
| move.side_flips_by_class.3_per_player_min | 10.05 | 10.05 | +0.00 |
| move.side_flips_by_class.3_share_pct | 13.80 | 13.80 | +0.00 |
| move.side_flips_cause.desired_per_player_min | 6.04 | 6.04 | +0.00 |
| move.side_flips_cause.filter_per_player_min | 8.88 | 8.88 | +0.00 |
| move.side_flips_cause.limiter_per_player_min | 0.82 | 0.82 | +0.00 |
| move.side_flips_cause.sampler_per_player_min | 0.81 | 0.81 | +0.00 |
| move.side_flips_per_player_min | 16.55 | 16.55 | +0.00 |
| move.side_flips_schmitt_per_player_min | 35.64 | 35.64 | +0.00 |
| move.side_flips_speed_ge3_per_player_min | 18.28 | 18.28 | +0.00 |
| move.side_flips_speed_lt3_per_player_min | 10.54 | 10.54 | +0.00 |
| move.speed_oscillation_pct | 3.57 | 3.57 | +0.00 |
| move.turn_rate_mean_deg_per_s | 89.32 | 89.32 | +0.00 |
| pass.attempts_per_10min | 154.3 | 154.3 | +0.00 |
| pass.clearances_per_10min | 5.33 | 5.33 | +0.00 |
| pass.completion.ground_pct | 92.22 | 92.22 | +0.00 |
| pass.completion.lofted_pct | 40.49 | 40.49 | +0.00 |
| pass.completion.switch_pct | 0 | 0 | +0.00 |
| pass.completion.through_pct | 85.87 | 85.87 | +0.00 |
| pass.completion_pct | 77.00 | 77.00 | +0.00 |
| pass.forward_share_pct | 68.31 | 68.31 | +0.00 |
| pass.ground_share_pct | 35.44 | 35.44 | +0.00 |
| pass.intercepted_pct | 19.31 | 19.31 | +0.00 |
| pass.lofted_share_pct | 24.49 | 24.49 | +0.00 |
| pass.mean_length_m | 16.18 | 16.18 | +0.00 |
| pass.restart_passes_per_10min | 7.33 | 7.33 | +0.00 |
| pass.switch_share_pct | 0.43 | 0.43 | +0.00 |
| pass.through_share_pct | 40.07 | 40.07 | +0.00 |
| press.closing_down_mean_s | 0.36 | 0.36 | +0.00 |
| press.closing_down_median_s | 0.03 | 0.03 | +0.00 |
| press.closing_down_unpressed_pct | 53.37 | 53.37 | +0.00 |
| press.pressure_share_pct | 27.97 | 27.97 | +0.00 |
| press.receptions_per_10min | 166.8 | 166.8 | +0.00 |
| punish.goal_pct_of_high_turnovers | 1.39 | 1.39 | +0.00 |
| punish.goals_within_10s_per_10min | 0.17 | 0.17 | +0.00 |
| punish.high_turnovers_won_per_10min | 9.67 | 9.67 | +0.00 |
| punish.shot_pct_of_high_turnovers | 17.73 | 17.73 | +0.00 |
| punish.shots_within_10s_per_10min | 1.67 | 1.67 | +0.00 |
| ref.advantages_played | 0.50 | 0.50 | +0.00 |
| ref.blue_cards | 0 | 0 | +0.00 |
| ref.fouls | 1.17 | 1.17 | +0.00 |
| ref.fouls.challenge_per_10min | 0.33 | 0.33 | +0.00 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.holding_pushing_per_10min | 0 | 0 | +0.00 |
| ref.fouls.impeding_per_10min | 0.83 | 0.83 | +0.00 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 1.17 | 1.17 | +0.00 |
| ref.fouls_per_yellow | 3 | 3 | +0.00 |
| ref.keeper_8s | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0.33 | 0.33 | +0.00 |
| ref.penalties_conceded | 0.33 | 0.33 | +0.00 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0.17 | 0.17 | +0.00 |
| ref.yellow_cards_per_10min | 0.17 | 0.17 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 20.24 | 20.24 | +0.00 |
| shape.attacking.anchor_dist_m.forward | 24.35 | 24.35 | +0.00 |
| shape.attacking.anchor_dist_m.goalkeeper | 2.25 | 2.25 | +0.00 |
| shape.attacking.anchor_dist_m.midfielder | 16.65 | 16.65 | +0.00 |
| shape.attacking.anchor_dist_shape_m.defender | 15.43 | 15.43 | +0.00 |
| shape.attacking.anchor_dist_shape_m.forward | 18.67 | 18.67 | +0.00 |
| shape.attacking.anchor_dist_shape_m.midfielder | 9.58 | 9.58 | +0.00 |
| shape.attacking.bbox_area_m2 | 1850.1 | 1850.1 | +0.00 |
| shape.attacking.bbox_depth_m | 40.35 | 40.35 | +0.00 |
| shape.attacking.bbox_width_m | 44.47 | 44.47 | +0.00 |
| shape.attacking.length_m | 40.35 | 40.35 | +0.00 |
| shape.attacking.nearest_mate_mean_m | 11.82 | 11.82 | +0.00 |
| shape.attacking.nearest_mate_p10_m | 5.66 | 5.66 | +0.00 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 19.02 | 19.02 | +0.00 |
| shape.attacking.width_m | 44.47 | 44.47 | +0.00 |
| shape.defending.anchor_dist_m.defender | 17.97 | 17.97 | +0.00 |
| shape.defending.anchor_dist_m.forward | 28.09 | 28.09 | +0.00 |
| shape.defending.anchor_dist_m.goalkeeper | 2.51 | 2.51 | +0.00 |
| shape.defending.anchor_dist_m.midfielder | 17.35 | 17.35 | +0.00 |
| shape.defending.anchor_dist_shape_m.defender | 16.33 | 16.33 | +0.00 |
| shape.defending.anchor_dist_shape_m.forward | 19.82 | 19.82 | +0.00 |
| shape.defending.anchor_dist_shape_m.midfielder | 9.06 | 9.06 | +0.00 |
| shape.defending.bbox_area_m2 | 1387.3 | 1387.3 | +0.00 |
| shape.defending.bbox_depth_m | 35.32 | 35.32 | +0.00 |
| shape.defending.bbox_width_m | 37.49 | 37.49 | +0.00 |
| shape.defending.length_m | 35.32 | 35.32 | +0.00 |
| shape.defending.line_x_std_m | 5.00 | 5.00 | +0.00 |
| shape.defending.line_x_variance_m2 | 48.18 | 48.18 | +0.00 |
| shape.defending.nearest_mate_mean_m | 10.35 | 10.35 | +0.00 |
| shape.defending.nearest_mate_p10_m | 5.66 | 5.66 | +0.00 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 71.73 | 71.73 | +0.00 |
| shape.defending.stretch_m | 16.27 | 16.27 | +0.00 |
| shape.defending.swarm2_pct | 0.08 | 0.08 | +0.00 |
| shape.defending.swarm3_pct | 0.01 | 0.01 | +0.00 |
| shape.defending.width_m | 37.49 | 37.49 | +0.00 |
| shot.count | 6.50 | 6.50 | +0.00 |
| shot.goals_per_shot | 0.29 | 0.29 | +0.00 |
| shot.mean_distance_m | 12.80 | 12.80 | +0.00 |
| shot.outside_box_pct | 13.12 | 13.12 | +0.00 |
| shot.penalties | 0.33 | 0.33 | +0.00 |
| shot.per_10min | 6.50 | 6.50 | +0.00 |
| shot.sot_pct | 40.05 | 40.05 | +0.00 |
| shot.xg | 1.49 | 1.49 | +0.00 |
| shot.xg_per_10min | 1.49 | 1.49 | +0.00 |
| shot.xg_per_shot | 0.23 | 0.23 | +0.00 |
| support.carrier_pct_of_open_play | 17.61 | 17.61 | +0.00 |
| support.cluster_pct | 6.06 | 6.06 | +0.00 |
| support.depth_m | 39.67 | 39.67 | +0.00 |
| support.forward_options_mean | 0.63 | 0.63 | +0.00 |
| support.nearest_option_dist_m | 12.95 | 12.95 | +0.00 |
| support.open_options_mean | 3.37 | 3.37 | +0.00 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 67.97 | 67.97 | +0.00 |
| support.passes_completed_tracked | 119.7 | 119.7 | +0.00 |
| support.release_pass_completed_pct | 37.10 | 37.10 | +0.00 |
| support.releases_per_10min | 5.17 | 5.17 | +0.00 |
| support.run_abandon_per_10min | 0 | 0 | +0.00 |
| support.runs_in_behind_per_10min | 1.33 | 1.33 | +0.00 |
| support.ticks_with_le1_option_pct | 25.58 | 25.58 | +0.00 |
| support.width_m | 44.29 | 44.29 | +0.00 |
| trans.count_per_10min | 24.17 | 24.17 | +0.00 |
| trans.counterpress_pct | 53.32 | 53.32 | +0.00 |
| trans.forward_recovery_speed_mps_0_5s | 7.10 | 7.10 | +0.00 |
| trans.forward_sprint_share_0_5s | 66.70 | 66.70 | +0.00 |
| trans.forward_sprint_share_0_5s_7mps | 58.86 | 58.86 | +0.00 |
| trans.forwards_staying_high_mean | 1.32 | 1.32 | +0.00 |
| trans.in_shape_at_turnover_pct | 50.86 | 50.86 | +0.00 |
| trans.mid_recovery_speed_mps_0_5s | 6.56 | 6.56 | +0.00 |
| trans.mid_sprint_share_0_5s | 60.74 | 60.74 | +0.00 |
| trans.mid_sprint_share_0_5s_7mps | 51.24 | 51.24 | +0.00 |
| trans.outfield_stamina_end_permille | 914.9 | 914.9 | +0.00 |
| trans.pct_outfield_behind_ball_at_3s | 72.38 | 72.38 | +0.00 |
| trans.pct_outfield_behind_ball_at_6s | 79.31 | 79.31 | +0.00 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 12.84 | 12.84 | +0.00 |
| trans.time_to_shape_s | 1.10 | 1.10 | +0.00 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 18.61 | 18.61 | +0.00 |
| trans.time_to_shape_static_s | 0.86 | 0.86 | +0.00 |

Final hashes identical to baseline: true

## 11v11 professional vs professional (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 22.50 | 22.50 | +0.00 |
| aerial.headers_clear | 1.50 | 1.50 | +0.00 |
| aerial.headers_pass | 19.67 | 19.67 | +0.00 |
| aerial.headers_shot | 1.33 | 1.33 | +0.00 |
| aerial.jumps_gk | 2.67 | 2.67 | +0.00 |
| aerial.jumps_outfield | 53.67 | 53.67 | +0.00 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0 | 0 | +0.00 |
| collision.any.depth_mean_m | 0 | 0 | +0.00 |
| collision.any.events_per_min | 0 | 0 | +0.00 |
| collision.any.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.any.stuck_pairs | 0 | 0 | +0.00 |
| collision.any.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.any.ticks_per_min | 0 | 0 | +0.00 |
| collision.correction_vel_corrected_p50_mps | 0.35 | 0.35 | +0.00 |
| collision.correction_vel_corrected_p99_mps | 12.28 | 12.28 | +0.00 |
| collision.correction_vel_corrected_pct | 0.06 | 0.06 | +0.00 |
| collision.correction_vel_max_mps | 13.05 | 13.05 | +0.00 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.03 | 0.03 | +0.00 |
| collision.opponent.depth_max_m | 0 | 0 | +0.00 |
| collision.opponent.depth_mean_m | 0 | 0 | +0.00 |
| collision.opponent.events_per_min | 0 | 0 | +0.00 |
| collision.opponent.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.opponent.stuck_pairs | 0 | 0 | +0.00 |
| collision.opponent.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.opponent.ticks_per_min | 0 | 0 | +0.00 |
| collision.teammate.depth_max_m | 0 | 0 | +0.00 |
| collision.teammate.depth_mean_m | 0 | 0 | +0.00 |
| collision.teammate.events_per_min | 0 | 0 | +0.00 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.teammate.ticks_per_min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 0 | 0 | +0.00 |
| collisions.depth.max_cm | 0 | 0 | +0.00 |
| collisions.depth.restart_onset_episodes_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| contact.carrier_episodes_per_10min | 12.83 | 12.83 | +0.00 |
| contact.controlled_player_episodes_per_10min | 96.50 | 96.50 | +0.00 |
| contact.episodes_per_10min | 133.3 | 133.3 | +0.00 |
| contact.initiated_per_10min | 66.67 | 66.67 | +0.00 |
| contact.off_ball_episodes_per_10min | 107.7 | 107.7 | +0.00 |
| coord.cruise_over72_pct | 45.54 | 45.54 | +0.00 |
| coord.dual_chaser_pct_of_loose | 17.36 | 17.36 | +0.00 |
| coord.dual_chaser_ticks_per_min | 389.7 | 389.7 | +0.00 |
| coord.engagers3_pct_of_carrier_ticks | 0.08 | 0.08 | +0.00 |
| coord.engagers3_ticks_per_min | 0.53 | 0.53 | +0.00 |
| coord.mark_steal_per_defender_min | 0.23 | 0.23 | +0.00 |
| coord.max_simultaneous_chasers | 4.17 | 4.17 | +0.00 |
| def.interception_events_per_10min | 31.17 | 31.17 | +0.00 |
| def.interceptions_per_10min | 37.17 | 37.17 | +0.00 |
| def.tackle_attempts_per_10min | 19.67 | 19.67 | +0.00 |
| def.tackle_success_pct | 55.22 | 55.22 | +0.00 |
| def.tackles_won_per_10min | 10.83 | 10.83 | +0.00 |
| gk.catch_share_pct | 26.94 | 26.94 | +0.00 |
| gk.catches | 0.83 | 0.83 | +0.00 |
| gk.claims_non_save | 0.33 | 0.33 | +0.00 |
| gk.dive.count | 4.17 | 4.17 | +0.00 |
| gk.dive.down_max_ticks | 29 | 29 | +0.00 |
| gk.dive.down_mean_ticks | 14.59 | 14.59 | +0.00 |
| gk.dive.duration_max_ticks | 42.33 | 42.33 | +0.00 |
| gk.dive.duration_mean_ticks | 25.27 | 25.27 | +0.00 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0 | 0 | +0.00 |
| gk.dive.in_goal_scored_pct | 8.75 | 8.75 | +0.00 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 46.67 | 46.67 | +0.00 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 62.33 | 62.33 | +0.00 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 11.17 | 11.17 | +0.00 |
| gk.dive.live_ball_down_ticks | 73.50 | 73.50 | +0.00 |
| gk.dive.live_ball_down_ticks_per_10min | 73.50 | 73.50 | +0.00 |
| gk.dive.per_10min | 4.17 | 4.17 | +0.00 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 47.12 | 47.12 | +0.00 |
| gk.excursion_mean_s | 0.97 | 0.97 | +0.00 |
| gk.excursions_gt1s_per_10min | 2.17 | 2.17 | +0.00 |
| gk.gathers | 1.17 | 1.17 | +0.00 |
| gk.goals_conceded | 1.17 | 1.17 | +0.00 |
| gk.goals_conceded_gk_gt3m_off_line | 0.67 | 0.67 | +0.00 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.06 | 1.06 | +0.00 |
| gk.hands.hold_mean_s | 1.08 | 1.08 | +0.00 |
| gk.hands.holds | 1.17 | 1.17 | +0.00 |
| gk.line_dist_at_conceded_shot_mean_m | 3.20 | 3.20 | +0.00 |
| gk.line_dist_max_m | 8.04 | 8.04 | +0.00 |
| gk.line_dist_mean_m | 4.59 | 4.59 | +0.00 |
| gk.parries | 2.17 | 2.17 | +0.00 |
| gk.parry_central_rest_pct | 0 | 0 | +0.00 |
| gk.pct_outside_6yd | 0.84 | 0.84 | +0.00 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0 | 0 | +0.00 |
| gk.rush_count | 5.17 | 5.17 | +0.00 |
| gk.rush_per_10min | 5.17 | 5.17 | +0.00 |
| gk.saves | 3.67 | 3.67 | +0.00 |
| gk.tips_over | 0.67 | 0.67 | +0.00 |
| match.fouls | 1 | 1 | +0.00 |
| match.goals | 1.17 | 1.17 | +0.00 |
| match.offsides | 0 | 0 | +0.00 |
| match.passes_completed_pct | 77.55 | 77.55 | +0.00 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 7.83 | 7.83 | +0.00 |
| match.shots_on_target | 3.50 | 3.50 | +0.00 |
| move.accel_from_pos_mean_mps2 | 11.19 | 11.19 | +0.00 |
| move.accel_gt10_pct | 41.80 | 41.80 | +0.00 |
| move.accel_mean_mps2 | 11.16 | 11.16 | +0.00 |
| move.class_time_pct.0 | 6.22 | 6.22 | +0.00 |
| move.class_time_pct.1 | 2.95 | 2.95 | +0.00 |
| move.class_time_pct.2 | 70.71 | 70.71 | +0.00 |
| move.class_time_pct.3 | 20.11 | 20.11 | +0.00 |
| move.dspeed_max_mps_per_tick | 6.43 | 6.43 | +0.00 |
| move.heading_change_p95_deg_per_tick_gt3mps | 4.07 | 4.07 | +0.00 |
| move.heading_change_pct.0_10 | 98.59 | 98.59 | +0.00 |
| move.heading_change_pct.10_45 | 1.40 | 1.40 | +0.00 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | +0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 6.71 | 6.71 | +0.00 |
| move.lateral_accel_mean_mps2 | 7.07 | 7.07 | +0.00 |
| move.reversals_per_player_min | 0.00 | 0.00 | +0.00 |
| move.side_flips_by_class.0_per_player_min | 101.3 | 101.3 | +0.00 |
| move.side_flips_by_class.0_share_pct | 35.62 | 35.62 | +0.00 |
| move.side_flips_by_class.1_per_player_min | 34.23 | 34.23 | +0.00 |
| move.side_flips_by_class.1_share_pct | 5.75 | 5.75 | +0.00 |
| move.side_flips_by_class.2_per_player_min | 11.50 | 11.50 | +0.00 |
| move.side_flips_by_class.2_share_pct | 46.15 | 46.15 | +0.00 |
| move.side_flips_by_class.3_per_player_min | 10.95 | 10.95 | +0.00 |
| move.side_flips_by_class.3_share_pct | 12.48 | 12.48 | +0.00 |
| move.side_flips_cause.desired_per_player_min | 6.60 | 6.60 | +0.00 |
| move.side_flips_cause.filter_per_player_min | 9.45 | 9.45 | +0.00 |
| move.side_flips_cause.limiter_per_player_min | 0.82 | 0.82 | +0.00 |
| move.side_flips_cause.sampler_per_player_min | 0.77 | 0.77 | +0.00 |
| move.side_flips_per_player_min | 17.65 | 17.65 | +0.00 |
| move.side_flips_schmitt_per_player_min | 36.25 | 36.25 | +0.00 |
| move.side_flips_speed_ge3_per_player_min | 19.33 | 19.33 | +0.00 |
| move.side_flips_speed_lt3_per_player_min | 11.00 | 11.00 | +0.00 |
| move.speed_oscillation_pct | 3.64 | 3.64 | +0.00 |
| move.turn_rate_mean_deg_per_s | 86.24 | 86.24 | +0.00 |
| pass.attempts_per_10min | 163.3 | 163.3 | +0.00 |
| pass.clearances_per_10min | 7.50 | 7.50 | +0.00 |
| pass.completion.ground_pct | 92.22 | 92.22 | +0.00 |
| pass.completion.lofted_pct | 27.81 | 27.81 | +0.00 |
| pass.completion.switch_pct | 75 | 75 | +0.00 |
| pass.completion.through_pct | 86.94 | 86.94 | +0.00 |
| pass.completion_pct | 74.21 | 74.21 | +0.00 |
| pass.forward_share_pct | 62.54 | 62.54 | +0.00 |
| pass.ground_share_pct | 39.47 | 39.47 | +0.00 |
| pass.intercepted_pct | 22.92 | 22.92 | +0.00 |
| pass.lofted_share_pct | 24.97 | 24.97 | +0.00 |
| pass.mean_length_m | 15.44 | 15.44 | +0.00 |
| pass.restart_passes_per_10min | 6.17 | 6.17 | +0.00 |
| pass.switch_share_pct | 0.29 | 0.29 | +0.00 |
| pass.through_share_pct | 35.55 | 35.55 | +0.00 |
| press.closing_down_mean_s | 0.28 | 0.28 | +0.00 |
| press.closing_down_median_s | 0.01 | 0.01 | +0.00 |
| press.closing_down_unpressed_pct | 49.79 | 49.79 | +0.00 |
| press.pressure_share_pct | 32.62 | 32.62 | +0.00 |
| press.receptions_per_10min | 184.5 | 184.5 | +0.00 |
| punish.goal_pct_of_high_turnovers | 2.30 | 2.30 | +0.00 |
| punish.goals_within_10s_per_10min | 0.33 | 0.33 | +0.00 |
| punish.high_turnovers_won_per_10min | 14.33 | 14.33 | +0.00 |
| punish.shot_pct_of_high_turnovers | 24.66 | 24.66 | +0.00 |
| punish.shots_within_10s_per_10min | 3.67 | 3.67 | +0.00 |
| ref.advantages_played | 0.17 | 0.17 | +0.00 |
| ref.blue_cards | 0 | 0 | +0.00 |
| ref.fouls | 1 | 1 | +0.00 |
| ref.fouls.challenge_per_10min | 0.83 | 0.83 | +0.00 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.holding_pushing_per_10min | 0 | 0 | +0.00 |
| ref.fouls.impeding_per_10min | 0.17 | 0.17 | +0.00 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 1 | 1 | +0.00 |
| ref.keeper_8s | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0.17 | 0.17 | +0.00 |
| ref.penalties_conceded | 0.17 | 0.17 | +0.00 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0 | 0 | +0.00 |
| ref.yellow_cards_per_10min | 0 | 0 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 19.36 | 19.36 | +0.00 |
| shape.attacking.anchor_dist_m.forward | 24.31 | 24.31 | +0.00 |
| shape.attacking.anchor_dist_m.goalkeeper | 2.22 | 2.22 | +0.00 |
| shape.attacking.anchor_dist_m.midfielder | 16.38 | 16.38 | +0.00 |
| shape.attacking.anchor_dist_shape_m.defender | 15.46 | 15.46 | +0.00 |
| shape.attacking.anchor_dist_shape_m.forward | 19.00 | 19.00 | +0.00 |
| shape.attacking.anchor_dist_shape_m.midfielder | 9.65 | 9.65 | +0.00 |
| shape.attacking.bbox_area_m2 | 1799.9 | 1799.9 | +0.00 |
| shape.attacking.bbox_depth_m | 39.73 | 39.73 | +0.00 |
| shape.attacking.bbox_width_m | 44.10 | 44.10 | +0.00 |
| shape.attacking.length_m | 39.73 | 39.73 | +0.00 |
| shape.attacking.nearest_mate_mean_m | 11.74 | 11.74 | +0.00 |
| shape.attacking.nearest_mate_p10_m | 5.80 | 5.80 | +0.00 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 18.64 | 18.64 | +0.00 |
| shape.attacking.width_m | 44.10 | 44.10 | +0.00 |
| shape.defending.anchor_dist_m.defender | 18.13 | 18.13 | +0.00 |
| shape.defending.anchor_dist_m.forward | 26.55 | 26.55 | +0.00 |
| shape.defending.anchor_dist_m.goalkeeper | 2.45 | 2.45 | +0.00 |
| shape.defending.anchor_dist_m.midfielder | 16.91 | 16.91 | +0.00 |
| shape.defending.anchor_dist_shape_m.defender | 16.14 | 16.14 | +0.00 |
| shape.defending.anchor_dist_shape_m.forward | 19.45 | 19.45 | +0.00 |
| shape.defending.anchor_dist_shape_m.midfielder | 9.78 | 9.78 | +0.00 |
| shape.defending.bbox_area_m2 | 1462.6 | 1462.6 | +0.00 |
| shape.defending.bbox_depth_m | 36.61 | 36.61 | +0.00 |
| shape.defending.bbox_width_m | 38.29 | 38.29 | +0.00 |
| shape.defending.length_m | 36.61 | 36.61 | +0.00 |
| shape.defending.line_x_std_m | 5.39 | 5.39 | +0.00 |
| shape.defending.line_x_variance_m2 | 50.91 | 50.91 | +0.00 |
| shape.defending.nearest_mate_mean_m | 10.63 | 10.63 | +0.00 |
| shape.defending.nearest_mate_p10_m | 5.75 | 5.75 | +0.00 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 70.43 | 70.43 | +0.00 |
| shape.defending.stretch_m | 16.63 | 16.63 | +0.00 |
| shape.defending.swarm2_pct | 0.37 | 0.37 | +0.00 |
| shape.defending.swarm3_pct | 0 | 0 | +0.00 |
| shape.defending.width_m | 38.29 | 38.29 | +0.00 |
| shot.count | 7.83 | 7.83 | +0.00 |
| shot.goals_per_shot | 0.15 | 0.15 | +0.00 |
| shot.mean_distance_m | 11.10 | 11.10 | +0.00 |
| shot.outside_box_pct | 1.67 | 1.67 | +0.00 |
| shot.penalties | 0.17 | 0.17 | +0.00 |
| shot.per_10min | 7.83 | 7.83 | +0.00 |
| shot.sot_pct | 45 | 45 | +0.00 |
| shot.xg | 1.64 | 1.64 | +0.00 |
| shot.xg_per_10min | 1.64 | 1.64 | +0.00 |
| shot.xg_per_shot | 0.21 | 0.21 | +0.00 |
| support.carrier_pct_of_open_play | 18.61 | 18.61 | +0.00 |
| support.cluster_pct | 4.66 | 4.66 | +0.00 |
| support.depth_m | 38.55 | 38.55 | +0.00 |
| support.forward_options_mean | 0.55 | 0.55 | +0.00 |
| support.nearest_option_dist_m | 13.20 | 13.20 | +0.00 |
| support.open_options_mean | 3.19 | 3.19 | +0.00 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 61.66 | 61.66 | +0.00 |
| support.passes_completed_tracked | 123.7 | 123.7 | +0.00 |
| support.release_pass_completed_pct | 42.50 | 42.50 | +0.00 |
| support.releases_per_10min | 4.50 | 4.50 | +0.00 |
| support.run_abandon_per_10min | 0 | 0 | +0.00 |
| support.runs_in_behind_per_10min | 1.17 | 1.17 | +0.00 |
| support.ticks_with_le1_option_pct | 29.36 | 29.36 | +0.00 |
| support.width_m | 43.29 | 43.29 | +0.00 |
| trans.count_per_10min | 36.17 | 36.17 | +0.00 |
| trans.counterpress_pct | 62.53 | 62.53 | +0.00 |
| trans.forward_recovery_speed_mps_0_5s | 7.10 | 7.10 | +0.00 |
| trans.forward_sprint_share_0_5s | 66.77 | 66.77 | +0.00 |
| trans.forward_sprint_share_0_5s_7mps | 59.66 | 59.66 | +0.00 |
| trans.forwards_staying_high_mean | 1.56 | 1.56 | +0.00 |
| trans.in_shape_at_turnover_pct | 55.89 | 55.89 | +0.00 |
| trans.mid_recovery_speed_mps_0_5s | 6.52 | 6.52 | +0.00 |
| trans.mid_sprint_share_0_5s | 60.03 | 60.03 | +0.00 |
| trans.mid_sprint_share_0_5s_7mps | 50.20 | 50.20 | +0.00 |
| trans.outfield_stamina_end_permille | 897.0 | 897.0 | +0.00 |
| trans.pct_outfield_behind_ball_at_3s | 72.12 | 72.12 | +0.00 |
| trans.pct_outfield_behind_ball_at_6s | 74.85 | 74.85 | +0.00 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 9.57 | 9.57 | +0.00 |
| trans.time_to_shape_s | 0.99 | 0.99 | +0.00 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 24.85 | 24.85 | +0.00 |
| trans.time_to_shape_static_s | 0.66 | 0.66 | +0.00 |

Final hashes identical to baseline: true

## 11v11 world_class vs world_class (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 26.50 | 22.50 | -4.00 |
| aerial.headers_clear | 0.67 | 0.67 | +0.00 |
| aerial.headers_pass | 24.33 | 19.67 | -4.67 |
| aerial.headers_shot | 1.50 | 2.17 | +0.67 |
| aerial.jumps_gk | 2.17 | 3 | +0.83 |
| aerial.jumps_outfield | 56.83 | 56.67 | -0.17 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.07 | 0.01 | -0.06 |
| collision.any.depth_mean_m | 0.05 | 0.01 | -0.04 |
| collision.any.events_per_min | 0.07 | 0.07 | -0.00 |
| collision.any.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.any.stuck_pairs | 0 | 0 | +0.00 |
| collision.any.ticks_gt1cm_per_min | 0.07 | 0.23 | +0.17 |
| collision.any.ticks_per_min | 0.07 | 0.30 | +0.23 |
| collision.correction_vel_corrected_p50_mps | 0.31 | 0.32 | +0.01 |
| collision.correction_vel_corrected_p99_mps | 11.91 | 12.66 | +0.76 |
| collision.correction_vel_corrected_pct | 0.06 | 0.06 | -0.00 |
| collision.correction_vel_max_mps | 12.92 | 13.89 | +0.97 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.03 | 0.03 | +0.00 |
| collision.opponent.depth_max_m | 0 | 0.01 | +0.01 |
| collision.opponent.depth_mean_m | 0 | 0.01 | +0.01 |
| collision.opponent.events_per_min | 0 | 0.03 | +0.03 |
| collision.opponent.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.opponent.stuck_pairs | 0 | 0 | +0.00 |
| collision.opponent.ticks_gt1cm_per_min | 0 | 0.20 | +0.20 |
| collision.opponent.ticks_per_min | 0 | 0.27 | +0.27 |
| collision.teammate.depth_max_m | 0.04 | 0.00 | -0.03 |
| collision.teammate.depth_mean_m | 0.02 | 0.00 | -0.02 |
| collision.teammate.events_per_min | 0.03 | 0.02 | -0.02 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0.03 | 0.12 | +0.08 |
| collision.teammate.ticks_per_min | 0.03 | 0.15 | +0.12 |
| collisions.depth.carrier_episode_mean_ticks | n/a | 9 | n/a |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 0 | 0 | +0.00 |
| collisions.depth.max_cm | 7.33 | 0.99 | -6.34 |
| collisions.depth.mean_cm | 14.37 | 2.01 | -12.36 |
| collisions.depth.onset_closing_speed_mean_mps | n/a | 1.62 | n/a |
| collisions.depth.onset_closing_speed_shallow_mean_mps | n/a | 1.62 | n/a |
| collisions.depth.restart_onset_episodes_per_10min | 0.67 | 0 | -0.67 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0.33 | 0 | -0.33 |
| collisions.depth.ticks_gt5cm_per_10min | 0.67 | 0 | -0.67 |
| contact.carrier_episodes_per_10min | 11.16 | 14.98 | +3.82 |
| contact.controlled_player_episodes_per_10min | 88.44 | 105.5 | +17.06 |
| contact.episodes_per_10min | 128.6 | 152.1 | +23.52 |
| contact.initiated_per_10min | 64.29 | 76.05 | +11.76 |
| contact.off_ball_episodes_per_10min | 106.3 | 122.1 | +15.89 |
| coord.cruise_over72_pct | 45.03 | 44.23 | -0.80 |
| coord.dual_chaser_pct_of_loose | 16.42 | 15.99 | -0.43 |
| coord.dual_chaser_ticks_per_min | 383.0 | 391.4 | +8.35 |
| coord.engagers3_pct_of_carrier_ticks | 0.02 | 0.26 | +0.23 |
| coord.engagers3_ticks_per_min | 0.15 | 1.58 | +1.43 |
| coord.mark_steal_per_defender_min | 0.11 | 0.15 | +0.04 |
| coord.max_simultaneous_chasers | 4.17 | 4.33 | +0.17 |
| def.interception_events_per_10min | 25.48 | 24.96 | -0.52 |
| def.interceptions_per_10min | 33.30 | 32.28 | -1.03 |
| def.tackle_attempts_per_10min | 18.32 | 18.47 | +0.16 |
| def.tackle_success_pct | 69.04 | 61.59 | -7.45 |
| def.tackles_won_per_10min | 12.82 | 11.32 | -1.50 |
| gk.catch_share_pct | 86.90 | 57.64 | -29.27 |
| gk.catches | 2.50 | 1.17 | -1.33 |
| gk.claims_non_save | 0 | 0.33 | +0.33 |
| gk.dive.count | 3.50 | 3.50 | +0.00 |
| gk.dive.down_max_ticks | 44.83 | 38.17 | -6.67 |
| gk.dive.down_mean_ticks | 29.20 | 23.50 | -5.70 |
| gk.dive.duration_max_ticks | 67.33 | 61.33 | -6.00 |
| gk.dive.duration_mean_ticks | 42.66 | 39.51 | -3.15 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0.33 | 0.50 | +0.17 |
| gk.dive.in_goal_scored_pct | 18.75 | 13.89 | -4.86 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 39.80 | 29.66 | -10.15 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 41.47 | 37.65 | -3.82 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 4.50 | 8.17 | +3.67 |
| gk.dive.live_ball_down_ticks | 46 | 45.83 | -0.17 |
| gk.dive.live_ball_down_ticks_per_10min | 45.97 | 45.82 | -0.15 |
| gk.dive.per_10min | 3.50 | 3.50 | +0.00 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 84.08 | 76.36 | -7.72 |
| gk.excursion_mean_s | 1.19 | 1.13 | -0.06 |
| gk.excursions_gt1s_per_10min | 1.50 | 2.16 | +0.66 |
| gk.gathers | 2.33 | 1.33 | -1.00 |
| gk.goals_conceded | 0.83 | 0.83 | +0.00 |
| gk.goals_conceded_gk_gt3m_off_line | 0.50 | 0.67 | +0.17 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.88 | 1.05 | -0.83 |
| gk.hands.hold_mean_s | 1.45 | 0.78 | -0.67 |
| gk.hands.holds | 2.50 | 1.50 | -1.00 |
| gk.line_dist_at_conceded_shot_mean_m | 2.22 | 2.48 | +0.26 |
| gk.line_dist_max_m | 7.51 | 7.74 | +0.23 |
| gk.line_dist_mean_m | 4.55 | 4.55 | -0.01 |
| gk.parries | 0.67 | 1 | +0.33 |
| gk.parry_central_rest_pct | 0 | 0 | +0.00 |
| gk.pct_outside_6yd | 0.56 | 0.65 | +0.08 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0 | 0 | +0.00 |
| gk.rush_count | 2.50 | 3.50 | +1.00 |
| gk.rush_per_10min | 2.50 | 3.50 | +1.00 |
| gk.saves | 3.17 | 2.33 | -0.83 |
| gk.tips_over | 0 | 0.17 | +0.17 |
| match.fouls | 1.83 | 1.17 | -0.67 |
| match.goals | 0.83 | 0.83 | +0.00 |
| match.offsides | 0 | 0.33 | +0.33 |
| match.passes_completed_pct | 79.59 | 79.36 | -0.22 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 5.50 | 6.17 | +0.67 |
| match.shots_on_target | 3.33 | 2.67 | -0.67 |
| move.accel_from_pos_mean_mps2 | 11.31 | 11.26 | -0.04 |
| move.accel_gt10_pct | 42.38 | 42.32 | -0.06 |
| move.accel_mean_mps2 | 11.27 | 11.23 | -0.04 |
| move.class_time_pct.0 | 6.30 | 6.44 | +0.14 |
| move.class_time_pct.1 | 2.89 | 3.11 | +0.22 |
| move.class_time_pct.2 | 70.06 | 69.25 | -0.81 |
| move.class_time_pct.3 | 20.75 | 21.20 | +0.45 |
| move.dspeed_max_mps_per_tick | 6.62 | 6.78 | +0.15 |
| move.heading_change_p95_deg_per_tick_gt3mps | 4.06 | 4.15 | +0.09 |
| move.heading_change_pct.0_10 | 98.59 | 98.60 | +0.01 |
| move.heading_change_pct.10_45 | 1.41 | 1.40 | -0.01 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | +0.00 |
| move.heading_change_pct.gt90 | 0 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 6.70 | 6.94 | +0.24 |
| move.lateral_accel_mean_mps2 | 7.10 | 7.25 | +0.15 |
| move.reversals_per_player_min | 0 | 0.01 | +0.01 |
| move.side_flips_by_class.0_per_player_min | 96.53 | 98.51 | +1.98 |
| move.side_flips_by_class.0_share_pct | 35.02 | 35.09 | +0.07 |
| move.side_flips_by_class.1_per_player_min | 38.10 | 40.72 | +2.62 |
| move.side_flips_by_class.1_share_pct | 6.33 | 7.04 | +0.72 |
| move.side_flips_by_class.2_per_player_min | 11.33 | 11.84 | +0.51 |
| move.side_flips_by_class.2_share_pct | 45.81 | 45.38 | -0.42 |
| move.side_flips_by_class.3_per_player_min | 10.74 | 10.68 | -0.06 |
| move.side_flips_by_class.3_share_pct | 12.85 | 12.48 | -0.36 |
| move.side_flips_cause.desired_per_player_min | 6.35 | 6.48 | +0.13 |
| move.side_flips_cause.filter_per_player_min | 9.50 | 9.85 | +0.35 |
| move.side_flips_cause.limiter_per_player_min | 0.75 | 0.91 | +0.16 |
| move.side_flips_cause.sampler_per_player_min | 0.75 | 0.83 | +0.08 |
| move.side_flips_per_player_min | 17.35 | 18.06 | +0.72 |
| move.side_flips_schmitt_per_player_min | 36.98 | 37.49 | +0.51 |
| move.side_flips_speed_ge3_per_player_min | 18.95 | 20.01 | +1.05 |
| move.side_flips_speed_lt3_per_player_min | 11.03 | 11.00 | -0.03 |
| move.speed_oscillation_pct | 3.60 | 3.70 | +0.09 |
| move.turn_rate_mean_deg_per_s | 86.62 | 87.66 | +1.04 |
| pass.attempts_per_10min | 164.9 | 166.1 | +1.20 |
| pass.clearances_per_10min | 3.33 | 4.33 | +1.00 |
| pass.completion.ground_pct | 89.09 | 91.60 | +2.51 |
| pass.completion.lofted_pct | 28.44 | 29.31 | +0.86 |
| pass.completion.switch_pct | 16.67 | 63.89 | +47.22 |
| pass.completion.through_pct | 92.16 | 90.62 | -1.53 |
| pass.completion_pct | 74.38 | 75.65 | +1.26 |
| pass.forward_share_pct | 59.86 | 61.87 | +2.00 |
| pass.ground_share_pct | 44.27 | 42.36 | -1.91 |
| pass.intercepted_pct | 20.21 | 19.50 | -0.72 |
| pass.lofted_share_pct | 25.79 | 25.19 | -0.60 |
| pass.mean_length_m | 15.84 | 16.28 | +0.45 |
| pass.restart_passes_per_10min | 8.00 | 7.49 | -0.51 |
| pass.switch_share_pct | 0.62 | 0.91 | +0.29 |
| pass.through_share_pct | 29.94 | 32.44 | +2.51 |
| press.closing_down_mean_s | 0.46 | 0.31 | -0.15 |
| press.closing_down_median_s | 0.04 | 0.03 | -0.02 |
| press.closing_down_unpressed_pct | 56.17 | 55.62 | -0.55 |
| press.pressure_share_pct | 19.86 | 23.87 | +4.02 |
| press.receptions_per_10min | 178.8 | 179.0 | +0.20 |
| punish.goal_pct_of_high_turnovers | 4.30 | 0 | -4.30 |
| punish.goals_within_10s_per_10min | 0.50 | 0 | -0.50 |
| punish.high_turnovers_won_per_10min | 13.15 | 8.49 | -4.66 |
| punish.shot_pct_of_high_turnovers | 25.47 | 8.93 | -16.54 |
| punish.shots_within_10s_per_10min | 2.83 | 1.00 | -1.83 |
| ref.advantages_played | 1.17 | 0.67 | -0.50 |
| ref.blue_cards | 0 | 0 | +0.00 |
| ref.fouls | 1.83 | 1.17 | -0.67 |
| ref.fouls.challenge_per_10min | 1.17 | 0.67 | -0.50 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.holding_pushing_per_10min | 0 | 0.33 | +0.33 |
| ref.fouls.impeding_per_10min | 0.67 | 0.17 | -0.50 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 1.83 | 1.17 | -0.67 |
| ref.fouls_per_yellow | 3 | 3 | +0.00 |
| ref.keeper_8s | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0.33 | 0.33 | +0.00 |
| ref.penalties_conceded | 0.33 | 0.33 | +0.00 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0.17 | 0.17 | +0.00 |
| ref.yellow_cards_per_10min | 0.17 | 0.17 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 19.17 | 20.10 | +0.94 |
| shape.attacking.anchor_dist_m.forward | 22.30 | 24.27 | +1.97 |
| shape.attacking.anchor_dist_m.goalkeeper | 2.22 | 2.25 | +0.03 |
| shape.attacking.anchor_dist_m.midfielder | 15.71 | 16.50 | +0.79 |
| shape.attacking.anchor_dist_shape_m.defender | 15.15 | 15.81 | +0.67 |
| shape.attacking.anchor_dist_shape_m.forward | 17.51 | 18.93 | +1.42 |
| shape.attacking.anchor_dist_shape_m.midfielder | 9.34 | 10.38 | +1.04 |
| shape.attacking.bbox_area_m2 | 1808.0 | 1803.4 | -4.60 |
| shape.attacking.bbox_depth_m | 39.63 | 39.55 | -0.08 |
| shape.attacking.bbox_width_m | 44.50 | 44.36 | -0.14 |
| shape.attacking.length_m | 39.63 | 39.55 | -0.08 |
| shape.attacking.nearest_mate_mean_m | 11.77 | 11.83 | +0.06 |
| shape.attacking.nearest_mate_p10_m | 5.87 | 5.78 | -0.09 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 18.90 | 18.88 | -0.02 |
| shape.attacking.width_m | 44.50 | 44.36 | -0.14 |
| shape.defending.anchor_dist_m.defender | 17.95 | 18.31 | +0.36 |
| shape.defending.anchor_dist_m.forward | 25.19 | 26.43 | +1.24 |
| shape.defending.anchor_dist_m.goalkeeper | 2.51 | 2.50 | -0.02 |
| shape.defending.anchor_dist_m.midfielder | 16.60 | 16.80 | +0.20 |
| shape.defending.anchor_dist_shape_m.defender | 16.00 | 16.43 | +0.43 |
| shape.defending.anchor_dist_shape_m.forward | 18.60 | 19.53 | +0.93 |
| shape.defending.anchor_dist_shape_m.midfielder | 9.76 | 10.30 | +0.54 |
| shape.defending.bbox_area_m2 | 1424.7 | 1420.2 | -4.52 |
| shape.defending.bbox_depth_m | 36.13 | 35.86 | -0.26 |
| shape.defending.bbox_width_m | 37.90 | 38.07 | +0.18 |
| shape.defending.length_m | 36.13 | 35.86 | -0.26 |
| shape.defending.line_x_std_m | 5.23 | 5.24 | +0.01 |
| shape.defending.line_x_variance_m2 | 48.91 | 47.38 | -1.53 |
| shape.defending.nearest_mate_mean_m | 10.38 | 10.39 | +0.01 |
| shape.defending.nearest_mate_p10_m | 5.72 | 5.35 | -0.37 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 71.36 | 69.39 | -1.97 |
| shape.defending.stretch_m | 16.45 | 16.49 | +0.04 |
| shape.defending.swarm2_pct | 0.39 | 1.45 | +1.06 |
| shape.defending.swarm3_pct | 0 | 0.01 | +0.01 |
| shape.defending.width_m | 37.90 | 38.07 | +0.18 |
| shot.count | 5.50 | 6.17 | +0.67 |
| shot.goals_per_shot | 0.17 | 0.09 | -0.08 |
| shot.mean_distance_m | 12.14 | 13.23 | +1.09 |
| shot.outside_box_pct | 0 | 3.75 | +3.75 |
| shot.penalties | 0.33 | 0.33 | +0.00 |
| shot.per_10min | 5.50 | 6.16 | +0.67 |
| shot.sot_pct | 60.79 | 44.95 | -15.84 |
| shot.xg | 1.12 | 1.24 | +0.12 |
| shot.xg_per_10min | 1.12 | 1.24 | +0.12 |
| shot.xg_per_shot | 0.19 | 0.18 | -0.01 |
| support.carrier_pct_of_open_play | 17.02 | 15.67 | -1.36 |
| support.cluster_pct | 4.45 | 7.63 | +3.18 |
| support.depth_m | 38.30 | 38.38 | +0.08 |
| support.forward_options_mean | 0.54 | 0.57 | +0.03 |
| support.nearest_option_dist_m | 12.95 | 12.71 | -0.23 |
| support.open_options_mean | 3.46 | 3.41 | -0.06 |
| support.open_options_p10 | 0.17 | 0 | -0.17 |
| support.pass_target_open_pct | 69.89 | 69.17 | -0.73 |
| support.passes_completed_tracked | 121.8 | 126.3 | +4.50 |
| support.release_pass_completed_pct | 35.56 | 34.72 | -0.83 |
| support.releases_per_10min | 3.17 | 4.49 | +1.33 |
| support.run_abandon_per_10min | 0.17 | 0 | -0.17 |
| support.runs_in_behind_per_10min | 0.83 | 1.17 | +0.33 |
| support.ticks_with_le1_option_pct | 19.43 | 23.92 | +4.49 |
| support.width_m | 44.10 | 43.37 | -0.73 |
| trans.count_per_10min | 31.14 | 24.29 | -6.84 |
| trans.counterpress_pct | 55.93 | 58.45 | +2.52 |
| trans.forward_recovery_speed_mps_0_5s | 7.06 | 7.19 | +0.13 |
| trans.forward_sprint_share_0_5s | 65.71 | 68.25 | +2.54 |
| trans.forward_sprint_share_0_5s_7mps | 58.79 | 60.17 | +1.38 |
| trans.forwards_staying_high_mean | 1.63 | 1.37 | -0.26 |
| trans.in_shape_at_turnover_pct | 53.88 | 57.00 | +3.12 |
| trans.mid_recovery_speed_mps_0_5s | 6.63 | 6.67 | +0.04 |
| trans.mid_sprint_share_0_5s | 61.58 | 62.26 | +0.68 |
| trans.mid_sprint_share_0_5s_7mps | 52.31 | 53.49 | +1.18 |
| trans.outfield_stamina_end_permille | 896.2 | 902.3 | +6.13 |
| trans.pct_outfield_behind_ball_at_3s | 71.78 | 75.53 | +3.76 |
| trans.pct_outfield_behind_ball_at_6s | 77.47 | 77.99 | +0.52 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 11.78 | 4.93 | -6.85 |
| trans.time_to_shape_s | 1.09 | 1.01 | -0.08 |
| trans.time_to_shape_static_capped_pct | 0 | 0.72 | +0.72 |
| trans.time_to_shape_static_excluded_pct | 26.27 | 18.56 | -7.71 |
| trans.time_to_shape_static_s | 0.63 | 0.68 | +0.05 |

Final hashes identical to baseline: false

## 11v11 legendary vs legendary (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 22.67 | 28.83 | +6.17 |
| aerial.headers_clear | 0.33 | 0.67 | +0.33 |
| aerial.headers_pass | 21.17 | 25.50 | +4.33 |
| aerial.headers_shot | 1.17 | 2.67 | +1.50 |
| aerial.jumps_gk | 2.83 | 2.17 | -0.67 |
| aerial.jumps_outfield | 55.67 | 61.33 | +5.67 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.07 | 0.07 | -0.00 |
| collision.any.depth_mean_m | 0.03 | 0.03 | -0.00 |
| collision.any.events_per_min | 0.07 | 0.07 | +0.00 |
| collision.any.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.any.stuck_pairs | 0 | 0 | +0.00 |
| collision.any.ticks_gt1cm_per_min | 0.07 | 0.07 | +0.00 |
| collision.any.ticks_per_min | 0.10 | 0.10 | +0.00 |
| collision.correction_vel_corrected_p50_mps | 0.32 | 0.33 | +0.01 |
| collision.correction_vel_corrected_p99_mps | 11.78 | 12.00 | +0.22 |
| collision.correction_vel_corrected_pct | 0.06 | 0.08 | +0.01 |
| collision.correction_vel_max_mps | 14.17 | 14.02 | -0.16 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.03 | 0.04 | +0.01 |
| collision.opponent.depth_max_m | 0 | 0 | +0.00 |
| collision.opponent.depth_mean_m | 0 | 0 | +0.00 |
| collision.opponent.events_per_min | 0 | 0 | +0.00 |
| collision.opponent.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.opponent.stuck_pairs | 0 | 0 | +0.00 |
| collision.opponent.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.opponent.ticks_per_min | 0 | 0 | +0.00 |
| collision.teammate.depth_max_m | 0.04 | 0.04 | -0.00 |
| collision.teammate.depth_mean_m | 0.02 | 0.02 | -0.00 |
| collision.teammate.events_per_min | 0.03 | 0.03 | +0.00 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0.03 | 0.03 | +0.00 |
| collision.teammate.ticks_per_min | 0.05 | 0.05 | +0.00 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 0 | 0 | +0.00 |
| collisions.depth.max_cm | 7.33 | 7.33 | -0.00 |
| collisions.depth.mean_cm | 10.13 | 9.67 | -0.46 |
| collisions.depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | +0.00 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | +0.00 |
| collisions.depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | +0.00 |
| contact.carrier_episodes_per_10min | 12.17 | 20.17 | +8.00 |
| contact.controlled_player_episodes_per_10min | 98.50 | 118.2 | +19.67 |
| contact.episodes_per_10min | 134.3 | 164 | +29.67 |
| contact.initiated_per_10min | 67.17 | 82 | +14.83 |
| contact.off_ball_episodes_per_10min | 110 | 123.7 | +13.67 |
| coord.cruise_over72_pct | 45.17 | 44.73 | -0.44 |
| coord.dual_chaser_pct_of_loose | 16.91 | 17.05 | +0.14 |
| coord.dual_chaser_ticks_per_min | 412.5 | 424.2 | +11.80 |
| coord.engagers3_pct_of_carrier_ticks | 0.11 | 0.70 | +0.59 |
| coord.engagers3_ticks_per_min | 0.63 | 4.57 | +3.93 |
| coord.mark_steal_per_defender_min | 0.13 | 0.18 | +0.05 |
| coord.max_simultaneous_chasers | 4.17 | 4.50 | +0.33 |
| def.interception_events_per_10min | 26.83 | 24.83 | -2.00 |
| def.interceptions_per_10min | 34.50 | 33.83 | -0.67 |
| def.tackle_attempts_per_10min | 19.50 | 25.83 | +6.33 |
| def.tackle_success_pct | 63.28 | 61.62 | -1.67 |
| def.tackles_won_per_10min | 12.33 | 16 | +3.67 |
| gk.catch_share_pct | 55.56 | 62.50 | +6.94 |
| gk.catches | 1.33 | 1.33 | +0.00 |
| gk.claims_non_save | 0.17 | 0.50 | +0.33 |
| gk.dive.count | 3.17 | 3 | -0.17 |
| gk.dive.down_max_ticks | 41 | 40.17 | -0.83 |
| gk.dive.down_mean_ticks | 25.51 | 25.58 | +0.07 |
| gk.dive.duration_max_ticks | 65.50 | 64.50 | -1.00 |
| gk.dive.duration_mean_ticks | 42.71 | 41.94 | -0.76 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0.50 | 0.50 | +0.00 |
| gk.dive.in_goal_scored_pct | 22.22 | 16.67 | -5.56 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 37.67 | 28.83 | -8.83 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 41.33 | 29.33 | -12.00 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 0.33 | 2.17 | +1.83 |
| gk.dive.live_ball_down_ticks | 41.67 | 31.50 | -10.17 |
| gk.dive.live_ball_down_ticks_per_10min | 41.67 | 31.50 | -10.17 |
| gk.dive.per_10min | 3.17 | 3 | -0.17 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 87.51 | 85.43 | -2.08 |
| gk.excursion_mean_s | 1.42 | 1.16 | -0.26 |
| gk.excursions_gt1s_per_10min | 2.17 | 2.17 | +0.00 |
| gk.gathers | 1.50 | 1.83 | +0.33 |
| gk.goals_conceded | 1.17 | 1.17 | -0.00 |
| gk.goals_conceded_gk_gt3m_off_line | 0.33 | 0.67 | +0.33 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.79 | 1.75 | -0.04 |
| gk.hands.hold_mean_s | 1.49 | 1.38 | -0.11 |
| gk.hands.holds | 1.50 | 1.83 | +0.33 |
| gk.line_dist_at_conceded_shot_mean_m | 2.96 | 2.64 | -0.32 |
| gk.line_dist_max_m | 7.72 | 8.04 | +0.31 |
| gk.line_dist_mean_m | 4.60 | 4.60 | -0.01 |
| gk.parries | 1 | 0.83 | -0.17 |
| gk.parry_central_rest_pct | 0 | 0 | +0.00 |
| gk.pct_outside_6yd | 0.84 | 0.77 | -0.07 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0 | 0 | +0.00 |
| gk.rush_count | 3.83 | 4 | +0.17 |
| gk.rush_per_10min | 3.83 | 4 | +0.17 |
| gk.saves | 2.33 | 2.17 | -0.17 |
| gk.tips_over | 0 | 0 | +0.00 |
| match.fouls | 2.50 | 1.83 | -0.67 |
| match.goals | 1.17 | 1.17 | -0.00 |
| match.offsides | 0.17 | 0.17 | +0.00 |
| match.passes_completed_pct | 78.90 | 81.66 | +2.76 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 4.67 | 5.33 | +0.67 |
| match.shots_on_target | 2 | 3.17 | +1.17 |
| move.accel_from_pos_mean_mps2 | 11.36 | 11.69 | +0.33 |
| move.accel_gt10_pct | 42.58 | 43.88 | +1.30 |
| move.accel_mean_mps2 | 11.33 | 11.65 | +0.33 |
| move.class_time_pct.0 | 6.50 | 6.51 | +0.00 |
| move.class_time_pct.1 | 2.66 | 3.36 | +0.70 |
| move.class_time_pct.2 | 70.17 | 69.32 | -0.86 |
| move.class_time_pct.3 | 20.67 | 20.82 | +0.15 |
| move.dspeed_max_mps_per_tick | 6.44 | 6.60 | +0.16 |
| move.heading_change_p95_deg_per_tick_gt3mps | 4.06 | 4.16 | +0.10 |
| move.heading_change_pct.0_10 | 98.62 | 98.52 | -0.10 |
| move.heading_change_pct.10_45 | 1.37 | 1.47 | +0.10 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | +0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | -0.00 |
| move.heading_sign_flips_per_player_min | 6.63 | 7.47 | +0.84 |
| move.lateral_accel_mean_mps2 | 7.11 | 7.39 | +0.28 |
| move.reversals_per_player_min | 0.01 | 0.00 | -0.00 |
| move.side_flips_by_class.0_per_player_min | 95.18 | 101.1 | +5.89 |
| move.side_flips_by_class.0_share_pct | 35.64 | 34.30 | -1.35 |
| move.side_flips_by_class.1_per_player_min | 36.40 | 43.51 | +7.11 |
| move.side_flips_by_class.1_share_pct | 5.55 | 7.61 | +2.07 |
| move.side_flips_by_class.2_per_player_min | 11.39 | 12.56 | +1.17 |
| move.side_flips_by_class.2_share_pct | 46.07 | 45.42 | -0.64 |
| move.side_flips_by_class.3_per_player_min | 10.77 | 11.67 | +0.90 |
| move.side_flips_by_class.3_share_pct | 12.75 | 12.67 | -0.08 |
| move.side_flips_cause.desired_per_player_min | 6.40 | 6.95 | +0.54 |
| move.side_flips_cause.filter_per_player_min | 9.42 | 10.33 | +0.91 |
| move.side_flips_cause.limiter_per_player_min | 0.79 | 0.92 | +0.13 |
| move.side_flips_cause.sampler_per_player_min | 0.76 | 0.98 | +0.22 |
| move.side_flips_per_player_min | 17.37 | 19.18 | +1.81 |
| move.side_flips_schmitt_per_player_min | 37.28 | 39.26 | +1.98 |
| move.side_flips_speed_ge3_per_player_min | 18.86 | 20.91 | +2.05 |
| move.side_flips_speed_lt3_per_player_min | 11.32 | 12.16 | +0.84 |
| move.speed_oscillation_pct | 3.63 | 3.70 | +0.07 |
| move.turn_rate_mean_deg_per_s | 86.14 | 90.22 | +4.09 |
| pass.attempts_per_10min | 175.5 | 180.8 | +5.33 |
| pass.clearances_per_10min | 4.33 | 3.83 | -0.50 |
| pass.completion.ground_pct | 89.38 | 89.56 | +0.18 |
| pass.completion.lofted_pct | 31.47 | 35.09 | +3.62 |
| pass.completion.switch_pct | 12.50 | 50 | +37.50 |
| pass.completion.through_pct | 92.20 | 92.88 | +0.68 |
| pass.completion_pct | 76.26 | 77.42 | +1.15 |
| pass.forward_share_pct | 61.75 | 60.44 | -1.31 |
| pass.ground_share_pct | 41.42 | 42.75 | +1.33 |
| pass.intercepted_pct | 19.71 | 18.83 | -0.88 |
| pass.lofted_share_pct | 24.43 | 24.13 | -0.30 |
| pass.mean_length_m | 15.94 | 15.68 | -0.26 |
| pass.restart_passes_per_10min | 8.67 | 6.67 | -2.00 |
| pass.switch_share_pct | 0.41 | 0.57 | +0.16 |
| pass.through_share_pct | 34.15 | 33.12 | -1.03 |
| press.closing_down_mean_s | 0.25 | 0.26 | +0.00 |
| press.closing_down_median_s | 0.01 | 0.01 | +0.00 |
| press.closing_down_unpressed_pct | 59.31 | 58.27 | -1.04 |
| press.pressure_share_pct | 24.69 | 25.85 | +1.16 |
| press.receptions_per_10min | 191.7 | 195.7 | +4.00 |
| punish.goal_pct_of_high_turnovers | 7.17 | 2.47 | -4.70 |
| punish.goals_within_10s_per_10min | 0.67 | 0.33 | -0.33 |
| punish.high_turnovers_won_per_10min | 12.33 | 13.33 | +1.00 |
| punish.shot_pct_of_high_turnovers | 20.18 | 10.79 | -9.39 |
| punish.shots_within_10s_per_10min | 2.33 | 1.83 | -0.50 |
| ref.advantages_played | 1.83 | 1.33 | -0.50 |
| ref.blue_cards | 0 | 0 | +0.00 |
| ref.fouls | 2.50 | 1.83 | -0.67 |
| ref.fouls.challenge_per_10min | 1.33 | 0.83 | -0.50 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.holding_pushing_per_10min | 0.17 | 0.17 | +0.00 |
| ref.fouls.impeding_per_10min | 1 | 0.83 | -0.17 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 2.50 | 1.83 | -0.67 |
| ref.fouls_per_yellow | 2 | 1.50 | -0.50 |
| ref.keeper_8s | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0 | 0.17 | +0.17 |
| ref.penalties_conceded | 0 | 0.17 | +0.17 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0.17 | 0.33 | +0.17 |
| ref.yellow_cards_per_10min | 0.17 | 0.33 | +0.17 |
| shape.attacking.anchor_dist_m.defender | 18.77 | 19.79 | +1.02 |
| shape.attacking.anchor_dist_m.forward | 23.36 | 24.02 | +0.65 |
| shape.attacking.anchor_dist_m.goalkeeper | 2.24 | 2.26 | +0.02 |
| shape.attacking.anchor_dist_m.midfielder | 15.13 | 17.16 | +2.03 |
| shape.attacking.anchor_dist_shape_m.defender | 15.18 | 15.98 | +0.80 |
| shape.attacking.anchor_dist_shape_m.forward | 18.79 | 18.71 | -0.07 |
| shape.attacking.anchor_dist_shape_m.midfielder | 9.13 | 11.23 | +2.10 |
| shape.attacking.bbox_area_m2 | 1758.8 | 1746.5 | -12.31 |
| shape.attacking.bbox_depth_m | 38.82 | 38.75 | -0.07 |
| shape.attacking.bbox_width_m | 44.13 | 43.89 | -0.25 |
| shape.attacking.length_m | 38.82 | 38.75 | -0.07 |
| shape.attacking.nearest_mate_mean_m | 11.63 | 11.57 | -0.06 |
| shape.attacking.nearest_mate_p10_m | 5.82 | 5.83 | +0.00 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 18.59 | 18.44 | -0.15 |
| shape.attacking.width_m | 44.13 | 43.89 | -0.25 |
| shape.defending.anchor_dist_m.defender | 17.54 | 18.28 | +0.74 |
| shape.defending.anchor_dist_m.forward | 25.60 | 26.21 | +0.61 |
| shape.defending.anchor_dist_m.goalkeeper | 2.51 | 2.51 | +0.00 |
| shape.defending.anchor_dist_m.midfielder | 15.48 | 17.28 | +1.80 |
| shape.defending.anchor_dist_shape_m.defender | 15.96 | 16.77 | +0.81 |
| shape.defending.anchor_dist_shape_m.forward | 19.44 | 19.20 | -0.25 |
| shape.defending.anchor_dist_shape_m.midfielder | 9.19 | 11.19 | +1.99 |
| shape.defending.bbox_area_m2 | 1411.5 | 1413.1 | +1.58 |
| shape.defending.bbox_depth_m | 35.62 | 35.67 | +0.04 |
| shape.defending.bbox_width_m | 38.05 | 37.96 | -0.09 |
| shape.defending.length_m | 35.62 | 35.67 | +0.04 |
| shape.defending.line_x_std_m | 5.40 | 5.29 | -0.11 |
| shape.defending.line_x_variance_m2 | 51.33 | 49.24 | -2.09 |
| shape.defending.nearest_mate_mean_m | 10.39 | 10.26 | -0.13 |
| shape.defending.nearest_mate_p10_m | 5.69 | 5.14 | -0.55 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 70.75 | 70.43 | -0.32 |
| shape.defending.stretch_m | 16.42 | 16.34 | -0.08 |
| shape.defending.swarm2_pct | 0.47 | 2.76 | +2.29 |
| shape.defending.swarm3_pct | 0 | 0.00 | +0.00 |
| shape.defending.width_m | 38.05 | 37.96 | -0.09 |
| shot.count | 4.67 | 5.33 | +0.67 |
| shot.goals_per_shot | 0.36 | 0.26 | -0.10 |
| shot.mean_distance_m | 10.91 | 13.38 | +2.47 |
| shot.outside_box_pct | 0 | 10.42 | +10.42 |
| shot.penalties | 0 | 0.17 | +0.17 |
| shot.per_10min | 4.67 | 5.33 | +0.67 |
| shot.sot_pct | 51.11 | 58.93 | +7.82 |
| shot.xg | 0.87 | 0.91 | +0.04 |
| shot.xg_per_10min | 0.87 | 0.91 | +0.04 |
| shot.xg_per_shot | 0.19 | 0.18 | -0.01 |
| support.carrier_pct_of_open_play | 15.67 | 15.02 | -0.65 |
| support.cluster_pct | 6.41 | 5.08 | -1.33 |
| support.depth_m | 37.99 | 37.95 | -0.05 |
| support.forward_options_mean | 0.54 | 0.57 | +0.03 |
| support.nearest_option_dist_m | 13.23 | 13.33 | +0.10 |
| support.open_options_mean | 3.36 | 3.32 | -0.04 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 73.20 | 72.21 | -0.99 |
| support.passes_completed_tracked | 133.7 | 138.5 | +4.83 |
| support.release_pass_completed_pct | 51.98 | 58.33 | +6.35 |
| support.releases_per_10min | 3.33 | 3.33 | +0.00 |
| support.run_abandon_per_10min | 0 | 0 | +0.00 |
| support.runs_in_behind_per_10min | 0.67 | 1.17 | +0.50 |
| support.ticks_with_le1_option_pct | 23.29 | 26.17 | +2.87 |
| support.width_m | 43.54 | 42.98 | -0.56 |
| trans.count_per_10min | 30.17 | 31.83 | +1.67 |
| trans.counterpress_pct | 59.41 | 66.96 | +7.55 |
| trans.forward_recovery_speed_mps_0_5s | 7.30 | 7.02 | -0.28 |
| trans.forward_sprint_share_0_5s | 69.85 | 65.98 | -3.87 |
| trans.forward_sprint_share_0_5s_7mps | 62.69 | 58.38 | -4.31 |
| trans.forwards_staying_high_mean | 1.49 | 1.24 | -0.24 |
| trans.in_shape_at_turnover_pct | 49.24 | 58.74 | +9.50 |
| trans.mid_recovery_speed_mps_0_5s | 6.64 | 6.51 | -0.13 |
| trans.mid_sprint_share_0_5s | 61.39 | 60.04 | -1.35 |
| trans.mid_sprint_share_0_5s_7mps | 52.53 | 50.57 | -1.96 |
| trans.outfield_stamina_end_permille | 891.9 | 890.4 | -1.48 |
| trans.pct_outfield_behind_ball_at_3s | 71.49 | 71.95 | +0.46 |
| trans.pct_outfield_behind_ball_at_6s | 78.32 | 80.27 | +1.96 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 12.50 | 12.77 | +0.27 |
| trans.time_to_shape_s | 1.17 | 0.89 | -0.28 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 26.56 | 22.34 | -4.22 |
| trans.time_to_shape_static_s | 0.69 | 0.88 | +0.18 |

Final hashes identical to baseline: false


