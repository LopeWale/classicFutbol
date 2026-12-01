# Match analytics

Preset: `levels`

## Level distinctness: 11v11 CPU vs CPU, same level both sides (10 min x 3 seeds from 1)

No two levels play an identical match.

Distinguishable signature metrics (|legendary - amateur| >= 2 standard errors of the seed-to-seed noise): **18 of 24**.

Adjacent levels, signature metrics that differ by >= 2 standard errors of the two levels' seed noise: amateur -> semi_pro: **10**, semi_pro -> professional: **4**, professional -> world_class: **8**, world_class -> legendary: **9**.

| metric | amateur | semi_pro | professional | world_class | legendary | trend | top - bottom | seed SD | z | distinct | adjacent-step z |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|---|
| def.tackle_attempts_per_10min | 3.66 | 16.83 | 20.33 | 20 | 29.66 | non-monotone | +26.00 | 3.69 | +8.6 | **yes** | **+8.1** / +0.8 / -0.1 / **+5.3** |
| def.tackles_won_per_10min | 3.49 | 8.83 | 13.67 | 14.33 | 19.50 | increasing | +16.00 | 2.59 | +7.6 | **yes** | **+4.2** / +1.7 / +0.2 / **+3.4** |
| def.interceptions_per_10min | 21.80 | 28.17 | 31.83 | 30.17 | 32.66 | non-monotone | +10.86 | 2.51 | +5.3 | **yes** | **+7.1** / +1.3 / -0.6 / +1.5 |
| press.closing_down_mean_s | 0.42 | 0.33 | 0.36 | 0.38 | 0.25 | non-monotone | -0.17 | 0.08 | -2.8 | **yes** | -1.5 / +0.4 / +0.3 / **-3.0** |
| press.closing_down_median_s | 0.10 | 0.05 | 0.05 | 0.04 | 0.03 | non-monotone | -0.07 | 0.04 | -2.1 | **yes** | -2.0 / +0.1 / -0.1 / -0.7 |
| press.closing_down_unpressed_pct | 48.84 | 51.83 | 48.74 | 53.43 | 55.46 | non-monotone | +6.63 | 2.59 | +3.1 | **yes** | **+2.3** / -1.9 / +1.6 / +0.8 |
| press.pressure_share_pct | 35.49 | 28.70 | 32.08 | 24.26 | 29.55 | non-monotone | -5.94 | 2.32 | -3.1 | **yes** | **-3.4** / +1.3 / **-3.7** / **+4.0** |
| pass.attempts_per_10min | 139.1 | 147.7 | 152.8 | 164.5 | 182.5 | increasing | +43.33 | 7.31 | +7.3 | **yes** | +1.9 / +0.8 / +1.5 / **+2.7** |
| pass.through_share_pct | 20.31 | 36.84 | 38.69 | 32.18 | 34.95 | non-monotone | +14.64 | 2.97 | +6.0 | **yes** | **+7.9** / +0.9 / **-2.4** / +0.9 |
| pass.lofted_share_pct | 16.94 | 24.34 | 24.55 | 25.42 | 23.45 | non-monotone | +6.51 | 1.73 | +4.6 | **yes** | **+4.5** / +0.2 / +0.7 / -1.4 |
| pass.switch_share_pct | 0.26 | 0.25 | 0.56 | 0.18 | 0.19 | non-monotone | -0.06 | 0.28 | -0.3 | no | -0.0 / +1.1 / -1.2 / +0.0 |
| pass.forward_share_pct | 66.87 | 66.60 | 61.24 | 61.61 | 59.36 | non-monotone | -7.51 | 2.35 | -3.9 | **yes** | -0.1 / **-2.3** / +0.2 / **-2.0** |
| pass.mean_length_m | 15.05 | 16.28 | 16.07 | 16.19 | 15.71 | non-monotone | +0.66 | 0.38 | +2.1 | **yes** | **+5.2** / -0.6 / +0.5 / -1.4 |
| pass.completion_pct | 80.11 | 78.17 | 77.02 | 76.57 | 77.49 | non-monotone | -2.62 | 1.80 | -1.8 | no | -1.1 / -0.6 / -0.3 / +0.8 |
| shot.per_10min | 6.49 | 5.17 | 6.83 | 4 | 2.17 | non-monotone | -4.33 | 0.87 | -6.1 | **yes** | -1.5 / **+2.7** / **-5.4** / **-3.5** |
| shot.sot_pct | 28.47 | 31.75 | 52.59 | 61.94 | 47.22 | non-monotone | +18.75 | 15.92 | +1.4 | no | +0.2 / +1.8 / +1.0 / -1.1 |
| shot.xg_per_shot | 0.17 | 0.16 | 0.28 | 0.16 | 0.21 | non-monotone | +0.04 | 0.07 | +0.7 | no | -0.4 / **+2.9** / **-3.2** / +0.7 |
| shot.goals_per_shot | 0.14 | 0.16 | 0.26 | 0.32 | 0.33 | increasing | +0.20 | 0.14 | +1.7 | no | +0.2 / +1.1 / +0.5 / +0.1 |
| punish.high_turnovers_won_per_10min | 5.66 | 8 | 12 | 8.33 | 12.83 | non-monotone | +7.17 | 1.56 | +5.6 | **yes** | **+4.5** / **+2.2** / **-2.0** / **+5.3** |
| punish.shot_pct_of_high_turnovers | 22.28 | 21.20 | 26.86 | 19.37 | 7.16 | non-monotone | -15.13 | 8.83 | -2.1 | **yes** | -0.1 / +0.9 / **-2.1** / **-2.5** |
| trans.counterpress_pct | 37.09 | 51.44 | 57.80 | 51.09 | 59.57 | non-monotone | +22.48 | 8.33 | +3.3 | **yes** | **+2.1** / +0.8 / -1.0 / +1.4 |
| ref.fouls_per_10min | 0.67 | 1 | 1 | 2.17 | 3.17 | increasing (with ties) | +2.50 | 0.84 | +3.7 | **yes** | +0.8 / +0.0 / **+2.2** / +1.1 |
| contact.episodes_per_10min | 113.5 | 123.7 | 118.3 | 137.7 | 153.3 | non-monotone | +39.80 | 14.66 | +3.3 | **yes** | +0.9 / -0.3 / +1.3 / +1.6 |
| match.goals | 0.83 | 1 | 1.83 | 0.83 | 0.83 | non-monotone | +0.00 | 0.61 | +0.0 | no | +0.2 / +1.6 / **-4.2** / +0.0 |

## Level distinctness: 5v5 CPU vs CPU, same level both sides (10 min x 3 seeds from 1)

No two levels play an identical match.

Distinguishable signature metrics (|legendary - amateur| >= 2 standard errors of the seed-to-seed noise): **14 of 24**.

Adjacent levels, signature metrics that differ by >= 2 standard errors of the two levels' seed noise: amateur -> semi_pro: **6**, semi_pro -> professional: **4**, professional -> world_class: **11**, world_class -> legendary: **7**.

| metric | amateur | semi_pro | professional | world_class | legendary | trend | top - bottom | seed SD | z | distinct | adjacent-step z |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|---|
| def.tackle_attempts_per_10min | 7.65 | 23.83 | 24.49 | 33.13 | 48.17 | increasing | +40.51 | 2.82 | +17.6 | **yes** | **+8.0** / +0.2 / **+2.9** / **+6.4** |
| def.tackles_won_per_10min | 6.49 | 13.67 | 14.16 | 22.64 | 29.33 | increasing | +22.84 | 2.62 | +10.7 | **yes** | **+4.3** / +0.3 / **+3.3** / **+2.3** |
| def.interceptions_per_10min | 14.97 | 19.33 | 20.32 | 21.31 | 19.67 | non-monotone | +4.69 | 2.97 | +1.9 | no | **+3.0** / +0.4 / +0.4 / -0.5 |
| press.closing_down_mean_s | 0.36 | 0.33 | 0.33 | 0.34 | 0.28 | non-monotone | -0.08 | 0.03 | -3.1 | **yes** | -1.1 / -0.0 / +0.9 / **-5.3** |
| press.closing_down_median_s | 0.09 | 0.06 | 0.09 | 0.08 | 0.05 | non-monotone | -0.04 | 0.02 | -1.9 | no | -1.3 / +1.7 / -0.7 / -1.2 |
| press.closing_down_unpressed_pct | 47.80 | 46.04 | 46.20 | 49.22 | 49.41 | non-monotone | +1.61 | 2.88 | +0.7 | no | -0.6 / +0.1 / +1.9 / +0.1 |
| press.pressure_share_pct | 35.64 | 38.27 | 31.78 | 29.02 | 31.15 | non-monotone | -4.49 | 2.94 | -1.9 | no | +0.7 / **-3.1** / **-2.3** / +1.8 |
| pass.attempts_per_10min | 169.0 | 180.3 | 193.9 | 217.3 | 217.3 | increasing | +48.29 | 8.93 | +6.6 | **yes** | +1.2 / +1.5 / **+4.3** / +0.0 |
| pass.through_share_pct | 15.49 | 34.06 | 38.74 | 41.71 | 39.90 | non-monotone | +24.41 | 1.93 | +15.5 | **yes** | **+8.7** / **+3.9** / **+2.6** / -1.7 |
| pass.lofted_share_pct | 2.26 | 2.66 | 4.16 | 2.50 | 3.36 | non-monotone | +1.10 | 0.93 | +1.4 | no | +0.8 / **+2.3** / **-2.7** / +0.9 |
| pass.switch_share_pct | 0.60 | 0.64 | 1.31 | 1.78 | 1.73 | non-monotone | +1.13 | 0.75 | +1.8 | no | +0.1 / +1.0 / +0.6 / -0.1 |
| pass.forward_share_pct | 45.89 | 50.69 | 51.92 | 50.75 | 48.73 | non-monotone | +2.85 | 2.41 | +1.4 | no | +1.8 / +1.1 / -0.8 / -1.6 |
| pass.mean_length_m | 11.80 | 12.18 | 12.31 | 12.45 | 12.50 | increasing | +0.69 | 0.39 | +2.2 | **yes** | +1.2 / +0.4 / +0.4 / +0.2 |
| pass.completion_pct | 88.77 | 87.59 | 86.95 | 86.26 | 87.69 | non-monotone | -1.08 | 1.09 | -1.2 | no | -1.3 / -0.6 / -0.7 / **+3.0** |
| shot.per_10min | 12.48 | 11 | 15.16 | 7.99 | 6.33 | non-monotone | -6.14 | 2.61 | -2.9 | **yes** | -0.7 / +1.5 / **-3.5** / -1.0 |
| shot.sot_pct | 45.39 | 46.23 | 51.29 | 51.87 | 64.76 | increasing | +19.37 | 11.20 | +2.1 | **yes** | +0.1 / +0.5 / +0.1 / +1.3 |
| shot.xg_per_shot | 0.21 | 0.26 | 0.23 | 0.20 | 0.26 | non-monotone | +0.04 | 0.04 | +1.4 | no | +1.3 / -1.3 / -1.3 / +1.8 |
| shot.goals_per_shot | 0.14 | 0.25 | 0.27 | 0.16 | 0.36 | non-monotone | +0.22 | 0.08 | +3.3 | **yes** | +1.8 / +0.4 / -1.3 / **+2.3** |
| punish.high_turnovers_won_per_10min | 5.49 | 10.17 | 10.50 | 9.16 | 10.67 | non-monotone | +5.18 | 2.13 | +3.0 | **yes** | **+2.4** / +0.1 / -0.7 / +1.9 |
| punish.shot_pct_of_high_turnovers | 40.38 | 27.29 | 32.83 | 15.46 | 16.36 | non-monotone | -24.01 | 7.87 | -3.7 | **yes** | -1.7 / +0.7 / **-2.9** / +0.2 |
| trans.counterpress_pct | 27.84 | 42.76 | 42.43 | 48.35 | 49.09 | non-monotone | +21.26 | 6.52 | +4.0 | **yes** | **+2.2** / -0.0 / +1.6 / +0.2 |
| ref.fouls_per_10min | 0.33 | 0.33 | 0.17 | 0.50 | 2.83 | non-monotone | +2.50 | 0.34 | +9.0 | **yes** | +0.0 / -0.7 / **+2.0** / **+7.0** |
| contact.episodes_per_10min | 90.49 | 94.67 | 97.94 | 118.2 | 151.7 | increasing | +61.18 | 8.69 | +8.6 | **yes** | +0.4 / +0.6 / **+3.6** / **+5.7** |
| match.goals | 1.67 | 2.50 | 3.83 | 1.17 | 2.33 | non-monotone | +0.67 | 0.85 | +1.0 | no | +1.9 / **+4.0** / **-3.9** / +1.2 |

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
| 5v5_amateur_vs_amateur_10min_3x1 | 14 **high** / 11 | 50.53 **high** / 40.26 | 0.33 / 0.33 | 0 **low** / 0 **low** | 0 / 0 | 89.47 / 88.07 |
| 5v5_semi_pro_vs_semi_pro_10min_3x1 | 12.33 **high** / 9.67 | 37.22 **low** / 55.24 **high** | 0 **low** / 0.67 | 0 **low** / 0 **low** | 0 / 0 | 87.85 / 87.32 |
| 5v5_professional_vs_professional_10min_3x1 | 10.67 / 19.67 **high** | 50.59 **high** / 51.98 **high** | 0.33 / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 85.66 / 88.25 |
| 5v5_world_class_vs_world_class_10min_3x1 | 10.33 / 5.67 **low** | 48.74 / 55 **high** | 0.67 / 0.33 | 0 **low** / 0 **low** | 0 / 0 | 86.92 / 85.59 |
| 5v5_legendary_vs_legendary_10min_3x1 | 7 **low** / 5.67 **low** | 65.08 **high** / 64.44 **high** | 1.67 / 4 **high** | 0.33 / 0.33 | 0 / 0 | 88.42 / 86.96 |
| 11v11_amateur_vs_amateur_10min_3x1 | 3.67 **low** / 9.33 **high** | 36.11 **low** / 20.83 **low** | 0.33 / 1 | 0.33 / 0.33 | 0 / 0 | 78.43 / 81.79 |
| 11v11_semi_pro_vs_semi_pro_10min_3x1 | 5 / 5.33 | 32.54 **low** / 30.95 **low** | 0.67 / 1.33 | 0.33 / 0 **low** | 0 / 0 | 79.73 / 76.60 **low** |
| 11v11_professional_vs_professional_10min_3x1 | 6.67 / 7 | 64.44 **high** / 40.74 **low** | 1.67 / 0.33 | 0.67 **high** / 0 **low** | 0 / 0 | 75.30 **low** / 78.75 |
| 11v11_world_class_vs_world_class_10min_3x1 | 3.33 **low** / 4.67 | 85 **high** / 38.89 **low** | 1.33 / 3 **high** | 0 **low** / 0.33 | 0 / 0 | 75.42 **low** / 77.71 **low** |
| 11v11_legendary_vs_legendary_10min_3x1 | 1.67 **low** / 2.67 **low** | 41.67 **low** / 50 | 2.67 **high** / 3.67 **high** | 0.33 / 0 **low** | 0 / 0 | 78.23 / 76.74 **low** |

## 5v5 amateur vs amateur (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `01bf3a80bc5340bb` | |
| 2 | `cf93a528d82103ec` | |
| 3 | `5c60a323aece0ca4` | |

