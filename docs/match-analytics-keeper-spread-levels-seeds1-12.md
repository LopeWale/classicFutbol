# Match analytics

Preset: `levels`

## Level distinctness: 11v11 CPU vs CPU, same level both sides (10 min x 12 seeds from 1)

No two levels play an identical match.

Distinguishable signature metrics (|legendary - amateur| >= 2 standard errors of the seed-to-seed noise): **17 of 24**.

Adjacent levels, signature metrics that differ by >= 2 standard errors of the two levels' seed noise: amateur -> semi_pro: **13**, semi_pro -> professional: **6**, professional -> world_class: **11**, world_class -> legendary: **6**.

| metric | amateur | semi_pro | professional | world_class | legendary | trend | top - bottom | seed SD | z | distinct | adjacent-step z |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|---|
| def.tackle_attempts_per_10min | 5.41 | 14.16 | 14.54 | 21.99 | 23.33 | increasing | +17.92 | 3.10 | +14.1 | **yes** | **+10.4** / +0.3 / **+6.0** / +0.9 |
| def.tackles_won_per_10min | 4.58 | 8.29 | 9.25 | 15.58 | 15.50 | non-monotone | +10.92 | 2.53 | +10.6 | **yes** | **+6.4** / +1.3 / **+7.3** / -0.1 |
| def.interceptions_per_10min | 21.45 | 21.87 | 21.00 | 18.49 | 17.62 | non-monotone | -3.82 | 2.79 | -3.3 | **yes** | +0.3 / -0.7 / **-2.5** / -1.0 |
| press.closing_down_mean_s | 0.56 | 0.46 | 0.49 | 0.42 | 0.43 | non-monotone | -0.13 | 0.07 | -4.8 | **yes** | **-3.6** / +0.9 / **-2.4** / +0.2 |
| press.closing_down_median_s | 0.22 | 0.10 | 0.09 | 0.08 | 0.09 | non-monotone | -0.13 | 0.07 | -4.4 | **yes** | **-3.3** / -0.8 / -0.1 / +0.1 |
| press.closing_down_unpressed_pct | 47.78 | 51.70 | 55.52 | 58.08 | 60.13 | increasing | +12.35 | 2.87 | +10.5 | **yes** | **+3.2** / **+3.5** / +1.9 / +1.8 |
| press.pressure_share_pct | 32.23 | 28.68 | 24.63 | 24.13 | 23.65 | decreasing | -8.58 | 2.78 | -7.6 | **yes** | **-3.5** / **-4.0** / -0.4 / -0.4 |
| pass.attempts_per_10min | 146.9 | 162.0 | 169.5 | 180.5 | 186.2 | increasing | +39.37 | 7.41 | +13.0 | **yes** | **+4.9** / **+2.3** / **+3.9** / +2.0 |
| pass.through_share_pct | 27.76 | 48.12 | 53.29 | 51.20 | 49.40 | non-monotone | +21.65 | 2.68 | +19.8 | **yes** | **+17.2** / **+4.0** / -1.9 / **-2.1** |
| pass.lofted_share_pct | 3.06 | 4.25 | 4.00 | 4.76 | 4.14 | non-monotone | +1.08 | 0.99 | +2.7 | **yes** | **+3.2** / -0.5 / +1.6 / **-2.1** |
| pass.switch_share_pct | 0.35 | 0.66 | 1.14 | 1.02 | 0.65 | non-monotone | +0.30 | 0.49 | +1.5 | no | +1.8 / +1.9 / -0.5 / **-2.2** |
| pass.forward_share_pct | 65.26 | 67.21 | 67.02 | 65.12 | 62.00 | non-monotone | -3.26 | 2.65 | -3.0 | **yes** | +1.8 / -0.2 / -1.6 / **-3.2** |
| pass.mean_length_m | 15.03 | 15.62 | 15.94 | 15.51 | 15.24 | non-monotone | +0.21 | 0.47 | +1.1 | no | **+3.2** / +1.6 / **-2.3** / -1.3 |
| pass.completion_pct | 84.21 | 85.09 | 86.08 | 88.28 | 89.33 | increasing | +5.12 | 1.61 | +7.8 | **yes** | +1.1 / +1.5 / **+3.9** / +2.0 |
| shot.per_10min | 6.95 | 7.04 | 7.83 | 5.79 | 5.79 | non-monotone | -1.16 | 1.57 | -1.8 | no | +0.2 / +1.2 / **-3.0** / +0.0 |
| shot.sot_pct | 35.98 | 54.95 | 52.32 | 50.73 | 66.56 | non-monotone | +30.58 | 12.78 | +5.9 | **yes** | **+4.4** / -0.5 / -0.3 / **+3.0** |
| shot.xg_per_shot | 0.16 | 0.30 | 0.17 | 0.15 | 0.15 | non-monotone | -0.02 | 0.03 | -1.2 | no | **+7.4** / **-9.2** / -1.7 / -0.8 |
| shot.goals_per_shot | 0.15 | 0.24 | 0.28 | 0.19 | 0.35 | non-monotone | +0.20 | 0.13 | +3.7 | **yes** | +2.0 / +0.8 / -1.7 / **+2.7** |
| punish.high_turnovers_won_per_10min | 5.91 | 7.12 | 7.21 | 7.54 | 6.62 | non-monotone | +0.71 | 1.61 | +1.1 | no | +1.7 / +0.1 / +0.5 / -1.4 |
| punish.shot_pct_of_high_turnovers | 30.04 | 23.29 | 40.95 | 27.07 | 32.38 | non-monotone | +2.34 | 14.57 | +0.4 | no | -1.1 / **+2.9** / **-2.5** / +1.0 |
| trans.counterpress_pct | 32.12 | 37.87 | 36.33 | 38.27 | 33.57 | non-monotone | +1.45 | 7.52 | +0.5 | no | +1.7 / -0.5 / +0.7 / -1.7 |
| ref.fouls_per_10min | 0.37 | 0.71 | 0.67 | 0.58 | 1.12 | non-monotone | +0.75 | 0.56 | +3.3 | **yes** | +1.8 / -0.2 / -0.4 / +2.0 |
| contact.episodes_per_10min | 64.63 | 70.47 | 67.49 | 91.46 | 92.92 | non-monotone | +28.28 | 11.82 | +5.9 | **yes** | +1.4 / -0.7 / **+5.1** / +0.2 |
| match.goals | 1.04 | 1.67 | 2.17 | 1.17 | 1.79 | non-monotone | +0.75 | 0.81 | +2.3 | **yes** | **+2.2** / +1.4 / **-2.7** / +1.8 |

## Level distinctness: 5v5 CPU vs CPU, same level both sides (10 min x 12 seeds from 1)

No two levels play an identical match.

Distinguishable signature metrics (|legendary - amateur| >= 2 standard errors of the seed-to-seed noise): **17 of 24**.

Adjacent levels, signature metrics that differ by >= 2 standard errors of the two levels' seed noise: amateur -> semi_pro: **16**, semi_pro -> professional: **13**, professional -> world_class: **9**, world_class -> legendary: **6**.

| metric | amateur | semi_pro | professional | world_class | legendary | trend | top - bottom | seed SD | z | distinct | adjacent-step z |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|---|
| def.tackle_attempts_per_10min | 7.20 | 19.24 | 21.08 | 31.11 | 37.74 | increasing | +30.54 | 3.05 | +24.5 | **yes** | **+13.4** / +1.4 / **+7.5** / **+4.8** |
| def.tackles_won_per_10min | 6.41 | 10.21 | 13 | 20.24 | 24.49 | increasing | +18.08 | 2.67 | +16.6 | **yes** | **+5.7** / **+2.4** / **+5.6** / **+3.6** |
| def.interceptions_per_10min | 18.15 | 20.99 | 21.33 | 22.45 | 19.75 | non-monotone | +1.59 | 2.46 | +1.6 | no | **+2.8** / +0.3 / +1.0 / **-2.9** |
| press.closing_down_mean_s | 0.42 | 0.38 | 0.34 | 0.38 | 0.32 | non-monotone | -0.09 | 0.04 | -6.0 | **yes** | **-2.5** / **-2.6** / **+2.0** / **-3.1** |
| press.closing_down_median_s | 0.15 | 0.09 | 0.06 | 0.06 | 0.06 | decreasing | -0.09 | 0.03 | -7.6 | **yes** | **-4.0** / -2.0 / -0.2 / -0.4 |
| press.closing_down_unpressed_pct | 48.71 | 47.13 | 47.45 | 46.81 | 47.49 | non-monotone | -1.22 | 2.77 | -1.1 | no | -1.2 / +0.2 / -0.7 / +0.9 |
| press.pressure_share_pct | 33.34 | 32.51 | 28.10 | 27.86 | 29.10 | non-monotone | -4.24 | 2.74 | -3.8 | **yes** | -0.8 / **-3.2** / -0.2 / +1.5 |
| pass.attempts_per_10min | 160.8 | 167.7 | 171.5 | 182.1 | 187.7 | increasing | +26.87 | 7.54 | +8.7 | **yes** | **+2.1** / +1.3 / **+4.0** / +1.9 |
| pass.through_share_pct | 19.89 | 36.51 | 45.69 | 47.03 | 46.36 | non-monotone | +26.46 | 2.25 | +28.8 | **yes** | **+16.4** / **+9.0** / +1.5 / -0.9 |
| pass.lofted_share_pct | 2.43 | 3.15 | 2.32 | 1.80 | 1.84 | non-monotone | -0.59 | 0.84 | -1.7 | no | +1.7 / **-2.2** / **-2.1** / +0.2 |
| pass.switch_share_pct | 1.47 | 1.61 | 2.87 | 3.38 | 3.62 | increasing | +2.15 | 0.75 | +7.0 | **yes** | +0.6 / **+4.5** / +1.3 / +0.7 |
| pass.forward_share_pct | 49.61 | 53.53 | 58.56 | 56.45 | 55.82 | non-monotone | +6.21 | 2.16 | +7.0 | **yes** | **+4.7** / **+5.2** / **-2.2** / -0.8 |
| pass.mean_length_m | 12.61 | 12.93 | 13.23 | 13.07 | 13.07 | non-monotone | +0.47 | 0.30 | +3.8 | **yes** | **+2.6** / **+2.9** / -1.3 / +0.0 |
| pass.completion_pct | 87.31 | 85.88 | 86.06 | 85.99 | 87.53 | non-monotone | +0.22 | 1.56 | +0.4 | no | **-2.0** / +0.3 / -0.1 / **+2.9** |
| shot.per_10min | 12.62 | 13.12 | 16.75 | 13.58 | 13.33 | non-monotone | +0.71 | 2.12 | +0.8 | no | +0.6 / **+5.2** / **-3.4** / -0.3 |
| shot.sot_pct | 33.07 | 45.74 | 50.88 | 58.32 | 65.39 | increasing | +32.32 | 10.82 | +7.3 | **yes** | **+2.8** / +1.2 / +1.7 / +1.6 |
| shot.xg_per_shot | 0.16 | 0.19 | 0.16 | 0.15 | 0.15 | non-monotone | -0.01 | 0.02 | -1.4 | no | **+3.0** / **-3.5** / -0.9 / -0.9 |
| shot.goals_per_shot | 0.09 | 0.16 | 0.27 | 0.27 | 0.29 | non-monotone | +0.20 | 0.08 | +6.6 | **yes** | **+2.7** / **+3.2** / -0.1 / +0.8 |
| punish.high_turnovers_won_per_10min | 6.16 | 8.00 | 8.75 | 10.12 | 9.33 | non-monotone | +3.17 | 1.95 | +4.0 | **yes** | **+2.5** / +1.0 / +1.7 / -0.9 |
| punish.shot_pct_of_high_turnovers | 35.76 | 27.86 | 44.78 | 37.54 | 35.98 | non-monotone | +0.22 | 13.38 | +0.0 | no | -1.4 / **+3.5** / -1.5 / -0.3 |
| trans.counterpress_pct | 39.16 | 42.39 | 44.01 | 49.69 | 50.64 | increasing | +11.48 | 6.92 | +4.1 | **yes** | +1.2 / +0.6 / +1.9 / +0.4 |
| ref.fouls_per_10min | 0.62 | 0.62 | 0.50 | 1.17 | 1.67 | non-monotone | +1.04 | 0.65 | +3.9 | **yes** | +0.0 / -0.5 / **+2.3** / +1.6 |
| contact.episodes_per_10min | 68.03 | 76.73 | 76.17 | 114.2 | 124.8 | non-monotone | +56.78 | 9.48 | +14.7 | **yes** | **+3.0** / -0.2 / **+9.0** / **+2.2** |
| match.goals | 1.17 | 2.21 | 4.50 | 3.58 | 4 | non-monotone | +2.83 | 1.08 | +6.4 | **yes** | **+2.9** / **+5.0** / -1.9 / +0.8 |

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
| 5v5_amateur_vs_amateur_10min_12x1 | 12.33 **high** / 12.92 **high** | 35.10 **low** / 31.04 **low** | 0.67 / 0.58 | 0.08 / 0 **low** | 0 / 0 | 87.80 / 86.81 |
| 5v5_semi_pro_vs_semi_pro_10min_12x1 | 13.33 **high** / 12.92 **high** | 43.51 / 47.97 | 0.75 / 0.50 | 0 **low** / 0.08 | 0 / 0 | 85.83 / 85.92 |
| 5v5_professional_vs_professional_10min_12x1 | 14.67 **high** / 18.83 **high** | 49.10 / 52.66 **high** | 0.50 / 0.50 | 0.25 / 0 **low** | 0 / 0 | 85.69 / 86.44 |
| 5v5_world_class_vs_world_class_10min_12x1 | 11.25 / 15.92 **high** | 58.32 **high** / 58.31 **high** | 1.08 / 1.25 | 0.08 / 0 **low** | 0 / 0 | 85.28 / 86.70 |
| 5v5_legendary_vs_legendary_10min_12x1 | 11.83 / 14.83 **high** | 61.47 **high** / 69.31 **high** | 1.67 / 1.67 | 0.08 / 0.08 | 0 / 0 | 87.18 / 87.88 |
| 11v11_amateur_vs_amateur_10min_12x1 | 7.25 **high** / 6.67 | 34.98 **low** / 36.98 **low** | 0.25 **low** / 0.50 | 0 **low** / 0 **low** | 0 / 0 | 83.32 / 85.09 |
| 11v11_semi_pro_vs_semi_pro_10min_12x1 | 7.33 **high** / 6.75 | 61.18 **high** / 48.72 | 0.42 / 1 | 0 **low** / 0.17 | 0 / 0 | 84.98 / 85.19 |
| 11v11_professional_vs_professional_10min_12x1 | 8 **high** / 7.67 **high** | 49.85 / 54.79 | 0.42 / 0.92 | 0 **low** / 0.08 | 0 / 0 | 86.49 / 85.68 |
| 11v11_world_class_vs_world_class_10min_12x1 | 4.75 / 6.83 | 43.73 **low** / 57.73 **high** | 0.67 / 0.50 | 0.08 / 0.08 | 0 / 0 | 88.42 / 88.14 |
| 11v11_legendary_vs_legendary_10min_12x1 | 5.92 / 5.67 | 67.48 **high** / 65.63 **high** | 1.17 / 1.08 | 0.08 / 0.17 | 0 / 0 | 89.30 / 89.37 |

## 5v5 amateur vs amateur (10 min x 12 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 12 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `9e68b0eeda77a891` | |
| 2 | `7626961f4da6bc82` | |
| 3 | `66cfb0e2b1af3c29` | |
| 4 | `f8c1c5146457199a` | |
| 5 | `2285db44e0b66386` | |
| 6 | `10b45ced9277592a` | |
| 7 | `c03397dbbb2ffd8d` | |
| 8 | `672e9e53c481da81` | |
| 9 | `0a1e918c936c37cf` | |
| 10 | `4cfdc2559d360c99` | |
| 11 | `b33714592b86d9da` | |
| 12 | `0c093d9771d72cd9` | |