Match meta (mean over seeds): goals_total = 3.33, open_play_minutes = 10.02, open_play_pct_of_ticks = 95.39, shots_total = 25, ticks_simulated = 37815

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 0.33 | **0.33** |
| goals | 1.67 | 1.67 | **1.67** |
| offsides | 0 | 0.67 | **0.33** |
| passes_completed_pct | 89.79 | 87.82 | **88.81** |
| possession_pct | 49.65 | 50.35 | **50** |
| shots | 14 | 11 | **12.50** |
| shots_on_target | 7 | 4.33 | **5.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 14 | 11 | **12.50** |
| goals_per_shot | 0.12 | 0.16 | **0.14** |
| mean_distance_m | 12.43 | 10.79 | **11.61** |
| outside_box_pct | 66.98 | 56.41 | **61.70** |
| penalties | 0 | 0 | **0** |
| per_10min | 13.97 | 10.98 | **12.48** |
| sot_pct | 50.53 | 40.26 | **45.39** |
| xg | 2.52 | 2.68 | **2.60** |
| xg_per_10min | 2.52 | 2.68 | **2.60** |
| xg_per_shot | 0.18 | 0.25 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 167.7 | 170.4 | **169.0** |
| clearances_per_10min | 2.33 | 3.33 | **2.83** |
| completion.ground_pct | 89.79 | 89.09 | **89.44** |
| completion.lofted_pct | 66.67 | 47.22 | **56.94** |
| completion.switch_pct | 100 | 55.56 | **77.78** |
| completion.through_pct | 90.10 | 92.59 | **91.35** |
| completion_pct | 89.47 | 88.07 | **88.77** |
| forward_share_pct | 48.92 | 42.85 | **45.89** |
| ground_share_pct | 81.71 | 82.78 | **82.24** |
| intercepted_pct | 8.95 | 8.78 | **8.86** |
| lofted_share_pct | 1.39 | 3.14 | **2.26** |
| mean_length_m | 11.48 | 12.13 | **11.80** |
| restart_passes_per_10min | 10.65 | 8.99 | **9.82** |
| switch_share_pct | 0.21 | 0.99 | **0.60** |
| through_share_pct | 16.91 | 14.08 | **15.49** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 16.97 | 15.31 | **16.14** |
| interceptions_per_10min | 14.98 | 14.97 | **14.97** |
| tackle_attempts_per_10min | 7.65 | 7.66 | **7.65** |
| tackle_success_pct | 82.14 | 89.17 | **85.65** |
| tackles_won_per_10min | 6.32 | 6.66 | **6.49** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.38 | 0.35 | **0.36** |
| closing_down_median_s | 0.08 | 0.09 | **0.09** |
| closing_down_unpressed_pct | 45.36 | 50.23 | **47.80** |
| pressure_share_pct | 35.68 | 35.61 | **35.64** |
| receptions_per_10min | 181.7 | 185.0 | **183.4** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 26.19 | 20.83 | **23.51** |
| goals_within_10s_per_10min | 1.00 | 1.00 | **1.00** |
| high_turnovers_won_per_10min | 5.33 | 5.66 | **5.49** |
| shot_pct_of_high_turnovers | 40.48 | 40.28 | **40.38** |
| shots_within_10s_per_10min | 2.00 | 2.33 | **2.16** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.33 | **0.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.33 | 0.33 | **0.33** |
| fouls.challenge_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 0.33 | **0.33** |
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
| carrier_episodes_per_10min | 7.65 | 10.65 | **9.15** |
| controlled_player_episodes_per_10min | 62.21 | 60.54 | **61.38** |
| episodes_per_10min | 90.49 | 90.49 | **90.49** |
| initiated_per_10min | 50.90 | 39.59 | **45.24** |
| off_ball_episodes_per_10min | 72.19 | 72.19 | **72.19** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 36.11 | 47.30 | **41.71** |
| catches | 1 | 2.67 | **1.83** |
| claims_non_save | 0 | 1.33 | **0.67** |
| dive.count | 3 | 6.33 | **4.67** |
| dive.down_max_ticks | 29.67 | 33.33 | **31.50** |
| dive.down_mean_ticks | 17.11 | 20.06 | **18.59** |
| dive.duration_max_ticks | 37.67 | 44 | **40.83** |
| dive.duration_mean_ticks | 26 | 25.97 | **25.98** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 0 | 0 | **0** |
| dive.live_ball_down.airborne_ticks_per_10min | 40.93 | 73.53 | **57.23** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 43.59 | 76.86 | **60.22** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 5.99 | 28.92 | **17.46** |
| dive.live_ball_down_ticks | 49.67 | 106 | **77.83** |
| dive.live_ball_down_ticks_per_10min | 49.58 | 105.8 | **77.68** |
| dive.per_10min | 2.99 | 6.32 | **4.66** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 50.89 | 52.71 | **51.80** |
| excursion_mean_s | 0 | 0.06 | **0.03** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 1 | 4 | **2.50** |
| goals_conceded | 1.67 | 1.67 | **1.67** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 1.33 | **0.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.46 | 1.55 | **1.50** |
| hands.hold_mean_s | 1.46 | 1.30 | **1.38** |
| hands.holds | 1 | 3 | **2** |
| line_dist_at_conceded_shot_mean_m | 1.52 | 2.99 | **2.26** |
| line_dist_max_m | 4.95 | 5.32 | **5.14** |
| line_dist_mean_m | 3.07 | 3.11 | **3.09** |
| parries | 1.67 | 3 | **2.33** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0 | 0.01 | **0.01** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0 | 1 | **0.50** |
| rush_per_10min | 0 | 1.00 | **0.50** |
| saves | 3 | 6 | **4.50** |
| tips_over | 0.33 | 0.33 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 10.00 | 9.58 | **9.79** |
| attacking.anchor_dist_m.forward | 11.61 | 12.07 | **11.84** |
| attacking.anchor_dist_m.goalkeeper | 1.10 | 1.11 | **1.11** |
| attacking.anchor_dist_m.midfielder | 16.30 | 17.81 | **17.06** |
| attacking.anchor_dist_shape_m.defender | 5.00 | 4.84 | **4.92** |
| attacking.anchor_dist_shape_m.forward | 9.13 | 9.02 | **9.08** |
| attacking.anchor_dist_shape_m.midfielder | 9.44 | 11.42 | **10.43** |
| attacking.bbox_area_m2 | 353.3 | 355.6 | **354.4** |
| attacking.bbox_depth_m | 20.84 | 20.86 | **20.85** |
| attacking.bbox_width_m | 17.16 | 17.21 | **17.18** |
| attacking.length_m | 20.84 | 20.86 | **20.85** |
| attacking.nearest_mate_mean_m | 11.05 | 11.16 | **11.11** |
| attacking.nearest_mate_p10_m | 4.51 | 4.36 | **4.43** |
| attacking.pct_of_open_play | 48.75 | 51.25 | **50** |
| attacking.stretch_m | 9.98 | 10.02 | **10.00** |
| attacking.width_m | 17.16 | 17.21 | **17.18** |
| defending.anchor_dist_m.defender | 8.23 | 8.22 | **8.23** |
| defending.anchor_dist_m.forward | 15.58 | 15.73 | **15.66** |
| defending.anchor_dist_m.goalkeeper | 1.35 | 1.32 | **1.34** |
| defending.anchor_dist_m.midfielder | 14.32 | 15.41 | **14.87** |
| defending.anchor_dist_shape_m.defender | 7.59 | 7.90 | **7.74** |
| defending.anchor_dist_shape_m.forward | 8.40 | 8.40 | **8.40** |
| defending.anchor_dist_shape_m.midfielder | 7.67 | 9.20 | **8.44** |
| defending.bbox_area_m2 | 275.8 | 269.9 | **272.9** |
| defending.bbox_depth_m | 16.13 | 15.63 | **15.88** |
| defending.bbox_width_m | 16.56 | 16.87 | **16.72** |
| defending.length_m | 16.13 | 15.63 | **15.88** |
| defending.line_x_std_m | 4.39 | 4.12 | **4.25** |
| defending.line_x_variance_m2 | 28.37 | 26.33 | **27.35** |
| defending.nearest_mate_mean_m | 10.08 | 10.07 | **10.08** |
| defending.nearest_mate_p10_m | 5.41 | 5.41 | **5.41** |
| defending.pct_of_open_play | 51.25 | 48.75 | **50** |
| defending.pct_outfield_behind_ball | 62.87 | 63.33 | **63.10** |
| defending.stretch_m | 8.41 | 8.35 | **8.38** |
| defending.swarm2_pct | 0.19 | 0 | **0.10** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.56 | 16.87 | **16.72** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 23.62 | 21.63 | **22.63** |
| counterpress_pct | 29.78 | 25.90 | **27.84** |
| forward_recovery_speed_mps_0_5s | 6.02 | 6.18 | **6.10** |
| forward_sprint_share_0_5s | 51.30 | 55.30 | **53.30** |
| forward_sprint_share_0_5s_7mps | 40.43 | 43.99 | **42.21** |
| forwards_staying_high_mean | 0.78 | 0.78 | **0.78** |
| in_shape_at_turnover_pct | 34.29 | 27.39 | **30.84** |
| mid_recovery_speed_mps_0_5s | 6.17 | 6.25 | **6.21** |
| mid_sprint_share_0_5s | 55.75 | 54.91 | **55.33** |
| mid_sprint_share_0_5s_7mps | 43.90 | 44.97 | **44.44** |
| outfield_stamina_end_permille | 990.9 | 980.7 | **985.8** |
| pct_outfield_behind_ball_at_3s | 58.54 | 57.99 | **58.26** |
| pct_outfield_behind_ball_at_6s | 69.03 | 63.02 | **66.02** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 10.35 | 15.03 | **12.69** |
| time_to_shape_s | 1.58 | 1.77 | **1.67** |
| time_to_shape_static_capped_pct | 0 | 2.56 | **1.28** |
| time_to_shape_static_excluded_pct | 22.60 | 37.01 | **29.81** |
| time_to_shape_static_s | 1.77 | 2.03 | **1.90** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 23.69 | 23.60 | **23.65** |
| cluster_pct | 1.02 | 2.84 | **1.93** |
| depth_m | 20.69 | 20.87 | **20.78** |
| forward_options_mean | 0.17 | 0.16 | **0.17** |
| nearest_option_dist_m | 12.66 | 12.89 | **12.78** |
| open_options_mean | 1.23 | 1.18 | **1.20** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 64.11 | 62.55 | **63.33** |
| passes_completed_tracked | 149.3 | 147 | **148.2** |
| release_pass_completed_pct | 74.54 | 82.38 | **78.46** |
| releases_per_10min | 12.31 | 7.99 | **10.15** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 3.33 | 4.99 | **4.16** |
| ticks_with_le1_option_pct | 58.13 | 61.50 | **59.81** |
| width_m | 17.44 | 17.16 | **17.30** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.82 | 11.88 | **11.85** |
| accel_gt10_pct | 44.07 | 44.01 | **44.04** |
| accel_mean_mps2 | 11.78 | 11.84 | **11.81** |
| class_time_pct.0 | 11.90 | 12.07 | **11.98** |
| class_time_pct.1 | 7.92 | 7.77 | **7.85** |
| class_time_pct.2 | 60.32 | 59.61 | **59.96** |
| class_time_pct.3 | 19.86 | 20.55 | **20.21** |
| dspeed_max_mps_per_tick | 6.73 | 6.23 | **6.48** |
| heading_change_p95_deg_per_tick_gt3mps | 4.49 | 4.57 | **4.53** |
| heading_change_pct.0_10 | 97.98 | 98.00 | **97.99** |
| heading_change_pct.10_45 | 2.01 | 1.99 | **2.00** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 10.67 | 10.79 | **10.73** |
| lateral_accel_mean_mps2 | 7.84 | 7.92 | **7.88** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 90.83 | 89.79 | **90.31** |
| side_flips_by_class.0_share_pct | 40.88 | 41.09 | **40.98** |
| side_flips_by_class.1_per_player_min | 21.78 | 23.02 | **22.40** |
| side_flips_by_class.1_share_pct | 6.49 | 6.79 | **6.64** |
| side_flips_by_class.2_per_player_min | 18.55 | 18.31 | **18.43** |
| side_flips_by_class.2_share_pct | 42.31 | 41.38 | **41.85** |
| side_flips_by_class.3_per_player_min | 13.74 | 13.80 | **13.77** |
| side_flips_by_class.3_share_pct | 10.32 | 10.75 | **10.53** |
| side_flips_cause.desired_per_player_min | 11.33 | 11.21 | **11.27** |
| side_flips_cause.filter_per_player_min | 12.65 | 12.55 | **12.60** |
| side_flips_cause.limiter_per_player_min | 1.22 | 1.19 | **1.20** |
| side_flips_cause.sampler_per_player_min | 1.25 | 1.44 | **1.34** |
| side_flips_per_player_min | 26.45 | 26.39 | **26.42** |
| side_flips_schmitt_per_player_min | 40.37 | 39.30 | **39.84** |
| side_flips_speed_ge3_per_player_min | 35.42 | 35.15 | **35.28** |
| side_flips_speed_lt3_per_player_min | 10.65 | 10.78 | **10.71** |
| speed_oscillation_pct | 5.15 | 5.16 | **5.15** |
| turn_rate_mean_deg_per_s | 106.4 | 106.4 | **106.4** |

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
| correction_vel_corrected_p50_mps | 0.33 | 0.32 | **0.33** |
| correction_vel_corrected_p99_mps | 12.09 | 12.26 | **12.17** |
| correction_vel_corrected_pct | 0.08 | 0.08 | **0.08** |
| correction_vel_max_mps | 12.33 | 12.72 | **12.53** |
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
| cruise_over72_pct | 28.16 | 29.00 | **28.58** |
| dual_chaser_pct_of_loose | 15.38 | 14.86 | **15.12** |
| dual_chaser_ticks_per_min | 286.7 | 277.1 | **281.9** |
| engagers3_pct_of_carrier_ticks | 0.01 | 0 | **0.00** |
| engagers3_ticks_per_min | 0.07 | 0 | **0.03** |
| mark_steal_per_defender_min | 0.20 | 0.14 | **0.17** |
| max_simultaneous_chasers | 3.33 | 3.67 | **3.50** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 3.67 | 3.67 | **3.67** |
| headers_clear | 1.33 | 0.33 | **0.83** |
| headers_pass | 0.67 | 1 | **0.83** |
| headers_shot | 1.67 | 2.33 | **2** |
| jumps_gk | 4 | 5.67 | **4.83** |
| jumps_outfield | 7.33 | 7.33 | **7.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.85 | 15.88 | 31-46 |
| width_m | 17.18 | 16.72 | 35-48 |
| stretch_m | 10.00 | 8.38 | 7-16 |
| nearest_mate_mean_m | 11.11 | 10.08 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.43 | 5.41 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 semi_pro vs semi_pro (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty semi_pro --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `3efffdf130b91edd` | |
| 2 | `90f1b2040364a72a` | |
| 3 | `9a2a0b6c353c5fd2` | |

Match meta (mean over seeds): goals_total = 5, open_play_minutes = 10, open_play_pct_of_ticks = 94.26, shots_total = 22, ticks_simulated = 38194.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0.67 | **0.33** |
| goals | 3 | 2 | **2.50** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 88.07 | 87.77 | **87.92** |
| possession_pct | 52.65 | 47.35 | **50** |
| shots | 12.33 | 9.67 | **11** |
| shots_on_target | 4.33 | 4.67 | **4.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 12.33 | 9.67 | **11** |
| goals_per_shot | 0.25 | 0.25 | **0.25** |
| mean_distance_m | 10.18 | 9.37 | **9.78** |
| outside_box_pct | 42.22 | 37.62 | **39.92** |
| penalties | 0 | 0 | **0** |
| per_10min | 12.33 | 9.67 | **11** |
| sot_pct | 37.22 | 55.24 | **46.23** |
| xg | 2.95 | 2.57 | **2.76** |
| xg_per_10min | 2.95 | 2.57 | **2.76** |
| xg_per_shot | 0.24 | 0.29 | **0.26** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 179.3 | 181.3 | **180.3** |
| clearances_per_10min | 3 | 3 | **3** |
| completion.ground_pct | 91.41 | 90.41 | **90.91** |
| completion.lofted_pct | 8.33 | 65.19 | **36.76** |
| completion.switch_pct | 50 | 66.67 | **58.33** |
| completion.through_pct | 86.65 | 83.09 | **84.87** |
| completion_pct | 87.85 | 87.32 | **87.59** |
| forward_share_pct | 53.50 | 47.87 | **50.69** |
| ground_share_pct | 63.30 | 63.26 | **63.28** |
| intercepted_pct | 10.44 | 11.00 | **10.72** |
| lofted_share_pct | 2.24 | 3.09 | **2.66** |
| mean_length_m | 12.31 | 12.06 | **12.18** |
| restart_passes_per_10min | 8 | 11.33 | **9.67** |
| switch_share_pct | 0.56 | 0.73 | **0.64** |
| through_share_pct | 34.47 | 33.65 | **34.06** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 19.33 | 19.33 | **19.33** |
| interceptions_per_10min | 20 | 18.67 | **19.33** |
| tackle_attempts_per_10min | 21.67 | 26 | **23.83** |
| tackle_success_pct | 66.09 | 49.44 | **57.76** |
| tackles_won_per_10min | 14.33 | 13 | **13.67** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.31 | 0.34 | **0.33** |
| closing_down_median_s | 0.07 | 0.06 | **0.06** |
| closing_down_unpressed_pct | 47.22 | 44.87 | **46.04** |
| pressure_share_pct | 36.72 | 39.82 | **38.27** |
| receptions_per_10min | 200.3 | 200.3 | **200.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 6.27 | 8.33 | **7.30** |
| goals_within_10s_per_10min | 0.67 | 0.67 | **0.67** |
| high_turnovers_won_per_10min | 10.33 | 10 | **10.17** |
| shot_pct_of_high_turnovers | 37.32 | 17.26 | **27.29** |
| shots_within_10s_per_10min | 3.67 | 1.67 | **2.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0 | **0** |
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
| carrier_episodes_per_10min | 14 | 16.67 | **15.33** |
| controlled_player_episodes_per_10min | 60.67 | 66 | **63.33** |
| episodes_per_10min | 94.67 | 94.67 | **94.67** |
| initiated_per_10min | 47 | 47.67 | **47.33** |
| off_ball_episodes_per_10min | 64 | 64 | **64** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 36.11 | 38.89 | **37.50** |
| catches | 2 | 1 | **1.50** |
| claims_non_save | 1 | 1.33 | **1.17** |
| dive.count | 4 | 4.33 | **4.17** |
| dive.down_max_ticks | 38 | 26 | **32** |
| dive.down_mean_ticks | 23.53 | 15.61 | **19.57** |
| dive.duration_max_ticks | 66.33 | 41.33 | **53.83** |
| dive.duration_mean_ticks | 47.18 | 25.67 | **36.42** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 0 | 16.67 | **8.33** |
| dive.live_ball_down.airborne_ticks_per_10min | 68 | 50.67 | **59.33** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 74.33 | 61.67 | **68** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 5.67 | **2.83** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 14.33 | 12.67 | **13.50** |
| dive.live_ball_down_ticks | 88.67 | 80 | **84.33** |
| dive.live_ball_down_ticks_per_10min | 88.67 | 80 | **84.33** |
| dive.per_10min | 4 | 4.33 | **4.17** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 86.51 | 52.78 | **69.65** |
| excursion_mean_s | 0.24 | 0 | **0.12** |
| excursions_gt1s_per_10min | 0.33 | 0 | **0.17** |
| gathers | 3 | 2.33 | **2.67** |
| goals_conceded | 2 | 3 | **2.50** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 1.67 | **1** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.02 | 1.48 | **1.25** |
| hands.hold_mean_s | 0.65 | 1.19 | **0.92** |
| hands.holds | 2.67 | 1.67 | **2.17** |
| line_dist_at_conceded_shot_mean_m | 1.63 | 2.72 | **2.17** |
| line_dist_max_m | 6.02 | 5.20 | **5.61** |
| line_dist_mean_m | 3.08 | 3.08 | **3.08** |
| parries | 3 | 0.67 | **1.83** |
| parry_central_rest_pct | 16.67 | 0 | **8.33** |
| pct_outside_6yd | 0.07 | 0 | **0.04** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 1 | 0 | **0.50** |
| rush_per_10min | 1 | 0 | **0.50** |
| saves | 5 | 2.33 | **3.67** |
| tips_over | 0 | 0.67 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.68 | 9.60 | **9.64** |
| attacking.anchor_dist_m.forward | 12.67 | 12.92 | **12.80** |
| attacking.anchor_dist_m.goalkeeper | 1.13 | 1.11 | **1.12** |
| attacking.anchor_dist_m.midfielder | 16.36 | 15.64 | **16.00** |
| attacking.anchor_dist_shape_m.defender | 5.05 | 5.39 | **5.22** |
| attacking.anchor_dist_shape_m.forward | 8.92 | 9.68 | **9.30** |
| attacking.anchor_dist_shape_m.midfielder | 9.82 | 8.91 | **9.37** |
| attacking.bbox_area_m2 | 345.8 | 351.0 | **348.4** |
| attacking.bbox_depth_m | 20.71 | 20.26 | **20.49** |
| attacking.bbox_width_m | 16.63 | 17.10 | **16.87** |
| attacking.length_m | 20.71 | 20.26 | **20.49** |
| attacking.nearest_mate_mean_m | 10.95 | 10.89 | **10.92** |
| attacking.nearest_mate_p10_m | 4.29 | 4.12 | **4.21** |
| attacking.pct_of_open_play | 51.47 | 48.53 | **50** |
| attacking.stretch_m | 9.81 | 9.84 | **9.82** |
| attacking.width_m | 16.63 | 17.10 | **16.87** |
| defending.anchor_dist_m.defender | 8.47 | 8.44 | **8.46** |
| defending.anchor_dist_m.forward | 15.84 | 16.28 | **16.06** |
| defending.anchor_dist_m.goalkeeper | 1.33 | 1.32 | **1.32** |
| defending.anchor_dist_m.midfielder | 14.21 | 14.58 | **14.39** |
| defending.anchor_dist_shape_m.defender | 7.79 | 7.86 | **7.82** |
| defending.anchor_dist_shape_m.forward | 8.87 | 9.23 | **9.05** |
| defending.anchor_dist_shape_m.midfielder | 7.61 | 7.81 | **7.71** |
| defending.bbox_area_m2 | 271.3 | 254.8 | **263.1** |
| defending.bbox_depth_m | 16.15 | 15.40 | **15.77** |
| defending.bbox_width_m | 16.29 | 16.28 | **16.28** |
| defending.length_m | 16.15 | 15.40 | **15.77** |
| defending.line_x_std_m | 4.58 | 4.55 | **4.56** |
| defending.line_x_variance_m2 | 31.17 | 30.95 | **31.06** |
| defending.nearest_mate_mean_m | 9.86 | 9.62 | **9.74** |
| defending.nearest_mate_p10_m | 4.95 | 4.69 | **4.82** |
| defending.pct_of_open_play | 48.53 | 51.47 | **50** |
| defending.pct_outfield_behind_ball | 60.98 | 62.64 | **61.81** |
| defending.stretch_m | 8.38 | 8.20 | **8.29** |
| defending.swarm2_pct | 0.14 | 0.31 | **0.23** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.29 | 16.28 | **16.28** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 32.67 | 34.67 | **33.67** |
| counterpress_pct | 46.23 | 39.29 | **42.76** |
| forward_recovery_speed_mps_0_5s | 5.99 | 6.05 | **6.02** |
| forward_sprint_share_0_5s | 52.60 | 52.30 | **52.45** |
| forward_sprint_share_0_5s_7mps | 40.28 | 40.00 | **40.14** |
| forwards_staying_high_mean | 0.84 | 0.91 | **0.88** |
| in_shape_at_turnover_pct | 33.81 | 34.43 | **34.12** |
| mid_recovery_speed_mps_0_5s | 6.06 | 6.06 | **6.06** |
| mid_sprint_share_0_5s | 54.30 | 52.48 | **53.39** |
| mid_sprint_share_0_5s_7mps | 42.42 | 41.68 | **42.05** |
| outfield_stamina_end_permille | 974.8 | 985.8 | **980.2** |
| pct_outfield_behind_ball_at_3s | 61.22 | 57.02 | **59.12** |
| pct_outfield_behind_ball_at_6s | 57.03 | 59.57 | **58.30** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 14.42 | 14.52 | **14.47** |
| time_to_shape_s | 1.15 | 1.20 | **1.18** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 31.56 | 29.08 | **30.32** |
| time_to_shape_static_s | 1.13 | 1.25 | **1.19** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 25.69 | 23.07 | **24.38** |
| cluster_pct | 2.15 | 3.23 | **2.69** |
| depth_m | 20.86 | 20.42 | **20.64** |
| forward_options_mean | 0.21 | 0.19 | **0.20** |
| nearest_option_dist_m | 12.80 | 12.81 | **12.81** |
| open_options_mean | 1.14 | 1.14 | **1.14** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 60.39 | 65.12 | **62.76** |
| passes_completed_tracked | 155 | 156 | **155.5** |
| release_pass_completed_pct | 72.90 | 60.58 | **66.74** |
| releases_per_10min | 18.67 | 17.67 | **18.17** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 5.33 | 5 | **5.17** |
| ticks_with_le1_option_pct | 60.12 | 61.38 | **60.75** |
| width_m | 16.96 | 16.90 | **16.93** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.16 | 12.20 | **12.18** |
| accel_gt10_pct | 45.59 | 45.26 | **45.42** |
| accel_mean_mps2 | 12.08 | 12.11 | **12.09** |
| class_time_pct.0 | 12.44 | 11.86 | **12.15** |
| class_time_pct.1 | 7.52 | 8.32 | **7.92** |
| class_time_pct.2 | 61.10 | 60.72 | **60.91** |
| class_time_pct.3 | 18.94 | 19.09 | **19.02** |
| dspeed_max_mps_per_tick | 6.50 | 6.18 | **6.34** |
| heading_change_p95_deg_per_tick_gt3mps | 4.58 | 4.57 | **4.58** |
| heading_change_pct.0_10 | 97.96 | 97.88 | **97.92** |
| heading_change_pct.10_45 | 2.03 | 2.11 | **2.07** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 12.06 | 12.55 | **12.31** |
| lateral_accel_mean_mps2 | 8.19 | 8.15 | **8.17** |
| reversals_per_player_min | 0 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 97.85 | 99.15 | **98.50** |
| side_flips_by_class.0_share_pct | 41.25 | 40.77 | **41.01** |
| side_flips_by_class.1_per_player_min | 28.09 | 27.65 | **27.87** |
| side_flips_by_class.1_share_pct | 7.16 | 8.01 | **7.59** |
| side_flips_by_class.2_per_player_min | 20.73 | 19.92 | **20.33** |
| side_flips_by_class.2_share_pct | 42.96 | 41.96 | **42.46** |
| side_flips_by_class.3_per_player_min | 13.42 | 13.94 | **13.68** |
| side_flips_by_class.3_share_pct | 8.63 | 9.25 | **8.94** |
| side_flips_cause.desired_per_player_min | 13.43 | 12.88 | **13.16** |
| side_flips_cause.filter_per_player_min | 13.36 | 13.23 | **13.29** |
| side_flips_cause.limiter_per_player_min | 1.09 | 1.14 | **1.12** |
| side_flips_cause.sampler_per_player_min | 1.62 | 1.57 | **1.60** |
| side_flips_per_player_min | 29.51 | 28.82 | **29.17** |
| side_flips_schmitt_per_player_min | 42.72 | 42.42 | **42.57** |
| side_flips_speed_ge3_per_player_min | 39.02 | 37.68 | **38.35** |
| side_flips_speed_lt3_per_player_min | 11.74 | 12.16 | **11.95** |
| speed_oscillation_pct | 5.11 | 5.22 | **5.16** |
| turn_rate_mean_deg_per_s | 108.6 | 108.6 | **108.6** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.15 | 0.15 | **0.15** |
| any.depth_mean_m | 0.12 | 0.12 | **0.12** |
| any.events_per_min | 0.07 | 0.07 | **0.07** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.10 | 0.10 | **0.10** |
| any.ticks_per_min | 0.10 | 0.10 | **0.10** |
| correction_vel_corrected_p50_mps | 0.42 | 0.46 | **0.44** |
| correction_vel_corrected_p99_mps | 12.47 | 12.85 | **12.66** |
| correction_vel_corrected_pct | 0.07 | 0.08 | **0.08** |
| correction_vel_max_mps | 13.80 | 13.16 | **13.48** |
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
| teammate.depth_max_m | 0 | 0.15 | **0.07** |
| teammate.depth_mean_m | 0 | 0.12 | **0.06** |
| teammate.events_per_min | 0 | 0.07 | **0.03** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.10 | **0.05** |
| teammate.ticks_per_min | 0 | 0.10 | **0.05** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 14.67 | 14.67 | **14.67** |
| depth.mean_cm | 18.08 | 18.08 | **18.08** |
| depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.67 | 0.67 | **0.67** |
| depth.ticks_gt5cm_per_10min | 1 | 1 | **1** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 29.89 | 28.53 | **29.21** |
| dual_chaser_pct_of_loose | 16.70 | 17.84 | **17.27** |
| dual_chaser_ticks_per_min | 304.5 | 324.8 | **314.6** |
| engagers3_pct_of_carrier_ticks | 0 | 0.05 | **0.03** |
| engagers3_ticks_per_min | 0 | 0.50 | **0.25** |
| mark_steal_per_defender_min | 0.04 | 0.19 | **0.12** |
| max_simultaneous_chasers | 3.67 | 4 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 1.33 | 5.67 | **3.50** |
| headers_clear | 0 | 1.67 | **0.83** |
| headers_pass | 0.33 | 1.33 | **0.83** |
| headers_shot | 1 | 2.67 | **1.83** |
| jumps_gk | 4 | 2.67 | **3.33** |
| jumps_outfield | 7 | 10.33 | **8.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.49 | 15.77 | 31-46 |
| width_m | 16.87 | 16.28 | 35-48 |
| stretch_m | 9.82 | 8.29 | 7-16 |
| nearest_mate_mean_m | 10.92 | 9.74 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.21 | 4.82 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `6c453305d8e53c6e` | |
| 2 | `c0dc7bfb4709aec0` | |
| 3 | `af33c5acb0049485` | |

Match meta (mean over seeds): goals_total = 7.67, open_play_minutes = 10.01, open_play_pct_of_ticks = 91.71, shots_total = 30.33, ticks_simulated = 39277.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 0 | **0.17** |
| goals | 3.33 | 4.33 | **3.83** |
| offsides | 1.33 | 3.33 | **2.33** |
| passes_completed_pct | 86.55 | 88.50 | **87.53** |
| possession_pct | 47.00 | 53.00 | **50** |
| shots | 10.67 | 19.67 | **15.17** |
| shots_on_target | 5.33 | 10 | **7.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 10.67 | 19.67 | **15.17** |
| goals_per_shot | 0.31 | 0.24 | **0.27** |
| mean_distance_m | 9.77 | 10.44 | **10.10** |
| outside_box_pct | 38.30 | 40.09 | **39.20** |
| penalties | 0 | 0 | **0** |
| per_10min | 10.66 | 19.66 | **15.16** |
| sot_pct | 50.59 | 51.98 | **51.29** |
| xg | 2.58 | 4.22 | **3.40** |
| xg_per_10min | 2.58 | 4.22 | **3.40** |
| xg_per_shot | 0.24 | 0.21 | **0.23** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 183.6 | 204.2 | **193.9** |
| clearances_per_10min | 3.67 | 2.33 | **3.00** |
| completion.ground_pct | 90.97 | 92.18 | **91.57** |
| completion.lofted_pct | 55.63 | 54.23 | **54.93** |
| completion.switch_pct | 14.29 | 72.22 | **43.25** |
| completion.through_pct | 82.38 | 84.68 | **83.53** |
| completion_pct | 85.66 | 88.25 | **86.95** |
| forward_share_pct | 54.08 | 49.76 | **51.92** |
| ground_share_pct | 53.67 | 60.53 | **57.10** |
| intercepted_pct | 11.78 | 9.30 | **10.54** |
| lofted_share_pct | 5.08 | 3.24 | **4.16** |
| mean_length_m | 12.60 | 12.02 | **12.31** |
| restart_passes_per_10min | 13.99 | 12.66 | **13.33** |
| switch_share_pct | 1.64 | 0.97 | **1.31** |
| through_share_pct | 41.26 | 36.23 | **38.74** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 17.99 | 20.99 | **19.49** |
| interceptions_per_10min | 18.99 | 21.65 | **20.32** |
| tackle_attempts_per_10min | 23.65 | 25.32 | **24.49** |
| tackle_success_pct | 49.66 | 66.19 | **57.93** |
| tackles_won_per_10min | 11.66 | 16.66 | **14.16** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.33 | **0.33** |
| closing_down_median_s | 0.08 | 0.10 | **0.09** |
| closing_down_unpressed_pct | 47.98 | 44.42 | **46.20** |
| pressure_share_pct | 29.85 | 33.70 | **31.78** |
| receptions_per_10min | 231.9 | 204.2 | **218.0** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 12.55 | 10.80 | **11.68** |
| goals_within_10s_per_10min | 1.00 | 1.33 | **1.17** |
| high_turnovers_won_per_10min | 7.66 | 13.33 | **10.50** |
| shot_pct_of_high_turnovers | 28.14 | 37.52 | **32.83** |
| shots_within_10s_per_10min | 2.33 | 5.66 | **4.00** |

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
| carrier_episodes_per_10min | 16.99 | 14.66 | **15.82** |
| controlled_player_episodes_per_10min | 63.63 | 63.96 | **63.80** |
| episodes_per_10min | 97.94 | 97.94 | **97.94** |
| initiated_per_10min | 53.30 | 44.64 | **48.97** |
| off_ball_episodes_per_10min | 66.30 | 66.30 | **66.30** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 31.94 | 55.56 | **43.75** |
| catches | 2.67 | 1.67 | **2.17** |
| claims_non_save | 1 | 0.33 | **0.67** |
| dive.count | 11 | 5.67 | **8.33** |
| dive.down_max_ticks | 41.67 | 39.67 | **40.67** |
| dive.down_mean_ticks | 18.89 | 24.03 | **21.46** |
| dive.duration_max_ticks | 61 | 61 | **61** |
| dive.duration_mean_ticks | 29.04 | 38.18 | **33.61** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 6.73 | 10.83 | **8.78** |
| dive.live_ball_down.airborne_ticks_per_10min | 133.9 | 77.29 | **105.6** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 155.6 | 80.29 | **117.9** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 22.99 | 14.99 | **18.99** |
| dive.live_ball_down_ticks | 178.7 | 95.33 | **137** |
| dive.live_ball_down_ticks_per_10min | 178.6 | 95.28 | **136.9** |
| dive.per_10min | 11.00 | 5.66 | **8.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 54.69 | 67.46 | **61.07** |
| excursion_mean_s | 0.16 | 0.22 | **0.19** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 3.67 | 2 | **2.83** |
| goals_conceded | 4.33 | 3.33 | **3.83** |
| goals_conceded_gk_gt3m_off_line | 3.33 | 2.33 | **2.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.52 | 1.80 | **1.66** |
| hands.hold_mean_s | 1.42 | 1.79 | **1.60** |
| hands.holds | 3 | 1.67 | **2.33** |
| line_dist_at_conceded_shot_mean_m | 3.24 | 2.79 | **3.02** |
| line_dist_max_m | 5.53 | 5.68 | **5.60** |
| line_dist_mean_m | 3.07 | 3.12 | **3.10** |
| parries | 4.33 | 1.33 | **2.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.03 | 0.05 | **0.04** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 0.67 | 1.33 | **1** |
| rush_per_10min | 0.67 | 1.33 | **1.00** |
| saves | 8 | 3 | **5.50** |
| tips_over | 1 | 0 | **0.50** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.70 | 9.54 | **9.12** |
| attacking.anchor_dist_m.forward | 12.84 | 11.50 | **12.17** |
| attacking.anchor_dist_m.goalkeeper | 1.14 | 1.07 | **1.11** |
| attacking.anchor_dist_m.midfielder | 14.95 | 15.82 | **15.39** |
| attacking.anchor_dist_shape_m.defender | 5.09 | 5.02 | **5.05** |
| attacking.anchor_dist_shape_m.forward | 9.07 | 8.90 | **8.98** |
| attacking.anchor_dist_shape_m.midfielder | 8.95 | 9.46 | **9.21** |
| attacking.bbox_area_m2 | 362.2 | 355.4 | **358.8** |
| attacking.bbox_depth_m | 20.00 | 20.75 | **20.37** |
| attacking.bbox_width_m | 18.06 | 17.07 | **17.56** |
| attacking.length_m | 20.00 | 20.75 | **20.37** |
| attacking.nearest_mate_mean_m | 11.29 | 11.09 | **11.19** |
| attacking.nearest_mate_p10_m | 4.84 | 4.40 | **4.62** |
| attacking.pct_of_open_play | 48.76 | 51.24 | **50** |
| attacking.stretch_m | 9.96 | 9.96 | **9.96** |
| attacking.width_m | 18.06 | 17.07 | **17.56** |
| defending.anchor_dist_m.defender | 7.79 | 8.28 | **8.03** |
| defending.anchor_dist_m.forward | 16.31 | 14.84 | **15.57** |
| defending.anchor_dist_m.goalkeeper | 1.32 | 1.27 | **1.29** |
| defending.anchor_dist_m.midfielder | 14.31 | 14.44 | **14.38** |
| defending.anchor_dist_shape_m.defender | 7.69 | 7.20 | **7.44** |
| defending.anchor_dist_shape_m.forward | 9.15 | 8.85 | **9.00** |
| defending.anchor_dist_shape_m.midfielder | 8.15 | 8.41 | **8.28** |
| defending.bbox_area_m2 | 244.6 | 280.0 | **262.3** |
| defending.bbox_depth_m | 15.35 | 16.33 | **15.84** |
| defending.bbox_width_m | 15.69 | 16.59 | **16.14** |
| defending.length_m | 15.35 | 16.33 | **15.84** |
| defending.line_x_std_m | 4.46 | 4.88 | **4.67** |
| defending.line_x_variance_m2 | 30.05 | 34.01 | **32.03** |
| defending.nearest_mate_mean_m | 9.37 | 10.08 | **9.72** |
| defending.nearest_mate_p10_m | 4.67 | 5.08 | **4.88** |
| defending.pct_of_open_play | 51.24 | 48.76 | **50** |
| defending.pct_outfield_behind_ball | 60.56 | 64.83 | **62.70** |
| defending.stretch_m | 8.06 | 8.50 | **8.28** |
| defending.swarm2_pct | 0.01 | 0.06 | **0.03** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.69 | 16.59 | **16.14** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 36.65 | 33.31 | **34.98** |
| counterpress_pct | 40.84 | 44.02 | **42.43** |
| forward_recovery_speed_mps_0_5s | 6.03 | 5.89 | **5.96** |
| forward_sprint_share_0_5s | 53.11 | 49.99 | **51.55** |
| forward_sprint_share_0_5s_7mps | 40.94 | 38.21 | **39.58** |
| forwards_staying_high_mean | 0.76 | 0.82 | **0.79** |
| in_shape_at_turnover_pct | 37.34 | 52.34 | **44.84** |
| mid_recovery_speed_mps_0_5s | 6.02 | 6.02 | **6.02** |
| mid_sprint_share_0_5s | 52.66 | 51.71 | **52.19** |
| mid_sprint_share_0_5s_7mps | 41.03 | 40.85 | **40.94** |
| outfield_stamina_end_permille | 969 | 985.2 | **977.1** |
| pct_outfield_behind_ball_at_3s | 58.41 | 67.13 | **62.77** |
| pct_outfield_behind_ball_at_6s | 61.41 | 65.35 | **63.38** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 17.55 | 16.09 | **16.82** |
| time_to_shape_s | 1.32 | 0.92 | **1.12** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 33.39 | 28.82 | **31.11** |
| time_to_shape_static_s | 1.19 | 0.84 | **1.02** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.38 | 25.50 | **23.94** |
| cluster_pct | 1.60 | 1.94 | **1.77** |
| depth_m | 19.96 | 20.45 | **20.21** |
| forward_options_mean | 0.23 | 0.18 | **0.20** |
| nearest_option_dist_m | 12.99 | 12.86 | **12.93** |
| open_options_mean | 1.28 | 1.28 | **1.28** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 60.03 | 63.98 | **62.01** |
| passes_completed_tracked | 154 | 177.3 | **165.7** |
| release_pass_completed_pct | 61.63 | 71.18 | **66.41** |
| releases_per_10min | 29.65 | 32.31 | **30.98** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 3.66 | 5.66 | **4.66** |
| ticks_with_le1_option_pct | 55.85 | 55.91 | **55.88** |
| width_m | 18.33 | 16.96 | **17.64** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.38 | 12.27 | **12.33** |
| accel_gt10_pct | 46.56 | 45.65 | **46.10** |
| accel_mean_mps2 | 12.29 | 12.20 | **12.25** |
| class_time_pct.0 | 12.24 | 12.82 | **12.53** |
| class_time_pct.1 | 7.92 | 7.08 | **7.50** |
| class_time_pct.2 | 61.31 | 61.09 | **61.20** |
| class_time_pct.3 | 18.52 | 19.00 | **18.76** |
| dspeed_max_mps_per_tick | 5.89 | 6.57 | **6.23** |
| heading_change_p95_deg_per_tick_gt3mps | 4.57 | 4.55 | **4.56** |
| heading_change_pct.0_10 | 97.99 | 98.00 | **97.99** |
| heading_change_pct.10_45 | 2.00 | 1.99 | **2.00** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 12.92 | 13.36 | **13.14** |
| lateral_accel_mean_mps2 | 8.23 | 8.27 | **8.25** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 100.7 | 107.0 | **103.9** |
| side_flips_by_class.0_share_pct | 41.27 | 44.01 | **42.64** |
| side_flips_by_class.1_per_player_min | 25.30 | 25.37 | **25.34** |
| side_flips_by_class.1_share_pct | 6.70 | 5.77 | **6.24** |
| side_flips_by_class.2_per_player_min | 20.72 | 21.08 | **20.90** |
| side_flips_by_class.2_share_pct | 42.52 | 41.28 | **41.90** |
| side_flips_by_class.3_per_player_min | 15.36 | 14.70 | **15.03** |
| side_flips_by_class.3_share_pct | 9.51 | 8.93 | **9.22** |
| side_flips_cause.desired_per_player_min | 14.08 | 14.94 | **14.51** |
| side_flips_cause.filter_per_player_min | 13.18 | 13.30 | **13.24** |
| side_flips_cause.limiter_per_player_min | 1.03 | 0.99 | **1.01** |
| side_flips_cause.sampler_per_player_min | 1.58 | 1.96 | **1.77** |
| side_flips_per_player_min | 29.87 | 31.20 | **30.54** |
| side_flips_schmitt_per_player_min | 43.17 | 42.29 | **42.73** |
| side_flips_speed_ge3_per_player_min | 38.86 | 40.98 | **39.92** |
| side_flips_speed_lt3_per_player_min | 12.13 | 12.45 | **12.29** |
| speed_oscillation_pct | 5.19 | 5.23 | **5.21** |
| turn_rate_mean_deg_per_s | 109.0 | 107.5 | **108.3** |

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
| correction_vel_corrected_p50_mps | 0.38 | 0.37 | **0.37** |
| correction_vel_corrected_p99_mps | 12.99 | 12.18 | **12.58** |
| correction_vel_corrected_pct | 0.09 | 0.08 | **0.08** |
| correction_vel_max_mps | 14.50 | 12.39 | **13.44** |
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
| cruise_over72_pct | 29.91 | 30.23 | **30.07** |
| dual_chaser_pct_of_loose | 19.74 | 17.35 | **18.54** |
| dual_chaser_ticks_per_min | 361.6 | 317.7 | **339.7** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.22 | 0.14 | **0.18** |
| max_simultaneous_chasers | 3.67 | 3.67 | **3.67** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4 | 6.33 | **5.17** |
| headers_clear | 0 | 1 | **0.50** |
| headers_pass | 1.33 | 2.33 | **1.83** |
| headers_shot | 2.67 | 3 | **2.83** |
| jumps_gk | 9.33 | 6.67 | **8** |
| jumps_outfield | 11 | 12.67 | **11.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.37 | 15.84 | 31-46 |
| width_m | 17.56 | 16.14 | 35-48 |
| stretch_m | 9.96 | 8.28 | 7-16 |
| nearest_mate_mean_m | 11.19 | 9.72 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.62 | 4.88 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 world_class vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `a9cba64241bf291c` | |
| 2 | `49818892d99e2f11` | |
| 3 | `b92e713a473eafdc` | |

Match meta (mean over seeds): goals_total = 2.33, open_play_minutes = 10.01, open_play_pct_of_ticks = 95.72, shots_total = 16, ticks_simulated = 37657

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 0.33 | **0.50** |
| goals | 1.33 | 1 | **1.17** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 87.51 | 86.11 | **86.81** |
| possession_pct | 51.03 | 48.97 | **50** |
| shots | 10.33 | 5.67 | **8** |
| shots_on_target | 5 | 3.33 | **4.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 10.33 | 5.67 | **8** |
| goals_per_shot | 0.15 | 0.18 | **0.16** |
| mean_distance_m | 11.35 | 10.60 | **10.97** |
| outside_box_pct | 53.16 | 42.50 | **47.83** |
| penalties | 0 | 0 | **0** |
| per_10min | 10.32 | 5.66 | **7.99** |
| sot_pct | 48.74 | 55 | **51.87** |
| xg | 2.08 | 1.16 | **1.62** |
| xg_per_10min | 2.08 | 1.16 | **1.62** |
| xg_per_shot | 0.20 | 0.20 | **0.20** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 218.4 | 216.1 | **217.3** |
| clearances_per_10min | 2.33 | 2.33 | **2.33** |
| completion.ground_pct | 92.79 | 89.91 | **91.35** |
| completion.lofted_pct | 43.89 | 42.86 | **43.37** |
| completion.switch_pct | 30.56 | 33.33 | **31.94** |
| completion.through_pct | 80.96 | 83.40 | **82.18** |
| completion_pct | 86.92 | 85.59 | **86.26** |
| forward_share_pct | 50.47 | 51.03 | **50.75** |
| ground_share_pct | 58.89 | 52.68 | **55.79** |
| intercepted_pct | 9.77 | 9.98 | **9.88** |
| lofted_share_pct | 2.33 | 2.66 | **2.50** |
| mean_length_m | 12.05 | 12.85 | **12.45** |
| restart_passes_per_10min | 11.66 | 12.65 | **12.15** |
| switch_share_pct | 1.35 | 2.22 | **1.78** |
| through_share_pct | 38.77 | 44.66 | **41.71** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 19.98 | 17.98 | **18.98** |
| interceptions_per_10min | 21.31 | 21.31 | **21.31** |
| tackle_attempts_per_10min | 31.63 | 34.63 | **33.13** |
| tackle_success_pct | 73.58 | 63.50 | **68.54** |
| tackles_won_per_10min | 23.31 | 21.98 | **22.64** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.34 | 0.34 | **0.34** |
| closing_down_median_s | 0.08 | 0.08 | **0.08** |
| closing_down_unpressed_pct | 49.35 | 49.08 | **49.22** |
| pressure_share_pct | 26.71 | 31.33 | **29.02** |
| receptions_per_10min | 236.8 | 245.1 | **240.9** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 5.56 | 0 | **2.78** |
| goals_within_10s_per_10min | 0.33 | 0 | **0.17** |
| high_turnovers_won_per_10min | 6.66 | 11.65 | **9.16** |
| shot_pct_of_high_turnovers | 11.11 | 19.81 | **15.46** |
| shots_within_10s_per_10min | 0.67 | 2.66 | **1.66** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0 | **0.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 0.33 | **0.50** |
| fouls.challenge_per_10min | 0.67 | 0 | **0.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.33 | **0.17** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 0.33 | **0.50** |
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
| carrier_episodes_per_10min | 21.98 | 13.99 | **17.98** |
| controlled_player_episodes_per_10min | 77.91 | 73.25 | **75.58** |
| episodes_per_10min | 118.2 | 118.2 | **118.2** |
| initiated_per_10min | 54.28 | 63.93 | **59.11** |
| off_ball_episodes_per_10min | 82.25 | 82.25 | **82.25** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 22.22 | 72.22 | **47.22** |
| catches | 1 | 3 | **2** |
| claims_non_save | 0.33 | 1.67 | **1** |
| dive.count | 4.67 | 5.67 | **5.17** |
| dive.down_max_ticks | 36 | 36 | **36** |
| dive.down_mean_ticks | 18.83 | 22.65 | **20.74** |
| dive.duration_max_ticks | 51 | 50.67 | **50.83** |
| dive.duration_mean_ticks | 31.38 | 31.89 | **31.63** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 4.76 | 8.33 | **6.55** |
| dive.live_ball_down.airborne_ticks_per_10min | 55.60 | 50.29 | **52.95** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 65.92 | 57.95 | **61.93** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 5.99 | **3.00** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 8.99 | 18.33 | **13.66** |
| dive.live_ball_down_ticks | 75 | 82.33 | **78.67** |
| dive.live_ball_down_ticks_per_10min | 74.91 | 82.27 | **78.59** |
| dive.per_10min | 4.66 | 5.66 | **5.16** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 63.27 | 66.72 | **65.00** |
| excursion_mean_s | 0.35 | 0.52 | **0.43** |
| excursions_gt1s_per_10min | 0 | 0.33 | **0.17** |
| gathers | 1.33 | 4.67 | **3** |
| goals_conceded | 1 | 1.33 | **1.17** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 1.33 | **1** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.96 | 1.58 | **1.27** |
| hands.hold_mean_s | 1.15 | 1.32 | **1.24** |
| hands.holds | 1.33 | 3.67 | **2.50** |
| line_dist_at_conceded_shot_mean_m | 2.82 | 3.33 | **3.08** |
| line_dist_max_m | 6.04 | 5.78 | **5.91** |
| line_dist_mean_m | 3.10 | 3.11 | **3.10** |
| parries | 2.67 | 1.67 | **2.17** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.13 | 0.13 | **0.13** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 2 | 2 | **2** |
| rush_per_10min | 2.00 | 2.00 | **2.00** |
| saves | 3.67 | 5 | **4.33** |
| tips_over | 0 | 0.33 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.22 | 9.23 | **9.23** |
| attacking.anchor_dist_m.forward | 12.88 | 12.36 | **12.62** |
| attacking.anchor_dist_m.goalkeeper | 1.12 | 1.13 | **1.13** |
| attacking.anchor_dist_m.midfielder | 17.67 | 15.00 | **16.34** |
| attacking.anchor_dist_shape_m.defender | 5.82 | 5.64 | **5.73** |
| attacking.anchor_dist_shape_m.forward | 10.50 | 9.68 | **10.09** |
| attacking.anchor_dist_shape_m.midfielder | 12.95 | 9.69 | **11.32** |
| attacking.bbox_area_m2 | 313.8 | 331.6 | **322.7** |
| attacking.bbox_depth_m | 18.64 | 18.92 | **18.78** |
| attacking.bbox_width_m | 16.18 | 16.96 | **16.57** |
| attacking.length_m | 18.64 | 18.92 | **18.78** |
| attacking.nearest_mate_mean_m | 10.18 | 10.53 | **10.35** |
| attacking.nearest_mate_p10_m | 3.64 | 4.01 | **3.83** |
| attacking.pct_of_open_play | 50.43 | 49.57 | **50** |
| attacking.stretch_m | 9.13 | 9.36 | **9.25** |
| attacking.width_m | 16.18 | 16.96 | **16.57** |
| defending.anchor_dist_m.defender | 7.75 | 8.31 | **8.03** |
| defending.anchor_dist_m.forward | 14.43 | 14.80 | **14.61** |
| defending.anchor_dist_m.goalkeeper | 1.37 | 1.38 | **1.37** |
| defending.anchor_dist_m.midfielder | 16.30 | 14.22 | **15.26** |
| defending.anchor_dist_shape_m.defender | 7.64 | 8.25 | **7.94** |
| defending.anchor_dist_shape_m.forward | 9.81 | 10.05 | **9.93** |
| defending.anchor_dist_shape_m.midfielder | 11.88 | 9.14 | **10.51** |
| defending.bbox_area_m2 | 261.5 | 258.3 | **259.9** |
| defending.bbox_depth_m | 15.86 | 15.10 | **15.48** |
| defending.bbox_width_m | 15.76 | 16.33 | **16.05** |
| defending.length_m | 15.86 | 15.10 | **15.48** |
| defending.line_x_std_m | 4.79 | 4.45 | **4.62** |
| defending.line_x_variance_m2 | 34.15 | 30.32 | **32.23** |
| defending.nearest_mate_mean_m | 9.48 | 9.36 | **9.42** |
| defending.nearest_mate_p10_m | 3.93 | 3.55 | **3.74** |
| defending.pct_of_open_play | 49.57 | 50.43 | **50** |
| defending.pct_outfield_behind_ball | 65.17 | 64.46 | **64.82** |
| defending.stretch_m | 8.20 | 8.14 | **8.17** |
| defending.swarm2_pct | 1.20 | 3.17 | **2.19** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.76 | 16.33 | **16.05** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 39.96 | 39.96 | **39.96** |
| counterpress_pct | 47.49 | 49.21 | **48.35** |
| forward_recovery_speed_mps_0_5s | 6.07 | 5.95 | **6.01** |
| forward_sprint_share_0_5s | 52.16 | 49.00 | **50.58** |
| forward_sprint_share_0_5s_7mps | 41.49 | 38.93 | **40.21** |
| forwards_staying_high_mean | 0.73 | 0.94 | **0.83** |
| in_shape_at_turnover_pct | 41.40 | 43.09 | **42.25** |
| mid_recovery_speed_mps_0_5s | 6.23 | 6.32 | **6.27** |
| mid_sprint_share_0_5s | 55.63 | 57.40 | **56.52** |
| mid_sprint_share_0_5s_7mps | 45.45 | 46.28 | **45.86** |
| outfield_stamina_end_permille | 964.6 | 956.2 | **960.4** |
| pct_outfield_behind_ball_at_3s | 60.84 | 61.32 | **61.08** |
| pct_outfield_behind_ball_at_6s | 68.08 | 57.25 | **62.66** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 11.68 | 10.84 | **11.26** |
| time_to_shape_s | 0.88 | 0.95 | **0.91** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 22.61 | 20.84 | **21.72** |
| time_to_shape_static_s | 0.92 | 0.90 | **0.91** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.75 | 21.22 | **21.99** |
| cluster_pct | 6.84 | 6.45 | **6.64** |
| depth_m | 18.72 | 18.85 | **18.79** |
| forward_options_mean | 0.20 | 0.20 | **0.20** |
| nearest_option_dist_m | 12.18 | 12.39 | **12.28** |
| open_options_mean | 1.22 | 1.37 | **1.29** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 64.32 | 65.63 | **64.98** |
| passes_completed_tracked | 189.3 | 182.3 | **185.8** |
| release_pass_completed_pct | 58.57 | 59.22 | **58.89** |
| releases_per_10min | 38.29 | 42.29 | **40.29** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 4.99 | 6.32 | **5.66** |
| ticks_with_le1_option_pct | 57.22 | 53.83 | **55.52** |
| width_m | 15.71 | 16.77 | **16.24** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.12 | 13.32 | **13.22** |
| accel_gt10_pct | 49.72 | 49.81 | **49.77** |
| accel_mean_mps2 | 13.02 | 13.19 | **13.10** |
| class_time_pct.0 | 12.88 | 12.64 | **12.76** |
| class_time_pct.1 | 8.71 | 9.27 | **8.99** |
| class_time_pct.2 | 60.74 | 60.44 | **60.59** |
| class_time_pct.3 | 17.68 | 17.66 | **17.67** |
| dspeed_max_mps_per_tick | 5.87 | 5.48 | **5.68** |
| heading_change_p95_deg_per_tick_gt3mps | 4.70 | 4.69 | **4.69** |
| heading_change_pct.0_10 | 97.92 | 97.87 | **97.90** |
| heading_change_pct.10_45 | 2.07 | 2.12 | **2.10** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0 | **0.00** |
| heading_sign_flips_per_player_min | 15.77 | 15.83 | **15.80** |
| lateral_accel_mean_mps2 | 8.72 | 8.80 | **8.76** |
| reversals_per_player_min | 0.01 | 0 | **0.00** |
| side_flips_by_class.0_per_player_min | 119.9 | 116.5 | **118.2** |
| side_flips_by_class.0_share_pct | 42.29 | 41.07 | **41.68** |
| side_flips_by_class.1_per_player_min | 34.86 | 34.58 | **34.72** |
| side_flips_by_class.1_share_pct | 8.34 | 8.94 | **8.64** |
| side_flips_by_class.2_per_player_min | 23.55 | 23.87 | **23.71** |
| side_flips_by_class.2_share_pct | 39.18 | 40.17 | **39.68** |
| side_flips_by_class.3_per_player_min | 21.02 | 19.92 | **20.47** |
| side_flips_by_class.3_share_pct | 10.19 | 9.82 | **10.00** |
| side_flips_cause.desired_per_player_min | 16.69 | 16.54 | **16.62** |
| side_flips_cause.filter_per_player_min | 15.99 | 15.53 | **15.76** |
| side_flips_cause.limiter_per_player_min | 1.51 | 1.49 | **1.50** |
| side_flips_cause.sampler_per_player_min | 2.29 | 2.31 | **2.30** |
| side_flips_per_player_min | 36.49 | 35.86 | **36.18** |
| side_flips_schmitt_per_player_min | 48.35 | 46.57 | **47.46** |
| side_flips_speed_ge3_per_player_min | 46.86 | 45.16 | **46.01** |
| side_flips_speed_lt3_per_player_min | 14.67 | 15.65 | **15.16** |
| speed_oscillation_pct | 5.50 | 5.51 | **5.50** |
| turn_rate_mean_deg_per_s | 113.1 | 113.3 | **113.2** |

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
| correction_vel_corrected_p50_mps | 0.31 | 0.33 | **0.32** |
| correction_vel_corrected_p99_mps | 13.28 | 12.55 | **12.92** |
| correction_vel_corrected_pct | 0.10 | 0.11 | **0.11** |
| correction_vel_max_mps | 13.77 | 13.25 | **13.51** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.05 | 0.06 | **0.06** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.07 | 0.07 | **0.07** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.03 | 0.03 | **0.03** |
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
| depth.carrier_episode_mean_ticks | 1 | 1 | **1** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 0.02 | 0.02 | **0.02** |
| depth.mean_cm | 0.05 | 0.05 | **0.05** |
| depth.onset_closing_speed_mean_mps | 3.69 | 3.69 | **3.69** |
| depth.onset_closing_speed_shallow_mean_mps | 3.69 | 3.69 | **3.69** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 33.35 | 33.92 | **33.64** |
| dual_chaser_pct_of_loose | 20.61 | 21.08 | **20.85** |
| dual_chaser_ticks_per_min | 407.6 | 416.6 | **412.1** |
| engagers3_pct_of_carrier_ticks | 0.08 | 0.25 | **0.16** |
| engagers3_ticks_per_min | 0.67 | 2.03 | **1.35** |
| mark_steal_per_defender_min | 0.26 | 0.11 | **0.18** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 2.67 | 4.33 | **3.50** |
| headers_clear | 0.33 | 0.67 | **0.50** |
| headers_pass | 1 | 2.33 | **1.67** |
| headers_shot | 1.33 | 1.33 | **1.33** |
| jumps_gk | 4.33 | 5 | **4.67** |
| jumps_outfield | 5.67 | 6.67 | **6.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 18.78 | 15.48 | 31-46 |
| width_m | 16.57 | 16.05 | 35-48 |
| stretch_m | 9.25 | 8.17 | 7-16 |
| nearest_mate_mean_m | 10.35 | 9.42 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.83 | 3.74 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 legendary vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `0a12b1e90d454cff` | |
| 2 | `6a1deb1229ede56d` | |
| 3 | `bc4dfe8bb54ef872` | |

Match meta (mean over seeds): goals_total = 4.67, open_play_minutes = 10, open_play_pct_of_ticks = 94.07, shots_total = 12.67, ticks_simulated = 38280.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.67 | 4 | **2.83** |
| goals | 2.67 | 2 | **2.33** |
| offsides | 1.33 | 0.67 | **1** |
| passes_completed_pct | 88.86 | 86.22 | **87.54** |
| possession_pct | 51.50 | 48.50 | **50** |
| shots | 7 | 5.67 | **6.33** |
| shots_on_target | 4 | 3.67 | **3.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 7 | 5.67 | **6.33** |
| goals_per_shot | 0.38 | 0.34 | **0.36** |
| mean_distance_m | 9.57 | 9.95 | **9.76** |
| outside_box_pct | 22.62 | 35.56 | **29.09** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 7 | 5.67 | **6.33** |
| sot_pct | 65.08 | 64.44 | **64.76** |
| xg | 1.80 | 1.57 | **1.68** |
| xg_per_10min | 1.80 | 1.57 | **1.68** |
| xg_per_shot | 0.24 | 0.27 | **0.26** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 224.7 | 210 | **217.3** |
| clearances_per_10min | 1 | 2.33 | **1.67** |
| completion.ground_pct | 93.07 | 91.30 | **92.19** |
| completion.lofted_pct | 34.72 | 54.27 | **44.50** |
| completion.switch_pct | 48.89 | 56.94 | **52.92** |
| completion.through_pct | 84.78 | 84.44 | **84.61** |
| completion_pct | 88.42 | 86.96 | **87.69** |
| forward_share_pct | 46.87 | 50.59 | **48.73** |
| ground_share_pct | 58.50 | 54.97 | **56.73** |
| intercepted_pct | 8.77 | 9.34 | **9.05** |
| lofted_share_pct | 2.51 | 4.22 | **3.36** |
| mean_length_m | 12.08 | 12.91 | **12.50** |
| restart_passes_per_10min | 11.67 | 12.33 | **12** |
| switch_share_pct | 1.49 | 1.97 | **1.73** |
| through_share_pct | 38.99 | 40.82 | **39.90** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 17.67 | 14.67 | **16.17** |
| interceptions_per_10min | 19.67 | 19.67 | **19.67** |
| tackle_attempts_per_10min | 43.67 | 52.67 | **48.17** |
| tackle_success_pct | 66.70 | 57.10 | **61.90** |
| tackles_won_per_10min | 28.67 | 30 | **29.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.29 | 0.28 | **0.28** |
| closing_down_median_s | 0.06 | 0.04 | **0.05** |
| closing_down_unpressed_pct | 49.24 | 49.58 | **49.41** |
| pressure_share_pct | 29.92 | 32.39 | **31.15** |
| receptions_per_10min | 237.3 | 252 | **244.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 8.33 | **4.17** |
| goals_within_10s_per_10min | 0 | 0.67 | **0.33** |
| high_turnovers_won_per_10min | 12.67 | 8.67 | **10.67** |
| shot_pct_of_high_turnovers | 10.23 | 22.50 | **16.36** |
| shots_within_10s_per_10min | 1.33 | 2 | **1.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 3 | 0.67 | **1.83** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.67 | 4 | **2.83** |
| fouls.challenge_per_10min | 1.33 | 2.67 | **2** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 1.33 | **0.67** |
| fouls.impeding_per_10min | 0.33 | 0 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.67 | 4 | **2.83** |
| fouls_per_yellow | 2 | 3 | **2.50** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0.33 | **0.17** |
| penalties_conceded | 0.33 | 0 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.33 | 0.33 | **0.33** |
| yellow_cards_per_10min | 0.33 | 0.33 | **0.33** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 30.33 | 22 | **26.17** |
| controlled_player_episodes_per_10min | 102.7 | 105 | **103.8** |
| episodes_per_10min | 151.7 | 151.7 | **151.7** |
| initiated_per_10min | 70 | 81.67 | **75.83** |
| off_ball_episodes_per_10min | 99.33 | 99.33 | **99.33** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 72.22 | 72.22 | **72.22** |
| catches | 1.33 | 1.33 | **1.33** |
| claims_non_save | 0.67 | 1 | **0.83** |
| dive.count | 3 | 3 | **3** |
| dive.down_max_ticks | 35.67 | 43.67 | **39.67** |
| dive.down_mean_ticks | 29.67 | 34 | **31.83** |
| dive.duration_max_ticks | 49.33 | 67 | **58.17** |
| dive.duration_mean_ticks | 37.78 | 52.42 | **45.10** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 25 | 19.44 | **22.22** |
| dive.live_ball_down.airborne_ticks_per_10min | 31.67 | 43 | **37.33** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 32.33 | 43.67 | **38** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 2.67 | 4.33 | **3.50** |
| dive.live_ball_down_ticks | 35 | 48 | **41.50** |
| dive.live_ball_down_ticks_per_10min | 35 | 48 | **41.50** |
| dive.per_10min | 3 | 3 | **3** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 76.67 | 104.3 | **90.49** |
| excursion_mean_s | 0.15 | 0.08 | **0.12** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 2 | 2.33 | **2.17** |
| goals_conceded | 2 | 2.67 | **2.33** |
| goals_conceded_gk_gt3m_off_line | 1 | 1.33 | **1.17** |
| goals_conceded_no_shot_found | 0 | 0.33 | **0.17** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.66 | 2.15 | **1.91** |
| hands.hold_mean_s | 1.46 | 1.94 | **1.70** |
| hands.holds | 1.67 | 2 | **1.83** |
| line_dist_at_conceded_shot_mean_m | 3.30 | 3.69 | **3.49** |
| line_dist_max_m | 5.51 | 5.39 | **5.45** |
| line_dist_mean_m | 3.11 | 3.09 | **3.10** |
| parries | 0.67 | 0.67 | **0.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.02 | 0.01 | **0.02** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 0.67 | 0.33 | **0.50** |
| rush_per_10min | 0.67 | 0.33 | **0.50** |
| saves | 2 | 2 | **2** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.89 | 8.20 | **8.54** |
| attacking.anchor_dist_m.forward | 12.41 | 12.63 | **12.52** |
| attacking.anchor_dist_m.goalkeeper | 1.11 | 1.12 | **1.11** |
| attacking.anchor_dist_m.midfielder | 15.87 | 15.40 | **15.63** |
| attacking.anchor_dist_shape_m.defender | 5.66 | 5.36 | **5.51** |
| attacking.anchor_dist_shape_m.forward | 9.97 | 10.03 | **10.00** |
| attacking.anchor_dist_shape_m.midfielder | 10.92 | 10.95 | **10.94** |
| attacking.bbox_area_m2 | 315.7 | 330.5 | **323.1** |
| attacking.bbox_depth_m | 18.99 | 18.84 | **18.92** |
| attacking.bbox_width_m | 16.06 | 17.09 | **16.58** |
| attacking.length_m | 18.99 | 18.84 | **18.92** |
| attacking.nearest_mate_mean_m | 10.29 | 10.59 | **10.44** |
| attacking.nearest_mate_p10_m | 3.85 | 4.18 | **4.01** |
| attacking.pct_of_open_play | 51.36 | 48.64 | **50** |
| attacking.stretch_m | 9.20 | 9.44 | **9.32** |
| attacking.width_m | 16.06 | 17.09 | **16.58** |
| defending.anchor_dist_m.defender | 7.82 | 7.80 | **7.81** |
| defending.anchor_dist_m.forward | 14.12 | 15.25 | **14.68** |
| defending.anchor_dist_m.goalkeeper | 1.32 | 1.36 | **1.34** |
| defending.anchor_dist_m.midfielder | 13.94 | 13.73 | **13.83** |
| defending.anchor_dist_shape_m.defender | 7.69 | 7.94 | **7.81** |
| defending.anchor_dist_shape_m.forward | 9.89 | 10.03 | **9.96** |
| defending.anchor_dist_shape_m.midfielder | 9.67 | 9.11 | **9.39** |
| defending.bbox_area_m2 | 244.5 | 253.2 | **248.8** |
| defending.bbox_depth_m | 15.47 | 15.22 | **15.34** |
| defending.bbox_width_m | 15.22 | 15.71 | **15.47** |
| defending.length_m | 15.47 | 15.22 | **15.34** |
| defending.line_x_std_m | 4.67 | 4.60 | **4.63** |
| defending.line_x_variance_m2 | 31.79 | 31.41 | **31.60** |
| defending.nearest_mate_mean_m | 9.17 | 9.16 | **9.17** |
| defending.nearest_mate_p10_m | 3.31 | 3.12 | **3.21** |
| defending.pct_of_open_play | 48.64 | 51.36 | **50** |
| defending.pct_outfield_behind_ball | 66.98 | 62.82 | **64.90** |
| defending.stretch_m | 7.99 | 8.05 | **8.02** |
| defending.swarm2_pct | 1.97 | 3.11 | **2.54** |
| defending.swarm3_pct | 0.01 | 0 | **0.00** |
| defending.width_m | 15.22 | 15.71 | **15.47** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 40.67 | 40 | **40.33** |
| counterpress_pct | 52.01 | 46.18 | **49.09** |
| forward_recovery_speed_mps_0_5s | 6.04 | 6.08 | **6.06** |
| forward_sprint_share_0_5s | 51.29 | 52.43 | **51.86** |
| forward_sprint_share_0_5s_7mps | 40.49 | 41.01 | **40.75** |
| forwards_staying_high_mean | 0.79 | 0.81 | **0.80** |
| in_shape_at_turnover_pct | 37.01 | 35.46 | **36.23** |
| mid_recovery_speed_mps_0_5s | 6.02 | 6.06 | **6.04** |
| mid_sprint_share_0_5s | 52.54 | 52.05 | **52.29** |
| mid_sprint_share_0_5s_7mps | 41.88 | 42.14 | **42.01** |
| outfield_stamina_end_permille | 977.8 | 961.1 | **969.5** |
| pct_outfield_behind_ball_at_3s | 66.83 | 62.05 | **64.44** |
| pct_outfield_behind_ball_at_6s | 66.77 | 62.69 | **64.73** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 19.64 | 13.01 | **16.33** |
| time_to_shape_s | 0.91 | 1.13 | **1.02** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 28.39 | 23.81 | **26.10** |
| time_to_shape_static_s | 1.00 | 1.06 | **1.03** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.15 | 20.79 | **21.47** |
| cluster_pct | 4.58 | 3.44 | **4.01** |
| depth_m | 19.28 | 18.73 | **19.00** |
| forward_options_mean | 0.24 | 0.27 | **0.26** |
| nearest_option_dist_m | 12.72 | 12.34 | **12.53** |
| open_options_mean | 1.17 | 1.25 | **1.21** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 63.09 | 65.09 | **64.09** |
| passes_completed_tracked | 196.3 | 181 | **188.7** |
| release_pass_completed_pct | 64.42 | 62.96 | **63.69** |
| releases_per_10min | 45 | 41.33 | **43.17** |
| run_abandon_per_10min | 0.67 | 0 | **0.33** |
| runs_in_behind_per_10min | 5.33 | 6 | **5.67** |
| ticks_with_le1_option_pct | 61.28 | 58.18 | **59.73** |
| width_m | 15.86 | 16.61 | **16.23** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.54 | 13.82 | **13.68** |
| accel_gt10_pct | 51.19 | 51.84 | **51.52** |
| accel_mean_mps2 | 13.40 | 13.68 | **13.54** |
| class_time_pct.0 | 12.99 | 12.81 | **12.90** |
| class_time_pct.1 | 9.49 | 10.06 | **9.78** |
| class_time_pct.2 | 59.59 | 59.42 | **59.51** |
| class_time_pct.3 | 17.92 | 17.71 | **17.82** |
| dspeed_max_mps_per_tick | 6.12 | 6.30 | **6.21** |
| heading_change_p95_deg_per_tick_gt3mps | 4.69 | 4.75 | **4.72** |
| heading_change_pct.0_10 | 97.81 | 97.76 | **97.79** |
| heading_change_pct.10_45 | 2.18 | 2.22 | **2.20** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 16.65 | 16.31 | **16.48** |
| lateral_accel_mean_mps2 | 9.09 | 9.03 | **9.06** |
| reversals_per_player_min | 0.03 | 0.02 | **0.02** |
| side_flips_by_class.0_per_player_min | 120.5 | 117.3 | **118.9** |
| side_flips_by_class.0_share_pct | 40.75 | 39.55 | **40.15** |
| side_flips_by_class.1_per_player_min | 36.66 | 36.70 | **36.68** |
| side_flips_by_class.1_share_pct | 9.03 | 9.73 | **9.38** |
| side_flips_by_class.2_per_player_min | 26.01 | 25.93 | **25.97** |
| side_flips_by_class.2_share_pct | 40.38 | 40.55 | **40.47** |
| side_flips_by_class.3_per_player_min | 21.12 | 21.83 | **21.47** |
| side_flips_by_class.3_share_pct | 9.84 | 10.17 | **10.00** |
| side_flips_cause.desired_per_player_min | 17.34 | 16.60 | **16.97** |
| side_flips_cause.filter_per_player_min | 16.60 | 16.89 | **16.74** |
| side_flips_cause.limiter_per_player_min | 1.73 | 1.79 | **1.76** |
| side_flips_cause.sampler_per_player_min | 2.70 | 2.71 | **2.71** |
| side_flips_per_player_min | 38.37 | 38.00 | **38.19** |
| side_flips_schmitt_per_player_min | 48.95 | 48.29 | **48.62** |
| side_flips_speed_ge3_per_player_min | 49.09 | 47.65 | **48.37** |
| side_flips_speed_lt3_per_player_min | 16.35 | 17.49 | **16.92** |
| speed_oscillation_pct | 5.47 | 5.47 | **5.47** |
| turn_rate_mean_deg_per_s | 117.2 | 117.1 | **117.2** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.15 | 0.15 | **0.15** |
| any.depth_mean_m | 0.12 | 0.12 | **0.12** |
| any.events_per_min | 0.17 | 0.17 | **0.17** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.13 | 0.13 | **0.13** |
| any.ticks_per_min | 0.23 | 0.23 | **0.23** |
| correction_vel_corrected_p50_mps | 0.37 | 0.36 | **0.36** |
| correction_vel_corrected_p99_mps | 13.01 | 12.67 | **12.84** |
| correction_vel_corrected_pct | 0.15 | 0.15 | **0.15** |
| correction_vel_max_mps | 14.60 | 13.62 | **14.11** |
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
| teammate.depth_max_m | 0.08 | 0.15 | **0.11** |
| teammate.depth_mean_m | 0.04 | 0.12 | **0.08** |
| teammate.events_per_min | 0.10 | 0.07 | **0.08** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.03 | 0.10 | **0.07** |
| teammate.ticks_per_min | 0.13 | 0.10 | **0.12** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 2 | 2 | **2** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 15.00 | 15.00 | **15.00** |
| depth.mean_cm | 11.77 | 11.77 | **11.77** |
| depth.onset_closing_speed_mean_mps | 7.76 | 7.76 | **7.76** |
| depth.onset_closing_speed_shallow_mean_mps | 7.76 | 7.76 | **7.76** |
| depth.restart_onset_episodes_per_10min | 1 | 1 | **1** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1 | 1 | **1** |
| depth.ticks_gt5cm_per_10min | 1.33 | 1.33 | **1.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 31.88 | 30.78 | **31.33** |
| dual_chaser_pct_of_loose | 20.35 | 19.99 | **20.17** |
| dual_chaser_ticks_per_min | 411.4 | 404.0 | **407.7** |
| engagers3_pct_of_carrier_ticks | 0.13 | 0.18 | **0.15** |
| engagers3_ticks_per_min | 1.03 | 1.43 | **1.23** |
| mark_steal_per_defender_min | 0.15 | 0.23 | **0.19** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 7.67 | 2.67 | **5.17** |
| headers_clear | 3.33 | 0 | **1.67** |
| headers_pass | 3.33 | 1.67 | **2.50** |
| headers_shot | 1 | 1 | **1** |
| jumps_gk | 2 | 4 | **3** |
| jumps_outfield | 13.67 | 9 | **11.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 18.92 | 15.34 | 31-46 |
| width_m | 16.58 | 15.47 | 35-48 |
| stretch_m | 9.32 | 8.02 | 7-16 |
| nearest_mate_mean_m | 10.44 | 9.17 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.01 | 3.21 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 11v11 amateur vs amateur (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `becfc2ea4faada50` | |
| 2 | `5d0c6d888eb20ef1` | |
| 3 | `9fda5c56a0fb8fec` | |

Match meta (mean over seeds): goals_total = 1.67, open_play_minutes = 10.01, open_play_pct_of_ticks = 96.92, shots_total = 13, ticks_simulated = 37201

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 1 | **0.67** |
| goals | 0.67 | 1 | **0.83** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 82.99 | 87.26 | **85.12** |
| possession_pct | 47.69 | 52.31 | **50** |
| shots | 3.67 | 9.33 | **6.50** |
| shots_on_target | 1.67 | 2 | **1.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 3.67 | 9.33 | **6.50** |
| goals_per_shot | 0.17 | 0.11 | **0.14** |
| mean_distance_m | 17.49 | 13.78 | **15.63** |
| outside_box_pct | 13.89 | 18.33 | **16.11** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 3.67 | 9.32 | **6.49** |
| sot_pct | 36.11 | 20.83 | **28.47** |
| xg | 0.60 | 1.93 | **1.27** |
| xg_per_10min | 0.60 | 1.93 | **1.26** |
| xg_per_shot | 0.13 | 0.21 | **0.17** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 134.5 | 143.8 | **139.1** |
| clearances_per_10min | 3.66 | 1.99 | **2.83** |
| completion.ground_pct | 86.13 | 88.15 | **87.14** |
| completion.lofted_pct | 42.18 | 38.80 | **40.49** |
| completion.switch_pct | 100 | 100 | **100** |
| completion.through_pct | 91.30 | 92.35 | **91.82** |
| completion_pct | 78.43 | 81.79 | **80.11** |
| forward_share_pct | 67.84 | 65.91 | **66.87** |
| ground_share_pct | 60.41 | 65.10 | **62.75** |
| intercepted_pct | 17.15 | 14.45 | **15.80** |
| lofted_share_pct | 19.52 | 14.36 | **16.94** |
| mean_length_m | 15.56 | 14.55 | **15.05** |
| restart_passes_per_10min | 8.65 | 6.99 | **7.82** |
| switch_share_pct | 0.26 | 0.25 | **0.26** |
| through_share_pct | 20.07 | 20.54 | **20.31** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 16.97 | 19.97 | **18.47** |
| interceptions_per_10min | 20.64 | 22.97 | **21.80** |
| tackle_attempts_per_10min | 3.99 | 3.33 | **3.66** |
| tackle_success_pct | 94.44 | 100 | **97.22** |
| tackles_won_per_10min | 3.66 | 3.33 | **3.49** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.40 | 0.43 | **0.42** |
| closing_down_median_s | 0.07 | 0.14 | **0.10** |
| closing_down_unpressed_pct | 45.95 | 51.72 | **48.84** |
| pressure_share_pct | 37.76 | 33.21 | **35.49** |
| receptions_per_10min | 153.4 | 140.5 | **147.0** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 0 | **0** |
| goals_within_10s_per_10min | 0 | 0 | **0** |
| high_turnovers_won_per_10min | 4.33 | 6.99 | **5.66** |
| shot_pct_of_high_turnovers | 15 | 29.56 | **22.28** |
| shots_within_10s_per_10min | 0.67 | 2.00 | **1.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 0 | **0.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.33 | 1 | **0.67** |
| fouls.challenge_per_10min | 0 | 0.33 | **0.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0.66 | **0.50** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 1.00 | **0.67** |
| fouls_per_yellow | 1 | 2 | **1.50** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0.33 | **0.17** |
| penalties_conceded | 0.33 | 0 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.33 | 0.33 | **0.33** |
| yellow_cards_per_10min | 0.33 | 0.33 | **0.33** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 6.66 | 14.31 | **10.48** |
| controlled_player_episodes_per_10min | 86.54 | 86.87 | **86.71** |
| episodes_per_10min | 113.5 | 113.5 | **113.5** |
| initiated_per_10min | 59.91 | 53.59 | **56.75** |
| off_ball_episodes_per_10min | 92.53 | 92.53 | **92.53** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 33.33 | 33.33 | **33.33** |
| catches | 0.67 | 0.33 | **0.50** |
| claims_non_save | 1 | 0.33 | **0.67** |
| dive.count | 2.67 | 1 | **1.83** |
| dive.down_max_ticks | 35.67 | 35.67 | **35.67** |
| dive.down_mean_ticks | 22.67 | 35.67 | **29.17** |
| dive.duration_max_ticks | 64.33 | 46.33 | **55.33** |
| dive.duration_mean_ticks | 41.19 | 46.33 | **43.76** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 0 | 33.33 | **16.67** |
| dive.live_ball_down.airborne_ticks_per_10min | 26.30 | 9 | **17.65** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 30.97 | 9.33 | **20.15** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0.67 | **0.33** |
| dive.live_ball_down.scramble_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down_ticks | 31 | 10 | **20.50** |
| dive.live_ball_down_ticks_per_10min | 30.97 | 10 | **20.48** |
| dive.per_10min | 2.66 | 1.00 | **1.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 67.19 | 88.33 | **77.76** |
| excursion_mean_s | 0.75 | 0.68 | **0.72** |
| excursions_gt1s_per_10min | 1.33 | 0.67 | **1.00** |
| gathers | 1.67 | 0.67 | **1.17** |
| goals_conceded | 1 | 0.67 | **0.83** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 0.33 | **0.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.77 | 0.54 | **1.15** |
| hands.hold_mean_s | 1.49 | 1.62 | **1.55** |
| hands.holds | 1.67 | 0.33 | **1** |
| line_dist_at_conceded_shot_mean_m | 1.93 | 0.81 | **1.37** |
| line_dist_max_m | 7.43 | 7.35 | **7.39** |
| line_dist_mean_m | 4.39 | 4.57 | **4.48** |
| parries | 0.33 | 0.67 | **0.50** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.74 | 0.52 | **0.63** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 6 | 4.67 | **5.33** |
| rush_per_10min | 5.99 | 4.66 | **5.32** |
| saves | 1.67 | 1 | **1.33** |
| tips_over | 0.67 | 0 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 21.04 | 22.66 | **21.85** |
| attacking.anchor_dist_m.forward | 20.52 | 22.24 | **21.38** |
| attacking.anchor_dist_m.goalkeeper | 2.20 | 2.23 | **2.21** |
| attacking.anchor_dist_m.midfielder | 16.73 | 18.06 | **17.39** |
| attacking.anchor_dist_shape_m.defender | 16.83 | 15.39 | **16.11** |
| attacking.anchor_dist_shape_m.forward | 13.81 | 16.46 | **15.13** |
| attacking.anchor_dist_shape_m.midfielder | 9.63 | 10.25 | **9.94** |
| attacking.bbox_area_m2 | 1978.8 | 2028.3 | **2003.6** |
| attacking.bbox_depth_m | 42.70 | 42.28 | **42.49** |
| attacking.bbox_width_m | 45.16 | 46.62 | **45.89** |
| attacking.length_m | 42.70 | 42.28 | **42.49** |
| attacking.nearest_mate_mean_m | 12.50 | 12.38 | **12.44** |
| attacking.nearest_mate_p10_m | 6.19 | 5.82 | **6.00** |
| attacking.pct_of_open_play | 49.16 | 50.84 | **50** |
| attacking.stretch_m | 19.76 | 19.81 | **19.79** |
| attacking.width_m | 45.16 | 46.62 | **45.89** |
| defending.anchor_dist_m.defender | 18.37 | 18.79 | **18.58** |
| defending.anchor_dist_m.forward | 28.18 | 25.84 | **27.01** |
| defending.anchor_dist_m.goalkeeper | 2.52 | 2.50 | **2.51** |
| defending.anchor_dist_m.midfielder | 18.47 | 17.28 | **17.88** |
| defending.anchor_dist_shape_m.defender | 17.66 | 15.91 | **16.78** |
| defending.anchor_dist_shape_m.forward | 17.30 | 17.94 | **17.62** |
| defending.anchor_dist_shape_m.midfielder | 9.02 | 8.76 | **8.89** |
| defending.bbox_area_m2 | 1360.8 | 1395.0 | **1377.9** |
| defending.bbox_depth_m | 35.54 | 35.81 | **35.68** |
| defending.bbox_width_m | 36.56 | 36.95 | **36.76** |
| defending.length_m | 35.54 | 35.81 | **35.68** |
| defending.line_x_std_m | 4.74 | 4.79 | **4.76** |
| defending.line_x_variance_m2 | 47.53 | 47.74 | **47.63** |
| defending.nearest_mate_mean_m | 10.33 | 10.46 | **10.39** |
| defending.nearest_mate_p10_m | 5.54 | 5.65 | **5.59** |
| defending.pct_of_open_play | 50.84 | 49.16 | **50** |
| defending.pct_outfield_behind_ball | 69.49 | 74.56 | **72.02** |
| defending.stretch_m | 16.04 | 16.08 | **16.06** |
| defending.swarm2_pct | 0.22 | 0.13 | **0.17** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 36.56 | 36.95 | **36.76** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 17.30 | 15.64 | **16.47** |
| counterpress_pct | 35.62 | 38.55 | **37.09** |
| forward_recovery_speed_mps_0_5s | 7.10 | 7.35 | **7.23** |
| forward_sprint_share_0_5s | 70.34 | 72.22 | **71.28** |
| forward_sprint_share_0_5s_7mps | 60.27 | 63.55 | **61.91** |
| forwards_staying_high_mean | 1.59 | 1.18 | **1.38** |
| in_shape_at_turnover_pct | 36.22 | 46.33 | **41.27** |
| mid_recovery_speed_mps_0_5s | 6.11 | 6.42 | **6.27** |
| mid_sprint_share_0_5s | 54.75 | 59.14 | **56.95** |
| mid_sprint_share_0_5s_7mps | 43.17 | 48.20 | **45.69** |
| outfield_stamina_end_permille | 940.5 | 926.4 | **933.5** |
| pct_outfield_behind_ball_at_3s | 68.88 | 72.65 | **70.76** |
| pct_outfield_behind_ball_at_6s | 74.88 | 84.52 | **79.70** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 12.28 | 10.89 | **11.58** |
| time_to_shape_s | 1.77 | 1.70 | **1.74** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 27.31 | 19.28 | **23.29** |
| time_to_shape_static_s | 1.63 | 1.70 | **1.67** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.57 | 21.82 | **20.70** |
| cluster_pct | 3.61 | 6.88 | **5.25** |
| depth_m | 42.45 | 41.86 | **42.15** |
| forward_options_mean | 0.61 | 0.47 | **0.54** |
| nearest_option_dist_m | 12.68 | 13.80 | **13.24** |
| open_options_mean | 3.05 | 2.82 | **2.93** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 63.83 | 63.04 | **63.43** |
| passes_completed_tracked | 105 | 116.3 | **110.7** |
| release_pass_completed_pct | 33.33 | 0 | **16.67** |
| releases_per_10min | 2.33 | 1.00 | **1.66** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 1.33 | 1.33 | **1.33** |
| ticks_with_le1_option_pct | 30.34 | 32.97 | **31.66** |
| width_m | 45.22 | 46.90 | **46.06** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.70 | 9.64 | **9.67** |
| accel_gt10_pct | 33.59 | 33.45 | **33.52** |
| accel_mean_mps2 | 9.70 | 9.64 | **9.67** |
| class_time_pct.0 | 5.69 | 5.74 | **5.72** |
| class_time_pct.1 | 3.32 | 3.21 | **3.27** |
| class_time_pct.2 | 69.19 | 68.14 | **68.66** |
| class_time_pct.3 | 21.80 | 22.91 | **22.35** |
| dspeed_max_mps_per_tick | 6.39 | 6.40 | **6.40** |
| heading_change_p95_deg_per_tick_gt3mps | 3.74 | 3.77 | **3.76** |
| heading_change_pct.0_10 | 98.63 | 98.68 | **98.65** |
| heading_change_pct.10_45 | 1.37 | 1.32 | **1.34** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0 | **0** |
| heading_sign_flips_per_player_min | 5.16 | 4.85 | **5.00** |
| lateral_accel_mean_mps2 | 5.77 | 5.85 | **5.81** |
| reversals_per_player_min | 0 | 0 | **0** |
| side_flips_by_class.0_per_player_min | 88.14 | 88.06 | **88.10** |
| side_flips_by_class.0_share_pct | 36.70 | 38.82 | **37.76** |
| side_flips_by_class.1_per_player_min | 22.48 | 21.98 | **22.23** |
| side_flips_by_class.1_share_pct | 5.45 | 5.42 | **5.44** |
| side_flips_by_class.2_per_player_min | 9.34 | 8.42 | **8.88** |
| side_flips_by_class.2_share_pct | 47.12 | 44.10 | **45.61** |
| side_flips_by_class.3_per_player_min | 6.72 | 6.61 | **6.66** |
| side_flips_by_class.3_share_pct | 10.72 | 11.65 | **11.19** |
| side_flips_cause.desired_per_player_min | 5.05 | 4.85 | **4.95** |
| side_flips_cause.filter_per_player_min | 7.33 | 6.80 | **7.06** |
| side_flips_cause.limiter_per_player_min | 0.72 | 0.71 | **0.71** |
| side_flips_cause.sampler_per_player_min | 0.60 | 0.65 | **0.63** |
| side_flips_per_player_min | 13.69 | 13.02 | **13.35** |
| side_flips_schmitt_per_player_min | 32.20 | 31.70 | **31.95** |
| side_flips_speed_ge3_per_player_min | 16.46 | 15.44 | **15.95** |
| side_flips_speed_lt3_per_player_min | 6.93 | 6.92 | **6.92** |
| speed_oscillation_pct | 3.51 | 3.55 | **3.53** |
| turn_rate_mean_deg_per_s | 79.56 | 79.61 | **79.58** |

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
| correction_vel_corrected_p50_mps | 0.32 | 0.32 | **0.32** |
| correction_vel_corrected_p99_mps | 10.16 | 9.02 | **9.59** |
| correction_vel_corrected_pct | 0.04 | 0.04 | **0.04** |
| correction_vel_max_mps | 11.18 | 11.44 | **11.31** |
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
| cruise_over72_pct | 33.17 | 33.92 | **33.54** |
| dual_chaser_pct_of_loose | 16.46 | 15.17 | **15.82** |
| dual_chaser_ticks_per_min | 344.1 | 317.3 | **330.7** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.15 | 0.25 | **0.20** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 12.33 | 17.67 | **15** |
| headers_clear | 0.67 | 0.67 | **0.67** |
| headers_pass | 10.33 | 14.33 | **12.33** |
| headers_shot | 1.33 | 2.67 | **2** |
| jumps_gk | 2.33 | 1.33 | **1.83** |
| jumps_outfield | 31.67 | 32 | **31.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 42.49 | 35.68 | 31-46 |
| width_m | 45.89 | 36.76 | 35-48 |
| stretch_m | 19.79 (outside) | 16.06 (outside) | 7-16 |
| nearest_mate_mean_m | 12.44 | 10.39 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.00 | 5.59 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 semi_pro vs semi_pro (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty semi_pro --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `35d20415c436a3cd` | |
| 2 | `f78f9996c72d3b97` | |
| 3 | `82e0d49ec1c0e366` | |

Match meta (mean over seeds): goals_total = 2, open_play_minutes = 10, open_play_pct_of_ticks = 97.14, shots_total = 10.33, ticks_simulated = 37064

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 1.33 | **1** |
| goals | 1 | 1 | **1** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 81.04 | 81.23 | **81.13** |
| possession_pct | 49.20 | 50.80 | **50** |
| shots | 5 | 5.33 | **5.17** |
| shots_on_target | 2 | 1.67 | **1.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5 | 5.33 | **5.17** |
| goals_per_shot | 0.16 | 0.16 | **0.16** |
| mean_distance_m | 18.58 | 12.41 | **15.50** |
| outside_box_pct | 9.52 | 10.32 | **9.92** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 5 | 5.33 | **5.17** |
| sot_pct | 32.54 | 30.95 | **31.75** |
| xg | 0.65 | 1.09 | **0.87** |
| xg_per_10min | 0.65 | 1.09 | **0.87** |
| xg_per_shot | 0.11 | 0.21 | **0.16** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 154.7 | 140.7 | **147.7** |
| clearances_per_10min | 6.33 | 3.67 | **5** |
| completion.ground_pct | 94.74 | 90.47 | **92.61** |
| completion.lofted_pct | 48.59 | 30.64 | **39.61** |
| completion.switch_pct | NaN | 0 | **0** |
| completion.through_pct | 87.16 | 87.45 | **87.30** |
| completion_pct | 79.73 | 76.60 | **78.17** |
| forward_share_pct | 64.21 | 68.99 | **66.60** |
| ground_share_pct | 37.71 | 39.93 | **38.82** |
| intercepted_pct | 18.38 | 19.97 | **19.17** |
| lofted_share_pct | 27.36 | 21.33 | **24.34** |
| mean_length_m | 16.51 | 16.06 | **16.28** |
| restart_passes_per_10min | 6 | 4.67 | **5.33** |
| switch_share_pct | 0 | 0.50 | **0.25** |
| through_share_pct | 34.93 | 38.74 | **36.84** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 21.33 | 26 | **23.67** |
| interceptions_per_10min | 28 | 28.33 | **28.17** |
| tackle_attempts_per_10min | 16.67 | 17 | **16.83** |
| tackle_success_pct | 50.21 | 53.06 | **51.64** |
| tackles_won_per_10min | 8.67 | 9 | **8.83** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.41 | 0.25 | **0.33** |
| closing_down_median_s | 0.07 | 0.02 | **0.05** |
| closing_down_unpressed_pct | 51.81 | 51.85 | **51.83** |
| pressure_share_pct | 24.76 | 32.65 | **28.70** |
| receptions_per_10min | 152.7 | 168.3 | **160.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 13.89 | **6.94** |
| goals_within_10s_per_10min | 0 | 1 | **0.50** |
| high_turnovers_won_per_10min | 9.33 | 6.67 | **8** |
| shot_pct_of_high_turnovers | 18.78 | 23.61 | **21.20** |
| shots_within_10s_per_10min | 1.67 | 1.67 | **1.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.33 | **0.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 1.33 | **1** |
| fouls.challenge_per_10min | 0.33 | 1.33 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 1.33 | **1** |
| fouls_per_yellow | 1 | NaN | **1** |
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
| carrier_episodes_per_10min | 11.33 | 10 | **10.67** |
| controlled_player_episodes_per_10min | 94.67 | 92 | **93.33** |
| episodes_per_10min | 123.7 | 123.7 | **123.7** |
| initiated_per_10min | 56 | 67.67 | **61.83** |
| off_ball_episodes_per_10min | 102.3 | 102.3 | **102.3** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 61.11 | 100 | **80.56** |
| catches | 1 | 0.67 | **0.83** |
| claims_non_save | 0.33 | 1 | **0.67** |
| dive.count | 1.33 | 2 | **1.67** |
| dive.down_max_ticks | 17.33 | 26 | **21.67** |
| dive.down_mean_ticks | 22.75 | 35.70 | **29.23** |
| dive.duration_max_ticks | 31 | 36.67 | **33.83** |
| dive.duration_mean_ticks | 37 | 47.70 | **42.35** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 0 | 6.67 | **3.33** |
| dive.live_ball_down.airborne_ticks_per_10min | 13 | 24 | **18.50** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 13.33 | 24 | **18.67** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 0.33 | 0 | **0.17** |
| dive.live_ball_down_ticks | 13.67 | 24 | **18.83** |
| dive.live_ball_down_ticks_per_10min | 13.67 | 24 | **18.83** |
| dive.per_10min | 1.33 | 2 | **1.67** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 73.50 | 85 | **79.25** |
| excursion_mean_s | 0.93 | 0.67 | **0.80** |
| excursions_gt1s_per_10min | 1.33 | 0.33 | **0.83** |
| gathers | 1.33 | 1.67 | **1.50** |
| goals_conceded | 1 | 1 | **1** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 0.67 | **0.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.26 | 0.61 | **0.93** |
| hands.hold_mean_s | 1.26 | 1.71 | **1.48** |
| hands.holds | 1 | 1 | **1** |
| line_dist_at_conceded_shot_mean_m | 2.32 | 1.43 | **1.88** |
| line_dist_max_m | 7.81 | 7.29 | **7.55** |
| line_dist_mean_m | 4.51 | 4.53 | **4.52** |
| parries | 1 | 0 | **0.50** |
| parry_central_rest_pct | 25 | NaN | **25** |
| pct_outside_6yd | 0.55 | 0.46 | **0.50** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 3.33 | 4 | **3.67** |
| rush_per_10min | 3.33 | 4 | **3.67** |
| saves | 2 | 0.67 | **1.33** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 20.40 | 20.13 | **20.27** |
| attacking.anchor_dist_m.forward | 24.58 | 21.57 | **23.08** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.24 | **2.24** |
| attacking.anchor_dist_m.midfielder | 16.66 | 17.75 | **17.21** |
| attacking.anchor_dist_shape_m.defender | 16.00 | 15.36 | **15.68** |
| attacking.anchor_dist_shape_m.forward | 18.98 | 15.66 | **17.32** |
| attacking.anchor_dist_shape_m.midfielder | 10.27 | 11.10 | **10.68** |
| attacking.bbox_area_m2 | 1873.6 | 1870.0 | **1871.8** |
| attacking.bbox_depth_m | 40.95 | 40.07 | **40.51** |
| attacking.bbox_width_m | 44.63 | 45.02 | **44.82** |
| attacking.length_m | 40.95 | 40.07 | **40.51** |
| attacking.nearest_mate_mean_m | 12.18 | 12.08 | **12.13** |
| attacking.nearest_mate_p10_m | 6.15 | 5.82 | **5.99** |
| attacking.pct_of_open_play | 52.18 | 47.82 | **50** |
| attacking.stretch_m | 19.21 | 19.12 | **19.17** |
| attacking.width_m | 44.63 | 45.02 | **44.82** |
| defending.anchor_dist_m.defender | 18.12 | 18.53 | **18.33** |
| defending.anchor_dist_m.forward | 27.93 | 26.04 | **26.99** |
| defending.anchor_dist_m.goalkeeper | 2.47 | 2.50 | **2.48** |
| defending.anchor_dist_m.midfielder | 17.24 | 18.05 | **17.65** |
| defending.anchor_dist_shape_m.defender | 16.40 | 16.44 | **16.42** |
| defending.anchor_dist_shape_m.forward | 20.01 | 17.95 | **18.98** |
| defending.anchor_dist_shape_m.midfielder | 9.64 | 10.62 | **10.13** |
| defending.bbox_area_m2 | 1427.1 | 1348.1 | **1387.6** |
| defending.bbox_depth_m | 36.82 | 34.44 | **35.63** |
| defending.bbox_width_m | 37.21 | 37.13 | **37.17** |
| defending.length_m | 36.82 | 34.44 | **35.63** |
| defending.line_x_std_m | 5.22 | 4.54 | **4.88** |
| defending.line_x_variance_m2 | 51.33 | 41.33 | **46.33** |
| defending.nearest_mate_mean_m | 10.79 | 10.24 | **10.51** |
| defending.nearest_mate_p10_m | 6.11 | 5.67 | **5.89** |
| defending.pct_of_open_play | 47.82 | 52.18 | **50** |
| defending.pct_outfield_behind_ball | 70.94 | 72.61 | **71.78** |
| defending.stretch_m | 16.61 | 15.90 | **16.25** |
| defending.swarm2_pct | 0.11 | 0.39 | **0.25** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.21 | 37.13 | **37.17** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 21.67 | 22.67 | **22.17** |
| counterpress_pct | 50.45 | 52.42 | **51.44** |
| forward_recovery_speed_mps_0_5s | 6.91 | 6.71 | **6.81** |
| forward_sprint_share_0_5s | 65.71 | 62.77 | **64.24** |
| forward_sprint_share_0_5s_7mps | 57.09 | 52.88 | **54.99** |
| forwards_staying_high_mean | 1.52 | 1.42 | **1.47** |
| in_shape_at_turnover_pct | 55.67 | 57.82 | **56.75** |
| mid_recovery_speed_mps_0_5s | 6.08 | 6.03 | **6.05** |
| mid_sprint_share_0_5s | 53.93 | 51.83 | **52.88** |
| mid_sprint_share_0_5s_7mps | 42.79 | 41.30 | **42.05** |
| outfield_stamina_end_permille | 913.8 | 905.1 | **909.5** |
| pct_outfield_behind_ball_at_3s | 74.14 | 72.91 | **73.53** |
| pct_outfield_behind_ball_at_6s | 76.94 | 75.63 | **76.29** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 7.80 | 13.21 | **10.51** |
| time_to_shape_s | 1.00 | 1.09 | **1.05** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 21.53 | 20.98 | **21.25** |
| time_to_shape_static_s | 0.62 | 1.11 | **0.86** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 17.75 | 18.34 | **18.04** |
| cluster_pct | 4.46 | 4.06 | **4.26** |
| depth_m | 40.52 | 39.05 | **39.79** |
| forward_options_mean | 0.68 | 0.56 | **0.62** |
| nearest_option_dist_m | 12.73 | 13.16 | **12.95** |
| open_options_mean | 3.16 | 3.44 | **3.30** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 62.60 | 65.56 | **64.08** |
| passes_completed_tracked | 123.3 | 108 | **115.7** |
| release_pass_completed_pct | 48.89 | 16.67 | **32.78** |
| releases_per_10min | 5.67 | 2.67 | **4.17** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.33 | 0.33 | **0.33** |
| ticks_with_le1_option_pct | 29.19 | 22.97 | **26.08** |
| width_m | 44.36 | 45.51 | **44.94** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.87 | 9.81 | **9.84** |
| accel_gt10_pct | 34.43 | 34.06 | **34.25** |
| accel_mean_mps2 | 9.85 | 9.79 | **9.82** |
| class_time_pct.0 | 6.04 | 6.06 | **6.05** |
| class_time_pct.1 | 2.92 | 3.04 | **2.98** |
| class_time_pct.2 | 68.76 | 70.93 | **69.84** |
| class_time_pct.3 | 22.28 | 19.98 | **21.13** |
| dspeed_max_mps_per_tick | 6.58 | 6.43 | **6.51** |
| heading_change_p95_deg_per_tick_gt3mps | 3.81 | 3.75 | **3.78** |
| heading_change_pct.0_10 | 98.66 | 98.71 | **98.69** |
| heading_change_pct.10_45 | 1.33 | 1.28 | **1.31** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 5.66 | 5.53 | **5.60** |
| lateral_accel_mean_mps2 | 5.95 | 5.88 | **5.92** |
| reversals_per_player_min | 0.00 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 95.50 | 90.62 | **93.06** |
| side_flips_by_class.0_share_pct | 40.08 | 38.75 | **39.41** |
| side_flips_by_class.1_per_player_min | 23.47 | 26.74 | **25.10** |
| side_flips_by_class.1_share_pct | 4.77 | 5.75 | **5.26** |
| side_flips_by_class.2_per_player_min | 9.32 | 8.87 | **9.10** |
| side_flips_by_class.2_share_pct | 44.72 | 44.46 | **44.59** |
| side_flips_by_class.3_per_player_min | 6.73 | 7.80 | **7.27** |
| side_flips_by_class.3_share_pct | 10.44 | 11.05 | **10.74** |
| side_flips_cause.desired_per_player_min | 5.88 | 5.36 | **5.62** |
| side_flips_cause.filter_per_player_min | 7.16 | 7.45 | **7.31** |
| side_flips_cause.limiter_per_player_min | 0.72 | 0.70 | **0.71** |
| side_flips_cause.sampler_per_player_min | 0.60 | 0.64 | **0.62** |
| side_flips_per_player_min | 14.37 | 14.15 | **14.26** |
| side_flips_schmitt_per_player_min | 32.55 | 33.18 | **32.86** |
| side_flips_speed_ge3_per_player_min | 16.75 | 15.99 | **16.37** |
| side_flips_speed_lt3_per_player_min | 7.89 | 8.83 | **8.36** |
| speed_oscillation_pct | 3.44 | 3.59 | **3.52** |
| turn_rate_mean_deg_per_s | 80.17 | 78.95 | **79.56** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.03 | 0.03 | **0.03** |
| any.events_per_min | 0.10 | 0.10 | **0.10** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.17 | 0.17 | **0.17** |
| any.ticks_per_min | 0.17 | 0.17 | **0.17** |
| correction_vel_corrected_p50_mps | 0.31 | 0.31 | **0.31** |
| correction_vel_corrected_p99_mps | 12.09 | 12.16 | **12.13** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 12.71 | 12.98 | **12.85** |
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
| teammate.depth_mean_m | 0 | 0.03 | **0.02** |
| teammate.events_per_min | 0 | 0.10 | **0.05** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.17 | **0.08** |
| teammate.ticks_per_min | 0 | 0.17 | **0.08** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.33 | 7.33 | **7.33** |
| depth.mean_cm | 10.33 | 10.33 | **10.33** |
| depth.restart_onset_episodes_per_10min | 1 | 1 | **1** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1 | 1 | **1** |
| depth.ticks_gt5cm_per_10min | 1 | 1 | **1** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 36.04 | 35.95 | **36.00** |
| dual_chaser_pct_of_loose | 14.31 | 15.88 | **15.10** |
| dual_chaser_ticks_per_min | 326.6 | 362.3 | **344.4** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.05 | 0.07 | **0.06** |
| max_simultaneous_chasers | 4.33 | 4.33 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 22.67 | 20.33 | **21.50** |
| headers_clear | 1 | 1.67 | **1.33** |
| headers_pass | 19 | 17 | **18** |
| headers_shot | 2.67 | 1.67 | **2.17** |
| jumps_gk | 1.67 | 2 | **1.83** |
| jumps_outfield | 45.33 | 46 | **45.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.51 | 35.63 | 31-46 |
| width_m | 44.82 | 37.17 | 35-48 |
| stretch_m | 19.17 (outside) | 16.25 (outside) | 7-16 |
| nearest_mate_mean_m | 12.13 | 10.51 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.99 | 5.89 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `0d821a7281849b2a` | |
| 2 | `a65fcc6cdfa8ce55` | |
| 3 | `6d4d15114ce3393c` | |

Match meta (mean over seeds): goals_total = 3.67, open_play_minutes = 10, open_play_pct_of_ticks = 95.66, shots_total = 13.67, ticks_simulated = 37633.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.67 | 0.33 | **1** |
| goals | 2 | 1.67 | **1.83** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 78.85 | 83.12 | **80.98** |
| possession_pct | 51.62 | 48.38 | **50** |
| shots | 6.67 | 7 | **6.83** |
| shots_on_target | 4.33 | 2.67 | **3.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 6.67 | 7 | **6.83** |
| goals_per_shot | 0.29 | 0.24 | **0.26** |
| mean_distance_m | 11.61 | 9.63 | **10.62** |
| outside_box_pct | 0 | 0 | **0** |
| penalties | 0.33 | 0.33 | **0.33** |
| per_10min | 6.67 | 7 | **6.83** |
| sot_pct | 64.44 | 40.74 | **52.59** |
| xg | 1.68 | 1.98 | **1.83** |
| xg_per_10min | 1.68 | 1.98 | **1.83** |
| xg_per_shot | 0.26 | 0.30 | **0.28** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 151.7 | 154 | **152.8** |
| clearances_per_10min | 5 | 7.67 | **6.33** |
| completion.ground_pct | 90.71 | 94.53 | **92.62** |
| completion.lofted_pct | 36.66 | 35.80 | **36.23** |
| completion.switch_pct | 66.67 | 0 | **33.33** |
| completion.through_pct | 85.99 | 89.45 | **87.72** |
| completion_pct | 75.30 | 78.75 | **77.02** |
| forward_share_pct | 61.32 | 61.16 | **61.24** |
| ground_share_pct | 36.59 | 36.94 | **36.77** |
| intercepted_pct | 22.54 | 19.07 | **20.80** |
| lofted_share_pct | 25.43 | 23.67 | **24.55** |
| mean_length_m | 15.90 | 16.23 | **16.07** |
| restart_passes_per_10min | 7 | 6 | **6.50** |
| switch_share_pct | 0.66 | 0.46 | **0.56** |
| through_share_pct | 37.98 | 39.39 | **38.69** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 21.67 | 27.67 | **24.67** |
| interceptions_per_10min | 29.33 | 34.33 | **31.83** |
| tackle_attempts_per_10min | 21 | 19.67 | **20.33** |
| tackle_success_pct | 70.08 | 66.54 | **68.31** |
| tackles_won_per_10min | 15 | 12.33 | **13.67** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.36 | 0.36 | **0.36** |
| closing_down_median_s | 0.05 | 0.05 | **0.05** |
| closing_down_unpressed_pct | 49.60 | 47.88 | **48.74** |
| pressure_share_pct | 29.79 | 34.37 | **32.08** |
| receptions_per_10min | 179.3 | 170.3 | **174.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 6.98 | 8.12 | **7.55** |
| goals_within_10s_per_10min | 1 | 0.67 | **0.83** |
| high_turnovers_won_per_10min | 12.33 | 11.67 | **12** |
| shot_pct_of_high_turnovers | 26.59 | 27.14 | **26.86** |
| shots_within_10s_per_10min | 3.33 | 3 | **3.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0.67 | **0.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.67 | 0.33 | **1** |
| fouls.challenge_per_10min | 1.67 | 0 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0.33 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.67 | 0.33 | **1** |
| fouls_per_yellow | 1.50 | NaN | **1.50** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.33 | 0.33 | **0.33** |
| penalties_conceded | 0.33 | 0.33 | **0.33** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.67 | 0 | **0.33** |
| yellow_cards_per_10min | 0.67 | 0 | **0.33** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 13.33 | 14.33 | **13.83** |
| controlled_player_episodes_per_10min | 85.67 | 91 | **88.33** |
| episodes_per_10min | 118.3 | 118.3 | **118.3** |
| initiated_per_10min | 59.67 | 58.67 | **59.17** |
| off_ball_episodes_per_10min | 90.67 | 90.67 | **90.67** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 50 | 33.33 | **41.67** |
| catches | 1 | 1 | **1** |
| claims_non_save | 0.33 | 0.67 | **0.50** |
| dive.count | 3.67 | 3 | **3.33** |
| dive.down_max_ticks | 42.33 | 44.67 | **43.50** |
| dive.down_mean_ticks | 34 | 27.86 | **30.93** |
| dive.duration_max_ticks | 59.67 | 68.33 | **64** |
| dive.duration_mean_ticks | 48.07 | 38.22 | **43.14** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0.67 | **0.50** |
| dive.in_goal_scored_pct | 20 | 11.11 | **15.56** |
| dive.live_ball_down.airborne_ticks_per_10min | 27.67 | 41 | **34.33** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 29 | 42 | **35.50** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 16.33 | 3 | **9.67** |
| dive.live_ball_down_ticks | 45.33 | 45 | **45.17** |
| dive.live_ball_down_ticks_per_10min | 45.33 | 45 | **45.17** |
| dive.per_10min | 3.67 | 3 | **3.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 93.60 | 79.11 | **86.36** |
| excursion_mean_s | 1.09 | 1.06 | **1.08** |
| excursions_gt1s_per_10min | 2.33 | 2.33 | **2.33** |
| gathers | 1.33 | 1.67 | **1.50** |
| goals_conceded | 1.67 | 2 | **1.83** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 0.33 | **0.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.51 | 0.94 | **1.22** |
| hands.hold_mean_s | 1.37 | 1.58 | **1.47** |
| hands.holds | 1.33 | 1.67 | **1.50** |
| line_dist_at_conceded_shot_mean_m | 3.44 | 2.03 | **2.73** |
| line_dist_max_m | 10.07 | 7.72 | **8.89** |
| line_dist_mean_m | 4.60 | 4.53 | **4.56** |
| parries | 1.33 | 1.67 | **1.50** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.92 | 1.00 | **0.96** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 4.33 | 4.67 | **4.50** |
| rush_per_10min | 4.33 | 4.67 | **4.50** |
| saves | 2.33 | 2.67 | **2.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.24 | 18.92 | **18.58** |
| attacking.anchor_dist_m.forward | 19.33 | 19.43 | **19.38** |
| attacking.anchor_dist_m.goalkeeper | 2.23 | 2.22 | **2.22** |
| attacking.anchor_dist_m.midfielder | 15.99 | 16.04 | **16.01** |
| attacking.anchor_dist_shape_m.defender | 13.62 | 14.82 | **14.22** |
| attacking.anchor_dist_shape_m.forward | 14.06 | 13.56 | **13.81** |
| attacking.anchor_dist_shape_m.midfielder | 9.57 | 9.03 | **9.30** |
| attacking.bbox_area_m2 | 1867.9 | 1909.4 | **1888.6** |
| attacking.bbox_depth_m | 41.21 | 41.00 | **41.11** |
| attacking.bbox_width_m | 44.29 | 45.02 | **44.66** |
| attacking.length_m | 41.21 | 41.00 | **41.11** |
| attacking.nearest_mate_mean_m | 12.15 | 12.31 | **12.23** |
| attacking.nearest_mate_p10_m | 6.52 | 6.07 | **6.29** |
| attacking.pct_of_open_play | 49.53 | 50.47 | **50** |
| attacking.stretch_m | 19.11 | 19.12 | **19.11** |
| attacking.width_m | 44.29 | 45.02 | **44.66** |
| defending.anchor_dist_m.defender | 16.05 | 17.24 | **16.65** |
| defending.anchor_dist_m.forward | 23.44 | 23.59 | **23.51** |
| defending.anchor_dist_m.goalkeeper | 2.41 | 2.47 | **2.44** |
| defending.anchor_dist_m.midfielder | 16.41 | 16.30 | **16.35** |
| defending.anchor_dist_shape_m.defender | 14.41 | 15.63 | **15.02** |
| defending.anchor_dist_shape_m.forward | 15.81 | 15.52 | **15.66** |
| defending.anchor_dist_shape_m.midfielder | 9.46 | 8.73 | **9.09** |
| defending.bbox_area_m2 | 1414.2 | 1387.5 | **1400.8** |
| defending.bbox_depth_m | 36.84 | 35.20 | **36.02** |
| defending.bbox_width_m | 36.98 | 37.57 | **37.27** |
| defending.length_m | 36.84 | 35.20 | **36.02** |
| defending.line_x_std_m | 4.72 | 4.71 | **4.71** |
| defending.line_x_variance_m2 | 42.79 | 40.32 | **41.56** |
| defending.nearest_mate_mean_m | 10.68 | 10.47 | **10.57** |
| defending.nearest_mate_p10_m | 6.07 | 5.64 | **5.86** |
| defending.pct_of_open_play | 50.47 | 49.53 | **50** |
| defending.pct_outfield_behind_ball | 73.88 | 68.77 | **71.32** |
| defending.stretch_m | 16.44 | 16.11 | **16.27** |
| defending.swarm2_pct | 0.13 | 0.21 | **0.17** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 36.98 | 37.57 | **37.27** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 31 | 30 | **30.50** |
| counterpress_pct | 52.09 | 63.51 | **57.80** |
| forward_recovery_speed_mps_0_5s | 6.76 | 6.77 | **6.76** |
| forward_sprint_share_0_5s | 63.78 | 63.49 | **63.64** |
| forward_sprint_share_0_5s_7mps | 54.85 | 54.55 | **54.70** |
| forwards_staying_high_mean | 1.53 | 1.81 | **1.67** |
| in_shape_at_turnover_pct | 69.18 | 63.71 | **66.45** |
| mid_recovery_speed_mps_0_5s | 6.14 | 5.98 | **6.06** |
| mid_sprint_share_0_5s | 55.46 | 51.15 | **53.31** |
| mid_sprint_share_0_5s_7mps | 44.45 | 40.11 | **42.28** |
| outfield_stamina_end_permille | 898.0 | 892.3 | **895.2** |
| pct_outfield_behind_ball_at_3s | 75.92 | 72.52 | **74.22** |
| pct_outfield_behind_ball_at_6s | 72.95 | 68.78 | **70.87** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 8.25 | 14.18 | **11.21** |
| time_to_shape_s | 0.67 | 0.89 | **0.78** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 14.12 | 23.16 | **18.64** |
| time_to_shape_static_s | 0.39 | 0.43 | **0.41** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.91 | 18.54 | **19.22** |
| cluster_pct | 3.00 | 4.68 | **3.84** |
| depth_m | 40.33 | 39.59 | **39.96** |
| forward_options_mean | 0.38 | 0.61 | **0.50** |
| nearest_option_dist_m | 13.35 | 13.03 | **13.19** |
| open_options_mean | 2.95 | 3.34 | **3.15** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 64.04 | 67.06 | **65.55** |
| passes_completed_tracked | 115 | 124.3 | **119.7** |
| release_pass_completed_pct | 22.22 | 19.44 | **20.83** |
| releases_per_10min | 5.67 | 4.67 | **5.17** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0 | 0.67 | **0.33** |
| ticks_with_le1_option_pct | 32.05 | 26.69 | **29.37** |
| width_m | 44.10 | 44.77 | **44.44** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.05 | 10.02 | **10.03** |
| accel_gt10_pct | 35.22 | 35.18 | **35.20** |
| accel_mean_mps2 | 10.02 | 9.98 | **10.00** |
| class_time_pct.0 | 6.17 | 6.18 | **6.17** |
| class_time_pct.1 | 2.96 | 2.93 | **2.95** |
| class_time_pct.2 | 70.85 | 72.02 | **71.43** |
| class_time_pct.3 | 20.02 | 18.88 | **19.45** |
| dspeed_max_mps_per_tick | 6.55 | 6.55 | **6.55** |
| heading_change_p95_deg_per_tick_gt3mps | 3.83 | 3.77 | **3.80** |
| heading_change_pct.0_10 | 98.60 | 98.69 | **98.65** |
| heading_change_pct.10_45 | 1.40 | 1.30 | **1.35** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 5.89 | 6.11 | **6.00** |
| lateral_accel_mean_mps2 | 6.09 | 5.99 | **6.04** |
| reversals_per_player_min | 0 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 94.85 | 94.77 | **94.81** |
| side_flips_by_class.0_share_pct | 39.00 | 38.61 | **38.81** |
| side_flips_by_class.1_per_player_min | 26.23 | 27.44 | **26.83** |
| side_flips_by_class.1_share_pct | 5.22 | 5.24 | **5.23** |
| side_flips_by_class.2_per_player_min | 9.61 | 9.70 | **9.65** |
| side_flips_by_class.2_share_pct | 45.38 | 46.04 | **45.71** |
| side_flips_by_class.3_per_player_min | 7.77 | 8.18 | **7.97** |
| side_flips_by_class.3_share_pct | 10.40 | 10.10 | **10.25** |
| side_flips_cause.desired_per_player_min | 6.04 | 6.16 | **6.10** |
| side_flips_cause.filter_per_player_min | 7.61 | 7.69 | **7.65** |
| side_flips_cause.limiter_per_player_min | 0.65 | 0.69 | **0.67** |
| side_flips_cause.sampler_per_player_min | 0.69 | 0.64 | **0.67** |
| side_flips_per_player_min | 15.00 | 15.18 | **15.09** |
| side_flips_schmitt_per_player_min | 34.65 | 33.41 | **34.03** |
| side_flips_speed_ge3_per_player_min | 17.00 | 16.83 | **16.91** |
| side_flips_speed_lt3_per_player_min | 8.93 | 9.88 | **9.40** |
| speed_oscillation_pct | 3.46 | 3.60 | **3.53** |
| turn_rate_mean_deg_per_s | 81.64 | 78.80 | **80.22** |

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
| correction_vel_corrected_p50_mps | 0.33 | 0.34 | **0.34** |
| correction_vel_corrected_p99_mps | 13.00 | 12.78 | **12.89** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 13.55 | 14.18 | **13.87** |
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
| cruise_over72_pct | 37.29 | 39.38 | **38.34** |
| dual_chaser_pct_of_loose | 15.42 | 16.40 | **15.91** |
| dual_chaser_ticks_per_min | 338.1 | 359.0 | **348.5** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.21 | 0.24 | **0.23** |
| max_simultaneous_chasers | 4 | 4.67 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 23.67 | 25.33 | **24.50** |
| headers_clear | 0.67 | 1 | **0.83** |
| headers_pass | 21 | 23.67 | **22.33** |
| headers_shot | 2 | 0.67 | **1.33** |
| jumps_gk | 3.33 | 2.33 | **2.83** |
| jumps_outfield | 52.33 | 49.67 | **51** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.11 | 36.02 | 31-46 |
| width_m | 44.66 | 37.27 | 35-48 |
| stretch_m | 19.11 (outside) | 16.27 (outside) | 7-16 |
| nearest_mate_mean_m | 12.23 | 10.57 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.29 | 5.86 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 world_class vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `bf162f197cdb82c5` | |
| 2 | `ef189bdafe303604` | |
| 3 | `bf5cf119af6e6390` | |

Match meta (mean over seeds): goals_total = 1.67, open_play_minutes = 10, open_play_pct_of_ticks = 96.90, shots_total = 8, ticks_simulated = 37151.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 3 | **2.17** |
| goals | 1.67 | 0 | **0.83** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 80.96 | 80.39 | **80.68** |
| possession_pct | 48.38 | 51.62 | **50** |
| shots | 3.33 | 4.67 | **4** |
| shots_on_target | 2.67 | 1.33 | **2** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 3.33 | 4.67 | **4** |
| goals_per_shot | 0.63 | 0 | **0.32** |
| mean_distance_m | 10.23 | 15.77 | **13.00** |
| outside_box_pct | 0 | 4.76 | **2.38** |
| penalties | 0 | 0 | **0** |
| per_10min | 3.33 | 4.67 | **4** |
| sot_pct | 85 | 38.89 | **61.94** |
| xg | 0.75 | 0.50 | **0.63** |
| xg_per_10min | 0.75 | 0.50 | **0.63** |
| xg_per_shot | 0.21 | 0.11 | **0.16** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 157.7 | 171.3 | **164.5** |
| clearances_per_10min | 5 | 3 | **4** |
| completion.ground_pct | 91.94 | 90.55 | **91.24** |
| completion.lofted_pct | 30.54 | 34.59 | **32.57** |
| completion.switch_pct | NaN | 0 | **0** |
| completion.through_pct | 92.98 | 91.10 | **92.04** |
| completion_pct | 75.42 | 77.71 | **76.57** |
| forward_share_pct | 64.27 | 58.95 | **61.61** |
| ground_share_pct | 41.37 | 43.42 | **42.40** |
| intercepted_pct | 19.89 | 17.06 | **18.47** |
| lofted_share_pct | 27.52 | 23.33 | **25.42** |
| mean_length_m | 16.40 | 15.98 | **16.19** |
| restart_passes_per_10min | 8.33 | 7.67 | **8** |
| switch_share_pct | 0 | 0.37 | **0.18** |
| through_share_pct | 31.11 | 33.26 | **32.18** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 21.67 | 22.67 | **22.17** |
| interceptions_per_10min | 29 | 31.33 | **30.17** |
| tackle_attempts_per_10min | 21.67 | 18.33 | **20** |
| tackle_success_pct | 70.92 | 72.86 | **71.89** |
| tackles_won_per_10min | 15.33 | 13.33 | **14.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.40 | 0.36 | **0.38** |
| closing_down_median_s | 0.04 | 0.05 | **0.04** |
| closing_down_unpressed_pct | 54.20 | 52.66 | **53.43** |
| pressure_share_pct | 22.99 | 25.53 | **24.26** |
| receptions_per_10min | 185.7 | 172.3 | **179** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 9.26 | 0 | **4.63** |
| goals_within_10s_per_10min | 0.67 | 0 | **0.33** |
| high_turnovers_won_per_10min | 6.33 | 10.33 | **8.33** |
| shot_pct_of_high_turnovers | 14.81 | 23.93 | **19.37** |
| shots_within_10s_per_10min | 1 | 2.67 | **1.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.67 | 0.67 | **1.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 3 | **2.17** |
| fouls.challenge_per_10min | 1 | 2 | **1.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.33 | **0.17** |
| fouls.impeding_per_10min | 0.33 | 0.67 | **0.50** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 3 | **2.17** |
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
| carrier_episodes_per_10min | 15 | 15.33 | **15.17** |
| controlled_player_episodes_per_10min | 104.7 | 102.7 | **103.7** |
| episodes_per_10min | 137.7 | 137.7 | **137.7** |
| initiated_per_10min | 66 | 71.67 | **68.83** |
| off_ball_episodes_per_10min | 107.3 | 107.3 | **107.3** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 50 | 0 | **25** |
| catches | 1 | 0 | **0.50** |
| claims_non_save | 1 | 0 | **0.50** |
| dive.count | 3 | 2.33 | **2.67** |
| dive.down_max_ticks | 56 | 33.67 | **44.83** |
| dive.down_mean_ticks | 34.23 | 26.33 | **30.28** |
| dive.duration_max_ticks | 87.67 | 44.67 | **66.17** |
| dive.duration_mean_ticks | 58.33 | 33.08 | **45.71** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.67 | 0 | **0.33** |
| dive.in_goal_scored_pct | 0 | 66.67 | **33.33** |
| dive.live_ball_down.airborne_ticks_per_10min | 40.67 | 28.33 | **34.50** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 42 | 29.33 | **35.67** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0.33 | **0.17** |
| dive.live_ball_down.scramble_ticks_per_10min | 10 | 5.67 | **7.83** |
| dive.live_ball_down_ticks | 52 | 35.33 | **43.67** |
| dive.live_ball_down_ticks_per_10min | 52 | 35.33 | **43.67** |
| dive.per_10min | 3 | 2.33 | **2.67** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 114.6 | 62.08 | **88.34** |
| excursion_mean_s | 0.77 | 0.68 | **0.73** |
| excursions_gt1s_per_10min | 2 | 0.67 | **1.33** |
| gathers | 2 | 0 | **1** |
| goals_conceded | 0 | 1.67 | **0.83** |
| goals_conceded_gk_gt3m_off_line | 0 | 1.67 | **0.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.22 | 0 | **1.11** |
| hands.hold_mean_s | 1.55 | NaN | **1.55** |
| hands.holds | 2 | 0 | **1** |
| line_dist_at_conceded_shot_mean_m | 0 | 4.48 | **2.24** |
| line_dist_max_m | 7.11 | 7.20 | **7.16** |
| line_dist_mean_m | 4.54 | 4.67 | **4.60** |
| parries | 1 | 1 | **1** |
| parry_central_rest_pct | 33.33 | 0 | **16.67** |
| pct_outside_6yd | 0.80 | 0.28 | **0.54** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 4 | 1.67 | **2.83** |
| rush_per_10min | 4 | 1.67 | **2.83** |
| saves | 2 | 1 | **1.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.95 | 20.56 | **19.75** |
| attacking.anchor_dist_m.forward | 22.89 | 21.22 | **22.05** |
| attacking.anchor_dist_m.goalkeeper | 2.26 | 2.25 | **2.25** |
| attacking.anchor_dist_m.midfielder | 15.68 | 17.11 | **16.40** |
| attacking.anchor_dist_shape_m.defender | 17.12 | 15.69 | **16.40** |
| attacking.anchor_dist_shape_m.forward | 16.63 | 17.13 | **16.88** |
| attacking.anchor_dist_shape_m.midfielder | 9.57 | 11.94 | **10.76** |
| attacking.bbox_area_m2 | 1736.6 | 1744.4 | **1740.5** |
| attacking.bbox_depth_m | 38.81 | 37.70 | **38.25** |
| attacking.bbox_width_m | 43.66 | 44.93 | **44.30** |
| attacking.length_m | 38.81 | 37.70 | **38.25** |
| attacking.nearest_mate_mean_m | 11.69 | 11.83 | **11.76** |
| attacking.nearest_mate_p10_m | 5.91 | 6.00 | **5.95** |
| attacking.pct_of_open_play | 49.72 | 50.28 | **50** |
| attacking.stretch_m | 18.47 | 18.51 | **18.49** |
| attacking.width_m | 43.66 | 44.93 | **44.30** |
| defending.anchor_dist_m.defender | 17.47 | 19.62 | **18.54** |
| defending.anchor_dist_m.forward | 25.42 | 22.67 | **24.05** |
| defending.anchor_dist_m.goalkeeper | 2.50 | 2.47 | **2.48** |
| defending.anchor_dist_m.midfielder | 15.81 | 17.26 | **16.54** |
| defending.anchor_dist_shape_m.defender | 17.26 | 16.19 | **16.73** |
| defending.anchor_dist_shape_m.forward | 17.66 | 17.43 | **17.54** |
| defending.anchor_dist_shape_m.midfielder | 9.37 | 11.85 | **10.61** |
| defending.bbox_area_m2 | 1351.3 | 1433.3 | **1392.3** |
| defending.bbox_depth_m | 34.93 | 35.77 | **35.35** |
| defending.bbox_width_m | 37.26 | 38.32 | **37.79** |
| defending.length_m | 34.93 | 35.77 | **35.35** |
| defending.line_x_std_m | 4.97 | 5.47 | **5.22** |
| defending.line_x_variance_m2 | 43.74 | 50.91 | **47.33** |
| defending.nearest_mate_mean_m | 10.34 | 10.58 | **10.46** |
| defending.nearest_mate_p10_m | 5.53 | 5.65 | **5.59** |
| defending.pct_of_open_play | 50.28 | 49.72 | **50** |
| defending.pct_outfield_behind_ball | 68.05 | 71.35 | **69.70** |
| defending.stretch_m | 16.12 | 16.53 | **16.32** |
| defending.swarm2_pct | 1.80 | 1.74 | **1.77** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.26 | 38.32 | **37.79** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 25.33 | 27.33 | **26.33** |
| counterpress_pct | 44.65 | 57.53 | **51.09** |
| forward_recovery_speed_mps_0_5s | 7.00 | 7.06 | **7.03** |
| forward_sprint_share_0_5s | 67.20 | 68.16 | **67.68** |
| forward_sprint_share_0_5s_7mps | 58.64 | 58.93 | **58.78** |
| forwards_staying_high_mean | 1.82 | 1.10 | **1.46** |
| in_shape_at_turnover_pct | 54.09 | 70.30 | **62.19** |
| mid_recovery_speed_mps_0_5s | 6.27 | 6.28 | **6.27** |
| mid_sprint_share_0_5s | 57.85 | 56.83 | **57.34** |
| mid_sprint_share_0_5s_7mps | 45.40 | 45.00 | **45.20** |
| outfield_stamina_end_permille | 875.1 | 877.6 | **876.4** |
| pct_outfield_behind_ball_at_3s | 67.95 | 77.01 | **72.48** |
| pct_outfield_behind_ball_at_6s | 67.09 | 86.55 | **76.82** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 13.17 | 9.99 | **11.58** |
| time_to_shape_s | 1.26 | 0.78 | **1.02** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 29.05 | 12.07 | **20.56** |
| time_to_shape_static_s | 0.84 | 0.79 | **0.82** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 16.48 | 18.09 | **17.28** |
| cluster_pct | 8.12 | 5.38 | **6.75** |
| depth_m | 38.10 | 36.43 | **37.27** |
| forward_options_mean | 0.57 | 0.43 | **0.50** |
| nearest_option_dist_m | 12.64 | 13.26 | **12.95** |
| open_options_mean | 3.48 | 3.41 | **3.44** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 69.68 | 69.75 | **69.71** |
| passes_completed_tracked | 119.3 | 133.3 | **126.3** |
| release_pass_completed_pct | 14.81 | 46.43 | **30.62** |
| releases_per_10min | 4.67 | 6 | **5.33** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.67 | 1 | **0.83** |
| ticks_with_le1_option_pct | 23.92 | 23.38 | **23.65** |
| width_m | 43.38 | 44.66 | **44.02** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.22 | 10.06 | **10.14** |
| accel_gt10_pct | 36.25 | 35.47 | **35.86** |
| accel_mean_mps2 | 10.19 | 10.03 | **10.11** |
| class_time_pct.0 | 6.36 | 6.50 | **6.43** |
| class_time_pct.1 | 3.35 | 3.02 | **3.18** |
| class_time_pct.2 | 71.74 | 71.92 | **71.83** |
| class_time_pct.3 | 18.55 | 18.56 | **18.56** |
| dspeed_max_mps_per_tick | 6.93 | 6.49 | **6.71** |
| heading_change_p95_deg_per_tick_gt3mps | 3.75 | 3.77 | **3.76** |
| heading_change_pct.0_10 | 98.67 | 98.71 | **98.69** |
| heading_change_pct.10_45 | 1.32 | 1.28 | **1.30** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.38 | 6.65 | **6.51** |
| lateral_accel_mean_mps2 | 6.08 | 6.19 | **6.14** |
| reversals_per_player_min | 0.00 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 99.23 | 96.03 | **97.63** |
| side_flips_by_class.0_share_pct | 39.22 | 38.56 | **38.89** |
| side_flips_by_class.1_per_player_min | 34.13 | 32.72 | **33.43** |
| side_flips_by_class.1_share_pct | 7.10 | 6.11 | **6.61** |
| side_flips_by_class.2_per_player_min | 9.85 | 10.11 | **9.98** |
| side_flips_by_class.2_share_pct | 43.82 | 44.93 | **44.37** |
| side_flips_by_class.3_per_player_min | 8.53 | 9.11 | **8.82** |
| side_flips_by_class.3_share_pct | 9.86 | 10.41 | **10.13** |
| side_flips_cause.desired_per_player_min | 6.20 | 6.42 | **6.31** |
| side_flips_cause.filter_per_player_min | 8.29 | 8.16 | **8.23** |
| side_flips_cause.limiter_per_player_min | 0.90 | 0.84 | **0.87** |
| side_flips_cause.sampler_per_player_min | 0.72 | 0.78 | **0.75** |
| side_flips_per_player_min | 16.11 | 16.19 | **16.15** |
| side_flips_schmitt_per_player_min | 35.76 | 36.24 | **36.00** |
| side_flips_speed_ge3_per_player_min | 17.57 | 17.84 | **17.71** |
| side_flips_speed_lt3_per_player_min | 10.80 | 10.31 | **10.55** |
| speed_oscillation_pct | 3.64 | 3.66 | **3.65** |
| turn_rate_mean_deg_per_s | 78.95 | 78.63 | **78.79** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.08 | 0.08 | **0.08** |
| any.depth_mean_m | 0.03 | 0.03 | **0.03** |
| any.events_per_min | 0.10 | 0.10 | **0.10** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.27 | 0.27 | **0.27** |
| any.ticks_per_min | 0.27 | 0.27 | **0.27** |
| correction_vel_corrected_p50_mps | 0.31 | 0.31 | **0.31** |
| correction_vel_corrected_p99_mps | 11.78 | 12.26 | **12.02** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 13.48 | 12.68 | **13.08** |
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
| teammate.depth_max_m | 0.08 | 0 | **0.04** |
| teammate.depth_mean_m | 0.03 | 0 | **0.02** |
| teammate.events_per_min | 0.10 | 0 | **0.05** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.27 | 0 | **0.13** |
| teammate.ticks_per_min | 0.27 | 0 | **0.13** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.96 | 7.96 | **7.96** |
| depth.mean_cm | 10.47 | 10.47 | **10.47** |
| depth.restart_onset_episodes_per_10min | 1 | 1 | **1** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1.67 | 1.67 | **1.67** |
| depth.ticks_gt5cm_per_10min | 2.33 | 2.33 | **2.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 40.43 | 41.99 | **41.21** |
| dual_chaser_pct_of_loose | 16.38 | 15.72 | **16.05** |
| dual_chaser_ticks_per_min | 383.1 | 368.5 | **375.8** |
| engagers3_pct_of_carrier_ticks | 0.16 | 0.04 | **0.10** |
| engagers3_ticks_per_min | 1.07 | 0.23 | **0.65** |
| mark_steal_per_defender_min | 0.09 | 0.12 | **0.10** |
| max_simultaneous_chasers | 4.67 | 4 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 27.33 | 27.67 | **27.50** |
| headers_clear | 1 | 0.67 | **0.83** |
| headers_pass | 25.33 | 24.67 | **25** |
| headers_shot | 1 | 2.33 | **1.67** |
| jumps_gk | 3.33 | 1.33 | **2.33** |
| jumps_outfield | 57 | 59 | **58** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 38.25 | 35.35 | 31-46 |
| width_m | 44.30 | 37.79 | 35-48 |
| stretch_m | 18.49 (outside) | 16.32 (outside) | 7-16 |
| nearest_mate_mean_m | 11.76 | 10.46 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.95 | 5.59 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 legendary vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `ba256c28cf32b39e` | |
| 2 | `e8d7270fb26349d3` | |
| 3 | `070011d7b59dc4a4` | |

Match meta (mean over seeds): goals_total = 1.67, open_play_minutes = 10.00, open_play_pct_of_ticks = 96.85, shots_total = 4.33, ticks_simulated = 37181.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 2.67 | 3.67 | **3.17** |
| goals | 0.67 | 1 | **0.83** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 78.31 | 80.73 | **79.52** |
| possession_pct | 50.02 | 49.98 | **50** |
| shots | 1.67 | 2.67 | **2.17** |
| shots_on_target | 0.67 | 1.67 | **1.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 1.67 | 2.67 | **2.17** |
| goals_per_shot | 0.42 | 0.31 | **0.36** |
| mean_distance_m | 10.75 | 15.73 | **13.24** |
| outside_box_pct | 0 | 0 | **0** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 1.67 | 2.67 | **2.17** |
| sot_pct | 41.67 | 50 | **45.83** |
| xg | 0.59 | 0.37 | **0.48** |
| xg_per_10min | 0.59 | 0.37 | **0.48** |
| xg_per_shot | 0.40 | 0.12 | **0.26** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 185.3 | 179.6 | **182.5** |
| clearances_per_10min | 3.33 | 3.67 | **3.50** |
| completion.ground_pct | 89.86 | 89.85 | **89.85** |
| completion.lofted_pct | 35.59 | 30.84 | **33.22** |
| completion.switch_pct | 100 | 100 | **100** |
| completion.through_pct | 91.57 | 93.70 | **92.63** |
| completion_pct | 78.23 | 76.74 | **77.49** |
| forward_share_pct | 60.25 | 58.48 | **59.36** |
| ground_share_pct | 41.40 | 41.81 | **41.61** |
| intercepted_pct | 17.80 | 18.21 | **18.00** |
| lofted_share_pct | 22.76 | 24.14 | **23.45** |
| mean_length_m | 16.05 | 15.38 | **15.71** |
| restart_passes_per_10min | 8.66 | 8.00 | **8.33** |
| switch_share_pct | 0.18 | 0.20 | **0.19** |
| through_share_pct | 35.84 | 34.06 | **34.95** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 25.00 | 28.33 | **26.66** |
| interceptions_per_10min | 32.66 | 32.66 | **32.66** |
| tackle_attempts_per_10min | 29.33 | 29.99 | **29.66** |
| tackle_success_pct | 63.25 | 67.27 | **65.26** |
| tackles_won_per_10min | 18.66 | 20.33 | **19.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.28 | 0.21 | **0.25** |
| closing_down_median_s | 0.06 | 0.01 | **0.03** |
| closing_down_unpressed_pct | 53.79 | 57.14 | **55.46** |
| pressure_share_pct | 28.21 | 30.88 | **29.55** |
| receptions_per_10min | 196.6 | 203.6 | **200.1** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 2.56 | 2.22 | **2.39** |
| goals_within_10s_per_10min | 0.33 | 0.33 | **0.33** |
| high_turnovers_won_per_10min | 11.00 | 14.66 | **12.83** |
| shot_pct_of_high_turnovers | 5.13 | 9.18 | **7.16** |
| shots_within_10s_per_10min | 1 | 1.33 | **1.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 2.33 | 1.67 | **2** |
| blue_cards | 0 | 0 | **0** |
| fouls | 2.67 | 3.67 | **3.17** |
| fouls.challenge_per_10min | 1.33 | 2.33 | **1.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.67 | **0.33** |
| fouls.impeding_per_10min | 1.33 | 0.67 | **1.00** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 2.67 | 3.67 | **3.17** |
| fouls_per_yellow | 5 | NaN | **5** |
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
| carrier_episodes_per_10min | 18.66 | 18.66 | **18.66** |
| controlled_player_episodes_per_10min | 116.0 | 112.6 | **114.3** |
| episodes_per_10min | 153.3 | 153.3 | **153.3** |
| initiated_per_10min | 79.98 | 73.32 | **76.65** |
| off_ball_episodes_per_10min | 116.0 | 116.0 | **116.0** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 83.33 | NaN | **83.33** |
| catches | 1 | 0 | **0.50** |
| claims_non_save | 0.67 | 0 | **0.33** |
| dive.count | 1.33 | 0.33 | **0.83** |
| dive.down_max_ticks | 32.67 | 13.67 | **23.17** |
| dive.down_mean_ticks | 37.25 | 41 | **39.12** |
| dive.duration_max_ticks | 49.33 | 19 | **34.17** |
| dive.duration_mean_ticks | 55.75 | 57 | **56.38** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 0 | 0 | **0** |
| dive.live_ball_down.airborne_ticks_per_10min | 21.33 | 0 | **10.67** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 21.67 | 0 | **10.83** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 1 | 0 | **0.50** |
| dive.live_ball_down_ticks | 22.67 | 0 | **11.33** |
| dive.live_ball_down_ticks_per_10min | 22.67 | 0 | **11.33** |
| dive.per_10min | 1.33 | 0.33 | **0.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 110.2 | 111 | **110.6** |
| excursion_mean_s | 0.73 | 0.87 | **0.80** |
| excursions_gt1s_per_10min | 1 | 2.00 | **1.50** |
| gathers | 1.67 | 0 | **0.83** |
| goals_conceded | 1 | 0.67 | **0.83** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 0.33 | **0.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.73 | 0 | **0.86** |
| hands.hold_mean_s | 1.73 | NaN | **1.73** |
| hands.holds | 1 | 0 | **0.50** |
| line_dist_at_conceded_shot_mean_m | 2.01 | 2.07 | **2.04** |
| line_dist_max_m | 7.58 | 8.14 | **7.86** |
| line_dist_mean_m | 4.55 | 4.67 | **4.61** |
| parries | 0.33 | 0 | **0.17** |
| parry_central_rest_pct | 0 | NaN | **0** |
| pct_outside_6yd | 0.63 | 0.67 | **0.65** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 5 | 5 | **5** |
| rush_per_10min | 5.00 | 5.00 | **5.00** |
| saves | 1.33 | 0 | **0.67** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.33 | 19.32 | **18.33** |
| attacking.anchor_dist_m.forward | 22.64 | 21.41 | **22.03** |
| attacking.anchor_dist_m.goalkeeper | 2.22 | 2.25 | **2.24** |
| attacking.anchor_dist_m.midfielder | 15.31 | 17.04 | **16.17** |
| attacking.anchor_dist_shape_m.defender | 15.31 | 14.75 | **15.03** |
| attacking.anchor_dist_shape_m.forward | 17.23 | 17.54 | **17.38** |
| attacking.anchor_dist_shape_m.midfielder | 9.77 | 11.70 | **10.74** |
| attacking.bbox_area_m2 | 1783.8 | 1705.7 | **1744.7** |
| attacking.bbox_depth_m | 39.75 | 37.61 | **38.68** |
| attacking.bbox_width_m | 43.71 | 44.01 | **43.86** |
| attacking.length_m | 39.75 | 37.61 | **38.68** |
| attacking.nearest_mate_mean_m | 11.83 | 11.53 | **11.68** |
| attacking.nearest_mate_p10_m | 5.83 | 5.78 | **5.81** |
| attacking.pct_of_open_play | 49.31 | 50.69 | **50** |
| attacking.stretch_m | 18.66 | 18.34 | **18.50** |
| attacking.width_m | 43.71 | 44.01 | **43.86** |
| defending.anchor_dist_m.defender | 16.59 | 18.16 | **17.37** |
| defending.anchor_dist_m.forward | 25.25 | 22.96 | **24.11** |
| defending.anchor_dist_m.goalkeeper | 2.51 | 2.50 | **2.51** |
| defending.anchor_dist_m.midfielder | 15.74 | 16.32 | **16.03** |
| defending.anchor_dist_shape_m.defender | 15.94 | 15.71 | **15.82** |
| defending.anchor_dist_shape_m.forward | 17.99 | 18.45 | **18.22** |
| defending.anchor_dist_shape_m.midfielder | 9.95 | 11.29 | **10.62** |
| defending.bbox_area_m2 | 1426.9 | 1393.7 | **1410.3** |
| defending.bbox_depth_m | 35.73 | 34.99 | **35.36** |
| defending.bbox_width_m | 38.35 | 38.09 | **38.22** |
| defending.length_m | 35.73 | 34.99 | **35.36** |
| defending.line_x_std_m | 5.72 | 5.27 | **5.49** |
| defending.line_x_variance_m2 | 55.75 | 49.10 | **52.43** |
| defending.nearest_mate_mean_m | 10.42 | 10.37 | **10.39** |
| defending.nearest_mate_p10_m | 5.29 | 5.38 | **5.34** |
| defending.pct_of_open_play | 50.69 | 49.31 | **50** |
| defending.pct_outfield_behind_ball | 68.06 | 72.78 | **70.42** |
| defending.stretch_m | 16.54 | 16.19 | **16.36** |
| defending.swarm2_pct | 1.80 | 2.71 | **2.25** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 38.35 | 38.09 | **38.22** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 34.33 | 31.66 | **32.99** |
| counterpress_pct | 57.72 | 61.42 | **59.57** |
| forward_recovery_speed_mps_0_5s | 6.88 | 6.95 | **6.92** |
| forward_sprint_share_0_5s | 64.68 | 65.48 | **65.08** |
| forward_sprint_share_0_5s_7mps | 56.21 | 56.98 | **56.60** |
| forwards_staying_high_mean | 1.36 | 1.50 | **1.43** |
| in_shape_at_turnover_pct | 51.62 | 57.42 | **54.52** |
| mid_recovery_speed_mps_0_5s | 6.21 | 6.32 | **6.26** |
| mid_sprint_share_0_5s | 56.43 | 57.97 | **57.20** |
| mid_sprint_share_0_5s_7mps | 43.66 | 45.87 | **44.77** |
| outfield_stamina_end_permille | 882.9 | 877.4 | **880.1** |
| pct_outfield_behind_ball_at_3s | 70.33 | 71.37 | **70.85** |
| pct_outfield_behind_ball_at_6s | 79.86 | 78.31 | **79.08** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 5.88 | 13.93 | **9.90** |
| time_to_shape_s | 1.04 | 1.11 | **1.07** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 14.50 | 24.66 | **19.58** |
| time_to_shape_static_s | 1.02 | 0.68 | **0.85** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 15.69 | 16.02 | **15.86** |
| cluster_pct | 6.08 | 6.25 | **6.16** |
| depth_m | 39.04 | 37.95 | **38.49** |
| forward_options_mean | 0.57 | 0.45 | **0.51** |
| nearest_option_dist_m | 12.81 | 13.37 | **13.09** |
| open_options_mean | 3.13 | 3.17 | **3.15** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 73.42 | 69.20 | **71.31** |
| passes_completed_tracked | 145.3 | 138.7 | **142** |
| release_pass_completed_pct | 36.11 | 25 | **30.56** |
| releases_per_10min | 6.33 | 4.67 | **5.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1.33 | 0 | **0.67** |
| ticks_with_le1_option_pct | 29.82 | 26.94 | **28.38** |
| width_m | 43.20 | 44.27 | **43.74** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.71 | 10.56 | **10.63** |
| accel_gt10_pct | 38.26 | 37.51 | **37.89** |
| accel_mean_mps2 | 10.67 | 10.52 | **10.59** |
| class_time_pct.0 | 6.56 | 6.46 | **6.51** |
| class_time_pct.1 | 3.52 | 3.48 | **3.50** |
| class_time_pct.2 | 70.24 | 71.12 | **70.68** |
| class_time_pct.3 | 19.68 | 18.94 | **19.31** |
| dspeed_max_mps_per_tick | 6.43 | 6.42 | **6.42** |
| heading_change_p95_deg_per_tick_gt3mps | 3.90 | 3.82 | **3.86** |
| heading_change_pct.0_10 | 98.63 | 98.65 | **98.64** |
| heading_change_pct.10_45 | 1.37 | 1.34 | **1.35** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.90 | 6.75 | **6.83** |
| lateral_accel_mean_mps2 | 6.45 | 6.42 | **6.44** |
| reversals_per_player_min | 0.01 | 0.00 | **0.01** |
| side_flips_by_class.0_per_player_min | 99.40 | 102.3 | **100.8** |
| side_flips_by_class.0_share_pct | 36.38 | 38.75 | **37.57** |
| side_flips_by_class.1_per_player_min | 39.02 | 34.33 | **36.68** |
| side_flips_by_class.1_share_pct | 7.67 | 7.00 | **7.33** |
| side_flips_by_class.2_per_player_min | 11.45 | 10.47 | **10.96** |
| side_flips_by_class.2_share_pct | 44.79 | 43.68 | **44.24** |
| side_flips_by_class.3_per_player_min | 10.20 | 9.56 | **9.88** |
| side_flips_by_class.3_share_pct | 11.16 | 10.57 | **10.86** |
| side_flips_cause.desired_per_player_min | 6.92 | 6.45 | **6.69** |
| side_flips_cause.filter_per_player_min | 9.25 | 8.87 | **9.06** |
| side_flips_cause.limiter_per_player_min | 0.74 | 0.93 | **0.83** |
| side_flips_cause.sampler_per_player_min | 1.03 | 0.81 | **0.92** |
| side_flips_per_player_min | 17.93 | 17.06 | **17.49** |
| side_flips_schmitt_per_player_min | 38.07 | 37.05 | **37.56** |
| side_flips_speed_ge3_per_player_min | 19.94 | 18.80 | **19.37** |
| side_flips_speed_lt3_per_player_min | 10.99 | 10.97 | **10.98** |
| speed_oscillation_pct | 3.76 | 3.69 | **3.73** |
| turn_rate_mean_deg_per_s | 83.27 | 82.22 | **82.74** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.08 | 0.08 | **0.08** |
| any.depth_mean_m | 0.03 | 0.03 | **0.03** |
| any.events_per_min | 0.13 | 0.13 | **0.13** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.07 | 0.07 | **0.07** |
| any.ticks_per_min | 0.17 | 0.17 | **0.17** |
| correction_vel_corrected_p50_mps | 0.31 | 0.31 | **0.31** |
| correction_vel_corrected_p99_mps | 12.84 | 12.94 | **12.89** |
| correction_vel_corrected_pct | 0.07 | 0.07 | **0.07** |
| correction_vel_max_mps | 14.72 | 14.22 | **14.47** |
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
| teammate.depth_max_m | 0.08 | 0 | **0.04** |
| teammate.depth_mean_m | 0.03 | 0 | **0.02** |
| teammate.events_per_min | 0.13 | 0 | **0.07** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.07 | 0 | **0.03** |
| teammate.ticks_per_min | 0.17 | 0 | **0.08** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 1 | 1 | **1** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.54 | 7.54 | **7.54** |
| depth.mean_cm | 5.15 | 5.15 | **5.15** |
| depth.onset_closing_speed_mean_mps | 0.52 | 0.52 | **0.52** |
| depth.onset_closing_speed_shallow_mean_mps | 0.52 | 0.52 | **0.52** |
| depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 39.37 | 40.33 | **39.85** |
| dual_chaser_pct_of_loose | 17.80 | 16.51 | **17.16** |
| dual_chaser_ticks_per_min | 435.3 | 404.6 | **419.9** |
| engagers3_pct_of_carrier_ticks | 0.02 | 0.05 | **0.03** |
| engagers3_ticks_per_min | 0.10 | 0.30 | **0.20** |
| mark_steal_per_defender_min | 0.13 | 0.14 | **0.14** |
| max_simultaneous_chasers | 3.67 | 4.33 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 19.67 | 26 | **22.83** |
| headers_clear | 0.33 | 0 | **0.17** |
| headers_pass | 19 | 24.67 | **21.83** |
| headers_shot | 0.33 | 1.33 | **0.83** |
| jumps_gk | 1.33 | 0.67 | **1** |
| jumps_outfield | 58.33 | 56 | **57.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 38.68 | 35.36 | 31-46 |
| width_m | 43.86 | 38.22 | 35-48 |
| stretch_m | 18.50 (outside) | 16.36 (outside) | 7-16 |
| nearest_mate_mean_m | 11.68 | 10.39 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.81 | 5.34 | none published (in-possession mean near 9-10 m, estimate) |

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
- **loose.longest_s / loose.stretches_over_10s**: Match-level (identical in both maps). The longest continuous stretch of open play (MatchPhase::OpenPlay) in which nobody owns the ball (BallState::owner is None), in seconds, and the number of such stretches of 10 s or more. A pass or shot in flight counts as loose. A real loose ball is contested within a few seconds; a stretch of tens of seconds means chasers are failing to take it (docs/loose-ball-orbit.md).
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