Match meta (mean over seeds): goals_total = 2.33, open_play_minutes = 10.01, open_play_pct_of_ticks = 96.48, shots_total = 25.25, ticks_simulated = 37344.4

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 0.58 | **0.62** |
| goals | 1.08 | 1.25 | **1.17** |
| offsides | 0.50 | 0.42 | **0.46** |
| passes_completed_pct | 87.64 | 87.16 | **87.40** |
| possession_pct | 49.78 | 50.22 | **50** |
| shots | 12.33 | 12.92 | **12.62** |
| shots_on_target | 4.33 | 3.92 | **4.12** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 12.33 | 12.92 | **12.62** |
| goals_per_shot | 0.09 | 0.10 | **0.09** |
| mean_distance_m | 13.19 | 13.11 | **13.15** |
| outside_box_pct | 67.62 | 63.35 | **65.49** |
| penalties | 0.08 | 0.08 | **0.08** |
| per_10min | 12.32 | 12.91 | **12.62** |
| sot_pct | 35.10 | 31.04 | **33.07** |
| xg | 1.98 | 2.07 | **2.03** |
| xg_per_10min | 1.98 | 2.07 | **2.03** |
| xg_per_shot | 0.16 | 0.16 | **0.16** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 160.6 | 161.0 | **160.8** |
| clearances_per_10min | 2.00 | 1.00 | **1.50** |
| completion.ground_pct | 91.12 | 90.46 | **90.79** |
| completion.lofted_pct | 64.98 | 49.93 | **57.46** |
| completion.switch_pct | 41.06 | 33.33 | **37.20** |
| completion.through_pct | 79.00 | 75.49 | **77.24** |
| completion_pct | 87.80 | 86.81 | **87.31** |
| forward_share_pct | 50.35 | 48.87 | **49.61** |
| ground_share_pct | 76.17 | 79.19 | **77.68** |
| intercepted_pct | 10.83 | 12.04 | **11.43** |
| lofted_share_pct | 2.62 | 2.23 | **2.43** |
| mean_length_m | 12.62 | 12.59 | **12.61** |
| restart_passes_per_10min | 7.91 | 8.08 | **8.00** |
| switch_share_pct | 1.60 | 1.33 | **1.47** |
| through_share_pct | 21.21 | 18.58 | **19.89** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 17.57 | 17.32 | **17.45** |
| interceptions_per_10min | 19.15 | 17.15 | **18.15** |
| tackle_attempts_per_10min | 6.24 | 8.16 | **7.20** |
| tackle_success_pct | 93.54 | 85.69 | **89.62** |
| tackles_won_per_10min | 5.75 | 7.08 | **6.41** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.43 | 0.41 | **0.42** |
| closing_down_median_s | 0.17 | 0.12 | **0.15** |
| closing_down_unpressed_pct | 48.97 | 48.44 | **48.71** |
| pressure_share_pct | 32.42 | 34.25 | **33.34** |
| receptions_per_10min | 176.1 | 178.1 | **177.1** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 2.78 | 6.64 | **4.71** |
| goals_within_10s_per_10min | 0.17 | 0.58 | **0.37** |
| high_turnovers_won_per_10min | 4.91 | 7.41 | **6.16** |
| shot_pct_of_high_turnovers | 39.13 | 32.39 | **35.76** |
| shots_within_10s_per_10min | 2.08 | 2.83 | **2.46** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.25 | **0.29** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 0.58 | **0.62** |
| fouls.challenge_per_10min | 0.58 | 0.50 | **0.54** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.08 | **0.04** |
| fouls.impeding_per_10min | 0.08 | 0 | **0.04** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 0.58 | **0.62** |
| fouls_per_yellow | 1 | NaN | **1** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.08 | 0.08 | **0.08** |
| penalties_conceded | 0.08 | 0.08 | **0.08** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.08 | 0 | **0.04** |
| yellow_cards_per_10min | 0.08 | 0 | **0.04** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 11.32 | 11.24 | **11.28** |
| controlled_player_episodes_per_10min | 41.39 | 41.39 | **41.39** |
| episodes_per_10min | 68.03 | 68.03 | **68.03** |
| initiated_per_10min | 33.39 | 34.64 | **34.02** |
| off_ball_episodes_per_10min | 45.47 | 45.47 | **45.47** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 24.17 | 38.66 | **31.41** |
| catches | 0.92 | 1.67 | **1.29** |
| claims_non_save | 0.67 | 0.17 | **0.42** |
| dive.count | 3.50 | 2.92 | **3.21** |
| dive.down_max_ticks | 27.25 | 26.17 | **26.71** |
| dive.down_mean_ticks | 17.90 | 19.01 | **18.46** |
| dive.duration_max_ticks | 40.75 | 38.67 | **39.71** |
| dive.duration_mean_ticks | 30.38 | 31.77 | **31.08** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 8.41 | 6.55 | **7.48** |
| dive.live_ball_down.airborne_ticks_per_10min | 43.23 | 34.23 | **38.73** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 54.56 | 39.39 | **46.97** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 8.83 | 4.25 | **6.54** |
| dive.live_ball_down_ticks | 63.42 | 43.67 | **53.54** |
| dive.live_ball_down_ticks_per_10min | 63.39 | 43.64 | **53.51** |
| dive.per_10min | 3.50 | 2.91 | **3.21** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 55.42 | 61.12 | **58.27** |
| excursion_mean_s | 0.01 | 0.16 | **0.08** |
| excursions_gt1s_per_10min | 0 | 0.08 | **0.04** |
| gathers | 1.58 | 1.83 | **1.71** |
| goals_conceded | 1.25 | 1.08 | **1.17** |
| goals_conceded_gk_gt3m_off_line | 0.58 | 0.33 | **0.46** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.97 | 1.05 | **1.01** |
| hands.hold_mean_s | 1.04 | 1.23 | **1.14** |
| hands.holds | 1.42 | 1.67 | **1.54** |
| line_dist_at_conceded_shot_mean_m | 2.32 | 1.86 | **2.09** |
| line_dist_max_m | 5.04 | 5.60 | **5.32** |
| line_dist_mean_m | 3.07 | 3.10 | **3.09** |
| parries | 2.42 | 1.83 | **2.12** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.00 | 0.03 | **0.01** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.08 | 0.25 | **0.17** |
| rush_per_10min | 0.08 | 0.25 | **0.17** |
| saves | 3.92 | 3.67 | **3.79** |
| tips_over | 0.58 | 0.17 | **0.38** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.16 | 9.64 | **9.40** |
| attacking.anchor_dist_m.forward | 11.03 | 10.48 | **10.75** |
| attacking.anchor_dist_m.goalkeeper | 1.11 | 1.09 | **1.10** |
| attacking.anchor_dist_m.midfielder | 16.19 | 15.41 | **15.80** |
| attacking.anchor_dist_shape_m.defender | 4.76 | 4.62 | **4.69** |
| attacking.anchor_dist_shape_m.forward | 8.91 | 8.72 | **8.81** |
| attacking.anchor_dist_shape_m.midfielder | 9.91 | 8.36 | **9.13** |
| attacking.bbox_area_m2 | 407.5 | 419.7 | **413.6** |
| attacking.bbox_depth_m | 20.99 | 21.21 | **21.10** |
| attacking.bbox_width_m | 19.31 | 19.62 | **19.47** |
| attacking.length_m | 20.99 | 21.21 | **21.10** |
| attacking.nearest_mate_mean_m | 12.06 | 12.25 | **12.16** |
| attacking.nearest_mate_p10_m | 5.66 | 5.58 | **5.62** |
| attacking.pct_of_open_play | 49.87 | 50.13 | **50** |
| attacking.stretch_m | 10.49 | 10.64 | **10.56** |
| attacking.width_m | 19.31 | 19.62 | **19.47** |
| defending.anchor_dist_m.defender | 7.71 | 7.87 | **7.79** |
| defending.anchor_dist_m.forward | 16.08 | 15.44 | **15.76** |
| defending.anchor_dist_m.goalkeeper | 1.37 | 1.36 | **1.37** |
| defending.anchor_dist_m.midfielder | 14.23 | 13.68 | **13.95** |
| defending.anchor_dist_shape_m.defender | 7.91 | 7.97 | **7.94** |
| defending.anchor_dist_shape_m.forward | 8.84 | 8.63 | **8.73** |
| defending.anchor_dist_shape_m.midfielder | 7.93 | 7.29 | **7.61** |
| defending.bbox_area_m2 | 262.3 | 273.1 | **267.7** |
| defending.bbox_depth_m | 15.31 | 15.76 | **15.53** |
| defending.bbox_width_m | 16.66 | 16.83 | **16.75** |
| defending.length_m | 15.31 | 15.76 | **15.53** |
| defending.line_x_std_m | 4.20 | 4.31 | **4.26** |
| defending.line_x_variance_m2 | 26.32 | 28.24 | **27.28** |
| defending.nearest_mate_mean_m | 9.88 | 10.05 | **9.96** |
| defending.nearest_mate_p10_m | 5.42 | 5.42 | **5.42** |
| defending.pct_of_open_play | 50.13 | 49.87 | **50** |
| defending.pct_outfield_behind_ball | 62.30 | 63.94 | **63.12** |
| defending.stretch_m | 8.22 | 8.40 | **8.31** |
| defending.swarm2_pct | 0.06 | 0.15 | **0.11** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.66 | 16.83 | **16.75** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 27.15 | 26.90 | **27.02** |
| counterpress_pct | 36.36 | 41.97 | **39.16** |
| forward_recovery_speed_mps_0_5s | 6.06 | 6.19 | **6.12** |
| forward_sprint_share_0_5s | 52.84 | 54.71 | **53.78** |
| forward_sprint_share_0_5s_7mps | 41.79 | 42.83 | **42.31** |
| forwards_staying_high_mean | 0.81 | 0.80 | **0.80** |
| in_shape_at_turnover_pct | 38.18 | 35.34 | **36.76** |
| mid_recovery_speed_mps_0_5s | 6.16 | 6.33 | **6.24** |
| mid_sprint_share_0_5s | 54.87 | 57.12 | **56.00** |
| mid_sprint_share_0_5s_7mps | 42.73 | 45.22 | **43.97** |
| outfield_stamina_end_permille | 986.0 | 991.3 | **988.6** |
| pct_outfield_behind_ball_at_3s | 60.79 | 59.13 | **59.96** |
| pct_outfield_behind_ball_at_6s | 64.94 | 65.48 | **65.21** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 11.63 | 16.80 | **14.22** |
| time_to_shape_s | 1.31 | 1.33 | **1.32** |
| time_to_shape_static_capped_pct | 0.98 | 1.85 | **1.42** |
| time_to_shape_static_excluded_pct | 27.95 | 29.10 | **28.53** |
| time_to_shape_static_s | 1.65 | 2.00 | **1.82** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 24.22 | 24.28 | **24.25** |
| cluster_pct | 1.37 | 1.52 | **1.45** |
| depth_m | 20.94 | 20.94 | **20.94** |
| forward_options_mean | 0.32 | 0.27 | **0.29** |
| nearest_option_dist_m | 12.99 | 13.24 | **13.12** |
| open_options_mean | 1.41 | 1.38 | **1.39** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 64.50 | 65.59 | **65.04** |
| passes_completed_tracked | 139.3 | 137.6 | **138.5** |
| release_pass_completed_pct | 64.02 | 63.29 | **63.66** |
| releases_per_10min | 17.32 | 18.07 | **17.70** |
| run_abandon_per_10min | 0.08 | 0.42 | **0.25** |
| runs_in_behind_per_10min | 7.00 | 6.83 | **6.91** |
| ticks_with_le1_option_pct | 48.21 | 50.23 | **49.22** |
| width_m | 19.50 | 19.99 | **19.75** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.30 | 11.30 | **11.30** |
| accel_gt10_pct | 41.96 | 41.74 | **41.85** |
| accel_mean_mps2 | 11.26 | 11.27 | **11.27** |
| class_time_pct.0 | 11.62 | 11.69 | **11.66** |
| class_time_pct.1 | 8.41 | 8.22 | **8.31** |
| class_time_pct.2 | 60.23 | 59.85 | **60.04** |
| class_time_pct.3 | 19.73 | 20.24 | **19.98** |
| dspeed_max_mps_per_tick | 6.64 | 6.52 | **6.58** |
| heading_change_p95_deg_per_tick_gt3mps | 4.33 | 4.37 | **4.35** |
| heading_change_pct.0_10 | 98.17 | 98.24 | **98.20** |
| heading_change_pct.10_45 | 1.83 | 1.76 | **1.79** |
| heading_change_pct.45_90 | 0.00 | 0.01 | **0.00** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 9.74 | 8.72 | **9.23** |
| lateral_accel_mean_mps2 | 7.44 | 7.46 | **7.45** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 78.87 | 72.96 | **75.91** |
| side_flips_by_class.0_share_pct | 39.26 | 38.68 | **38.97** |
| side_flips_by_class.1_per_player_min | 21.33 | 20.26 | **20.80** |
| side_flips_by_class.1_share_pct | 7.66 | 7.58 | **7.62** |
| side_flips_by_class.2_per_player_min | 17.17 | 16.35 | **16.76** |
| side_flips_by_class.2_share_pct | 44.33 | 44.43 | **44.38** |
| side_flips_by_class.3_per_player_min | 10.35 | 10.16 | **10.25** |
| side_flips_by_class.3_share_pct | 8.75 | 9.31 | **9.03** |
| side_flips_cause.desired_per_player_min | 10.05 | 9.21 | **9.63** |
| side_flips_cause.filter_per_player_min | 11.11 | 10.74 | **10.93** |
| side_flips_cause.limiter_per_player_min | 0.84 | 0.77 | **0.80** |
| side_flips_cause.sampler_per_player_min | 1.33 | 1.32 | **1.32** |
| side_flips_per_player_min | 23.33 | 22.04 | **22.69** |
| side_flips_schmitt_per_player_min | 37.12 | 36.19 | **36.65** |
| side_flips_speed_ge3_per_player_min | 30.67 | 29.14 | **29.90** |
| side_flips_speed_lt3_per_player_min | 10.30 | 9.29 | **9.80** |
| speed_oscillation_pct | 4.79 | 4.83 | **4.81** |
| turn_rate_mean_deg_per_s | 99.65 | 98.55 | **99.10** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.06 | 0.06 | **0.06** |
| any.depth_mean_m | 0.04 | 0.04 | **0.04** |
| any.events_per_min | 0.03 | 0.03 | **0.03** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.05 | 0.05 | **0.05** |
| any.ticks_per_min | 0.05 | 0.05 | **0.05** |
| correction_vel_corrected_p50_mps | 0.34 | 0.32 | **0.33** |
| correction_vel_corrected_p99_mps | 12.16 | 12.44 | **12.30** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 12.47 | 12.65 | **12.56** |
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
| teammate.depth_max_m | 0.04 | 0.02 | **0.03** |
| teammate.depth_mean_m | 0.03 | 0.01 | **0.02** |
| teammate.events_per_min | 0.02 | 0.02 | **0.02** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.02 | 0.02 | **0.02** |
| teammate.ticks_per_min | 0.02 | 0.02 | **0.02** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 5.50 | 5.50 | **5.50** |
| depth.mean_cm | 17.69 | 17.69 | **17.69** |
| depth.restart_onset_episodes_per_10min | 0.33 | 0.33 | **0.33** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.50 | 0.50 | **0.50** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 28.39 | 28.40 | **28.39** |
| dual_chaser_pct_of_loose | 12.82 | 12.01 | **12.42** |
| dual_chaser_ticks_per_min | 234.9 | 219.7 | **227.3** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.17 | 0.12 | **0.14** |
| max_simultaneous_chasers | 3.58 | 3.42 | **3.50** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 1.50 | 3.08 | **2.29** |
| headers_clear | 0.08 | 0.83 | **0.46** |
| headers_pass | 0.33 | 0.50 | **0.42** |
| headers_shot | 1.08 | 1.75 | **1.42** |
| jumps_gk | 4.50 | 3.33 | **3.92** |
| jumps_outfield | 5.50 | 6.67 | **6.08** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 21.10 | 15.53 | 31-46 |
| width_m | 19.47 | 16.75 | 35-48 |
| stretch_m | 10.56 | 8.31 | 7-16 |
| nearest_mate_mean_m | 12.16 | 9.96 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.62 | 5.42 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 semi_pro vs semi_pro (10 min x 12 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 12 --seed-base 1 --minutes 10 --home-difficulty semi_pro --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `58897e314b24122b` | |
| 2 | `329adc9a9a74cf75` | |
| 3 | `02b554874b688499` | |
| 4 | `f5885993bbd1c55c` | |
| 5 | `6cf97ea4c9ba1fba` | |
| 6 | `7406aa7eff495173` | |
| 7 | `492cd776174928e7` | |
| 8 | `67ac9c5f587910b7` | |
| 9 | `b3a8fc69311e907f` | |
| 10 | `baf355da47ef0271` | |
| 11 | `cd74f7be1d349379` | |
| 12 | `8a26658a45bd08aa` | |

Match meta (mean over seeds): goals_total = 4.42, open_play_minutes = 10.00, open_play_pct_of_ticks = 95.00, shots_total = 26.25, ticks_simulated = 37915.2

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.75 | 0.50 | **0.62** |
| goals | 1.83 | 2.58 | **2.21** |
| offsides | 0.33 | 0.83 | **0.58** |
| passes_completed_pct | 85.63 | 86.11 | **85.87** |
| possession_pct | 49.37 | 50.63 | **50** |
| shots | 13.33 | 12.92 | **13.12** |
| shots_on_target | 5.92 | 6.17 | **6.04** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 13.33 | 12.92 | **13.12** |
| goals_per_shot | 0.13 | 0.20 | **0.16** |
| mean_distance_m | 11.72 | 12.08 | **11.90** |
| outside_box_pct | 51.55 | 57.61 | **54.58** |
| penalties | 0 | 0.17 | **0.08** |
| per_10min | 13.33 | 12.91 | **13.12** |
| sot_pct | 43.51 | 47.97 | **45.74** |
| xg | 2.51 | 2.48 | **2.49** |
| xg_per_10min | 2.51 | 2.48 | **2.49** |
| xg_per_shot | 0.19 | 0.19 | **0.19** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 162.9 | 172.5 | **167.7** |
| clearances_per_10min | 1.58 | 1.08 | **1.33** |
| completion.ground_pct | 90.20 | 91.22 | **90.71** |
| completion.lofted_pct | 52.96 | 53.25 | **53.10** |
| completion.switch_pct | 35.95 | 29 | **32.48** |
| completion.through_pct | 81.57 | 78.99 | **80.28** |
| completion_pct | 85.83 | 85.92 | **85.88** |
| forward_share_pct | 55.81 | 51.24 | **53.53** |
| ground_share_pct | 58.07 | 62.60 | **60.34** |
| intercepted_pct | 12.99 | 12.46 | **12.72** |
| lofted_share_pct | 3.15 | 3.15 | **3.15** |
| mean_length_m | 13.00 | 12.86 | **12.93** |
| restart_passes_per_10min | 8.41 | 7.66 | **8.04** |
| switch_share_pct | 1.58 | 1.65 | **1.61** |
| through_share_pct | 38.78 | 34.25 | **36.51** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 20.83 | 20.24 | **20.54** |
| interceptions_per_10min | 21.08 | 20.91 | **20.99** |
| tackle_attempts_per_10min | 18.08 | 20.41 | **19.24** |
| tackle_success_pct | 54.28 | 52.15 | **53.21** |
| tackles_won_per_10min | 9.75 | 10.66 | **10.21** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.38 | 0.38 | **0.38** |
| closing_down_median_s | 0.09 | 0.08 | **0.09** |
| closing_down_unpressed_pct | 49.54 | 44.73 | **47.13** |
| pressure_share_pct | 30.17 | 34.86 | **32.51** |
| receptions_per_10min | 188.6 | 181.4 | **185.0** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 4.99 | 5.15 | **5.07** |
| goals_within_10s_per_10min | 0.42 | 0.42 | **0.42** |
| high_turnovers_won_per_10min | 7.25 | 8.75 | **8.00** |
| shot_pct_of_high_turnovers | 38.80 | 16.93 | **27.86** |
| shots_within_10s_per_10min | 2.58 | 1.67 | **2.12** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.17 | **0.25** |
| blue_cards | 0.08 | 0 | **0.04** |
| fouls | 0.75 | 0.50 | **0.62** |
| fouls.challenge_per_10min | 0.67 | 0.42 | **0.54** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.08 | **0.04** |
| fouls.impeding_per_10min | 0.08 | 0 | **0.04** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.75 | 0.50 | **0.62** |
| fouls_per_yellow | NaN | 1 | **1** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0.17 | **0.08** |
| penalties_conceded | 0.17 | 0 | **0.08** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0.08 | **0.04** |
| yellow_cards_per_10min | 0 | 0.08 | **0.04** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 13.83 | 12.66 | **13.25** |
| controlled_player_episodes_per_10min | 49.49 | 49.57 | **49.53** |
| episodes_per_10min | 76.73 | 76.73 | **76.73** |
| initiated_per_10min | 38.74 | 37.99 | **38.36** |
| off_ball_episodes_per_10min | 50.23 | 50.23 | **50.23** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 45.92 | 49.58 | **47.75** |
| catches | 2.75 | 2.75 | **2.75** |
| claims_non_save | 0.25 | 0.50 | **0.38** |
| dive.count | 5.75 | 4.50 | **5.12** |
| dive.down_max_ticks | 38.58 | 32.92 | **35.75** |
| dive.down_mean_ticks | 22.89 | 22.60 | **22.75** |
| dive.duration_max_ticks | 53.83 | 47.58 | **50.71** |
| dive.duration_mean_ticks | 33.68 | 32.89 | **33.29** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 18.15 | 7.43 | **12.79** |
| dive.live_ball_down.airborne_ticks_per_10min | 55.47 | 51.16 | **53.32** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 64.72 | 55.83 | **60.27** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 1.33 | **0.66** |
| dive.live_ball_down.redive_ticks_per_10min | 1.08 | 0 | **0.54** |
| dive.live_ball_down.scramble_ticks_per_10min | 8.25 | 6.42 | **7.33** |
| dive.live_ball_down_ticks | 74.08 | 63.58 | **68.83** |
| dive.live_ball_down_ticks_per_10min | 74.05 | 63.57 | **68.81** |
| dive.per_10min | 5.75 | 4.50 | **5.12** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 68.16 | 67.01 | **67.59** |
| excursion_mean_s | 0.04 | 0.23 | **0.13** |
| excursions_gt1s_per_10min | 0 | 0.08 | **0.04** |
| gathers | 3 | 3.25 | **3.12** |
| goals_conceded | 2.58 | 1.83 | **2.21** |
| goals_conceded_gk_gt3m_off_line | 1.67 | 1.17 | **1.42** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.79 | 1.61 | **1.70** |
| hands.hold_mean_s | 1.53 | 1.13 | **1.33** |
| hands.holds | 2.83 | 3 | **2.92** |
| line_dist_at_conceded_shot_mean_m | 2.47 | 2.08 | **2.27** |
| line_dist_max_m | 5.25 | 5.61 | **5.43** |
| line_dist_mean_m | 3.08 | 3.10 | **3.09** |
| parries | 2.67 | 2.17 | **2.42** |
| parry_central_rest_pct | 6.94 | 0 | **3.47** |
| pct_outside_6yd | 0.01 | 0.04 | **0.02** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.17 | 0 | **0.08** |
| rush_count | 0.33 | 0.50 | **0.42** |
| rush_per_10min | 0.33 | 0.50 | **0.42** |
| saves | 6.08 | 5.25 | **5.67** |
| tips_over | 0.67 | 0.33 | **0.50** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.63 | 9.06 | **8.85** |
| attacking.anchor_dist_m.forward | 11.80 | 11.48 | **11.64** |
| attacking.anchor_dist_m.goalkeeper | 1.10 | 1.10 | **1.10** |
| attacking.anchor_dist_m.midfielder | 15.74 | 15.92 | **15.83** |
| attacking.anchor_dist_shape_m.defender | 4.70 | 4.58 | **4.64** |
| attacking.anchor_dist_shape_m.forward | 9.03 | 8.70 | **8.87** |
| attacking.anchor_dist_shape_m.midfielder | 9.66 | 9.41 | **9.53** |
| attacking.bbox_area_m2 | 388.9 | 402.5 | **395.7** |
| attacking.bbox_depth_m | 20.88 | 21.09 | **20.99** |
| attacking.bbox_width_m | 18.40 | 18.81 | **18.60** |
| attacking.length_m | 20.88 | 21.09 | **20.99** |
| attacking.nearest_mate_mean_m | 11.75 | 11.95 | **11.85** |
| attacking.nearest_mate_p10_m | 5.31 | 5.45 | **5.38** |
| attacking.pct_of_open_play | 48.74 | 51.26 | **50** |
| attacking.stretch_m | 10.27 | 10.39 | **10.33** |
| attacking.width_m | 18.40 | 18.81 | **18.60** |
| defending.anchor_dist_m.defender | 7.89 | 8.19 | **8.04** |
| defending.anchor_dist_m.forward | 15.66 | 15.26 | **15.46** |
| defending.anchor_dist_m.goalkeeper | 1.35 | 1.32 | **1.34** |
| defending.anchor_dist_m.midfielder | 14.86 | 13.83 | **14.34** |
| defending.anchor_dist_shape_m.defender | 7.61 | 7.70 | **7.65** |
| defending.anchor_dist_shape_m.forward | 8.87 | 8.98 | **8.93** |
| defending.anchor_dist_shape_m.midfielder | 8.56 | 7.76 | **8.16** |
| defending.bbox_area_m2 | 264.5 | 264.6 | **264.5** |
| defending.bbox_depth_m | 16.00 | 15.76 | **15.88** |
| defending.bbox_width_m | 16.20 | 16.49 | **16.35** |
| defending.length_m | 16.00 | 15.76 | **15.88** |
| defending.line_x_std_m | 4.58 | 4.55 | **4.57** |
| defending.line_x_variance_m2 | 31.62 | 30.66 | **31.14** |
| defending.nearest_mate_mean_m | 9.83 | 9.84 | **9.84** |
| defending.nearest_mate_p10_m | 5.07 | 5.05 | **5.06** |
| defending.pct_of_open_play | 51.26 | 48.74 | **50** |
| defending.pct_outfield_behind_ball | 60.48 | 62.30 | **61.39** |
| defending.stretch_m | 8.32 | 8.33 | **8.33** |
| defending.swarm2_pct | 0.02 | 0.11 | **0.06** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.20 | 16.49 | **16.35** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 34.41 | 33.07 | **33.74** |
| counterpress_pct | 40.70 | 44.08 | **42.39** |
| forward_recovery_speed_mps_0_5s | 6.16 | 6.22 | **6.19** |
| forward_sprint_share_0_5s | 54.46 | 55.30 | **54.88** |
| forward_sprint_share_0_5s_7mps | 42.85 | 43.22 | **43.03** |
| forwards_staying_high_mean | 0.84 | 0.82 | **0.83** |
| in_shape_at_turnover_pct | 40.58 | 35.38 | **37.98** |
| mid_recovery_speed_mps_0_5s | 6.28 | 6.34 | **6.31** |
| mid_sprint_share_0_5s | 56.81 | 57.57 | **57.19** |
| mid_sprint_share_0_5s_7mps | 44.62 | 45.77 | **45.20** |
| outfield_stamina_end_permille | 990.6 | 992 | **991.3** |
| pct_outfield_behind_ball_at_3s | 61.61 | 59.40 | **60.50** |
| pct_outfield_behind_ball_at_6s | 62.57 | 60.17 | **61.37** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 12.93 | 13.62 | **13.28** |
| time_to_shape_s | 1.17 | 1.31 | **1.24** |
| time_to_shape_static_capped_pct | 0.74 | 0 | **0.37** |
| time_to_shape_static_excluded_pct | 31.37 | 29.24 | **30.31** |
| time_to_shape_static_s | 1.11 | 1.37 | **1.24** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 23.50 | 24.28 | **23.89** |
| cluster_pct | 1.39 | 1.52 | **1.46** |
| depth_m | 20.75 | 20.95 | **20.85** |
| forward_options_mean | 0.26 | 0.24 | **0.25** |
| nearest_option_dist_m | 12.99 | 13.07 | **13.03** |
| open_options_mean | 1.31 | 1.41 | **1.36** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 59.65 | 62.14 | **60.89** |
| passes_completed_tracked | 136.2 | 144.3 | **140.3** |
| release_pass_completed_pct | 57.38 | 64.23 | **60.81** |
| releases_per_10min | 26.33 | 27.49 | **26.91** |
| run_abandon_per_10min | 0 | 0.08 | **0.04** |
| runs_in_behind_per_10min | 7.75 | 6.66 | **7.21** |
| ticks_with_le1_option_pct | 53.01 | 48.33 | **50.67** |
| width_m | 18.63 | 19.21 | **18.92** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.50 | 11.47 | **11.49** |
| accel_gt10_pct | 42.84 | 42.37 | **42.61** |
| accel_mean_mps2 | 11.44 | 11.42 | **11.43** |
| class_time_pct.0 | 11.78 | 12.08 | **11.93** |
| class_time_pct.1 | 8.30 | 7.79 | **8.04** |
| class_time_pct.2 | 60.97 | 60.69 | **60.83** |
| class_time_pct.3 | 18.95 | 19.44 | **19.20** |
| dspeed_max_mps_per_tick | 6.54 | 6.62 | **6.58** |
| heading_change_p95_deg_per_tick_gt3mps | 4.35 | 4.40 | **4.37** |
| heading_change_pct.0_10 | 98.20 | 98.21 | **98.20** |
| heading_change_pct.10_45 | 1.80 | 1.78 | **1.79** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 11.21 | 10.94 | **11.07** |
| lateral_accel_mean_mps2 | 7.57 | 7.61 | **7.59** |
| reversals_per_player_min | 0.02 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 91.93 | 87.96 | **89.94** |
| side_flips_by_class.0_share_pct | 41.46 | 41.26 | **41.36** |
| side_flips_by_class.1_per_player_min | 22.37 | 23.74 | **23.06** |
| side_flips_by_class.1_share_pct | 7.19 | 7.22 | **7.21** |
| side_flips_by_class.2_per_player_min | 18.41 | 18.05 | **18.23** |
| side_flips_by_class.2_share_pct | 43.14 | 42.50 | **42.82** |
| side_flips_by_class.3_per_player_min | 11.24 | 11.97 | **11.60** |
| side_flips_by_class.3_share_pct | 8.20 | 9.02 | **8.61** |
| side_flips_cause.desired_per_player_min | 12.07 | 11.64 | **11.86** |
| side_flips_cause.filter_per_player_min | 11.63 | 11.70 | **11.66** |
| side_flips_cause.limiter_per_player_min | 0.90 | 0.87 | **0.88** |
| side_flips_cause.sampler_per_player_min | 1.45 | 1.56 | **1.51** |
| side_flips_per_player_min | 26.05 | 25.77 | **25.91** |
| side_flips_schmitt_per_player_min | 38.92 | 38.83 | **38.88** |
| side_flips_speed_ge3_per_player_min | 33.95 | 33.67 | **33.81** |
| side_flips_speed_lt3_per_player_min | 11.34 | 11.13 | **11.24** |
| speed_oscillation_pct | 4.88 | 4.92 | **4.90** |
| turn_rate_mean_deg_per_s | 99.96 | 99.54 | **99.75** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.00 | 0.00 | **0.00** |
| any.events_per_min | 0.02 | 0.02 | **0.02** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.01 | 0.01 | **0.01** |
| any.ticks_per_min | 0.06 | 0.06 | **0.06** |
| correction_vel_corrected_p50_mps | 0.42 | 0.45 | **0.44** |
| correction_vel_corrected_p99_mps | 12.43 | 12.57 | **12.50** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 12.96 | 12.77 | **12.87** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.04 | 0.04 | **0.04** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.02 | 0.02 | **0.02** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.05 | 0.05 | **0.05** |
| teammate.depth_max_m | 0.02 | 0 | **0.01** |
| teammate.depth_mean_m | 0.02 | 0 | **0.01** |
| teammate.events_per_min | 0.01 | 0 | **0.00** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.01 | 0 | **0.00** |
| teammate.ticks_per_min | 0.01 | 0 | **0.00** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 3 | 3 | **3** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 1.83 | 1.83 | **1.83** |
| depth.mean_cm | 3.62 | 3.62 | **3.62** |
| depth.onset_closing_speed_mean_mps | 5.74 | 5.74 | **5.74** |
| depth.onset_closing_speed_shallow_mean_mps | 5.74 | 5.74 | **5.74** |
| depth.restart_onset_episodes_per_10min | 0.08 | 0.08 | **0.08** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.08 | 0.08 | **0.08** |
| depth.ticks_gt5cm_per_10min | 0.08 | 0.08 | **0.08** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 30.21 | 29.79 | **30.00** |
| dual_chaser_pct_of_loose | 14.15 | 14.78 | **14.46** |
| dual_chaser_ticks_per_min | 259.3 | 270.8 | **265.1** |
| engagers3_pct_of_carrier_ticks | 0 | 0.00 | **0.00** |
| engagers3_ticks_per_min | 0 | 0.04 | **0.02** |
| mark_steal_per_defender_min | 0.09 | 0.11 | **0.10** |
| max_simultaneous_chasers | 3.58 | 3.83 | **3.71** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 2.67 | 4.08 | **3.38** |
| headers_clear | 0.75 | 1.42 | **1.08** |
| headers_pass | 0.08 | 0.33 | **0.21** |
| headers_shot | 1.83 | 2.33 | **2.08** |
| jumps_gk | 5.08 | 5.08 | **5.08** |
| jumps_outfield | 7.67 | 8 | **7.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.99 | 15.88 | 31-46 |
| width_m | 18.60 | 16.35 | 35-48 |
| stretch_m | 10.33 | 8.33 | 7-16 |
| nearest_mate_mean_m | 11.85 | 9.84 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.38 | 5.06 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs professional (10 min x 12 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 12 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `0e61731c775694e5` | |
| 2 | `1c764d7d0b6d9fb6` | |
| 3 | `a594acae64b839f9` | |
| 4 | `dd00842fdd5469c0` | |
| 5 | `42b9182b6b4065e7` | |
| 6 | `72365f1d72300b8b` | |
| 7 | `85fc5f8d5e76b815` | |
| 8 | `76a7ba6d22ece1f2` | |
| 9 | `3ee89a6adbc660bc` | |
| 10 | `77f9edea7259bef1` | |
| 11 | `8efe1fe1a042e699` | |
| 12 | `dcc82b0f091cdd94` | |

Match meta (mean over seeds): goals_total = 9, open_play_minutes = 10, open_play_pct_of_ticks = 91.37, shots_total = 33.50, ticks_simulated = 39411.5

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.50 | 0.50 | **0.50** |
| goals | 3.58 | 5.42 | **4.50** |
| offsides | 0.25 | 0.75 | **0.50** |
| passes_completed_pct | 85.75 | 86.62 | **86.19** |
| possession_pct | 48.81 | 51.19 | **50.00** |
| shots | 14.67 | 18.83 | **16.75** |
| shots_on_target | 7.58 | 9.83 | **8.71** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 14.67 | 18.83 | **16.75** |
| goals_per_shot | 0.24 | 0.30 | **0.27** |
| mean_distance_m | 12.52 | 12.35 | **12.44** |
| outside_box_pct | 67.66 | 60.83 | **64.25** |
| penalties | 0.08 | 0 | **0.04** |
| per_10min | 14.67 | 18.83 | **16.75** |
| sot_pct | 49.10 | 52.66 | **50.88** |
| xg | 2.38 | 3.04 | **2.71** |
| xg_per_10min | 2.38 | 3.04 | **2.71** |
| xg_per_shot | 0.16 | 0.16 | **0.16** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 171.9 | 171.2 | **171.5** |
| clearances_per_10min | 1.83 | 1.42 | **1.62** |
| completion.ground_pct | 93.90 | 93.79 | **93.85** |
| completion.lofted_pct | 54.65 | 37.70 | **46.18** |
| completion.switch_pct | 33.72 | 29.58 | **31.65** |
| completion.through_pct | 78.73 | 79.14 | **78.94** |
| completion_pct | 85.69 | 86.44 | **86.06** |
| forward_share_pct | 59.29 | 57.83 | **58.56** |
| ground_share_pct | 50.37 | 53.60 | **51.99** |
| intercepted_pct | 13.16 | 11.84 | **12.50** |
| lofted_share_pct | 2.39 | 2.26 | **2.32** |
| mean_length_m | 13.30 | 13.15 | **13.23** |
| restart_passes_per_10min | 11.42 | 9.67 | **10.54** |
| switch_share_pct | 2.64 | 3.10 | **2.87** |
| through_share_pct | 47.24 | 44.14 | **45.69** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 19.50 | 22 | **20.75** |
| interceptions_per_10min | 20.17 | 22.50 | **21.33** |
| tackle_attempts_per_10min | 21.08 | 21.08 | **21.08** |
| tackle_success_pct | 61.19 | 61.66 | **61.43** |
| tackles_won_per_10min | 12.92 | 13.08 | **13** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.36 | 0.33 | **0.34** |
| closing_down_median_s | 0.07 | 0.05 | **0.06** |
| closing_down_unpressed_pct | 47.22 | 47.68 | **47.45** |
| pressure_share_pct | 28.00 | 28.21 | **28.10** |
| receptions_per_10min | 196.3 | 194 | **195.2** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 13.34 | 16.26 | **14.80** |
| goals_within_10s_per_10min | 0.83 | 1.58 | **1.21** |
| high_turnovers_won_per_10min | 7.17 | 10.33 | **8.75** |
| shot_pct_of_high_turnovers | 44.98 | 44.58 | **44.78** |
| shots_within_10s_per_10min | 3.25 | 4.33 | **3.79** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.08 | 0.33 | **0.21** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.50 | 0.50 | **0.50** |
| fouls.challenge_per_10min | 0.50 | 0.42 | **0.46** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0.08 | **0.04** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.50 | 0.50 | **0.50** |
| fouls_per_yellow | 1.33 | NaN | **1.33** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.08 | 0 | **0.04** |
| penalties_conceded | 0 | 0.08 | **0.04** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.25 | 0 | **0.12** |
| yellow_cards_per_10min | 0.25 | 0 | **0.12** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 13.83 | 14.83 | **14.33** |
| controlled_player_episodes_per_10min | 51.58 | 50.92 | **51.25** |
| episodes_per_10min | 76.17 | 76.17 | **76.17** |
| initiated_per_10min | 38.67 | 37.50 | **38.08** |
| off_ball_episodes_per_10min | 47.50 | 47.50 | **47.50** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 43.32 | 51.88 | **47.60** |
| catches | 3.33 | 3.58 | **3.46** |
| claims_non_save | 0.83 | 0.50 | **0.67** |
| dive.count | 8.33 | 6.75 | **7.54** |
| dive.down_max_ticks | 36.83 | 39 | **37.92** |
| dive.down_mean_ticks | 20.83 | 22.73 | **21.78** |
| dive.duration_max_ticks | 51.33 | 59.33 | **55.33** |
| dive.duration_mean_ticks | 29.85 | 35.65 | **32.75** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.25 | **0.12** |
| dive.in_goal_scored_pct | 20.34 | 13.55 | **16.94** |
| dive.live_ball_down.airborne_ticks_per_10min | 79.25 | 70.58 | **74.92** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 99.33 | 78 | **88.67** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 12.42 | 9.75 | **11.08** |
| dive.live_ball_down_ticks | 111.8 | 87.75 | **99.75** |
| dive.live_ball_down_ticks_per_10min | 111.8 | 87.75 | **99.75** |
| dive.per_10min | 8.33 | 6.75 | **7.54** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 59.01 | 71.60 | **65.31** |
| excursion_mean_s | 0.14 | 0.13 | **0.13** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 4.17 | 4.08 | **4.12** |
| goals_conceded | 5.42 | 3.58 | **4.50** |
| goals_conceded_gk_gt3m_off_line | 4.08 | 3.08 | **3.58** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.55 | 1.66 | **1.60** |
| hands.hold_mean_s | 1.22 | 1.32 | **1.27** |
| hands.holds | 3.67 | 3.92 | **3.79** |
| line_dist_at_conceded_shot_mean_m | 3.17 | 3.24 | **3.21** |
| line_dist_max_m | 5.25 | 5.20 | **5.23** |
| line_dist_mean_m | 3.09 | 3.11 | **3.10** |
| parries | 2.75 | 1.83 | **2.29** |
| parry_central_rest_pct | 0 | 4.17 | **2.08** |
| pct_outside_6yd | 0.02 | 0.02 | **0.02** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.25 | 0.42 | **0.33** |
| rush_per_10min | 0.25 | 0.42 | **0.33** |
| saves | 7.25 | 5.83 | **6.54** |
| tips_over | 1.17 | 0.42 | **0.79** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 7.97 | 8.59 | **8.28** |
| attacking.anchor_dist_m.forward | 11.96 | 11.59 | **11.77** |
| attacking.anchor_dist_m.goalkeeper | 1.13 | 1.10 | **1.11** |
| attacking.anchor_dist_m.midfielder | 13.71 | 14.61 | **14.16** |
| attacking.anchor_dist_shape_m.defender | 4.78 | 4.74 | **4.76** |
| attacking.anchor_dist_shape_m.forward | 8.88 | 8.87 | **8.87** |
| attacking.anchor_dist_shape_m.midfielder | 8.09 | 8.98 | **8.53** |
| attacking.bbox_area_m2 | 375.0 | 383.6 | **379.3** |
| attacking.bbox_depth_m | 19.89 | 20.27 | **20.08** |
| attacking.bbox_width_m | 18.54 | 18.63 | **18.59** |
| attacking.length_m | 19.89 | 20.27 | **20.08** |
| attacking.nearest_mate_mean_m | 11.54 | 11.65 | **11.60** |
| attacking.nearest_mate_p10_m | 5.35 | 5.28 | **5.32** |
| attacking.pct_of_open_play | 49.73 | 50.27 | **50** |
| attacking.stretch_m | 9.99 | 10.14 | **10.06** |
| attacking.width_m | 18.54 | 18.63 | **18.59** |
| defending.anchor_dist_m.defender | 7.63 | 8.06 | **7.85** |
| defending.anchor_dist_m.forward | 14.46 | 13.78 | **14.12** |
| defending.anchor_dist_m.goalkeeper | 1.32 | 1.29 | **1.30** |
| defending.anchor_dist_m.midfielder | 12.99 | 13.14 | **13.06** |
| defending.anchor_dist_shape_m.defender | 7.26 | 7.36 | **7.31** |
| defending.anchor_dist_shape_m.forward | 8.97 | 9.02 | **8.99** |
| defending.anchor_dist_shape_m.midfielder | 7.36 | 7.73 | **7.55** |
| defending.bbox_area_m2 | 275.0 | 283.8 | **279.4** |
| defending.bbox_depth_m | 16.24 | 16.29 | **16.27** |
| defending.bbox_width_m | 16.56 | 17.07 | **16.81** |
| defending.length_m | 16.24 | 16.29 | **16.27** |
| defending.line_x_std_m | 4.76 | 4.87 | **4.82** |
| defending.line_x_variance_m2 | 32.68 | 34.07 | **33.37** |
| defending.nearest_mate_mean_m | 10.02 | 10.21 | **10.11** |
| defending.nearest_mate_p10_m | 5.17 | 5.34 | **5.26** |
| defending.pct_of_open_play | 50.27 | 49.73 | **50** |
| defending.pct_outfield_behind_ball | 60.75 | 64.03 | **62.39** |
| defending.stretch_m | 8.47 | 8.60 | **8.54** |
| defending.swarm2_pct | 0.11 | 0.12 | **0.11** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.56 | 17.07 | **16.81** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 39.33 | 36.92 | **38.12** |
| counterpress_pct | 42.36 | 45.66 | **44.01** |
| forward_recovery_speed_mps_0_5s | 6.06 | 6.15 | **6.11** |
| forward_sprint_share_0_5s | 52.57 | 53.39 | **52.98** |
| forward_sprint_share_0_5s_7mps | 41.61 | 42.70 | **42.15** |
| forwards_staying_high_mean | 0.87 | 0.93 | **0.90** |
| in_shape_at_turnover_pct | 39.36 | 42.79 | **41.08** |
| mid_recovery_speed_mps_0_5s | 6.38 | 6.40 | **6.39** |
| mid_sprint_share_0_5s | 58.40 | 58.12 | **58.26** |
| mid_sprint_share_0_5s_7mps | 46.67 | 47.04 | **46.85** |
| outfield_stamina_end_permille | 988.8 | 990.1 | **989.4** |
| pct_outfield_behind_ball_at_3s | 58.20 | 59.57 | **58.89** |
| pct_outfield_behind_ball_at_6s | 59.73 | 56.84 | **58.29** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 15.00 | 14.05 | **14.53** |
| time_to_shape_s | 1.23 | 1.07 | **1.15** |
| time_to_shape_static_capped_pct | 0.35 | 0 | **0.17** |
| time_to_shape_static_excluded_pct | 33.28 | 30.10 | **31.69** |
| time_to_shape_static_s | 1.05 | 0.92 | **0.99** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.88 | 22.89 | **22.38** |
| cluster_pct | 1.13 | 1.34 | **1.23** |
| depth_m | 19.93 | 20.07 | **20.00** |
| forward_options_mean | 0.29 | 0.25 | **0.27** |
| nearest_option_dist_m | 12.64 | 12.92 | **12.78** |
| open_options_mean | 1.45 | 1.43 | **1.44** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 63.30 | 63.19 | **63.24** |
| passes_completed_tracked | 143.3 | 144.6 | **144.0** |
| release_pass_completed_pct | 56.52 | 61.13 | **58.83** |
| releases_per_10min | 38.92 | 38.42 | **38.67** |
| run_abandon_per_10min | 0.17 | 0 | **0.08** |
| runs_in_behind_per_10min | 7.08 | 5.58 | **6.33** |
| ticks_with_le1_option_pct | 46.83 | 47.63 | **47.23** |
| width_m | 18.97 | 18.94 | **18.95** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.49 | 11.56 | **11.52** |
| accel_gt10_pct | 42.69 | 42.66 | **42.67** |
| accel_mean_mps2 | 11.41 | 11.48 | **11.45** |
| class_time_pct.0 | 12.22 | 12.38 | **12.30** |
| class_time_pct.1 | 7.63 | 7.22 | **7.42** |
| class_time_pct.2 | 61.68 | 61.94 | **61.81** |
| class_time_pct.3 | 18.47 | 18.46 | **18.47** |
| dspeed_max_mps_per_tick | 6.44 | 6.21 | **6.32** |
| heading_change_p95_deg_per_tick_gt3mps | 4.32 | 4.36 | **4.34** |
| heading_change_pct.0_10 | 98.27 | 98.27 | **98.27** |
| heading_change_pct.10_45 | 1.73 | 1.72 | **1.72** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 11.18 | 11.02 | **11.10** |
| lateral_accel_mean_mps2 | 7.48 | 7.62 | **7.55** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 91.85 | 88.17 | **90.01** |
| side_flips_by_class.0_share_pct | 43.29 | 42.64 | **42.96** |
| side_flips_by_class.1_per_player_min | 22.28 | 24.27 | **23.28** |
| side_flips_by_class.1_share_pct | 6.56 | 6.87 | **6.72** |
| side_flips_by_class.2_per_player_min | 17.69 | 17.08 | **17.38** |
| side_flips_by_class.2_share_pct | 42.23 | 41.75 | **41.99** |
| side_flips_by_class.3_per_player_min | 11.09 | 11.99 | **11.54** |
| side_flips_by_class.3_share_pct | 7.92 | 8.74 | **8.33** |
| side_flips_cause.desired_per_player_min | 12.35 | 11.63 | **11.99** |
| side_flips_cause.filter_per_player_min | 11.19 | 11.57 | **11.38** |
| side_flips_cause.limiter_per_player_min | 0.83 | 0.88 | **0.85** |
| side_flips_cause.sampler_per_player_min | 1.50 | 1.39 | **1.44** |
| side_flips_per_player_min | 25.86 | 25.46 | **25.66** |
| side_flips_schmitt_per_player_min | 38.60 | 38.75 | **38.67** |
| side_flips_speed_ge3_per_player_min | 33.27 | 32.40 | **32.84** |
| side_flips_speed_lt3_per_player_min | 11.37 | 11.68 | **11.53** |
| speed_oscillation_pct | 4.83 | 4.86 | **4.85** |
| turn_rate_mean_deg_per_s | 97.81 | 98.13 | **97.97** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.06 | 0.06 | **0.06** |
| any.depth_mean_m | 0.04 | 0.04 | **0.04** |
| any.events_per_min | 0.03 | 0.03 | **0.03** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.04 | 0.04 | **0.04** |
| any.ticks_per_min | 0.08 | 0.08 | **0.08** |
| correction_vel_corrected_p50_mps | 0.47 | 0.47 | **0.47** |
| correction_vel_corrected_p99_mps | 12.84 | 12.89 | **12.87** |
| correction_vel_corrected_pct | 0.07 | 0.07 | **0.07** |
| correction_vel_max_mps | 13.56 | 13.43 | **13.50** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.05 | 0.05 | **0.05** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.01 | 0.01 | **0.01** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.04 | 0.04 | **0.04** |
| teammate.depth_max_m | 0.02 | 0.04 | **0.03** |
| teammate.depth_mean_m | 0.01 | 0.03 | **0.02** |
| teammate.events_per_min | 0.01 | 0.02 | **0.01** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.02 | 0.03 | **0.02** |
| teammate.ticks_per_min | 0.02 | 0.03 | **0.02** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 5 | 5 | **5** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 5.58 | 5.58 | **5.58** |
| depth.mean_cm | 12.77 | 12.77 | **12.77** |
| depth.onset_closing_speed_mean_mps | 6.06 | 6.06 | **6.06** |
| depth.onset_closing_speed_shallow_mean_mps | 6.06 | 6.06 | **6.06** |
| depth.restart_onset_episodes_per_10min | 0.25 | 0.25 | **0.25** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.25 | 0.25 | **0.25** |
| depth.ticks_gt5cm_per_10min | 0.42 | 0.42 | **0.42** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 31.31 | 32.23 | **31.77** |
| dual_chaser_pct_of_loose | 15.25 | 15.21 | **15.23** |
| dual_chaser_ticks_per_min | 293.5 | 293.0 | **293.2** |
| engagers3_pct_of_carrier_ticks | 0 | 0.00 | **0.00** |
| engagers3_ticks_per_min | 0 | 0.03 | **0.02** |
| mark_steal_per_defender_min | 0.08 | 0.12 | **0.10** |
| max_simultaneous_chasers | 3.58 | 3.67 | **3.62** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 1.67 | 2.08 | **1.88** |
| headers_clear | 0.25 | 0.50 | **0.38** |
| headers_pass | 0.17 | 0.25 | **0.21** |
| headers_shot | 1.25 | 1.33 | **1.29** |
| jumps_gk | 6.75 | 5.75 | **6.25** |
| jumps_outfield | 5.92 | 5.50 | **5.71** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.08 | 16.27 | 31-46 |
| width_m | 18.59 | 16.81 | 35-48 |
| stretch_m | 10.06 | 8.54 | 7-16 |
| nearest_mate_mean_m | 11.60 | 10.11 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.32 | 5.26 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 world_class vs world_class (10 min x 12 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 12 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `06044bc887cc9d01` | |
| 2 | `6464bf354c5f5bb0` | |
| 3 | `edde7ad8c12def51` | |
| 4 | `e241d9d3f9fe68e5` | |
| 5 | `cd00d760ccd2e4f1` | |
| 6 | `c2edc9e6ba806c1f` | |
| 7 | `1d574ad5ff022f14` | |
| 8 | `3e8a917c00207d56` | |
| 9 | `fbd4bf281c41804d` | |
| 10 | `f686df8f32ae4c4c` | |
| 11 | `31a7a259b107c719` | |
| 12 | `2f63c5e9001cefd3` | |

Match meta (mean over seeds): goals_total = 7.17, open_play_minutes = 10.00, open_play_pct_of_ticks = 92.76, shots_total = 27.17, ticks_simulated = 38843.5

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.08 | 1.25 | **1.17** |
| goals | 3.08 | 4.08 | **3.58** |
| offsides | 0.50 | 0.08 | **0.29** |
| passes_completed_pct | 85.46 | 86.57 | **86.01** |
| possession_pct | 49.63 | 50.37 | **50.00** |
| shots | 11.25 | 15.92 | **13.58** |
| shots_on_target | 6.08 | 9.33 | **7.71** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 11.25 | 15.92 | **13.58** |
| goals_per_shot | 0.28 | 0.25 | **0.27** |
| mean_distance_m | 12.65 | 13.09 | **12.87** |
| outside_box_pct | 63.43 | 68.05 | **65.74** |
| penalties | 0 | 0 | **0** |
| per_10min | 11.24 | 15.91 | **13.58** |
| sot_pct | 58.32 | 58.31 | **58.32** |
| xg | 1.80 | 2.40 | **2.10** |
| xg_per_10min | 1.80 | 2.40 | **2.10** |
| xg_per_shot | 0.16 | 0.15 | **0.15** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 186.2 | 177.9 | **182.1** |
| clearances_per_10min | 1.67 | 1.25 | **1.46** |
| completion.ground_pct | 93.59 | 94.24 | **93.92** |
| completion.lofted_pct | 46.01 | 46.82 | **46.42** |
| completion.switch_pct | 36.50 | 29.69 | **33.10** |
| completion.through_pct | 78.39 | 79.10 | **78.74** |
| completion_pct | 85.28 | 86.70 | **85.99** |
| forward_share_pct | 57.76 | 55.13 | **56.45** |
| ground_share_pct | 49.95 | 52.39 | **51.17** |
| intercepted_pct | 12.81 | 11.84 | **12.32** |
| lofted_share_pct | 2.23 | 1.37 | **1.80** |
| mean_length_m | 13.15 | 12.99 | **13.07** |
| restart_passes_per_10min | 11.50 | 8.24 | **9.87** |
| switch_share_pct | 3.58 | 3.18 | **3.38** |
| through_share_pct | 47.83 | 46.24 | **47.03** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 20.57 | 22.57 | **21.57** |
| interceptions_per_10min | 21.07 | 23.82 | **22.45** |
| tackle_attempts_per_10min | 29.48 | 32.73 | **31.11** |
| tackle_success_pct | 66.17 | 64.42 | **65.30** |
| tackles_won_per_10min | 19.57 | 20.91 | **20.24** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.39 | 0.36 | **0.38** |
| closing_down_median_s | 0.06 | 0.06 | **0.06** |
| closing_down_unpressed_pct | 48.45 | 45.17 | **46.81** |
| pressure_share_pct | 27.56 | 28.17 | **27.86** |
| receptions_per_10min | 206.1 | 210.3 | **208.2** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 12.17 | 12.24 | **12.21** |
| goals_within_10s_per_10min | 1.00 | 1.33 | **1.17** |
| high_turnovers_won_per_10min | 9.83 | 10.41 | **10.12** |
| shot_pct_of_high_turnovers | 36.19 | 38.88 | **37.54** |
| shots_within_10s_per_10min | 3.41 | 4.25 | **3.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.75 | 0.67 | **0.71** |
| blue_cards | 0 | 0.08 | **0.04** |
| fouls | 1.08 | 1.25 | **1.17** |
| fouls.challenge_per_10min | 0.83 | 1.25 | **1.04** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.08 | 0 | **0.04** |
| fouls.impeding_per_10min | 0.17 | 0 | **0.08** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.08 | 1.25 | **1.17** |
| fouls_per_yellow | 1 | NaN | **1** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.08 | 0 | **0.04** |
| yellow_cards_per_10min | 0.08 | 0 | **0.04** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 21.74 | 19.99 | **20.87** |
| controlled_player_episodes_per_10min | 75.46 | 76.46 | **75.96** |
| episodes_per_10min | 114.2 | 114.2 | **114.2** |
| initiated_per_10min | 53.56 | 60.64 | **57.10** |
| off_ball_episodes_per_10min | 72.46 | 72.46 | **72.46** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 54.43 | 48.99 | **51.71** |
| catches | 3.58 | 2.50 | **3.04** |
| claims_non_save | 0.42 | 0.42 | **0.42** |
| dive.count | 6.67 | 5.67 | **6.17** |
| dive.down_max_ticks | 33.50 | 36.50 | **35** |
| dive.down_mean_ticks | 20.67 | 22.34 | **21.51** |
| dive.duration_max_ticks | 46.08 | 53 | **49.54** |
| dive.duration_mean_ticks | 27.57 | 31.80 | **29.68** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 13.73 | 16.13 | **14.93** |
| dive.live_ball_down.airborne_ticks_per_10min | 69.55 | 64.06 | **66.80** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 76.88 | 69.64 | **73.26** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 18.24 | 11.75 | **14.99** |
| dive.live_ball_down_ticks | 95.17 | 81.42 | **88.29** |
| dive.live_ball_down_ticks_per_10min | 95.12 | 81.38 | **88.25** |
| dive.per_10min | 6.66 | 5.66 | **6.16** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 57.95 | 65.00 | **61.47** |
| excursion_mean_s | 0.16 | 0.23 | **0.20** |
| excursions_gt1s_per_10min | 0.08 | 0 | **0.04** |
| gathers | 4 | 2.92 | **3.46** |
| goals_conceded | 4.08 | 3.08 | **3.58** |
| goals_conceded_gk_gt3m_off_line | 3.50 | 2.50 | **3** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.77 | 1.44 | **1.61** |
| hands.hold_mean_s | 1.32 | 1.28 | **1.30** |
| hands.holds | 3.75 | 2.58 | **3.17** |
| line_dist_at_conceded_shot_mean_m | 3.52 | 3.36 | **3.44** |
| line_dist_max_m | 5.60 | 5.67 | **5.64** |
| line_dist_mean_m | 3.10 | 3.12 | **3.11** |
| parries | 3.08 | 2.33 | **2.71** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.05 | 0.06 | **0.05** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.17 | 0.17 | **0.17** |
| rush_count | 0.75 | 1 | **0.88** |
| rush_per_10min | 0.75 | 1.00 | **0.87** |
| saves | 6.92 | 4.92 | **5.92** |
| tips_over | 0.25 | 0.08 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 7.91 | 8.15 | **8.03** |
| attacking.anchor_dist_m.forward | 11.66 | 11.99 | **11.82** |
| attacking.anchor_dist_m.goalkeeper | 1.15 | 1.12 | **1.13** |
| attacking.anchor_dist_m.midfielder | 14.30 | 13.98 | **14.14** |
| attacking.anchor_dist_shape_m.defender | 5.16 | 5.06 | **5.11** |
| attacking.anchor_dist_shape_m.forward | 9.12 | 9.29 | **9.21** |
| attacking.anchor_dist_shape_m.midfielder | 9.55 | 8.84 | **9.20** |
| attacking.bbox_area_m2 | 365.5 | 362.4 | **363.9** |
| attacking.bbox_depth_m | 19.45 | 19.32 | **19.39** |
| attacking.bbox_width_m | 18.30 | 18.23 | **18.27** |
| attacking.length_m | 19.45 | 19.32 | **19.39** |
| attacking.nearest_mate_mean_m | 11.25 | 11.22 | **11.24** |
| attacking.nearest_mate_p10_m | 4.81 | 4.70 | **4.76** |
| attacking.pct_of_open_play | 50.34 | 49.66 | **50** |
| attacking.stretch_m | 9.82 | 9.76 | **9.79** |
| attacking.width_m | 18.30 | 18.23 | **18.27** |
| defending.anchor_dist_m.defender | 7.65 | 7.74 | **7.69** |
| defending.anchor_dist_m.forward | 13.73 | 13.39 | **13.56** |
| defending.anchor_dist_m.goalkeeper | 1.32 | 1.31 | **1.31** |
| defending.anchor_dist_m.midfielder | 13.44 | 12.40 | **12.92** |
| defending.anchor_dist_shape_m.defender | 7.47 | 7.45 | **7.46** |
| defending.anchor_dist_shape_m.forward | 9.43 | 9.23 | **9.33** |
| defending.anchor_dist_shape_m.midfielder | 8.63 | 7.56 | **8.09** |
| defending.bbox_area_m2 | 271.1 | 281.6 | **276.3** |
| defending.bbox_depth_m | 15.93 | 16.35 | **16.14** |
| defending.bbox_width_m | 16.29 | 16.46 | **16.37** |
| defending.length_m | 15.93 | 16.35 | **16.14** |
| defending.line_x_std_m | 4.75 | 4.81 | **4.78** |
| defending.line_x_variance_m2 | 32.83 | 33.41 | **33.12** |
| defending.nearest_mate_mean_m | 9.73 | 9.98 | **9.85** |
| defending.nearest_mate_p10_m | 4.18 | 4.29 | **4.23** |
| defending.pct_of_open_play | 49.66 | 50.34 | **50** |
| defending.pct_outfield_behind_ball | 62.72 | 66.06 | **64.39** |
| defending.stretch_m | 8.34 | 8.49 | **8.41** |
| defending.swarm2_pct | 1.42 | 1.10 | **1.26** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.29 | 16.46 | **16.37** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 43.98 | 41.06 | **42.52** |
| counterpress_pct | 48.42 | 50.95 | **49.69** |
| forward_recovery_speed_mps_0_5s | 6.24 | 6.16 | **6.20** |
| forward_sprint_share_0_5s | 54.77 | 53.52 | **54.14** |
| forward_sprint_share_0_5s_7mps | 44.04 | 42.63 | **43.33** |
| forwards_staying_high_mean | 0.87 | 0.86 | **0.86** |
| in_shape_at_turnover_pct | 43.65 | 45.88 | **44.77** |
| mid_recovery_speed_mps_0_5s | 6.40 | 6.30 | **6.35** |
| mid_sprint_share_0_5s | 58.69 | 56.58 | **57.64** |
| mid_sprint_share_0_5s_7mps | 47.52 | 46.16 | **46.84** |
| outfield_stamina_end_permille | 986.7 | 989.4 | **988.1** |
| pct_outfield_behind_ball_at_3s | 58.49 | 63.25 | **60.87** |
| pct_outfield_behind_ball_at_6s | 63.12 | 62.69 | **62.91** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 15.30 | 14.63 | **14.96** |
| time_to_shape_s | 0.97 | 0.95 | **0.96** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 31.88 | 29.46 | **30.67** |
| time_to_shape_static_s | 0.83 | 0.77 | **0.80** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.25 | 21.83 | **21.54** |
| cluster_pct | 1.54 | 2.16 | **1.85** |
| depth_m | 19.77 | 19.55 | **19.66** |
| forward_options_mean | 0.33 | 0.25 | **0.29** |
| nearest_option_dist_m | 12.89 | 12.84 | **12.86** |
| open_options_mean | 1.43 | 1.39 | **1.41** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 61.75 | 64.87 | **63.31** |
| passes_completed_tracked | 155.2 | 151.8 | **153.5** |
| release_pass_completed_pct | 56.38 | 56.93 | **56.65** |
| releases_per_10min | 47.14 | 43.23 | **45.19** |
| run_abandon_per_10min | 0.08 | 0.17 | **0.12** |
| runs_in_behind_per_10min | 6.58 | 5.58 | **6.08** |
| ticks_with_le1_option_pct | 48.76 | 50.25 | **49.50** |
| width_m | 18.54 | 18.65 | **18.59** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.21 | 12.19 | **12.20** |
| accel_gt10_pct | 45.64 | 45.17 | **45.41** |
| accel_mean_mps2 | 12.11 | 12.10 | **12.10** |
| class_time_pct.0 | 12.60 | 12.42 | **12.51** |
| class_time_pct.1 | 8.72 | 8.47 | **8.59** |
| class_time_pct.2 | 60.50 | 60.51 | **60.51** |
| class_time_pct.3 | 18.18 | 18.60 | **18.39** |
| dspeed_max_mps_per_tick | 6.26 | 6.40 | **6.33** |
| heading_change_p95_deg_per_tick_gt3mps | 4.46 | 4.46 | **4.46** |
| heading_change_pct.0_10 | 98.18 | 98.16 | **98.17** |
| heading_change_pct.10_45 | 1.81 | 1.83 | **1.82** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 13.47 | 13.01 | **13.24** |
| lateral_accel_mean_mps2 | 8.00 | 8.01 | **8.01** |
| reversals_per_player_min | 0.01 | 0.02 | **0.02** |
| side_flips_by_class.0_per_player_min | 103.5 | 96.27 | **99.86** |
| side_flips_by_class.0_share_pct | 43.21 | 40.80 | **42.01** |
| side_flips_by_class.1_per_player_min | 27.79 | 29.11 | **28.45** |
| side_flips_by_class.1_share_pct | 8.05 | 8.44 | **8.25** |
| side_flips_by_class.2_per_player_min | 20.03 | 20.13 | **20.08** |
| side_flips_by_class.2_share_pct | 40.23 | 41.64 | **40.94** |
| side_flips_by_class.3_per_player_min | 14.11 | 14.37 | **14.24** |
| side_flips_by_class.3_share_pct | 8.51 | 9.11 | **8.81** |
| side_flips_cause.desired_per_player_min | 13.91 | 12.57 | **13.24** |
| side_flips_cause.filter_per_player_min | 12.88 | 13.28 | **13.08** |
| side_flips_cause.limiter_per_player_min | 1.27 | 1.35 | **1.31** |
| side_flips_cause.sampler_per_player_min | 2.08 | 2.08 | **2.08** |
| side_flips_per_player_min | 30.14 | 29.27 | **29.71** |
| side_flips_schmitt_per_player_min | 41.42 | 41.37 | **41.39** |
| side_flips_speed_ge3_per_player_min | 38.80 | 37.47 | **38.13** |
| side_flips_speed_lt3_per_player_min | 12.87 | 13.03 | **12.95** |
| speed_oscillation_pct | 4.93 | 5.02 | **4.98** |
| turn_rate_mean_deg_per_s | 103.4 | 102.8 | **103.1** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.04 | 0.04 | **0.04** |
| any.depth_mean_m | 0.03 | 0.03 | **0.03** |
| any.events_per_min | 0.07 | 0.07 | **0.07** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.02 | 0.02 | **0.02** |
| any.ticks_per_min | 0.11 | 0.11 | **0.11** |
| correction_vel_corrected_p50_mps | 0.37 | 0.37 | **0.37** |
| correction_vel_corrected_p99_mps | 12.53 | 12.64 | **12.58** |
| correction_vel_corrected_pct | 0.10 | 0.09 | **0.10** |
| correction_vel_max_mps | 13.28 | 13.13 | **13.21** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.06 | 0.06 | **0.06** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.04 | 0.04 | **0.04** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.06 | 0.06 | **0.06** |
| teammate.depth_max_m | 0.04 | 0.02 | **0.03** |
| teammate.depth_mean_m | 0.04 | 0.02 | **0.03** |
| teammate.events_per_min | 0.02 | 0.02 | **0.02** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.02 | 0.01 | **0.01** |
| teammate.ticks_per_min | 0.02 | 0.03 | **0.02** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 2.67 | 2.67 | **2.67** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 3.88 | 3.88 | **3.88** |
| depth.mean_cm | 7.05 | 7.05 | **7.05** |
| depth.onset_closing_speed_mean_mps | 4.12 | 4.12 | **4.12** |
| depth.onset_closing_speed_shallow_mean_mps | 4.12 | 4.12 | **4.12** |
| depth.restart_onset_episodes_per_10min | 0.25 | 0.25 | **0.25** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.25 | 0.25 | **0.25** |
| depth.ticks_gt5cm_per_10min | 0.25 | 0.25 | **0.25** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 32.95 | 31.97 | **32.46** |
| dual_chaser_pct_of_loose | 17.41 | 17.41 | **17.41** |
| dual_chaser_ticks_per_min | 347.9 | 347.8 | **347.9** |
| engagers3_pct_of_carrier_ticks | 0.04 | 0.03 | **0.03** |
| engagers3_ticks_per_min | 0.31 | 0.21 | **0.26** |
| mark_steal_per_defender_min | 0.06 | 0.10 | **0.08** |
| max_simultaneous_chasers | 4.25 | 4.08 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 1.67 | 2 | **1.83** |
| headers_clear | 0.58 | 0.58 | **0.58** |
| headers_pass | 0.25 | 0.17 | **0.21** |
| headers_shot | 0.83 | 1.25 | **1.04** |
| jumps_gk | 4.33 | 4.25 | **4.29** |
| jumps_outfield | 3.75 | 4.25 | **4** |
| max_airborne_outfield | 1 | 0.92 | **0.96** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.39 | 16.14 | 31-46 |
| width_m | 18.27 | 16.37 | 35-48 |
| stretch_m | 9.79 | 8.41 | 7-16 |
| nearest_mate_mean_m | 11.24 | 9.85 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.76 | 4.23 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 legendary vs legendary (10 min x 12 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 12 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `bb75414f50d488e1` | |
| 2 | `a4e7983b354c87f5` | |
| 3 | `4f224b1707c4426d` | |
| 4 | `2b85a5751453b5d9` | |
| 5 | `a44f55c3e7527a08` | |
| 6 | `e34df3ea8bf93455` | |
| 7 | `3a280918e0ff6ef2` | |
| 8 | `c1d0b53e09c9f3c9` | |
| 9 | `e44884cbbc4fd42a` | |
| 10 | `ad57608069a6f68e` | |
| 11 | `c27a951c6fe1d770` | |
| 12 | `de6ed1204d4b52ab` | |

Match meta (mean over seeds): goals_total = 8, open_play_minutes = 10.00, open_play_pct_of_ticks = 92.30, shots_total = 26.67, ticks_simulated = 39025.4

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.67 | 1.67 | **1.67** |
| goals | 3.42 | 4.58 | **4** |
| offsides | 0.83 | 0.67 | **0.75** |
| passes_completed_pct | 87.34 | 87.52 | **87.43** |
| possession_pct | 49.94 | 50.06 | **50** |
| shots | 11.83 | 14.83 | **13.33** |
| shots_on_target | 7.42 | 10.25 | **8.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 11.83 | 14.83 | **13.33** |
| goals_per_shot | 0.28 | 0.31 | **0.29** |
| mean_distance_m | 12.92 | 13.24 | **13.08** |
| outside_box_pct | 64.34 | 70.57 | **67.46** |
| penalties | 0.17 | 0 | **0.08** |
| per_10min | 11.83 | 14.83 | **13.33** |
| sot_pct | 61.47 | 69.31 | **65.39** |
| xg | 1.83 | 2.13 | **1.98** |
| xg_per_10min | 1.83 | 2.13 | **1.98** |
| xg_per_shot | 0.15 | 0.14 | **0.15** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 190.0 | 185.5 | **187.7** |
| clearances_per_10min | 1.67 | 1.17 | **1.42** |
| completion.ground_pct | 96.00 | 95.33 | **95.67** |
| completion.lofted_pct | 51.32 | 55.45 | **53.39** |
| completion.switch_pct | 36.46 | 42.32 | **39.39** |
| completion.through_pct | 79.18 | 80.68 | **79.93** |
| completion_pct | 87.18 | 87.88 | **87.53** |
| forward_share_pct | 55.95 | 55.69 | **55.82** |
| ground_share_pct | 51.38 | 52.22 | **51.80** |
| intercepted_pct | 10.84 | 10.28 | **10.56** |
| lofted_share_pct | 2.14 | 1.54 | **1.84** |
| mean_length_m | 13.23 | 12.92 | **13.07** |
| restart_passes_per_10min | 9.91 | 8.75 | **9.33** |
| switch_share_pct | 4.10 | 3.14 | **3.62** |
| through_share_pct | 46.48 | 46.24 | **46.36** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 18.50 | 19.91 | **19.20** |
| interceptions_per_10min | 18.91 | 20.58 | **19.75** |
| tackle_attempts_per_10min | 37.07 | 38.41 | **37.74** |
| tackle_success_pct | 63.58 | 66.29 | **64.93** |
| tackles_won_per_10min | 23.49 | 25.49 | **24.49** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.33 | **0.32** |
| closing_down_median_s | 0.05 | 0.07 | **0.06** |
| closing_down_unpressed_pct | 47.66 | 47.31 | **47.49** |
| pressure_share_pct | 28.60 | 29.60 | **29.10** |
| receptions_per_10min | 213.7 | 215.8 | **214.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 6.91 | 9.69 | **8.30** |
| goals_within_10s_per_10min | 0.67 | 1.00 | **0.83** |
| high_turnovers_won_per_10min | 9.00 | 9.66 | **9.33** |
| shot_pct_of_high_turnovers | 32.00 | 39.95 | **35.98** |
| shots_within_10s_per_10min | 2.58 | 3.83 | **3.21** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.42 | 1.58 | **1.50** |
| blue_cards | 0 | 0.08 | **0.04** |
| fouls | 1.67 | 1.67 | **1.67** |
| fouls.challenge_per_10min | 1.00 | 1.50 | **1.25** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.58 | 0.17 | **0.37** |
| fouls.impeding_per_10min | 0.08 | 0 | **0.04** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.67 | 1.67 | **1.67** |
| fouls_per_yellow | 2 | 4 | **3** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.17 | 0 | **0.08** |
| penalties_conceded | 0 | 0.17 | **0.08** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.08 | 0.08 | **0.08** |
| yellow_cards_per_10min | 0.08 | 0.08 | **0.08** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 23.66 | 21.00 | **22.33** |
| controlled_player_episodes_per_10min | 86.40 | 84.40 | **85.40** |
| episodes_per_10min | 124.8 | 124.8 | **124.8** |
| initiated_per_10min | 59.49 | 65.32 | **62.40** |
| off_ball_episodes_per_10min | 80.15 | 80.15 | **80.15** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 46.51 | 58.67 | **52.59** |
| catches | 3.17 | 2.58 | **2.88** |
| claims_non_save | 0.75 | 0.83 | **0.79** |
| dive.count | 8.50 | 6.58 | **7.54** |
| dive.down_max_ticks | 36.25 | 39 | **37.62** |
| dive.down_mean_ticks | 20.24 | 23.42 | **21.83** |
| dive.duration_max_ticks | 50.92 | 58.50 | **54.71** |
| dive.duration_mean_ticks | 29.66 | 33.97 | **31.81** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.08 | 0 | **0.04** |
| dive.in_goal_scored_pct | 12.16 | 14.62 | **13.39** |
| dive.live_ball_down.airborne_ticks_per_10min | 94.14 | 80.48 | **87.31** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 105.8 | 86.39 | **96.10** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 17.16 | 13.16 | **15.16** |
| dive.live_ball_down_ticks | 123 | 99.58 | **111.3** |
| dive.live_ball_down_ticks_per_10min | 123.0 | 99.56 | **111.3** |
| dive.per_10min | 8.50 | 6.58 | **7.54** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 60.50 | 68.08 | **64.29** |
| excursion_mean_s | 0.07 | 0.26 | **0.17** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 3.92 | 3.42 | **3.67** |
| goals_conceded | 4.58 | 3.42 | **4** |
| goals_conceded_gk_gt3m_off_line | 4 | 3 | **3.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.62 | 1.68 | **1.65** |
| hands.hold_mean_s | 1.36 | 1.44 | **1.40** |
| hands.holds | 3.50 | 2.83 | **3.17** |
| line_dist_at_conceded_shot_mean_m | 3.35 | 3.47 | **3.41** |
| line_dist_max_m | 5.34 | 5.42 | **5.38** |
| line_dist_mean_m | 3.10 | 3.11 | **3.11** |
| parries | 3.25 | 1.92 | **2.58** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.01 | 0.07 | **0.04** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.33 | 0.92 | **0.62** |
| rush_per_10min | 0.33 | 0.92 | **0.62** |
| saves | 6.83 | 4.67 | **5.75** |
| tips_over | 0.42 | 0.17 | **0.29** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 7.63 | 7.95 | **7.79** |
| attacking.anchor_dist_m.forward | 11.96 | 12.09 | **12.03** |
| attacking.anchor_dist_m.goalkeeper | 1.13 | 1.13 | **1.13** |
| attacking.anchor_dist_m.midfielder | 14.12 | 13.90 | **14.01** |
| attacking.anchor_dist_shape_m.defender | 5.09 | 5.23 | **5.16** |
| attacking.anchor_dist_shape_m.forward | 9.53 | 9.64 | **9.58** |
| attacking.anchor_dist_shape_m.midfielder | 9.50 | 9.19 | **9.35** |
| attacking.bbox_area_m2 | 356.0 | 349.4 | **352.7** |
| attacking.bbox_depth_m | 19.14 | 18.99 | **19.06** |
| attacking.bbox_width_m | 18.18 | 17.92 | **18.05** |
| attacking.length_m | 19.14 | 18.99 | **19.06** |
| attacking.nearest_mate_mean_m | 11.07 | 11.00 | **11.03** |
| attacking.nearest_mate_p10_m | 4.72 | 4.52 | **4.62** |
| attacking.pct_of_open_play | 50.39 | 49.61 | **50** |
| attacking.stretch_m | 9.73 | 9.65 | **9.69** |
| attacking.width_m | 18.18 | 17.92 | **18.05** |
| defending.anchor_dist_m.defender | 7.70 | 7.83 | **7.76** |
| defending.anchor_dist_m.forward | 13.62 | 13.35 | **13.48** |
| defending.anchor_dist_m.goalkeeper | 1.32 | 1.30 | **1.31** |
| defending.anchor_dist_m.midfielder | 13.15 | 12.52 | **12.83** |
| defending.anchor_dist_shape_m.defender | 7.51 | 7.54 | **7.52** |
| defending.anchor_dist_shape_m.forward | 9.66 | 9.60 | **9.63** |
| defending.anchor_dist_shape_m.midfielder | 8.80 | 8.21 | **8.50** |
| defending.bbox_area_m2 | 264.6 | 265.8 | **265.2** |
| defending.bbox_depth_m | 15.90 | 15.92 | **15.91** |
| defending.bbox_width_m | 15.92 | 16.00 | **15.96** |
| defending.length_m | 15.90 | 15.92 | **15.91** |
| defending.line_x_std_m | 4.83 | 4.75 | **4.79** |
| defending.line_x_variance_m2 | 33.81 | 32.39 | **33.10** |
| defending.nearest_mate_mean_m | 9.54 | 9.62 | **9.58** |
| defending.nearest_mate_p10_m | 3.67 | 3.72 | **3.69** |
| defending.pct_of_open_play | 49.61 | 50.39 | **50** |
| defending.pct_outfield_behind_ball | 63.20 | 66.01 | **64.60** |
| defending.stretch_m | 8.27 | 8.29 | **8.28** |
| defending.swarm2_pct | 2.08 | 2.48 | **2.28** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.92 | 16.00 | **15.96** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 42.99 | 42.16 | **42.57** |
| counterpress_pct | 50.60 | 50.69 | **50.64** |
| forward_recovery_speed_mps_0_5s | 6.14 | 6.25 | **6.20** |
| forward_sprint_share_0_5s | 52.84 | 55.05 | **53.95** |
| forward_sprint_share_0_5s_7mps | 42.13 | 44.62 | **43.38** |
| forwards_staying_high_mean | 0.83 | 0.87 | **0.85** |
| in_shape_at_turnover_pct | 45.26 | 49.93 | **47.59** |
| mid_recovery_speed_mps_0_5s | 6.32 | 6.31 | **6.31** |
| mid_sprint_share_0_5s | 57.20 | 56.66 | **56.93** |
| mid_sprint_share_0_5s_7mps | 46.59 | 46.19 | **46.39** |
| outfield_stamina_end_permille | 987.9 | 981.9 | **984.9** |
| pct_outfield_behind_ball_at_3s | 60.12 | 63.28 | **61.70** |
| pct_outfield_behind_ball_at_6s | 60.39 | 61.74 | **61.06** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 15.47 | 16.18 | **15.82** |
| time_to_shape_s | 0.94 | 0.85 | **0.89** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 32.51 | 30.01 | **31.26** |
| time_to_shape_static_s | 0.77 | 0.65 | **0.71** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.35 | 20.52 | **20.44** |
| cluster_pct | 2.33 | 2.37 | **2.35** |
| depth_m | 19.34 | 19.17 | **19.25** |
| forward_options_mean | 0.34 | 0.30 | **0.32** |
| nearest_option_dist_m | 12.87 | 12.80 | **12.84** |
| open_options_mean | 1.37 | 1.35 | **1.36** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 62.50 | 64.08 | **63.29** |
| passes_completed_tracked | 161.4 | 159.4 | **160.4** |
| release_pass_completed_pct | 57.49 | 60.73 | **59.11** |
| releases_per_10min | 46.57 | 45.41 | **45.99** |
| run_abandon_per_10min | 0 | 0.17 | **0.08** |
| runs_in_behind_per_10min | 5.58 | 5.58 | **5.58** |
| ticks_with_le1_option_pct | 52.71 | 53.10 | **52.91** |
| width_m | 18.44 | 18.12 | **18.28** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.56 | 12.63 | **12.60** |
| accel_gt10_pct | 47.05 | 46.99 | **47.02** |
| accel_mean_mps2 | 12.45 | 12.52 | **12.49** |
| class_time_pct.0 | 12.74 | 12.51 | **12.62** |
| class_time_pct.1 | 9.48 | 9.45 | **9.46** |
| class_time_pct.2 | 59.63 | 60.03 | **59.83** |
| class_time_pct.3 | 18.15 | 18.01 | **18.08** |
| dspeed_max_mps_per_tick | 6.20 | 6.27 | **6.24** |
| heading_change_p95_deg_per_tick_gt3mps | 4.51 | 4.54 | **4.53** |
| heading_change_pct.0_10 | 98.08 | 98.07 | **98.07** |
| heading_change_pct.10_45 | 1.91 | 1.92 | **1.92** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 14.08 | 14.05 | **14.06** |
| lateral_accel_mean_mps2 | 8.26 | 8.37 | **8.32** |
| reversals_per_player_min | 0.02 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 101.0 | 103.0 | **102.0** |
| side_flips_by_class.0_share_pct | 41.18 | 41.18 | **41.18** |
| side_flips_by_class.1_per_player_min | 28.86 | 29.29 | **29.07** |
| side_flips_by_class.1_share_pct | 8.78 | 8.86 | **8.82** |
| side_flips_by_class.2_per_player_min | 21.55 | 21.42 | **21.48** |
| side_flips_by_class.2_share_pct | 41.13 | 41.10 | **41.11** |
| side_flips_by_class.3_per_player_min | 15.33 | 15.41 | **15.37** |
| side_flips_by_class.3_share_pct | 8.91 | 8.87 | **8.89** |
| side_flips_cause.desired_per_player_min | 13.85 | 13.53 | **13.69** |
| side_flips_cause.filter_per_player_min | 13.68 | 13.85 | **13.76** |
| side_flips_cause.limiter_per_player_min | 1.47 | 1.59 | **1.53** |
| side_flips_cause.sampler_per_player_min | 2.23 | 2.33 | **2.28** |
| side_flips_per_player_min | 31.23 | 31.29 | **31.26** |
| side_flips_schmitt_per_player_min | 43.50 | 43.26 | **43.38** |
| side_flips_speed_ge3_per_player_min | 39.81 | 39.95 | **39.88** |
| side_flips_speed_lt3_per_player_min | 14.23 | 14.02 | **14.13** |
| speed_oscillation_pct | 5.03 | 5.04 | **5.04** |
| turn_rate_mean_deg_per_s | 106.7 | 107.0 | **106.9** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.11 | 0.11 | **0.11** |
| any.depth_mean_m | 0.10 | 0.10 | **0.10** |
| any.events_per_min | 0.07 | 0.07 | **0.07** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.08 | 0.08 | **0.08** |
| any.ticks_per_min | 0.09 | 0.09 | **0.09** |
| correction_vel_corrected_p50_mps | 0.39 | 0.39 | **0.39** |
| correction_vel_corrected_p99_mps | 12.58 | 12.48 | **12.53** |
| correction_vel_corrected_pct | 0.11 | 0.11 | **0.11** |
| correction_vel_max_mps | 13.34 | 13.31 | **13.32** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.07 | 0.07 | **0.07** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.01 | 0.01 | **0.01** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.01 | 0.01 | **0.01** |
| teammate.depth_max_m | 0.07 | 0.06 | **0.06** |
| teammate.depth_mean_m | 0.07 | 0.04 | **0.06** |
| teammate.events_per_min | 0.04 | 0.02 | **0.03** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.04 | 0.04 | **0.04** |
| teammate.ticks_per_min | 0.04 | 0.04 | **0.04** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 11.02 | 11.02 | **11.02** |
| depth.mean_cm | 17.21 | 17.21 | **17.21** |
| depth.onset_closing_speed_mean_mps | 1.30 | 1.30 | **1.30** |
| depth.onset_closing_speed_shallow_mean_mps | 1.30 | 1.30 | **1.30** |
| depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.67 | 0.67 | **0.67** |
| depth.ticks_gt5cm_per_10min | 0.83 | 0.83 | **0.83** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 31.79 | 31.76 | **31.77** |
| dual_chaser_pct_of_loose | 17.84 | 18.05 | **17.94** |
| dual_chaser_ticks_per_min | 369.7 | 374.1 | **371.9** |
| engagers3_pct_of_carrier_ticks | 0.08 | 0.04 | **0.06** |
| engagers3_ticks_per_min | 0.58 | 0.34 | **0.46** |
| mark_steal_per_defender_min | 0.15 | 0.08 | **0.11** |
| max_simultaneous_chasers | 4.08 | 4 | **4.04** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 2.25 | 2.17 | **2.21** |
| headers_clear | 0.58 | 0.75 | **0.67** |
| headers_pass | 0.17 | 0.25 | **0.21** |
| headers_shot | 1.50 | 1.17 | **1.33** |
| jumps_gk | 6.42 | 5.08 | **5.75** |
| jumps_outfield | 5.50 | 4.33 | **4.92** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.06 | 15.91 | 31-46 |
| width_m | 18.05 | 15.96 | 35-48 |
| stretch_m | 9.69 | 8.28 | 7-16 |
| nearest_mate_mean_m | 11.03 | 9.58 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.62 | 3.69 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 11v11 amateur vs amateur (10 min x 12 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 12 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `d8eba6f02e8af08a` | |
| 2 | `7f42aef148df3f7d` | |
| 3 | `d7f16aee3cb6e168` | |
| 4 | `e617c5e4db83a282` | |
| 5 | `8d89f6fd87598b05` | |
| 6 | `84141fcea3a11818` | |
| 7 | `45072b3772a7418e` | |
| 8 | `64d80561c0e33492` | |
| 9 | `b257c3f14e2efe51` | |
| 10 | `bc5c708e335dd777` | |
| 11 | `a408266e41a966ed` | |
| 12 | `5bea32a0d889fcda` | |

Match meta (mean over seeds): goals_total = 2.08, open_play_minutes = 10.01, open_play_pct_of_ticks = 97.16, shots_total = 13.92, ticks_simulated = 37072.6

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.25 | 0.50 | **0.38** |
| goals | 1.08 | 1 | **1.04** |
| offsides | 0.08 | 0.17 | **0.12** |
| passes_completed_pct | 82.84 | 84.76 | **83.80** |
| possession_pct | 49.78 | 50.22 | **50** |
| shots | 7.25 | 6.67 | **6.96** |
| shots_on_target | 2.58 | 2.42 | **2.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 7.25 | 6.67 | **6.96** |
| goals_per_shot | 0.15 | 0.16 | **0.15** |
| mean_distance_m | 12.50 | 12.97 | **12.74** |
| outside_box_pct | 10.29 | 9.24 | **9.76** |
| penalties | 0.08 | 0 | **0.04** |
| per_10min | 7.25 | 6.66 | **6.95** |
| sot_pct | 34.98 | 36.98 | **35.98** |
| xg | 1.34 | 1.03 | **1.19** |
| xg_per_10min | 1.34 | 1.03 | **1.19** |
| xg_per_shot | 0.17 | 0.15 | **0.16** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 145.4 | 148.3 | **146.9** |
| clearances_per_10min | 0.75 | 0.67 | **0.71** |
| completion.ground_pct | 87.40 | 88.82 | **88.11** |
| completion.lofted_pct | 32.10 | 43.04 | **37.57** |
| completion.switch_pct | 75 | 21.43 | **48.21** |
| completion.through_pct | 78.56 | 80.02 | **79.29** |
| completion_pct | 83.32 | 85.09 | **84.21** |
| forward_share_pct | 65.81 | 64.71 | **65.26** |
| ground_share_pct | 70.33 | 68.04 | **69.18** |
| intercepted_pct | 15.18 | 14.03 | **14.61** |
| lofted_share_pct | 3.43 | 2.70 | **3.06** |
| mean_length_m | 15.08 | 14.98 | **15.03** |
| restart_passes_per_10min | 5.16 | 5.00 | **5.08** |
| switch_share_pct | 0.23 | 0.46 | **0.35** |
| through_share_pct | 26.25 | 29.27 | **27.76** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 17.24 | 19.16 | **18.20** |
| interceptions_per_10min | 20.74 | 22.15 | **21.45** |
| tackle_attempts_per_10min | 6.16 | 4.66 | **5.41** |
| tackle_success_pct | 87.54 | 82.94 | **85.24** |
| tackles_won_per_10min | 5.41 | 3.75 | **4.58** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.59 | 0.53 | **0.56** |
| closing_down_median_s | 0.23 | 0.20 | **0.22** |
| closing_down_unpressed_pct | 49.72 | 45.84 | **47.78** |
| pressure_share_pct | 31.10 | 33.36 | **32.23** |
| receptions_per_10min | 158.8 | 154.2 | **156.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 9.89 | 4.25 | **7.07** |
| goals_within_10s_per_10min | 0.67 | 0.25 | **0.46** |
| high_turnovers_won_per_10min | 6.58 | 5.25 | **5.91** |
| shot_pct_of_high_turnovers | 28.81 | 31.27 | **30.04** |
| shots_within_10s_per_10min | 2.17 | 1.58 | **1.87** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.25 | 0.08 | **0.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.25 | 0.50 | **0.38** |
| fouls.challenge_per_10min | 0.25 | 0.42 | **0.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0.08 | **0.04** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.25 | 0.50 | **0.37** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.08 | 0 | **0.04** |
| penalties_conceded | 0 | 0.08 | **0.04** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 12.24 | 9.49 | **10.87** |
| controlled_player_episodes_per_10min | 36.06 | 36.73 | **36.40** |
| episodes_per_10min | 64.63 | 64.63 | **64.63** |
| initiated_per_10min | 31.98 | 32.65 | **32.32** |
| off_ball_episodes_per_10min | 42.90 | 42.90 | **42.90** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 47.73 | 44.17 | **45.95** |
| catches | 1.17 | 0.83 | **1** |
| claims_non_save | 0.08 | 0.25 | **0.17** |
| dive.count | 1.67 | 1.83 | **1.75** |
| dive.down_max_ticks | 25.75 | 31.50 | **28.62** |
| dive.down_mean_ticks | 23.73 | 30.22 | **26.98** |
| dive.duration_max_ticks | 40.08 | 48.50 | **44.29** |
| dive.duration_mean_ticks | 38.06 | 47.31 | **42.69** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.17 | 0.33 | **0.25** |
| dive.in_goal_scored_pct | 8.33 | 2.78 | **5.56** |
| dive.live_ball_down.airborne_ticks_per_10min | 26.81 | 28.57 | **27.69** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 28.39 | 30.07 | **29.23** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 2.58 | 5.25 | **3.91** |
| dive.live_ball_down_ticks | 31 | 35.33 | **33.17** |
| dive.live_ball_down_ticks_per_10min | 30.98 | 35.32 | **33.15** |
| dive.per_10min | 1.67 | 1.83 | **1.75** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 77.67 | 93.11 | **85.39** |
| excursion_mean_s | 0.76 | 0.79 | **0.78** |
| excursions_gt1s_per_10min | 1.50 | 1.83 | **1.67** |
| gathers | 1.25 | 1.08 | **1.17** |
| goals_conceded | 1 | 1.08 | **1.04** |
| goals_conceded_gk_gt3m_off_line | 0.50 | 0.67 | **0.58** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.09 | 1.01 | **1.05** |
| hands.hold_mean_s | 1.32 | 1.35 | **1.33** |
| hands.holds | 1.25 | 1.08 | **1.17** |
| line_dist_at_conceded_shot_mean_m | 2.02 | 3.52 | **2.77** |
| line_dist_max_m | 7.83 | 7.40 | **7.62** |
| line_dist_mean_m | 4.52 | 4.58 | **4.55** |
| parries | 1.17 | 1.25 | **1.21** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.97 | 1.07 | **1.02** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 7.58 | 7.92 | **7.75** |
| rush_per_10min | 7.58 | 7.91 | **7.75** |
| saves | 2.33 | 2.08 | **2.21** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 21.27 | 22.71 | **21.99** |
| attacking.anchor_dist_m.forward | 23.37 | 22.46 | **22.91** |
| attacking.anchor_dist_m.goalkeeper | 2.17 | 2.21 | **2.19** |
| attacking.anchor_dist_m.midfielder | 16.82 | 17.33 | **17.07** |
| attacking.anchor_dist_shape_m.defender | 15.08 | 15.40 | **15.24** |
| attacking.anchor_dist_shape_m.forward | 16.09 | 15.54 | **15.82** |
| attacking.anchor_dist_shape_m.midfielder | 8.42 | 8.80 | **8.61** |
| attacking.bbox_area_m2 | 1983.0 | 1973.6 | **1978.3** |
| attacking.bbox_depth_m | 42.27 | 40.86 | **41.57** |
| attacking.bbox_width_m | 45.84 | 47.04 | **46.44** |
| attacking.length_m | 42.27 | 40.86 | **41.57** |
| attacking.nearest_mate_mean_m | 12.51 | 12.59 | **12.55** |
| attacking.nearest_mate_p10_m | 6.64 | 6.53 | **6.59** |
| attacking.pct_of_open_play | 49.80 | 50.20 | **50** |
| attacking.stretch_m | 19.66 | 19.67 | **19.67** |
| attacking.width_m | 45.84 | 47.04 | **46.44** |
| defending.anchor_dist_m.defender | 16.84 | 17.74 | **17.29** |
| defending.anchor_dist_m.forward | 30.67 | 29.06 | **29.86** |
| defending.anchor_dist_m.goalkeeper | 2.47 | 2.50 | **2.49** |
| defending.anchor_dist_m.midfielder | 19.02 | 18.81 | **18.91** |
| defending.anchor_dist_shape_m.defender | 16.10 | 16.06 | **16.08** |
| defending.anchor_dist_shape_m.forward | 19.20 | 18.46 | **18.83** |
| defending.anchor_dist_shape_m.midfielder | 8.23 | 8.56 | **8.39** |
| defending.bbox_area_m2 | 1270.7 | 1220.2 | **1245.5** |
| defending.bbox_depth_m | 34.22 | 33.01 | **33.62** |
| defending.bbox_width_m | 35.46 | 35.12 | **35.29** |
| defending.length_m | 34.22 | 33.01 | **33.62** |
| defending.line_x_std_m | 4.21 | 3.85 | **4.03** |
| defending.line_x_variance_m2 | 40.04 | 34.13 | **37.08** |
| defending.nearest_mate_mean_m | 9.93 | 9.68 | **9.81** |
| defending.nearest_mate_p10_m | 5.41 | 5.09 | **5.25** |
| defending.pct_of_open_play | 50.20 | 49.80 | **50** |
| defending.pct_outfield_behind_ball | 70.60 | 70.93 | **70.76** |
| defending.stretch_m | 15.53 | 15.17 | **15.35** |
| defending.swarm2_pct | 0.13 | 0.15 | **0.14** |
| defending.swarm3_pct | 0 | 0.01 | **0.00** |
| defending.width_m | 35.46 | 35.12 | **35.29** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 25.82 | 26.49 | **26.15** |
| counterpress_pct | 33.76 | 30.49 | **32.12** |
| forward_recovery_speed_mps_0_5s | 7.32 | 7.29 | **7.30** |
| forward_sprint_share_0_5s | 72.08 | 71.81 | **71.94** |
| forward_sprint_share_0_5s_7mps | 63.42 | 63.52 | **63.47** |
| forwards_staying_high_mean | 1.84 | 1.81 | **1.82** |
| in_shape_at_turnover_pct | 50.07 | 52.81 | **51.44** |
| mid_recovery_speed_mps_0_5s | 6.55 | 6.47 | **6.51** |
| mid_sprint_share_0_5s | 62.14 | 59.83 | **60.99** |
| mid_sprint_share_0_5s_7mps | 50.98 | 48.54 | **49.76** |
| outfield_stamina_end_permille | 940.4 | 940.8 | **940.6** |
| pct_outfield_behind_ball_at_3s | 69.90 | 68.14 | **69.02** |
| pct_outfield_behind_ball_at_6s | 73.36 | 72.73 | **73.05** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 5.76 | 7.52 | **6.64** |
| time_to_shape_s | 1.55 | 1.34 | **1.45** |
| time_to_shape_static_capped_pct | 0 | 0.40 | **0.20** |
| time_to_shape_static_excluded_pct | 15.51 | 15.74 | **15.62** |
| time_to_shape_static_s | 1.23 | 1.13 | **1.18** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 25.84 | 26.08 | **25.96** |
| cluster_pct | 2.72 | 2.31 | **2.52** |
| depth_m | 42.67 | 40.81 | **41.74** |
| forward_options_mean | 0.62 | 0.58 | **0.60** |
| nearest_option_dist_m | 13.45 | 13.60 | **13.53** |
| open_options_mean | 3.07 | 3.23 | **3.15** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 60.92 | 62.37 | **61.64** |
| passes_completed_tracked | 119.6 | 124.6 | **122.1** |
| release_pass_completed_pct | 21.74 | 33.75 | **27.74** |
| releases_per_10min | 8.74 | 9.58 | **9.16** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1.42 | 1.17 | **1.29** |
| ticks_with_le1_option_pct | 27.00 | 25.51 | **26.25** |
| width_m | 47.16 | 48.49 | **47.83** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.15 | 9.11 | **9.13** |
| accel_gt10_pct | 31.59 | 31.21 | **31.40** |
| accel_mean_mps2 | 9.14 | 9.09 | **9.12** |
| class_time_pct.0 | 5.21 | 5.28 | **5.25** |
| class_time_pct.1 | 3.93 | 3.88 | **3.90** |
| class_time_pct.2 | 68.99 | 69.98 | **69.49** |
| class_time_pct.3 | 21.86 | 20.85 | **21.36** |
| dspeed_max_mps_per_tick | 6.46 | 6.29 | **6.38** |
| heading_change_p95_deg_per_tick_gt3mps | 3.67 | 3.61 | **3.64** |
| heading_change_pct.0_10 | 98.80 | 98.85 | **98.83** |
| heading_change_pct.10_45 | 1.20 | 1.15 | **1.17** |
| heading_change_pct.45_90 | 0.00 | 0.00 | **0.00** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 4.49 | 4.51 | **4.50** |
| lateral_accel_mean_mps2 | 5.61 | 5.59 | **5.60** |
| reversals_per_player_min | 0.00 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 66.47 | 65.40 | **65.93** |
| side_flips_by_class.0_share_pct | 29.23 | 29.64 | **29.43** |
| side_flips_by_class.1_per_player_min | 19.58 | 20.04 | **19.81** |
| side_flips_by_class.1_share_pct | 6.48 | 6.71 | **6.59** |
| side_flips_by_class.2_per_player_min | 9.00 | 8.64 | **8.82** |
| side_flips_by_class.2_share_pct | 52.60 | 52.17 | **52.38** |
| side_flips_by_class.3_per_player_min | 6.33 | 6.40 | **6.36** |
| side_flips_by_class.3_share_pct | 11.70 | 11.48 | **11.59** |
| side_flips_cause.desired_per_player_min | 4.10 | 4.13 | **4.12** |
| side_flips_cause.filter_per_player_min | 6.80 | 6.54 | **6.67** |
| side_flips_cause.limiter_per_player_min | 0.30 | 0.32 | **0.31** |
| side_flips_cause.sampler_per_player_min | 0.63 | 0.63 | **0.63** |
| side_flips_per_player_min | 11.83 | 11.62 | **11.72** |
| side_flips_schmitt_per_player_min | 31.88 | 31.20 | **31.54** |
| side_flips_speed_ge3_per_player_min | 13.44 | 13.23 | **13.34** |
| side_flips_speed_lt3_per_player_min | 7.29 | 7.14 | **7.21** |
| speed_oscillation_pct | 3.41 | 3.47 | **3.44** |
| turn_rate_mean_deg_per_s | 74.97 | 73.68 | **74.32** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 0.02 | 0.02 | **0.02** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.02 | 0.02 | **0.02** |
| any.ticks_per_min | 0.03 | 0.03 | **0.03** |
| correction_vel_corrected_p50_mps | 0.34 | 0.35 | **0.35** |
| correction_vel_corrected_p99_mps | 12.27 | 12.39 | **12.33** |
| correction_vel_corrected_pct | 0.02 | 0.02 | **0.02** |
| correction_vel_max_mps | 12.27 | 12.39 | **12.33** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.01 | 0.01 | **0.01** |
| opponent.depth_max_m | 0 | 0 | **0** |
| opponent.depth_mean_m | 0 | 0 | **0** |
| opponent.events_per_min | 0 | 0 | **0** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0 | 0 | **0** |
| teammate.depth_max_m | 0 | 0.02 | **0.01** |
| teammate.depth_mean_m | 0 | 0.01 | **0.00** |
| teammate.events_per_min | 0 | 0.02 | **0.01** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.02 | **0.01** |
| teammate.ticks_per_min | 0 | 0.03 | **0.02** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 1.83 | 1.83 | **1.83** |
| depth.mean_cm | 11.41 | 11.41 | **11.41** |
| depth.restart_onset_episodes_per_10min | 0.25 | 0.25 | **0.25** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.17 | 0.17 | **0.17** |
| depth.ticks_gt5cm_per_10min | 0.25 | 0.25 | **0.25** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 34.32 | 35.21 | **34.76** |
| dual_chaser_pct_of_loose | 14.72 | 15.03 | **14.87** |
| dual_chaser_ticks_per_min | 252.3 | 257.4 | **254.8** |
| engagers3_pct_of_carrier_ticks | 0.04 | 0.06 | **0.05** |
| engagers3_ticks_per_min | 0.34 | 0.57 | **0.45** |
| mark_steal_per_defender_min | 0.19 | 0.16 | **0.17** |
| max_simultaneous_chasers | 4.08 | 4 | **4.04** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 2.42 | 2.42 | **2.42** |
| headers_clear | 0.25 | 0.58 | **0.42** |
| headers_pass | 1 | 0.75 | **0.88** |
| headers_shot | 1.17 | 1.08 | **1.12** |
| jumps_gk | 2.25 | 2.75 | **2.50** |
| jumps_outfield | 5.33 | 5.50 | **5.42** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.57 | 33.62 | 31-46 |
| width_m | 46.44 | 35.29 | 35-48 |
| stretch_m | 19.67 (outside) | 15.35 | 7-16 |
| nearest_mate_mean_m | 12.55 | 9.81 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.59 | 5.25 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 semi_pro vs semi_pro (10 min x 12 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 12 --seed-base 1 --minutes 10 --home-difficulty semi_pro --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `93a415cadb8c218a` | |
| 2 | `9c043010b7f5df91` | |
| 3 | `e53a016d59b306e0` | |
| 4 | `132d6e8f12b7a3f6` | |
| 5 | `acedcf323c43d56f` | |
| 6 | `aafadc2be8957f0d` | |
| 7 | `45b5cb3d59319656` | |
| 8 | `5f591386fe58063a` | |
| 9 | `18c470974435c06c` | |
| 10 | `b8515f8550f94297` | |
| 11 | `b8eb89425d41cc52` | |
| 12 | `d4348b6a64116974` | |

Match meta (mean over seeds): goals_total = 3.33, open_play_minutes = 10.00, open_play_pct_of_ticks = 96.24, shots_total = 14.08, ticks_simulated = 37427

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.42 | 1 | **0.71** |
| goals | 1.58 | 1.75 | **1.67** |
| offsides | 0.08 | 0.25 | **0.17** |
| passes_completed_pct | 84.92 | 84.79 | **84.86** |
| possession_pct | 48.88 | 51.12 | **50.00** |
| shots | 7.33 | 6.75 | **7.04** |
| shots_on_target | 4.25 | 3.25 | **3.75** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 7.33 | 6.75 | **7.04** |
| goals_per_shot | 0.23 | 0.25 | **0.24** |
| mean_distance_m | 9.15 | 9.87 | **9.51** |
| outside_box_pct | 3.88 | 3.63 | **3.76** |
| penalties | 0.25 | 0.17 | **0.21** |
| per_10min | 7.33 | 6.75 | **7.04** |
| sot_pct | 61.18 | 48.72 | **54.95** |
| xg | 2.26 | 1.93 | **2.10** |
| xg_per_10min | 2.26 | 1.93 | **2.10** |
| xg_per_shot | 0.31 | 0.29 | **0.30** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 158.5 | 165.5 | **162.0** |
| clearances_per_10min | 0.42 | 0.08 | **0.25** |
| completion.ground_pct | 91.03 | 92.43 | **91.73** |
| completion.lofted_pct | 39.98 | 30.83 | **35.41** |
| completion.switch_pct | 45.24 | 14.29 | **29.76** |
| completion.through_pct | 83.43 | 83.04 | **83.23** |
| completion_pct | 84.98 | 85.19 | **85.09** |
| forward_share_pct | 68.94 | 65.47 | **67.21** |
| ground_share_pct | 48.34 | 46.92 | **47.63** |
| intercepted_pct | 13.80 | 13.24 | **13.52** |
| lofted_share_pct | 4.36 | 4.14 | **4.25** |
| mean_length_m | 15.73 | 15.52 | **15.62** |
| restart_passes_per_10min | 5.83 | 4.25 | **5.04** |
| switch_share_pct | 0.77 | 0.55 | **0.66** |
| through_share_pct | 47.30 | 48.94 | **48.12** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 16.41 | 16.74 | **16.58** |
| interceptions_per_10min | 21.91 | 21.83 | **21.87** |
| tackle_attempts_per_10min | 15.08 | 13.25 | **14.16** |
| tackle_success_pct | 55.85 | 61.51 | **58.68** |
| tackles_won_per_10min | 8.58 | 8.00 | **8.29** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.47 | 0.46 | **0.46** |
| closing_down_median_s | 0.11 | 0.10 | **0.10** |
| closing_down_unpressed_pct | 50.54 | 52.87 | **51.70** |
| pressure_share_pct | 29.38 | 27.99 | **28.68** |
| receptions_per_10min | 176.4 | 170.8 | **173.6** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 4.79 | 10.22 | **7.51** |
| goals_within_10s_per_10min | 0.33 | 0.75 | **0.54** |
| high_turnovers_won_per_10min | 6.75 | 7.50 | **7.12** |
| shot_pct_of_high_turnovers | 25.64 | 20.93 | **23.29** |
| shots_within_10s_per_10min | 1.83 | 1.58 | **1.71** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.25 | **0.29** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.42 | 1 | **0.71** |
| fouls.challenge_per_10min | 0.33 | 1.00 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.08 | 0 | **0.04** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.42 | 1.00 | **0.71** |
| fouls_per_yellow | NaN | 1 | **1** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.25 | 0.17 | **0.21** |
| penalties_conceded | 0.17 | 0.25 | **0.21** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0.17 | **0.08** |
| yellow_cards_per_10min | 0 | 0.17 | **0.08** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 13.25 | 12.58 | **12.91** |
| controlled_player_episodes_per_10min | 43.90 | 44.57 | **44.23** |
| episodes_per_10min | 70.47 | 70.47 | **70.47** |
| initiated_per_10min | 37.07 | 33.40 | **35.24** |
| off_ball_episodes_per_10min | 44.65 | 44.65 | **44.65** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 34.58 | 34.44 | **34.51** |
| catches | 0.92 | 1.17 | **1.04** |
| claims_non_save | 0.42 | 0.75 | **0.58** |
| dive.count | 1.92 | 1.75 | **1.83** |
| dive.down_max_ticks | 35.58 | 41.17 | **38.38** |
| dive.down_mean_ticks | 26.14 | 34.77 | **30.45** |
| dive.duration_max_ticks | 49.83 | 61.25 | **55.54** |
| dive.duration_mean_ticks | 38.41 | 52.64 | **45.52** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.17 | 0.42 | **0.29** |
| dive.in_goal_scored_pct | 22.22 | 0 | **11.11** |
| dive.live_ball_down.airborne_ticks_per_10min | 27.57 | 28.73 | **28.15** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 30.32 | 30.31 | **30.32** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 3.50 | 2.16 | **2.83** |
| dive.live_ball_down_ticks | 33.83 | 32.50 | **33.17** |
| dive.live_ball_down_ticks_per_10min | 33.82 | 32.48 | **33.15** |
| dive.per_10min | 1.92 | 1.75 | **1.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 72.74 | 105.4 | **89.08** |
| excursion_mean_s | 0.86 | 0.95 | **0.91** |
| excursions_gt1s_per_10min | 1.58 | 1.75 | **1.67** |
| gathers | 1.33 | 1.92 | **1.62** |
| goals_conceded | 1.75 | 1.58 | **1.67** |
| goals_conceded_gk_gt3m_off_line | 0.50 | 0.25 | **0.38** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.17 | 1.64 | **1.40** |
| hands.hold_mean_s | 1.47 | 1.50 | **1.48** |
| hands.holds | 1.08 | 1.42 | **1.25** |
| line_dist_at_conceded_shot_mean_m | 2.29 | 1.93 | **2.11** |
| line_dist_max_m | 7.77 | 7.65 | **7.71** |
| line_dist_mean_m | 4.48 | 4.56 | **4.52** |
| parries | 1.33 | 2.33 | **1.83** |
| parry_central_rest_pct | 0 | 10.61 | **5.30** |
| pct_outside_6yd | 0.80 | 0.74 | **0.77** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 6 | 4.58 | **5.29** |
| rush_per_10min | 6.00 | 4.58 | **5.29** |
| saves | 2.42 | 3.67 | **3.04** |
| tips_over | 0.17 | 0.17 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.34 | 20.99 | **20.17** |
| attacking.anchor_dist_m.forward | 23.90 | 23.70 | **23.80** |
| attacking.anchor_dist_m.goalkeeper | 2.16 | 2.20 | **2.18** |
| attacking.anchor_dist_m.midfielder | 16.59 | 16.46 | **16.53** |
| attacking.anchor_dist_shape_m.defender | 14.76 | 14.36 | **14.56** |
| attacking.anchor_dist_shape_m.forward | 16.66 | 17.77 | **17.21** |
| attacking.anchor_dist_shape_m.midfielder | 8.74 | 8.58 | **8.66** |
| attacking.bbox_area_m2 | 1909.9 | 1968.1 | **1939.0** |
| attacking.bbox_depth_m | 41.33 | 41.03 | **41.18** |
| attacking.bbox_width_m | 45.05 | 46.61 | **45.83** |
| attacking.length_m | 41.33 | 41.03 | **41.18** |
| attacking.nearest_mate_mean_m | 12.26 | 12.41 | **12.34** |
| attacking.nearest_mate_p10_m | 6.43 | 6.37 | **6.40** |
| attacking.pct_of_open_play | 49.18 | 50.82 | **50** |
| attacking.stretch_m | 19.16 | 19.50 | **19.33** |
| attacking.width_m | 45.05 | 46.61 | **45.83** |
| defending.anchor_dist_m.defender | 16.23 | 18.01 | **17.12** |
| defending.anchor_dist_m.forward | 29.21 | 28.25 | **28.73** |
| defending.anchor_dist_m.goalkeeper | 2.46 | 2.45 | **2.45** |
| defending.anchor_dist_m.midfielder | 18.48 | 18.00 | **18.24** |
| defending.anchor_dist_shape_m.defender | 15.55 | 15.59 | **15.57** |
| defending.anchor_dist_shape_m.forward | 18.69 | 19.58 | **19.13** |
| defending.anchor_dist_shape_m.midfielder | 8.77 | 8.87 | **8.82** |
| defending.bbox_area_m2 | 1283.4 | 1253.7 | **1268.5** |
| defending.bbox_depth_m | 34.59 | 33.48 | **34.04** |
| defending.bbox_width_m | 35.51 | 35.58 | **35.55** |
| defending.length_m | 34.59 | 33.48 | **34.04** |
| defending.line_x_std_m | 4.24 | 4.23 | **4.23** |
| defending.line_x_variance_m2 | 39.93 | 38.87 | **39.40** |
| defending.nearest_mate_mean_m | 10.09 | 9.94 | **10.01** |
| defending.nearest_mate_p10_m | 5.50 | 5.26 | **5.38** |
| defending.pct_of_open_play | 50.82 | 49.18 | **50** |
| defending.pct_outfield_behind_ball | 71.42 | 72.13 | **71.78** |
| defending.stretch_m | 15.57 | 15.43 | **15.50** |
| defending.swarm2_pct | 0.15 | 0.11 | **0.13** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 35.51 | 35.58 | **35.55** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 28.32 | 27.82 | **28.07** |
| counterpress_pct | 38.10 | 37.64 | **37.87** |
| forward_recovery_speed_mps_0_5s | 7.17 | 7.29 | **7.23** |
| forward_sprint_share_0_5s | 69.94 | 71.88 | **70.91** |
| forward_sprint_share_0_5s_7mps | 61.21 | 63.59 | **62.40** |
| forwards_staying_high_mean | 1.85 | 1.81 | **1.83** |
| in_shape_at_turnover_pct | 58.32 | 54.99 | **56.66** |
| mid_recovery_speed_mps_0_5s | 6.47 | 6.47 | **6.47** |
| mid_sprint_share_0_5s | 60.61 | 59.82 | **60.22** |
| mid_sprint_share_0_5s_7mps | 49.35 | 49.19 | **49.27** |
| outfield_stamina_end_permille | 931.0 | 930.8 | **930.9** |
| pct_outfield_behind_ball_at_3s | 70.52 | 70.62 | **70.57** |
| pct_outfield_behind_ball_at_6s | 72.59 | 73.26 | **72.93** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 8.59 | 6.45 | **7.52** |
| time_to_shape_s | 1.12 | 1.29 | **1.20** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 20.44 | 15.24 | **17.84** |
| time_to_shape_static_s | 0.61 | 0.84 | **0.73** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 23.55 | 24.56 | **24.05** |
| cluster_pct | 2.92 | 2.99 | **2.96** |
| depth_m | 41.89 | 40.73 | **41.31** |
| forward_options_mean | 0.63 | 0.58 | **0.60** |
| nearest_option_dist_m | 13.20 | 13.35 | **13.28** |
| open_options_mean | 3.30 | 3.24 | **3.27** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 64.51 | 63.67 | **64.09** |
| passes_completed_tracked | 133.1 | 138.9 | **136** |
| release_pass_completed_pct | 25.24 | 29.48 | **27.36** |
| releases_per_10min | 12.66 | 13.91 | **13.29** |
| run_abandon_per_10min | 0.17 | 0.25 | **0.21** |
| runs_in_behind_per_10min | 1.17 | 1.25 | **1.21** |
| ticks_with_le1_option_pct | 25.78 | 27.00 | **26.39** |
| width_m | 46.34 | 47.89 | **47.12** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.42 | 9.30 | **9.36** |
| accel_gt10_pct | 32.74 | 32.08 | **32.41** |
| accel_mean_mps2 | 9.40 | 9.28 | **9.34** |
| class_time_pct.0 | 5.35 | 5.42 | **5.39** |
| class_time_pct.1 | 3.84 | 3.70 | **3.77** |
| class_time_pct.2 | 69.77 | 69.89 | **69.83** |
| class_time_pct.3 | 21.05 | 20.99 | **21.02** |
| dspeed_max_mps_per_tick | 6.26 | 6.31 | **6.29** |
| heading_change_p95_deg_per_tick_gt3mps | 3.70 | 3.66 | **3.68** |
| heading_change_pct.0_10 | 98.77 | 98.85 | **98.81** |
| heading_change_pct.10_45 | 1.23 | 1.15 | **1.19** |
| heading_change_pct.45_90 | 0.00 | 0.00 | **0.00** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 5.53 | 5.55 | **5.54** |
| lateral_accel_mean_mps2 | 5.80 | 5.77 | **5.79** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 86.12 | 86.87 | **86.49** |
| side_flips_by_class.0_share_pct | 33.46 | 34.84 | **34.15** |
| side_flips_by_class.1_per_player_min | 21.10 | 18.98 | **20.04** |
| side_flips_by_class.1_share_pct | 5.87 | 5.19 | **5.53** |
| side_flips_by_class.2_per_player_min | 9.84 | 9.60 | **9.72** |
| side_flips_by_class.2_share_pct | 49.87 | 49.56 | **49.71** |
| side_flips_by_class.3_per_player_min | 7.05 | 6.71 | **6.88** |
| side_flips_by_class.3_share_pct | 10.80 | 10.41 | **10.60** |
| side_flips_cause.desired_per_player_min | 5.28 | 5.54 | **5.41** |
| side_flips_cause.filter_per_player_min | 7.45 | 7.03 | **7.24** |
| side_flips_cause.limiter_per_player_min | 0.35 | 0.36 | **0.36** |
| side_flips_cause.sampler_per_player_min | 0.67 | 0.61 | **0.64** |
| side_flips_per_player_min | 13.76 | 13.53 | **13.65** |
| side_flips_schmitt_per_player_min | 33.23 | 33.42 | **33.33** |
| side_flips_speed_ge3_per_player_min | 15.57 | 15.42 | **15.50** |
| side_flips_speed_lt3_per_player_min | 8.40 | 7.96 | **8.18** |
| speed_oscillation_pct | 3.47 | 3.47 | **3.47** |
| turn_rate_mean_deg_per_s | 76.80 | 75.17 | **75.98** |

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
| correction_vel_corrected_p50_mps | 0.40 | 0.37 | **0.38** |
| correction_vel_corrected_p99_mps | 12.95 | 12.73 | **12.84** |
| correction_vel_corrected_pct | 0.02 | 0.02 | **0.02** |
| correction_vel_max_mps | 13.02 | 12.86 | **12.94** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.01 | 0.01 | **0.01** |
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
| cruise_over72_pct | 34.92 | 36.19 | **35.55** |
| dual_chaser_pct_of_loose | 14.92 | 14.73 | **14.83** |
| dual_chaser_ticks_per_min | 275.3 | 271.9 | **273.6** |
| engagers3_pct_of_carrier_ticks | 0.02 | 0.04 | **0.03** |
| engagers3_ticks_per_min | 0.17 | 0.35 | **0.26** |
| mark_steal_per_defender_min | 0.22 | 0.15 | **0.18** |
| max_simultaneous_chasers | 4.17 | 4.25 | **4.21** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 3.42 | 3.25 | **3.33** |
| headers_clear | 0.67 | 0.42 | **0.54** |
| headers_pass | 1.42 | 1.83 | **1.62** |
| headers_shot | 1.33 | 1 | **1.17** |
| jumps_gk | 2.58 | 2.58 | **2.58** |
| jumps_outfield | 7.25 | 7.42 | **7.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.18 | 34.04 | 31-46 |
| width_m | 45.83 | 35.55 | 35-48 |
| stretch_m | 19.33 (outside) | 15.50 | 7-16 |
| nearest_mate_mean_m | 12.34 | 10.01 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.40 | 5.38 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 professional vs professional (10 min x 12 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 12 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `439b15b42cd1c22e` | |
| 2 | `60fffea11c7190d0` | |
| 3 | `020bd666002e6e66` | |
| 4 | `35e20c0a8f44ae79` | |
| 5 | `ce312417fd423485` | |
| 6 | `43bc11fdf1d90c12` | |
| 7 | `1498e292423b5b87` | |
| 8 | `0a9be40e0f09c94f` | |
| 9 | `05628f9b1b8798cf` | |
| 10 | `b82f21795d0477d1` | |
| 11 | `ddce6dfd1f888524` | |
| 12 | `a0d6be94dbf1b65f` | |

Match meta (mean over seeds): goals_total = 4.33, open_play_minutes = 10.00, open_play_pct_of_ticks = 95.54, shots_total = 15.67, ticks_simulated = 37691.1

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.42 | 0.92 | **0.67** |
| goals | 1.83 | 2.50 | **2.17** |
| offsides | 0.17 | 0.17 | **0.17** |
| passes_completed_pct | 85.85 | 85.28 | **85.56** |
| possession_pct | 50.67 | 49.33 | **50** |
| shots | 8 | 7.67 | **7.83** |
| shots_on_target | 3.83 | 4.17 | **4** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 8 | 7.67 | **7.83** |
| goals_per_shot | 0.25 | 0.31 | **0.28** |
| mean_distance_m | 11.79 | 12.07 | **11.93** |
| outside_box_pct | 4.20 | 5.42 | **4.81** |
| penalties | 0.17 | 0.08 | **0.12** |
| per_10min | 8.00 | 7.67 | **7.83** |
| sot_pct | 49.85 | 54.79 | **52.32** |
| xg | 1.47 | 1.32 | **1.39** |
| xg_per_10min | 1.47 | 1.32 | **1.39** |
| xg_per_shot | 0.18 | 0.17 | **0.17** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 169.6 | 169.3 | **169.5** |
| clearances_per_10min | 0.58 | 0.67 | **0.62** |
| completion.ground_pct | 93.33 | 93.58 | **93.45** |
| completion.lofted_pct | 26.41 | 29.78 | **28.09** |
| completion.switch_pct | 57.58 | 15.93 | **36.75** |
| completion.through_pct | 85.06 | 84.31 | **84.68** |
| completion_pct | 86.49 | 85.68 | **86.08** |
| forward_share_pct | 66.62 | 67.42 | **67.02** |
| ground_share_pct | 43.83 | 41.59 | **42.71** |
| intercepted_pct | 11.96 | 12.93 | **12.44** |
| lofted_share_pct | 3.46 | 4.54 | **4.00** |
| mean_length_m | 15.80 | 16.08 | **15.94** |
| restart_passes_per_10min | 5.58 | 4.58 | **5.08** |
| switch_share_pct | 1.22 | 1.06 | **1.14** |
| through_share_pct | 52.71 | 53.87 | **53.29** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 15.25 | 15.16 | **15.21** |
| interceptions_per_10min | 21.75 | 20.25 | **21.00** |
| tackle_attempts_per_10min | 12.67 | 16.42 | **14.54** |
| tackle_success_pct | 64.97 | 63.82 | **64.40** |
| tackles_won_per_10min | 8.17 | 10.33 | **9.25** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.49 | 0.49 | **0.49** |
| closing_down_median_s | 0.09 | 0.08 | **0.09** |
| closing_down_unpressed_pct | 55.47 | 55.57 | **55.52** |
| pressure_share_pct | 24.07 | 25.20 | **24.63** |
| receptions_per_10min | 181.2 | 183.1 | **182.2** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 10.28 | 15.41 | **12.84** |
| goals_within_10s_per_10min | 0.75 | 1 | **0.88** |
| high_turnovers_won_per_10min | 7.00 | 7.42 | **7.21** |
| shot_pct_of_high_turnovers | 40.18 | 41.71 | **40.95** |
| shots_within_10s_per_10min | 3.33 | 3.17 | **3.25** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 0.33 | **0.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.42 | 0.92 | **0.67** |
| fouls.challenge_per_10min | 0.42 | 0.83 | **0.62** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0.08 | **0.04** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.42 | 0.92 | **0.67** |
| fouls_per_yellow | NaN | 2 | **2** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.17 | 0.08 | **0.12** |
| penalties_conceded | 0.08 | 0.17 | **0.12** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0.08 | **0.04** |
| yellow_cards_per_10min | 0 | 0.08 | **0.04** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 12.42 | 11.67 | **12.04** |
| controlled_player_episodes_per_10min | 40.33 | 42.00 | **41.16** |
| episodes_per_10min | 67.49 | 67.49 | **67.49** |
| initiated_per_10min | 31.16 | 36.33 | **33.75** |
| off_ball_episodes_per_10min | 43.41 | 43.41 | **43.41** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 73.03 | 41.81 | **57.42** |
| catches | 1.92 | 1.17 | **1.54** |
| claims_non_save | 0.33 | 0.50 | **0.42** |
| dive.count | 3.50 | 3.50 | **3.50** |
| dive.down_max_ticks | 46.42 | 30.42 | **38.42** |
| dive.down_mean_ticks | 30.53 | 18.89 | **24.71** |
| dive.duration_max_ticks | 70.25 | 46.25 | **58.25** |
| dive.duration_mean_ticks | 45.73 | 30.47 | **38.10** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.50 | 0.17 | **0.33** |
| dive.in_goal_scored_pct | 24.31 | 22.30 | **23.30** |
| dive.live_ball_down.airborne_ticks_per_10min | 38.33 | 40.83 | **39.58** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 41.75 | 45.50 | **43.62** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 6.42 | 7.42 | **6.92** |
| dive.live_ball_down_ticks | 48.17 | 52.92 | **50.54** |
| dive.live_ball_down_ticks_per_10min | 48.16 | 52.92 | **50.54** |
| dive.per_10min | 3.50 | 3.50 | **3.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 94.17 | 63.78 | **78.97** |
| excursion_mean_s | 0.92 | 1.08 | **1.00** |
| excursions_gt1s_per_10min | 1.42 | 2.08 | **1.75** |
| gathers | 2.25 | 1.67 | **1.96** |
| goals_conceded | 2.50 | 1.83 | **2.17** |
| goals_conceded_gk_gt3m_off_line | 1.75 | 1.33 | **1.54** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.03 | 0.96 | **1.50** |
| hands.hold_mean_s | 1.85 | 1.20 | **1.53** |
| hands.holds | 2 | 1.42 | **1.71** |
| line_dist_at_conceded_shot_mean_m | 3.03 | 3.28 | **3.16** |
| line_dist_max_m | 7.71 | 7.94 | **7.83** |
| line_dist_mean_m | 4.52 | 4.58 | **4.55** |
| parries | 1 | 1.67 | **1.33** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.71 | 0.80 | **0.76** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.08 | 0.17 | **0.12** |
| rush_count | 4.75 | 4.33 | **4.54** |
| rush_per_10min | 4.75 | 4.33 | **4.54** |
| saves | 2.92 | 3.17 | **3.04** |
| tips_over | 0 | 0.33 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.81 | 18.61 | **18.21** |
| attacking.anchor_dist_m.forward | 23.31 | 21.98 | **22.65** |
| attacking.anchor_dist_m.goalkeeper | 2.16 | 2.20 | **2.18** |
| attacking.anchor_dist_m.midfielder | 15.88 | 15.96 | **15.92** |
| attacking.anchor_dist_shape_m.defender | 13.90 | 13.40 | **13.65** |
| attacking.anchor_dist_shape_m.forward | 17.01 | 15.92 | **16.47** |
| attacking.anchor_dist_shape_m.midfielder | 8.84 | 8.87 | **8.85** |
| attacking.bbox_area_m2 | 1873.2 | 1912.0 | **1892.6** |
| attacking.bbox_depth_m | 40.82 | 40.37 | **40.60** |
| attacking.bbox_width_m | 44.73 | 46.02 | **45.38** |
| attacking.length_m | 40.82 | 40.37 | **40.60** |
| attacking.nearest_mate_mean_m | 12.13 | 12.24 | **12.19** |
| attacking.nearest_mate_p10_m | 6.50 | 6.29 | **6.40** |
| attacking.pct_of_open_play | 50.12 | 49.88 | **50** |
| attacking.stretch_m | 18.99 | 19.16 | **19.08** |
| attacking.width_m | 44.73 | 46.02 | **45.38** |
| defending.anchor_dist_m.defender | 16.11 | 17.01 | **16.56** |
| defending.anchor_dist_m.forward | 27.67 | 25.63 | **26.65** |
| defending.anchor_dist_m.goalkeeper | 2.47 | 2.49 | **2.48** |
| defending.anchor_dist_m.midfielder | 17.03 | 17.02 | **17.02** |
| defending.anchor_dist_shape_m.defender | 15.11 | 14.93 | **15.02** |
| defending.anchor_dist_shape_m.forward | 18.92 | 17.68 | **18.30** |
| defending.anchor_dist_shape_m.midfielder | 8.88 | 9.05 | **8.97** |
| defending.bbox_area_m2 | 1296.6 | 1252.3 | **1274.5** |
| defending.bbox_depth_m | 34.81 | 33.51 | **34.16** |
| defending.bbox_width_m | 35.74 | 35.62 | **35.68** |
| defending.length_m | 34.81 | 33.51 | **34.16** |
| defending.line_x_std_m | 4.40 | 4.20 | **4.30** |
| defending.line_x_variance_m2 | 41.17 | 38.29 | **39.73** |
| defending.nearest_mate_mean_m | 10.22 | 9.97 | **10.10** |
| defending.nearest_mate_p10_m | 5.69 | 5.44 | **5.56** |
| defending.pct_of_open_play | 49.88 | 50.12 | **50** |
| defending.pct_outfield_behind_ball | 74.26 | 74.30 | **74.28** |
| defending.stretch_m | 15.77 | 15.42 | **15.59** |
| defending.swarm2_pct | 0.20 | 0.16 | **0.18** |
| defending.swarm3_pct | 0.00 | 0 | **0.00** |
| defending.width_m | 35.74 | 35.62 | **35.68** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 29.83 | 27.33 | **28.58** |
| counterpress_pct | 35.06 | 37.60 | **36.33** |
| forward_recovery_speed_mps_0_5s | 7.31 | 7.26 | **7.28** |
| forward_sprint_share_0_5s | 72.01 | 70.48 | **71.25** |
| forward_sprint_share_0_5s_7mps | 63.96 | 62.35 | **63.16** |
| forwards_staying_high_mean | 1.76 | 1.73 | **1.74** |
| in_shape_at_turnover_pct | 56.29 | 52.35 | **54.32** |
| mid_recovery_speed_mps_0_5s | 6.40 | 6.30 | **6.35** |
| mid_sprint_share_0_5s | 59.36 | 56.35 | **57.86** |
| mid_sprint_share_0_5s_7mps | 48.91 | 46.07 | **47.49** |
| outfield_stamina_end_permille | 919.8 | 919.5 | **919.6** |
| pct_outfield_behind_ball_at_3s | 72.49 | 70.48 | **71.48** |
| pct_outfield_behind_ball_at_6s | 73.21 | 74.78 | **73.99** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 5.33 | 8.59 | **6.96** |
| time_to_shape_s | 1.06 | 1.34 | **1.20** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 20.47 | 19.57 | **20.02** |
| time_to_shape_static_s | 0.61 | 0.56 | **0.59** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.42 | 22.11 | **22.26** |
| cluster_pct | 2.97 | 3.35 | **3.16** |
| depth_m | 41.15 | 40.30 | **40.72** |
| forward_options_mean | 0.59 | 0.66 | **0.62** |
| nearest_option_dist_m | 13.10 | 13.04 | **13.07** |
| open_options_mean | 3.41 | 3.53 | **3.47** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 71.55 | 69.13 | **70.34** |
| passes_completed_tracked | 144.2 | 142.8 | **143.5** |
| release_pass_completed_pct | 29.90 | 34.61 | **32.26** |
| releases_per_10min | 16.67 | 16.08 | **16.37** |
| run_abandon_per_10min | 0.08 | 0.25 | **0.17** |
| runs_in_behind_per_10min | 0.83 | 0.58 | **0.71** |
| ticks_with_le1_option_pct | 22.50 | 21.34 | **21.92** |
| width_m | 46.10 | 47.65 | **46.87** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.42 | 9.36 | **9.39** |
| accel_gt10_pct | 32.84 | 32.44 | **32.64** |
| accel_mean_mps2 | 9.40 | 9.34 | **9.37** |
| class_time_pct.0 | 5.52 | 5.49 | **5.50** |
| class_time_pct.1 | 3.60 | 3.59 | **3.60** |
| class_time_pct.2 | 69.67 | 70.41 | **70.04** |
| class_time_pct.3 | 21.21 | 20.51 | **20.86** |
| dspeed_max_mps_per_tick | 6.18 | 6.23 | **6.20** |
| heading_change_p95_deg_per_tick_gt3mps | 3.71 | 3.69 | **3.70** |
| heading_change_pct.0_10 | 98.79 | 98.82 | **98.81** |
| heading_change_pct.10_45 | 1.21 | 1.17 | **1.19** |
| heading_change_pct.45_90 | 0.00 | 0.00 | **0.00** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 5.65 | 5.76 | **5.70** |
| lateral_accel_mean_mps2 | 5.85 | 5.83 | **5.84** |
| reversals_per_player_min | 0.01 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 87.87 | 88.46 | **88.17** |
| side_flips_by_class.0_share_pct | 34.97 | 35.30 | **35.14** |
| side_flips_by_class.1_per_player_min | 21.66 | 22.37 | **22.02** |
| side_flips_by_class.1_share_pct | 5.62 | 5.87 | **5.75** |
| side_flips_by_class.2_per_player_min | 9.50 | 9.33 | **9.41** |
| side_flips_by_class.2_share_pct | 47.79 | 47.88 | **47.84** |
| side_flips_by_class.3_per_player_min | 7.62 | 7.31 | **7.47** |
| side_flips_by_class.3_share_pct | 11.62 | 10.94 | **11.28** |
| side_flips_cause.desired_per_player_min | 5.63 | 5.56 | **5.59** |
| side_flips_cause.filter_per_player_min | 7.27 | 7.14 | **7.20** |
| side_flips_cause.limiter_per_player_min | 0.33 | 0.35 | **0.34** |
| side_flips_cause.sampler_per_player_min | 0.63 | 0.69 | **0.66** |
| side_flips_per_player_min | 13.86 | 13.73 | **13.80** |
| side_flips_schmitt_per_player_min | 34.45 | 34.34 | **34.40** |
| side_flips_speed_ge3_per_player_min | 15.39 | 15.29 | **15.34** |
| side_flips_speed_lt3_per_player_min | 9.16 | 8.89 | **9.03** |
| speed_oscillation_pct | 3.41 | 3.43 | **3.42** |
| turn_rate_mean_deg_per_s | 77.47 | 76.55 | **77.01** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 0.03 | 0.03 | **0.03** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.03 | 0.03 | **0.03** |
| any.ticks_per_min | 0.04 | 0.04 | **0.04** |
| correction_vel_corrected_p50_mps | 0.40 | 0.41 | **0.40** |
| correction_vel_corrected_p99_mps | 13.04 | 12.84 | **12.94** |
| correction_vel_corrected_pct | 0.02 | 0.02 | **0.02** |
| correction_vel_max_mps | 13.40 | 13.02 | **13.21** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.01 | 0.01 | **0.01** |
| opponent.depth_max_m | 0 | 0 | **0** |
| opponent.depth_mean_m | 0 | 0 | **0** |
| opponent.events_per_min | 0 | 0 | **0** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0 | 0 | **0** |
| teammate.depth_max_m | 0.02 | 0 | **0.01** |
| teammate.depth_mean_m | 0.01 | 0 | **0.00** |
| teammate.events_per_min | 0.03 | 0 | **0.02** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.03 | 0 | **0.02** |
| teammate.ticks_per_min | 0.04 | 0 | **0.02** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 1.92 | 1.92 | **1.92** |
| depth.mean_cm | 5.52 | 5.52 | **5.52** |
| depth.onset_closing_speed_mean_mps | 9.98 | 9.98 | **9.98** |
| depth.onset_closing_speed_shallow_mean_mps | 9.98 | 9.98 | **9.98** |
| depth.restart_onset_episodes_per_10min | 0.25 | 0.25 | **0.25** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.17 | 0.17 | **0.17** |
| depth.ticks_gt5cm_per_10min | 0.25 | 0.25 | **0.25** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 35.51 | 36.17 | **35.84** |
| dual_chaser_pct_of_loose | 14.48 | 14.43 | **14.46** |
| dual_chaser_ticks_per_min | 284.8 | 283.7 | **284.3** |
| engagers3_pct_of_carrier_ticks | 0.07 | 0.04 | **0.05** |
| engagers3_ticks_per_min | 0.57 | 0.33 | **0.45** |
| mark_steal_per_defender_min | 0.17 | 0.18 | **0.18** |
| max_simultaneous_chasers | 4.08 | 4 | **4.04** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 2.50 | 2.75 | **2.62** |
| headers_clear | 0.50 | 0.17 | **0.33** |
| headers_pass | 1.33 | 1.42 | **1.38** |
| headers_shot | 0.67 | 1.17 | **0.92** |
| jumps_gk | 2.92 | 2.67 | **2.79** |
| jumps_outfield | 5.92 | 6.83 | **6.38** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.60 | 34.16 | 31-46 |
| width_m | 45.38 | 35.68 | 35-48 |
| stretch_m | 19.08 (outside) | 15.59 | 7-16 |
| nearest_mate_mean_m | 12.19 | 10.10 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.40 | 5.56 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 world_class vs world_class (10 min x 12 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 12 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `91f7bd1be1c19897` | |
| 2 | `c7aef1135fb2c6aa` | |
| 3 | `a1ad501afcf63e93` | |
| 4 | `501eb4f318962c70` | |
| 5 | `f1edf9f586cca36f` | |
| 6 | `edcab19a5911489a` | |
| 7 | `4f0073226b4e171e` | |
| 8 | `882c6973e330cafb` | |
| 9 | `87f4d22824ef134c` | |
| 10 | `01a3f80e55eb6422` | |
| 11 | `f0187921030af195` | |
| 12 | `cc29de37ecf6d63e` | |

Match meta (mean over seeds): goals_total = 2.33, open_play_minutes = 10.01, open_play_pct_of_ticks = 97.20, shots_total = 11.58, ticks_simulated = 37061.8

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 0.50 | **0.58** |
| goals | 1 | 1.33 | **1.17** |
| offsides | 0.25 | 0 | **0.12** |
| passes_completed_pct | 87.72 | 87.38 | **87.55** |
| possession_pct | 48.84 | 51.16 | **50** |
| shots | 4.75 | 6.83 | **5.79** |
| shots_on_target | 2.08 | 4 | **3.04** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 4.75 | 6.83 | **5.79** |
| goals_per_shot | 0.19 | 0.19 | **0.19** |
| mean_distance_m | 12.55 | 12.30 | **12.43** |
| outside_box_pct | 3.33 | 3.08 | **3.20** |
| penalties | 0.08 | 0 | **0.04** |
| per_10min | 4.75 | 6.83 | **5.79** |
| sot_pct | 43.73 | 57.73 | **50.73** |
| xg | 0.75 | 1.08 | **0.91** |
| xg_per_10min | 0.75 | 1.08 | **0.91** |
| xg_per_shot | 0.15 | 0.16 | **0.15** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 183.6 | 177.3 | **180.5** |
| clearances_per_10min | 0.58 | 0.42 | **0.50** |
| completion.ground_pct | 96.00 | 96.57 | **96.29** |
| completion.lofted_pct | 22.62 | 34.32 | **28.47** |
| completion.switch_pct | 47.33 | 42.59 | **44.96** |
| completion.through_pct | 87.20 | 86.57 | **86.88** |
| completion_pct | 88.42 | 88.14 | **88.28** |
| forward_share_pct | 65.85 | 64.39 | **65.12** |
| ground_share_pct | 45.50 | 42.59 | **44.04** |
| intercepted_pct | 10.15 | 10.47 | **10.31** |
| lofted_share_pct | 4.35 | 5.16 | **4.76** |
| mean_length_m | 15.45 | 15.57 | **15.51** |
| restart_passes_per_10min | 4.41 | 3.92 | **4.16** |
| switch_share_pct | 1.17 | 0.87 | **1.02** |
| through_share_pct | 50.15 | 52.25 | **51.20** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 13.91 | 14.66 | **14.28** |
| interceptions_per_10min | 18.49 | 18.49 | **18.49** |
| tackle_attempts_per_10min | 21.24 | 22.74 | **21.99** |
| tackle_success_pct | 69.66 | 72.28 | **70.97** |
| tackles_won_per_10min | 14.66 | 16.49 | **15.58** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.44 | 0.40 | **0.42** |
| closing_down_median_s | 0.09 | 0.08 | **0.08** |
| closing_down_unpressed_pct | 57.15 | 59.01 | **58.08** |
| pressure_share_pct | 24.05 | 24.21 | **24.13** |
| receptions_per_10min | 192.2 | 197.8 | **195.0** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 10.36 | 7.52 | **8.94** |
| goals_within_10s_per_10min | 0.50 | 0.75 | **0.62** |
| high_turnovers_won_per_10min | 6.16 | 8.91 | **7.54** |
| shot_pct_of_high_turnovers | 23.79 | 30.34 | **27.07** |
| shots_within_10s_per_10min | 1.50 | 3.08 | **2.29** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.50 | **0.42** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 0.50 | **0.58** |
| fouls.challenge_per_10min | 0.67 | 0.42 | **0.54** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.08 | **0.04** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 0.50 | **0.58** |
| fouls_per_yellow | 1 | 3 | **2** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.08 | 0 | **0.04** |
| penalties_conceded | 0 | 0.08 | **0.04** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.08 | 0.08 | **0.08** |
| yellow_cards_per_10min | 0.08 | 0.08 | **0.08** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 17.41 | 15.33 | **16.37** |
| controlled_player_episodes_per_10min | 56.47 | 56.89 | **56.68** |
| episodes_per_10min | 91.46 | 91.46 | **91.46** |
| initiated_per_10min | 46.14 | 45.31 | **45.73** |
| off_ball_episodes_per_10min | 58.72 | 58.72 | **58.72** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 61.36 | 43.94 | **52.65** |
| catches | 2.17 | 0.92 | **1.54** |
| claims_non_save | 0.50 | 0.50 | **0.50** |
| dive.count | 3.67 | 2.42 | **3.04** |
| dive.down_max_ticks | 48.33 | 33 | **40.67** |
| dive.down_mean_ticks | 34.42 | 23.33 | **28.87** |
| dive.duration_max_ticks | 72.67 | 49.33 | **61** |
| dive.duration_mean_ticks | 50.68 | 37.26 | **43.97** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.58 | 0.33 | **0.46** |
| dive.in_goal_scored_pct | 5.14 | 13.06 | **9.10** |
| dive.live_ball_down.airborne_ticks_per_10min | 49.81 | 27.65 | **38.73** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 52.97 | 30.90 | **41.93** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 3.25 | 3.75 | **3.50** |
| dive.live_ball_down_ticks | 56.25 | 34.67 | **45.46** |
| dive.live_ball_down_ticks_per_10min | 56.22 | 34.65 | **45.43** |
| dive.per_10min | 3.66 | 2.42 | **3.04** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 100.1 | 73.75 | **86.93** |
| excursion_mean_s | 0.95 | 0.96 | **0.96** |
| excursions_gt1s_per_10min | 1.17 | 0.75 | **0.96** |
| gathers | 2.58 | 1.25 | **1.92** |
| goals_conceded | 1.33 | 1 | **1.17** |
| goals_conceded_gk_gt3m_off_line | 1 | 0.58 | **0.79** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.82 | 1.40 | **1.61** |
| hands.hold_mean_s | 1.64 | 1.28 | **1.46** |
| hands.holds | 2.25 | 1.17 | **1.71** |
| line_dist_at_conceded_shot_mean_m | 3.24 | 2.07 | **2.66** |
| line_dist_max_m | 7.68 | 7.18 | **7.43** |
| line_dist_mean_m | 4.49 | 4.58 | **4.53** |
| parries | 1.33 | 0.67 | **1** |
| parry_central_rest_pct | 5.56 | 12.50 | **9.03** |
| pct_outside_6yd | 0.69 | 0.42 | **0.55** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.08 | **0.04** |
| rush_count | 4.42 | 2.58 | **3.50** |
| rush_per_10min | 4.41 | 2.58 | **3.50** |
| saves | 3.67 | 1.83 | **2.75** |
| tips_over | 0.17 | 0.25 | **0.21** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.22 | 19.69 | **18.45** |
| attacking.anchor_dist_m.forward | 24.69 | 22.78 | **23.74** |
| attacking.anchor_dist_m.goalkeeper | 2.16 | 2.19 | **2.18** |
| attacking.anchor_dist_m.midfielder | 16.74 | 16.33 | **16.54** |
| attacking.anchor_dist_shape_m.defender | 14.04 | 14.46 | **14.25** |
| attacking.anchor_dist_shape_m.forward | 18.41 | 17.64 | **18.03** |
| attacking.anchor_dist_shape_m.midfielder | 10.33 | 9.93 | **10.13** |
| attacking.bbox_area_m2 | 1896.4 | 1930.9 | **1913.6** |
| attacking.bbox_depth_m | 41.20 | 40.88 | **41.04** |
| attacking.bbox_width_m | 44.83 | 45.95 | **45.39** |
| attacking.length_m | 41.20 | 40.88 | **41.04** |
| attacking.nearest_mate_mean_m | 12.15 | 12.20 | **12.18** |
| attacking.nearest_mate_p10_m | 6.21 | 6.10 | **6.15** |
| attacking.pct_of_open_play | 50.18 | 49.82 | **50** |
| attacking.stretch_m | 19.14 | 19.30 | **19.22** |
| attacking.width_m | 44.83 | 45.95 | **45.39** |
| defending.anchor_dist_m.defender | 16.04 | 18.23 | **17.14** |
| defending.anchor_dist_m.forward | 28.15 | 25.84 | **26.99** |
| defending.anchor_dist_m.goalkeeper | 2.52 | 2.52 | **2.52** |
| defending.anchor_dist_m.midfielder | 17.46 | 16.92 | **17.19** |
| defending.anchor_dist_shape_m.defender | 15.64 | 15.87 | **15.75** |
| defending.anchor_dist_shape_m.forward | 19.85 | 19.15 | **19.50** |
| defending.anchor_dist_shape_m.midfielder | 10.31 | 10.23 | **10.27** |
| defending.bbox_area_m2 | 1271.3 | 1257.8 | **1264.6** |
| defending.bbox_depth_m | 34.33 | 33.58 | **33.95** |
| defending.bbox_width_m | 35.57 | 35.68 | **35.62** |
| defending.length_m | 34.33 | 33.58 | **33.95** |
| defending.line_x_std_m | 4.52 | 4.26 | **4.39** |
| defending.line_x_variance_m2 | 42.26 | 38.62 | **40.44** |
| defending.nearest_mate_mean_m | 9.92 | 9.93 | **9.92** |
| defending.nearest_mate_p10_m | 5.09 | 5.27 | **5.18** |
| defending.pct_of_open_play | 49.82 | 50.18 | **50** |
| defending.pct_outfield_behind_ball | 74.41 | 76.51 | **75.46** |
| defending.stretch_m | 15.59 | 15.48 | **15.53** |
| defending.swarm2_pct | 2.44 | 2.69 | **2.56** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 35.57 | 35.68 | **35.62** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 29.32 | 27.82 | **28.57** |
| counterpress_pct | 36.57 | 39.96 | **38.27** |
| forward_recovery_speed_mps_0_5s | 7.11 | 7.20 | **7.15** |
| forward_sprint_share_0_5s | 68.92 | 69.65 | **69.29** |
| forward_sprint_share_0_5s_7mps | 60.55 | 61.49 | **61.02** |
| forwards_staying_high_mean | 1.66 | 1.45 | **1.56** |
| in_shape_at_turnover_pct | 58.89 | 58.54 | **58.71** |
| mid_recovery_speed_mps_0_5s | 6.31 | 6.27 | **6.29** |
| mid_sprint_share_0_5s | 57.49 | 55.62 | **56.56** |
| mid_sprint_share_0_5s_7mps | 46.14 | 45.33 | **45.74** |
| outfield_stamina_end_permille | 921.7 | 922.1 | **921.9** |
| pct_outfield_behind_ball_at_3s | 72.06 | 75.03 | **73.54** |
| pct_outfield_behind_ball_at_6s | 75.26 | 79.88 | **77.57** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 9.84 | 11.58 | **10.71** |
| time_to_shape_s | 0.96 | 1.10 | **1.03** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 20.85 | 16.54 | **18.69** |
| time_to_shape_static_s | 0.54 | 0.76 | **0.65** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.84 | 21.16 | **20.50** |
| cluster_pct | 4.22 | 3.63 | **3.92** |
| depth_m | 41.92 | 40.77 | **41.34** |
| forward_options_mean | 0.75 | 0.68 | **0.71** |
| nearest_option_dist_m | 12.81 | 13.28 | **13.04** |
| open_options_mean | 3.35 | 3.38 | **3.36** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 74.99 | 71.14 | **73.07** |
| passes_completed_tracked | 159.7 | 153.8 | **156.8** |
| release_pass_completed_pct | 29.62 | 27.41 | **28.52** |
| releases_per_10min | 13.58 | 14.74 | **14.16** |
| run_abandon_per_10min | 0.17 | 0 | **0.08** |
| runs_in_behind_per_10min | 1.08 | 0.83 | **0.96** |
| ticks_with_le1_option_pct | 23.20 | 22.81 | **23.00** |
| width_m | 46.19 | 47.44 | **46.81** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.71 | 9.52 | **9.62** |
| accel_gt10_pct | 33.98 | 33.11 | **33.54** |
| accel_mean_mps2 | 9.68 | 9.49 | **9.58** |
| class_time_pct.0 | 5.68 | 5.66 | **5.67** |
| class_time_pct.1 | 4.06 | 3.87 | **3.96** |
| class_time_pct.2 | 68.65 | 68.97 | **68.81** |
| class_time_pct.3 | 21.61 | 21.49 | **21.55** |
| dspeed_max_mps_per_tick | 6.28 | 6.27 | **6.28** |
| heading_change_p95_deg_per_tick_gt3mps | 3.81 | 3.74 | **3.78** |
| heading_change_pct.0_10 | 98.72 | 98.79 | **98.75** |
| heading_change_pct.10_45 | 1.28 | 1.21 | **1.24** |
| heading_change_pct.45_90 | 0.00 | 0.00 | **0.00** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.35 | 6.24 | **6.29** |
| lateral_accel_mean_mps2 | 6.05 | 5.99 | **6.02** |
| reversals_per_player_min | 0.01 | 0.00 | **0.01** |
| side_flips_by_class.0_per_player_min | 92.27 | 94.66 | **93.47** |
| side_flips_by_class.0_share_pct | 34.44 | 36.27 | **35.35** |
| side_flips_by_class.1_per_player_min | 25.08 | 24.17 | **24.62** |
| side_flips_by_class.1_share_pct | 6.70 | 6.37 | **6.54** |
| side_flips_by_class.2_per_player_min | 10.49 | 9.87 | **10.18** |
| side_flips_by_class.2_share_pct | 47.49 | 46.16 | **46.82** |
| side_flips_by_class.3_per_player_min | 8.00 | 7.70 | **7.85** |
| side_flips_by_class.3_share_pct | 11.37 | 11.20 | **11.29** |
| side_flips_cause.desired_per_player_min | 5.93 | 5.85 | **5.89** |
| side_flips_cause.filter_per_player_min | 7.95 | 7.60 | **7.77** |
| side_flips_cause.limiter_per_player_min | 0.51 | 0.48 | **0.49** |
| side_flips_cause.sampler_per_player_min | 0.81 | 0.84 | **0.82** |
| side_flips_per_player_min | 15.20 | 14.76 | **14.98** |
| side_flips_schmitt_per_player_min | 36.17 | 35.78 | **35.97** |
| side_flips_speed_ge3_per_player_min | 16.90 | 16.63 | **16.76** |
| side_flips_speed_lt3_per_player_min | 10.10 | 9.21 | **9.65** |
| speed_oscillation_pct | 3.53 | 3.54 | **3.54** |
| turn_rate_mean_deg_per_s | 80.79 | 79.29 | **80.04** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.06 | 0.06 | **0.06** |
| any.depth_mean_m | 0.02 | 0.02 | **0.02** |
| any.events_per_min | 0.08 | 0.08 | **0.08** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.09 | 0.09 | **0.09** |
| any.ticks_per_min | 0.12 | 0.12 | **0.12** |
| correction_vel_corrected_p50_mps | 0.39 | 0.38 | **0.39** |
| correction_vel_corrected_p99_mps | 12.64 | 12.86 | **12.75** |
| correction_vel_corrected_pct | 0.03 | 0.03 | **0.03** |
| correction_vel_max_mps | 13.20 | 13.31 | **13.26** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.02 | 0.02 | **0.02** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.01 | 0.01 | **0.01** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.01 | 0.01 | **0.01** |
| teammate.depth_max_m | 0.04 | 0.02 | **0.03** |
| teammate.depth_mean_m | 0.02 | 0.01 | **0.01** |
| teammate.events_per_min | 0.05 | 0.02 | **0.04** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.06 | 0.03 | **0.05** |
| teammate.ticks_per_min | 0.07 | 0.04 | **0.06** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 5.50 | 5.50 | **5.50** |
| depth.mean_cm | 9.93 | 9.93 | **9.93** |
| depth.onset_closing_speed_mean_mps | -2.35 | -2.35 | **-2.35** |
| depth.onset_closing_speed_shallow_mean_mps | -2.35 | -2.35 | **-2.35** |
| depth.restart_onset_episodes_per_10min | 0.75 | 0.75 | **0.75** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.50 | 0.50 | **0.50** |
| depth.ticks_gt5cm_per_10min | 0.75 | 0.75 | **0.75** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 34.54 | 34.77 | **34.65** |
| dual_chaser_pct_of_loose | 15.54 | 14.66 | **15.10** |
| dual_chaser_ticks_per_min | 325.4 | 306.8 | **316.1** |
| engagers3_pct_of_carrier_ticks | 0.07 | 0.01 | **0.04** |
| engagers3_ticks_per_min | 0.49 | 0.07 | **0.28** |
| mark_steal_per_defender_min | 0.20 | 0.15 | **0.17** |
| max_simultaneous_chasers | 4.33 | 4.25 | **4.29** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 3.42 | 4.42 | **3.92** |
| headers_clear | 0.75 | 0.58 | **0.67** |
| headers_pass | 1.67 | 2 | **1.83** |
| headers_shot | 1 | 1.83 | **1.42** |
| jumps_gk | 3.42 | 1.75 | **2.58** |
| jumps_outfield | 9.42 | 8.25 | **8.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.04 | 33.95 | 31-46 |
| width_m | 45.39 | 35.62 | 35-48 |
| stretch_m | 19.22 (outside) | 15.53 | 7-16 |
| nearest_mate_mean_m | 12.18 | 9.92 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.15 | 5.18 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 legendary vs legendary (10 min x 12 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 12 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `8aa48e0b7c52282d` | |
| 2 | `17f3efd382f9a5c0` | |
| 3 | `5d8b0034c3119c56` | |
| 4 | `35aac7d095367695` | |
| 5 | `a2e02caad524ee97` | |
| 6 | `a922c18d432c69e5` | |
| 7 | `f0a88dccde5f1c3c` | |
| 8 | `925fadedada803c0` | |
| 9 | `de9f5d8fde54ab92` | |
| 10 | `33f3aad23a6ac359` | |
| 11 | `4b75fbce178c70a1` | |
| 12 | `5056c21071a3236e` | |

Match meta (mean over seeds): goals_total = 3.58, open_play_minutes = 10, open_play_pct_of_ticks = 96.11, shots_total = 11.58, ticks_simulated = 37464.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.17 | 1.08 | **1.12** |
| goals | 2 | 1.58 | **1.79** |
| offsides | 0 | 0.08 | **0.04** |
| passes_completed_pct | 88.74 | 88.69 | **88.72** |
| possession_pct | 49.99 | 50.01 | **50** |
| shots | 5.92 | 5.67 | **5.79** |
| shots_on_target | 3.75 | 3.42 | **3.58** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5.92 | 5.67 | **5.79** |
| goals_per_shot | 0.36 | 0.33 | **0.35** |
| mean_distance_m | 12.84 | 12.86 | **12.85** |
| outside_box_pct | 5.90 | 7.82 | **6.86** |
| penalties | 0 | 0.08 | **0.04** |
| per_10min | 5.92 | 5.67 | **5.79** |
| sot_pct | 67.48 | 65.63 | **66.56** |
| xg | 0.90 | 0.85 | **0.88** |
| xg_per_10min | 0.90 | 0.85 | **0.88** |
| xg_per_shot | 0.15 | 0.15 | **0.15** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 186 | 186.5 | **186.2** |
| clearances_per_10min | 0.67 | 0.42 | **0.54** |
| completion.ground_pct | 95.94 | 96.93 | **96.43** |
| completion.lofted_pct | 25.99 | 22.51 | **24.25** |
| completion.switch_pct | 39.39 | 20.83 | **30.11** |
| completion.through_pct | 87.86 | 88.37 | **88.12** |
| completion_pct | 89.30 | 89.37 | **89.33** |
| forward_share_pct | 62.80 | 61.19 | **62.00** |
| ground_share_pct | 48.49 | 44.42 | **46.45** |
| intercepted_pct | 9.42 | 9.51 | **9.47** |
| lofted_share_pct | 4.05 | 4.24 | **4.14** |
| mean_length_m | 15.15 | 15.32 | **15.24** |
| restart_passes_per_10min | 4.58 | 5.58 | **5.08** |
| switch_share_pct | 0.81 | 0.48 | **0.65** |
| through_share_pct | 47.46 | 51.34 | **49.40** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 12.58 | 12.33 | **12.46** |
| interceptions_per_10min | 17.75 | 17.50 | **17.62** |
| tackle_attempts_per_10min | 23.58 | 23.08 | **23.33** |
| tackle_success_pct | 67.41 | 64.61 | **66.01** |
| tackles_won_per_10min | 15.83 | 15.17 | **15.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.43 | 0.42 | **0.43** |
| closing_down_median_s | 0.09 | 0.09 | **0.09** |
| closing_down_unpressed_pct | 61.07 | 59.19 | **60.13** |
| pressure_share_pct | 24.02 | 23.28 | **23.65** |
| receptions_per_10min | 201.2 | 200.8 | **201** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 17.15 | 9.55 | **13.35** |
| goals_within_10s_per_10min | 0.92 | 0.83 | **0.88** |
| high_turnovers_won_per_10min | 5.42 | 7.83 | **6.62** |
| shot_pct_of_high_turnovers | 36.46 | 28.29 | **32.38** |
| shots_within_10s_per_10min | 2.25 | 2.25 | **2.25** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.08 | 0.92 | **1** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.17 | 1.08 | **1.12** |
| fouls.challenge_per_10min | 1.08 | 1 | **1.04** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.08 | 0.08 | **0.08** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.17 | 1.08 | **1.12** |
| fouls_per_yellow | 1 | 1 | **1** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0.08 | **0.04** |
| penalties_conceded | 0.08 | 0 | **0.04** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.08 | 0.17 | **0.12** |
| yellow_cards_per_10min | 0.08 | 0.17 | **0.12** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 18.17 | 16.33 | **17.25** |
| controlled_player_episodes_per_10min | 58.08 | 57.92 | **58** |
| episodes_per_10min | 92.92 | 92.92 | **92.92** |
| initiated_per_10min | 46.25 | 46.67 | **46.46** |
| off_ball_episodes_per_10min | 58.42 | 58.42 | **58.42** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 63.48 | 56.25 | **59.87** |
| catches | 1.42 | 1.25 | **1.33** |
| claims_non_save | 1.25 | 0.75 | **1** |
| dive.count | 3 | 2.83 | **2.92** |
| dive.down_max_ticks | 40.83 | 29.83 | **35.33** |
| dive.down_mean_ticks | 26.04 | 18.10 | **22.07** |
| dive.duration_max_ticks | 60 | 48.17 | **54.08** |
| dive.duration_mean_ticks | 38.04 | 34.17 | **36.11** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.42 | 0.33 | **0.38** |
| dive.in_goal_scored_pct | 13.47 | 16.94 | **15.21** |
| dive.live_ball_down.airborne_ticks_per_10min | 39.92 | 33.08 | **36.50** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 44.75 | 37.92 | **41.33** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 3 | 2.67 | **2.83** |
| dive.live_ball_down_ticks | 47.75 | 40.58 | **44.17** |
| dive.live_ball_down_ticks_per_10min | 47.75 | 40.58 | **44.17** |
| dive.per_10min | 3 | 2.83 | **2.92** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 77.51 | 69.36 | **73.43** |
| excursion_mean_s | 0.98 | 1.26 | **1.12** |
| excursions_gt1s_per_10min | 1.17 | 1.58 | **1.38** |
| gathers | 2.67 | 2 | **2.33** |
| goals_conceded | 1.58 | 2 | **1.79** |
| goals_conceded_gk_gt3m_off_line | 1.42 | 1.67 | **1.54** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.67 | 1.25 | **1.46** |
| hands.hold_mean_s | 1.45 | 1.31 | **1.38** |
| hands.holds | 1.75 | 1.50 | **1.62** |
| line_dist_at_conceded_shot_mean_m | 3.87 | 3.22 | **3.54** |
| line_dist_max_m | 7.64 | 7.85 | **7.75** |
| line_dist_mean_m | 4.50 | 4.59 | **4.55** |
| parries | 0.92 | 0.75 | **0.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.60 | 0.68 | **0.64** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.08 | **0.04** |
| rush_count | 3.83 | 3.25 | **3.54** |
| rush_per_10min | 3.83 | 3.25 | **3.54** |
| saves | 2.50 | 2.25 | **2.38** |
| tips_over | 0.17 | 0.25 | **0.21** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.53 | 19.60 | **18.56** |
| attacking.anchor_dist_m.forward | 23.62 | 22.76 | **23.19** |
| attacking.anchor_dist_m.goalkeeper | 2.16 | 2.22 | **2.19** |
| attacking.anchor_dist_m.midfielder | 17.14 | 16.49 | **16.81** |
| attacking.anchor_dist_shape_m.defender | 14.52 | 14.42 | **14.47** |
| attacking.anchor_dist_shape_m.forward | 17.34 | 17.87 | **17.61** |
| attacking.anchor_dist_shape_m.midfielder | 11.10 | 10.59 | **10.84** |
| attacking.bbox_area_m2 | 1915.5 | 1927.6 | **1921.6** |
| attacking.bbox_depth_m | 41.58 | 40.76 | **41.17** |
| attacking.bbox_width_m | 44.83 | 45.96 | **45.39** |
| attacking.length_m | 41.58 | 40.76 | **41.17** |
| attacking.nearest_mate_mean_m | 12.18 | 12.25 | **12.21** |
| attacking.nearest_mate_p10_m | 6.20 | 6.16 | **6.18** |
| attacking.pct_of_open_play | 50.27 | 49.73 | **50** |
| attacking.stretch_m | 19.20 | 19.31 | **19.25** |
| attacking.width_m | 44.83 | 45.96 | **45.39** |
| defending.anchor_dist_m.defender | 15.78 | 18.54 | **17.16** |
| defending.anchor_dist_m.forward | 27.36 | 25.88 | **26.62** |
| defending.anchor_dist_m.goalkeeper | 2.53 | 2.53 | **2.53** |
| defending.anchor_dist_m.midfielder | 17.21 | 17.18 | **17.20** |
| defending.anchor_dist_shape_m.defender | 15.73 | 16.10 | **15.91** |
| defending.anchor_dist_shape_m.forward | 19.22 | 19.61 | **19.41** |
| defending.anchor_dist_shape_m.midfielder | 10.78 | 10.94 | **10.86** |
| defending.bbox_area_m2 | 1249.7 | 1236.9 | **1243.3** |
| defending.bbox_depth_m | 34.05 | 33.20 | **33.62** |
| defending.bbox_width_m | 35.32 | 35.48 | **35.40** |
| defending.length_m | 34.05 | 33.20 | **33.62** |
| defending.line_x_std_m | 4.36 | 4.32 | **4.34** |
| defending.line_x_variance_m2 | 40.33 | 40.32 | **40.32** |
| defending.nearest_mate_mean_m | 9.75 | 9.68 | **9.71** |
| defending.nearest_mate_p10_m | 4.74 | 4.69 | **4.72** |
| defending.pct_of_open_play | 49.73 | 50.27 | **50** |
| defending.pct_outfield_behind_ball | 75.53 | 75.98 | **75.76** |
| defending.stretch_m | 15.54 | 15.42 | **15.48** |
| defending.swarm2_pct | 2.35 | 2.11 | **2.23** |
| defending.swarm3_pct | 0.01 | 0 | **0.01** |
| defending.width_m | 35.32 | 35.48 | **35.40** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 27.17 | 26.75 | **26.96** |
| counterpress_pct | 34.24 | 32.91 | **33.57** |
| forward_recovery_speed_mps_0_5s | 7.21 | 7.26 | **7.23** |
| forward_sprint_share_0_5s | 69.87 | 70.84 | **70.35** |
| forward_sprint_share_0_5s_7mps | 61.63 | 62.63 | **62.13** |
| forwards_staying_high_mean | 1.59 | 1.48 | **1.54** |
| in_shape_at_turnover_pct | 49.24 | 52.47 | **50.85** |
| mid_recovery_speed_mps_0_5s | 6.29 | 6.27 | **6.28** |
| mid_sprint_share_0_5s | 57.55 | 56.06 | **56.81** |
| mid_sprint_share_0_5s_7mps | 46.64 | 45.96 | **46.30** |
| outfield_stamina_end_permille | 922.5 | 924.2 | **923.3** |
| pct_outfield_behind_ball_at_3s | 73.51 | 72.74 | **73.13** |
| pct_outfield_behind_ball_at_6s | 76.87 | 76.03 | **76.45** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 9.46 | 10.92 | **10.19** |
| time_to_shape_s | 1.17 | 1.37 | **1.27** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 18.99 | 16.69 | **17.84** |
| time_to_shape_static_s | 0.62 | 0.80 | **0.71** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.56 | 19.67 | **19.61** |
| cluster_pct | 4.56 | 4.41 | **4.49** |
| depth_m | 42.01 | 41.10 | **41.56** |
| forward_options_mean | 0.74 | 0.76 | **0.75** |
| nearest_option_dist_m | 12.98 | 13.14 | **13.06** |
| open_options_mean | 3.28 | 3.37 | **3.33** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 78.23 | 76.50 | **77.36** |
| passes_completed_tracked | 163.2 | 164.2 | **163.8** |
| release_pass_completed_pct | 28.30 | 30.29 | **29.30** |
| releases_per_10min | 13 | 15.42 | **14.21** |
| run_abandon_per_10min | 0.17 | 0.33 | **0.25** |
| runs_in_behind_per_10min | 0.67 | 0.17 | **0.42** |
| ticks_with_le1_option_pct | 23.68 | 22.46 | **23.07** |
| width_m | 46.09 | 47.67 | **46.88** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.85 | 9.73 | **9.79** |
| accel_gt10_pct | 34.61 | 34.02 | **34.32** |
| accel_mean_mps2 | 9.82 | 9.70 | **9.76** |
| class_time_pct.0 | 5.68 | 5.67 | **5.68** |
| class_time_pct.1 | 4.49 | 4.36 | **4.42** |
| class_time_pct.2 | 67.92 | 68.31 | **68.11** |
| class_time_pct.3 | 21.91 | 21.66 | **21.79** |
| dspeed_max_mps_per_tick | 6.24 | 6.29 | **6.26** |
| heading_change_p95_deg_per_tick_gt3mps | 3.82 | 3.79 | **3.81** |
| heading_change_pct.0_10 | 98.73 | 98.78 | **98.76** |
| heading_change_pct.10_45 | 1.26 | 1.22 | **1.24** |
| heading_change_pct.45_90 | 0.00 | 0.00 | **0.00** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.00 | 6.26 | **6.13** |
| lateral_accel_mean_mps2 | 6.17 | 6.13 | **6.15** |
| reversals_per_player_min | 0.01 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 88.47 | 93.14 | **90.80** |
| side_flips_by_class.0_share_pct | 33.58 | 34.96 | **34.27** |
| side_flips_by_class.1_per_player_min | 25.66 | 25.59 | **25.63** |
| side_flips_by_class.1_share_pct | 7.72 | 7.39 | **7.56** |
| side_flips_by_class.2_per_player_min | 10.28 | 10.19 | **10.24** |
| side_flips_by_class.2_share_pct | 46.86 | 46.13 | **46.50** |
| side_flips_by_class.3_per_player_min | 8.07 | 8.00 | **8.04** |
| side_flips_by_class.3_share_pct | 11.84 | 11.51 | **11.68** |
| side_flips_cause.desired_per_player_min | 5.57 | 5.82 | **5.70** |
| side_flips_cause.filter_per_player_min | 7.98 | 7.93 | **7.95** |
| side_flips_cause.limiter_per_player_min | 0.52 | 0.49 | **0.50** |
| side_flips_cause.sampler_per_player_min | 0.85 | 0.86 | **0.85** |
| side_flips_per_player_min | 14.92 | 15.09 | **15.01** |
| side_flips_schmitt_per_player_min | 36.30 | 36.58 | **36.44** |
| side_flips_speed_ge3_per_player_min | 16.72 | 16.99 | **16.85** |
| side_flips_speed_lt3_per_player_min | 9.56 | 9.51 | **9.53** |
| speed_oscillation_pct | 3.50 | 3.57 | **3.53** |
| turn_rate_mean_deg_per_s | 81.78 | 81.00 | **81.39** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.06 | 0.06 | **0.06** |
| any.depth_mean_m | 0.02 | 0.02 | **0.02** |
| any.events_per_min | 0.06 | 0.06 | **0.06** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.07 | 0.07 | **0.07** |
| any.ticks_per_min | 0.08 | 0.08 | **0.08** |
| correction_vel_corrected_p50_mps | 0.39 | 0.38 | **0.39** |
| correction_vel_corrected_p99_mps | 12.57 | 12.97 | **12.77** |
| correction_vel_corrected_pct | 0.04 | 0.04 | **0.04** |
| correction_vel_max_mps | 13.43 | 13.60 | **13.52** |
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
| teammate.depth_max_m | 0.04 | 0.02 | **0.03** |
| teammate.depth_mean_m | 0.02 | 0.01 | **0.01** |
| teammate.events_per_min | 0.04 | 0.02 | **0.03** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.06 | 0.02 | **0.04** |
| teammate.ticks_per_min | 0.06 | 0.02 | **0.04** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 5.50 | 5.50 | **5.50** |
| depth.mean_cm | 9.92 | 9.92 | **9.92** |
| depth.restart_onset_episodes_per_10min | 0.58 | 0.58 | **0.58** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.42 | 0.42 | **0.42** |
| depth.ticks_gt5cm_per_10min | 0.58 | 0.58 | **0.58** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 34.19 | 34.66 | **34.43** |
| dual_chaser_pct_of_loose | 16.33 | 15.34 | **15.83** |
| dual_chaser_ticks_per_min | 352.8 | 331.0 | **341.9** |
| engagers3_pct_of_carrier_ticks | 0.12 | 0.12 | **0.12** |
| engagers3_ticks_per_min | 0.86 | 0.86 | **0.86** |
| mark_steal_per_defender_min | 0.22 | 0.21 | **0.21** |
| max_simultaneous_chasers | 4.50 | 4.42 | **4.46** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 3 | 2.75 | **2.88** |
| headers_clear | 0.50 | 0.42 | **0.46** |
| headers_pass | 1.83 | 1.33 | **1.58** |
| headers_shot | 0.67 | 1 | **0.83** |
| jumps_gk | 2.58 | 2.50 | **2.54** |
| jumps_outfield | 7.17 | 7.33 | **7.25** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.17 | 33.62 | 31-46 |
| width_m | 45.39 | 35.40 | 35-48 |
| stretch_m | 19.25 (outside) | 15.48 | 7-16 |
| nearest_mate_mean_m | 12.21 | 9.71 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.18 | 4.72 | none published (in-possession mean near 9-10 m, estimate) |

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

