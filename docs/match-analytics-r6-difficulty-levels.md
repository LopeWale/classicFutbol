# Match analytics

Preset: `levels`

## Level distinctness: 11v11 CPU vs CPU, same level both sides (10 min x 3 seeds from 1)

No two levels play an identical match.

Distinguishable signature metrics (|legendary - amateur| >= 2 standard errors of the seed-to-seed noise): **19 of 24**.

Adjacent levels, signature metrics that differ by >= 2 standard errors of the two levels' seed noise: amateur -> semi_pro: **9**, semi_pro -> professional: **5**, professional -> world_class: **4**, world_class -> legendary: **1**.

| metric | amateur | semi_pro | professional | world_class | legendary | trend | top - bottom | seed SD | z | distinct | adjacent-step z |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|---|
| def.tackle_attempts_per_10min | 2.67 | 9.33 | 14.33 | 14.50 | 17.50 | increasing | +14.83 | 2.85 | +6.4 | **yes** | **+3.6** / **+2.5** / +0.1 / +1.0 |
| def.tackles_won_per_10min | 1.83 | 4.17 | 9.17 | 11.33 | 11.67 | increasing | +9.83 | 2.54 | +4.7 | **yes** | **+2.5** / **+3.8** / +0.9 / +0.1 |
| def.interceptions_per_10min | 13.83 | 22.83 | 26 | 25.83 | 28 | non-monotone | +14.17 | 3.31 | +5.2 | **yes** | **+3.0** / +1.0 / -0.1 / +0.8 |
| press.closing_down_mean_s | 0.45 | 0.44 | 0.33 | 0.34 | 0.34 | non-monotone | -0.11 | 0.08 | -1.7 | no | -0.2 / -1.5 / +0.2 / +0.1 |
| press.closing_down_median_s | 0.15 | 0.07 | 0.02 | 0.04 | 0.02 | non-monotone | -0.13 | 0.03 | -5.2 | **yes** | **-2.8** / -1.8 / +0.6 / -0.6 |
| press.closing_down_unpressed_pct | 62.69 | 61.49 | 61.42 | 62.45 | 64.48 | non-monotone | +1.80 | 2.76 | +0.8 | no | -0.5 / -0.1 / +0.6 / +0.8 |
| press.pressure_share_pct | 23.99 | 24.04 | 21.79 | 20.12 | 17.56 | non-monotone | -6.43 | 3.19 | -2.5 | **yes** | +0.0 / -0.7 / -0.5 / -1.0 |
| pass.attempts_per_10min | 116.3 | 123.3 | 146.8 | 154.7 | 161 | increasing | +44.67 | 6.75 | +8.1 | **yes** | +0.9 / **+3.3** / **+2.7** / +1.6 |
| pass.through_share_pct | 23.46 | 35.94 | 36.40 | 31.46 | 34.58 | non-monotone | +11.12 | 2.19 | +6.2 | **yes** | **+6.6** / +0.2 / **-2.5** / **+2.2** |
| pass.lofted_share_pct | 15.13 | 25.50 | 24.07 | 25.01 | 24.28 | non-monotone | +9.15 | 1.93 | +5.8 | **yes** | **+7.6** / -1.3 / +0.5 / -0.4 |
| pass.switch_share_pct | 0.17 | 1.07 | 1.14 | 0.84 | 1.55 | non-monotone | +1.38 | 0.62 | +2.7 | **yes** | **+4.3** / +0.1 / -0.4 / +1.6 |
| pass.forward_share_pct | 71.34 | 66.65 | 61.04 | 61.98 | 60.58 | non-monotone | -10.75 | 2.65 | -5.0 | **yes** | -1.9 / **-2.9** / +0.5 / -0.6 |
| pass.mean_length_m | 15.47 | 16.79 | 16.25 | 16.46 | 16.65 | non-monotone | +1.18 | 0.48 | +3.0 | **yes** | **+2.9** / -1.1 / +0.5 / +0.9 |
| pass.completion_pct | 81.94 | 77.49 | 78.49 | 76.53 | 77.26 | non-monotone | -4.68 | 2.20 | -2.6 | **yes** | **-3.7** / +0.8 / -0.9 / +0.3 |
| shot.per_10min | 11 | 9.67 | 5.50 | 4.83 | 6.17 | non-monotone | -4.83 | 2.33 | -2.5 | **yes** | -0.6 / **-3.3** / -0.4 / +0.7 |
| shot.sot_pct | 48.51 | 42.89 | 46.25 | 46.81 | 52.58 | non-monotone | +4.07 | 19.15 | +0.3 | no | -0.4 / +0.3 / +0.0 / +0.3 |
| shot.xg_per_shot | 0.15 | 0.17 | 0.16 | 0.17 | 0.17 | non-monotone | +0.03 | 0.03 | +1.2 | no | +1.4 / -0.3 / +0.4 / -0.0 |
| shot.goals_per_shot | 0.17 | 0.13 | 0.11 | 0.07 | 0.04 | decreasing | -0.12 | 0.07 | -2.1 | **yes** | -0.6 / -0.3 / -1.0 / -0.3 |
| punish.high_turnovers_won_per_10min | 3.67 | 7.17 | 7.33 | 9.17 | 9.17 | increasing (with ties) | +5.50 | 2.23 | +3.0 | **yes** | +1.3 / +0.1 / **+3.3** / +0.0 |
| punish.shot_pct_of_high_turnovers | 54.44 | 27.82 | 34.15 | 16.43 | 17.78 | non-monotone | -36.66 | 15.13 | -3.0 | **yes** | -1.6 / +0.8 / **-2.0** / +0.2 |
| trans.counterpress_pct | 21.29 | 39.41 | 47.70 | 58.07 | 53.24 | non-monotone | +31.96 | 10.08 | +3.9 | **yes** | +1.6 / +0.8 / +1.6 / -1.1 |
| ref.fouls_per_10min | 0 | 0.17 | 0 | 0.17 | 0.17 | non-monotone | +0.17 | 0.22 | +0.9 | no | +1.0 / -1.0 / +1.0 / +0.0 |
| contact.episodes_per_10min | 103.3 | 120 | 115.7 | 116.3 | 125 | non-monotone | +21.67 | 11.92 | +2.2 | **yes** | +1.6 / -0.3 / +0.1 / +1.1 |
| match.goals | 1.83 | 1.17 | 0.67 | 0.50 | 0.33 | decreasing | -1.50 | 0.75 | -2.4 | **yes** | -0.8 / -0.8 / -0.5 / -0.4 |

## Level distinctness: 5v5 CPU vs CPU, same level both sides (10 min x 3 seeds from 1)

No two levels play an identical match.

Distinguishable signature metrics (|legendary - amateur| >= 2 standard errors of the seed-to-seed noise): **17 of 24**.

Adjacent levels, signature metrics that differ by >= 2 standard errors of the two levels' seed noise: amateur -> semi_pro: **14**, semi_pro -> professional: **8**, professional -> world_class: **9**, world_class -> legendary: **2**.

| metric | amateur | semi_pro | professional | world_class | legendary | trend | top - bottom | seed SD | z | distinct | adjacent-step z |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|---|
| def.tackle_attempts_per_10min | 4.33 | 18.15 | 15.17 | 17.97 | 21.83 | non-monotone | +17.51 | 3.12 | +6.9 | **yes** | **+9.5** / -0.9 / +0.8 / +2.0 |
| def.tackles_won_per_10min | 2.33 | 10.99 | 8.67 | 12.31 | 14.50 | non-monotone | +12.17 | 1.84 | +8.1 | **yes** | **+6.8** / -1.1 / **+2.2** / +1.8 |
| def.interceptions_per_10min | 15.81 | 16.82 | 21.33 | 13.31 | 16.83 | non-monotone | +1.02 | 1.80 | +0.7 | no | +0.6 / **+2.8** / **-5.3** / **+3.8** |
| press.closing_down_mean_s | 0.51 | 0.37 | 0.34 | 0.35 | 0.38 | non-monotone | -0.13 | 0.06 | -2.4 | **yes** | **-2.1** / -0.4 / +0.0 / +0.9 |
| press.closing_down_median_s | 0.24 | 0.14 | 0.13 | 0.09 | 0.06 | decreasing | -0.18 | 0.05 | -4.4 | **yes** | **-2.9** / -0.2 / -0.9 / -0.8 |
| press.closing_down_unpressed_pct | 50.71 | 50.24 | 54.74 | 60.19 | 59.94 | non-monotone | +9.24 | 2.18 | +5.2 | **yes** | -0.4 / **+3.1** / **+4.1** / -0.1 |
| press.pressure_share_pct | 25.87 | 29.42 | 23.02 | 20.79 | 19.86 | non-monotone | -6.01 | 1.76 | -4.2 | **yes** | **+4.9** / **-3.7** / -1.1 / -0.6 |
| pass.attempts_per_10min | 111.6 | 146.4 | 167.3 | 183.9 | 182.8 | non-monotone | +71.19 | 8.16 | +10.7 | **yes** | **+9.5** / **+2.6** / **+2.1** / -0.2 |
| pass.through_share_pct | 18.08 | 37.95 | 39.25 | 41.40 | 39.12 | non-monotone | +21.04 | 3.55 | +7.3 | **yes** | **+6.3** / +0.5 / +1.3 / -0.7 |
| pass.lofted_share_pct | 9.32 | 8.72 | 11.97 | 8.87 | 11.35 | non-monotone | +2.03 | 1.48 | +1.7 | no | -0.5 / **+3.5** / **-3.4** / **+2.1** |
| pass.switch_share_pct | 3.18 | 2.83 | 3.96 | 2.34 | 3.56 | non-monotone | +0.37 | 0.87 | +0.5 | no | -0.6 / +1.3 / -1.7 / +1.8 |
| pass.forward_share_pct | 60.32 | 58.07 | 57.52 | 57.20 | 56.89 | decreasing | -3.43 | 3.25 | -1.3 | no | -0.6 / -0.4 / -0.2 / -0.1 |
| pass.mean_length_m | 13.53 | 12.74 | 12.37 | 12.40 | 12.26 | non-monotone | -1.27 | 0.23 | -6.9 | **yes** | **-5.5** / -1.9 / +0.1 / -0.8 |
| pass.completion_pct | 80.43 | 85.37 | 84.40 | 88.68 | 86.88 | non-monotone | +6.45 | 1.66 | +4.7 | **yes** | **+3.2** / -0.5 / **+3.4** / -1.8 |
| shot.per_10min | 18.47 | 15.99 | 16 | 16.80 | 15.50 | non-monotone | -2.97 | 2.01 | -1.8 | no | -1.7 / +0.0 / +0.4 / -0.7 |
| shot.sot_pct | 35.83 | 53.44 | 46.43 | 65.44 | 72.43 | non-monotone | +36.60 | 10.49 | +4.3 | **yes** | **+2.8** / -0.8 / **+2.2** / +0.7 |
| shot.xg_per_shot | 0.16 | 0.20 | 0.18 | 0.20 | 0.21 | non-monotone | +0.06 | 0.01 | +5.4 | **yes** | **+3.0** / -1.4 / +2.0 / +1.4 |
| shot.goals_per_shot | 0.10 | 0.17 | 0.06 | 0.17 | 0.21 | non-monotone | +0.11 | 0.05 | +2.8 | **yes** | **+2.3** / **-2.7** / **+2.3** / +0.9 |
| punish.high_turnovers_won_per_10min | 4.99 | 7.66 | 7.67 | 7.65 | 9.33 | non-monotone | +4.34 | 2.56 | +2.1 | **yes** | +1.3 / +0.0 / -0.0 / +0.8 |
| punish.shot_pct_of_high_turnovers | 74.71 | 47.51 | 42.14 | 47.70 | 40.10 | non-monotone | -34.61 | 14.80 | -2.9 | **yes** | -1.8 / -0.3 / +0.5 / -1.6 |
| trans.counterpress_pct | 22.90 | 40.10 | 45.12 | 41.73 | 44.00 | non-monotone | +21.10 | 5.25 | +4.9 | **yes** | **+3.2** / +1.3 / -1.0 / +0.6 |
| ref.fouls_per_10min | 0.17 | 0.17 | 0 | 0.50 | 0.17 | non-monotone | +0.00 | 0.32 | +0.0 | no | +0.0 / -1.0 / +1.7 / -1.0 |
| contact.episodes_per_10min | 96.83 | 121.9 | 106.3 | 113.5 | 108.3 | non-monotone | +11.50 | 12.60 | +1.1 | no | **+2.6** / **-2.0** / +0.8 / -0.4 |
| match.goals | 1.83 | 2.50 | 1 | 2.83 | 3.17 | non-monotone | +1.33 | 0.81 | +2.0 | **yes** | +1.3 / **-2.1** / **+2.1** / +0.4 |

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
| 5v5_amateur_vs_amateur_10min_3x1 | 17.67 **high** / 19.33 **high** | 39.07 **low** / 32.58 **low** | 0 **low** / 0.33 | 0 **low** / 0 **low** | 0 / 0 | 79.71 / 81.15 |
| 5v5_semi_pro_vs_semi_pro_10min_3x1 | 12.67 **high** / 19.33 **high** | 43.59 / 63.29 **high** | 0.33 / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 84.83 / 85.90 |
| 5v5_professional_vs_professional_10min_3x1 | 14.33 **high** / 17.67 **high** | 54.89 **high** / 37.98 **low** | 0 **low** / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 83.19 / 85.62 |
| 5v5_world_class_vs_world_class_10min_3x1 | 16 **high** / 17.67 **high** | 63.02 **high** / 67.86 **high** | 0.67 / 0.33 | 0 **low** / 0 **low** | 0 / 0 | 88.89 / 88.46 |
| 5v5_legendary_vs_legendary_10min_3x1 | 16.67 **high** / 14.33 **high** | 74.31 **high** / 70.56 **high** | 0.33 / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 87.36 / 86.41 |
| 11v11_amateur_vs_amateur_10min_3x1 | 10.33 **high** / 11.67 **high** | 43.12 **low** / 53.89 | 0 **low** / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 81.91 / 81.97 |
| 11v11_semi_pro_vs_semi_pro_10min_3x1 | 9 **high** / 10.33 **high** | 54.04 / 31.75 **low** | 0 **low** / 0.33 | 0 **low** / 0.33 | 0 / 0 | 76.56 **low** / 78.42 |
| 11v11_professional_vs_professional_10min_3x1 | 5 / 6 | 43.89 **low** / 48.61 | 0 **low** / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 78.28 / 78.70 |
| 11v11_world_class_vs_world_class_10min_3x1 | 3.33 **low** / 6.33 | 61.11 **high** / 32.50 **low** | 0 **low** / 0.33 | 0 **low** / 0 **low** | 0 / 0 | 77.01 **low** / 76.04 **low** |
| 11v11_legendary_vs_legendary_10min_3x1 | 6.33 / 6 | 51.67 / 53.49 | 0.33 / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 77.18 **low** / 77.35 **low** |

## 5v5 amateur vs amateur (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `f1a8a22e37b270c4` | |
| 2 | `c110dbd01ef84de8` | |
| 3 | `fa7778870ade8d30` | |

Match meta (mean over seeds): goals_total = 3.67, open_play_minutes = 10.02, open_play_pct_of_ticks = 92.60, shots_total = 37, ticks_simulated = 38950.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0.33 | **0.17** |
| goals | 1.67 | 2 | **1.83** |
| offsides | 1 | 1 | **1** |
| passes_completed_pct | 84.63 | 85.73 | **85.18** |
| possession_pct | 48.01 | 51.99 | **50** |
| shots | 17.67 | 19.33 | **18.50** |
| shots_on_target | 7 | 6.33 | **6.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 17.67 | 19.33 | **18.50** |
| goals_per_shot | 0.09 | 0.10 | **0.10** |
| mean_distance_m | 12.96 | 13.06 | **13.01** |
| outside_box_pct | 60.04 | 54.60 | **57.32** |
| penalties | 0 | 0 | **0** |
| per_10min | 17.63 | 19.30 | **18.47** |
| sot_pct | 39.07 | 32.58 | **35.83** |
| xg | 2.80 | 3.03 | **2.92** |
| xg_per_10min | 2.80 | 3.03 | **2.91** |
| xg_per_shot | 0.16 | 0.16 | **0.16** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 103.2 | 120.1 | **111.6** |
| clearances_per_10min | 3.33 | 2.66 | **2.99** |
| completion.ground_pct | 83.81 | 85.61 | **84.71** |
| completion.lofted_pct | 38.33 | 24.21 | **31.27** |
| completion.switch_pct | 33.33 | 42.86 | **38.10** |
| completion.through_pct | 85.12 | 88.99 | **87.05** |
| completion_pct | 79.71 | 81.15 | **80.43** |
| forward_share_pct | 60.07 | 60.57 | **60.32** |
| ground_share_pct | 73.54 | 71.67 | **72.60** |
| intercepted_pct | 15.46 | 12.98 | **14.22** |
| lofted_share_pct | 10.02 | 8.62 | **9.32** |
| mean_length_m | 13.51 | 13.55 | **13.53** |
| restart_passes_per_10min | 20.62 | 22.95 | **21.79** |
| switch_share_pct | 1.61 | 4.76 | **3.18** |
| through_share_pct | 16.45 | 19.71 | **18.08** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 11.64 | 14.98 | **13.31** |
| interceptions_per_10min | 15.64 | 15.98 | **15.81** |
| tackle_attempts_per_10min | 4.99 | 3.66 | **4.33** |
| tackle_success_pct | 69.05 | 44.44 | **56.75** |
| tackles_won_per_10min | 3.33 | 1.33 | **2.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.56 | 0.45 | **0.51** |
| closing_down_median_s | 0.29 | 0.19 | **0.24** |
| closing_down_unpressed_pct | 55.29 | 46.12 | **50.71** |
| pressure_share_pct | 24.85 | 26.89 | **25.87** |
| receptions_per_10min | 136.8 | 123.1 | **129.9** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 15.74 | 11.43 | **13.58** |
| goals_within_10s_per_10min | 1.00 | 0.67 | **0.83** |
| high_turnovers_won_per_10min | 5.32 | 4.66 | **4.99** |
| shot_pct_of_high_turnovers | 70.37 | 79.05 | **74.71** |
| shots_within_10s_per_10min | 3.99 | 4.00 | **3.99** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0 | **0.17** |
| fouls | 0 | 0.33 | **0.17** |
| fouls.challenge_per_10min | 0 | 0.33 | **0.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0 | 0.33 | **0.17** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 11.32 | 11.98 | **11.65** |
| controlled_player_episodes_per_10min | 55.24 | 55.57 | **55.40** |
| episodes_per_10min | 96.83 | 96.83 | **96.83** |
| initiated_per_10min | 45.92 | 50.91 | **48.41** |
| off_ball_episodes_per_10min | 73.53 | 73.53 | **73.53** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 19.21 | 36.38 | **27.79** |
| catches | 1.67 | 3 | **2.33** |
| claims_non_save | 0.67 | 1.67 | **1.17** |
| dive.count | 8 | 7.67 | **7.83** |
| dive.down_max_ticks | 40 | 37.67 | **38.83** |
| dive.down_mean_ticks | 18.76 | 16.19 | **17.47** |
| dive.duration_max_ticks | 62.33 | 55.67 | **59** |
| dive.duration_mean_ticks | 35.51 | 31.19 | **33.35** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 7.87 | 0 | **3.94** |
| dive.live_ball_down.airborne_ticks_per_10min | 120.5 | 104.4 | **112.4** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 141.5 | 120.1 | **130.8** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 29.63 | 13.96 | **21.80** |
| dive.live_ball_down_ticks | 171.3 | 134.3 | **152.8** |
| dive.live_ball_down_ticks_per_10min | 171.1 | 134.0 | **152.6** |
| dive.per_10min | 7.99 | 7.65 | **7.82** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 66.28 | 56.56 | **61.42** |
| excursion_mean_s | 0.20 | 0.39 | **0.30** |
| excursions_gt1s_per_10min | 0.33 | 0 | **0.17** |
| gathers | 2.33 | 4.67 | **3.50** |
| goals_conceded | 2 | 1.67 | **1.83** |
| goals_conceded_gk_gt3m_off_line | 2 | 0.33 | **1.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.20 | 1.83 | **2.02** |
| hands.hold_mean_s | 1.71 | 1.04 | **1.38** |
| hands.holds | 2 | 3.33 | **2.67** |
| line_dist_at_conceded_shot_mean_m | 3.90 | 2.30 | **3.10** |
| line_dist_max_m | 5.68 | 5.75 | **5.72** |
| line_dist_mean_m | 2.98 | 3.03 | **3.00** |
| parries | 5.67 | 4.33 | **5** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.07 | 0.06 | **0.07** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 0.67 | 0.67 | **0.67** |
| rush_per_10min | 0.66 | 0.66 | **0.66** |
| saves | 8.67 | 8 | **8.33** |
| tips_over | 1.33 | 0.67 | **1** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 7.53 | 8.42 | **7.98** |
| attacking.anchor_dist_m.forward | 12.67 | 12.45 | **12.56** |
| attacking.anchor_dist_m.goalkeeper | 1.18 | 1.19 | **1.19** |
| attacking.anchor_dist_m.midfielder | 13.83 | 15.09 | **14.46** |
| attacking.anchor_dist_shape_m.defender | 6.48 | 7.01 | **6.74** |
| attacking.anchor_dist_shape_m.forward | 8.75 | 9.02 | **8.88** |
| attacking.anchor_dist_shape_m.midfielder | 8.50 | 9.73 | **9.12** |
| attacking.bbox_area_m2 | 410.1 | 412.9 | **411.5** |
| attacking.bbox_depth_m | 22.46 | 22.67 | **22.56** |
| attacking.bbox_width_m | 18.07 | 17.97 | **18.02** |
| attacking.length_m | 22.46 | 22.67 | **22.56** |
| attacking.nearest_mate_mean_m | 11.80 | 11.79 | **11.80** |
| attacking.nearest_mate_p10_m | 4.66 | 4.49 | **4.57** |
| attacking.pct_of_open_play | 48.74 | 51.26 | **50** |
| attacking.stretch_m | 10.77 | 10.79 | **10.78** |
| attacking.width_m | 18.07 | 17.97 | **18.02** |
| defending.anchor_dist_m.defender | 7.38 | 7.66 | **7.52** |
| defending.anchor_dist_m.forward | 15.59 | 14.57 | **15.08** |
| defending.anchor_dist_m.goalkeeper | 1.43 | 1.38 | **1.40** |
| defending.anchor_dist_m.midfielder | 12.55 | 12.78 | **12.67** |
| defending.anchor_dist_shape_m.defender | 8.28 | 8.26 | **8.27** |
| defending.anchor_dist_shape_m.forward | 9.12 | 8.83 | **8.98** |
| defending.anchor_dist_shape_m.midfielder | 7.30 | 7.72 | **7.51** |
| defending.bbox_area_m2 | 339.4 | 351.0 | **345.2** |
| defending.bbox_depth_m | 18.40 | 18.73 | **18.56** |
| defending.bbox_width_m | 17.64 | 17.85 | **17.74** |
| defending.length_m | 18.40 | 18.73 | **18.56** |
| defending.line_x_std_m | 5.15 | 5.45 | **5.30** |
| defending.line_x_variance_m2 | 42.23 | 46.17 | **44.20** |
| defending.nearest_mate_mean_m | 10.81 | 11.00 | **10.90** |
| defending.nearest_mate_p10_m | 4.37 | 4.51 | **4.44** |
| defending.pct_of_open_play | 51.26 | 48.74 | **50** |
| defending.pct_outfield_behind_ball | 65.76 | 66.91 | **66.33** |
| defending.stretch_m | 9.41 | 9.52 | **9.47** |
| defending.swarm2_pct | 0.43 | 0.42 | **0.43** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 17.64 | 17.85 | **17.74** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 13.65 | 12.98 | **13.31** |
| counterpress_pct | 25.01 | 20.79 | **22.90** |
| forward_recovery_speed_mps_0_5s | 6.61 | 6.60 | **6.60** |
| forward_sprint_share_0_5s | 64.01 | 63.24 | **63.62** |
| forward_sprint_share_0_5s_7mps | 51.58 | 50.21 | **50.89** |
| forwards_staying_high_mean | 0.75 | 0.80 | **0.78** |
| in_shape_at_turnover_pct | 50.83 | 49.49 | **50.16** |
| mid_recovery_speed_mps_0_5s | 6.52 | 6.62 | **6.57** |
| mid_sprint_share_0_5s | 63.06 | 65.06 | **64.06** |
| mid_sprint_share_0_5s_7mps | 51.73 | 52.72 | **52.22** |
| outfield_stamina_end_permille | 970.3 | 937.1 | **953.7** |
| pct_outfield_behind_ball_at_3s | 60.67 | 52.84 | **56.76** |
| pct_outfield_behind_ball_at_6s | 64.60 | 52.71 | **58.65** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 16.66 | 19.37 | **18.01** |
| time_to_shape_s | 1.26 | 1.18 | **1.22** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 26.44 | 31.75 | **29.09** |
| time_to_shape_static_s | 1.32 | 0.70 | **1.01** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.10 | 20.09 | **19.60** |
| cluster_pct | 3.51 | 2.30 | **2.91** |
| depth_m | 22.63 | 23.40 | **23.02** |
| forward_options_mean | 0.31 | 0.29 | **0.30** |
| nearest_option_dist_m | 12.85 | 12.60 | **12.73** |
| open_options_mean | 1.43 | 1.41 | **1.42** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 64.05 | 67.87 | **65.96** |
| passes_completed_tracked | 80.67 | 95 | **87.83** |
| release_pass_completed_pct | 85 | 82.22 | **83.61** |
| releases_per_10min | 4.33 | 6.66 | **5.49** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 3.33 | 2.66 | **2.99** |
| ticks_with_le1_option_pct | 49.57 | 49.32 | **49.45** |
| width_m | 17.48 | 17.74 | **17.61** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.65 | 10.81 | **10.73** |
| accel_gt10_pct | 49.16 | 49.29 | **49.23** |
| accel_mean_mps2 | 10.64 | 10.79 | **10.72** |
| class_time_pct.0 | 11.49 | 12.12 | **11.80** |
| class_time_pct.1 | 7.62 | 6.91 | **7.27** |
| class_time_pct.2 | 64.95 | 65.46 | **65.20** |
| class_time_pct.3 | 15.94 | 15.51 | **15.73** |
| dspeed_max_mps_per_tick | 4.10 | 4.05 | **4.08** |
| heading_change_p95_deg_per_tick_gt3mps | 3.38 | 3.41 | **3.39** |
| heading_change_pct.0_10 | 99.46 | 99.46 | **99.46** |
| heading_change_pct.10_45 | 0.51 | 0.51 | **0.51** |
| heading_change_pct.45_90 | 0.03 | 0.03 | **0.03** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 13.71 | 14.17 | **13.94** |
| lateral_accel_mean_mps2 | 7.95 | 8.02 | **7.99** |
| reversals_per_player_min | 0.03 | 0.01 | **0.02** |
| side_flips_by_class.0_per_player_min | 94.97 | 96.25 | **95.61** |
| side_flips_by_class.0_share_pct | 34.51 | 37.48 | **36.00** |
| side_flips_by_class.1_per_player_min | 41.71 | 39.95 | **40.83** |
| side_flips_by_class.1_share_pct | 10.04 | 8.85 | **9.45** |
| side_flips_by_class.2_per_player_min | 21.34 | 20.71 | **21.02** |
| side_flips_by_class.2_share_pct | 43.77 | 43.55 | **43.66** |
| side_flips_by_class.3_per_player_min | 23.20 | 20.25 | **21.73** |
| side_flips_by_class.3_share_pct | 11.68 | 10.12 | **10.90** |
| side_flips_cause.desired_per_player_min | 11.67 | 12.25 | **11.96** |
| side_flips_cause.filter_per_player_min | 16.42 | 15.37 | **15.89** |
| side_flips_cause.limiter_per_player_min | 1.94 | 1.95 | **1.95** |
| side_flips_cause.sampler_per_player_min | 1.61 | 1.56 | **1.59** |
| side_flips_per_player_min | 31.65 | 31.13 | **31.39** |
| side_flips_schmitt_per_player_min | 35.51 | 34.77 | **35.14** |
| side_flips_speed_ge3_per_player_min | 41.99 | 40.91 | **41.45** |
| side_flips_speed_lt3_per_player_min | 10.24 | 10.12 | **10.18** |
| speed_oscillation_pct | 4.09 | 4.06 | **4.07** |
| turn_rate_mean_deg_per_s | 99.06 | 98.40 | **98.73** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.03 | 0.03 | **0.03** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 2.40 | 2.40 | **2.40** |
| any.stuck_mean_ticks | 26.95 | 26.95 | **26.95** |
| any.stuck_pairs | 9.33 | 9.33 | **9.33** |
| any.ticks_gt1cm_per_min | 7.55 | 7.55 | **7.55** |
| any.ticks_per_min | 29.77 | 29.77 | **29.77** |
| correction_vel_corrected_p50_mps | 0.65 | 0.80 | **0.72** |
| correction_vel_corrected_p99_mps | 9.25 | 11.14 | **10.19** |
| correction_vel_corrected_pct | 0.09 | 0.10 | **0.09** |
| correction_vel_max_mps | 10.30 | 12.75 | **11.53** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.07 | 0.08 | **0.07** |
| opponent.depth_max_m | 0.03 | 0.03 | **0.03** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 2.40 | 2.40 | **2.40** |
| opponent.stuck_mean_ticks | 26.95 | 26.95 | **26.95** |
| opponent.stuck_pairs | 9.33 | 9.33 | **9.33** |
| opponent.ticks_gt1cm_per_min | 7.55 | 7.55 | **7.55** |
| opponent.ticks_per_min | 29.77 | 29.77 | **29.77** |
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
| depth.carrier_episode_mean_ticks | 21.07 | 21.07 | **21.07** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 980.3 | 980.3 | **980.3** |
| depth.max_cm | 3.38 | 3.38 | **3.38** |
| depth.mean_cm | 0.66 | 0.66 | **0.66** |
| depth.onset_closing_speed_deep_mean_mps | 16.52 | 16.52 | **16.52** |
| depth.onset_closing_speed_mean_mps | 3.80 | 3.80 | **3.80** |
| depth.onset_closing_speed_shallow_mean_mps | 3.67 | 3.67 | **3.67** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 35.46 | 34.91 | **35.18** |
| dual_chaser_pct_of_loose | 14.25 | 14.61 | **14.43** |
| dual_chaser_ticks_per_min | 304.0 | 311.6 | **307.8** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.12 | 0.13 | **0.13** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 5.67 | 5.67 | **5.67** |
| headers_clear | 0.33 | 1.33 | **0.83** |
| headers_pass | 4.33 | 2.67 | **3.50** |
| headers_shot | 1 | 1.67 | **1.33** |
| jumps_gk | 10.33 | 9.67 | **10** |
| jumps_outfield | 15.33 | 15.33 | **15.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 22.56 | 18.56 | 31-46 |
| width_m | 18.02 | 17.74 | 35-48 |
| stretch_m | 10.78 | 9.47 | 7-16 |
| nearest_mate_mean_m | 11.80 | 10.90 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.57 | 4.44 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 semi_pro vs semi_pro (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty semi_pro --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `8d6903bffa1e730d` | |
| 2 | `e8944e66d47412ee` | |
| 3 | `3f4ae79ecfa4b781` | |

Match meta (mean over seeds): goals_total = 5, open_play_minutes = 10.01, open_play_pct_of_ticks = 93.09, shots_total = 32, ticks_simulated = 38700.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 0 | **0.17** |
| goals | 2 | 3 | **2.50** |
| offsides | 1 | 0.67 | **0.83** |
| passes_completed_pct | 86.07 | 86.39 | **86.23** |
| possession_pct | 49.64 | 50.36 | **50** |
| shots | 12.67 | 19.33 | **16** |
| shots_on_target | 5.33 | 12.33 | **8.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 12.67 | 19.33 | **16** |
| goals_per_shot | 0.16 | 0.17 | **0.17** |
| mean_distance_m | 11.65 | 10.18 | **10.91** |
| outside_box_pct | 41.28 | 25.09 | **33.18** |
| penalties | 0 | 0 | **0** |
| per_10min | 12.66 | 19.32 | **15.99** |
| sot_pct | 43.59 | 63.29 | **53.44** |
| xg | 2.21 | 4.15 | **3.18** |
| xg_per_10min | 2.21 | 4.15 | **3.18** |
| xg_per_shot | 0.18 | 0.21 | **0.20** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 140.9 | 151.9 | **146.4** |
| clearances_per_10min | 6.66 | 5.66 | **6.16** |
| completion.ground_pct | 92.52 | 91.77 | **92.15** |
| completion.lofted_pct | 35.40 | 36.17 | **35.78** |
| completion.switch_pct | 71.67 | 91.67 | **81.67** |
| completion.through_pct | 85.05 | 89.39 | **87.22** |
| completion_pct | 84.83 | 85.90 | **85.37** |
| forward_share_pct | 59.20 | 56.93 | **58.07** |
| ground_share_pct | 53.79 | 52.87 | **53.33** |
| intercepted_pct | 11.62 | 11.45 | **11.53** |
| lofted_share_pct | 8.53 | 8.92 | **8.72** |
| mean_length_m | 12.83 | 12.66 | **12.74** |
| restart_passes_per_10min | 13.99 | 15.99 | **14.99** |
| switch_share_pct | 3.08 | 2.59 | **2.83** |
| through_share_pct | 37.69 | 38.21 | **37.95** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 17.65 | 15.99 | **16.82** |
| interceptions_per_10min | 17.32 | 16.32 | **16.82** |
| tackle_attempts_per_10min | 16.99 | 19.32 | **18.15** |
| tackle_success_pct | 58.30 | 62.08 | **60.19** |
| tackles_won_per_10min | 9.99 | 11.99 | **10.99** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.37 | 0.37 | **0.37** |
| closing_down_median_s | 0.12 | 0.17 | **0.14** |
| closing_down_unpressed_pct | 53.57 | 46.90 | **50.24** |
| pressure_share_pct | 28.53 | 30.30 | **29.42** |
| receptions_per_10min | 174.9 | 161.9 | **168.4** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 3.70 | 9.52 | **6.61** |
| goals_within_10s_per_10min | 0.33 | 0.67 | **0.50** |
| high_turnovers_won_per_10min | 7.00 | 8.33 | **7.66** |
| shot_pct_of_high_turnovers | 33.12 | 61.90 | **47.51** |
| shots_within_10s_per_10min | 2.33 | 5.00 | **3.66** |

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
| carrier_episodes_per_10min | 14.66 | 14.32 | **14.49** |
| controlled_player_episodes_per_10min | 64.30 | 63.63 | **63.96** |
| episodes_per_10min | 121.9 | 121.9 | **121.9** |
| initiated_per_10min | 63.30 | 58.63 | **60.96** |
| off_ball_episodes_per_10min | 92.94 | 92.94 | **92.94** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 42.69 | 56.55 | **49.62** |
| catches | 5.33 | 4 | **4.67** |
| claims_non_save | 2 | 2 | **2** |
| dive.count | 12.33 | 6 | **9.17** |
| dive.down_max_ticks | 38 | 31 | **34.50** |
| dive.down_mean_ticks | 18.73 | 17.34 | **18.03** |
| dive.duration_max_ticks | 51.67 | 39 | **45.33** |
| dive.duration_mean_ticks | 27.57 | 28.75 | **28.16** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 11.11 | 15 | **13.06** |
| dive.live_ball_down.airborne_ticks_per_10min | 142.6 | 65.63 | **104.1** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 160.9 | 82.62 | **121.8** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0.33 | 0 | **0.17** |
| dive.live_ball_down.scramble_ticks_per_10min | 25.65 | 9.66 | **17.65** |
| dive.live_ball_down_ticks | 187 | 92.33 | **139.7** |
| dive.live_ball_down_ticks_per_10min | 186.9 | 92.28 | **139.6** |
| dive.per_10min | 12.33 | 6.00 | **9.16** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 53.44 | 54.73 | **54.09** |
| excursion_mean_s | 0.20 | 0.19 | **0.19** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 7.33 | 6 | **6.67** |
| goals_conceded | 3 | 2 | **2.50** |
| goals_conceded_gk_gt3m_off_line | 1.67 | 1.67 | **1.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.98 | 1.59 | **1.79** |
| hands.hold_mean_s | 1.40 | 1.04 | **1.22** |
| hands.holds | 6 | 4.33 | **5.17** |
| line_dist_at_conceded_shot_mean_m | 2.45 | 3.51 | **2.98** |
| line_dist_max_m | 5.56 | 5.72 | **5.64** |
| line_dist_mean_m | 3.00 | 3.06 | **3.03** |
| parries | 5.33 | 2 | **3.67** |
| parry_central_rest_pct | 4.76 | 0 | **2.38** |
| pct_outside_6yd | 0.03 | 0.03 | **0.03** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.33 | 0.33 | **0.33** |
| rush_per_10min | 0.33 | 0.33 | **0.33** |
| saves | 12 | 7 | **9.50** |
| tips_over | 1.33 | 1 | **1.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 7.01 | 7.87 | **7.44** |
| attacking.anchor_dist_m.forward | 13.93 | 13.41 | **13.67** |
| attacking.anchor_dist_m.goalkeeper | 1.21 | 1.16 | **1.19** |
| attacking.anchor_dist_m.midfielder | 17.05 | 19.02 | **18.04** |
| attacking.anchor_dist_shape_m.defender | 6.67 | 7.26 | **6.97** |
| attacking.anchor_dist_shape_m.forward | 9.40 | 9.46 | **9.43** |
| attacking.anchor_dist_shape_m.midfielder | 11.87 | 13.55 | **12.71** |
| attacking.bbox_area_m2 | 372.3 | 362.7 | **367.5** |
| attacking.bbox_depth_m | 21.53 | 21.32 | **21.43** |
| attacking.bbox_width_m | 16.97 | 16.79 | **16.88** |
| attacking.length_m | 21.53 | 21.32 | **21.43** |
| attacking.nearest_mate_mean_m | 11.12 | 10.89 | **11.00** |
| attacking.nearest_mate_p10_m | 4.07 | 3.74 | **3.90** |
| attacking.pct_of_open_play | 49.88 | 50.12 | **50** |
| attacking.stretch_m | 10.20 | 10.11 | **10.15** |
| attacking.width_m | 16.97 | 16.79 | **16.88** |
| defending.anchor_dist_m.defender | 7.47 | 7.63 | **7.55** |
| defending.anchor_dist_m.forward | 16.93 | 15.81 | **16.37** |
| defending.anchor_dist_m.goalkeeper | 1.42 | 1.35 | **1.38** |
| defending.anchor_dist_m.midfielder | 16.24 | 16.63 | **16.44** |
| defending.anchor_dist_shape_m.defender | 8.75 | 8.67 | **8.71** |
| defending.anchor_dist_shape_m.forward | 9.78 | 9.75 | **9.76** |
| defending.anchor_dist_shape_m.midfielder | 11.02 | 11.77 | **11.39** |
| defending.bbox_area_m2 | 278.5 | 298.2 | **288.3** |
| defending.bbox_depth_m | 17.04 | 18.08 | **17.56** |
| defending.bbox_width_m | 16.13 | 16.17 | **16.15** |
| defending.length_m | 17.04 | 18.08 | **17.56** |
| defending.line_x_std_m | 4.96 | 5.55 | **5.26** |
| defending.line_x_variance_m2 | 42.95 | 52.08 | **47.51** |
| defending.nearest_mate_mean_m | 9.74 | 9.99 | **9.87** |
| defending.nearest_mate_p10_m | 3.94 | 4.00 | **3.97** |
| defending.pct_of_open_play | 50.12 | 49.88 | **50** |
| defending.pct_outfield_behind_ball | 63.67 | 67.76 | **65.72** |
| defending.stretch_m | 8.74 | 9.02 | **8.88** |
| defending.swarm2_pct | 1.20 | 0.81 | **1.01** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.13 | 16.17 | **16.15** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 28.98 | 26.31 | **27.65** |
| counterpress_pct | 36.39 | 43.82 | **40.10** |
| forward_recovery_speed_mps_0_5s | 6.52 | 6.55 | **6.54** |
| forward_sprint_share_0_5s | 61.81 | 62.19 | **62.00** |
| forward_sprint_share_0_5s_7mps | 48.38 | 47.91 | **48.14** |
| forwards_staying_high_mean | 0.79 | 0.61 | **0.70** |
| in_shape_at_turnover_pct | 53.34 | 54.03 | **53.69** |
| mid_recovery_speed_mps_0_5s | 6.38 | 6.49 | **6.43** |
| mid_sprint_share_0_5s | 62.01 | 62.53 | **62.27** |
| mid_sprint_share_0_5s_7mps | 49.18 | 50.30 | **49.74** |
| outfield_stamina_end_permille | 860.5 | 890.8 | **875.7** |
| pct_outfield_behind_ball_at_3s | 54.09 | 63.39 | **58.74** |
| pct_outfield_behind_ball_at_6s | 69.84 | 70.00 | **69.92** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 17.88 | 15.66 | **16.77** |
| time_to_shape_s | 1.07 | 0.94 | **1.00** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 29.90 | 23.17 | **26.53** |
| time_to_shape_static_s | 0.77 | 0.84 | **0.80** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.36 | 22.35 | **21.85** |
| cluster_pct | 3.96 | 5.17 | **4.57** |
| depth_m | 22.53 | 22.55 | **22.54** |
| forward_options_mean | 0.24 | 0.22 | **0.23** |
| nearest_option_dist_m | 12.66 | 12.76 | **12.71** |
| open_options_mean | 1.30 | 1.22 | **1.26** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 65.09 | 69.98 | **67.53** |
| passes_completed_tracked | 113.7 | 125 | **119.3** |
| release_pass_completed_pct | 71.01 | 75.09 | **73.05** |
| releases_per_10min | 11.99 | 13.33 | **12.66** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 2.33 | 3.33 | **2.83** |
| ticks_with_le1_option_pct | 54.93 | 59.09 | **57.01** |
| width_m | 16.80 | 16.24 | **16.52** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.98 | 11.03 | **11.00** |
| accel_gt10_pct | 50.95 | 51.16 | **51.06** |
| accel_mean_mps2 | 10.91 | 10.98 | **10.94** |
| class_time_pct.0 | 11.97 | 11.99 | **11.98** |
| class_time_pct.1 | 7.93 | 7.65 | **7.79** |
| class_time_pct.2 | 65.68 | 65.48 | **65.58** |
| class_time_pct.3 | 14.41 | 14.88 | **14.65** |
| dspeed_max_mps_per_tick | 4.28 | 4.24 | **4.26** |
| heading_change_p95_deg_per_tick_gt3mps | 3.40 | 3.43 | **3.41** |
| heading_change_pct.0_10 | 99.39 | 99.38 | **99.38** |
| heading_change_pct.10_45 | 0.59 | 0.59 | **0.59** |
| heading_change_pct.45_90 | 0.03 | 0.03 | **0.03** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 17.76 | 18.10 | **17.93** |
| lateral_accel_mean_mps2 | 8.26 | 8.49 | **8.37** |
| reversals_per_player_min | 0.02 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 111.4 | 116.9 | **114.1** |
| side_flips_by_class.0_share_pct | 35.60 | 37.14 | **36.37** |
| side_flips_by_class.1_per_player_min | 46.51 | 41.62 | **44.07** |
| side_flips_by_class.1_share_pct | 9.84 | 8.38 | **9.11** |
| side_flips_by_class.2_per_player_min | 25.85 | 25.84 | **25.84** |
| side_flips_by_class.2_share_pct | 45.34 | 44.84 | **45.09** |
| side_flips_by_class.3_per_player_min | 23.91 | 24.54 | **24.23** |
| side_flips_by_class.3_share_pct | 9.22 | 9.64 | **9.43** |
| side_flips_cause.desired_per_player_min | 14.87 | 15.43 | **15.15** |
| side_flips_cause.filter_per_player_min | 18.16 | 17.73 | **17.94** |
| side_flips_cause.limiter_per_player_min | 2.66 | 2.49 | **2.57** |
| side_flips_cause.sampler_per_player_min | 1.76 | 2.10 | **1.93** |
| side_flips_per_player_min | 37.45 | 37.75 | **37.60** |
| side_flips_schmitt_per_player_min | 39.04 | 39.30 | **39.17** |
| side_flips_speed_ge3_per_player_min | 48.54 | 49.57 | **49.05** |
| side_flips_speed_lt3_per_player_min | 13.51 | 12.13 | **12.82** |
| speed_oscillation_pct | 4.50 | 4.47 | **4.48** |
| turn_rate_mean_deg_per_s | 102.8 | 103.1 | **103.0** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 3.20 | 3.20 | **3.20** |
| any.stuck_mean_ticks | 28.60 | 28.60 | **28.60** |
| any.stuck_pairs | 12 | 12 | **12** |
| any.ticks_gt1cm_per_min | 13.03 | 13.03 | **13.03** |
| any.ticks_per_min | 42.98 | 42.98 | **42.98** |
| correction_vel_corrected_p50_mps | 0.62 | 0.61 | **0.61** |
| correction_vel_corrected_p99_mps | 12.68 | 12.93 | **12.80** |
| correction_vel_corrected_pct | 0.14 | 0.12 | **0.13** |
| correction_vel_max_mps | 14.04 | 13.51 | **13.77** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.11 | 0.10 | **0.11** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 3.16 | 3.16 | **3.16** |
| opponent.stuck_mean_ticks | 28.60 | 28.60 | **28.60** |
| opponent.stuck_pairs | 12 | 12 | **12** |
| opponent.ticks_gt1cm_per_min | 13.03 | 13.03 | **13.03** |
| opponent.ticks_per_min | 42.95 | 42.95 | **42.95** |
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
| depth.carrier_episode_mean_ticks | 9.24 | 9.24 | **9.24** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 1248.9 | 1248.9 | **1248.9** |
| depth.max_cm | 2.03 | 2.03 | **2.03** |
| depth.mean_cm | 0.72 | 0.72 | **0.72** |
| depth.onset_closing_speed_mean_mps | 2.11 | 2.11 | **2.11** |
| depth.onset_closing_speed_shallow_mean_mps | 2.11 | 2.11 | **2.11** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 37.67 | 37.26 | **37.46** |
| dual_chaser_pct_of_loose | 18.89 | 17.43 | **18.16** |
| dual_chaser_ticks_per_min | 367.1 | 338.7 | **352.9** |
| engagers3_pct_of_carrier_ticks | 0.07 | 0.02 | **0.05** |
| engagers3_ticks_per_min | 0.60 | 0.20 | **0.40** |
| mark_steal_per_defender_min | 0.25 | 0.29 | **0.27** |
| max_simultaneous_chasers | 4.67 | 4.67 | **4.67** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 5.67 | 6.67 | **6.17** |
| headers_clear | 0.67 | 1 | **0.83** |
| headers_pass | 4 | 3.33 | **3.67** |
| headers_shot | 1 | 2.33 | **1.67** |
| jumps_gk | 11 | 7 | **9** |
| jumps_outfield | 14.67 | 15 | **14.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 21.43 | 17.56 | 31-46 |
| width_m | 16.88 | 16.15 | 35-48 |
| stretch_m | 10.15 | 8.88 | 7-16 |
| nearest_mate_mean_m | 11.00 | 9.87 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.90 | 3.97 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `2af487210a6edd01` | |
| 2 | `05831ea3aeef2bf4` | |
| 3 | `7306539e3bcfbbeb` | |

Match meta (mean over seeds): goals_total = 2, open_play_minutes = 10, open_play_pct_of_ticks = 95.34, shots_total = 32, ticks_simulated = 37769.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 0.67 | 1.33 | **1** |
| offsides | 0.67 | 1.67 | **1.17** |
| passes_completed_pct | 86.08 | 88.68 | **87.38** |
| possession_pct | 46.83 | 53.17 | **50** |
| shots | 14.33 | 17.67 | **16** |
| shots_on_target | 8.33 | 6.67 | **7.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 14.33 | 17.67 | **16** |
| goals_per_shot | 0.04 | 0.08 | **0.06** |
| mean_distance_m | 11.24 | 11.31 | **11.27** |
| outside_box_pct | 46.57 | 40.16 | **43.36** |
| penalties | 0 | 0 | **0** |
| per_10min | 14.33 | 17.67 | **16** |
| sot_pct | 54.89 | 37.98 | **46.43** |
| xg | 2.69 | 3.13 | **2.91** |
| xg_per_10min | 2.69 | 3.13 | **2.91** |
| xg_per_shot | 0.18 | 0.18 | **0.18** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 156 | 178.7 | **167.3** |
| clearances_per_10min | 6 | 3.67 | **4.83** |
| completion.ground_pct | 90.52 | 95.66 | **93.09** |
| completion.lofted_pct | 41.03 | 31.83 | **36.43** |
| completion.switch_pct | 68.06 | 60.16 | **64.11** |
| completion.through_pct | 87.52 | 88.96 | **88.24** |
| completion_pct | 83.19 | 85.62 | **84.40** |
| forward_share_pct | 56.98 | 58.07 | **57.52** |
| ground_share_pct | 47.49 | 50.06 | **48.78** |
| intercepted_pct | 13.86 | 11.92 | **12.89** |
| lofted_share_pct | 12.16 | 11.78 | **11.97** |
| mean_length_m | 12.32 | 12.43 | **12.37** |
| restart_passes_per_10min | 15.67 | 13.67 | **14.67** |
| switch_share_pct | 3.17 | 4.75 | **3.96** |
| through_share_pct | 40.34 | 38.16 | **39.25** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 16.33 | 18.33 | **17.33** |
| interceptions_per_10min | 21 | 21.67 | **21.33** |
| tackle_attempts_per_10min | 17.67 | 12.67 | **15.17** |
| tackle_success_pct | 51.32 | 69.35 | **60.33** |
| tackles_won_per_10min | 8.67 | 8.67 | **8.67** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.33 | 0.35 | **0.34** |
| closing_down_median_s | 0.08 | 0.19 | **0.13** |
| closing_down_unpressed_pct | 54.28 | 55.20 | **54.74** |
| pressure_share_pct | 24.92 | 21.11 | **23.02** |
| receptions_per_10min | 200 | 174.7 | **187.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 13.33 | 3.33 | **8.33** |
| goals_within_10s_per_10min | 0.67 | 0.33 | **0.50** |
| high_turnovers_won_per_10min | 5.67 | 9.67 | **7.67** |
| shot_pct_of_high_turnovers | 51.43 | 32.86 | **42.14** |
| shots_within_10s_per_10min | 3 | 3.33 | **3.17** |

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
| carrier_episodes_per_10min | 12 | 14.33 | **13.17** |
| controlled_player_episodes_per_10min | 50.67 | 50.67 | **50.67** |
| episodes_per_10min | 106.3 | 106.3 | **106.3** |
| initiated_per_10min | 49.33 | 57 | **53.17** |
| off_ball_episodes_per_10min | 80 | 80 | **80** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 36.87 | 56.94 | **46.91** |
| catches | 3.33 | 6.67 | **5** |
| claims_non_save | 1.33 | 0.33 | **0.83** |
| dive.count | 9 | 10 | **9.50** |
| dive.down_max_ticks | 41 | 40.67 | **40.83** |
| dive.down_mean_ticks | 16.44 | 17.95 | **17.19** |
| dive.duration_max_ticks | 60 | 58 | **59** |
| dive.duration_mean_ticks | 29.82 | 31.17 | **30.49** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 6.06 | 3.70 | **4.88** |
| dive.live_ball_down.airborne_ticks_per_10min | 123.7 | 118.7 | **121.2** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 143 | 125.3 | **134.2** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 30.33 | 15 | **22.67** |
| dive.live_ball_down_ticks | 173.3 | 140.3 | **156.8** |
| dive.live_ball_down_ticks_per_10min | 173.3 | 140.3 | **156.8** |
| dive.per_10min | 9 | 10 | **9.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 57.89 | 62.35 | **60.12** |
| excursion_mean_s | 0.72 | 0.21 | **0.46** |
| excursions_gt1s_per_10min | 0.67 | 0 | **0.33** |
| gathers | 4.67 | 7 | **5.83** |
| goals_conceded | 1.33 | 0.67 | **1** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 0.33 | **0.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.16 | 2.09 | **2.12** |
| hands.hold_mean_s | 1.36 | 1.27 | **1.31** |
| hands.holds | 3.67 | 7 | **5.33** |
| line_dist_at_conceded_shot_mean_m | 1.89 | 2.30 | **2.10** |
| line_dist_max_m | 7.79 | 5.60 | **6.69** |
| line_dist_mean_m | 3.02 | 3.06 | **3.04** |
| parries | 5.67 | 3.67 | **4.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.17 | 0.04 | **0.10** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 1 | 0.33 | **0.67** |
| rush_per_10min | 1 | 0.33 | **0.67** |
| saves | 9.67 | 11 | **10.33** |
| tips_over | 0.67 | 0.67 | **0.67** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 7.20 | 7.31 | **7.25** |
| attacking.anchor_dist_m.forward | 14.36 | 13.95 | **14.15** |
| attacking.anchor_dist_m.goalkeeper | 1.21 | 1.17 | **1.19** |
| attacking.anchor_dist_m.midfielder | 16.60 | 16.54 | **16.57** |
| attacking.anchor_dist_shape_m.defender | 7.14 | 7.18 | **7.16** |
| attacking.anchor_dist_shape_m.forward | 10.16 | 10.28 | **10.22** |
| attacking.anchor_dist_shape_m.midfielder | 11.11 | 11.15 | **11.13** |
| attacking.bbox_area_m2 | 348.8 | 363.3 | **356.0** |
| attacking.bbox_depth_m | 21.07 | 21.63 | **21.35** |
| attacking.bbox_width_m | 16.12 | 16.42 | **16.27** |
| attacking.length_m | 21.07 | 21.63 | **21.35** |
| attacking.nearest_mate_mean_m | 10.68 | 10.89 | **10.79** |
| attacking.nearest_mate_p10_m | 3.71 | 3.83 | **3.77** |
| attacking.pct_of_open_play | 46.83 | 53.17 | **50** |
| attacking.stretch_m | 9.86 | 10.11 | **9.99** |
| attacking.width_m | 16.12 | 16.42 | **16.27** |
| defending.anchor_dist_m.defender | 7.65 | 7.07 | **7.36** |
| defending.anchor_dist_m.forward | 17.31 | 15.59 | **16.45** |
| defending.anchor_dist_m.goalkeeper | 1.45 | 1.40 | **1.42** |
| defending.anchor_dist_m.midfielder | 16.17 | 15.05 | **15.61** |
| defending.anchor_dist_shape_m.defender | 8.83 | 8.37 | **8.60** |
| defending.anchor_dist_shape_m.forward | 10.88 | 9.88 | **10.38** |
| defending.anchor_dist_shape_m.midfielder | 11.04 | 10.04 | **10.54** |
| defending.bbox_area_m2 | 281.2 | 302.0 | **291.6** |
| defending.bbox_depth_m | 16.91 | 18.60 | **17.75** |
| defending.bbox_width_m | 16.19 | 16.00 | **16.10** |
| defending.length_m | 16.91 | 18.60 | **17.75** |
| defending.line_x_std_m | 5.47 | 5.86 | **5.67** |
| defending.line_x_variance_m2 | 49.55 | 57.38 | **53.46** |
| defending.nearest_mate_mean_m | 9.61 | 10.02 | **9.82** |
| defending.nearest_mate_p10_m | 3.46 | 3.64 | **3.55** |
| defending.pct_of_open_play | 53.17 | 46.83 | **50** |
| defending.pct_outfield_behind_ball | 64.88 | 64.95 | **64.91** |
| defending.stretch_m | 8.74 | 9.17 | **8.96** |
| defending.swarm2_pct | 0.70 | 0.29 | **0.49** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.19 | 16.00 | **16.10** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 30.67 | 26.67 | **28.67** |
| counterpress_pct | 46.90 | 43.33 | **45.12** |
| forward_recovery_speed_mps_0_5s | 6.30 | 6.46 | **6.38** |
| forward_sprint_share_0_5s | 59.18 | 62.45 | **60.82** |
| forward_sprint_share_0_5s_7mps | 44.40 | 47.22 | **45.81** |
| forwards_staying_high_mean | 0.74 | 0.70 | **0.72** |
| in_shape_at_turnover_pct | 64.87 | 46.63 | **55.75** |
| mid_recovery_speed_mps_0_5s | 6.26 | 6.36 | **6.31** |
| mid_sprint_share_0_5s | 59.55 | 61.39 | **60.47** |
| mid_sprint_share_0_5s_7mps | 46.74 | 47.74 | **47.24** |
| outfield_stamina_end_permille | 813.6 | 795.5 | **804.5** |
| pct_outfield_behind_ball_at_3s | 65.99 | 60.89 | **63.44** |
| pct_outfield_behind_ball_at_6s | 63.84 | 67.34 | **65.59** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 14.32 | 20.44 | **17.38** |
| time_to_shape_s | 0.60 | 1.12 | **0.86** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 24.17 | 25.56 | **24.86** |
| time_to_shape_static_s | 0.61 | 0.92 | **0.76** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.95 | 22.21 | **21.08** |
| cluster_pct | 6.50 | 5.88 | **6.19** |
| depth_m | 21.74 | 22.13 | **21.94** |
| forward_options_mean | 0.26 | 0.21 | **0.24** |
| nearest_option_dist_m | 12.49 | 12.54 | **12.52** |
| open_options_mean | 1.32 | 1.27 | **1.29** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 67.66 | 65.35 | **66.50** |
| passes_completed_tracked | 123.7 | 146.7 | **135.2** |
| release_pass_completed_pct | 65.19 | 75.98 | **70.59** |
| releases_per_10min | 20 | 20.33 | **20.17** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 4.33 | 4.33 | **4.33** |
| ticks_with_le1_option_pct | 55.20 | 56.50 | **55.85** |
| width_m | 15.47 | 15.63 | **15.55** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.09 | 11.14 | **11.12** |
| accel_gt10_pct | 52.11 | 51.80 | **51.96** |
| accel_mean_mps2 | 11.04 | 11.09 | **11.06** |
| class_time_pct.0 | 11.96 | 12.76 | **12.36** |
| class_time_pct.1 | 8.24 | 7.04 | **7.64** |
| class_time_pct.2 | 66.02 | 66.22 | **66.12** |
| class_time_pct.3 | 13.78 | 13.98 | **13.88** |
| dspeed_max_mps_per_tick | 4.17 | 4.18 | **4.18** |
| heading_change_p95_deg_per_tick_gt3mps | 3.42 | 3.47 | **3.44** |
| heading_change_pct.0_10 | 99.42 | 99.38 | **99.40** |
| heading_change_pct.10_45 | 0.56 | 0.59 | **0.58** |
| heading_change_pct.45_90 | 0.02 | 0.03 | **0.02** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 17.78 | 18.36 | **18.07** |
| lateral_accel_mean_mps2 | 8.36 | 8.49 | **8.43** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 115.4 | 113.0 | **114.2** |
| side_flips_by_class.0_share_pct | 36.21 | 37.43 | **36.82** |
| side_flips_by_class.1_per_player_min | 49.83 | 46.84 | **48.34** |
| side_flips_by_class.1_share_pct | 10.79 | 8.59 | **9.69** |
| side_flips_by_class.2_per_player_min | 25.42 | 26.42 | **25.92** |
| side_flips_by_class.2_share_pct | 44.01 | 45.45 | **44.73** |
| side_flips_by_class.3_per_player_min | 24.95 | 23.47 | **24.21** |
| side_flips_by_class.3_share_pct | 8.99 | 8.53 | **8.76** |
| side_flips_cause.desired_per_player_min | 15.53 | 15.81 | **15.67** |
| side_flips_cause.filter_per_player_min | 18.68 | 18.72 | **18.70** |
| side_flips_cause.limiter_per_player_min | 1.93 | 2.11 | **2.02** |
| side_flips_cause.sampler_per_player_min | 1.99 | 1.88 | **1.93** |
| side_flips_per_player_min | 38.13 | 38.52 | **38.32** |
| side_flips_schmitt_per_player_min | 40.29 | 40.15 | **40.22** |
| side_flips_speed_ge3_per_player_min | 49.70 | 50.44 | **50.07** |
| side_flips_speed_lt3_per_player_min | 12.20 | 12.27 | **12.24** |
| speed_oscillation_pct | 4.54 | 4.60 | **4.57** |
| turn_rate_mean_deg_per_s | 103.9 | 103.4 | **103.6** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 1.40 | 1.40 | **1.40** |
| any.stuck_mean_ticks | 22.81 | 22.81 | **22.81** |
| any.stuck_pairs | 6.33 | 6.33 | **6.33** |
| any.ticks_gt1cm_per_min | 3.77 | 3.77 | **3.77** |
| any.ticks_per_min | 17.20 | 17.20 | **17.20** |
| correction_vel_corrected_p50_mps | 0.57 | 0.67 | **0.62** |
| correction_vel_corrected_p99_mps | 12.72 | 13.00 | **12.86** |
| correction_vel_corrected_pct | 0.08 | 0.08 | **0.08** |
| correction_vel_max_mps | 13.12 | 13.19 | **13.15** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.06 | 0.07 | **0.06** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 1.40 | 1.40 | **1.40** |
| opponent.stuck_mean_ticks | 22.81 | 22.81 | **22.81** |
| opponent.stuck_pairs | 6.33 | 6.33 | **6.33** |
| opponent.ticks_gt1cm_per_min | 3.77 | 3.77 | **3.77** |
| opponent.ticks_per_min | 17.20 | 17.20 | **17.20** |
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
| depth.carrier_episode_mean_ticks | 19.06 | 19.06 | **19.06** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 688 | 688 | **688** |
| depth.max_cm | 1.77 | 1.77 | **1.77** |
| depth.mean_cm | 0.65 | 0.65 | **0.65** |
| depth.onset_closing_speed_mean_mps | 1.38 | 1.38 | **1.38** |
| depth.onset_closing_speed_shallow_mean_mps | 1.38 | 1.38 | **1.38** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 35.84 | 37.01 | **36.43** |
| dual_chaser_pct_of_loose | 20.48 | 20.00 | **20.24** |
| dual_chaser_ticks_per_min | 408.8 | 399.9 | **404.3** |
| engagers3_pct_of_carrier_ticks | 0.07 | 0 | **0.04** |
| engagers3_ticks_per_min | 0.57 | 0 | **0.28** |
| mark_steal_per_defender_min | 0.40 | 0.35 | **0.37** |
| max_simultaneous_chasers | 4.33 | 4.33 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 9.67 | 10.33 | **10** |
| headers_clear | 1 | 0.67 | **0.83** |
| headers_pass | 5.67 | 8 | **6.83** |
| headers_shot | 3 | 1.67 | **2.33** |
| jumps_gk | 10.33 | 10.33 | **10.33** |
| jumps_outfield | 16.33 | 17.33 | **16.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 21.35 | 17.75 | 31-46 |
| width_m | 16.27 | 16.10 | 35-48 |
| stretch_m | 9.99 | 8.96 | 7-16 |
| nearest_mate_mean_m | 10.79 | 9.82 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.77 | 3.55 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 world_class vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `6f4efc66c8355c45` | |
| 2 | `4213df94be060b1d` | |
| 3 | `401110ad9dec749a` | |

Match meta (mean over seeds): goals_total = 5.67, open_play_minutes = 10.02, open_play_pct_of_ticks = 92.72, shots_total = 33.67, ticks_simulated = 38910.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 0.33 | **0.50** |
| goals | 3 | 2.67 | **2.83** |
| offsides | 1.67 | 1 | **1.33** |
| passes_completed_pct | 89.91 | 88.70 | **89.30** |
| possession_pct | 49.02 | 50.98 | **50** |
| shots | 16 | 17.67 | **16.83** |
| shots_on_target | 9.67 | 12 | **10.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 16 | 17.67 | **16.83** |
| goals_per_shot | 0.18 | 0.16 | **0.17** |
| mean_distance_m | 10.55 | 10.65 | **10.60** |
| outside_box_pct | 27.89 | 26.89 | **27.39** |
| penalties | 0 | 0 | **0** |
| per_10min | 15.97 | 17.64 | **16.80** |
| sot_pct | 63.02 | 67.86 | **65.44** |
| xg | 3.50 | 3.36 | **3.43** |
| xg_per_10min | 3.50 | 3.35 | **3.42** |
| xg_per_shot | 0.21 | 0.19 | **0.20** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 186.0 | 181.7 | **183.9** |
| clearances_per_10min | 4.33 | 1.99 | **3.16** |
| completion.ground_pct | 93.06 | 91.63 | **92.35** |
| completion.lofted_pct | 47.17 | 50.15 | **48.66** |
| completion.switch_pct | 69.44 | 92.86 | **81.15** |
| completion.through_pct | 93.67 | 91.86 | **92.77** |
| completion_pct | 88.89 | 88.46 | **88.68** |
| forward_share_pct | 58.53 | 55.86 | **57.20** |
| ground_share_pct | 48.93 | 50.54 | **49.73** |
| intercepted_pct | 6.98 | 7.52 | **7.25** |
| lofted_share_pct | 10.04 | 7.70 | **8.87** |
| mean_length_m | 12.60 | 12.21 | **12.40** |
| restart_passes_per_10min | 12.64 | 17.63 | **15.14** |
| switch_share_pct | 3.22 | 1.46 | **2.34** |
| through_share_pct | 41.03 | 41.77 | **41.40** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 11.97 | 9.65 | **10.81** |
| interceptions_per_10min | 13.64 | 12.98 | **13.31** |
| tackle_attempts_per_10min | 18.97 | 16.97 | **17.97** |
| tackle_success_pct | 72.14 | 65.37 | **68.75** |
| tackles_won_per_10min | 13.64 | 10.98 | **12.31** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.37 | **0.35** |
| closing_down_median_s | 0.08 | 0.09 | **0.09** |
| closing_down_unpressed_pct | 60.51 | 59.87 | **60.19** |
| pressure_share_pct | 22.75 | 18.84 | **20.79** |
| receptions_per_10min | 199.0 | 205.6 | **202.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 10 | 4.76 | **7.38** |
| goals_within_10s_per_10min | 1.33 | 0.33 | **0.83** |
| high_turnovers_won_per_10min | 9.65 | 5.66 | **7.65** |
| shot_pct_of_high_turnovers | 53.33 | 42.06 | **47.70** |
| shots_within_10s_per_10min | 5.99 | 2.66 | **4.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.67 | **0.50** |
| fouls | 0.67 | 0.33 | **0.50** |
| fouls.challenge_per_10min | 0.66 | 0.33 | **0.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.66 | 0.33 | **0.50** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 11.98 | 12.31 | **12.15** |
| controlled_player_episodes_per_10min | 55.56 | 56.90 | **56.23** |
| episodes_per_10min | 113.5 | 113.5 | **113.5** |
| initiated_per_10min | 56.23 | 57.23 | **56.73** |
| off_ball_episodes_per_10min | 89.17 | 89.17 | **89.17** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 29.96 | 55.65 | **42.80** |
| catches | 4.33 | 5.67 | **5** |
| claims_non_save | 2.33 | 2 | **2.17** |
| dive.count | 11.67 | 11.33 | **11.50** |
| dive.down_max_ticks | 46 | 42 | **44** |
| dive.down_mean_ticks | 18.86 | 18.07 | **18.46** |
| dive.duration_max_ticks | 68 | 61 | **64.50** |
| dive.duration_mean_ticks | 30.23 | 29.48 | **29.85** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 12.66 | 7.21 | **9.94** |
| dive.live_ball_down.airborne_ticks_per_10min | 175.4 | 142.7 | **159.0** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 197.1 | 149.0 | **173.0** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 27.28 | 19.61 | **23.44** |
| dive.live_ball_down_ticks | 224.7 | 169 | **196.8** |
| dive.live_ball_down_ticks_per_10min | 224.3 | 168.6 | **196.5** |
| dive.per_10min | 11.65 | 11.31 | **11.48** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 57.39 | 59.04 | **58.22** |
| excursion_mean_s | 0 | 0.24 | **0.12** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 6.67 | 7.67 | **7.17** |
| goals_conceded | 2.67 | 3 | **2.83** |
| goals_conceded_gk_gt3m_off_line | 2 | 1.67 | **1.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.05 | 1.82 | **1.94** |
| hands.hold_mean_s | 1.17 | 1.13 | **1.15** |
| hands.holds | 5.67 | 6.67 | **6.17** |
| line_dist_at_conceded_shot_mean_m | 3.71 | 2.79 | **3.25** |
| line_dist_max_m | 5.36 | 5.79 | **5.57** |
| line_dist_mean_m | 3.03 | 3.07 | **3.05** |
| parries | 7 | 5 | **6** |
| parry_central_rest_pct | 4.76 | 10.32 | **7.54** |
| pct_outside_6yd | 0 | 0.07 | **0.04** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 0 | 1 | **0.50** |
| rush_per_10min | 0 | 1.00 | **0.50** |
| saves | 12.33 | 10.67 | **11.50** |
| tips_over | 1 | 0 | **0.50** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 6.95 | 7.73 | **7.34** |
| attacking.anchor_dist_m.forward | 13.82 | 13.73 | **13.78** |
| attacking.anchor_dist_m.goalkeeper | 1.17 | 1.16 | **1.17** |
| attacking.anchor_dist_m.midfielder | 17.70 | 16.99 | **17.34** |
| attacking.anchor_dist_shape_m.defender | 7.04 | 7.73 | **7.38** |
| attacking.anchor_dist_shape_m.forward | 9.74 | 9.67 | **9.70** |
| attacking.anchor_dist_shape_m.midfielder | 12.38 | 11.16 | **11.77** |
| attacking.bbox_area_m2 | 374.8 | 344.2 | **359.5** |
| attacking.bbox_depth_m | 21.77 | 21.38 | **21.58** |
| attacking.bbox_width_m | 16.74 | 15.53 | **16.14** |
| attacking.length_m | 21.77 | 21.38 | **21.58** |
| attacking.nearest_mate_mean_m | 11.12 | 10.60 | **10.86** |
| attacking.nearest_mate_p10_m | 3.80 | 3.64 | **3.72** |
| attacking.pct_of_open_play | 51.47 | 48.53 | **50** |
| attacking.stretch_m | 10.22 | 9.79 | **10.01** |
| attacking.width_m | 16.74 | 15.53 | **16.14** |
| defending.anchor_dist_m.defender | 7.10 | 7.50 | **7.30** |
| defending.anchor_dist_m.forward | 17.35 | 16.58 | **16.96** |
| defending.anchor_dist_m.goalkeeper | 1.41 | 1.39 | **1.40** |
| defending.anchor_dist_m.midfielder | 15.73 | 14.80 | **15.26** |
| defending.anchor_dist_shape_m.defender | 8.85 | 8.85 | **8.85** |
| defending.anchor_dist_shape_m.forward | 10.37 | 9.60 | **9.98** |
| defending.anchor_dist_shape_m.midfielder | 10.73 | 9.28 | **10.00** |
| defending.bbox_area_m2 | 272.6 | 287.7 | **280.2** |
| defending.bbox_depth_m | 16.80 | 17.52 | **17.16** |
| defending.bbox_width_m | 15.68 | 15.62 | **15.65** |
| defending.length_m | 16.80 | 17.52 | **17.16** |
| defending.line_x_std_m | 5.14 | 5.23 | **5.18** |
| defending.line_x_variance_m2 | 45.91 | 47.16 | **46.53** |
| defending.nearest_mate_mean_m | 9.49 | 9.72 | **9.61** |
| defending.nearest_mate_p10_m | 3.65 | 3.71 | **3.68** |
| defending.pct_of_open_play | 48.53 | 51.47 | **50** |
| defending.pct_outfield_behind_ball | 66.05 | 67.59 | **66.82** |
| defending.stretch_m | 8.58 | 8.73 | **8.66** |
| defending.swarm2_pct | 0.63 | 0.62 | **0.63** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.68 | 15.62 | **15.65** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 23.29 | 27.62 | **25.45** |
| counterpress_pct | 44.09 | 39.37 | **41.73** |
| forward_recovery_speed_mps_0_5s | 6.52 | 6.40 | **6.46** |
| forward_sprint_share_0_5s | 62.64 | 60.58 | **61.61** |
| forward_sprint_share_0_5s_7mps | 48.61 | 45.20 | **46.91** |
| forwards_staying_high_mean | 0.74 | 0.75 | **0.74** |
| in_shape_at_turnover_pct | 57.64 | 59.53 | **58.59** |
| mid_recovery_speed_mps_0_5s | 6.32 | 6.21 | **6.26** |
| mid_sprint_share_0_5s | 60.74 | 58.65 | **59.70** |
| mid_sprint_share_0_5s_7mps | 48.45 | 46.45 | **47.45** |
| outfield_stamina_end_permille | 801.8 | 842.8 | **822.3** |
| pct_outfield_behind_ball_at_3s | 59.03 | 66.27 | **62.65** |
| pct_outfield_behind_ball_at_6s | 73.21 | 71.21 | **72.21** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 13.27 | 12.22 | **12.75** |
| time_to_shape_s | 0.84 | 0.97 | **0.90** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 21.75 | 20.68 | **21.21** |
| time_to_shape_static_s | 0.63 | 0.91 | **0.77** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.13 | 20.72 | **20.42** |
| cluster_pct | 5.51 | 5.85 | **5.68** |
| depth_m | 22.56 | 22.29 | **22.43** |
| forward_options_mean | 0.25 | 0.21 | **0.23** |
| nearest_option_dist_m | 13.14 | 12.52 | **12.83** |
| open_options_mean | 1.39 | 1.26 | **1.33** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 74.00 | 74.96 | **74.48** |
| passes_completed_tracked | 159 | 151.7 | **155.3** |
| release_pass_completed_pct | 82.31 | 73.97 | **78.14** |
| releases_per_10min | 19.64 | 22.96 | **21.30** |
| run_abandon_per_10min | 0 | 0.67 | **0.33** |
| runs_in_behind_per_10min | 3.00 | 6.00 | **4.50** |
| ticks_with_le1_option_pct | 52.24 | 57.12 | **54.68** |
| width_m | 16.35 | 15.58 | **15.97** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.29 | 11.49 | **11.39** |
| accel_gt10_pct | 52.83 | 53.76 | **53.29** |
| accel_mean_mps2 | 11.23 | 11.42 | **11.33** |
| class_time_pct.0 | 12.44 | 12.38 | **12.41** |
| class_time_pct.1 | 7.58 | 7.66 | **7.62** |
| class_time_pct.2 | 65.14 | 65.36 | **65.25** |
| class_time_pct.3 | 14.84 | 14.59 | **14.71** |
| dspeed_max_mps_per_tick | 4.28 | 4.47 | **4.38** |
| heading_change_p95_deg_per_tick_gt3mps | 3.46 | 3.49 | **3.48** |
| heading_change_pct.0_10 | 99.38 | 99.33 | **99.35** |
| heading_change_pct.10_45 | 0.60 | 0.64 | **0.62** |
| heading_change_pct.45_90 | 0.03 | 0.03 | **0.03** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 20.36 | 20.85 | **20.61** |
| lateral_accel_mean_mps2 | 8.53 | 8.69 | **8.61** |
| reversals_per_player_min | 0 | 0.03 | **0.01** |
| side_flips_by_class.0_per_player_min | 126.6 | 125.0 | **125.8** |
| side_flips_by_class.0_share_pct | 38.26 | 37.12 | **37.69** |
| side_flips_by_class.1_per_player_min | 46.36 | 51.65 | **49.01** |
| side_flips_by_class.1_share_pct | 8.56 | 9.51 | **9.03** |
| side_flips_by_class.2_per_player_min | 28.02 | 28.46 | **28.24** |
| side_flips_by_class.2_share_pct | 44.36 | 44.57 | **44.47** |
| side_flips_by_class.3_per_player_min | 24.50 | 25.17 | **24.83** |
| side_flips_by_class.3_share_pct | 8.82 | 8.80 | **8.81** |
| side_flips_cause.desired_per_player_min | 18.13 | 17.36 | **17.75** |
| side_flips_cause.filter_per_player_min | 18.76 | 19.78 | **19.27** |
| side_flips_cause.limiter_per_player_min | 2.01 | 2.50 | **2.25** |
| side_flips_cause.sampler_per_player_min | 2.25 | 2.07 | **2.16** |
| side_flips_per_player_min | 41.15 | 41.70 | **41.43** |
| side_flips_schmitt_per_player_min | 40.91 | 42.89 | **41.90** |
| side_flips_speed_ge3_per_player_min | 53.81 | 53.89 | **53.85** |
| side_flips_speed_lt3_per_player_min | 13.70 | 15.08 | **14.39** |
| speed_oscillation_pct | 4.67 | 4.78 | **4.72** |
| turn_rate_mean_deg_per_s | 105.5 | 107.5 | **106.5** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.06 | 0.06 | **0.06** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 2.36 | 2.36 | **2.36** |
| any.stuck_mean_ticks | 23.21 | 23.21 | **23.21** |
| any.stuck_pairs | 6 | 6 | **6** |
| any.ticks_gt1cm_per_min | 6.79 | 6.79 | **6.79** |
| any.ticks_per_min | 21.87 | 21.87 | **21.87** |
| correction_vel_corrected_p50_mps | 0.81 | 0.65 | **0.73** |
| correction_vel_corrected_p99_mps | 13.12 | 13.20 | **13.16** |
| correction_vel_corrected_pct | 0.09 | 0.09 | **0.09** |
| correction_vel_max_mps | 14.06 | 13.94 | **14.00** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.08 | 0.07 | **0.08** |
| opponent.depth_max_m | 0.06 | 0.06 | **0.06** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 2.33 | 2.33 | **2.33** |
| opponent.stuck_mean_ticks | 23.21 | 23.21 | **23.21** |
| opponent.stuck_pairs | 6 | 6 | **6** |
| opponent.ticks_gt1cm_per_min | 6.79 | 6.79 | **6.79** |
| opponent.ticks_per_min | 21.87 | 21.87 | **21.87** |
| teammate.depth_max_m | 0.05 | 0 | **0.02** |
| teammate.depth_mean_m | 0.03 | 0 | **0.01** |
| teammate.events_per_min | 0.03 | 0 | **0.02** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.23 | 0 | **0.12** |
| teammate.ticks_per_min | 0.27 | 0 | **0.13** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 10.87 | 10.87 | **10.87** |
| depth.carrier_ticks_gt10cm_per_10min | 1 | 1 | **1** |
| depth.carrier_ticks_gt5cm_per_10min | 2 | 2 | **2** |
| depth.jostle_pair_ticks_per_10min | 836.2 | 836.2 | **836.2** |
| depth.max_cm | 6.03 | 6.03 | **6.03** |
| depth.mean_cm | 0.77 | 0.77 | **0.77** |
| depth.onset_closing_speed_deep_mean_mps | 3.39 | 3.39 | **3.39** |
| depth.onset_closing_speed_mean_mps | 1.50 | 1.50 | **1.50** |
| depth.onset_closing_speed_shallow_mean_mps | 1.45 | 1.45 | **1.45** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 1 | 1 | **1** |
| depth.running_ticks_gt5cm_per_10min | 2 | 2 | **2** |
| depth.ticks_gt10cm_per_10min | 1 | 1 | **1** |
| depth.ticks_gt5cm_per_10min | 2 | 2 | **2** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 35.93 | 35.65 | **35.79** |
| dual_chaser_pct_of_loose | 19.44 | 19.16 | **19.30** |
| dual_chaser_ticks_per_min | 397.5 | 391.4 | **394.5** |
| engagers3_pct_of_carrier_ticks | 0.02 | 0.08 | **0.05** |
| engagers3_ticks_per_min | 0.17 | 0.57 | **0.37** |
| mark_steal_per_defender_min | 0.38 | 0.11 | **0.25** |
| max_simultaneous_chasers | 4.67 | 4 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 8.67 | 7 | **7.83** |
| headers_clear | 1.33 | 1 | **1.17** |
| headers_pass | 4.33 | 1.67 | **3** |
| headers_shot | 3 | 4.33 | **3.67** |
| jumps_gk | 10.67 | 10.33 | **10.50** |
| jumps_outfield | 19 | 16.67 | **17.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 21.58 | 17.16 | 31-46 |
| width_m | 16.14 | 15.65 | 35-48 |
| stretch_m | 10.01 | 8.66 | 7-16 |
| nearest_mate_mean_m | 10.86 | 9.61 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.72 | 3.68 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 legendary vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `21a228f1047532c1` | |
| 2 | `c9514862f8c57d70` | |
| 3 | `9052cc4d9e281eec` | |

Match meta (mean over seeds): goals_total = 6.33, open_play_minutes = 10.00, open_play_pct_of_ticks = 92.56, shots_total = 31, ticks_simulated = 38896.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 0 | **0.17** |
| goals | 3 | 3.33 | **3.17** |
| offsides | 0.33 | 1.33 | **0.83** |
| passes_completed_pct | 88.58 | 87.72 | **88.15** |
| possession_pct | 50.64 | 49.36 | **50** |
| shots | 16.67 | 14.33 | **15.50** |
| shots_on_target | 12.33 | 10.33 | **11.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 16.67 | 14.33 | **15.50** |
| goals_per_shot | 0.18 | 0.23 | **0.21** |
| mean_distance_m | 10.12 | 9.58 | **9.85** |
| outside_box_pct | 18.52 | 9.31 | **13.91** |
| penalties | 0 | 0 | **0** |
| per_10min | 16.67 | 14.33 | **15.50** |
| sot_pct | 74.31 | 70.56 | **72.43** |
| xg | 3.43 | 3.17 | **3.30** |
| xg_per_10min | 3.43 | 3.17 | **3.30** |
| xg_per_shot | 0.21 | 0.22 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 182.0 | 183.7 | **182.8** |
| clearances_per_10min | 1.33 | 2.33 | **1.83** |
| completion.ground_pct | 96.85 | 93.57 | **95.21** |
| completion.lofted_pct | 49.08 | 43.75 | **46.41** |
| completion.switch_pct | 46.03 | 41.11 | **43.57** |
| completion.through_pct | 86.84 | 90.33 | **88.58** |
| completion_pct | 87.36 | 86.41 | **86.88** |
| forward_share_pct | 56.15 | 57.62 | **56.89** |
| ground_share_pct | 50.65 | 48.42 | **49.54** |
| intercepted_pct | 9.02 | 9.42 | **9.22** |
| lofted_share_pct | 11.02 | 11.68 | **11.35** |
| mean_length_m | 12.16 | 12.36 | **12.26** |
| restart_passes_per_10min | 14.00 | 13.00 | **13.50** |
| switch_share_pct | 4.01 | 3.10 | **3.56** |
| through_share_pct | 38.33 | 39.90 | **39.12** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 15.00 | 14.67 | **14.83** |
| interceptions_per_10min | 17.33 | 16.33 | **16.83** |
| tackle_attempts_per_10min | 24.00 | 19.67 | **21.83** |
| tackle_success_pct | 59.05 | 74.09 | **66.57** |
| tackles_won_per_10min | 14.33 | 14.67 | **14.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.36 | 0.40 | **0.38** |
| closing_down_median_s | 0.05 | 0.08 | **0.06** |
| closing_down_unpressed_pct | 59.59 | 60.29 | **59.94** |
| pressure_share_pct | 18.97 | 20.76 | **19.86** |
| receptions_per_10min | 201.7 | 201.3 | **201.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 14.99 | 12.04 | **13.51** |
| goals_within_10s_per_10min | 1.67 | 0.67 | **1.17** |
| high_turnovers_won_per_10min | 11.33 | 7.33 | **9.33** |
| shot_pct_of_high_turnovers | 41.31 | 38.89 | **40.10** |
| shots_within_10s_per_10min | 4.67 | 2.67 | **3.67** |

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
| carrier_episodes_per_10min | 11.33 | 13.33 | **12.33** |
| controlled_player_episodes_per_10min | 58.00 | 57.33 | **57.66** |
| episodes_per_10min | 108.3 | 108.3 | **108.3** |
| initiated_per_10min | 60.00 | 48.33 | **54.16** |
| off_ball_episodes_per_10min | 83.66 | 83.66 | **83.66** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 44.81 | 55.45 | **50.13** |
| catches | 4 | 5.67 | **4.83** |
| claims_non_save | 1 | 1.33 | **1.17** |
| dive.count | 9.67 | 11 | **10.33** |
| dive.down_max_ticks | 37.33 | 41.67 | **39.50** |
| dive.down_mean_ticks | 19.04 | 22.26 | **20.65** |
| dive.duration_max_ticks | 51 | 60.67 | **55.83** |
| dive.duration_mean_ticks | 27.72 | 29.43 | **28.57** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 13.85 | 13.03 | **13.44** |
| dive.live_ball_down.airborne_ticks_per_10min | 121.0 | 124.3 | **122.7** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 137.0 | 128.7 | **132.8** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 25.33 | 21.00 | **23.17** |
| dive.live_ball_down_ticks | 162.3 | 149.7 | **156** |
| dive.live_ball_down_ticks_per_10min | 162.3 | 149.7 | **156.0** |
| dive.per_10min | 9.67 | 11.00 | **10.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 57.89 | 61.95 | **59.92** |
| excursion_mean_s | 0.32 | 0.37 | **0.35** |
| excursions_gt1s_per_10min | 0.33 | 0 | **0.17** |
| gathers | 5 | 7 | **6** |
| goals_conceded | 3.33 | 3 | **3.17** |
| goals_conceded_gk_gt3m_off_line | 2.33 | 2 | **2.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.91 | 2.03 | **1.97** |
| hands.hold_mean_s | 1.32 | 1.45 | **1.39** |
| hands.holds | 5 | 6.33 | **5.67** |
| line_dist_at_conceded_shot_mean_m | 3.45 | 3.05 | **3.25** |
| line_dist_max_m | 6.77 | 5.90 | **6.34** |
| line_dist_mean_m | 3.04 | 3.06 | **3.05** |
| parries | 4.67 | 4 | **4.33** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.10 | 0.06 | **0.08** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 1 | 0.67 | **0.83** |
| rush_per_10min | 1 | 0.67 | **0.83** |
| saves | 9 | 10 | **9.50** |
| tips_over | 0.33 | 0.33 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 6.88 | 7.23 | **7.06** |
| attacking.anchor_dist_m.forward | 13.85 | 13.99 | **13.92** |
| attacking.anchor_dist_m.goalkeeper | 1.17 | 1.16 | **1.17** |
| attacking.anchor_dist_m.midfielder | 18.10 | 16.08 | **17.09** |
| attacking.anchor_dist_shape_m.defender | 7.13 | 7.39 | **7.26** |
| attacking.anchor_dist_shape_m.forward | 10.09 | 9.75 | **9.92** |
| attacking.anchor_dist_shape_m.midfielder | 13.14 | 10.62 | **11.88** |
| attacking.bbox_area_m2 | 359.8 | 369.3 | **364.5** |
| attacking.bbox_depth_m | 21.29 | 21.21 | **21.25** |
| attacking.bbox_width_m | 16.35 | 16.66 | **16.51** |
| attacking.length_m | 21.29 | 21.21 | **21.25** |
| attacking.nearest_mate_mean_m | 10.74 | 10.89 | **10.81** |
| attacking.nearest_mate_p10_m | 3.57 | 3.78 | **3.67** |
| attacking.pct_of_open_play | 49.74 | 50.26 | **50** |
| attacking.stretch_m | 9.98 | 10.01 | **9.99** |
| attacking.width_m | 16.35 | 16.66 | **16.51** |
| defending.anchor_dist_m.defender | 7.11 | 7.73 | **7.42** |
| defending.anchor_dist_m.forward | 16.53 | 16.86 | **16.70** |
| defending.anchor_dist_m.goalkeeper | 1.40 | 1.40 | **1.40** |
| defending.anchor_dist_m.midfielder | 16.93 | 14.71 | **15.82** |
| defending.anchor_dist_shape_m.defender | 8.62 | 9.04 | **8.83** |
| defending.anchor_dist_shape_m.forward | 10.02 | 10.51 | **10.26** |
| defending.anchor_dist_shape_m.midfielder | 11.93 | 9.72 | **10.83** |
| defending.bbox_area_m2 | 293.7 | 277.1 | **285.4** |
| defending.bbox_depth_m | 17.66 | 16.64 | **17.15** |
| defending.bbox_width_m | 16.27 | 16.32 | **16.29** |
| defending.length_m | 17.66 | 16.64 | **17.15** |
| defending.line_x_std_m | 5.53 | 5.37 | **5.45** |
| defending.line_x_variance_m2 | 50.60 | 48.48 | **49.54** |
| defending.nearest_mate_mean_m | 9.91 | 9.60 | **9.75** |
| defending.nearest_mate_p10_m | 3.96 | 3.71 | **3.83** |
| defending.pct_of_open_play | 50.26 | 49.74 | **50** |
| defending.pct_outfield_behind_ball | 65.56 | 65.30 | **65.43** |
| defending.stretch_m | 8.97 | 8.66 | **8.82** |
| defending.swarm2_pct | 0.04 | 0.27 | **0.16** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.27 | 16.32 | **16.29** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 31.33 | 30.00 | **30.67** |
| counterpress_pct | 42.59 | 45.40 | **44.00** |
| forward_recovery_speed_mps_0_5s | 6.42 | 6.34 | **6.38** |
| forward_sprint_share_0_5s | 60.36 | 58.95 | **59.66** |
| forward_sprint_share_0_5s_7mps | 47.35 | 44.76 | **46.06** |
| forwards_staying_high_mean | 0.71 | 0.79 | **0.75** |
| in_shape_at_turnover_pct | 62.12 | 54.95 | **58.54** |
| mid_recovery_speed_mps_0_5s | 6.32 | 6.31 | **6.32** |
| mid_sprint_share_0_5s | 61.74 | 61.11 | **61.43** |
| mid_sprint_share_0_5s_7mps | 48.40 | 47.72 | **48.06** |
| outfield_stamina_end_permille | 821.5 | 768.7 | **795.1** |
| pct_outfield_behind_ball_at_3s | 64.60 | 62.80 | **63.70** |
| pct_outfield_behind_ball_at_6s | 70.58 | 60.42 | **65.50** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 17.67 | 19.94 | **18.80** |
| time_to_shape_s | 0.75 | 0.76 | **0.76** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 20.73 | 31.00 | **25.87** |
| time_to_shape_static_s | 0.79 | 0.73 | **0.76** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.20 | 19.13 | **19.66** |
| cluster_pct | 7.08 | 6.88 | **6.98** |
| depth_m | 22.41 | 21.89 | **22.15** |
| forward_options_mean | 0.23 | 0.25 | **0.24** |
| nearest_option_dist_m | 12.82 | 12.50 | **12.66** |
| open_options_mean | 1.31 | 1.43 | **1.37** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 73.31 | 76.01 | **74.66** |
| passes_completed_tracked | 151 | 150 | **150.5** |
| release_pass_completed_pct | 65.11 | 62.87 | **63.99** |
| releases_per_10min | 25.00 | 19.33 | **22.17** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 3.33 | 4.00 | **3.67** |
| ticks_with_le1_option_pct | 56.04 | 52.13 | **54.08** |
| width_m | 15.53 | 15.71 | **15.62** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.24 | 11.44 | **11.34** |
| accel_gt10_pct | 52.88 | 53.63 | **53.25** |
| accel_mean_mps2 | 11.18 | 11.37 | **11.27** |
| class_time_pct.0 | 12.64 | 12.65 | **12.64** |
| class_time_pct.1 | 7.45 | 7.63 | **7.54** |
| class_time_pct.2 | 65.17 | 65.26 | **65.21** |
| class_time_pct.3 | 14.74 | 14.46 | **14.60** |
| dspeed_max_mps_per_tick | 4.30 | 4.23 | **4.26** |
| heading_change_p95_deg_per_tick_gt3mps | 3.46 | 3.46 | **3.46** |
| heading_change_pct.0_10 | 99.39 | 99.35 | **99.37** |
| heading_change_pct.10_45 | 0.59 | 0.62 | **0.60** |
| heading_change_pct.45_90 | 0.02 | 0.03 | **0.03** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 20.69 | 20.14 | **20.41** |
| lateral_accel_mean_mps2 | 8.51 | 8.58 | **8.54** |
| reversals_per_player_min | 0.01 | 0.02 | **0.02** |
| side_flips_by_class.0_per_player_min | 122.3 | 120.9 | **121.6** |
| side_flips_by_class.0_share_pct | 37.51 | 37.59 | **37.55** |
| side_flips_by_class.1_per_player_min | 48.60 | 46.32 | **47.46** |
| side_flips_by_class.1_share_pct | 8.80 | 8.65 | **8.72** |
| side_flips_by_class.2_per_player_min | 27.99 | 27.44 | **27.72** |
| side_flips_by_class.2_share_pct | 44.28 | 44.02 | **44.15** |
| side_flips_by_class.3_per_player_min | 26.33 | 27.40 | **26.86** |
| side_flips_by_class.3_share_pct | 9.42 | 9.74 | **9.58** |
| side_flips_cause.desired_per_player_min | 17.27 | 17.37 | **17.32** |
| side_flips_cause.filter_per_player_min | 19.26 | 18.79 | **19.03** |
| side_flips_cause.limiter_per_player_min | 2.27 | 2.22 | **2.25** |
| side_flips_cause.sampler_per_player_min | 2.39 | 2.30 | **2.34** |
| side_flips_per_player_min | 41.20 | 40.68 | **40.94** |
| side_flips_schmitt_per_player_min | 41.56 | 41.11 | **41.33** |
| side_flips_speed_ge3_per_player_min | 53.52 | 52.34 | **52.93** |
| side_flips_speed_lt3_per_player_min | 14.49 | 15.27 | **14.88** |
| speed_oscillation_pct | 4.67 | 4.67 | **4.67** |
| turn_rate_mean_deg_per_s | 105.8 | 106.5 | **106.2** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 2.30 | 2.30 | **2.30** |
| any.stuck_mean_ticks | 25.61 | 25.61 | **25.61** |
| any.stuck_pairs | 10 | 10 | **10** |
| any.ticks_gt1cm_per_min | 8.17 | 8.17 | **8.17** |
| any.ticks_per_min | 31.46 | 31.46 | **31.46** |
| correction_vel_corrected_p50_mps | 0.56 | 0.58 | **0.57** |
| correction_vel_corrected_p99_mps | 12.01 | 13.00 | **12.50** |
| correction_vel_corrected_pct | 0.11 | 0.11 | **0.11** |
| correction_vel_max_mps | 13.35 | 13.57 | **13.46** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.08 | 0.08 | **0.08** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 2.27 | 2.27 | **2.27** |
| opponent.stuck_mean_ticks | 25.61 | 25.61 | **25.61** |
| opponent.stuck_pairs | 10 | 10 | **10** |
| opponent.ticks_gt1cm_per_min | 8.17 | 8.17 | **8.17** |
| opponent.ticks_per_min | 31.46 | 31.46 | **31.46** |
| teammate.depth_max_m | 0.01 | 0 | **0.00** |
| teammate.depth_mean_m | 0.00 | 0 | **0.00** |
| teammate.events_per_min | 0.03 | 0 | **0.02** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.10 | 0 | **0.05** |
| teammate.ticks_per_min | 0.13 | 0 | **0.07** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 9.99 | 9.99 | **9.99** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 887.6 | 887.6 | **887.6** |
| depth.max_cm | 2.04 | 2.04 | **2.04** |
| depth.mean_cm | 0.71 | 0.71 | **0.71** |
| depth.onset_closing_speed_mean_mps | 1.46 | 1.46 | **1.46** |
| depth.onset_closing_speed_shallow_mean_mps | 1.46 | 1.46 | **1.46** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 35.08 | 36.90 | **35.99** |
| dual_chaser_pct_of_loose | 18.97 | 17.75 | **18.36** |
| dual_chaser_ticks_per_min | 396.6 | 370.7 | **383.7** |
| engagers3_pct_of_carrier_ticks | 0.03 | 0.04 | **0.03** |
| engagers3_ticks_per_min | 0.20 | 0.27 | **0.23** |
| mark_steal_per_defender_min | 0.24 | 0.44 | **0.34** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 10.33 | 10.33 | **10.33** |
| headers_clear | 1.67 | 1.33 | **1.50** |
| headers_pass | 5 | 5.67 | **5.33** |
| headers_shot | 3.67 | 3.33 | **3.50** |
| jumps_gk | 6.33 | 8 | **7.17** |
| jumps_outfield | 20.33 | 19 | **19.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 21.25 | 17.15 | 31-46 |
| width_m | 16.51 | 16.29 | 35-48 |
| stretch_m | 9.99 | 8.82 | 7-16 |
| nearest_mate_mean_m | 10.81 | 9.75 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.67 | 3.83 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 11v11 amateur vs amateur (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `5f99df151dcfb815` | |
| 2 | `cd0c13137e95f82f` | |
| 3 | `ba63be19effb1035` | |

Match meta (mean over seeds): goals_total = 3.67, open_play_minutes = 10, open_play_pct_of_ticks = 93.95, shots_total = 22, ticks_simulated = 38332

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 2 | 1.67 | **1.83** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 86.90 | 87.42 | **87.16** |
| possession_pct | 52.44 | 47.56 | **50** |
| shots | 10.33 | 11.67 | **11** |
| shots_on_target | 4.67 | 6.67 | **5.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 10.33 | 11.67 | **11** |
| goals_per_shot | 0.19 | 0.15 | **0.17** |
| mean_distance_m | 13.47 | 13.10 | **13.28** |
| outside_box_pct | 14.42 | 7.78 | **11.10** |
| penalties | 0 | 0 | **0** |
| per_10min | 10.33 | 11.67 | **11** |
| sot_pct | 43.12 | 53.89 | **48.51** |
| xg | 1.62 | 1.64 | **1.63** |
| xg_per_10min | 1.62 | 1.64 | **1.63** |
| xg_per_shot | 0.16 | 0.14 | **0.15** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 124.3 | 108.3 | **116.3** |
| clearances_per_10min | 2.67 | 5.33 | **4** |
| completion.ground_pct | 89.36 | 87.57 | **88.47** |
| completion.lofted_pct | 45.19 | 49.76 | **47.48** |
| completion.switch_pct | NaN | 100 | **100** |
| completion.through_pct | 84.81 | 88.51 | **86.66** |
| completion_pct | 81.91 | 81.97 | **81.94** |
| forward_share_pct | 72.41 | 70.26 | **71.34** |
| ground_share_pct | 62.66 | 60.18 | **61.42** |
| intercepted_pct | 12.14 | 11.84 | **11.99** |
| lofted_share_pct | 14.73 | 15.52 | **15.13** |
| mean_length_m | 15.52 | 15.41 | **15.47** |
| restart_passes_per_10min | 16.33 | 14.67 | **15.50** |
| switch_share_pct | 0 | 0.34 | **0.17** |
| through_share_pct | 22.62 | 24.30 | **23.46** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 11 | 12.33 | **11.67** |
| interceptions_per_10min | 12.67 | 15 | **13.83** |
| tackle_attempts_per_10min | 3.33 | 2 | **2.67** |
| tackle_success_pct | 58.33 | 83.33 | **70.83** |
| tackles_won_per_10min | 2 | 1.67 | **1.83** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.43 | 0.48 | **0.45** |
| closing_down_median_s | 0.12 | 0.18 | **0.15** |
| closing_down_unpressed_pct | 61.46 | 63.92 | **62.69** |
| pressure_share_pct | 25.34 | 22.64 | **23.99** |
| receptions_per_10min | 119.3 | 134 | **126.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 38.89 | 0 | **19.44** |
| goals_within_10s_per_10min | 0.67 | 0 | **0.33** |
| high_turnovers_won_per_10min | 4 | 3.33 | **3.67** |
| shot_pct_of_high_turnovers | 62.22 | 46.67 | **54.44** |
| shots_within_10s_per_10min | 2 | 2 | **2** |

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
| carrier_episodes_per_10min | 7.67 | 9 | **8.33** |
| controlled_player_episodes_per_10min | 52.67 | 50.33 | **51.50** |
| episodes_per_10min | 103.3 | 103.3 | **103.3** |
| initiated_per_10min | 53 | 50.33 | **51.67** |
| off_ball_episodes_per_10min | 86.67 | 86.67 | **86.67** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 39.65 | 53.33 | **46.49** |
| catches | 2 | 2 | **2** |
| claims_non_save | 1.33 | 1.33 | **1.33** |
| dive.count | 6.33 | 3.33 | **4.83** |
| dive.down_max_ticks | 49.33 | 34.33 | **41.83** |
| dive.down_mean_ticks | 21.43 | 21.10 | **21.27** |
| dive.duration_max_ticks | 75.33 | 55.33 | **65.33** |
| dive.duration_mean_ticks | 30.92 | 34.76 | **32.84** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.67 | 0 | **0.33** |
| dive.in_goal_scored_pct | 11.67 | 0 | **5.83** |
| dive.live_ball_down.airborne_ticks_per_10min | 72.67 | 48.67 | **60.67** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 82.33 | 51.67 | **67** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 9.67 | 13 | **11.33** |
| dive.live_ball_down_ticks | 92 | 64.67 | **78.33** |
| dive.live_ball_down_ticks_per_10min | 92 | 64.67 | **78.33** |
| dive.per_10min | 6.33 | 3.33 | **4.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 61.25 | 68.58 | **64.91** |
| excursion_mean_s | 1.06 | 0.76 | **0.91** |
| excursions_gt1s_per_10min | 1.67 | 2.33 | **2** |
| gathers | 3.33 | 3.33 | **3.33** |
| goals_conceded | 1.67 | 2 | **1.83** |
| goals_conceded_gk_gt3m_off_line | 1.33 | 1 | **1.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.33 | 1.39 | **1.86** |
| hands.hold_mean_s | 1.47 | 0.96 | **1.21** |
| hands.holds | 2.67 | 2.33 | **2.50** |
| line_dist_at_conceded_shot_mean_m | 3.02 | 3.17 | **3.09** |
| line_dist_max_m | 7.71 | 7.89 | **7.80** |
| line_dist_mean_m | 4.33 | 4.40 | **4.36** |
| parries | 3.67 | 1.67 | **2.67** |
| parry_central_rest_pct | 0 | 16.67 | **8.33** |
| pct_outside_6yd | 0.82 | 1.13 | **0.98** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0.33 | **0.33** |
| rush_count | 4.67 | 8.67 | **6.67** |
| rush_per_10min | 4.67 | 8.67 | **6.67** |
| saves | 6 | 3.67 | **4.83** |
| tips_over | 0.33 | 0 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 20.34 | 21.97 | **21.15** |
| attacking.anchor_dist_m.forward | 22.98 | 21.30 | **22.14** |
| attacking.anchor_dist_m.goalkeeper | 2.22 | 2.24 | **2.23** |
| attacking.anchor_dist_m.midfielder | 19.68 | 18.55 | **19.11** |
| attacking.anchor_dist_shape_m.defender | 14.92 | 16.22 | **15.57** |
| attacking.anchor_dist_shape_m.forward | 16.38 | 15.80 | **16.09** |
| attacking.anchor_dist_shape_m.midfielder | 12.15 | 10.76 | **11.45** |
| attacking.bbox_area_m2 | 2081.4 | 2076.1 | **2078.7** |
| attacking.bbox_depth_m | 44.87 | 43.76 | **44.31** |
| attacking.bbox_width_m | 45.59 | 46.09 | **45.84** |
| attacking.length_m | 44.87 | 43.76 | **44.31** |
| attacking.nearest_mate_mean_m | 12.34 | 12.25 | **12.29** |
| attacking.nearest_mate_p10_m | 5.60 | 5.39 | **5.50** |
| attacking.pct_of_open_play | 51.70 | 48.30 | **50** |
| attacking.stretch_m | 20.44 | 20.04 | **20.24** |
| attacking.width_m | 45.59 | 46.09 | **45.84** |
| defending.anchor_dist_m.defender | 17.37 | 20.72 | **19.04** |
| defending.anchor_dist_m.forward | 26.88 | 26.15 | **26.51** |
| defending.anchor_dist_m.goalkeeper | 2.52 | 2.61 | **2.57** |
| defending.anchor_dist_m.midfielder | 18.68 | 19.29 | **18.99** |
| defending.anchor_dist_shape_m.defender | 15.56 | 17.50 | **16.53** |
| defending.anchor_dist_shape_m.forward | 18.13 | 18.69 | **18.41** |
| defending.anchor_dist_shape_m.midfielder | 10.46 | 10.67 | **10.57** |
| defending.bbox_area_m2 | 1518.8 | 1464.6 | **1491.7** |
| defending.bbox_depth_m | 38.98 | 37.26 | **38.12** |
| defending.bbox_width_m | 37.36 | 37.20 | **37.28** |
| defending.length_m | 38.98 | 37.26 | **38.12** |
| defending.line_x_std_m | 5.37 | 5.32 | **5.34** |
| defending.line_x_variance_m2 | 60.38 | 58.16 | **59.27** |
| defending.nearest_mate_mean_m | 10.62 | 10.24 | **10.43** |
| defending.nearest_mate_p10_m | 5.20 | 4.95 | **5.08** |
| defending.pct_of_open_play | 48.30 | 51.70 | **50** |
| defending.pct_outfield_behind_ball | 72.24 | 72.50 | **72.37** |
| defending.stretch_m | 17.00 | 16.47 | **16.74** |
| defending.swarm2_pct | 0.15 | 0.11 | **0.13** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.36 | 37.20 | **37.28** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 9.33 | 10 | **9.67** |
| counterpress_pct | 18.33 | 24.24 | **21.29** |
| forward_recovery_speed_mps_0_5s | 7.29 | 7.05 | **7.17** |
| forward_sprint_share_0_5s | 72.43 | 68.64 | **70.54** |
| forward_sprint_share_0_5s_7mps | 61.07 | 58.02 | **59.54** |
| forwards_staying_high_mean | 1.20 | 1.14 | **1.17** |
| in_shape_at_turnover_pct | 59.63 | 48.21 | **53.92** |
| mid_recovery_speed_mps_0_5s | 6.50 | 6.43 | **6.46** |
| mid_sprint_share_0_5s | 61.25 | 60.09 | **60.67** |
| mid_sprint_share_0_5s_7mps | 49.75 | 48.59 | **49.17** |
| outfield_stamina_end_permille | 938.8 | 937.7 | **938.2** |
| pct_outfield_behind_ball_at_3s | 68.65 | 69.42 | **69.03** |
| pct_outfield_behind_ball_at_6s | 82.35 | 78.89 | **80.62** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 25 | 16.29 | **20.64** |
| time_to_shape_s | 0.72 | 1.22 | **0.97** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 27.78 | 28.41 | **28.09** |
| time_to_shape_static_s | 0.54 | 1.14 | **0.84** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.27 | 15.69 | **16.98** |
| cluster_pct | 5.62 | 5.76 | **5.69** |
| depth_m | 45.61 | 42.63 | **44.12** |
| forward_options_mean | 0.69 | 0.67 | **0.68** |
| nearest_option_dist_m | 13.17 | 13.00 | **13.08** |
| open_options_mean | 3.01 | 3.20 | **3.10** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 76.60 | 70.29 | **73.45** |
| passes_completed_tracked | 99.67 | 86.67 | **93.17** |
| release_pass_completed_pct | 47.22 | 25 | **36.11** |
| releases_per_10min | 3.67 | 1.33 | **2.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 5 | 1.33 | **3.17** |
| ticks_with_le1_option_pct | 25.38 | 24.88 | **25.13** |
| width_m | 45.96 | 46.15 | **46.05** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.59 | 9.62 | **9.60** |
| accel_gt10_pct | 45.48 | 46.17 | **45.82** |
| accel_mean_mps2 | 9.59 | 9.61 | **9.60** |
| class_time_pct.0 | 5.70 | 5.43 | **5.57** |
| class_time_pct.1 | 3.08 | 3.37 | **3.23** |
| class_time_pct.2 | 68.49 | 70.50 | **69.50** |
| class_time_pct.3 | 22.73 | 20.69 | **21.71** |
| dspeed_max_mps_per_tick | 3.94 | 3.87 | **3.91** |
| heading_change_p95_deg_per_tick_gt3mps | 3.18 | 3.22 | **3.20** |
| heading_change_pct.0_10 | 99.67 | 99.67 | **99.67** |
| heading_change_pct.10_45 | 0.32 | 0.32 | **0.32** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 8.83 | 8.98 | **8.91** |
| lateral_accel_mean_mps2 | 6.96 | 7.16 | **7.06** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 93.53 | 86.59 | **90.06** |
| side_flips_by_class.0_share_pct | 26.41 | 23.00 | **24.70** |
| side_flips_by_class.1_per_player_min | 41.76 | 43.50 | **42.63** |
| side_flips_by_class.1_share_pct | 6.42 | 7.16 | **6.79** |
| side_flips_by_class.2_per_player_min | 14.58 | 15.21 | **14.89** |
| side_flips_by_class.2_share_pct | 49.59 | 52.44 | **51.01** |
| side_flips_by_class.3_per_player_min | 15.58 | 17.24 | **16.41** |
| side_flips_by_class.3_share_pct | 17.58 | 17.41 | **17.50** |
| side_flips_cause.desired_per_player_min | 6.05 | 5.73 | **5.89** |
| side_flips_cause.filter_per_player_min | 12.21 | 12.70 | **12.46** |
| side_flips_cause.limiter_per_player_min | 0.97 | 1.07 | **1.02** |
| side_flips_cause.sampler_per_player_min | 0.91 | 0.94 | **0.92** |
| side_flips_per_player_min | 20.14 | 20.44 | **20.29** |
| side_flips_schmitt_per_player_min | 31.16 | 32.16 | **31.66** |
| side_flips_speed_ge3_per_player_min | 23.82 | 23.54 | **23.68** |
| side_flips_speed_lt3_per_player_min | 9.91 | 11.29 | **10.60** |
| speed_oscillation_pct | 3.12 | 3.14 | **3.13** |
| turn_rate_mean_deg_per_s | 86.32 | 87.52 | **86.92** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 2.37 | 2.37 | **2.37** |
| any.stuck_mean_ticks | 27.13 | 27.13 | **27.13** |
| any.stuck_pairs | 9.33 | 9.33 | **9.33** |
| any.ticks_gt1cm_per_min | 6.43 | 6.43 | **6.43** |
| any.ticks_per_min | 31.67 | 31.67 | **31.67** |
| correction_vel_corrected_p50_mps | 0.76 | 0.88 | **0.82** |
| correction_vel_corrected_p99_mps | 10.53 | 9.93 | **10.23** |
| correction_vel_corrected_pct | 0.04 | 0.04 | **0.04** |
| correction_vel_max_mps | 11.02 | 12.77 | **11.90** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.03 | 0.03 | **0.03** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 2.33 | 2.33 | **2.33** |
| opponent.stuck_mean_ticks | 27.13 | 27.13 | **27.13** |
| opponent.stuck_pairs | 9.33 | 9.33 | **9.33** |
| opponent.ticks_gt1cm_per_min | 6.43 | 6.43 | **6.43** |
| opponent.ticks_per_min | 31.63 | 31.63 | **31.63** |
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
| depth.carrier_episode_mean_ticks | 13.72 | 13.72 | **13.72** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 947.7 | 947.7 | **947.7** |
| depth.max_cm | 2.34 | 2.34 | **2.34** |
| depth.mean_cm | 0.61 | 0.61 | **0.61** |
| depth.onset_closing_speed_mean_mps | 3.27 | 3.27 | **3.27** |
| depth.onset_closing_speed_shallow_mean_mps | 3.27 | 3.27 | **3.27** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 37.44 | 38.98 | **38.21** |
| dual_chaser_pct_of_loose | 14.05 | 14.66 | **14.35** |
| dual_chaser_ticks_per_min | 323.4 | 336.7 | **330.1** |
| engagers3_pct_of_carrier_ticks | 0 | 0.09 | **0.04** |
| engagers3_ticks_per_min | 0 | 0.60 | **0.30** |
| mark_steal_per_defender_min | 0.34 | 0.18 | **0.26** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 8.67 | 10.67 | **9.67** |
| headers_clear | 1 | 0.33 | **0.67** |
| headers_pass | 5.67 | 6 | **5.83** |
| headers_shot | 2 | 4.33 | **3.17** |
| jumps_gk | 5 | 3.67 | **4.33** |
| jumps_outfield | 20 | 20 | **20** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 44.31 | 38.12 | 31-46 |
| width_m | 45.84 | 37.28 | 35-48 |
| stretch_m | 20.24 (outside) | 16.74 (outside) | 7-16 |
| nearest_mate_mean_m | 12.29 | 10.43 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.50 | 5.08 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 semi_pro vs semi_pro (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty semi_pro --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `e6de1038473c8b6d` | |
| 2 | `7da4977fe92bb0fa` | |
| 3 | `ebfd4da4799cb9c0` | |

Match meta (mean over seeds): goals_total = 2.33, open_play_minutes = 10, open_play_pct_of_ticks = 95.75, shots_total = 19.33, ticks_simulated = 37605.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0.33 | **0.17** |
| goals | 1.33 | 1 | **1.17** |
| offsides | 0 | 0.67 | **0.33** |
| passes_completed_pct | 81.66 | 82.69 | **82.17** |
| possession_pct | 49.69 | 50.31 | **50** |
| shots | 9 | 10.33 | **9.67** |
| shots_on_target | 4.33 | 3.33 | **3.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 9 | 10.33 | **9.67** |
| goals_per_shot | 0.17 | 0.08 | **0.13** |
| mean_distance_m | 11.47 | 12.46 | **11.96** |
| outside_box_pct | 3.03 | 4.76 | **3.90** |
| penalties | 0 | 0 | **0** |
| per_10min | 9 | 10.33 | **9.67** |
| sot_pct | 54.04 | 31.75 | **42.89** |
| xg | 1.49 | 1.74 | **1.61** |
| xg_per_10min | 1.49 | 1.74 | **1.61** |
| xg_per_shot | 0.17 | 0.17 | **0.17** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 122 | 124.7 | **123.3** |
| clearances_per_10min | 5.67 | 5 | **5.33** |
| completion.ground_pct | 91.20 | 93.04 | **92.12** |
| completion.lofted_pct | 41.79 | 40.40 | **41.09** |
| completion.switch_pct | 0 | 50 | **25** |
| completion.through_pct | 86.60 | 88.59 | **87.60** |
| completion_pct | 76.56 | 78.42 | **77.49** |
| forward_share_pct | 67.69 | 65.61 | **66.65** |
| ground_share_pct | 41.36 | 35.76 | **38.56** |
| intercepted_pct | 19.07 | 17.80 | **18.44** |
| lofted_share_pct | 26.81 | 24.18 | **25.50** |
| mean_length_m | 17.02 | 16.55 | **16.79** |
| restart_passes_per_10min | 11.33 | 11 | **11.17** |
| switch_share_pct | 1.09 | 1.04 | **1.07** |
| through_share_pct | 31.83 | 40.06 | **35.94** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 19 | 18 | **18.50** |
| interceptions_per_10min | 22.33 | 23.33 | **22.83** |
| tackle_attempts_per_10min | 8 | 10.67 | **9.33** |
| tackle_success_pct | 50.34 | 36.26 | **43.30** |
| tackles_won_per_10min | 4 | 4.33 | **4.17** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.43 | 0.46 | **0.44** |
| closing_down_median_s | 0.05 | 0.09 | **0.07** |
| closing_down_unpressed_pct | 60.23 | 62.75 | **61.49** |
| pressure_share_pct | 23.74 | 24.34 | **24.04** |
| receptions_per_10min | 139 | 134.3 | **136.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 12.04 | 2.22 | **7.13** |
| goals_within_10s_per_10min | 0.67 | 0.33 | **0.50** |
| high_turnovers_won_per_10min | 4.67 | 9.67 | **7.17** |
| shot_pct_of_high_turnovers | 20.37 | 35.28 | **27.82** |
| shots_within_10s_per_10min | 1 | 3.33 | **2.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0 | **0.17** |
| fouls | 0 | 0.33 | **0.17** |
| fouls.challenge_per_10min | 0 | 0.33 | **0.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0 | 0.33 | **0.17** |
| fouls_per_yellow | NaN | 1 | **1** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0.33 | **0.17** |
| yellow_cards_per_10min | 0 | 0.33 | **0.17** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 10.67 | 14 | **12.33** |
| controlled_player_episodes_per_10min | 64 | 62.33 | **63.17** |
| episodes_per_10min | 120 | 120 | **120** |
| initiated_per_10min | 57 | 63 | **60** |
| off_ball_episodes_per_10min | 95.33 | 95.33 | **95.33** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 48.89 | 43.65 | **46.27** |
| catches | 2 | 1.33 | **1.67** |
| claims_non_save | 0.33 | 0.67 | **0.50** |
| dive.count | 4.33 | 5.33 | **4.83** |
| dive.down_max_ticks | 35 | 40.67 | **37.83** |
| dive.down_mean_ticks | 21.17 | 23.20 | **22.18** |
| dive.duration_max_ticks | 47 | 57.67 | **52.33** |
| dive.duration_mean_ticks | 29.67 | 31.77 | **30.72** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 15 | 17.86 | **16.43** |
| dive.live_ball_down.airborne_ticks_per_10min | 46 | 57.67 | **51.83** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 49.67 | 58.67 | **54.17** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 6 | 2.67 | **4.33** |
| dive.live_ball_down_ticks | 55.67 | 61.33 | **58.50** |
| dive.live_ball_down_ticks_per_10min | 55.67 | 61.33 | **58.50** |
| dive.per_10min | 4.33 | 5.33 | **4.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 64.97 | 59.38 | **62.17** |
| excursion_mean_s | 1.34 | 1.12 | **1.23** |
| excursions_gt1s_per_10min | 2 | 2.67 | **2.33** |
| gathers | 2.33 | 2 | **2.17** |
| goals_conceded | 1 | 1.33 | **1.17** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 1 | **0.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.47 | 1.54 | **1.50** |
| hands.hold_mean_s | 1.15 | 1.39 | **1.27** |
| hands.holds | 2 | 2 | **2** |
| line_dist_at_conceded_shot_mean_m | 3.15 | 2.78 | **2.97** |
| line_dist_max_m | 7.80 | 8.02 | **7.91** |
| line_dist_mean_m | 4.38 | 4.49 | **4.44** |
| parries | 2.33 | 2.33 | **2.33** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.95 | 0.92 | **0.93** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 5 | 5.33 | **5.17** |
| rush_per_10min | 5 | 5.33 | **5.17** |
| saves | 4.33 | 4 | **4.17** |
| tips_over | 0 | 0.33 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 20.93 | 22.47 | **21.70** |
| attacking.anchor_dist_m.forward | 23.58 | 22.52 | **23.05** |
| attacking.anchor_dist_m.goalkeeper | 2.20 | 2.25 | **2.22** |
| attacking.anchor_dist_m.midfielder | 19.24 | 18.15 | **18.69** |
| attacking.anchor_dist_shape_m.defender | 16.90 | 15.69 | **16.30** |
| attacking.anchor_dist_shape_m.forward | 16.56 | 17.71 | **17.14** |
| attacking.anchor_dist_shape_m.midfielder | 12.15 | 10.71 | **11.43** |
| attacking.bbox_area_m2 | 1957.0 | 2046.0 | **2001.5** |
| attacking.bbox_depth_m | 43.01 | 43.07 | **43.04** |
| attacking.bbox_width_m | 44.39 | 46.22 | **45.31** |
| attacking.length_m | 43.01 | 43.07 | **43.04** |
| attacking.nearest_mate_mean_m | 11.91 | 12.20 | **12.05** |
| attacking.nearest_mate_p10_m | 5.39 | 5.73 | **5.56** |
| attacking.pct_of_open_play | 51.26 | 48.74 | **50** |
| attacking.stretch_m | 19.61 | 20.01 | **19.81** |
| attacking.width_m | 44.39 | 46.22 | **45.31** |
| defending.anchor_dist_m.defender | 18.80 | 20.36 | **19.58** |
| defending.anchor_dist_m.forward | 28.37 | 25.86 | **27.12** |
| defending.anchor_dist_m.goalkeeper | 2.54 | 2.52 | **2.53** |
| defending.anchor_dist_m.midfielder | 19.92 | 18.44 | **19.18** |
| defending.anchor_dist_shape_m.defender | 17.70 | 16.63 | **17.16** |
| defending.anchor_dist_shape_m.forward | 18.86 | 18.43 | **18.64** |
| defending.anchor_dist_shape_m.midfielder | 11.71 | 10.16 | **10.94** |
| defending.bbox_area_m2 | 1475.4 | 1553.8 | **1514.6** |
| defending.bbox_depth_m | 37.71 | 38.40 | **38.06** |
| defending.bbox_width_m | 37.52 | 38.50 | **38.01** |
| defending.length_m | 37.71 | 38.40 | **38.06** |
| defending.line_x_std_m | 5.41 | 5.88 | **5.65** |
| defending.line_x_variance_m2 | 59.73 | 62.60 | **61.16** |
| defending.nearest_mate_mean_m | 10.31 | 10.58 | **10.44** |
| defending.nearest_mate_p10_m | 5.08 | 5.04 | **5.06** |
| defending.pct_of_open_play | 48.74 | 51.26 | **50** |
| defending.pct_outfield_behind_ball | 68.04 | 69.18 | **68.61** |
| defending.stretch_m | 16.61 | 17.00 | **16.80** |
| defending.swarm2_pct | 0.17 | 0.20 | **0.18** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.52 | 38.50 | **38.01** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 17.67 | 15 | **16.33** |
| counterpress_pct | 32.03 | 46.80 | **39.41** |
| forward_recovery_speed_mps_0_5s | 7.05 | 7.19 | **7.12** |
| forward_sprint_share_0_5s | 69.20 | 70.06 | **69.63** |
| forward_sprint_share_0_5s_7mps | 57.82 | 59.85 | **58.83** |
| forwards_staying_high_mean | 1.99 | 1.25 | **1.62** |
| in_shape_at_turnover_pct | 45.97 | 63.11 | **54.54** |
| mid_recovery_speed_mps_0_5s | 6.51 | 6.50 | **6.50** |
| mid_sprint_share_0_5s | 61.29 | 61.15 | **61.22** |
| mid_sprint_share_0_5s_7mps | 48.82 | 50.58 | **49.70** |
| outfield_stamina_end_permille | 897.9 | 893.0 | **895.5** |
| pct_outfield_behind_ball_at_3s | 61.69 | 73.97 | **67.83** |
| pct_outfield_behind_ball_at_6s | 63.88 | 81.11 | **72.50** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 14.81 | 8.44 | **11.63** |
| time_to_shape_s | 1.53 | 1.20 | **1.37** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 40.61 | 16.88 | **28.75** |
| time_to_shape_static_s | 1.39 | 1.07 | **1.23** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.01 | 18.64 | **18.32** |
| cluster_pct | 6.55 | 3.90 | **5.22** |
| depth_m | 42.46 | 41.41 | **41.93** |
| forward_options_mean | 0.63 | 0.52 | **0.57** |
| nearest_option_dist_m | 13.64 | 13.14 | **13.39** |
| open_options_mean | 3.34 | 3.14 | **3.24** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 74.14 | 63.27 | **68.71** |
| passes_completed_tracked | 94 | 97 | **95.50** |
| release_pass_completed_pct | 25 | 41.67 | **33.33** |
| releases_per_10min | 1 | 3.33 | **2.17** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 3 | 2.33 | **2.67** |
| ticks_with_le1_option_pct | 26.39 | 25.13 | **25.76** |
| width_m | 43.76 | 45.68 | **44.72** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.55 | 9.37 | **9.46** |
| accel_gt10_pct | 45.53 | 44.47 | **45.00** |
| accel_mean_mps2 | 9.54 | 9.36 | **9.45** |
| class_time_pct.0 | 5.90 | 5.83 | **5.86** |
| class_time_pct.1 | 3.04 | 3.04 | **3.04** |
| class_time_pct.2 | 71.83 | 72.05 | **71.94** |
| class_time_pct.3 | 19.23 | 19.08 | **19.16** |
| dspeed_max_mps_per_tick | 4.05 | 3.97 | **4.01** |
| heading_change_p95_deg_per_tick_gt3mps | 3.11 | 3.13 | **3.12** |
| heading_change_pct.0_10 | 99.71 | 99.74 | **99.72** |
| heading_change_pct.10_45 | 0.28 | 0.25 | **0.26** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 9.43 | 9.12 | **9.27** |
| lateral_accel_mean_mps2 | 6.95 | 6.90 | **6.93** |
| reversals_per_player_min | 0.00 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 94.25 | 101.3 | **97.76** |
| side_flips_by_class.0_share_pct | 25.86 | 27.65 | **26.76** |
| side_flips_by_class.1_per_player_min | 50.39 | 46.39 | **48.39** |
| side_flips_by_class.1_share_pct | 7.17 | 6.57 | **6.87** |
| side_flips_by_class.2_per_player_min | 15.77 | 15.09 | **15.43** |
| side_flips_by_class.2_share_pct | 52.90 | 50.95 | **51.92** |
| side_flips_by_class.3_per_player_min | 15.74 | 16.62 | **16.18** |
| side_flips_by_class.3_share_pct | 14.06 | 14.83 | **14.45** |
| side_flips_cause.desired_per_player_min | 6.47 | 6.71 | **6.59** |
| side_flips_cause.filter_per_player_min | 12.86 | 12.59 | **12.73** |
| side_flips_cause.limiter_per_player_min | 1.26 | 1.22 | **1.24** |
| side_flips_cause.sampler_per_player_min | 0.83 | 0.83 | **0.83** |
| side_flips_per_player_min | 21.43 | 21.34 | **21.39** |
| side_flips_schmitt_per_player_min | 32.88 | 32.42 | **32.65** |
| side_flips_speed_ge3_per_player_min | 24.40 | 24.38 | **24.39** |
| side_flips_speed_lt3_per_player_min | 10.73 | 10.28 | **10.51** |
| speed_oscillation_pct | 3.13 | 3.11 | **3.12** |
| turn_rate_mean_deg_per_s | 81.67 | 80.39 | **81.03** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 2.83 | 2.83 | **2.83** |
| any.stuck_mean_ticks | 23.36 | 23.36 | **23.36** |
| any.stuck_pairs | 10.67 | 10.67 | **10.67** |
| any.ticks_gt1cm_per_min | 6.53 | 6.53 | **6.53** |
| any.ticks_per_min | 31.80 | 31.80 | **31.80** |
| correction_vel_corrected_p50_mps | 0.75 | 0.53 | **0.64** |
| correction_vel_corrected_p99_mps | 10.51 | 9.36 | **9.94** |
| correction_vel_corrected_pct | 0.05 | 0.04 | **0.05** |
| correction_vel_max_mps | 13.37 | 10.85 | **12.11** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.04 | 0.03 | **0.04** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 2.83 | 2.83 | **2.83** |
| opponent.stuck_mean_ticks | 23.36 | 23.36 | **23.36** |
| opponent.stuck_pairs | 10.67 | 10.67 | **10.67** |
| opponent.ticks_gt1cm_per_min | 6.53 | 6.53 | **6.53** |
| opponent.ticks_per_min | 31.80 | 31.80 | **31.80** |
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
| depth.carrier_episode_mean_ticks | 11.74 | 11.74 | **11.74** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 1139.7 | 1139.7 | **1139.7** |
| depth.max_cm | 1.99 | 1.99 | **1.99** |
| depth.mean_cm | 0.61 | 0.61 | **0.61** |
| depth.onset_closing_speed_mean_mps | 2.36 | 2.36 | **2.36** |
| depth.onset_closing_speed_shallow_mean_mps | 2.36 | 2.36 | **2.36** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 42.58 | 43.52 | **43.05** |
| dual_chaser_pct_of_loose | 14.44 | 13.17 | **13.81** |
| dual_chaser_ticks_per_min | 322.9 | 294.9 | **308.9** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.16 | 0.20 | **0.18** |
| max_simultaneous_chasers | 4 | 3.67 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 13.33 | 13.33 | **13.33** |
| headers_clear | 0.33 | 0 | **0.17** |
| headers_pass | 10.67 | 10.33 | **10.50** |
| headers_shot | 2.33 | 3 | **2.67** |
| jumps_gk | 3.67 | 4.67 | **4.17** |
| jumps_outfield | 25.67 | 28.33 | **27** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 43.04 | 38.06 | 31-46 |
| width_m | 45.31 | 38.01 | 35-48 |
| stretch_m | 19.81 (outside) | 16.80 (outside) | 7-16 |
| nearest_mate_mean_m | 12.05 | 10.44 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.56 | 5.06 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `4c44027b0343d457` | |
| 2 | `553f085eb8c1a6db` | |
| 3 | `9e2d4509cd3b8fec` | |

Match meta (mean over seeds): goals_total = 1.33, open_play_minutes = 10, open_play_pct_of_ticks = 97.27, shots_total = 11, ticks_simulated = 37012

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 0 | 1.33 | **0.67** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 81.97 | 82.46 | **82.22** |
| possession_pct | 50.92 | 49.08 | **50** |
| shots | 5 | 6 | **5.50** |
| shots_on_target | 2 | 2.67 | **2.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5 | 6 | **5.50** |
| goals_per_shot | 0 | 0.22 | **0.11** |
| mean_distance_m | 12.95 | 11.57 | **12.26** |
| outside_box_pct | 11.11 | 0 | **5.56** |
| penalties | 0 | 0 | **0** |
| per_10min | 5 | 6 | **5.50** |
| sot_pct | 43.89 | 48.61 | **46.25** |
| xg | 0.74 | 1.08 | **0.91** |
| xg_per_10min | 0.74 | 1.08 | **0.91** |
| xg_per_shot | 0.15 | 0.17 | **0.16** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 155.7 | 138 | **146.8** |
| clearances_per_10min | 4.33 | 6.33 | **5.33** |
| completion.ground_pct | 89.82 | 93.09 | **91.46** |
| completion.lofted_pct | 39.61 | 36.60 | **38.11** |
| completion.switch_pct | 66.67 | 50 | **58.33** |
| completion.through_pct | 91.81 | 90.86 | **91.34** |
| completion_pct | 78.28 | 78.70 | **78.49** |
| forward_share_pct | 59.48 | 62.61 | **61.04** |
| ground_share_pct | 40.07 | 38.99 | **39.53** |
| intercepted_pct | 17.06 | 18.65 | **17.85** |
| lofted_share_pct | 24.29 | 23.84 | **24.07** |
| mean_length_m | 15.77 | 16.73 | **16.25** |
| restart_passes_per_10min | 8.33 | 6.67 | **7.50** |
| switch_share_pct | 0.82 | 1.45 | **1.14** |
| through_share_pct | 35.63 | 37.16 | **36.40** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 18.33 | 23 | **20.67** |
| interceptions_per_10min | 25.67 | 26.33 | **26** |
| tackle_attempts_per_10min | 14 | 14.67 | **14.33** |
| tackle_success_pct | 66.51 | 62.31 | **64.41** |
| tackles_won_per_10min | 9.33 | 9 | **9.17** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.34 | **0.33** |
| closing_down_median_s | 0.01 | 0.04 | **0.02** |
| closing_down_unpressed_pct | 62.39 | 60.46 | **61.42** |
| pressure_share_pct | 22.25 | 21.33 | **21.79** |
| receptions_per_10min | 155 | 166.7 | **160.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 7.54 | **3.77** |
| goals_within_10s_per_10min | 0 | 0.67 | **0.33** |
| high_turnovers_won_per_10min | 5.67 | 9 | **7.33** |
| shot_pct_of_high_turnovers | 32.59 | 35.71 | **34.15** |
| shots_within_10s_per_10min | 1.33 | 3.33 | **2.33** |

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
| carrier_episodes_per_10min | 14.67 | 11 | **12.83** |
| controlled_player_episodes_per_10min | 60 | 62.33 | **61.17** |
| episodes_per_10min | 115.7 | 115.7 | **115.7** |
| initiated_per_10min | 50.67 | 65 | **57.83** |
| off_ball_episodes_per_10min | 90 | 90 | **90** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 50 | 50 | **50** |
| catches | 1.33 | 1 | **1.17** |
| claims_non_save | 0.33 | 1 | **0.67** |
| dive.count | 3 | 2.67 | **2.83** |
| dive.down_max_ticks | 51.67 | 39.67 | **45.67** |
| dive.down_mean_ticks | 31.44 | 24.72 | **28.08** |
| dive.duration_max_ticks | 75 | 54 | **64.50** |
| dive.duration_mean_ticks | 44.61 | 35.56 | **40.08** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.67 | 0.33 | **0.50** |
| dive.in_goal_scored_pct | 44.44 | 0 | **22.22** |
| dive.live_ball_down.airborne_ticks_per_10min | 38.67 | 32.67 | **35.67** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 40 | 42 | **41** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 1.33 | 0.33 | **0.83** |
| dive.live_ball_down_ticks | 41.33 | 42.33 | **41.83** |
| dive.live_ball_down_ticks_per_10min | 41.33 | 42.33 | **41.83** |
| dive.per_10min | 3 | 2.67 | **2.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 92.50 | 67.11 | **79.81** |
| excursion_mean_s | 0.97 | 0.93 | **0.95** |
| excursions_gt1s_per_10min | 1.67 | 0.67 | **1.17** |
| gathers | 1.67 | 2 | **1.83** |
| goals_conceded | 1.33 | 0 | **0.67** |
| goals_conceded_gk_gt3m_off_line | 1 | 0 | **0.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.10 | 1.56 | **1.33** |
| hands.hold_mean_s | 1.09 | 1.28 | **1.18** |
| hands.holds | 1.33 | 2 | **1.67** |
| line_dist_at_conceded_shot_mean_m | 3.84 | 0 | **1.92** |
| line_dist_max_m | 8.66 | 7.40 | **8.03** |
| line_dist_mean_m | 4.50 | 4.53 | **4.51** |
| parries | 1 | 0.67 | **0.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.73 | 0.66 | **0.69** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 4.67 | 4.33 | **4.50** |
| rush_per_10min | 4.67 | 4.33 | **4.50** |
| saves | 2.33 | 2.33 | **2.33** |
| tips_over | 0 | 0.67 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.67 | 21.47 | **20.57** |
| attacking.anchor_dist_m.forward | 25.83 | 23.50 | **24.66** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.25 | **2.24** |
| attacking.anchor_dist_m.midfielder | 16.69 | 16.95 | **16.82** |
| attacking.anchor_dist_shape_m.defender | 15.42 | 16.01 | **15.72** |
| attacking.anchor_dist_shape_m.forward | 19.90 | 18.49 | **19.20** |
| attacking.anchor_dist_shape_m.midfielder | 9.82 | 10.14 | **9.98** |
| attacking.bbox_area_m2 | 1861.0 | 1935.5 | **1898.3** |
| attacking.bbox_depth_m | 41.24 | 41.09 | **41.17** |
| attacking.bbox_width_m | 44.03 | 45.85 | **44.94** |
| attacking.length_m | 41.24 | 41.09 | **41.17** |
| attacking.nearest_mate_mean_m | 11.64 | 11.89 | **11.77** |
| attacking.nearest_mate_p10_m | 5.33 | 5.41 | **5.37** |
| attacking.pct_of_open_play | 50.66 | 49.34 | **50** |
| attacking.stretch_m | 19.09 | 19.45 | **19.27** |
| attacking.width_m | 44.03 | 45.85 | **44.94** |
| defending.anchor_dist_m.defender | 18.30 | 19.42 | **18.86** |
| defending.anchor_dist_m.forward | 29.00 | 27.09 | **28.04** |
| defending.anchor_dist_m.goalkeeper | 2.52 | 2.48 | **2.50** |
| defending.anchor_dist_m.midfielder | 17.90 | 18.04 | **17.97** |
| defending.anchor_dist_shape_m.defender | 16.78 | 16.82 | **16.80** |
| defending.anchor_dist_shape_m.forward | 20.93 | 19.74 | **20.33** |
| defending.anchor_dist_shape_m.midfielder | 10.17 | 10.35 | **10.26** |
| defending.bbox_area_m2 | 1459.7 | 1426.8 | **1443.2** |
| defending.bbox_depth_m | 37.25 | 35.97 | **36.61** |
| defending.bbox_width_m | 37.55 | 37.69 | **37.62** |
| defending.length_m | 37.25 | 35.97 | **36.61** |
| defending.line_x_std_m | 5.74 | 5.35 | **5.55** |
| defending.line_x_variance_m2 | 61.60 | 52.81 | **57.20** |
| defending.nearest_mate_mean_m | 10.25 | 9.99 | **10.12** |
| defending.nearest_mate_p10_m | 5.17 | 4.77 | **4.97** |
| defending.pct_of_open_play | 49.34 | 50.66 | **50** |
| defending.pct_outfield_behind_ball | 69.19 | 71.02 | **70.10** |
| defending.stretch_m | 16.55 | 16.29 | **16.42** |
| defending.swarm2_pct | 0.10 | 0.41 | **0.26** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.55 | 37.69 | **37.62** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 23.33 | 18.33 | **20.83** |
| counterpress_pct | 44.42 | 50.97 | **47.70** |
| forward_recovery_speed_mps_0_5s | 7.02 | 7.08 | **7.05** |
| forward_sprint_share_0_5s | 67.85 | 69.55 | **68.70** |
| forward_sprint_share_0_5s_7mps | 57.16 | 57.51 | **57.33** |
| forwards_staying_high_mean | 1.60 | 1.37 | **1.49** |
| in_shape_at_turnover_pct | 61.37 | 62.88 | **62.13** |
| mid_recovery_speed_mps_0_5s | 6.58 | 6.61 | **6.60** |
| mid_sprint_share_0_5s | 63.29 | 61.95 | **62.62** |
| mid_sprint_share_0_5s_7mps | 51.70 | 49.27 | **50.48** |
| outfield_stamina_end_permille | 900.9 | 903.9 | **902.4** |
| pct_outfield_behind_ball_at_3s | 66.64 | 68.44 | **67.54** |
| pct_outfield_behind_ball_at_6s | 67.89 | 78.10 | **72.99** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 7.04 | 1.85 | **4.44** |
| time_to_shape_s | 1.21 | 1.26 | **1.23** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 25.46 | 14.62 | **20.04** |
| time_to_shape_static_s | 1.07 | 1.10 | **1.08** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 17.27 | 16.50 | **16.89** |
| cluster_pct | 6.35 | 5.72 | **6.03** |
| depth_m | 40.26 | 39.75 | **40.01** |
| forward_options_mean | 0.55 | 0.54 | **0.55** |
| nearest_option_dist_m | 13.10 | 13.32 | **13.21** |
| open_options_mean | 3.49 | 3.26 | **3.37** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 71.71 | 70.32 | **71.01** |
| passes_completed_tracked | 121.3 | 109.3 | **115.3** |
| release_pass_completed_pct | 60 | 49.29 | **54.64** |
| releases_per_10min | 3.33 | 5.33 | **4.33** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 2.33 | 1 | **1.67** |
| ticks_with_le1_option_pct | 21.09 | 21.89 | **21.49** |
| width_m | 43.83 | 45.22 | **44.53** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.64 | 9.64 | **9.64** |
| accel_gt10_pct | 46.33 | 46.39 | **46.36** |
| accel_mean_mps2 | 9.61 | 9.61 | **9.61** |
| class_time_pct.0 | 6.24 | 6.04 | **6.14** |
| class_time_pct.1 | 2.83 | 3.01 | **2.92** |
| class_time_pct.2 | 70.63 | 71.93 | **71.28** |
| class_time_pct.3 | 20.30 | 19.02 | **19.66** |
| dspeed_max_mps_per_tick | 4.16 | 4.07 | **4.12** |
| heading_change_p95_deg_per_tick_gt3mps | 3.12 | 3.13 | **3.12** |
| heading_change_pct.0_10 | 99.72 | 99.72 | **99.72** |
| heading_change_pct.10_45 | 0.27 | 0.27 | **0.27** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 10.23 | 9.92 | **10.07** |
| lateral_accel_mean_mps2 | 7.06 | 7.17 | **7.11** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 102.3 | 101.6 | **101.9** |
| side_flips_by_class.0_share_pct | 27.44 | 26.88 | **27.16** |
| side_flips_by_class.1_per_player_min | 49.47 | 50.10 | **49.78** |
| side_flips_by_class.1_share_pct | 5.98 | 6.65 | **6.32** |
| side_flips_by_class.2_per_player_min | 16.52 | 16.00 | **16.26** |
| side_flips_by_class.2_share_pct | 50.18 | 50.54 | **50.36** |
| side_flips_by_class.3_per_player_min | 18.79 | 19.07 | **18.93** |
| side_flips_by_class.3_share_pct | 16.40 | 15.93 | **16.16** |
| side_flips_cause.desired_per_player_min | 7.32 | 7.17 | **7.25** |
| side_flips_cause.filter_per_player_min | 13.87 | 13.62 | **13.75** |
| side_flips_cause.limiter_per_player_min | 1.09 | 1.05 | **1.07** |
| side_flips_cause.sampler_per_player_min | 0.97 | 0.93 | **0.95** |
| side_flips_per_player_min | 23.25 | 22.78 | **23.01** |
| side_flips_schmitt_per_player_min | 35.12 | 34.11 | **34.62** |
| side_flips_speed_ge3_per_player_min | 26.24 | 25.92 | **26.08** |
| side_flips_speed_lt3_per_player_min | 12.15 | 11.01 | **11.58** |
| speed_oscillation_pct | 3.25 | 3.23 | **3.24** |
| turn_rate_mean_deg_per_s | 82.83 | 82.88 | **82.85** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 1.67 | 1.67 | **1.67** |
| any.stuck_mean_ticks | 22.09 | 22.09 | **22.09** |
| any.stuck_pairs | 7 | 7 | **7** |
| any.ticks_gt1cm_per_min | 4.93 | 4.93 | **4.93** |
| any.ticks_per_min | 19.77 | 19.77 | **19.77** |
| correction_vel_corrected_p50_mps | 0.52 | 0.55 | **0.54** |
| correction_vel_corrected_p99_mps | 13.16 | 12.96 | **13.06** |
| correction_vel_corrected_pct | 0.04 | 0.05 | **0.04** |
| correction_vel_max_mps | 13.62 | 13.89 | **13.75** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.03 | 0.03 | **0.03** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 1.67 | 1.67 | **1.67** |
| opponent.stuck_mean_ticks | 22.09 | 22.09 | **22.09** |
| opponent.stuck_pairs | 7 | 7 | **7** |
| opponent.ticks_gt1cm_per_min | 4.93 | 4.93 | **4.93** |
| opponent.ticks_per_min | 19.77 | 19.77 | **19.77** |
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
| depth.carrier_episode_mean_ticks | 12.23 | 12.23 | **12.23** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 759.3 | 759.3 | **759.3** |
| depth.max_cm | 1.72 | 1.72 | **1.72** |
| depth.mean_cm | 0.68 | 0.68 | **0.68** |
| depth.onset_closing_speed_mean_mps | 1.86 | 1.86 | **1.86** |
| depth.onset_closing_speed_shallow_mean_mps | 1.86 | 1.86 | **1.86** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 42.24 | 42.83 | **42.53** |
| dual_chaser_pct_of_loose | 14.85 | 14.76 | **14.80** |
| dual_chaser_ticks_per_min | 350.3 | 348.5 | **349.4** |
| engagers3_pct_of_carrier_ticks | 0 | 0.02 | **0.01** |
| engagers3_ticks_per_min | 0 | 0.13 | **0.07** |
| mark_steal_per_defender_min | 0.14 | 0.29 | **0.21** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 15.33 | 15 | **15.17** |
| headers_clear | 1 | 0.33 | **0.67** |
| headers_pass | 12.33 | 13.67 | **13** |
| headers_shot | 2 | 1 | **1.50** |
| jumps_gk | 1.33 | 2.33 | **1.83** |
| jumps_outfield | 35 | 31.67 | **33.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.17 | 36.61 | 31-46 |
| width_m | 44.94 | 37.62 | 35-48 |
| stretch_m | 19.27 (outside) | 16.42 (outside) | 7-16 |
| nearest_mate_mean_m | 11.77 | 10.12 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.37 | 4.97 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 world_class vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `70bd126bc2d320f9` | |
| 2 | `3599eac7dfe4e71e` | |
| 3 | `60924685e78f676c` | |

Match meta (mean over seeds): goals_total = 1, open_play_minutes = 10, open_play_pct_of_ticks = 96.62, shots_total = 9.67, ticks_simulated = 37261.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0.33 | **0.17** |
| goals | 0.33 | 0.67 | **0.50** |
| offsides | 0 | 0.67 | **0.33** |
| passes_completed_pct | 79.82 | 78.29 | **79.06** |
| possession_pct | 49.91 | 50.09 | **50** |
| shots | 3.33 | 6.33 | **4.83** |
| shots_on_target | 1.67 | 3 | **2.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 3.33 | 6.33 | **4.83** |
| goals_per_shot | 0.06 | 0.07 | **0.07** |
| mean_distance_m | 13.85 | 12.00 | **12.93** |
| outside_box_pct | 0 | 11.67 | **5.83** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 3.33 | 6.33 | **4.83** |
| sot_pct | 61.11 | 32.50 | **46.81** |
| xg | 0.62 | 1.23 | **0.93** |
| xg_per_10min | 0.62 | 1.23 | **0.93** |
| xg_per_shot | 0.16 | 0.19 | **0.17** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 156 | 153.3 | **154.7** |
| clearances_per_10min | 3.67 | 1.33 | **2.50** |
| completion.ground_pct | 88.99 | 85.16 | **87.08** |
| completion.lofted_pct | 35.57 | 36.47 | **36.02** |
| completion.switch_pct | 66.67 | 66.67 | **66.67** |
| completion.through_pct | 94.32 | 93.55 | **93.94** |
| completion_pct | 77.01 | 76.04 | **76.53** |
| forward_share_pct | 59.94 | 64.02 | **61.98** |
| ground_share_pct | 43.16 | 43.88 | **43.52** |
| intercepted_pct | 17.41 | 16.00 | **16.70** |
| lofted_share_pct | 25.74 | 24.29 | **25.01** |
| mean_length_m | 16.60 | 16.32 | **16.46** |
| restart_passes_per_10min | 14.67 | 9.33 | **12** |
| switch_share_pct | 1.03 | 0.66 | **0.84** |
| through_share_pct | 31.10 | 31.83 | **31.46** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 20.67 | 21 | **20.83** |
| interceptions_per_10min | 24.67 | 27 | **25.83** |
| tackle_attempts_per_10min | 12.67 | 16.33 | **14.50** |
| tackle_success_pct | 76.24 | 77.83 | **77.04** |
| tackles_won_per_10min | 9.67 | 13 | **11.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.31 | 0.37 | **0.34** |
| closing_down_median_s | 0.03 | 0.05 | **0.04** |
| closing_down_unpressed_pct | 60.81 | 64.08 | **62.45** |
| pressure_share_pct | 20.15 | 20.09 | **20.12** |
| receptions_per_10min | 165.7 | 170.7 | **168.2** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 3.70 | **1.85** |
| goals_within_10s_per_10min | 0 | 0.33 | **0.17** |
| high_turnovers_won_per_10min | 9 | 9.33 | **9.17** |
| shot_pct_of_high_turnovers | 16.19 | 16.67 | **16.43** |
| shots_within_10s_per_10min | 1.33 | 2.33 | **1.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0 | **0** |
| fouls | 0 | 0.33 | **0.17** |
| fouls.challenge_per_10min | 0 | 0.33 | **0.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0 | 0.33 | **0.17** |
| penalties_awarded | 0.33 | 0 | **0.17** |
| penalties_conceded | 0 | 0.33 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 9 | 11 | **10** |
| controlled_player_episodes_per_10min | 60 | 59.67 | **59.83** |
| episodes_per_10min | 116.3 | 116.3 | **116.3** |
| initiated_per_10min | 57 | 59.33 | **58.17** |
| off_ball_episodes_per_10min | 96.33 | 96.33 | **96.33** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 50 | 83.33 | **66.67** |
| catches | 1.33 | 1.67 | **1.50** |
| claims_non_save | 0.33 | 0 | **0.17** |
| dive.count | 2.67 | 1.67 | **2.17** |
| dive.down_max_ticks | 43.33 | 46 | **44.67** |
| dive.down_mean_ticks | 27.69 | 41.22 | **34.46** |
| dive.duration_max_ticks | 65 | 69 | **67** |
| dive.duration_mean_ticks | 47.08 | 67.11 | **57.10** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0.33 | **0.33** |
| dive.in_goal_scored_pct | 0 | 11.11 | **5.56** |
| dive.live_ball_down.airborne_ticks_per_10min | 21 | 24 | **22.50** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 26.33 | 24 | **25.17** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 8.67 | 0 | **4.33** |
| dive.live_ball_down_ticks | 35 | 24 | **29.50** |
| dive.live_ball_down_ticks_per_10min | 35 | 24 | **29.50** |
| dive.per_10min | 2.67 | 1.67 | **2.17** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 96.64 | 133.1 | **114.9** |
| excursion_mean_s | 0.99 | 0.92 | **0.95** |
| excursions_gt1s_per_10min | 2 | 1.33 | **1.67** |
| gathers | 1.67 | 1.67 | **1.67** |
| goals_conceded | 0.67 | 0.33 | **0.50** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 0.33 | **0.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.45 | 1.60 | **1.52** |
| hands.hold_mean_s | 1.85 | 1.21 | **1.53** |
| hands.holds | 1.33 | 1.67 | **1.50** |
| line_dist_at_conceded_shot_mean_m | 1.60 | 1.93 | **1.77** |
| line_dist_max_m | 8.20 | 7.28 | **7.74** |
| line_dist_mean_m | 4.45 | 4.49 | **4.47** |
| parries | 1.67 | 0.33 | **1** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.84 | 0.62 | **0.73** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 4.67 | 4 | **4.33** |
| rush_per_10min | 4.67 | 4 | **4.33** |
| saves | 3 | 2 | **2.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.40 | 22.00 | **20.20** |
| attacking.anchor_dist_m.forward | 24.50 | 22.16 | **23.33** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.24 | **2.24** |
| attacking.anchor_dist_m.midfielder | 17.84 | 18.32 | **18.08** |
| attacking.anchor_dist_shape_m.defender | 14.56 | 16.93 | **15.75** |
| attacking.anchor_dist_shape_m.forward | 18.95 | 17.57 | **18.26** |
| attacking.anchor_dist_shape_m.midfielder | 11.87 | 12.45 | **12.16** |
| attacking.bbox_area_m2 | 1919.7 | 1947.2 | **1933.5** |
| attacking.bbox_depth_m | 42.06 | 41.04 | **41.55** |
| attacking.bbox_width_m | 44.78 | 46.26 | **45.52** |
| attacking.length_m | 42.06 | 41.04 | **41.55** |
| attacking.nearest_mate_mean_m | 11.77 | 11.85 | **11.81** |
| attacking.nearest_mate_p10_m | 5.25 | 5.42 | **5.33** |
| attacking.pct_of_open_play | 50.71 | 49.29 | **50** |
| attacking.stretch_m | 19.45 | 19.49 | **19.47** |
| attacking.width_m | 44.78 | 46.26 | **45.52** |
| defending.anchor_dist_m.defender | 17.47 | 20.90 | **19.18** |
| defending.anchor_dist_m.forward | 28.77 | 25.28 | **27.03** |
| defending.anchor_dist_m.goalkeeper | 2.55 | 2.62 | **2.59** |
| defending.anchor_dist_m.midfielder | 18.79 | 18.66 | **18.72** |
| defending.anchor_dist_shape_m.defender | 16.16 | 18.25 | **17.20** |
| defending.anchor_dist_shape_m.forward | 21.06 | 19.50 | **20.28** |
| defending.anchor_dist_shape_m.midfielder | 11.82 | 12.52 | **12.17** |
| defending.bbox_area_m2 | 1455.8 | 1480.8 | **1468.3** |
| defending.bbox_depth_m | 37.10 | 36.62 | **36.86** |
| defending.bbox_width_m | 37.71 | 38.52 | **38.11** |
| defending.length_m | 37.10 | 36.62 | **36.86** |
| defending.line_x_std_m | 5.92 | 6.59 | **6.26** |
| defending.line_x_variance_m2 | 62.98 | 74.09 | **68.53** |
| defending.nearest_mate_mean_m | 10.15 | 10.03 | **10.09** |
| defending.nearest_mate_p10_m | 5.05 | 4.77 | **4.91** |
| defending.pct_of_open_play | 49.29 | 50.71 | **50** |
| defending.pct_outfield_behind_ball | 69.49 | 69.94 | **69.72** |
| defending.stretch_m | 16.49 | 16.61 | **16.55** |
| defending.swarm2_pct | 0.23 | 0.38 | **0.30** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.71 | 38.52 | **38.11** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 23.67 | 21.67 | **22.67** |
| counterpress_pct | 49.21 | 66.93 | **58.07** |
| forward_recovery_speed_mps_0_5s | 7.14 | 6.86 | **7.00** |
| forward_sprint_share_0_5s | 70.71 | 64.98 | **67.84** |
| forward_sprint_share_0_5s_7mps | 59.67 | 55.20 | **57.44** |
| forwards_staying_high_mean | 1.73 | 1.81 | **1.77** |
| in_shape_at_turnover_pct | 57.41 | 71.78 | **64.60** |
| mid_recovery_speed_mps_0_5s | 6.61 | 6.56 | **6.59** |
| mid_sprint_share_0_5s | 63.41 | 61.50 | **62.46** |
| mid_sprint_share_0_5s_7mps | 50.31 | 49.90 | **50.10** |
| outfield_stamina_end_permille | 880.6 | 882.8 | **881.7** |
| pct_outfield_behind_ball_at_3s | 71.06 | 73.21 | **72.14** |
| pct_outfield_behind_ball_at_6s | 69.71 | 73.43 | **71.57** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 15.66 | 13.55 | **14.60** |
| time_to_shape_s | 0.94 | 0.81 | **0.87** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 24.85 | 19.69 | **22.27** |
| time_to_shape_static_s | 0.89 | 0.71 | **0.80** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 14.53 | 14.90 | **14.72** |
| cluster_pct | 12.05 | 8.48 | **10.27** |
| depth_m | 41.25 | 39.43 | **40.34** |
| forward_options_mean | 0.59 | 0.56 | **0.58** |
| nearest_option_dist_m | 12.36 | 12.83 | **12.59** |
| open_options_mean | 3.17 | 3.30 | **3.24** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 76.77 | 73.27 | **75.02** |
| passes_completed_tracked | 119.3 | 113.7 | **116.5** |
| release_pass_completed_pct | 91.67 | 69.44 | **80.56** |
| releases_per_10min | 3.33 | 4 | **3.67** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 1 | 0.67 | **0.83** |
| ticks_with_le1_option_pct | 23.54 | 21.77 | **22.65** |
| width_m | 44.43 | 45.26 | **44.84** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.91 | 9.77 | **9.84** |
| accel_gt10_pct | 47.61 | 46.83 | **47.22** |
| accel_mean_mps2 | 9.88 | 9.75 | **9.81** |
| class_time_pct.0 | 6.40 | 6.35 | **6.37** |
| class_time_pct.1 | 2.74 | 2.79 | **2.76** |
| class_time_pct.2 | 72.22 | 72.23 | **72.23** |
| class_time_pct.3 | 18.64 | 18.63 | **18.63** |
| dspeed_max_mps_per_tick | 4.76 | 4.42 | **4.59** |
| heading_change_p95_deg_per_tick_gt3mps | 3.08 | 3.10 | **3.09** |
| heading_change_pct.0_10 | 99.71 | 99.74 | **99.72** |
| heading_change_pct.10_45 | 0.28 | 0.25 | **0.27** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 10.48 | 10.01 | **10.24** |
| lateral_accel_mean_mps2 | 7.16 | 7.16 | **7.16** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 102.5 | 105.4 | **104.0** |
| side_flips_by_class.0_share_pct | 26.88 | 27.94 | **27.41** |
| side_flips_by_class.1_per_player_min | 53.87 | 57.42 | **55.64** |
| side_flips_by_class.1_share_pct | 6.01 | 6.72 | **6.37** |
| side_flips_by_class.2_per_player_min | 17.63 | 16.80 | **17.22** |
| side_flips_by_class.2_share_pct | 52.15 | 50.71 | **51.43** |
| side_flips_by_class.3_per_player_min | 19.60 | 18.83 | **19.22** |
| side_flips_by_class.3_share_pct | 14.96 | 14.63 | **14.80** |
| side_flips_cause.desired_per_player_min | 7.49 | 7.35 | **7.42** |
| side_flips_cause.filter_per_player_min | 14.65 | 14.34 | **14.49** |
| side_flips_cause.limiter_per_player_min | 1.25 | 1.23 | **1.24** |
| side_flips_cause.sampler_per_player_min | 1.04 | 1.03 | **1.03** |
| side_flips_per_player_min | 24.42 | 23.95 | **24.19** |
| side_flips_schmitt_per_player_min | 35.87 | 34.73 | **35.30** |
| side_flips_speed_ge3_per_player_min | 27.36 | 27.16 | **27.26** |
| side_flips_speed_lt3_per_player_min | 12.40 | 10.86 | **11.63** |
| speed_oscillation_pct | 3.22 | 3.25 | **3.24** |
| turn_rate_mean_deg_per_s | 82.02 | 80.93 | **81.48** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.04 | 0.04 | **0.04** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 2.67 | 2.67 | **2.67** |
| any.stuck_mean_ticks | 27.12 | 27.12 | **27.12** |
| any.stuck_pairs | 13.67 | 13.67 | **13.67** |
| any.ticks_gt1cm_per_min | 9.77 | 9.77 | **9.77** |
| any.ticks_per_min | 39.67 | 39.67 | **39.67** |
| correction_vel_corrected_p50_mps | 0.51 | 0.60 | **0.55** |
| correction_vel_corrected_p99_mps | 13.20 | 12.50 | **12.85** |
| correction_vel_corrected_pct | 0.05 | 0.06 | **0.05** |
| correction_vel_max_mps | 13.37 | 13.61 | **13.49** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.04 | 0.04 | **0.04** |
| opponent.depth_max_m | 0.04 | 0.04 | **0.04** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 2.67 | 2.67 | **2.67** |
| opponent.stuck_mean_ticks | 27.12 | 27.12 | **27.12** |
| opponent.stuck_pairs | 13.67 | 13.67 | **13.67** |
| opponent.ticks_gt1cm_per_min | 9.77 | 9.77 | **9.77** |
| opponent.ticks_per_min | 39.67 | 39.67 | **39.67** |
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
| depth.carrier_episode_mean_ticks | 14.37 | 14.37 | **14.37** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 1190.7 | 1190.7 | **1190.7** |
| depth.max_cm | 3.69 | 3.69 | **3.69** |
| depth.mean_cm | 0.70 | 0.70 | **0.70** |
| depth.onset_closing_speed_deep_mean_mps | 17.15 | 17.15 | **17.15** |
| depth.onset_closing_speed_mean_mps | 2.73 | 2.73 | **2.73** |
| depth.onset_closing_speed_shallow_mean_mps | 2.47 | 2.47 | **2.47** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 44.44 | 45.67 | **45.06** |
| dual_chaser_pct_of_loose | 15.45 | 14.26 | **14.86** |
| dual_chaser_ticks_per_min | 387.4 | 358.2 | **372.8** |
| engagers3_pct_of_carrier_ticks | 0 | 0.14 | **0.07** |
| engagers3_ticks_per_min | 0 | 0.70 | **0.35** |
| mark_steal_per_defender_min | 0.24 | 0.13 | **0.19** |
| max_simultaneous_chasers | 4.33 | 4.33 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 14.33 | 10.33 | **12.33** |
| headers_clear | 1 | 0.67 | **0.83** |
| headers_pass | 12 | 8 | **10** |
| headers_shot | 1.33 | 1.67 | **1.50** |
| jumps_gk | 2 | 1.67 | **1.83** |
| jumps_outfield | 33 | 33.33 | **33.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.55 | 36.86 | 31-46 |
| width_m | 45.52 | 38.11 | 35-48 |
| stretch_m | 19.47 (outside) | 16.55 (outside) | 7-16 |
| nearest_mate_mean_m | 11.81 | 10.09 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.33 | 4.91 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 legendary vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `42a81c629506a932` | |
| 2 | `87814ec7f7980389` | |
| 3 | `ea5623391c1d537f` | |

Match meta (mean over seeds): goals_total = 0.67, open_play_minutes = 10, open_play_pct_of_ticks = 97.68, shots_total = 12.33, ticks_simulated = 36858

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 0 | **0.17** |
| goals | 0.33 | 0.33 | **0.33** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 82.24 | 78.32 | **80.28** |
| possession_pct | 45.96 | 54.04 | **50** |
| shots | 6.33 | 6 | **6.17** |
| shots_on_target | 3 | 3.33 | **3.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 6.33 | 6 | **6.17** |
| goals_per_shot | 0.03 | 0.06 | **0.04** |
| mean_distance_m | 11.63 | 11.01 | **11.32** |
| outside_box_pct | 0 | 0 | **0** |
| penalties | 0 | 0 | **0** |
| per_10min | 6.33 | 6 | **6.17** |
| sot_pct | 51.67 | 53.49 | **52.58** |
| xg | 1.03 | 1.12 | **1.08** |
| xg_per_10min | 1.03 | 1.12 | **1.08** |
| xg_per_shot | 0.16 | 0.18 | **0.17** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 163.7 | 158.3 | **161** |
| clearances_per_10min | 2.67 | 1.67 | **2.17** |
| completion.ground_pct | 89.65 | 84.73 | **87.19** |
| completion.lofted_pct | 35.63 | 42.99 | **39.31** |
| completion.switch_pct | 22.22 | 27.78 | **25.00** |
| completion.through_pct | 93.41 | 91.39 | **92.40** |
| completion_pct | 77.18 | 77.35 | **77.26** |
| forward_share_pct | 62.11 | 59.06 | **60.58** |
| ground_share_pct | 42.30 | 39.99 | **41.15** |
| intercepted_pct | 18.76 | 16.34 | **17.55** |
| lofted_share_pct | 25.32 | 23.23 | **24.28** |
| mean_length_m | 16.67 | 16.63 | **16.65** |
| restart_passes_per_10min | 8.67 | 7.67 | **8.17** |
| switch_share_pct | 0.99 | 2.11 | **1.55** |
| through_share_pct | 32.38 | 36.78 | **34.58** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 21 | 21 | **21** |
| interceptions_per_10min | 25.67 | 30.33 | **28** |
| tackle_attempts_per_10min | 19 | 16 | **17.50** |
| tackle_success_pct | 72.73 | 58.86 | **65.79** |
| tackles_won_per_10min | 14 | 9.33 | **11.67** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.42 | 0.27 | **0.34** |
| closing_down_median_s | 0.02 | 0.02 | **0.02** |
| closing_down_unpressed_pct | 61.03 | 67.93 | **64.48** |
| pressure_share_pct | 16.52 | 18.59 | **17.56** |
| receptions_per_10min | 170.3 | 174.3 | **172.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 3.33 | 0 | **1.67** |
| goals_within_10s_per_10min | 0.33 | 0 | **0.17** |
| high_turnovers_won_per_10min | 8.67 | 9.67 | **9.17** |
| shot_pct_of_high_turnovers | 25.13 | 10.44 | **17.78** |
| shots_within_10s_per_10min | 2.33 | 1 | **1.67** |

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
| carrier_episodes_per_10min | 9.67 | 13.33 | **11.50** |
| controlled_player_episodes_per_10min | 58 | 60.67 | **59.33** |
| episodes_per_10min | 125 | 125 | **125** |
| initiated_per_10min | 63.33 | 61.67 | **62.50** |
| off_ball_episodes_per_10min | 102 | 102 | **102** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 42.22 | 55.56 | **48.89** |
| catches | 1.67 | 2.33 | **2** |
| claims_non_save | 0.67 | 0.33 | **0.50** |
| dive.count | 4.33 | 3.33 | **3.83** |
| dive.down_max_ticks | 45.33 | 58.67 | **52** |
| dive.down_mean_ticks | 24.03 | 35.75 | **29.89** |
| dive.duration_max_ticks | 67.33 | 93.67 | **80.50** |
| dive.duration_mean_ticks | 36.75 | 61 | **48.88** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 1.33 | **0.67** |
| dive.in_goal_scored_pct | 0 | 0 | **0** |
| dive.live_ball_down.airborne_ticks_per_10min | 62 | 58.67 | **60.33** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 67.33 | 64 | **65.67** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 10 | 4.67 | **7.33** |
| dive.live_ball_down_ticks | 77.33 | 68.67 | **73** |
| dive.live_ball_down_ticks_per_10min | 77.33 | 68.67 | **73** |
| dive.per_10min | 4.33 | 3.33 | **3.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 70.98 | 115.6 | **93.28** |
| excursion_mean_s | 0.80 | 1.11 | **0.96** |
| excursions_gt1s_per_10min | 1.67 | 2.33 | **2** |
| gathers | 2.33 | 2.67 | **2.50** |
| goals_conceded | 0.33 | 0.33 | **0.33** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 0 | **0.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.70 | 2.37 | **2.04** |
| hands.hold_mean_s | 1.12 | 1.70 | **1.41** |
| hands.holds | 2 | 2.67 | **2.33** |
| line_dist_at_conceded_shot_mean_m | 1.90 | 0.50 | **1.20** |
| line_dist_max_m | 8.27 | 7.94 | **8.11** |
| line_dist_mean_m | 4.42 | 4.57 | **4.49** |
| parries | 2.67 | 1.67 | **2.17** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.60 | 0.75 | **0.68** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 4.67 | 3.33 | **4** |
| rush_per_10min | 4.67 | 3.33 | **4** |
| saves | 4.33 | 4 | **4.17** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.99 | 24.13 | **22.06** |
| attacking.anchor_dist_m.forward | 28.23 | 24.41 | **26.32** |
| attacking.anchor_dist_m.goalkeeper | 2.25 | 2.27 | **2.26** |
| attacking.anchor_dist_m.midfielder | 18.99 | 20.14 | **19.56** |
| attacking.anchor_dist_shape_m.defender | 16.87 | 18.83 | **17.85** |
| attacking.anchor_dist_shape_m.forward | 21.82 | 19.59 | **20.71** |
| attacking.anchor_dist_shape_m.midfielder | 12.48 | 14.25 | **13.37** |
| attacking.bbox_area_m2 | 1843.7 | 1902.8 | **1873.3** |
| attacking.bbox_depth_m | 40.78 | 40.88 | **40.83** |
| attacking.bbox_width_m | 44.23 | 45.35 | **44.79** |
| attacking.length_m | 40.78 | 40.88 | **40.83** |
| attacking.nearest_mate_mean_m | 11.63 | 11.78 | **11.71** |
| attacking.nearest_mate_p10_m | 5.22 | 5.37 | **5.30** |
| attacking.pct_of_open_play | 50.60 | 49.40 | **50** |
| attacking.stretch_m | 18.94 | 19.26 | **19.10** |
| attacking.width_m | 44.23 | 45.35 | **44.79** |
| defending.anchor_dist_m.defender | 19.27 | 23.34 | **21.30** |
| defending.anchor_dist_m.forward | 30.53 | 26.62 | **28.58** |
| defending.anchor_dist_m.goalkeeper | 2.54 | 2.54 | **2.54** |
| defending.anchor_dist_m.midfielder | 19.40 | 20.13 | **19.77** |
| defending.anchor_dist_shape_m.defender | 18.02 | 19.94 | **18.98** |
| defending.anchor_dist_shape_m.forward | 22.61 | 20.61 | **21.61** |
| defending.anchor_dist_shape_m.midfielder | 12.28 | 13.98 | **13.13** |
| defending.bbox_area_m2 | 1508.5 | 1494.1 | **1501.3** |
| defending.bbox_depth_m | 38.05 | 37.25 | **37.65** |
| defending.bbox_width_m | 38.18 | 38.27 | **38.23** |
| defending.length_m | 38.05 | 37.25 | **37.65** |
| defending.line_x_std_m | 5.82 | 6.32 | **6.07** |
| defending.line_x_variance_m2 | 57.66 | 69.19 | **63.42** |
| defending.nearest_mate_mean_m | 10.37 | 10.16 | **10.26** |
| defending.nearest_mate_p10_m | 4.86 | 4.87 | **4.86** |
| defending.pct_of_open_play | 49.40 | 50.60 | **50** |
| defending.pct_outfield_behind_ball | 66.19 | 72.16 | **69.18** |
| defending.stretch_m | 16.77 | 16.79 | **16.78** |
| defending.swarm2_pct | 0.04 | 0.23 | **0.14** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 38.18 | 38.27 | **38.23** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 20.67 | 26 | **23.33** |
| counterpress_pct | 50.93 | 55.56 | **53.24** |
| forward_recovery_speed_mps_0_5s | 7.07 | 6.88 | **6.97** |
| forward_sprint_share_0_5s | 69.09 | 65.80 | **67.45** |
| forward_sprint_share_0_5s_7mps | 57.34 | 54.53 | **55.94** |
| forwards_staying_high_mean | 2.14 | 1.60 | **1.87** |
| in_shape_at_turnover_pct | 59.49 | 63.04 | **61.27** |
| mid_recovery_speed_mps_0_5s | 6.73 | 6.49 | **6.61** |
| mid_sprint_share_0_5s | 65.51 | 60.80 | **63.15** |
| mid_sprint_share_0_5s_7mps | 53.12 | 47.84 | **50.48** |
| outfield_stamina_end_permille | 880.6 | 889.9 | **885.3** |
| pct_outfield_behind_ball_at_3s | 67.64 | 72.15 | **69.90** |
| pct_outfield_behind_ball_at_6s | 63.60 | 71.30 | **67.45** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 19.26 | 10.63 | **14.95** |
| time_to_shape_s | 1.07 | 0.90 | **0.99** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 26.91 | 20.32 | **23.61** |
| time_to_shape_static_s | 1.17 | 0.56 | **0.87** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 13.24 | 15.58 | **14.41** |
| cluster_pct | 9.57 | 5.90 | **7.74** |
| depth_m | 40.36 | 39.55 | **39.96** |
| forward_options_mean | 0.68 | 0.44 | **0.56** |
| nearest_option_dist_m | 12.68 | 14.09 | **13.38** |
| open_options_mean | 3.53 | 3.31 | **3.42** |
| open_options_p10 | 0 | 0.33 | **0.17** |
| pass_target_open_pct | 79.00 | 73.72 | **76.36** |
| passes_completed_tracked | 124 | 119.3 | **121.7** |
| release_pass_completed_pct | 70.83 | 32.74 | **51.79** |
| releases_per_10min | 6 | 6.33 | **6.17** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.67 | 2.67 | **1.67** |
| ticks_with_le1_option_pct | 20.51 | 19.31 | **19.91** |
| width_m | 43.84 | 44.95 | **44.40** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.96 | 9.79 | **9.87** |
| accel_gt10_pct | 48.43 | 47.28 | **47.86** |
| accel_mean_mps2 | 9.93 | 9.75 | **9.84** |
| class_time_pct.0 | 6.26 | 6.44 | **6.35** |
| class_time_pct.1 | 2.76 | 2.66 | **2.71** |
| class_time_pct.2 | 72.59 | 72.23 | **72.41** |
| class_time_pct.3 | 18.39 | 18.66 | **18.53** |
| dspeed_max_mps_per_tick | 4.68 | 4.65 | **4.67** |
| heading_change_p95_deg_per_tick_gt3mps | 3.10 | 3.10 | **3.10** |
| heading_change_pct.0_10 | 99.72 | 99.72 | **99.72** |
| heading_change_pct.10_45 | 0.27 | 0.27 | **0.27** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 10.72 | 10.28 | **10.50** |
| lateral_accel_mean_mps2 | 7.29 | 7.27 | **7.28** |
| reversals_per_player_min | 0 | 0.01 | **0.00** |
| side_flips_by_class.0_per_player_min | 101.9 | 99.95 | **100.9** |
| side_flips_by_class.0_share_pct | 26.23 | 26.49 | **26.36** |
| side_flips_by_class.1_per_player_min | 57.16 | 59.97 | **58.57** |
| side_flips_by_class.1_share_pct | 6.47 | 6.57 | **6.52** |
| side_flips_by_class.2_per_player_min | 17.51 | 17.31 | **17.41** |
| side_flips_by_class.2_share_pct | 52.35 | 51.41 | **51.88** |
| side_flips_by_class.3_per_player_min | 19.78 | 20.25 | **20.01** |
| side_flips_by_class.3_share_pct | 14.94 | 15.53 | **15.24** |
| side_flips_cause.desired_per_player_min | 7.11 | 7.25 | **7.18** |
| side_flips_cause.filter_per_player_min | 14.85 | 14.77 | **14.81** |
| side_flips_cause.limiter_per_player_min | 1.28 | 1.19 | **1.23** |
| side_flips_cause.sampler_per_player_min | 1.06 | 1.12 | **1.09** |
| side_flips_per_player_min | 24.30 | 24.32 | **24.31** |
| side_flips_schmitt_per_player_min | 36.39 | 36.15 | **36.27** |
| side_flips_speed_ge3_per_player_min | 27.16 | 27.28 | **27.22** |
| side_flips_speed_lt3_per_player_min | 12.49 | 12.57 | **12.53** |
| speed_oscillation_pct | 3.34 | 3.33 | **3.33** |
| turn_rate_mean_deg_per_s | 83.38 | 82.57 | **82.97** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 2.07 | 2.07 | **2.07** |
| any.stuck_mean_ticks | 27.89 | 27.89 | **27.89** |
| any.stuck_pairs | 9 | 9 | **9** |
| any.ticks_gt1cm_per_min | 6.97 | 6.97 | **6.97** |
| any.ticks_per_min | 29.20 | 29.20 | **29.20** |
| correction_vel_corrected_p50_mps | 0.63 | 0.57 | **0.60** |
| correction_vel_corrected_p99_mps | 12.70 | 13.23 | **12.97** |
| correction_vel_corrected_pct | 0.05 | 0.04 | **0.05** |
| correction_vel_max_mps | 13.83 | 13.57 | **13.70** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.04 | 0.03 | **0.04** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 2.07 | 2.07 | **2.07** |
| opponent.stuck_mean_ticks | 27.89 | 27.89 | **27.89** |
| opponent.stuck_pairs | 9 | 9 | **9** |
| opponent.ticks_gt1cm_per_min | 6.97 | 6.97 | **6.97** |
| opponent.ticks_per_min | 29.20 | 29.20 | **29.20** |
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
| depth.carrier_episode_mean_ticks | 13.03 | 13.03 | **13.03** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 884.7 | 884.7 | **884.7** |
| depth.max_cm | 1.76 | 1.76 | **1.76** |
| depth.mean_cm | 0.68 | 0.68 | **0.68** |
| depth.onset_closing_speed_mean_mps | 2.84 | 2.84 | **2.84** |
| depth.onset_closing_speed_shallow_mean_mps | 2.84 | 2.84 | **2.84** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 45.45 | 45.00 | **45.22** |
| dual_chaser_pct_of_loose | 14.85 | 14.23 | **14.54** |
| dual_chaser_ticks_per_min | 375.4 | 359.8 | **367.6** |
| engagers3_pct_of_carrier_ticks | 0.04 | 0 | **0.02** |
| engagers3_ticks_per_min | 0.27 | 0 | **0.13** |
| mark_steal_per_defender_min | 0.31 | 0.12 | **0.22** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 18 | 13.67 | **15.83** |
| headers_clear | 1 | 0.67 | **0.83** |
| headers_pass | 14 | 10.67 | **12.33** |
| headers_shot | 3 | 2.33 | **2.67** |
| jumps_gk | 4 | 3.67 | **3.83** |
| jumps_outfield | 35.67 | 30.67 | **33.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.83 | 37.65 | 31-46 |
| width_m | 44.79 | 38.23 | 35-48 |
| stretch_m | 19.10 (outside) | 16.78 (outside) | 7-16 |
| nearest_mate_mean_m | 11.71 | 10.26 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.30 | 4.86 | none published (in-possession mean near 9-10 m, estimate) |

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



## Compare against docs/match-analytics-r6-baseline-levels.json

Preset: `levels`

## Level distinctness: 11v11 CPU vs CPU, same level both sides (10 min x 3 seeds from 1)

No two levels play an identical match.

Distinguishable signature metrics (|legendary - amateur| >= 2 standard errors of the seed-to-seed noise): **19 of 24**.

Adjacent levels, signature metrics that differ by >= 2 standard errors of the two levels' seed noise: amateur -> semi_pro: **9**, semi_pro -> professional: **5**, professional -> world_class: **4**, world_class -> legendary: **1**.

| metric | amateur | semi_pro | professional | world_class | legendary | trend | top - bottom | seed SD | z | distinct | adjacent-step z |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|---|
| def.tackle_attempts_per_10min | 2.67 | 9.33 | 14.33 | 14.50 | 17.50 | increasing | +14.83 | 2.85 | +6.4 | **yes** | **+3.6** / **+2.5** / +0.1 / +1.0 |
| def.tackles_won_per_10min | 1.83 | 4.17 | 9.17 | 11.33 | 11.67 | increasing | +9.83 | 2.54 | +4.7 | **yes** | **+2.5** / **+3.8** / +0.9 / +0.1 |
| def.interceptions_per_10min | 13.83 | 22.83 | 26 | 25.83 | 28 | non-monotone | +14.17 | 3.31 | +5.2 | **yes** | **+3.0** / +1.0 / -0.1 / +0.8 |
| press.closing_down_mean_s | 0.45 | 0.44 | 0.33 | 0.34 | 0.34 | non-monotone | -0.11 | 0.08 | -1.7 | no | -0.2 / -1.5 / +0.2 / +0.1 |
| press.closing_down_median_s | 0.15 | 0.07 | 0.02 | 0.04 | 0.02 | non-monotone | -0.13 | 0.03 | -5.2 | **yes** | **-2.8** / -1.8 / +0.6 / -0.6 |
| press.closing_down_unpressed_pct | 62.69 | 61.49 | 61.42 | 62.45 | 64.48 | non-monotone | +1.80 | 2.76 | +0.8 | no | -0.5 / -0.1 / +0.6 / +0.8 |
| press.pressure_share_pct | 23.99 | 24.04 | 21.79 | 20.12 | 17.56 | non-monotone | -6.43 | 3.19 | -2.5 | **yes** | +0.0 / -0.7 / -0.5 / -1.0 |
| pass.attempts_per_10min | 116.3 | 123.3 | 146.8 | 154.7 | 161 | increasing | +44.67 | 6.75 | +8.1 | **yes** | +0.9 / **+3.3** / **+2.7** / +1.6 |
| pass.through_share_pct | 23.46 | 35.94 | 36.40 | 31.46 | 34.58 | non-monotone | +11.12 | 2.19 | +6.2 | **yes** | **+6.6** / +0.2 / **-2.5** / **+2.2** |
| pass.lofted_share_pct | 15.13 | 25.50 | 24.07 | 25.01 | 24.28 | non-monotone | +9.15 | 1.93 | +5.8 | **yes** | **+7.6** / -1.3 / +0.5 / -0.4 |
| pass.switch_share_pct | 0.17 | 1.07 | 1.14 | 0.84 | 1.55 | non-monotone | +1.38 | 0.62 | +2.7 | **yes** | **+4.3** / +0.1 / -0.4 / +1.6 |
| pass.forward_share_pct | 71.34 | 66.65 | 61.04 | 61.98 | 60.58 | non-monotone | -10.75 | 2.65 | -5.0 | **yes** | -1.9 / **-2.9** / +0.5 / -0.6 |
| pass.mean_length_m | 15.47 | 16.79 | 16.25 | 16.46 | 16.65 | non-monotone | +1.18 | 0.48 | +3.0 | **yes** | **+2.9** / -1.1 / +0.5 / +0.9 |
| pass.completion_pct | 81.94 | 77.49 | 78.49 | 76.53 | 77.26 | non-monotone | -4.68 | 2.20 | -2.6 | **yes** | **-3.7** / +0.8 / -0.9 / +0.3 |
| shot.per_10min | 11 | 9.67 | 5.50 | 4.83 | 6.17 | non-monotone | -4.83 | 2.33 | -2.5 | **yes** | -0.6 / **-3.3** / -0.4 / +0.7 |
| shot.sot_pct | 48.51 | 42.89 | 46.25 | 46.81 | 52.58 | non-monotone | +4.07 | 19.15 | +0.3 | no | -0.4 / +0.3 / +0.0 / +0.3 |
| shot.xg_per_shot | 0.15 | 0.17 | 0.16 | 0.17 | 0.17 | non-monotone | +0.03 | 0.03 | +1.2 | no | +1.4 / -0.3 / +0.4 / -0.0 |
| shot.goals_per_shot | 0.17 | 0.13 | 0.11 | 0.07 | 0.04 | decreasing | -0.12 | 0.07 | -2.1 | **yes** | -0.6 / -0.3 / -1.0 / -0.3 |
| punish.high_turnovers_won_per_10min | 3.67 | 7.17 | 7.33 | 9.17 | 9.17 | increasing (with ties) | +5.50 | 2.23 | +3.0 | **yes** | +1.3 / +0.1 / **+3.3** / +0.0 |
| punish.shot_pct_of_high_turnovers | 54.44 | 27.82 | 34.15 | 16.43 | 17.78 | non-monotone | -36.66 | 15.13 | -3.0 | **yes** | -1.6 / +0.8 / **-2.0** / +0.2 |
| trans.counterpress_pct | 21.29 | 39.41 | 47.70 | 58.07 | 53.24 | non-monotone | +31.96 | 10.08 | +3.9 | **yes** | +1.6 / +0.8 / +1.6 / -1.1 |
| ref.fouls_per_10min | 0 | 0.17 | 0 | 0.17 | 0.17 | non-monotone | +0.17 | 0.22 | +0.9 | no | +1.0 / -1.0 / +1.0 / +0.0 |
| contact.episodes_per_10min | 103.3 | 120 | 115.7 | 116.3 | 125 | non-monotone | +21.67 | 11.92 | +2.2 | **yes** | +1.6 / -0.3 / +0.1 / +1.1 |
| match.goals | 1.83 | 1.17 | 0.67 | 0.50 | 0.33 | decreasing | -1.50 | 0.75 | -2.4 | **yes** | -0.8 / -0.8 / -0.5 / -0.4 |

## Level distinctness: 5v5 CPU vs CPU, same level both sides (10 min x 3 seeds from 1)

No two levels play an identical match.

Distinguishable signature metrics (|legendary - amateur| >= 2 standard errors of the seed-to-seed noise): **17 of 24**.

Adjacent levels, signature metrics that differ by >= 2 standard errors of the two levels' seed noise: amateur -> semi_pro: **14**, semi_pro -> professional: **8**, professional -> world_class: **9**, world_class -> legendary: **2**.

| metric | amateur | semi_pro | professional | world_class | legendary | trend | top - bottom | seed SD | z | distinct | adjacent-step z |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|---|
| def.tackle_attempts_per_10min | 4.33 | 18.15 | 15.17 | 17.97 | 21.83 | non-monotone | +17.51 | 3.12 | +6.9 | **yes** | **+9.5** / -0.9 / +0.8 / +2.0 |
| def.tackles_won_per_10min | 2.33 | 10.99 | 8.67 | 12.31 | 14.50 | non-monotone | +12.17 | 1.84 | +8.1 | **yes** | **+6.8** / -1.1 / **+2.2** / +1.8 |
| def.interceptions_per_10min | 15.81 | 16.82 | 21.33 | 13.31 | 16.83 | non-monotone | +1.02 | 1.80 | +0.7 | no | +0.6 / **+2.8** / **-5.3** / **+3.8** |
| press.closing_down_mean_s | 0.51 | 0.37 | 0.34 | 0.35 | 0.38 | non-monotone | -0.13 | 0.06 | -2.4 | **yes** | **-2.1** / -0.4 / +0.0 / +0.9 |
| press.closing_down_median_s | 0.24 | 0.14 | 0.13 | 0.09 | 0.06 | decreasing | -0.18 | 0.05 | -4.4 | **yes** | **-2.9** / -0.2 / -0.9 / -0.8 |
| press.closing_down_unpressed_pct | 50.71 | 50.24 | 54.74 | 60.19 | 59.94 | non-monotone | +9.24 | 2.18 | +5.2 | **yes** | -0.4 / **+3.1** / **+4.1** / -0.1 |
| press.pressure_share_pct | 25.87 | 29.42 | 23.02 | 20.79 | 19.86 | non-monotone | -6.01 | 1.76 | -4.2 | **yes** | **+4.9** / **-3.7** / -1.1 / -0.6 |
| pass.attempts_per_10min | 111.6 | 146.4 | 167.3 | 183.9 | 182.8 | non-monotone | +71.19 | 8.16 | +10.7 | **yes** | **+9.5** / **+2.6** / **+2.1** / -0.2 |
| pass.through_share_pct | 18.08 | 37.95 | 39.25 | 41.40 | 39.12 | non-monotone | +21.04 | 3.55 | +7.3 | **yes** | **+6.3** / +0.5 / +1.3 / -0.7 |
| pass.lofted_share_pct | 9.32 | 8.72 | 11.97 | 8.87 | 11.35 | non-monotone | +2.03 | 1.48 | +1.7 | no | -0.5 / **+3.5** / **-3.4** / **+2.1** |
| pass.switch_share_pct | 3.18 | 2.83 | 3.96 | 2.34 | 3.56 | non-monotone | +0.37 | 0.87 | +0.5 | no | -0.6 / +1.3 / -1.7 / +1.8 |
| pass.forward_share_pct | 60.32 | 58.07 | 57.52 | 57.20 | 56.89 | decreasing | -3.43 | 3.25 | -1.3 | no | -0.6 / -0.4 / -0.2 / -0.1 |
| pass.mean_length_m | 13.53 | 12.74 | 12.37 | 12.40 | 12.26 | non-monotone | -1.27 | 0.23 | -6.9 | **yes** | **-5.5** / -1.9 / +0.1 / -0.8 |
| pass.completion_pct | 80.43 | 85.37 | 84.40 | 88.68 | 86.88 | non-monotone | +6.45 | 1.66 | +4.7 | **yes** | **+3.2** / -0.5 / **+3.4** / -1.8 |
| shot.per_10min | 18.47 | 15.99 | 16 | 16.80 | 15.50 | non-monotone | -2.97 | 2.01 | -1.8 | no | -1.7 / +0.0 / +0.4 / -0.7 |
| shot.sot_pct | 35.83 | 53.44 | 46.43 | 65.44 | 72.43 | non-monotone | +36.60 | 10.49 | +4.3 | **yes** | **+2.8** / -0.8 / **+2.2** / +0.7 |
| shot.xg_per_shot | 0.16 | 0.20 | 0.18 | 0.20 | 0.21 | non-monotone | +0.06 | 0.01 | +5.4 | **yes** | **+3.0** / -1.4 / +2.0 / +1.4 |
| shot.goals_per_shot | 0.10 | 0.17 | 0.06 | 0.17 | 0.21 | non-monotone | +0.11 | 0.05 | +2.8 | **yes** | **+2.3** / **-2.7** / **+2.3** / +0.9 |
| punish.high_turnovers_won_per_10min | 4.99 | 7.66 | 7.67 | 7.65 | 9.33 | non-monotone | +4.34 | 2.56 | +2.1 | **yes** | +1.3 / +0.0 / -0.0 / +0.8 |
| punish.shot_pct_of_high_turnovers | 74.71 | 47.51 | 42.14 | 47.70 | 40.10 | non-monotone | -34.61 | 14.80 | -2.9 | **yes** | -1.8 / -0.3 / +0.5 / -1.6 |
| trans.counterpress_pct | 22.90 | 40.10 | 45.12 | 41.73 | 44.00 | non-monotone | +21.10 | 5.25 | +4.9 | **yes** | **+3.2** / +1.3 / -1.0 / +0.6 |
| ref.fouls_per_10min | 0.17 | 0.17 | 0 | 0.50 | 0.17 | non-monotone | +0.00 | 0.32 | +0.0 | no | +0.0 / -1.0 / +1.7 / -1.0 |
| contact.episodes_per_10min | 96.83 | 121.9 | 106.3 | 113.5 | 108.3 | non-monotone | +11.50 | 12.60 | +1.1 | no | **+2.6** / **-2.0** / +0.8 / -0.4 |
| match.goals | 1.83 | 2.50 | 1 | 2.83 | 3.17 | non-monotone | +1.33 | 0.81 | +2.0 | **yes** | +1.3 / **-2.1** / **+2.1** / +0.4 |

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
| 5v5_amateur_vs_amateur_10min_3x1 | 17.67 **high** / 19.33 **high** | 39.07 **low** / 32.58 **low** | 0 **low** / 0.33 | 0 **low** / 0 **low** | 0 / 0 | 79.71 / 81.15 |
| 5v5_semi_pro_vs_semi_pro_10min_3x1 | 12.67 **high** / 19.33 **high** | 43.59 / 63.29 **high** | 0.33 / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 84.83 / 85.90 |
| 5v5_professional_vs_professional_10min_3x1 | 14.33 **high** / 17.67 **high** | 54.89 **high** / 37.98 **low** | 0 **low** / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 83.19 / 85.62 |
| 5v5_world_class_vs_world_class_10min_3x1 | 16 **high** / 17.67 **high** | 63.02 **high** / 67.86 **high** | 0.67 / 0.33 | 0 **low** / 0 **low** | 0 / 0 | 88.89 / 88.46 |
| 5v5_legendary_vs_legendary_10min_3x1 | 16.67 **high** / 14.33 **high** | 74.31 **high** / 70.56 **high** | 0.33 / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 87.36 / 86.41 |
| 11v11_amateur_vs_amateur_10min_3x1 | 10.33 **high** / 11.67 **high** | 43.12 **low** / 53.89 | 0 **low** / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 81.91 / 81.97 |
| 11v11_semi_pro_vs_semi_pro_10min_3x1 | 9 **high** / 10.33 **high** | 54.04 / 31.75 **low** | 0 **low** / 0.33 | 0 **low** / 0.33 | 0 / 0 | 76.56 **low** / 78.42 |
| 11v11_professional_vs_professional_10min_3x1 | 5 / 6 | 43.89 **low** / 48.61 | 0 **low** / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 78.28 / 78.70 |
| 11v11_world_class_vs_world_class_10min_3x1 | 3.33 **low** / 6.33 | 61.11 **high** / 32.50 **low** | 0 **low** / 0.33 | 0 **low** / 0 **low** | 0 / 0 | 77.01 **low** / 76.04 **low** |
| 11v11_legendary_vs_legendary_10min_3x1 | 6.33 / 6 | 51.67 / 53.49 | 0.33 / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 77.18 **low** / 77.35 **low** |

## 5v5 amateur vs amateur (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `f1a8a22e37b270c4` | |
| 2 | `c110dbd01ef84de8` | |
| 3 | `fa7778870ade8d30` | |

Match meta (mean over seeds): goals_total = 3.67, open_play_minutes = 10.02, open_play_pct_of_ticks = 92.60, shots_total = 37, ticks_simulated = 38950.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0.33 | **0.17** |
| goals | 1.67 | 2 | **1.83** |
| offsides | 1 | 1 | **1** |
| passes_completed_pct | 84.63 | 85.73 | **85.18** |
| possession_pct | 48.01 | 51.99 | **50** |
| shots | 17.67 | 19.33 | **18.50** |
| shots_on_target | 7 | 6.33 | **6.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 17.67 | 19.33 | **18.50** |
| goals_per_shot | 0.09 | 0.10 | **0.10** |
| mean_distance_m | 12.96 | 13.06 | **13.01** |
| outside_box_pct | 60.04 | 54.60 | **57.32** |
| penalties | 0 | 0 | **0** |
| per_10min | 17.63 | 19.30 | **18.47** |
| sot_pct | 39.07 | 32.58 | **35.83** |
| xg | 2.80 | 3.03 | **2.92** |
| xg_per_10min | 2.80 | 3.03 | **2.91** |
| xg_per_shot | 0.16 | 0.16 | **0.16** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 103.2 | 120.1 | **111.6** |
| clearances_per_10min | 3.33 | 2.66 | **2.99** |
| completion.ground_pct | 83.81 | 85.61 | **84.71** |
| completion.lofted_pct | 38.33 | 24.21 | **31.27** |
| completion.switch_pct | 33.33 | 42.86 | **38.10** |
| completion.through_pct | 85.12 | 88.99 | **87.05** |
| completion_pct | 79.71 | 81.15 | **80.43** |
| forward_share_pct | 60.07 | 60.57 | **60.32** |
| ground_share_pct | 73.54 | 71.67 | **72.60** |
| intercepted_pct | 15.46 | 12.98 | **14.22** |
| lofted_share_pct | 10.02 | 8.62 | **9.32** |
| mean_length_m | 13.51 | 13.55 | **13.53** |
| restart_passes_per_10min | 20.62 | 22.95 | **21.79** |
| switch_share_pct | 1.61 | 4.76 | **3.18** |
| through_share_pct | 16.45 | 19.71 | **18.08** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 11.64 | 14.98 | **13.31** |
| interceptions_per_10min | 15.64 | 15.98 | **15.81** |
| tackle_attempts_per_10min | 4.99 | 3.66 | **4.33** |
| tackle_success_pct | 69.05 | 44.44 | **56.75** |
| tackles_won_per_10min | 3.33 | 1.33 | **2.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.56 | 0.45 | **0.51** |
| closing_down_median_s | 0.29 | 0.19 | **0.24** |
| closing_down_unpressed_pct | 55.29 | 46.12 | **50.71** |
| pressure_share_pct | 24.85 | 26.89 | **25.87** |
| receptions_per_10min | 136.8 | 123.1 | **129.9** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 15.74 | 11.43 | **13.58** |
| goals_within_10s_per_10min | 1.00 | 0.67 | **0.83** |
| high_turnovers_won_per_10min | 5.32 | 4.66 | **4.99** |
| shot_pct_of_high_turnovers | 70.37 | 79.05 | **74.71** |
| shots_within_10s_per_10min | 3.99 | 4.00 | **3.99** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0 | **0.17** |
| fouls | 0 | 0.33 | **0.17** |
| fouls.challenge_per_10min | 0 | 0.33 | **0.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0 | 0.33 | **0.17** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 11.32 | 11.98 | **11.65** |
| controlled_player_episodes_per_10min | 55.24 | 55.57 | **55.40** |
| episodes_per_10min | 96.83 | 96.83 | **96.83** |
| initiated_per_10min | 45.92 | 50.91 | **48.41** |
| off_ball_episodes_per_10min | 73.53 | 73.53 | **73.53** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 19.21 | 36.38 | **27.79** |
| catches | 1.67 | 3 | **2.33** |
| claims_non_save | 0.67 | 1.67 | **1.17** |
| dive.count | 8 | 7.67 | **7.83** |
| dive.down_max_ticks | 40 | 37.67 | **38.83** |
| dive.down_mean_ticks | 18.76 | 16.19 | **17.47** |
| dive.duration_max_ticks | 62.33 | 55.67 | **59** |
| dive.duration_mean_ticks | 35.51 | 31.19 | **33.35** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 7.87 | 0 | **3.94** |
| dive.live_ball_down.airborne_ticks_per_10min | 120.5 | 104.4 | **112.4** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 141.5 | 120.1 | **130.8** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 29.63 | 13.96 | **21.80** |
| dive.live_ball_down_ticks | 171.3 | 134.3 | **152.8** |
| dive.live_ball_down_ticks_per_10min | 171.1 | 134.0 | **152.6** |
| dive.per_10min | 7.99 | 7.65 | **7.82** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 66.28 | 56.56 | **61.42** |
| excursion_mean_s | 0.20 | 0.39 | **0.30** |
| excursions_gt1s_per_10min | 0.33 | 0 | **0.17** |
| gathers | 2.33 | 4.67 | **3.50** |
| goals_conceded | 2 | 1.67 | **1.83** |
| goals_conceded_gk_gt3m_off_line | 2 | 0.33 | **1.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.20 | 1.83 | **2.02** |
| hands.hold_mean_s | 1.71 | 1.04 | **1.38** |
| hands.holds | 2 | 3.33 | **2.67** |
| line_dist_at_conceded_shot_mean_m | 3.90 | 2.30 | **3.10** |
| line_dist_max_m | 5.68 | 5.75 | **5.72** |
| line_dist_mean_m | 2.98 | 3.03 | **3.00** |
| parries | 5.67 | 4.33 | **5** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.07 | 0.06 | **0.07** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 0.67 | 0.67 | **0.67** |
| rush_per_10min | 0.66 | 0.66 | **0.66** |
| saves | 8.67 | 8 | **8.33** |
| tips_over | 1.33 | 0.67 | **1** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 7.53 | 8.42 | **7.98** |
| attacking.anchor_dist_m.forward | 12.67 | 12.45 | **12.56** |
| attacking.anchor_dist_m.goalkeeper | 1.18 | 1.19 | **1.19** |
| attacking.anchor_dist_m.midfielder | 13.83 | 15.09 | **14.46** |
| attacking.anchor_dist_shape_m.defender | 6.48 | 7.01 | **6.74** |
| attacking.anchor_dist_shape_m.forward | 8.75 | 9.02 | **8.88** |
| attacking.anchor_dist_shape_m.midfielder | 8.50 | 9.73 | **9.12** |
| attacking.bbox_area_m2 | 410.1 | 412.9 | **411.5** |
| attacking.bbox_depth_m | 22.46 | 22.67 | **22.56** |
| attacking.bbox_width_m | 18.07 | 17.97 | **18.02** |
| attacking.length_m | 22.46 | 22.67 | **22.56** |
| attacking.nearest_mate_mean_m | 11.80 | 11.79 | **11.80** |
| attacking.nearest_mate_p10_m | 4.66 | 4.49 | **4.57** |
| attacking.pct_of_open_play | 48.74 | 51.26 | **50** |
| attacking.stretch_m | 10.77 | 10.79 | **10.78** |
| attacking.width_m | 18.07 | 17.97 | **18.02** |
| defending.anchor_dist_m.defender | 7.38 | 7.66 | **7.52** |
| defending.anchor_dist_m.forward | 15.59 | 14.57 | **15.08** |
| defending.anchor_dist_m.goalkeeper | 1.43 | 1.38 | **1.40** |
| defending.anchor_dist_m.midfielder | 12.55 | 12.78 | **12.67** |
| defending.anchor_dist_shape_m.defender | 8.28 | 8.26 | **8.27** |
| defending.anchor_dist_shape_m.forward | 9.12 | 8.83 | **8.98** |
| defending.anchor_dist_shape_m.midfielder | 7.30 | 7.72 | **7.51** |
| defending.bbox_area_m2 | 339.4 | 351.0 | **345.2** |
| defending.bbox_depth_m | 18.40 | 18.73 | **18.56** |
| defending.bbox_width_m | 17.64 | 17.85 | **17.74** |
| defending.length_m | 18.40 | 18.73 | **18.56** |
| defending.line_x_std_m | 5.15 | 5.45 | **5.30** |
| defending.line_x_variance_m2 | 42.23 | 46.17 | **44.20** |
| defending.nearest_mate_mean_m | 10.81 | 11.00 | **10.90** |
| defending.nearest_mate_p10_m | 4.37 | 4.51 | **4.44** |
| defending.pct_of_open_play | 51.26 | 48.74 | **50** |
| defending.pct_outfield_behind_ball | 65.76 | 66.91 | **66.33** |
| defending.stretch_m | 9.41 | 9.52 | **9.47** |
| defending.swarm2_pct | 0.43 | 0.42 | **0.43** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 17.64 | 17.85 | **17.74** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 13.65 | 12.98 | **13.31** |
| counterpress_pct | 25.01 | 20.79 | **22.90** |
| forward_recovery_speed_mps_0_5s | 6.61 | 6.60 | **6.60** |
| forward_sprint_share_0_5s | 64.01 | 63.24 | **63.62** |
| forward_sprint_share_0_5s_7mps | 51.58 | 50.21 | **50.89** |
| forwards_staying_high_mean | 0.75 | 0.80 | **0.78** |
| in_shape_at_turnover_pct | 50.83 | 49.49 | **50.16** |
| mid_recovery_speed_mps_0_5s | 6.52 | 6.62 | **6.57** |
| mid_sprint_share_0_5s | 63.06 | 65.06 | **64.06** |
| mid_sprint_share_0_5s_7mps | 51.73 | 52.72 | **52.22** |
| outfield_stamina_end_permille | 970.3 | 937.1 | **953.7** |
| pct_outfield_behind_ball_at_3s | 60.67 | 52.84 | **56.76** |
| pct_outfield_behind_ball_at_6s | 64.60 | 52.71 | **58.65** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 16.66 | 19.37 | **18.01** |
| time_to_shape_s | 1.26 | 1.18 | **1.22** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 26.44 | 31.75 | **29.09** |
| time_to_shape_static_s | 1.32 | 0.70 | **1.01** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.10 | 20.09 | **19.60** |
| cluster_pct | 3.51 | 2.30 | **2.91** |
| depth_m | 22.63 | 23.40 | **23.02** |
| forward_options_mean | 0.31 | 0.29 | **0.30** |
| nearest_option_dist_m | 12.85 | 12.60 | **12.73** |
| open_options_mean | 1.43 | 1.41 | **1.42** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 64.05 | 67.87 | **65.96** |
| passes_completed_tracked | 80.67 | 95 | **87.83** |
| release_pass_completed_pct | 85 | 82.22 | **83.61** |
| releases_per_10min | 4.33 | 6.66 | **5.49** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 3.33 | 2.66 | **2.99** |
| ticks_with_le1_option_pct | 49.57 | 49.32 | **49.45** |
| width_m | 17.48 | 17.74 | **17.61** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.65 | 10.81 | **10.73** |
| accel_gt10_pct | 49.16 | 49.29 | **49.23** |
| accel_mean_mps2 | 10.64 | 10.79 | **10.72** |
| class_time_pct.0 | 11.49 | 12.12 | **11.80** |
| class_time_pct.1 | 7.62 | 6.91 | **7.27** |
| class_time_pct.2 | 64.95 | 65.46 | **65.20** |
| class_time_pct.3 | 15.94 | 15.51 | **15.73** |
| dspeed_max_mps_per_tick | 4.10 | 4.05 | **4.08** |
| heading_change_p95_deg_per_tick_gt3mps | 3.38 | 3.41 | **3.39** |
| heading_change_pct.0_10 | 99.46 | 99.46 | **99.46** |
| heading_change_pct.10_45 | 0.51 | 0.51 | **0.51** |
| heading_change_pct.45_90 | 0.03 | 0.03 | **0.03** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 13.71 | 14.17 | **13.94** |
| lateral_accel_mean_mps2 | 7.95 | 8.02 | **7.99** |
| reversals_per_player_min | 0.03 | 0.01 | **0.02** |
| side_flips_by_class.0_per_player_min | 94.97 | 96.25 | **95.61** |
| side_flips_by_class.0_share_pct | 34.51 | 37.48 | **36.00** |
| side_flips_by_class.1_per_player_min | 41.71 | 39.95 | **40.83** |
| side_flips_by_class.1_share_pct | 10.04 | 8.85 | **9.45** |
| side_flips_by_class.2_per_player_min | 21.34 | 20.71 | **21.02** |
| side_flips_by_class.2_share_pct | 43.77 | 43.55 | **43.66** |
| side_flips_by_class.3_per_player_min | 23.20 | 20.25 | **21.73** |
| side_flips_by_class.3_share_pct | 11.68 | 10.12 | **10.90** |
| side_flips_cause.desired_per_player_min | 11.67 | 12.25 | **11.96** |
| side_flips_cause.filter_per_player_min | 16.42 | 15.37 | **15.89** |
| side_flips_cause.limiter_per_player_min | 1.94 | 1.95 | **1.95** |
| side_flips_cause.sampler_per_player_min | 1.61 | 1.56 | **1.59** |
| side_flips_per_player_min | 31.65 | 31.13 | **31.39** |
| side_flips_schmitt_per_player_min | 35.51 | 34.77 | **35.14** |
| side_flips_speed_ge3_per_player_min | 41.99 | 40.91 | **41.45** |
| side_flips_speed_lt3_per_player_min | 10.24 | 10.12 | **10.18** |
| speed_oscillation_pct | 4.09 | 4.06 | **4.07** |
| turn_rate_mean_deg_per_s | 99.06 | 98.40 | **98.73** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.03 | 0.03 | **0.03** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 2.40 | 2.40 | **2.40** |
| any.stuck_mean_ticks | 26.95 | 26.95 | **26.95** |
| any.stuck_pairs | 9.33 | 9.33 | **9.33** |
| any.ticks_gt1cm_per_min | 7.55 | 7.55 | **7.55** |
| any.ticks_per_min | 29.77 | 29.77 | **29.77** |
| correction_vel_corrected_p50_mps | 0.65 | 0.80 | **0.72** |
| correction_vel_corrected_p99_mps | 9.25 | 11.14 | **10.19** |
| correction_vel_corrected_pct | 0.09 | 0.10 | **0.09** |
| correction_vel_max_mps | 10.30 | 12.75 | **11.53** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.07 | 0.08 | **0.07** |
| opponent.depth_max_m | 0.03 | 0.03 | **0.03** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 2.40 | 2.40 | **2.40** |
| opponent.stuck_mean_ticks | 26.95 | 26.95 | **26.95** |
| opponent.stuck_pairs | 9.33 | 9.33 | **9.33** |
| opponent.ticks_gt1cm_per_min | 7.55 | 7.55 | **7.55** |
| opponent.ticks_per_min | 29.77 | 29.77 | **29.77** |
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
| depth.carrier_episode_mean_ticks | 21.07 | 21.07 | **21.07** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 980.3 | 980.3 | **980.3** |
| depth.max_cm | 3.38 | 3.38 | **3.38** |
| depth.mean_cm | 0.66 | 0.66 | **0.66** |
| depth.onset_closing_speed_deep_mean_mps | 16.52 | 16.52 | **16.52** |
| depth.onset_closing_speed_mean_mps | 3.80 | 3.80 | **3.80** |
| depth.onset_closing_speed_shallow_mean_mps | 3.67 | 3.67 | **3.67** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 35.46 | 34.91 | **35.18** |
| dual_chaser_pct_of_loose | 14.25 | 14.61 | **14.43** |
| dual_chaser_ticks_per_min | 304.0 | 311.6 | **307.8** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.12 | 0.13 | **0.13** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 5.67 | 5.67 | **5.67** |
| headers_clear | 0.33 | 1.33 | **0.83** |
| headers_pass | 4.33 | 2.67 | **3.50** |
| headers_shot | 1 | 1.67 | **1.33** |
| jumps_gk | 10.33 | 9.67 | **10** |
| jumps_outfield | 15.33 | 15.33 | **15.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 22.56 | 18.56 | 31-46 |
| width_m | 18.02 | 17.74 | 35-48 |
| stretch_m | 10.78 | 9.47 | 7-16 |
| nearest_mate_mean_m | 11.80 | 10.90 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.57 | 4.44 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 semi_pro vs semi_pro (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty semi_pro --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `8d6903bffa1e730d` | |
| 2 | `e8944e66d47412ee` | |
| 3 | `3f4ae79ecfa4b781` | |

Match meta (mean over seeds): goals_total = 5, open_play_minutes = 10.01, open_play_pct_of_ticks = 93.09, shots_total = 32, ticks_simulated = 38700.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 0 | **0.17** |
| goals | 2 | 3 | **2.50** |
| offsides | 1 | 0.67 | **0.83** |
| passes_completed_pct | 86.07 | 86.39 | **86.23** |
| possession_pct | 49.64 | 50.36 | **50** |
| shots | 12.67 | 19.33 | **16** |
| shots_on_target | 5.33 | 12.33 | **8.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 12.67 | 19.33 | **16** |
| goals_per_shot | 0.16 | 0.17 | **0.17** |
| mean_distance_m | 11.65 | 10.18 | **10.91** |
| outside_box_pct | 41.28 | 25.09 | **33.18** |
| penalties | 0 | 0 | **0** |
| per_10min | 12.66 | 19.32 | **15.99** |
| sot_pct | 43.59 | 63.29 | **53.44** |
| xg | 2.21 | 4.15 | **3.18** |
| xg_per_10min | 2.21 | 4.15 | **3.18** |
| xg_per_shot | 0.18 | 0.21 | **0.20** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 140.9 | 151.9 | **146.4** |
| clearances_per_10min | 6.66 | 5.66 | **6.16** |
| completion.ground_pct | 92.52 | 91.77 | **92.15** |
| completion.lofted_pct | 35.40 | 36.17 | **35.78** |
| completion.switch_pct | 71.67 | 91.67 | **81.67** |
| completion.through_pct | 85.05 | 89.39 | **87.22** |
| completion_pct | 84.83 | 85.90 | **85.37** |
| forward_share_pct | 59.20 | 56.93 | **58.07** |
| ground_share_pct | 53.79 | 52.87 | **53.33** |
| intercepted_pct | 11.62 | 11.45 | **11.53** |
| lofted_share_pct | 8.53 | 8.92 | **8.72** |
| mean_length_m | 12.83 | 12.66 | **12.74** |
| restart_passes_per_10min | 13.99 | 15.99 | **14.99** |
| switch_share_pct | 3.08 | 2.59 | **2.83** |
| through_share_pct | 37.69 | 38.21 | **37.95** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 17.65 | 15.99 | **16.82** |
| interceptions_per_10min | 17.32 | 16.32 | **16.82** |
| tackle_attempts_per_10min | 16.99 | 19.32 | **18.15** |
| tackle_success_pct | 58.30 | 62.08 | **60.19** |
| tackles_won_per_10min | 9.99 | 11.99 | **10.99** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.37 | 0.37 | **0.37** |
| closing_down_median_s | 0.12 | 0.17 | **0.14** |
| closing_down_unpressed_pct | 53.57 | 46.90 | **50.24** |
| pressure_share_pct | 28.53 | 30.30 | **29.42** |
| receptions_per_10min | 174.9 | 161.9 | **168.4** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 3.70 | 9.52 | **6.61** |
| goals_within_10s_per_10min | 0.33 | 0.67 | **0.50** |
| high_turnovers_won_per_10min | 7.00 | 8.33 | **7.66** |
| shot_pct_of_high_turnovers | 33.12 | 61.90 | **47.51** |
| shots_within_10s_per_10min | 2.33 | 5.00 | **3.66** |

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
| carrier_episodes_per_10min | 14.66 | 14.32 | **14.49** |
| controlled_player_episodes_per_10min | 64.30 | 63.63 | **63.96** |
| episodes_per_10min | 121.9 | 121.9 | **121.9** |
| initiated_per_10min | 63.30 | 58.63 | **60.96** |
| off_ball_episodes_per_10min | 92.94 | 92.94 | **92.94** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 42.69 | 56.55 | **49.62** |
| catches | 5.33 | 4 | **4.67** |
| claims_non_save | 2 | 2 | **2** |
| dive.count | 12.33 | 6 | **9.17** |
| dive.down_max_ticks | 38 | 31 | **34.50** |
| dive.down_mean_ticks | 18.73 | 17.34 | **18.03** |
| dive.duration_max_ticks | 51.67 | 39 | **45.33** |
| dive.duration_mean_ticks | 27.57 | 28.75 | **28.16** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 11.11 | 15 | **13.06** |
| dive.live_ball_down.airborne_ticks_per_10min | 142.6 | 65.63 | **104.1** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 160.9 | 82.62 | **121.8** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0.33 | 0 | **0.17** |
| dive.live_ball_down.scramble_ticks_per_10min | 25.65 | 9.66 | **17.65** |
| dive.live_ball_down_ticks | 187 | 92.33 | **139.7** |
| dive.live_ball_down_ticks_per_10min | 186.9 | 92.28 | **139.6** |
| dive.per_10min | 12.33 | 6.00 | **9.16** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 53.44 | 54.73 | **54.09** |
| excursion_mean_s | 0.20 | 0.19 | **0.19** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 7.33 | 6 | **6.67** |
| goals_conceded | 3 | 2 | **2.50** |
| goals_conceded_gk_gt3m_off_line | 1.67 | 1.67 | **1.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.98 | 1.59 | **1.79** |
| hands.hold_mean_s | 1.40 | 1.04 | **1.22** |
| hands.holds | 6 | 4.33 | **5.17** |
| line_dist_at_conceded_shot_mean_m | 2.45 | 3.51 | **2.98** |
| line_dist_max_m | 5.56 | 5.72 | **5.64** |
| line_dist_mean_m | 3.00 | 3.06 | **3.03** |
| parries | 5.33 | 2 | **3.67** |
| parry_central_rest_pct | 4.76 | 0 | **2.38** |
| pct_outside_6yd | 0.03 | 0.03 | **0.03** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.33 | 0.33 | **0.33** |
| rush_per_10min | 0.33 | 0.33 | **0.33** |
| saves | 12 | 7 | **9.50** |
| tips_over | 1.33 | 1 | **1.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 7.01 | 7.87 | **7.44** |
| attacking.anchor_dist_m.forward | 13.93 | 13.41 | **13.67** |
| attacking.anchor_dist_m.goalkeeper | 1.21 | 1.16 | **1.19** |
| attacking.anchor_dist_m.midfielder | 17.05 | 19.02 | **18.04** |
| attacking.anchor_dist_shape_m.defender | 6.67 | 7.26 | **6.97** |
| attacking.anchor_dist_shape_m.forward | 9.40 | 9.46 | **9.43** |
| attacking.anchor_dist_shape_m.midfielder | 11.87 | 13.55 | **12.71** |
| attacking.bbox_area_m2 | 372.3 | 362.7 | **367.5** |
| attacking.bbox_depth_m | 21.53 | 21.32 | **21.43** |
| attacking.bbox_width_m | 16.97 | 16.79 | **16.88** |
| attacking.length_m | 21.53 | 21.32 | **21.43** |
| attacking.nearest_mate_mean_m | 11.12 | 10.89 | **11.00** |
| attacking.nearest_mate_p10_m | 4.07 | 3.74 | **3.90** |
| attacking.pct_of_open_play | 49.88 | 50.12 | **50** |
| attacking.stretch_m | 10.20 | 10.11 | **10.15** |
| attacking.width_m | 16.97 | 16.79 | **16.88** |
| defending.anchor_dist_m.defender | 7.47 | 7.63 | **7.55** |
| defending.anchor_dist_m.forward | 16.93 | 15.81 | **16.37** |
| defending.anchor_dist_m.goalkeeper | 1.42 | 1.35 | **1.38** |
| defending.anchor_dist_m.midfielder | 16.24 | 16.63 | **16.44** |
| defending.anchor_dist_shape_m.defender | 8.75 | 8.67 | **8.71** |
| defending.anchor_dist_shape_m.forward | 9.78 | 9.75 | **9.76** |
| defending.anchor_dist_shape_m.midfielder | 11.02 | 11.77 | **11.39** |
| defending.bbox_area_m2 | 278.5 | 298.2 | **288.3** |
| defending.bbox_depth_m | 17.04 | 18.08 | **17.56** |
| defending.bbox_width_m | 16.13 | 16.17 | **16.15** |
| defending.length_m | 17.04 | 18.08 | **17.56** |
| defending.line_x_std_m | 4.96 | 5.55 | **5.26** |
| defending.line_x_variance_m2 | 42.95 | 52.08 | **47.51** |
| defending.nearest_mate_mean_m | 9.74 | 9.99 | **9.87** |
| defending.nearest_mate_p10_m | 3.94 | 4.00 | **3.97** |
| defending.pct_of_open_play | 50.12 | 49.88 | **50** |
| defending.pct_outfield_behind_ball | 63.67 | 67.76 | **65.72** |
| defending.stretch_m | 8.74 | 9.02 | **8.88** |
| defending.swarm2_pct | 1.20 | 0.81 | **1.01** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.13 | 16.17 | **16.15** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 28.98 | 26.31 | **27.65** |
| counterpress_pct | 36.39 | 43.82 | **40.10** |
| forward_recovery_speed_mps_0_5s | 6.52 | 6.55 | **6.54** |
| forward_sprint_share_0_5s | 61.81 | 62.19 | **62.00** |
| forward_sprint_share_0_5s_7mps | 48.38 | 47.91 | **48.14** |
| forwards_staying_high_mean | 0.79 | 0.61 | **0.70** |
| in_shape_at_turnover_pct | 53.34 | 54.03 | **53.69** |
| mid_recovery_speed_mps_0_5s | 6.38 | 6.49 | **6.43** |
| mid_sprint_share_0_5s | 62.01 | 62.53 | **62.27** |
| mid_sprint_share_0_5s_7mps | 49.18 | 50.30 | **49.74** |
| outfield_stamina_end_permille | 860.5 | 890.8 | **875.7** |
| pct_outfield_behind_ball_at_3s | 54.09 | 63.39 | **58.74** |
| pct_outfield_behind_ball_at_6s | 69.84 | 70.00 | **69.92** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 17.88 | 15.66 | **16.77** |
| time_to_shape_s | 1.07 | 0.94 | **1.00** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 29.90 | 23.17 | **26.53** |
| time_to_shape_static_s | 0.77 | 0.84 | **0.80** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.36 | 22.35 | **21.85** |
| cluster_pct | 3.96 | 5.17 | **4.57** |
| depth_m | 22.53 | 22.55 | **22.54** |
| forward_options_mean | 0.24 | 0.22 | **0.23** |
| nearest_option_dist_m | 12.66 | 12.76 | **12.71** |
| open_options_mean | 1.30 | 1.22 | **1.26** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 65.09 | 69.98 | **67.53** |
| passes_completed_tracked | 113.7 | 125 | **119.3** |
| release_pass_completed_pct | 71.01 | 75.09 | **73.05** |
| releases_per_10min | 11.99 | 13.33 | **12.66** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 2.33 | 3.33 | **2.83** |
| ticks_with_le1_option_pct | 54.93 | 59.09 | **57.01** |
| width_m | 16.80 | 16.24 | **16.52** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.98 | 11.03 | **11.00** |
| accel_gt10_pct | 50.95 | 51.16 | **51.06** |
| accel_mean_mps2 | 10.91 | 10.98 | **10.94** |
| class_time_pct.0 | 11.97 | 11.99 | **11.98** |
| class_time_pct.1 | 7.93 | 7.65 | **7.79** |
| class_time_pct.2 | 65.68 | 65.48 | **65.58** |
| class_time_pct.3 | 14.41 | 14.88 | **14.65** |
| dspeed_max_mps_per_tick | 4.28 | 4.24 | **4.26** |
| heading_change_p95_deg_per_tick_gt3mps | 3.40 | 3.43 | **3.41** |
| heading_change_pct.0_10 | 99.39 | 99.38 | **99.38** |
| heading_change_pct.10_45 | 0.59 | 0.59 | **0.59** |
| heading_change_pct.45_90 | 0.03 | 0.03 | **0.03** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 17.76 | 18.10 | **17.93** |
| lateral_accel_mean_mps2 | 8.26 | 8.49 | **8.37** |
| reversals_per_player_min | 0.02 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 111.4 | 116.9 | **114.1** |
| side_flips_by_class.0_share_pct | 35.60 | 37.14 | **36.37** |
| side_flips_by_class.1_per_player_min | 46.51 | 41.62 | **44.07** |
| side_flips_by_class.1_share_pct | 9.84 | 8.38 | **9.11** |
| side_flips_by_class.2_per_player_min | 25.85 | 25.84 | **25.84** |
| side_flips_by_class.2_share_pct | 45.34 | 44.84 | **45.09** |
| side_flips_by_class.3_per_player_min | 23.91 | 24.54 | **24.23** |
| side_flips_by_class.3_share_pct | 9.22 | 9.64 | **9.43** |
| side_flips_cause.desired_per_player_min | 14.87 | 15.43 | **15.15** |
| side_flips_cause.filter_per_player_min | 18.16 | 17.73 | **17.94** |
| side_flips_cause.limiter_per_player_min | 2.66 | 2.49 | **2.57** |
| side_flips_cause.sampler_per_player_min | 1.76 | 2.10 | **1.93** |
| side_flips_per_player_min | 37.45 | 37.75 | **37.60** |
| side_flips_schmitt_per_player_min | 39.04 | 39.30 | **39.17** |
| side_flips_speed_ge3_per_player_min | 48.54 | 49.57 | **49.05** |
| side_flips_speed_lt3_per_player_min | 13.51 | 12.13 | **12.82** |
| speed_oscillation_pct | 4.50 | 4.47 | **4.48** |
| turn_rate_mean_deg_per_s | 102.8 | 103.1 | **103.0** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 3.20 | 3.20 | **3.20** |
| any.stuck_mean_ticks | 28.60 | 28.60 | **28.60** |
| any.stuck_pairs | 12 | 12 | **12** |
| any.ticks_gt1cm_per_min | 13.03 | 13.03 | **13.03** |
| any.ticks_per_min | 42.98 | 42.98 | **42.98** |
| correction_vel_corrected_p50_mps | 0.62 | 0.61 | **0.61** |
| correction_vel_corrected_p99_mps | 12.68 | 12.93 | **12.80** |
| correction_vel_corrected_pct | 0.14 | 0.12 | **0.13** |
| correction_vel_max_mps | 14.04 | 13.51 | **13.77** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.11 | 0.10 | **0.11** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 3.16 | 3.16 | **3.16** |
| opponent.stuck_mean_ticks | 28.60 | 28.60 | **28.60** |
| opponent.stuck_pairs | 12 | 12 | **12** |
| opponent.ticks_gt1cm_per_min | 13.03 | 13.03 | **13.03** |
| opponent.ticks_per_min | 42.95 | 42.95 | **42.95** |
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
| depth.carrier_episode_mean_ticks | 9.24 | 9.24 | **9.24** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 1248.9 | 1248.9 | **1248.9** |
| depth.max_cm | 2.03 | 2.03 | **2.03** |
| depth.mean_cm | 0.72 | 0.72 | **0.72** |
| depth.onset_closing_speed_mean_mps | 2.11 | 2.11 | **2.11** |
| depth.onset_closing_speed_shallow_mean_mps | 2.11 | 2.11 | **2.11** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 37.67 | 37.26 | **37.46** |
| dual_chaser_pct_of_loose | 18.89 | 17.43 | **18.16** |
| dual_chaser_ticks_per_min | 367.1 | 338.7 | **352.9** |
| engagers3_pct_of_carrier_ticks | 0.07 | 0.02 | **0.05** |
| engagers3_ticks_per_min | 0.60 | 0.20 | **0.40** |
| mark_steal_per_defender_min | 0.25 | 0.29 | **0.27** |
| max_simultaneous_chasers | 4.67 | 4.67 | **4.67** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 5.67 | 6.67 | **6.17** |
| headers_clear | 0.67 | 1 | **0.83** |
| headers_pass | 4 | 3.33 | **3.67** |
| headers_shot | 1 | 2.33 | **1.67** |
| jumps_gk | 11 | 7 | **9** |
| jumps_outfield | 14.67 | 15 | **14.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 21.43 | 17.56 | 31-46 |
| width_m | 16.88 | 16.15 | 35-48 |
| stretch_m | 10.15 | 8.88 | 7-16 |
| nearest_mate_mean_m | 11.00 | 9.87 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.90 | 3.97 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `2af487210a6edd01` | |
| 2 | `05831ea3aeef2bf4` | |
| 3 | `7306539e3bcfbbeb` | |

Match meta (mean over seeds): goals_total = 2, open_play_minutes = 10, open_play_pct_of_ticks = 95.34, shots_total = 32, ticks_simulated = 37769.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 0.67 | 1.33 | **1** |
| offsides | 0.67 | 1.67 | **1.17** |
| passes_completed_pct | 86.08 | 88.68 | **87.38** |
| possession_pct | 46.83 | 53.17 | **50** |
| shots | 14.33 | 17.67 | **16** |
| shots_on_target | 8.33 | 6.67 | **7.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 14.33 | 17.67 | **16** |
| goals_per_shot | 0.04 | 0.08 | **0.06** |
| mean_distance_m | 11.24 | 11.31 | **11.27** |
| outside_box_pct | 46.57 | 40.16 | **43.36** |
| penalties | 0 | 0 | **0** |
| per_10min | 14.33 | 17.67 | **16** |
| sot_pct | 54.89 | 37.98 | **46.43** |
| xg | 2.69 | 3.13 | **2.91** |
| xg_per_10min | 2.69 | 3.13 | **2.91** |
| xg_per_shot | 0.18 | 0.18 | **0.18** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 156 | 178.7 | **167.3** |
| clearances_per_10min | 6 | 3.67 | **4.83** |
| completion.ground_pct | 90.52 | 95.66 | **93.09** |
| completion.lofted_pct | 41.03 | 31.83 | **36.43** |
| completion.switch_pct | 68.06 | 60.16 | **64.11** |
| completion.through_pct | 87.52 | 88.96 | **88.24** |
| completion_pct | 83.19 | 85.62 | **84.40** |
| forward_share_pct | 56.98 | 58.07 | **57.52** |
| ground_share_pct | 47.49 | 50.06 | **48.78** |
| intercepted_pct | 13.86 | 11.92 | **12.89** |
| lofted_share_pct | 12.16 | 11.78 | **11.97** |
| mean_length_m | 12.32 | 12.43 | **12.37** |
| restart_passes_per_10min | 15.67 | 13.67 | **14.67** |
| switch_share_pct | 3.17 | 4.75 | **3.96** |
| through_share_pct | 40.34 | 38.16 | **39.25** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 16.33 | 18.33 | **17.33** |
| interceptions_per_10min | 21 | 21.67 | **21.33** |
| tackle_attempts_per_10min | 17.67 | 12.67 | **15.17** |
| tackle_success_pct | 51.32 | 69.35 | **60.33** |
| tackles_won_per_10min | 8.67 | 8.67 | **8.67** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.33 | 0.35 | **0.34** |
| closing_down_median_s | 0.08 | 0.19 | **0.13** |
| closing_down_unpressed_pct | 54.28 | 55.20 | **54.74** |
| pressure_share_pct | 24.92 | 21.11 | **23.02** |
| receptions_per_10min | 200 | 174.7 | **187.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 13.33 | 3.33 | **8.33** |
| goals_within_10s_per_10min | 0.67 | 0.33 | **0.50** |
| high_turnovers_won_per_10min | 5.67 | 9.67 | **7.67** |
| shot_pct_of_high_turnovers | 51.43 | 32.86 | **42.14** |
| shots_within_10s_per_10min | 3 | 3.33 | **3.17** |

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
| carrier_episodes_per_10min | 12 | 14.33 | **13.17** |
| controlled_player_episodes_per_10min | 50.67 | 50.67 | **50.67** |
| episodes_per_10min | 106.3 | 106.3 | **106.3** |
| initiated_per_10min | 49.33 | 57 | **53.17** |
| off_ball_episodes_per_10min | 80 | 80 | **80** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 36.87 | 56.94 | **46.91** |
| catches | 3.33 | 6.67 | **5** |
| claims_non_save | 1.33 | 0.33 | **0.83** |
| dive.count | 9 | 10 | **9.50** |
| dive.down_max_ticks | 41 | 40.67 | **40.83** |
| dive.down_mean_ticks | 16.44 | 17.95 | **17.19** |
| dive.duration_max_ticks | 60 | 58 | **59** |
| dive.duration_mean_ticks | 29.82 | 31.17 | **30.49** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 6.06 | 3.70 | **4.88** |
| dive.live_ball_down.airborne_ticks_per_10min | 123.7 | 118.7 | **121.2** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 143 | 125.3 | **134.2** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 30.33 | 15 | **22.67** |
| dive.live_ball_down_ticks | 173.3 | 140.3 | **156.8** |
| dive.live_ball_down_ticks_per_10min | 173.3 | 140.3 | **156.8** |
| dive.per_10min | 9 | 10 | **9.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 57.89 | 62.35 | **60.12** |
| excursion_mean_s | 0.72 | 0.21 | **0.46** |
| excursions_gt1s_per_10min | 0.67 | 0 | **0.33** |
| gathers | 4.67 | 7 | **5.83** |
| goals_conceded | 1.33 | 0.67 | **1** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 0.33 | **0.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.16 | 2.09 | **2.12** |
| hands.hold_mean_s | 1.36 | 1.27 | **1.31** |
| hands.holds | 3.67 | 7 | **5.33** |
| line_dist_at_conceded_shot_mean_m | 1.89 | 2.30 | **2.10** |
| line_dist_max_m | 7.79 | 5.60 | **6.69** |
| line_dist_mean_m | 3.02 | 3.06 | **3.04** |
| parries | 5.67 | 3.67 | **4.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.17 | 0.04 | **0.10** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 1 | 0.33 | **0.67** |
| rush_per_10min | 1 | 0.33 | **0.67** |
| saves | 9.67 | 11 | **10.33** |
| tips_over | 0.67 | 0.67 | **0.67** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 7.20 | 7.31 | **7.25** |
| attacking.anchor_dist_m.forward | 14.36 | 13.95 | **14.15** |
| attacking.anchor_dist_m.goalkeeper | 1.21 | 1.17 | **1.19** |
| attacking.anchor_dist_m.midfielder | 16.60 | 16.54 | **16.57** |
| attacking.anchor_dist_shape_m.defender | 7.14 | 7.18 | **7.16** |
| attacking.anchor_dist_shape_m.forward | 10.16 | 10.28 | **10.22** |
| attacking.anchor_dist_shape_m.midfielder | 11.11 | 11.15 | **11.13** |
| attacking.bbox_area_m2 | 348.8 | 363.3 | **356.0** |
| attacking.bbox_depth_m | 21.07 | 21.63 | **21.35** |
| attacking.bbox_width_m | 16.12 | 16.42 | **16.27** |
| attacking.length_m | 21.07 | 21.63 | **21.35** |
| attacking.nearest_mate_mean_m | 10.68 | 10.89 | **10.79** |
| attacking.nearest_mate_p10_m | 3.71 | 3.83 | **3.77** |
| attacking.pct_of_open_play | 46.83 | 53.17 | **50** |
| attacking.stretch_m | 9.86 | 10.11 | **9.99** |
| attacking.width_m | 16.12 | 16.42 | **16.27** |
| defending.anchor_dist_m.defender | 7.65 | 7.07 | **7.36** |
| defending.anchor_dist_m.forward | 17.31 | 15.59 | **16.45** |
| defending.anchor_dist_m.goalkeeper | 1.45 | 1.40 | **1.42** |
| defending.anchor_dist_m.midfielder | 16.17 | 15.05 | **15.61** |
| defending.anchor_dist_shape_m.defender | 8.83 | 8.37 | **8.60** |
| defending.anchor_dist_shape_m.forward | 10.88 | 9.88 | **10.38** |
| defending.anchor_dist_shape_m.midfielder | 11.04 | 10.04 | **10.54** |
| defending.bbox_area_m2 | 281.2 | 302.0 | **291.6** |
| defending.bbox_depth_m | 16.91 | 18.60 | **17.75** |
| defending.bbox_width_m | 16.19 | 16.00 | **16.10** |
| defending.length_m | 16.91 | 18.60 | **17.75** |
| defending.line_x_std_m | 5.47 | 5.86 | **5.67** |
| defending.line_x_variance_m2 | 49.55 | 57.38 | **53.46** |
| defending.nearest_mate_mean_m | 9.61 | 10.02 | **9.82** |
| defending.nearest_mate_p10_m | 3.46 | 3.64 | **3.55** |
| defending.pct_of_open_play | 53.17 | 46.83 | **50** |
| defending.pct_outfield_behind_ball | 64.88 | 64.95 | **64.91** |
| defending.stretch_m | 8.74 | 9.17 | **8.96** |
| defending.swarm2_pct | 0.70 | 0.29 | **0.49** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.19 | 16.00 | **16.10** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 30.67 | 26.67 | **28.67** |
| counterpress_pct | 46.90 | 43.33 | **45.12** |
| forward_recovery_speed_mps_0_5s | 6.30 | 6.46 | **6.38** |
| forward_sprint_share_0_5s | 59.18 | 62.45 | **60.82** |
| forward_sprint_share_0_5s_7mps | 44.40 | 47.22 | **45.81** |
| forwards_staying_high_mean | 0.74 | 0.70 | **0.72** |
| in_shape_at_turnover_pct | 64.87 | 46.63 | **55.75** |
| mid_recovery_speed_mps_0_5s | 6.26 | 6.36 | **6.31** |
| mid_sprint_share_0_5s | 59.55 | 61.39 | **60.47** |
| mid_sprint_share_0_5s_7mps | 46.74 | 47.74 | **47.24** |
| outfield_stamina_end_permille | 813.6 | 795.5 | **804.5** |
| pct_outfield_behind_ball_at_3s | 65.99 | 60.89 | **63.44** |
| pct_outfield_behind_ball_at_6s | 63.84 | 67.34 | **65.59** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 14.32 | 20.44 | **17.38** |
| time_to_shape_s | 0.60 | 1.12 | **0.86** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 24.17 | 25.56 | **24.86** |
| time_to_shape_static_s | 0.61 | 0.92 | **0.76** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.95 | 22.21 | **21.08** |
| cluster_pct | 6.50 | 5.88 | **6.19** |
| depth_m | 21.74 | 22.13 | **21.94** |
| forward_options_mean | 0.26 | 0.21 | **0.24** |
| nearest_option_dist_m | 12.49 | 12.54 | **12.52** |
| open_options_mean | 1.32 | 1.27 | **1.29** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 67.66 | 65.35 | **66.50** |
| passes_completed_tracked | 123.7 | 146.7 | **135.2** |
| release_pass_completed_pct | 65.19 | 75.98 | **70.59** |
| releases_per_10min | 20 | 20.33 | **20.17** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 4.33 | 4.33 | **4.33** |
| ticks_with_le1_option_pct | 55.20 | 56.50 | **55.85** |
| width_m | 15.47 | 15.63 | **15.55** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.09 | 11.14 | **11.12** |
| accel_gt10_pct | 52.11 | 51.80 | **51.96** |
| accel_mean_mps2 | 11.04 | 11.09 | **11.06** |
| class_time_pct.0 | 11.96 | 12.76 | **12.36** |
| class_time_pct.1 | 8.24 | 7.04 | **7.64** |
| class_time_pct.2 | 66.02 | 66.22 | **66.12** |
| class_time_pct.3 | 13.78 | 13.98 | **13.88** |
| dspeed_max_mps_per_tick | 4.17 | 4.18 | **4.18** |
| heading_change_p95_deg_per_tick_gt3mps | 3.42 | 3.47 | **3.44** |
| heading_change_pct.0_10 | 99.42 | 99.38 | **99.40** |
| heading_change_pct.10_45 | 0.56 | 0.59 | **0.58** |
| heading_change_pct.45_90 | 0.02 | 0.03 | **0.02** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 17.78 | 18.36 | **18.07** |
| lateral_accel_mean_mps2 | 8.36 | 8.49 | **8.43** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 115.4 | 113.0 | **114.2** |
| side_flips_by_class.0_share_pct | 36.21 | 37.43 | **36.82** |
| side_flips_by_class.1_per_player_min | 49.83 | 46.84 | **48.34** |
| side_flips_by_class.1_share_pct | 10.79 | 8.59 | **9.69** |
| side_flips_by_class.2_per_player_min | 25.42 | 26.42 | **25.92** |
| side_flips_by_class.2_share_pct | 44.01 | 45.45 | **44.73** |
| side_flips_by_class.3_per_player_min | 24.95 | 23.47 | **24.21** |
| side_flips_by_class.3_share_pct | 8.99 | 8.53 | **8.76** |
| side_flips_cause.desired_per_player_min | 15.53 | 15.81 | **15.67** |
| side_flips_cause.filter_per_player_min | 18.68 | 18.72 | **18.70** |
| side_flips_cause.limiter_per_player_min | 1.93 | 2.11 | **2.02** |
| side_flips_cause.sampler_per_player_min | 1.99 | 1.88 | **1.93** |
| side_flips_per_player_min | 38.13 | 38.52 | **38.32** |
| side_flips_schmitt_per_player_min | 40.29 | 40.15 | **40.22** |
| side_flips_speed_ge3_per_player_min | 49.70 | 50.44 | **50.07** |
| side_flips_speed_lt3_per_player_min | 12.20 | 12.27 | **12.24** |
| speed_oscillation_pct | 4.54 | 4.60 | **4.57** |
| turn_rate_mean_deg_per_s | 103.9 | 103.4 | **103.6** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 1.40 | 1.40 | **1.40** |
| any.stuck_mean_ticks | 22.81 | 22.81 | **22.81** |
| any.stuck_pairs | 6.33 | 6.33 | **6.33** |
| any.ticks_gt1cm_per_min | 3.77 | 3.77 | **3.77** |
| any.ticks_per_min | 17.20 | 17.20 | **17.20** |
| correction_vel_corrected_p50_mps | 0.57 | 0.67 | **0.62** |
| correction_vel_corrected_p99_mps | 12.72 | 13.00 | **12.86** |
| correction_vel_corrected_pct | 0.08 | 0.08 | **0.08** |
| correction_vel_max_mps | 13.12 | 13.19 | **13.15** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.06 | 0.07 | **0.06** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 1.40 | 1.40 | **1.40** |
| opponent.stuck_mean_ticks | 22.81 | 22.81 | **22.81** |
| opponent.stuck_pairs | 6.33 | 6.33 | **6.33** |
| opponent.ticks_gt1cm_per_min | 3.77 | 3.77 | **3.77** |
| opponent.ticks_per_min | 17.20 | 17.20 | **17.20** |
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
| depth.carrier_episode_mean_ticks | 19.06 | 19.06 | **19.06** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 688 | 688 | **688** |
| depth.max_cm | 1.77 | 1.77 | **1.77** |
| depth.mean_cm | 0.65 | 0.65 | **0.65** |
| depth.onset_closing_speed_mean_mps | 1.38 | 1.38 | **1.38** |
| depth.onset_closing_speed_shallow_mean_mps | 1.38 | 1.38 | **1.38** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 35.84 | 37.01 | **36.43** |
| dual_chaser_pct_of_loose | 20.48 | 20.00 | **20.24** |
| dual_chaser_ticks_per_min | 408.8 | 399.9 | **404.3** |
| engagers3_pct_of_carrier_ticks | 0.07 | 0 | **0.04** |
| engagers3_ticks_per_min | 0.57 | 0 | **0.28** |
| mark_steal_per_defender_min | 0.40 | 0.35 | **0.37** |
| max_simultaneous_chasers | 4.33 | 4.33 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 9.67 | 10.33 | **10** |
| headers_clear | 1 | 0.67 | **0.83** |
| headers_pass | 5.67 | 8 | **6.83** |
| headers_shot | 3 | 1.67 | **2.33** |
| jumps_gk | 10.33 | 10.33 | **10.33** |
| jumps_outfield | 16.33 | 17.33 | **16.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 21.35 | 17.75 | 31-46 |
| width_m | 16.27 | 16.10 | 35-48 |
| stretch_m | 9.99 | 8.96 | 7-16 |
| nearest_mate_mean_m | 10.79 | 9.82 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.77 | 3.55 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 world_class vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `6f4efc66c8355c45` | |
| 2 | `4213df94be060b1d` | |
| 3 | `401110ad9dec749a` | |

Match meta (mean over seeds): goals_total = 5.67, open_play_minutes = 10.02, open_play_pct_of_ticks = 92.72, shots_total = 33.67, ticks_simulated = 38910.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 0.33 | **0.50** |
| goals | 3 | 2.67 | **2.83** |
| offsides | 1.67 | 1 | **1.33** |
| passes_completed_pct | 89.91 | 88.70 | **89.30** |
| possession_pct | 49.02 | 50.98 | **50** |
| shots | 16 | 17.67 | **16.83** |
| shots_on_target | 9.67 | 12 | **10.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 16 | 17.67 | **16.83** |
| goals_per_shot | 0.18 | 0.16 | **0.17** |
| mean_distance_m | 10.55 | 10.65 | **10.60** |
| outside_box_pct | 27.89 | 26.89 | **27.39** |
| penalties | 0 | 0 | **0** |
| per_10min | 15.97 | 17.64 | **16.80** |
| sot_pct | 63.02 | 67.86 | **65.44** |
| xg | 3.50 | 3.36 | **3.43** |
| xg_per_10min | 3.50 | 3.35 | **3.42** |
| xg_per_shot | 0.21 | 0.19 | **0.20** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 186.0 | 181.7 | **183.9** |
| clearances_per_10min | 4.33 | 1.99 | **3.16** |
| completion.ground_pct | 93.06 | 91.63 | **92.35** |
| completion.lofted_pct | 47.17 | 50.15 | **48.66** |
| completion.switch_pct | 69.44 | 92.86 | **81.15** |
| completion.through_pct | 93.67 | 91.86 | **92.77** |
| completion_pct | 88.89 | 88.46 | **88.68** |
| forward_share_pct | 58.53 | 55.86 | **57.20** |
| ground_share_pct | 48.93 | 50.54 | **49.73** |
| intercepted_pct | 6.98 | 7.52 | **7.25** |
| lofted_share_pct | 10.04 | 7.70 | **8.87** |
| mean_length_m | 12.60 | 12.21 | **12.40** |
| restart_passes_per_10min | 12.64 | 17.63 | **15.14** |
| switch_share_pct | 3.22 | 1.46 | **2.34** |
| through_share_pct | 41.03 | 41.77 | **41.40** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 11.97 | 9.65 | **10.81** |
| interceptions_per_10min | 13.64 | 12.98 | **13.31** |
| tackle_attempts_per_10min | 18.97 | 16.97 | **17.97** |
| tackle_success_pct | 72.14 | 65.37 | **68.75** |
| tackles_won_per_10min | 13.64 | 10.98 | **12.31** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.37 | **0.35** |
| closing_down_median_s | 0.08 | 0.09 | **0.09** |
| closing_down_unpressed_pct | 60.51 | 59.87 | **60.19** |
| pressure_share_pct | 22.75 | 18.84 | **20.79** |
| receptions_per_10min | 199.0 | 205.6 | **202.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 10 | 4.76 | **7.38** |
| goals_within_10s_per_10min | 1.33 | 0.33 | **0.83** |
| high_turnovers_won_per_10min | 9.65 | 5.66 | **7.65** |
| shot_pct_of_high_turnovers | 53.33 | 42.06 | **47.70** |
| shots_within_10s_per_10min | 5.99 | 2.66 | **4.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.67 | **0.50** |
| fouls | 0.67 | 0.33 | **0.50** |
| fouls.challenge_per_10min | 0.66 | 0.33 | **0.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.66 | 0.33 | **0.50** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 11.98 | 12.31 | **12.15** |
| controlled_player_episodes_per_10min | 55.56 | 56.90 | **56.23** |
| episodes_per_10min | 113.5 | 113.5 | **113.5** |
| initiated_per_10min | 56.23 | 57.23 | **56.73** |
| off_ball_episodes_per_10min | 89.17 | 89.17 | **89.17** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 29.96 | 55.65 | **42.80** |
| catches | 4.33 | 5.67 | **5** |
| claims_non_save | 2.33 | 2 | **2.17** |
| dive.count | 11.67 | 11.33 | **11.50** |
| dive.down_max_ticks | 46 | 42 | **44** |
| dive.down_mean_ticks | 18.86 | 18.07 | **18.46** |
| dive.duration_max_ticks | 68 | 61 | **64.50** |
| dive.duration_mean_ticks | 30.23 | 29.48 | **29.85** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 12.66 | 7.21 | **9.94** |
| dive.live_ball_down.airborne_ticks_per_10min | 175.4 | 142.7 | **159.0** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 197.1 | 149.0 | **173.0** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 27.28 | 19.61 | **23.44** |
| dive.live_ball_down_ticks | 224.7 | 169 | **196.8** |
| dive.live_ball_down_ticks_per_10min | 224.3 | 168.6 | **196.5** |
| dive.per_10min | 11.65 | 11.31 | **11.48** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 57.39 | 59.04 | **58.22** |
| excursion_mean_s | 0 | 0.24 | **0.12** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 6.67 | 7.67 | **7.17** |
| goals_conceded | 2.67 | 3 | **2.83** |
| goals_conceded_gk_gt3m_off_line | 2 | 1.67 | **1.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.05 | 1.82 | **1.94** |
| hands.hold_mean_s | 1.17 | 1.13 | **1.15** |
| hands.holds | 5.67 | 6.67 | **6.17** |
| line_dist_at_conceded_shot_mean_m | 3.71 | 2.79 | **3.25** |
| line_dist_max_m | 5.36 | 5.79 | **5.57** |
| line_dist_mean_m | 3.03 | 3.07 | **3.05** |
| parries | 7 | 5 | **6** |
| parry_central_rest_pct | 4.76 | 10.32 | **7.54** |
| pct_outside_6yd | 0 | 0.07 | **0.04** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 0 | 1 | **0.50** |
| rush_per_10min | 0 | 1.00 | **0.50** |
| saves | 12.33 | 10.67 | **11.50** |
| tips_over | 1 | 0 | **0.50** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 6.95 | 7.73 | **7.34** |
| attacking.anchor_dist_m.forward | 13.82 | 13.73 | **13.78** |
| attacking.anchor_dist_m.goalkeeper | 1.17 | 1.16 | **1.17** |
| attacking.anchor_dist_m.midfielder | 17.70 | 16.99 | **17.34** |
| attacking.anchor_dist_shape_m.defender | 7.04 | 7.73 | **7.38** |
| attacking.anchor_dist_shape_m.forward | 9.74 | 9.67 | **9.70** |
| attacking.anchor_dist_shape_m.midfielder | 12.38 | 11.16 | **11.77** |
| attacking.bbox_area_m2 | 374.8 | 344.2 | **359.5** |
| attacking.bbox_depth_m | 21.77 | 21.38 | **21.58** |
| attacking.bbox_width_m | 16.74 | 15.53 | **16.14** |
| attacking.length_m | 21.77 | 21.38 | **21.58** |
| attacking.nearest_mate_mean_m | 11.12 | 10.60 | **10.86** |
| attacking.nearest_mate_p10_m | 3.80 | 3.64 | **3.72** |
| attacking.pct_of_open_play | 51.47 | 48.53 | **50** |
| attacking.stretch_m | 10.22 | 9.79 | **10.01** |
| attacking.width_m | 16.74 | 15.53 | **16.14** |
| defending.anchor_dist_m.defender | 7.10 | 7.50 | **7.30** |
| defending.anchor_dist_m.forward | 17.35 | 16.58 | **16.96** |
| defending.anchor_dist_m.goalkeeper | 1.41 | 1.39 | **1.40** |
| defending.anchor_dist_m.midfielder | 15.73 | 14.80 | **15.26** |
| defending.anchor_dist_shape_m.defender | 8.85 | 8.85 | **8.85** |
| defending.anchor_dist_shape_m.forward | 10.37 | 9.60 | **9.98** |
| defending.anchor_dist_shape_m.midfielder | 10.73 | 9.28 | **10.00** |
| defending.bbox_area_m2 | 272.6 | 287.7 | **280.2** |
| defending.bbox_depth_m | 16.80 | 17.52 | **17.16** |
| defending.bbox_width_m | 15.68 | 15.62 | **15.65** |
| defending.length_m | 16.80 | 17.52 | **17.16** |
| defending.line_x_std_m | 5.14 | 5.23 | **5.18** |
| defending.line_x_variance_m2 | 45.91 | 47.16 | **46.53** |
| defending.nearest_mate_mean_m | 9.49 | 9.72 | **9.61** |
| defending.nearest_mate_p10_m | 3.65 | 3.71 | **3.68** |
| defending.pct_of_open_play | 48.53 | 51.47 | **50** |
| defending.pct_outfield_behind_ball | 66.05 | 67.59 | **66.82** |
| defending.stretch_m | 8.58 | 8.73 | **8.66** |
| defending.swarm2_pct | 0.63 | 0.62 | **0.63** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.68 | 15.62 | **15.65** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 23.29 | 27.62 | **25.45** |
| counterpress_pct | 44.09 | 39.37 | **41.73** |
| forward_recovery_speed_mps_0_5s | 6.52 | 6.40 | **6.46** |
| forward_sprint_share_0_5s | 62.64 | 60.58 | **61.61** |
| forward_sprint_share_0_5s_7mps | 48.61 | 45.20 | **46.91** |
| forwards_staying_high_mean | 0.74 | 0.75 | **0.74** |
| in_shape_at_turnover_pct | 57.64 | 59.53 | **58.59** |
| mid_recovery_speed_mps_0_5s | 6.32 | 6.21 | **6.26** |
| mid_sprint_share_0_5s | 60.74 | 58.65 | **59.70** |
| mid_sprint_share_0_5s_7mps | 48.45 | 46.45 | **47.45** |
| outfield_stamina_end_permille | 801.8 | 842.8 | **822.3** |
| pct_outfield_behind_ball_at_3s | 59.03 | 66.27 | **62.65** |
| pct_outfield_behind_ball_at_6s | 73.21 | 71.21 | **72.21** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 13.27 | 12.22 | **12.75** |
| time_to_shape_s | 0.84 | 0.97 | **0.90** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 21.75 | 20.68 | **21.21** |
| time_to_shape_static_s | 0.63 | 0.91 | **0.77** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.13 | 20.72 | **20.42** |
| cluster_pct | 5.51 | 5.85 | **5.68** |
| depth_m | 22.56 | 22.29 | **22.43** |
| forward_options_mean | 0.25 | 0.21 | **0.23** |
| nearest_option_dist_m | 13.14 | 12.52 | **12.83** |
| open_options_mean | 1.39 | 1.26 | **1.33** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 74.00 | 74.96 | **74.48** |
| passes_completed_tracked | 159 | 151.7 | **155.3** |
| release_pass_completed_pct | 82.31 | 73.97 | **78.14** |
| releases_per_10min | 19.64 | 22.96 | **21.30** |
| run_abandon_per_10min | 0 | 0.67 | **0.33** |
| runs_in_behind_per_10min | 3.00 | 6.00 | **4.50** |
| ticks_with_le1_option_pct | 52.24 | 57.12 | **54.68** |
| width_m | 16.35 | 15.58 | **15.97** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.29 | 11.49 | **11.39** |
| accel_gt10_pct | 52.83 | 53.76 | **53.29** |
| accel_mean_mps2 | 11.23 | 11.42 | **11.33** |
| class_time_pct.0 | 12.44 | 12.38 | **12.41** |
| class_time_pct.1 | 7.58 | 7.66 | **7.62** |
| class_time_pct.2 | 65.14 | 65.36 | **65.25** |
| class_time_pct.3 | 14.84 | 14.59 | **14.71** |
| dspeed_max_mps_per_tick | 4.28 | 4.47 | **4.38** |
| heading_change_p95_deg_per_tick_gt3mps | 3.46 | 3.49 | **3.48** |
| heading_change_pct.0_10 | 99.38 | 99.33 | **99.35** |
| heading_change_pct.10_45 | 0.60 | 0.64 | **0.62** |
| heading_change_pct.45_90 | 0.03 | 0.03 | **0.03** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 20.36 | 20.85 | **20.61** |
| lateral_accel_mean_mps2 | 8.53 | 8.69 | **8.61** |
| reversals_per_player_min | 0 | 0.03 | **0.01** |
| side_flips_by_class.0_per_player_min | 126.6 | 125.0 | **125.8** |
| side_flips_by_class.0_share_pct | 38.26 | 37.12 | **37.69** |
| side_flips_by_class.1_per_player_min | 46.36 | 51.65 | **49.01** |
| side_flips_by_class.1_share_pct | 8.56 | 9.51 | **9.03** |
| side_flips_by_class.2_per_player_min | 28.02 | 28.46 | **28.24** |
| side_flips_by_class.2_share_pct | 44.36 | 44.57 | **44.47** |
| side_flips_by_class.3_per_player_min | 24.50 | 25.17 | **24.83** |
| side_flips_by_class.3_share_pct | 8.82 | 8.80 | **8.81** |
| side_flips_cause.desired_per_player_min | 18.13 | 17.36 | **17.75** |
| side_flips_cause.filter_per_player_min | 18.76 | 19.78 | **19.27** |
| side_flips_cause.limiter_per_player_min | 2.01 | 2.50 | **2.25** |
| side_flips_cause.sampler_per_player_min | 2.25 | 2.07 | **2.16** |
| side_flips_per_player_min | 41.15 | 41.70 | **41.43** |
| side_flips_schmitt_per_player_min | 40.91 | 42.89 | **41.90** |
| side_flips_speed_ge3_per_player_min | 53.81 | 53.89 | **53.85** |
| side_flips_speed_lt3_per_player_min | 13.70 | 15.08 | **14.39** |
| speed_oscillation_pct | 4.67 | 4.78 | **4.72** |
| turn_rate_mean_deg_per_s | 105.5 | 107.5 | **106.5** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.06 | 0.06 | **0.06** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 2.36 | 2.36 | **2.36** |
| any.stuck_mean_ticks | 23.21 | 23.21 | **23.21** |
| any.stuck_pairs | 6 | 6 | **6** |
| any.ticks_gt1cm_per_min | 6.79 | 6.79 | **6.79** |
| any.ticks_per_min | 21.87 | 21.87 | **21.87** |
| correction_vel_corrected_p50_mps | 0.81 | 0.65 | **0.73** |
| correction_vel_corrected_p99_mps | 13.12 | 13.20 | **13.16** |
| correction_vel_corrected_pct | 0.09 | 0.09 | **0.09** |
| correction_vel_max_mps | 14.06 | 13.94 | **14.00** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.08 | 0.07 | **0.08** |
| opponent.depth_max_m | 0.06 | 0.06 | **0.06** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 2.33 | 2.33 | **2.33** |
| opponent.stuck_mean_ticks | 23.21 | 23.21 | **23.21** |
| opponent.stuck_pairs | 6 | 6 | **6** |
| opponent.ticks_gt1cm_per_min | 6.79 | 6.79 | **6.79** |
| opponent.ticks_per_min | 21.87 | 21.87 | **21.87** |
| teammate.depth_max_m | 0.05 | 0 | **0.02** |
| teammate.depth_mean_m | 0.03 | 0 | **0.01** |
| teammate.events_per_min | 0.03 | 0 | **0.02** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.23 | 0 | **0.12** |
| teammate.ticks_per_min | 0.27 | 0 | **0.13** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 10.87 | 10.87 | **10.87** |
| depth.carrier_ticks_gt10cm_per_10min | 1 | 1 | **1** |
| depth.carrier_ticks_gt5cm_per_10min | 2 | 2 | **2** |
| depth.jostle_pair_ticks_per_10min | 836.2 | 836.2 | **836.2** |
| depth.max_cm | 6.03 | 6.03 | **6.03** |
| depth.mean_cm | 0.77 | 0.77 | **0.77** |
| depth.onset_closing_speed_deep_mean_mps | 3.39 | 3.39 | **3.39** |
| depth.onset_closing_speed_mean_mps | 1.50 | 1.50 | **1.50** |
| depth.onset_closing_speed_shallow_mean_mps | 1.45 | 1.45 | **1.45** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 1 | 1 | **1** |
| depth.running_ticks_gt5cm_per_10min | 2 | 2 | **2** |
| depth.ticks_gt10cm_per_10min | 1 | 1 | **1** |
| depth.ticks_gt5cm_per_10min | 2 | 2 | **2** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 35.93 | 35.65 | **35.79** |
| dual_chaser_pct_of_loose | 19.44 | 19.16 | **19.30** |
| dual_chaser_ticks_per_min | 397.5 | 391.4 | **394.5** |
| engagers3_pct_of_carrier_ticks | 0.02 | 0.08 | **0.05** |
| engagers3_ticks_per_min | 0.17 | 0.57 | **0.37** |
| mark_steal_per_defender_min | 0.38 | 0.11 | **0.25** |
| max_simultaneous_chasers | 4.67 | 4 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 8.67 | 7 | **7.83** |
| headers_clear | 1.33 | 1 | **1.17** |
| headers_pass | 4.33 | 1.67 | **3** |
| headers_shot | 3 | 4.33 | **3.67** |
| jumps_gk | 10.67 | 10.33 | **10.50** |
| jumps_outfield | 19 | 16.67 | **17.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 21.58 | 17.16 | 31-46 |
| width_m | 16.14 | 15.65 | 35-48 |
| stretch_m | 10.01 | 8.66 | 7-16 |
| nearest_mate_mean_m | 10.86 | 9.61 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.72 | 3.68 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 legendary vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `21a228f1047532c1` | |
| 2 | `c9514862f8c57d70` | |
| 3 | `9052cc4d9e281eec` | |

Match meta (mean over seeds): goals_total = 6.33, open_play_minutes = 10.00, open_play_pct_of_ticks = 92.56, shots_total = 31, ticks_simulated = 38896.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 0 | **0.17** |
| goals | 3 | 3.33 | **3.17** |
| offsides | 0.33 | 1.33 | **0.83** |
| passes_completed_pct | 88.58 | 87.72 | **88.15** |
| possession_pct | 50.64 | 49.36 | **50** |
| shots | 16.67 | 14.33 | **15.50** |
| shots_on_target | 12.33 | 10.33 | **11.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 16.67 | 14.33 | **15.50** |
| goals_per_shot | 0.18 | 0.23 | **0.21** |
| mean_distance_m | 10.12 | 9.58 | **9.85** |
| outside_box_pct | 18.52 | 9.31 | **13.91** |
| penalties | 0 | 0 | **0** |
| per_10min | 16.67 | 14.33 | **15.50** |
| sot_pct | 74.31 | 70.56 | **72.43** |
| xg | 3.43 | 3.17 | **3.30** |
| xg_per_10min | 3.43 | 3.17 | **3.30** |
| xg_per_shot | 0.21 | 0.22 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 182.0 | 183.7 | **182.8** |
| clearances_per_10min | 1.33 | 2.33 | **1.83** |
| completion.ground_pct | 96.85 | 93.57 | **95.21** |
| completion.lofted_pct | 49.08 | 43.75 | **46.41** |
| completion.switch_pct | 46.03 | 41.11 | **43.57** |
| completion.through_pct | 86.84 | 90.33 | **88.58** |
| completion_pct | 87.36 | 86.41 | **86.88** |
| forward_share_pct | 56.15 | 57.62 | **56.89** |
| ground_share_pct | 50.65 | 48.42 | **49.54** |
| intercepted_pct | 9.02 | 9.42 | **9.22** |
| lofted_share_pct | 11.02 | 11.68 | **11.35** |
| mean_length_m | 12.16 | 12.36 | **12.26** |
| restart_passes_per_10min | 14.00 | 13.00 | **13.50** |
| switch_share_pct | 4.01 | 3.10 | **3.56** |
| through_share_pct | 38.33 | 39.90 | **39.12** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 15.00 | 14.67 | **14.83** |
| interceptions_per_10min | 17.33 | 16.33 | **16.83** |
| tackle_attempts_per_10min | 24.00 | 19.67 | **21.83** |
| tackle_success_pct | 59.05 | 74.09 | **66.57** |
| tackles_won_per_10min | 14.33 | 14.67 | **14.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.36 | 0.40 | **0.38** |
| closing_down_median_s | 0.05 | 0.08 | **0.06** |
| closing_down_unpressed_pct | 59.59 | 60.29 | **59.94** |
| pressure_share_pct | 18.97 | 20.76 | **19.86** |
| receptions_per_10min | 201.7 | 201.3 | **201.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 14.99 | 12.04 | **13.51** |
| goals_within_10s_per_10min | 1.67 | 0.67 | **1.17** |
| high_turnovers_won_per_10min | 11.33 | 7.33 | **9.33** |
| shot_pct_of_high_turnovers | 41.31 | 38.89 | **40.10** |
| shots_within_10s_per_10min | 4.67 | 2.67 | **3.67** |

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
| carrier_episodes_per_10min | 11.33 | 13.33 | **12.33** |
| controlled_player_episodes_per_10min | 58.00 | 57.33 | **57.66** |
| episodes_per_10min | 108.3 | 108.3 | **108.3** |
| initiated_per_10min | 60.00 | 48.33 | **54.16** |
| off_ball_episodes_per_10min | 83.66 | 83.66 | **83.66** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 44.81 | 55.45 | **50.13** |
| catches | 4 | 5.67 | **4.83** |
| claims_non_save | 1 | 1.33 | **1.17** |
| dive.count | 9.67 | 11 | **10.33** |
| dive.down_max_ticks | 37.33 | 41.67 | **39.50** |
| dive.down_mean_ticks | 19.04 | 22.26 | **20.65** |
| dive.duration_max_ticks | 51 | 60.67 | **55.83** |
| dive.duration_mean_ticks | 27.72 | 29.43 | **28.57** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 13.85 | 13.03 | **13.44** |
| dive.live_ball_down.airborne_ticks_per_10min | 121.0 | 124.3 | **122.7** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 137.0 | 128.7 | **132.8** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 25.33 | 21.00 | **23.17** |
| dive.live_ball_down_ticks | 162.3 | 149.7 | **156** |
| dive.live_ball_down_ticks_per_10min | 162.3 | 149.7 | **156.0** |
| dive.per_10min | 9.67 | 11.00 | **10.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 57.89 | 61.95 | **59.92** |
| excursion_mean_s | 0.32 | 0.37 | **0.35** |
| excursions_gt1s_per_10min | 0.33 | 0 | **0.17** |
| gathers | 5 | 7 | **6** |
| goals_conceded | 3.33 | 3 | **3.17** |
| goals_conceded_gk_gt3m_off_line | 2.33 | 2 | **2.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.91 | 2.03 | **1.97** |
| hands.hold_mean_s | 1.32 | 1.45 | **1.39** |
| hands.holds | 5 | 6.33 | **5.67** |
| line_dist_at_conceded_shot_mean_m | 3.45 | 3.05 | **3.25** |
| line_dist_max_m | 6.77 | 5.90 | **6.34** |
| line_dist_mean_m | 3.04 | 3.06 | **3.05** |
| parries | 4.67 | 4 | **4.33** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.10 | 0.06 | **0.08** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 1 | 0.67 | **0.83** |
| rush_per_10min | 1 | 0.67 | **0.83** |
| saves | 9 | 10 | **9.50** |
| tips_over | 0.33 | 0.33 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 6.88 | 7.23 | **7.06** |
| attacking.anchor_dist_m.forward | 13.85 | 13.99 | **13.92** |
| attacking.anchor_dist_m.goalkeeper | 1.17 | 1.16 | **1.17** |
| attacking.anchor_dist_m.midfielder | 18.10 | 16.08 | **17.09** |
| attacking.anchor_dist_shape_m.defender | 7.13 | 7.39 | **7.26** |
| attacking.anchor_dist_shape_m.forward | 10.09 | 9.75 | **9.92** |
| attacking.anchor_dist_shape_m.midfielder | 13.14 | 10.62 | **11.88** |
| attacking.bbox_area_m2 | 359.8 | 369.3 | **364.5** |
| attacking.bbox_depth_m | 21.29 | 21.21 | **21.25** |
| attacking.bbox_width_m | 16.35 | 16.66 | **16.51** |
| attacking.length_m | 21.29 | 21.21 | **21.25** |
| attacking.nearest_mate_mean_m | 10.74 | 10.89 | **10.81** |
| attacking.nearest_mate_p10_m | 3.57 | 3.78 | **3.67** |
| attacking.pct_of_open_play | 49.74 | 50.26 | **50** |
| attacking.stretch_m | 9.98 | 10.01 | **9.99** |
| attacking.width_m | 16.35 | 16.66 | **16.51** |
| defending.anchor_dist_m.defender | 7.11 | 7.73 | **7.42** |
| defending.anchor_dist_m.forward | 16.53 | 16.86 | **16.70** |
| defending.anchor_dist_m.goalkeeper | 1.40 | 1.40 | **1.40** |
| defending.anchor_dist_m.midfielder | 16.93 | 14.71 | **15.82** |
| defending.anchor_dist_shape_m.defender | 8.62 | 9.04 | **8.83** |
| defending.anchor_dist_shape_m.forward | 10.02 | 10.51 | **10.26** |
| defending.anchor_dist_shape_m.midfielder | 11.93 | 9.72 | **10.83** |
| defending.bbox_area_m2 | 293.7 | 277.1 | **285.4** |
| defending.bbox_depth_m | 17.66 | 16.64 | **17.15** |
| defending.bbox_width_m | 16.27 | 16.32 | **16.29** |
| defending.length_m | 17.66 | 16.64 | **17.15** |
| defending.line_x_std_m | 5.53 | 5.37 | **5.45** |
| defending.line_x_variance_m2 | 50.60 | 48.48 | **49.54** |
| defending.nearest_mate_mean_m | 9.91 | 9.60 | **9.75** |
| defending.nearest_mate_p10_m | 3.96 | 3.71 | **3.83** |
| defending.pct_of_open_play | 50.26 | 49.74 | **50** |
| defending.pct_outfield_behind_ball | 65.56 | 65.30 | **65.43** |
| defending.stretch_m | 8.97 | 8.66 | **8.82** |
| defending.swarm2_pct | 0.04 | 0.27 | **0.16** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.27 | 16.32 | **16.29** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 31.33 | 30.00 | **30.67** |
| counterpress_pct | 42.59 | 45.40 | **44.00** |
| forward_recovery_speed_mps_0_5s | 6.42 | 6.34 | **6.38** |
| forward_sprint_share_0_5s | 60.36 | 58.95 | **59.66** |
| forward_sprint_share_0_5s_7mps | 47.35 | 44.76 | **46.06** |
| forwards_staying_high_mean | 0.71 | 0.79 | **0.75** |
| in_shape_at_turnover_pct | 62.12 | 54.95 | **58.54** |
| mid_recovery_speed_mps_0_5s | 6.32 | 6.31 | **6.32** |
| mid_sprint_share_0_5s | 61.74 | 61.11 | **61.43** |
| mid_sprint_share_0_5s_7mps | 48.40 | 47.72 | **48.06** |
| outfield_stamina_end_permille | 821.5 | 768.7 | **795.1** |
| pct_outfield_behind_ball_at_3s | 64.60 | 62.80 | **63.70** |
| pct_outfield_behind_ball_at_6s | 70.58 | 60.42 | **65.50** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 17.67 | 19.94 | **18.80** |
| time_to_shape_s | 0.75 | 0.76 | **0.76** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 20.73 | 31.00 | **25.87** |
| time_to_shape_static_s | 0.79 | 0.73 | **0.76** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.20 | 19.13 | **19.66** |
| cluster_pct | 7.08 | 6.88 | **6.98** |
| depth_m | 22.41 | 21.89 | **22.15** |
| forward_options_mean | 0.23 | 0.25 | **0.24** |
| nearest_option_dist_m | 12.82 | 12.50 | **12.66** |
| open_options_mean | 1.31 | 1.43 | **1.37** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 73.31 | 76.01 | **74.66** |
| passes_completed_tracked | 151 | 150 | **150.5** |
| release_pass_completed_pct | 65.11 | 62.87 | **63.99** |
| releases_per_10min | 25.00 | 19.33 | **22.17** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 3.33 | 4.00 | **3.67** |
| ticks_with_le1_option_pct | 56.04 | 52.13 | **54.08** |
| width_m | 15.53 | 15.71 | **15.62** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.24 | 11.44 | **11.34** |
| accel_gt10_pct | 52.88 | 53.63 | **53.25** |
| accel_mean_mps2 | 11.18 | 11.37 | **11.27** |
| class_time_pct.0 | 12.64 | 12.65 | **12.64** |
| class_time_pct.1 | 7.45 | 7.63 | **7.54** |
| class_time_pct.2 | 65.17 | 65.26 | **65.21** |
| class_time_pct.3 | 14.74 | 14.46 | **14.60** |
| dspeed_max_mps_per_tick | 4.30 | 4.23 | **4.26** |
| heading_change_p95_deg_per_tick_gt3mps | 3.46 | 3.46 | **3.46** |
| heading_change_pct.0_10 | 99.39 | 99.35 | **99.37** |
| heading_change_pct.10_45 | 0.59 | 0.62 | **0.60** |
| heading_change_pct.45_90 | 0.02 | 0.03 | **0.03** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 20.69 | 20.14 | **20.41** |
| lateral_accel_mean_mps2 | 8.51 | 8.58 | **8.54** |
| reversals_per_player_min | 0.01 | 0.02 | **0.02** |
| side_flips_by_class.0_per_player_min | 122.3 | 120.9 | **121.6** |
| side_flips_by_class.0_share_pct | 37.51 | 37.59 | **37.55** |
| side_flips_by_class.1_per_player_min | 48.60 | 46.32 | **47.46** |
| side_flips_by_class.1_share_pct | 8.80 | 8.65 | **8.72** |
| side_flips_by_class.2_per_player_min | 27.99 | 27.44 | **27.72** |
| side_flips_by_class.2_share_pct | 44.28 | 44.02 | **44.15** |
| side_flips_by_class.3_per_player_min | 26.33 | 27.40 | **26.86** |
| side_flips_by_class.3_share_pct | 9.42 | 9.74 | **9.58** |
| side_flips_cause.desired_per_player_min | 17.27 | 17.37 | **17.32** |
| side_flips_cause.filter_per_player_min | 19.26 | 18.79 | **19.03** |
| side_flips_cause.limiter_per_player_min | 2.27 | 2.22 | **2.25** |
| side_flips_cause.sampler_per_player_min | 2.39 | 2.30 | **2.34** |
| side_flips_per_player_min | 41.20 | 40.68 | **40.94** |
| side_flips_schmitt_per_player_min | 41.56 | 41.11 | **41.33** |
| side_flips_speed_ge3_per_player_min | 53.52 | 52.34 | **52.93** |
| side_flips_speed_lt3_per_player_min | 14.49 | 15.27 | **14.88** |
| speed_oscillation_pct | 4.67 | 4.67 | **4.67** |
| turn_rate_mean_deg_per_s | 105.8 | 106.5 | **106.2** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 2.30 | 2.30 | **2.30** |
| any.stuck_mean_ticks | 25.61 | 25.61 | **25.61** |
| any.stuck_pairs | 10 | 10 | **10** |
| any.ticks_gt1cm_per_min | 8.17 | 8.17 | **8.17** |
| any.ticks_per_min | 31.46 | 31.46 | **31.46** |
| correction_vel_corrected_p50_mps | 0.56 | 0.58 | **0.57** |
| correction_vel_corrected_p99_mps | 12.01 | 13.00 | **12.50** |
| correction_vel_corrected_pct | 0.11 | 0.11 | **0.11** |
| correction_vel_max_mps | 13.35 | 13.57 | **13.46** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.08 | 0.08 | **0.08** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 2.27 | 2.27 | **2.27** |
| opponent.stuck_mean_ticks | 25.61 | 25.61 | **25.61** |
| opponent.stuck_pairs | 10 | 10 | **10** |
| opponent.ticks_gt1cm_per_min | 8.17 | 8.17 | **8.17** |
| opponent.ticks_per_min | 31.46 | 31.46 | **31.46** |
| teammate.depth_max_m | 0.01 | 0 | **0.00** |
| teammate.depth_mean_m | 0.00 | 0 | **0.00** |
| teammate.events_per_min | 0.03 | 0 | **0.02** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.10 | 0 | **0.05** |
| teammate.ticks_per_min | 0.13 | 0 | **0.07** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 9.99 | 9.99 | **9.99** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 887.6 | 887.6 | **887.6** |
| depth.max_cm | 2.04 | 2.04 | **2.04** |
| depth.mean_cm | 0.71 | 0.71 | **0.71** |
| depth.onset_closing_speed_mean_mps | 1.46 | 1.46 | **1.46** |
| depth.onset_closing_speed_shallow_mean_mps | 1.46 | 1.46 | **1.46** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 35.08 | 36.90 | **35.99** |
| dual_chaser_pct_of_loose | 18.97 | 17.75 | **18.36** |
| dual_chaser_ticks_per_min | 396.6 | 370.7 | **383.7** |
| engagers3_pct_of_carrier_ticks | 0.03 | 0.04 | **0.03** |
| engagers3_ticks_per_min | 0.20 | 0.27 | **0.23** |
| mark_steal_per_defender_min | 0.24 | 0.44 | **0.34** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 10.33 | 10.33 | **10.33** |
| headers_clear | 1.67 | 1.33 | **1.50** |
| headers_pass | 5 | 5.67 | **5.33** |
| headers_shot | 3.67 | 3.33 | **3.50** |
| jumps_gk | 6.33 | 8 | **7.17** |
| jumps_outfield | 20.33 | 19 | **19.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 21.25 | 17.15 | 31-46 |
| width_m | 16.51 | 16.29 | 35-48 |
| stretch_m | 9.99 | 8.82 | 7-16 |
| nearest_mate_mean_m | 10.81 | 9.75 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.67 | 3.83 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 11v11 amateur vs amateur (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `5f99df151dcfb815` | |
| 2 | `cd0c13137e95f82f` | |
| 3 | `ba63be19effb1035` | |

Match meta (mean over seeds): goals_total = 3.67, open_play_minutes = 10, open_play_pct_of_ticks = 93.95, shots_total = 22, ticks_simulated = 38332

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 2 | 1.67 | **1.83** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 86.90 | 87.42 | **87.16** |
| possession_pct | 52.44 | 47.56 | **50** |
| shots | 10.33 | 11.67 | **11** |
| shots_on_target | 4.67 | 6.67 | **5.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 10.33 | 11.67 | **11** |
| goals_per_shot | 0.19 | 0.15 | **0.17** |
| mean_distance_m | 13.47 | 13.10 | **13.28** |
| outside_box_pct | 14.42 | 7.78 | **11.10** |
| penalties | 0 | 0 | **0** |
| per_10min | 10.33 | 11.67 | **11** |
| sot_pct | 43.12 | 53.89 | **48.51** |
| xg | 1.62 | 1.64 | **1.63** |
| xg_per_10min | 1.62 | 1.64 | **1.63** |
| xg_per_shot | 0.16 | 0.14 | **0.15** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 124.3 | 108.3 | **116.3** |
| clearances_per_10min | 2.67 | 5.33 | **4** |
| completion.ground_pct | 89.36 | 87.57 | **88.47** |
| completion.lofted_pct | 45.19 | 49.76 | **47.48** |
| completion.switch_pct | NaN | 100 | **100** |
| completion.through_pct | 84.81 | 88.51 | **86.66** |
| completion_pct | 81.91 | 81.97 | **81.94** |
| forward_share_pct | 72.41 | 70.26 | **71.34** |
| ground_share_pct | 62.66 | 60.18 | **61.42** |
| intercepted_pct | 12.14 | 11.84 | **11.99** |
| lofted_share_pct | 14.73 | 15.52 | **15.13** |
| mean_length_m | 15.52 | 15.41 | **15.47** |
| restart_passes_per_10min | 16.33 | 14.67 | **15.50** |
| switch_share_pct | 0 | 0.34 | **0.17** |
| through_share_pct | 22.62 | 24.30 | **23.46** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 11 | 12.33 | **11.67** |
| interceptions_per_10min | 12.67 | 15 | **13.83** |
| tackle_attempts_per_10min | 3.33 | 2 | **2.67** |
| tackle_success_pct | 58.33 | 83.33 | **70.83** |
| tackles_won_per_10min | 2 | 1.67 | **1.83** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.43 | 0.48 | **0.45** |
| closing_down_median_s | 0.12 | 0.18 | **0.15** |
| closing_down_unpressed_pct | 61.46 | 63.92 | **62.69** |
| pressure_share_pct | 25.34 | 22.64 | **23.99** |
| receptions_per_10min | 119.3 | 134 | **126.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 38.89 | 0 | **19.44** |
| goals_within_10s_per_10min | 0.67 | 0 | **0.33** |
| high_turnovers_won_per_10min | 4 | 3.33 | **3.67** |
| shot_pct_of_high_turnovers | 62.22 | 46.67 | **54.44** |
| shots_within_10s_per_10min | 2 | 2 | **2** |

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
| carrier_episodes_per_10min | 7.67 | 9 | **8.33** |
| controlled_player_episodes_per_10min | 52.67 | 50.33 | **51.50** |
| episodes_per_10min | 103.3 | 103.3 | **103.3** |
| initiated_per_10min | 53 | 50.33 | **51.67** |
| off_ball_episodes_per_10min | 86.67 | 86.67 | **86.67** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 39.65 | 53.33 | **46.49** |
| catches | 2 | 2 | **2** |
| claims_non_save | 1.33 | 1.33 | **1.33** |
| dive.count | 6.33 | 3.33 | **4.83** |
| dive.down_max_ticks | 49.33 | 34.33 | **41.83** |
| dive.down_mean_ticks | 21.43 | 21.10 | **21.27** |
| dive.duration_max_ticks | 75.33 | 55.33 | **65.33** |
| dive.duration_mean_ticks | 30.92 | 34.76 | **32.84** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.67 | 0 | **0.33** |
| dive.in_goal_scored_pct | 11.67 | 0 | **5.83** |
| dive.live_ball_down.airborne_ticks_per_10min | 72.67 | 48.67 | **60.67** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 82.33 | 51.67 | **67** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 9.67 | 13 | **11.33** |
| dive.live_ball_down_ticks | 92 | 64.67 | **78.33** |
| dive.live_ball_down_ticks_per_10min | 92 | 64.67 | **78.33** |
| dive.per_10min | 6.33 | 3.33 | **4.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 61.25 | 68.58 | **64.91** |
| excursion_mean_s | 1.06 | 0.76 | **0.91** |
| excursions_gt1s_per_10min | 1.67 | 2.33 | **2** |
| gathers | 3.33 | 3.33 | **3.33** |
| goals_conceded | 1.67 | 2 | **1.83** |
| goals_conceded_gk_gt3m_off_line | 1.33 | 1 | **1.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.33 | 1.39 | **1.86** |
| hands.hold_mean_s | 1.47 | 0.96 | **1.21** |
| hands.holds | 2.67 | 2.33 | **2.50** |
| line_dist_at_conceded_shot_mean_m | 3.02 | 3.17 | **3.09** |
| line_dist_max_m | 7.71 | 7.89 | **7.80** |
| line_dist_mean_m | 4.33 | 4.40 | **4.36** |
| parries | 3.67 | 1.67 | **2.67** |
| parry_central_rest_pct | 0 | 16.67 | **8.33** |
| pct_outside_6yd | 0.82 | 1.13 | **0.98** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0.33 | **0.33** |
| rush_count | 4.67 | 8.67 | **6.67** |
| rush_per_10min | 4.67 | 8.67 | **6.67** |
| saves | 6 | 3.67 | **4.83** |
| tips_over | 0.33 | 0 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 20.34 | 21.97 | **21.15** |
| attacking.anchor_dist_m.forward | 22.98 | 21.30 | **22.14** |
| attacking.anchor_dist_m.goalkeeper | 2.22 | 2.24 | **2.23** |
| attacking.anchor_dist_m.midfielder | 19.68 | 18.55 | **19.11** |
| attacking.anchor_dist_shape_m.defender | 14.92 | 16.22 | **15.57** |
| attacking.anchor_dist_shape_m.forward | 16.38 | 15.80 | **16.09** |
| attacking.anchor_dist_shape_m.midfielder | 12.15 | 10.76 | **11.45** |
| attacking.bbox_area_m2 | 2081.4 | 2076.1 | **2078.7** |
| attacking.bbox_depth_m | 44.87 | 43.76 | **44.31** |
| attacking.bbox_width_m | 45.59 | 46.09 | **45.84** |
| attacking.length_m | 44.87 | 43.76 | **44.31** |
| attacking.nearest_mate_mean_m | 12.34 | 12.25 | **12.29** |
| attacking.nearest_mate_p10_m | 5.60 | 5.39 | **5.50** |
| attacking.pct_of_open_play | 51.70 | 48.30 | **50** |
| attacking.stretch_m | 20.44 | 20.04 | **20.24** |
| attacking.width_m | 45.59 | 46.09 | **45.84** |
| defending.anchor_dist_m.defender | 17.37 | 20.72 | **19.04** |
| defending.anchor_dist_m.forward | 26.88 | 26.15 | **26.51** |
| defending.anchor_dist_m.goalkeeper | 2.52 | 2.61 | **2.57** |
| defending.anchor_dist_m.midfielder | 18.68 | 19.29 | **18.99** |
| defending.anchor_dist_shape_m.defender | 15.56 | 17.50 | **16.53** |
| defending.anchor_dist_shape_m.forward | 18.13 | 18.69 | **18.41** |
| defending.anchor_dist_shape_m.midfielder | 10.46 | 10.67 | **10.57** |
| defending.bbox_area_m2 | 1518.8 | 1464.6 | **1491.7** |
| defending.bbox_depth_m | 38.98 | 37.26 | **38.12** |
| defending.bbox_width_m | 37.36 | 37.20 | **37.28** |
| defending.length_m | 38.98 | 37.26 | **38.12** |
| defending.line_x_std_m | 5.37 | 5.32 | **5.34** |
| defending.line_x_variance_m2 | 60.38 | 58.16 | **59.27** |
| defending.nearest_mate_mean_m | 10.62 | 10.24 | **10.43** |
| defending.nearest_mate_p10_m | 5.20 | 4.95 | **5.08** |
| defending.pct_of_open_play | 48.30 | 51.70 | **50** |
| defending.pct_outfield_behind_ball | 72.24 | 72.50 | **72.37** |
| defending.stretch_m | 17.00 | 16.47 | **16.74** |
| defending.swarm2_pct | 0.15 | 0.11 | **0.13** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.36 | 37.20 | **37.28** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 9.33 | 10 | **9.67** |
| counterpress_pct | 18.33 | 24.24 | **21.29** |
| forward_recovery_speed_mps_0_5s | 7.29 | 7.05 | **7.17** |
| forward_sprint_share_0_5s | 72.43 | 68.64 | **70.54** |
| forward_sprint_share_0_5s_7mps | 61.07 | 58.02 | **59.54** |
| forwards_staying_high_mean | 1.20 | 1.14 | **1.17** |
| in_shape_at_turnover_pct | 59.63 | 48.21 | **53.92** |
| mid_recovery_speed_mps_0_5s | 6.50 | 6.43 | **6.46** |
| mid_sprint_share_0_5s | 61.25 | 60.09 | **60.67** |
| mid_sprint_share_0_5s_7mps | 49.75 | 48.59 | **49.17** |
| outfield_stamina_end_permille | 938.8 | 937.7 | **938.2** |
| pct_outfield_behind_ball_at_3s | 68.65 | 69.42 | **69.03** |
| pct_outfield_behind_ball_at_6s | 82.35 | 78.89 | **80.62** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 25 | 16.29 | **20.64** |
| time_to_shape_s | 0.72 | 1.22 | **0.97** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 27.78 | 28.41 | **28.09** |
| time_to_shape_static_s | 0.54 | 1.14 | **0.84** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.27 | 15.69 | **16.98** |
| cluster_pct | 5.62 | 5.76 | **5.69** |
| depth_m | 45.61 | 42.63 | **44.12** |
| forward_options_mean | 0.69 | 0.67 | **0.68** |
| nearest_option_dist_m | 13.17 | 13.00 | **13.08** |
| open_options_mean | 3.01 | 3.20 | **3.10** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 76.60 | 70.29 | **73.45** |
| passes_completed_tracked | 99.67 | 86.67 | **93.17** |
| release_pass_completed_pct | 47.22 | 25 | **36.11** |
| releases_per_10min | 3.67 | 1.33 | **2.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 5 | 1.33 | **3.17** |
| ticks_with_le1_option_pct | 25.38 | 24.88 | **25.13** |
| width_m | 45.96 | 46.15 | **46.05** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.59 | 9.62 | **9.60** |
| accel_gt10_pct | 45.48 | 46.17 | **45.82** |
| accel_mean_mps2 | 9.59 | 9.61 | **9.60** |
| class_time_pct.0 | 5.70 | 5.43 | **5.57** |
| class_time_pct.1 | 3.08 | 3.37 | **3.23** |
| class_time_pct.2 | 68.49 | 70.50 | **69.50** |
| class_time_pct.3 | 22.73 | 20.69 | **21.71** |
| dspeed_max_mps_per_tick | 3.94 | 3.87 | **3.91** |
| heading_change_p95_deg_per_tick_gt3mps | 3.18 | 3.22 | **3.20** |
| heading_change_pct.0_10 | 99.67 | 99.67 | **99.67** |
| heading_change_pct.10_45 | 0.32 | 0.32 | **0.32** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 8.83 | 8.98 | **8.91** |
| lateral_accel_mean_mps2 | 6.96 | 7.16 | **7.06** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 93.53 | 86.59 | **90.06** |
| side_flips_by_class.0_share_pct | 26.41 | 23.00 | **24.70** |
| side_flips_by_class.1_per_player_min | 41.76 | 43.50 | **42.63** |
| side_flips_by_class.1_share_pct | 6.42 | 7.16 | **6.79** |
| side_flips_by_class.2_per_player_min | 14.58 | 15.21 | **14.89** |
| side_flips_by_class.2_share_pct | 49.59 | 52.44 | **51.01** |
| side_flips_by_class.3_per_player_min | 15.58 | 17.24 | **16.41** |
| side_flips_by_class.3_share_pct | 17.58 | 17.41 | **17.50** |
| side_flips_cause.desired_per_player_min | 6.05 | 5.73 | **5.89** |
| side_flips_cause.filter_per_player_min | 12.21 | 12.70 | **12.46** |
| side_flips_cause.limiter_per_player_min | 0.97 | 1.07 | **1.02** |
| side_flips_cause.sampler_per_player_min | 0.91 | 0.94 | **0.92** |
| side_flips_per_player_min | 20.14 | 20.44 | **20.29** |
| side_flips_schmitt_per_player_min | 31.16 | 32.16 | **31.66** |
| side_flips_speed_ge3_per_player_min | 23.82 | 23.54 | **23.68** |
| side_flips_speed_lt3_per_player_min | 9.91 | 11.29 | **10.60** |
| speed_oscillation_pct | 3.12 | 3.14 | **3.13** |
| turn_rate_mean_deg_per_s | 86.32 | 87.52 | **86.92** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 2.37 | 2.37 | **2.37** |
| any.stuck_mean_ticks | 27.13 | 27.13 | **27.13** |
| any.stuck_pairs | 9.33 | 9.33 | **9.33** |
| any.ticks_gt1cm_per_min | 6.43 | 6.43 | **6.43** |
| any.ticks_per_min | 31.67 | 31.67 | **31.67** |
| correction_vel_corrected_p50_mps | 0.76 | 0.88 | **0.82** |
| correction_vel_corrected_p99_mps | 10.53 | 9.93 | **10.23** |
| correction_vel_corrected_pct | 0.04 | 0.04 | **0.04** |
| correction_vel_max_mps | 11.02 | 12.77 | **11.90** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.03 | 0.03 | **0.03** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 2.33 | 2.33 | **2.33** |
| opponent.stuck_mean_ticks | 27.13 | 27.13 | **27.13** |
| opponent.stuck_pairs | 9.33 | 9.33 | **9.33** |
| opponent.ticks_gt1cm_per_min | 6.43 | 6.43 | **6.43** |
| opponent.ticks_per_min | 31.63 | 31.63 | **31.63** |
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
| depth.carrier_episode_mean_ticks | 13.72 | 13.72 | **13.72** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 947.7 | 947.7 | **947.7** |
| depth.max_cm | 2.34 | 2.34 | **2.34** |
| depth.mean_cm | 0.61 | 0.61 | **0.61** |
| depth.onset_closing_speed_mean_mps | 3.27 | 3.27 | **3.27** |
| depth.onset_closing_speed_shallow_mean_mps | 3.27 | 3.27 | **3.27** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 37.44 | 38.98 | **38.21** |
| dual_chaser_pct_of_loose | 14.05 | 14.66 | **14.35** |
| dual_chaser_ticks_per_min | 323.4 | 336.7 | **330.1** |
| engagers3_pct_of_carrier_ticks | 0 | 0.09 | **0.04** |
| engagers3_ticks_per_min | 0 | 0.60 | **0.30** |
| mark_steal_per_defender_min | 0.34 | 0.18 | **0.26** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 8.67 | 10.67 | **9.67** |
| headers_clear | 1 | 0.33 | **0.67** |
| headers_pass | 5.67 | 6 | **5.83** |
| headers_shot | 2 | 4.33 | **3.17** |
| jumps_gk | 5 | 3.67 | **4.33** |
| jumps_outfield | 20 | 20 | **20** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 44.31 | 38.12 | 31-46 |
| width_m | 45.84 | 37.28 | 35-48 |
| stretch_m | 20.24 (outside) | 16.74 (outside) | 7-16 |
| nearest_mate_mean_m | 12.29 | 10.43 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.50 | 5.08 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 semi_pro vs semi_pro (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty semi_pro --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `e6de1038473c8b6d` | |
| 2 | `7da4977fe92bb0fa` | |
| 3 | `ebfd4da4799cb9c0` | |

Match meta (mean over seeds): goals_total = 2.33, open_play_minutes = 10, open_play_pct_of_ticks = 95.75, shots_total = 19.33, ticks_simulated = 37605.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0.33 | **0.17** |
| goals | 1.33 | 1 | **1.17** |
| offsides | 0 | 0.67 | **0.33** |
| passes_completed_pct | 81.66 | 82.69 | **82.17** |
| possession_pct | 49.69 | 50.31 | **50** |
| shots | 9 | 10.33 | **9.67** |
| shots_on_target | 4.33 | 3.33 | **3.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 9 | 10.33 | **9.67** |
| goals_per_shot | 0.17 | 0.08 | **0.13** |
| mean_distance_m | 11.47 | 12.46 | **11.96** |
| outside_box_pct | 3.03 | 4.76 | **3.90** |
| penalties | 0 | 0 | **0** |
| per_10min | 9 | 10.33 | **9.67** |
| sot_pct | 54.04 | 31.75 | **42.89** |
| xg | 1.49 | 1.74 | **1.61** |
| xg_per_10min | 1.49 | 1.74 | **1.61** |
| xg_per_shot | 0.17 | 0.17 | **0.17** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 122 | 124.7 | **123.3** |
| clearances_per_10min | 5.67 | 5 | **5.33** |
| completion.ground_pct | 91.20 | 93.04 | **92.12** |
| completion.lofted_pct | 41.79 | 40.40 | **41.09** |
| completion.switch_pct | 0 | 50 | **25** |
| completion.through_pct | 86.60 | 88.59 | **87.60** |
| completion_pct | 76.56 | 78.42 | **77.49** |
| forward_share_pct | 67.69 | 65.61 | **66.65** |
| ground_share_pct | 41.36 | 35.76 | **38.56** |
| intercepted_pct | 19.07 | 17.80 | **18.44** |
| lofted_share_pct | 26.81 | 24.18 | **25.50** |
| mean_length_m | 17.02 | 16.55 | **16.79** |
| restart_passes_per_10min | 11.33 | 11 | **11.17** |
| switch_share_pct | 1.09 | 1.04 | **1.07** |
| through_share_pct | 31.83 | 40.06 | **35.94** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 19 | 18 | **18.50** |
| interceptions_per_10min | 22.33 | 23.33 | **22.83** |
| tackle_attempts_per_10min | 8 | 10.67 | **9.33** |
| tackle_success_pct | 50.34 | 36.26 | **43.30** |
| tackles_won_per_10min | 4 | 4.33 | **4.17** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.43 | 0.46 | **0.44** |
| closing_down_median_s | 0.05 | 0.09 | **0.07** |
| closing_down_unpressed_pct | 60.23 | 62.75 | **61.49** |
| pressure_share_pct | 23.74 | 24.34 | **24.04** |
| receptions_per_10min | 139 | 134.3 | **136.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 12.04 | 2.22 | **7.13** |
| goals_within_10s_per_10min | 0.67 | 0.33 | **0.50** |
| high_turnovers_won_per_10min | 4.67 | 9.67 | **7.17** |
| shot_pct_of_high_turnovers | 20.37 | 35.28 | **27.82** |
| shots_within_10s_per_10min | 1 | 3.33 | **2.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0 | **0.17** |
| fouls | 0 | 0.33 | **0.17** |
| fouls.challenge_per_10min | 0 | 0.33 | **0.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0 | 0.33 | **0.17** |
| fouls_per_yellow | NaN | 1 | **1** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0.33 | **0.17** |
| yellow_cards_per_10min | 0 | 0.33 | **0.17** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 10.67 | 14 | **12.33** |
| controlled_player_episodes_per_10min | 64 | 62.33 | **63.17** |
| episodes_per_10min | 120 | 120 | **120** |
| initiated_per_10min | 57 | 63 | **60** |
| off_ball_episodes_per_10min | 95.33 | 95.33 | **95.33** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 48.89 | 43.65 | **46.27** |
| catches | 2 | 1.33 | **1.67** |
| claims_non_save | 0.33 | 0.67 | **0.50** |
| dive.count | 4.33 | 5.33 | **4.83** |
| dive.down_max_ticks | 35 | 40.67 | **37.83** |
| dive.down_mean_ticks | 21.17 | 23.20 | **22.18** |
| dive.duration_max_ticks | 47 | 57.67 | **52.33** |
| dive.duration_mean_ticks | 29.67 | 31.77 | **30.72** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 15 | 17.86 | **16.43** |
| dive.live_ball_down.airborne_ticks_per_10min | 46 | 57.67 | **51.83** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 49.67 | 58.67 | **54.17** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 6 | 2.67 | **4.33** |
| dive.live_ball_down_ticks | 55.67 | 61.33 | **58.50** |
| dive.live_ball_down_ticks_per_10min | 55.67 | 61.33 | **58.50** |
| dive.per_10min | 4.33 | 5.33 | **4.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 64.97 | 59.38 | **62.17** |
| excursion_mean_s | 1.34 | 1.12 | **1.23** |
| excursions_gt1s_per_10min | 2 | 2.67 | **2.33** |
| gathers | 2.33 | 2 | **2.17** |
| goals_conceded | 1 | 1.33 | **1.17** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 1 | **0.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.47 | 1.54 | **1.50** |
| hands.hold_mean_s | 1.15 | 1.39 | **1.27** |
| hands.holds | 2 | 2 | **2** |
| line_dist_at_conceded_shot_mean_m | 3.15 | 2.78 | **2.97** |
| line_dist_max_m | 7.80 | 8.02 | **7.91** |
| line_dist_mean_m | 4.38 | 4.49 | **4.44** |
| parries | 2.33 | 2.33 | **2.33** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.95 | 0.92 | **0.93** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 5 | 5.33 | **5.17** |
| rush_per_10min | 5 | 5.33 | **5.17** |
| saves | 4.33 | 4 | **4.17** |
| tips_over | 0 | 0.33 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 20.93 | 22.47 | **21.70** |
| attacking.anchor_dist_m.forward | 23.58 | 22.52 | **23.05** |
| attacking.anchor_dist_m.goalkeeper | 2.20 | 2.25 | **2.22** |
| attacking.anchor_dist_m.midfielder | 19.24 | 18.15 | **18.69** |
| attacking.anchor_dist_shape_m.defender | 16.90 | 15.69 | **16.30** |
| attacking.anchor_dist_shape_m.forward | 16.56 | 17.71 | **17.14** |
| attacking.anchor_dist_shape_m.midfielder | 12.15 | 10.71 | **11.43** |
| attacking.bbox_area_m2 | 1957.0 | 2046.0 | **2001.5** |
| attacking.bbox_depth_m | 43.01 | 43.07 | **43.04** |
| attacking.bbox_width_m | 44.39 | 46.22 | **45.31** |
| attacking.length_m | 43.01 | 43.07 | **43.04** |
| attacking.nearest_mate_mean_m | 11.91 | 12.20 | **12.05** |
| attacking.nearest_mate_p10_m | 5.39 | 5.73 | **5.56** |
| attacking.pct_of_open_play | 51.26 | 48.74 | **50** |
| attacking.stretch_m | 19.61 | 20.01 | **19.81** |
| attacking.width_m | 44.39 | 46.22 | **45.31** |
| defending.anchor_dist_m.defender | 18.80 | 20.36 | **19.58** |
| defending.anchor_dist_m.forward | 28.37 | 25.86 | **27.12** |
| defending.anchor_dist_m.goalkeeper | 2.54 | 2.52 | **2.53** |
| defending.anchor_dist_m.midfielder | 19.92 | 18.44 | **19.18** |
| defending.anchor_dist_shape_m.defender | 17.70 | 16.63 | **17.16** |
| defending.anchor_dist_shape_m.forward | 18.86 | 18.43 | **18.64** |
| defending.anchor_dist_shape_m.midfielder | 11.71 | 10.16 | **10.94** |
| defending.bbox_area_m2 | 1475.4 | 1553.8 | **1514.6** |
| defending.bbox_depth_m | 37.71 | 38.40 | **38.06** |
| defending.bbox_width_m | 37.52 | 38.50 | **38.01** |
| defending.length_m | 37.71 | 38.40 | **38.06** |
| defending.line_x_std_m | 5.41 | 5.88 | **5.65** |
| defending.line_x_variance_m2 | 59.73 | 62.60 | **61.16** |
| defending.nearest_mate_mean_m | 10.31 | 10.58 | **10.44** |
| defending.nearest_mate_p10_m | 5.08 | 5.04 | **5.06** |
| defending.pct_of_open_play | 48.74 | 51.26 | **50** |
| defending.pct_outfield_behind_ball | 68.04 | 69.18 | **68.61** |
| defending.stretch_m | 16.61 | 17.00 | **16.80** |
| defending.swarm2_pct | 0.17 | 0.20 | **0.18** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.52 | 38.50 | **38.01** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 17.67 | 15 | **16.33** |
| counterpress_pct | 32.03 | 46.80 | **39.41** |
| forward_recovery_speed_mps_0_5s | 7.05 | 7.19 | **7.12** |
| forward_sprint_share_0_5s | 69.20 | 70.06 | **69.63** |
| forward_sprint_share_0_5s_7mps | 57.82 | 59.85 | **58.83** |
| forwards_staying_high_mean | 1.99 | 1.25 | **1.62** |
| in_shape_at_turnover_pct | 45.97 | 63.11 | **54.54** |
| mid_recovery_speed_mps_0_5s | 6.51 | 6.50 | **6.50** |
| mid_sprint_share_0_5s | 61.29 | 61.15 | **61.22** |
| mid_sprint_share_0_5s_7mps | 48.82 | 50.58 | **49.70** |
| outfield_stamina_end_permille | 897.9 | 893.0 | **895.5** |
| pct_outfield_behind_ball_at_3s | 61.69 | 73.97 | **67.83** |
| pct_outfield_behind_ball_at_6s | 63.88 | 81.11 | **72.50** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 14.81 | 8.44 | **11.63** |
| time_to_shape_s | 1.53 | 1.20 | **1.37** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 40.61 | 16.88 | **28.75** |
| time_to_shape_static_s | 1.39 | 1.07 | **1.23** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.01 | 18.64 | **18.32** |
| cluster_pct | 6.55 | 3.90 | **5.22** |
| depth_m | 42.46 | 41.41 | **41.93** |
| forward_options_mean | 0.63 | 0.52 | **0.57** |
| nearest_option_dist_m | 13.64 | 13.14 | **13.39** |
| open_options_mean | 3.34 | 3.14 | **3.24** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 74.14 | 63.27 | **68.71** |
| passes_completed_tracked | 94 | 97 | **95.50** |
| release_pass_completed_pct | 25 | 41.67 | **33.33** |
| releases_per_10min | 1 | 3.33 | **2.17** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 3 | 2.33 | **2.67** |
| ticks_with_le1_option_pct | 26.39 | 25.13 | **25.76** |
| width_m | 43.76 | 45.68 | **44.72** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.55 | 9.37 | **9.46** |
| accel_gt10_pct | 45.53 | 44.47 | **45.00** |
| accel_mean_mps2 | 9.54 | 9.36 | **9.45** |
| class_time_pct.0 | 5.90 | 5.83 | **5.86** |
| class_time_pct.1 | 3.04 | 3.04 | **3.04** |
| class_time_pct.2 | 71.83 | 72.05 | **71.94** |
| class_time_pct.3 | 19.23 | 19.08 | **19.16** |
| dspeed_max_mps_per_tick | 4.05 | 3.97 | **4.01** |
| heading_change_p95_deg_per_tick_gt3mps | 3.11 | 3.13 | **3.12** |
| heading_change_pct.0_10 | 99.71 | 99.74 | **99.72** |
| heading_change_pct.10_45 | 0.28 | 0.25 | **0.26** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 9.43 | 9.12 | **9.27** |
| lateral_accel_mean_mps2 | 6.95 | 6.90 | **6.93** |
| reversals_per_player_min | 0.00 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 94.25 | 101.3 | **97.76** |
| side_flips_by_class.0_share_pct | 25.86 | 27.65 | **26.76** |
| side_flips_by_class.1_per_player_min | 50.39 | 46.39 | **48.39** |
| side_flips_by_class.1_share_pct | 7.17 | 6.57 | **6.87** |
| side_flips_by_class.2_per_player_min | 15.77 | 15.09 | **15.43** |
| side_flips_by_class.2_share_pct | 52.90 | 50.95 | **51.92** |
| side_flips_by_class.3_per_player_min | 15.74 | 16.62 | **16.18** |
| side_flips_by_class.3_share_pct | 14.06 | 14.83 | **14.45** |
| side_flips_cause.desired_per_player_min | 6.47 | 6.71 | **6.59** |
| side_flips_cause.filter_per_player_min | 12.86 | 12.59 | **12.73** |
| side_flips_cause.limiter_per_player_min | 1.26 | 1.22 | **1.24** |
| side_flips_cause.sampler_per_player_min | 0.83 | 0.83 | **0.83** |
| side_flips_per_player_min | 21.43 | 21.34 | **21.39** |
| side_flips_schmitt_per_player_min | 32.88 | 32.42 | **32.65** |
| side_flips_speed_ge3_per_player_min | 24.40 | 24.38 | **24.39** |
| side_flips_speed_lt3_per_player_min | 10.73 | 10.28 | **10.51** |
| speed_oscillation_pct | 3.13 | 3.11 | **3.12** |
| turn_rate_mean_deg_per_s | 81.67 | 80.39 | **81.03** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 2.83 | 2.83 | **2.83** |
| any.stuck_mean_ticks | 23.36 | 23.36 | **23.36** |
| any.stuck_pairs | 10.67 | 10.67 | **10.67** |
| any.ticks_gt1cm_per_min | 6.53 | 6.53 | **6.53** |
| any.ticks_per_min | 31.80 | 31.80 | **31.80** |
| correction_vel_corrected_p50_mps | 0.75 | 0.53 | **0.64** |
| correction_vel_corrected_p99_mps | 10.51 | 9.36 | **9.94** |
| correction_vel_corrected_pct | 0.05 | 0.04 | **0.05** |
| correction_vel_max_mps | 13.37 | 10.85 | **12.11** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.04 | 0.03 | **0.04** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 2.83 | 2.83 | **2.83** |
| opponent.stuck_mean_ticks | 23.36 | 23.36 | **23.36** |
| opponent.stuck_pairs | 10.67 | 10.67 | **10.67** |
| opponent.ticks_gt1cm_per_min | 6.53 | 6.53 | **6.53** |
| opponent.ticks_per_min | 31.80 | 31.80 | **31.80** |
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
| depth.carrier_episode_mean_ticks | 11.74 | 11.74 | **11.74** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 1139.7 | 1139.7 | **1139.7** |
| depth.max_cm | 1.99 | 1.99 | **1.99** |
| depth.mean_cm | 0.61 | 0.61 | **0.61** |
| depth.onset_closing_speed_mean_mps | 2.36 | 2.36 | **2.36** |
| depth.onset_closing_speed_shallow_mean_mps | 2.36 | 2.36 | **2.36** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 42.58 | 43.52 | **43.05** |
| dual_chaser_pct_of_loose | 14.44 | 13.17 | **13.81** |
| dual_chaser_ticks_per_min | 322.9 | 294.9 | **308.9** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.16 | 0.20 | **0.18** |
| max_simultaneous_chasers | 4 | 3.67 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 13.33 | 13.33 | **13.33** |
| headers_clear | 0.33 | 0 | **0.17** |
| headers_pass | 10.67 | 10.33 | **10.50** |
| headers_shot | 2.33 | 3 | **2.67** |
| jumps_gk | 3.67 | 4.67 | **4.17** |
| jumps_outfield | 25.67 | 28.33 | **27** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 43.04 | 38.06 | 31-46 |
| width_m | 45.31 | 38.01 | 35-48 |
| stretch_m | 19.81 (outside) | 16.80 (outside) | 7-16 |
| nearest_mate_mean_m | 12.05 | 10.44 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.56 | 5.06 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 professional vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `4c44027b0343d457` | |
| 2 | `553f085eb8c1a6db` | |
| 3 | `9e2d4509cd3b8fec` | |

Match meta (mean over seeds): goals_total = 1.33, open_play_minutes = 10, open_play_pct_of_ticks = 97.27, shots_total = 11, ticks_simulated = 37012

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 0 | 1.33 | **0.67** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 81.97 | 82.46 | **82.22** |
| possession_pct | 50.92 | 49.08 | **50** |
| shots | 5 | 6 | **5.50** |
| shots_on_target | 2 | 2.67 | **2.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5 | 6 | **5.50** |
| goals_per_shot | 0 | 0.22 | **0.11** |
| mean_distance_m | 12.95 | 11.57 | **12.26** |
| outside_box_pct | 11.11 | 0 | **5.56** |
| penalties | 0 | 0 | **0** |
| per_10min | 5 | 6 | **5.50** |
| sot_pct | 43.89 | 48.61 | **46.25** |
| xg | 0.74 | 1.08 | **0.91** |
| xg_per_10min | 0.74 | 1.08 | **0.91** |
| xg_per_shot | 0.15 | 0.17 | **0.16** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 155.7 | 138 | **146.8** |
| clearances_per_10min | 4.33 | 6.33 | **5.33** |
| completion.ground_pct | 89.82 | 93.09 | **91.46** |
| completion.lofted_pct | 39.61 | 36.60 | **38.11** |
| completion.switch_pct | 66.67 | 50 | **58.33** |
| completion.through_pct | 91.81 | 90.86 | **91.34** |
| completion_pct | 78.28 | 78.70 | **78.49** |
| forward_share_pct | 59.48 | 62.61 | **61.04** |
| ground_share_pct | 40.07 | 38.99 | **39.53** |
| intercepted_pct | 17.06 | 18.65 | **17.85** |
| lofted_share_pct | 24.29 | 23.84 | **24.07** |
| mean_length_m | 15.77 | 16.73 | **16.25** |
| restart_passes_per_10min | 8.33 | 6.67 | **7.50** |
| switch_share_pct | 0.82 | 1.45 | **1.14** |
| through_share_pct | 35.63 | 37.16 | **36.40** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 18.33 | 23 | **20.67** |
| interceptions_per_10min | 25.67 | 26.33 | **26** |
| tackle_attempts_per_10min | 14 | 14.67 | **14.33** |
| tackle_success_pct | 66.51 | 62.31 | **64.41** |
| tackles_won_per_10min | 9.33 | 9 | **9.17** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.34 | **0.33** |
| closing_down_median_s | 0.01 | 0.04 | **0.02** |
| closing_down_unpressed_pct | 62.39 | 60.46 | **61.42** |
| pressure_share_pct | 22.25 | 21.33 | **21.79** |
| receptions_per_10min | 155 | 166.7 | **160.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 7.54 | **3.77** |
| goals_within_10s_per_10min | 0 | 0.67 | **0.33** |
| high_turnovers_won_per_10min | 5.67 | 9 | **7.33** |
| shot_pct_of_high_turnovers | 32.59 | 35.71 | **34.15** |
| shots_within_10s_per_10min | 1.33 | 3.33 | **2.33** |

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
| carrier_episodes_per_10min | 14.67 | 11 | **12.83** |
| controlled_player_episodes_per_10min | 60 | 62.33 | **61.17** |
| episodes_per_10min | 115.7 | 115.7 | **115.7** |
| initiated_per_10min | 50.67 | 65 | **57.83** |
| off_ball_episodes_per_10min | 90 | 90 | **90** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 50 | 50 | **50** |
| catches | 1.33 | 1 | **1.17** |
| claims_non_save | 0.33 | 1 | **0.67** |
| dive.count | 3 | 2.67 | **2.83** |
| dive.down_max_ticks | 51.67 | 39.67 | **45.67** |
| dive.down_mean_ticks | 31.44 | 24.72 | **28.08** |
| dive.duration_max_ticks | 75 | 54 | **64.50** |
| dive.duration_mean_ticks | 44.61 | 35.56 | **40.08** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.67 | 0.33 | **0.50** |
| dive.in_goal_scored_pct | 44.44 | 0 | **22.22** |
| dive.live_ball_down.airborne_ticks_per_10min | 38.67 | 32.67 | **35.67** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 40 | 42 | **41** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 1.33 | 0.33 | **0.83** |
| dive.live_ball_down_ticks | 41.33 | 42.33 | **41.83** |
| dive.live_ball_down_ticks_per_10min | 41.33 | 42.33 | **41.83** |
| dive.per_10min | 3 | 2.67 | **2.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 92.50 | 67.11 | **79.81** |
| excursion_mean_s | 0.97 | 0.93 | **0.95** |
| excursions_gt1s_per_10min | 1.67 | 0.67 | **1.17** |
| gathers | 1.67 | 2 | **1.83** |
| goals_conceded | 1.33 | 0 | **0.67** |
| goals_conceded_gk_gt3m_off_line | 1 | 0 | **0.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.10 | 1.56 | **1.33** |
| hands.hold_mean_s | 1.09 | 1.28 | **1.18** |
| hands.holds | 1.33 | 2 | **1.67** |
| line_dist_at_conceded_shot_mean_m | 3.84 | 0 | **1.92** |
| line_dist_max_m | 8.66 | 7.40 | **8.03** |
| line_dist_mean_m | 4.50 | 4.53 | **4.51** |
| parries | 1 | 0.67 | **0.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.73 | 0.66 | **0.69** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 4.67 | 4.33 | **4.50** |
| rush_per_10min | 4.67 | 4.33 | **4.50** |
| saves | 2.33 | 2.33 | **2.33** |
| tips_over | 0 | 0.67 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.67 | 21.47 | **20.57** |
| attacking.anchor_dist_m.forward | 25.83 | 23.50 | **24.66** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.25 | **2.24** |
| attacking.anchor_dist_m.midfielder | 16.69 | 16.95 | **16.82** |
| attacking.anchor_dist_shape_m.defender | 15.42 | 16.01 | **15.72** |
| attacking.anchor_dist_shape_m.forward | 19.90 | 18.49 | **19.20** |
| attacking.anchor_dist_shape_m.midfielder | 9.82 | 10.14 | **9.98** |
| attacking.bbox_area_m2 | 1861.0 | 1935.5 | **1898.3** |
| attacking.bbox_depth_m | 41.24 | 41.09 | **41.17** |
| attacking.bbox_width_m | 44.03 | 45.85 | **44.94** |
| attacking.length_m | 41.24 | 41.09 | **41.17** |
| attacking.nearest_mate_mean_m | 11.64 | 11.89 | **11.77** |
| attacking.nearest_mate_p10_m | 5.33 | 5.41 | **5.37** |
| attacking.pct_of_open_play | 50.66 | 49.34 | **50** |
| attacking.stretch_m | 19.09 | 19.45 | **19.27** |
| attacking.width_m | 44.03 | 45.85 | **44.94** |
| defending.anchor_dist_m.defender | 18.30 | 19.42 | **18.86** |
| defending.anchor_dist_m.forward | 29.00 | 27.09 | **28.04** |
| defending.anchor_dist_m.goalkeeper | 2.52 | 2.48 | **2.50** |
| defending.anchor_dist_m.midfielder | 17.90 | 18.04 | **17.97** |
| defending.anchor_dist_shape_m.defender | 16.78 | 16.82 | **16.80** |
| defending.anchor_dist_shape_m.forward | 20.93 | 19.74 | **20.33** |
| defending.anchor_dist_shape_m.midfielder | 10.17 | 10.35 | **10.26** |
| defending.bbox_area_m2 | 1459.7 | 1426.8 | **1443.2** |
| defending.bbox_depth_m | 37.25 | 35.97 | **36.61** |
| defending.bbox_width_m | 37.55 | 37.69 | **37.62** |
| defending.length_m | 37.25 | 35.97 | **36.61** |
| defending.line_x_std_m | 5.74 | 5.35 | **5.55** |
| defending.line_x_variance_m2 | 61.60 | 52.81 | **57.20** |
| defending.nearest_mate_mean_m | 10.25 | 9.99 | **10.12** |
| defending.nearest_mate_p10_m | 5.17 | 4.77 | **4.97** |
| defending.pct_of_open_play | 49.34 | 50.66 | **50** |
| defending.pct_outfield_behind_ball | 69.19 | 71.02 | **70.10** |
| defending.stretch_m | 16.55 | 16.29 | **16.42** |
| defending.swarm2_pct | 0.10 | 0.41 | **0.26** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.55 | 37.69 | **37.62** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 23.33 | 18.33 | **20.83** |
| counterpress_pct | 44.42 | 50.97 | **47.70** |
| forward_recovery_speed_mps_0_5s | 7.02 | 7.08 | **7.05** |
| forward_sprint_share_0_5s | 67.85 | 69.55 | **68.70** |
| forward_sprint_share_0_5s_7mps | 57.16 | 57.51 | **57.33** |
| forwards_staying_high_mean | 1.60 | 1.37 | **1.49** |
| in_shape_at_turnover_pct | 61.37 | 62.88 | **62.13** |
| mid_recovery_speed_mps_0_5s | 6.58 | 6.61 | **6.60** |
| mid_sprint_share_0_5s | 63.29 | 61.95 | **62.62** |
| mid_sprint_share_0_5s_7mps | 51.70 | 49.27 | **50.48** |
| outfield_stamina_end_permille | 900.9 | 903.9 | **902.4** |
| pct_outfield_behind_ball_at_3s | 66.64 | 68.44 | **67.54** |
| pct_outfield_behind_ball_at_6s | 67.89 | 78.10 | **72.99** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 7.04 | 1.85 | **4.44** |
| time_to_shape_s | 1.21 | 1.26 | **1.23** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 25.46 | 14.62 | **20.04** |
| time_to_shape_static_s | 1.07 | 1.10 | **1.08** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 17.27 | 16.50 | **16.89** |
| cluster_pct | 6.35 | 5.72 | **6.03** |
| depth_m | 40.26 | 39.75 | **40.01** |
| forward_options_mean | 0.55 | 0.54 | **0.55** |
| nearest_option_dist_m | 13.10 | 13.32 | **13.21** |
| open_options_mean | 3.49 | 3.26 | **3.37** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 71.71 | 70.32 | **71.01** |
| passes_completed_tracked | 121.3 | 109.3 | **115.3** |
| release_pass_completed_pct | 60 | 49.29 | **54.64** |
| releases_per_10min | 3.33 | 5.33 | **4.33** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 2.33 | 1 | **1.67** |
| ticks_with_le1_option_pct | 21.09 | 21.89 | **21.49** |
| width_m | 43.83 | 45.22 | **44.53** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.64 | 9.64 | **9.64** |
| accel_gt10_pct | 46.33 | 46.39 | **46.36** |
| accel_mean_mps2 | 9.61 | 9.61 | **9.61** |
| class_time_pct.0 | 6.24 | 6.04 | **6.14** |
| class_time_pct.1 | 2.83 | 3.01 | **2.92** |
| class_time_pct.2 | 70.63 | 71.93 | **71.28** |
| class_time_pct.3 | 20.30 | 19.02 | **19.66** |
| dspeed_max_mps_per_tick | 4.16 | 4.07 | **4.12** |
| heading_change_p95_deg_per_tick_gt3mps | 3.12 | 3.13 | **3.12** |
| heading_change_pct.0_10 | 99.72 | 99.72 | **99.72** |
| heading_change_pct.10_45 | 0.27 | 0.27 | **0.27** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 10.23 | 9.92 | **10.07** |
| lateral_accel_mean_mps2 | 7.06 | 7.17 | **7.11** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 102.3 | 101.6 | **101.9** |
| side_flips_by_class.0_share_pct | 27.44 | 26.88 | **27.16** |
| side_flips_by_class.1_per_player_min | 49.47 | 50.10 | **49.78** |
| side_flips_by_class.1_share_pct | 5.98 | 6.65 | **6.32** |
| side_flips_by_class.2_per_player_min | 16.52 | 16.00 | **16.26** |
| side_flips_by_class.2_share_pct | 50.18 | 50.54 | **50.36** |
| side_flips_by_class.3_per_player_min | 18.79 | 19.07 | **18.93** |
| side_flips_by_class.3_share_pct | 16.40 | 15.93 | **16.16** |
| side_flips_cause.desired_per_player_min | 7.32 | 7.17 | **7.25** |
| side_flips_cause.filter_per_player_min | 13.87 | 13.62 | **13.75** |
| side_flips_cause.limiter_per_player_min | 1.09 | 1.05 | **1.07** |
| side_flips_cause.sampler_per_player_min | 0.97 | 0.93 | **0.95** |
| side_flips_per_player_min | 23.25 | 22.78 | **23.01** |
| side_flips_schmitt_per_player_min | 35.12 | 34.11 | **34.62** |
| side_flips_speed_ge3_per_player_min | 26.24 | 25.92 | **26.08** |
| side_flips_speed_lt3_per_player_min | 12.15 | 11.01 | **11.58** |
| speed_oscillation_pct | 3.25 | 3.23 | **3.24** |
| turn_rate_mean_deg_per_s | 82.83 | 82.88 | **82.85** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 1.67 | 1.67 | **1.67** |
| any.stuck_mean_ticks | 22.09 | 22.09 | **22.09** |
| any.stuck_pairs | 7 | 7 | **7** |
| any.ticks_gt1cm_per_min | 4.93 | 4.93 | **4.93** |
| any.ticks_per_min | 19.77 | 19.77 | **19.77** |
| correction_vel_corrected_p50_mps | 0.52 | 0.55 | **0.54** |
| correction_vel_corrected_p99_mps | 13.16 | 12.96 | **13.06** |
| correction_vel_corrected_pct | 0.04 | 0.05 | **0.04** |
| correction_vel_max_mps | 13.62 | 13.89 | **13.75** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.03 | 0.03 | **0.03** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 1.67 | 1.67 | **1.67** |
| opponent.stuck_mean_ticks | 22.09 | 22.09 | **22.09** |
| opponent.stuck_pairs | 7 | 7 | **7** |
| opponent.ticks_gt1cm_per_min | 4.93 | 4.93 | **4.93** |
| opponent.ticks_per_min | 19.77 | 19.77 | **19.77** |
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
| depth.carrier_episode_mean_ticks | 12.23 | 12.23 | **12.23** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 759.3 | 759.3 | **759.3** |
| depth.max_cm | 1.72 | 1.72 | **1.72** |
| depth.mean_cm | 0.68 | 0.68 | **0.68** |
| depth.onset_closing_speed_mean_mps | 1.86 | 1.86 | **1.86** |
| depth.onset_closing_speed_shallow_mean_mps | 1.86 | 1.86 | **1.86** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 42.24 | 42.83 | **42.53** |
| dual_chaser_pct_of_loose | 14.85 | 14.76 | **14.80** |
| dual_chaser_ticks_per_min | 350.3 | 348.5 | **349.4** |
| engagers3_pct_of_carrier_ticks | 0 | 0.02 | **0.01** |
| engagers3_ticks_per_min | 0 | 0.13 | **0.07** |
| mark_steal_per_defender_min | 0.14 | 0.29 | **0.21** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 15.33 | 15 | **15.17** |
| headers_clear | 1 | 0.33 | **0.67** |
| headers_pass | 12.33 | 13.67 | **13** |
| headers_shot | 2 | 1 | **1.50** |
| jumps_gk | 1.33 | 2.33 | **1.83** |
| jumps_outfield | 35 | 31.67 | **33.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.17 | 36.61 | 31-46 |
| width_m | 44.94 | 37.62 | 35-48 |
| stretch_m | 19.27 (outside) | 16.42 (outside) | 7-16 |
| nearest_mate_mean_m | 11.77 | 10.12 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.37 | 4.97 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 world_class vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `70bd126bc2d320f9` | |
| 2 | `3599eac7dfe4e71e` | |
| 3 | `60924685e78f676c` | |

Match meta (mean over seeds): goals_total = 1, open_play_minutes = 10, open_play_pct_of_ticks = 96.62, shots_total = 9.67, ticks_simulated = 37261.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0.33 | **0.17** |
| goals | 0.33 | 0.67 | **0.50** |
| offsides | 0 | 0.67 | **0.33** |
| passes_completed_pct | 79.82 | 78.29 | **79.06** |
| possession_pct | 49.91 | 50.09 | **50** |
| shots | 3.33 | 6.33 | **4.83** |
| shots_on_target | 1.67 | 3 | **2.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 3.33 | 6.33 | **4.83** |
| goals_per_shot | 0.06 | 0.07 | **0.07** |
| mean_distance_m | 13.85 | 12.00 | **12.93** |
| outside_box_pct | 0 | 11.67 | **5.83** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 3.33 | 6.33 | **4.83** |
| sot_pct | 61.11 | 32.50 | **46.81** |
| xg | 0.62 | 1.23 | **0.93** |
| xg_per_10min | 0.62 | 1.23 | **0.93** |
| xg_per_shot | 0.16 | 0.19 | **0.17** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 156 | 153.3 | **154.7** |
| clearances_per_10min | 3.67 | 1.33 | **2.50** |
| completion.ground_pct | 88.99 | 85.16 | **87.08** |
| completion.lofted_pct | 35.57 | 36.47 | **36.02** |
| completion.switch_pct | 66.67 | 66.67 | **66.67** |
| completion.through_pct | 94.32 | 93.55 | **93.94** |
| completion_pct | 77.01 | 76.04 | **76.53** |
| forward_share_pct | 59.94 | 64.02 | **61.98** |
| ground_share_pct | 43.16 | 43.88 | **43.52** |
| intercepted_pct | 17.41 | 16.00 | **16.70** |
| lofted_share_pct | 25.74 | 24.29 | **25.01** |
| mean_length_m | 16.60 | 16.32 | **16.46** |
| restart_passes_per_10min | 14.67 | 9.33 | **12** |
| switch_share_pct | 1.03 | 0.66 | **0.84** |
| through_share_pct | 31.10 | 31.83 | **31.46** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 20.67 | 21 | **20.83** |
| interceptions_per_10min | 24.67 | 27 | **25.83** |
| tackle_attempts_per_10min | 12.67 | 16.33 | **14.50** |
| tackle_success_pct | 76.24 | 77.83 | **77.04** |
| tackles_won_per_10min | 9.67 | 13 | **11.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.31 | 0.37 | **0.34** |
| closing_down_median_s | 0.03 | 0.05 | **0.04** |
| closing_down_unpressed_pct | 60.81 | 64.08 | **62.45** |
| pressure_share_pct | 20.15 | 20.09 | **20.12** |
| receptions_per_10min | 165.7 | 170.7 | **168.2** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 3.70 | **1.85** |
| goals_within_10s_per_10min | 0 | 0.33 | **0.17** |
| high_turnovers_won_per_10min | 9 | 9.33 | **9.17** |
| shot_pct_of_high_turnovers | 16.19 | 16.67 | **16.43** |
| shots_within_10s_per_10min | 1.33 | 2.33 | **1.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0 | **0** |
| fouls | 0 | 0.33 | **0.17** |
| fouls.challenge_per_10min | 0 | 0.33 | **0.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0 | 0.33 | **0.17** |
| penalties_awarded | 0.33 | 0 | **0.17** |
| penalties_conceded | 0 | 0.33 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 9 | 11 | **10** |
| controlled_player_episodes_per_10min | 60 | 59.67 | **59.83** |
| episodes_per_10min | 116.3 | 116.3 | **116.3** |
| initiated_per_10min | 57 | 59.33 | **58.17** |
| off_ball_episodes_per_10min | 96.33 | 96.33 | **96.33** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 50 | 83.33 | **66.67** |
| catches | 1.33 | 1.67 | **1.50** |
| claims_non_save | 0.33 | 0 | **0.17** |
| dive.count | 2.67 | 1.67 | **2.17** |
| dive.down_max_ticks | 43.33 | 46 | **44.67** |
| dive.down_mean_ticks | 27.69 | 41.22 | **34.46** |
| dive.duration_max_ticks | 65 | 69 | **67** |
| dive.duration_mean_ticks | 47.08 | 67.11 | **57.10** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0.33 | **0.33** |
| dive.in_goal_scored_pct | 0 | 11.11 | **5.56** |
| dive.live_ball_down.airborne_ticks_per_10min | 21 | 24 | **22.50** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 26.33 | 24 | **25.17** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 8.67 | 0 | **4.33** |
| dive.live_ball_down_ticks | 35 | 24 | **29.50** |
| dive.live_ball_down_ticks_per_10min | 35 | 24 | **29.50** |
| dive.per_10min | 2.67 | 1.67 | **2.17** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 96.64 | 133.1 | **114.9** |
| excursion_mean_s | 0.99 | 0.92 | **0.95** |
| excursions_gt1s_per_10min | 2 | 1.33 | **1.67** |
| gathers | 1.67 | 1.67 | **1.67** |
| goals_conceded | 0.67 | 0.33 | **0.50** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 0.33 | **0.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.45 | 1.60 | **1.52** |
| hands.hold_mean_s | 1.85 | 1.21 | **1.53** |
| hands.holds | 1.33 | 1.67 | **1.50** |
| line_dist_at_conceded_shot_mean_m | 1.60 | 1.93 | **1.77** |
| line_dist_max_m | 8.20 | 7.28 | **7.74** |
| line_dist_mean_m | 4.45 | 4.49 | **4.47** |
| parries | 1.67 | 0.33 | **1** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.84 | 0.62 | **0.73** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 4.67 | 4 | **4.33** |
| rush_per_10min | 4.67 | 4 | **4.33** |
| saves | 3 | 2 | **2.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.40 | 22.00 | **20.20** |
| attacking.anchor_dist_m.forward | 24.50 | 22.16 | **23.33** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.24 | **2.24** |
| attacking.anchor_dist_m.midfielder | 17.84 | 18.32 | **18.08** |
| attacking.anchor_dist_shape_m.defender | 14.56 | 16.93 | **15.75** |
| attacking.anchor_dist_shape_m.forward | 18.95 | 17.57 | **18.26** |
| attacking.anchor_dist_shape_m.midfielder | 11.87 | 12.45 | **12.16** |
| attacking.bbox_area_m2 | 1919.7 | 1947.2 | **1933.5** |
| attacking.bbox_depth_m | 42.06 | 41.04 | **41.55** |
| attacking.bbox_width_m | 44.78 | 46.26 | **45.52** |
| attacking.length_m | 42.06 | 41.04 | **41.55** |
| attacking.nearest_mate_mean_m | 11.77 | 11.85 | **11.81** |
| attacking.nearest_mate_p10_m | 5.25 | 5.42 | **5.33** |
| attacking.pct_of_open_play | 50.71 | 49.29 | **50** |
| attacking.stretch_m | 19.45 | 19.49 | **19.47** |
| attacking.width_m | 44.78 | 46.26 | **45.52** |
| defending.anchor_dist_m.defender | 17.47 | 20.90 | **19.18** |
| defending.anchor_dist_m.forward | 28.77 | 25.28 | **27.03** |
| defending.anchor_dist_m.goalkeeper | 2.55 | 2.62 | **2.59** |
| defending.anchor_dist_m.midfielder | 18.79 | 18.66 | **18.72** |
| defending.anchor_dist_shape_m.defender | 16.16 | 18.25 | **17.20** |
| defending.anchor_dist_shape_m.forward | 21.06 | 19.50 | **20.28** |
| defending.anchor_dist_shape_m.midfielder | 11.82 | 12.52 | **12.17** |
| defending.bbox_area_m2 | 1455.8 | 1480.8 | **1468.3** |
| defending.bbox_depth_m | 37.10 | 36.62 | **36.86** |
| defending.bbox_width_m | 37.71 | 38.52 | **38.11** |
| defending.length_m | 37.10 | 36.62 | **36.86** |
| defending.line_x_std_m | 5.92 | 6.59 | **6.26** |
| defending.line_x_variance_m2 | 62.98 | 74.09 | **68.53** |
| defending.nearest_mate_mean_m | 10.15 | 10.03 | **10.09** |
| defending.nearest_mate_p10_m | 5.05 | 4.77 | **4.91** |
| defending.pct_of_open_play | 49.29 | 50.71 | **50** |
| defending.pct_outfield_behind_ball | 69.49 | 69.94 | **69.72** |
| defending.stretch_m | 16.49 | 16.61 | **16.55** |
| defending.swarm2_pct | 0.23 | 0.38 | **0.30** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.71 | 38.52 | **38.11** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 23.67 | 21.67 | **22.67** |
| counterpress_pct | 49.21 | 66.93 | **58.07** |
| forward_recovery_speed_mps_0_5s | 7.14 | 6.86 | **7.00** |
| forward_sprint_share_0_5s | 70.71 | 64.98 | **67.84** |
| forward_sprint_share_0_5s_7mps | 59.67 | 55.20 | **57.44** |
| forwards_staying_high_mean | 1.73 | 1.81 | **1.77** |
| in_shape_at_turnover_pct | 57.41 | 71.78 | **64.60** |
| mid_recovery_speed_mps_0_5s | 6.61 | 6.56 | **6.59** |
| mid_sprint_share_0_5s | 63.41 | 61.50 | **62.46** |
| mid_sprint_share_0_5s_7mps | 50.31 | 49.90 | **50.10** |
| outfield_stamina_end_permille | 880.6 | 882.8 | **881.7** |
| pct_outfield_behind_ball_at_3s | 71.06 | 73.21 | **72.14** |
| pct_outfield_behind_ball_at_6s | 69.71 | 73.43 | **71.57** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 15.66 | 13.55 | **14.60** |
| time_to_shape_s | 0.94 | 0.81 | **0.87** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 24.85 | 19.69 | **22.27** |
| time_to_shape_static_s | 0.89 | 0.71 | **0.80** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 14.53 | 14.90 | **14.72** |
| cluster_pct | 12.05 | 8.48 | **10.27** |
| depth_m | 41.25 | 39.43 | **40.34** |
| forward_options_mean | 0.59 | 0.56 | **0.58** |
| nearest_option_dist_m | 12.36 | 12.83 | **12.59** |
| open_options_mean | 3.17 | 3.30 | **3.24** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 76.77 | 73.27 | **75.02** |
| passes_completed_tracked | 119.3 | 113.7 | **116.5** |
| release_pass_completed_pct | 91.67 | 69.44 | **80.56** |
| releases_per_10min | 3.33 | 4 | **3.67** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 1 | 0.67 | **0.83** |
| ticks_with_le1_option_pct | 23.54 | 21.77 | **22.65** |
| width_m | 44.43 | 45.26 | **44.84** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.91 | 9.77 | **9.84** |
| accel_gt10_pct | 47.61 | 46.83 | **47.22** |
| accel_mean_mps2 | 9.88 | 9.75 | **9.81** |
| class_time_pct.0 | 6.40 | 6.35 | **6.37** |
| class_time_pct.1 | 2.74 | 2.79 | **2.76** |
| class_time_pct.2 | 72.22 | 72.23 | **72.23** |
| class_time_pct.3 | 18.64 | 18.63 | **18.63** |
| dspeed_max_mps_per_tick | 4.76 | 4.42 | **4.59** |
| heading_change_p95_deg_per_tick_gt3mps | 3.08 | 3.10 | **3.09** |
| heading_change_pct.0_10 | 99.71 | 99.74 | **99.72** |
| heading_change_pct.10_45 | 0.28 | 0.25 | **0.27** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 10.48 | 10.01 | **10.24** |
| lateral_accel_mean_mps2 | 7.16 | 7.16 | **7.16** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 102.5 | 105.4 | **104.0** |
| side_flips_by_class.0_share_pct | 26.88 | 27.94 | **27.41** |
| side_flips_by_class.1_per_player_min | 53.87 | 57.42 | **55.64** |
| side_flips_by_class.1_share_pct | 6.01 | 6.72 | **6.37** |
| side_flips_by_class.2_per_player_min | 17.63 | 16.80 | **17.22** |
| side_flips_by_class.2_share_pct | 52.15 | 50.71 | **51.43** |
| side_flips_by_class.3_per_player_min | 19.60 | 18.83 | **19.22** |
| side_flips_by_class.3_share_pct | 14.96 | 14.63 | **14.80** |
| side_flips_cause.desired_per_player_min | 7.49 | 7.35 | **7.42** |
| side_flips_cause.filter_per_player_min | 14.65 | 14.34 | **14.49** |
| side_flips_cause.limiter_per_player_min | 1.25 | 1.23 | **1.24** |
| side_flips_cause.sampler_per_player_min | 1.04 | 1.03 | **1.03** |
| side_flips_per_player_min | 24.42 | 23.95 | **24.19** |
| side_flips_schmitt_per_player_min | 35.87 | 34.73 | **35.30** |
| side_flips_speed_ge3_per_player_min | 27.36 | 27.16 | **27.26** |
| side_flips_speed_lt3_per_player_min | 12.40 | 10.86 | **11.63** |
| speed_oscillation_pct | 3.22 | 3.25 | **3.24** |
| turn_rate_mean_deg_per_s | 82.02 | 80.93 | **81.48** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.04 | 0.04 | **0.04** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 2.67 | 2.67 | **2.67** |
| any.stuck_mean_ticks | 27.12 | 27.12 | **27.12** |
| any.stuck_pairs | 13.67 | 13.67 | **13.67** |
| any.ticks_gt1cm_per_min | 9.77 | 9.77 | **9.77** |
| any.ticks_per_min | 39.67 | 39.67 | **39.67** |
| correction_vel_corrected_p50_mps | 0.51 | 0.60 | **0.55** |
| correction_vel_corrected_p99_mps | 13.20 | 12.50 | **12.85** |
| correction_vel_corrected_pct | 0.05 | 0.06 | **0.05** |
| correction_vel_max_mps | 13.37 | 13.61 | **13.49** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.04 | 0.04 | **0.04** |
| opponent.depth_max_m | 0.04 | 0.04 | **0.04** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 2.67 | 2.67 | **2.67** |
| opponent.stuck_mean_ticks | 27.12 | 27.12 | **27.12** |
| opponent.stuck_pairs | 13.67 | 13.67 | **13.67** |
| opponent.ticks_gt1cm_per_min | 9.77 | 9.77 | **9.77** |
| opponent.ticks_per_min | 39.67 | 39.67 | **39.67** |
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
| depth.carrier_episode_mean_ticks | 14.37 | 14.37 | **14.37** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 1190.7 | 1190.7 | **1190.7** |
| depth.max_cm | 3.69 | 3.69 | **3.69** |
| depth.mean_cm | 0.70 | 0.70 | **0.70** |
| depth.onset_closing_speed_deep_mean_mps | 17.15 | 17.15 | **17.15** |
| depth.onset_closing_speed_mean_mps | 2.73 | 2.73 | **2.73** |
| depth.onset_closing_speed_shallow_mean_mps | 2.47 | 2.47 | **2.47** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 44.44 | 45.67 | **45.06** |
| dual_chaser_pct_of_loose | 15.45 | 14.26 | **14.86** |
| dual_chaser_ticks_per_min | 387.4 | 358.2 | **372.8** |
| engagers3_pct_of_carrier_ticks | 0 | 0.14 | **0.07** |
| engagers3_ticks_per_min | 0 | 0.70 | **0.35** |
| mark_steal_per_defender_min | 0.24 | 0.13 | **0.19** |
| max_simultaneous_chasers | 4.33 | 4.33 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 14.33 | 10.33 | **12.33** |
| headers_clear | 1 | 0.67 | **0.83** |
| headers_pass | 12 | 8 | **10** |
| headers_shot | 1.33 | 1.67 | **1.50** |
| jumps_gk | 2 | 1.67 | **1.83** |
| jumps_outfield | 33 | 33.33 | **33.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.55 | 36.86 | 31-46 |
| width_m | 45.52 | 38.11 | 35-48 |
| stretch_m | 19.47 (outside) | 16.55 (outside) | 7-16 |
| nearest_mate_mean_m | 11.81 | 10.09 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.33 | 4.91 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 legendary vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `42a81c629506a932` | |
| 2 | `87814ec7f7980389` | |
| 3 | `ea5623391c1d537f` | |

Match meta (mean over seeds): goals_total = 0.67, open_play_minutes = 10, open_play_pct_of_ticks = 97.68, shots_total = 12.33, ticks_simulated = 36858

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 0 | **0.17** |
| goals | 0.33 | 0.33 | **0.33** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 82.24 | 78.32 | **80.28** |
| possession_pct | 45.96 | 54.04 | **50** |
| shots | 6.33 | 6 | **6.17** |
| shots_on_target | 3 | 3.33 | **3.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 6.33 | 6 | **6.17** |
| goals_per_shot | 0.03 | 0.06 | **0.04** |
| mean_distance_m | 11.63 | 11.01 | **11.32** |
| outside_box_pct | 0 | 0 | **0** |
| penalties | 0 | 0 | **0** |
| per_10min | 6.33 | 6 | **6.17** |
| sot_pct | 51.67 | 53.49 | **52.58** |
| xg | 1.03 | 1.12 | **1.08** |
| xg_per_10min | 1.03 | 1.12 | **1.08** |
| xg_per_shot | 0.16 | 0.18 | **0.17** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 163.7 | 158.3 | **161** |
| clearances_per_10min | 2.67 | 1.67 | **2.17** |
| completion.ground_pct | 89.65 | 84.73 | **87.19** |
| completion.lofted_pct | 35.63 | 42.99 | **39.31** |
| completion.switch_pct | 22.22 | 27.78 | **25.00** |
| completion.through_pct | 93.41 | 91.39 | **92.40** |
| completion_pct | 77.18 | 77.35 | **77.26** |
| forward_share_pct | 62.11 | 59.06 | **60.58** |
| ground_share_pct | 42.30 | 39.99 | **41.15** |
| intercepted_pct | 18.76 | 16.34 | **17.55** |
| lofted_share_pct | 25.32 | 23.23 | **24.28** |
| mean_length_m | 16.67 | 16.63 | **16.65** |
| restart_passes_per_10min | 8.67 | 7.67 | **8.17** |
| switch_share_pct | 0.99 | 2.11 | **1.55** |
| through_share_pct | 32.38 | 36.78 | **34.58** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 21 | 21 | **21** |
| interceptions_per_10min | 25.67 | 30.33 | **28** |
| tackle_attempts_per_10min | 19 | 16 | **17.50** |
| tackle_success_pct | 72.73 | 58.86 | **65.79** |
| tackles_won_per_10min | 14 | 9.33 | **11.67** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.42 | 0.27 | **0.34** |
| closing_down_median_s | 0.02 | 0.02 | **0.02** |
| closing_down_unpressed_pct | 61.03 | 67.93 | **64.48** |
| pressure_share_pct | 16.52 | 18.59 | **17.56** |
| receptions_per_10min | 170.3 | 174.3 | **172.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 3.33 | 0 | **1.67** |
| goals_within_10s_per_10min | 0.33 | 0 | **0.17** |
| high_turnovers_won_per_10min | 8.67 | 9.67 | **9.17** |
| shot_pct_of_high_turnovers | 25.13 | 10.44 | **17.78** |
| shots_within_10s_per_10min | 2.33 | 1 | **1.67** |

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
| carrier_episodes_per_10min | 9.67 | 13.33 | **11.50** |
| controlled_player_episodes_per_10min | 58 | 60.67 | **59.33** |
| episodes_per_10min | 125 | 125 | **125** |
| initiated_per_10min | 63.33 | 61.67 | **62.50** |
| off_ball_episodes_per_10min | 102 | 102 | **102** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 42.22 | 55.56 | **48.89** |
| catches | 1.67 | 2.33 | **2** |
| claims_non_save | 0.67 | 0.33 | **0.50** |
| dive.count | 4.33 | 3.33 | **3.83** |
| dive.down_max_ticks | 45.33 | 58.67 | **52** |
| dive.down_mean_ticks | 24.03 | 35.75 | **29.89** |
| dive.duration_max_ticks | 67.33 | 93.67 | **80.50** |
| dive.duration_mean_ticks | 36.75 | 61 | **48.88** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 1.33 | **0.67** |
| dive.in_goal_scored_pct | 0 | 0 | **0** |
| dive.live_ball_down.airborne_ticks_per_10min | 62 | 58.67 | **60.33** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 67.33 | 64 | **65.67** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 10 | 4.67 | **7.33** |
| dive.live_ball_down_ticks | 77.33 | 68.67 | **73** |
| dive.live_ball_down_ticks_per_10min | 77.33 | 68.67 | **73** |
| dive.per_10min | 4.33 | 3.33 | **3.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 70.98 | 115.6 | **93.28** |
| excursion_mean_s | 0.80 | 1.11 | **0.96** |
| excursions_gt1s_per_10min | 1.67 | 2.33 | **2** |
| gathers | 2.33 | 2.67 | **2.50** |
| goals_conceded | 0.33 | 0.33 | **0.33** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 0 | **0.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.70 | 2.37 | **2.04** |
| hands.hold_mean_s | 1.12 | 1.70 | **1.41** |
| hands.holds | 2 | 2.67 | **2.33** |
| line_dist_at_conceded_shot_mean_m | 1.90 | 0.50 | **1.20** |
| line_dist_max_m | 8.27 | 7.94 | **8.11** |
| line_dist_mean_m | 4.42 | 4.57 | **4.49** |
| parries | 2.67 | 1.67 | **2.17** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.60 | 0.75 | **0.68** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 4.67 | 3.33 | **4** |
| rush_per_10min | 4.67 | 3.33 | **4** |
| saves | 4.33 | 4 | **4.17** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.99 | 24.13 | **22.06** |
| attacking.anchor_dist_m.forward | 28.23 | 24.41 | **26.32** |
| attacking.anchor_dist_m.goalkeeper | 2.25 | 2.27 | **2.26** |
| attacking.anchor_dist_m.midfielder | 18.99 | 20.14 | **19.56** |
| attacking.anchor_dist_shape_m.defender | 16.87 | 18.83 | **17.85** |
| attacking.anchor_dist_shape_m.forward | 21.82 | 19.59 | **20.71** |
| attacking.anchor_dist_shape_m.midfielder | 12.48 | 14.25 | **13.37** |
| attacking.bbox_area_m2 | 1843.7 | 1902.8 | **1873.3** |
| attacking.bbox_depth_m | 40.78 | 40.88 | **40.83** |
| attacking.bbox_width_m | 44.23 | 45.35 | **44.79** |
| attacking.length_m | 40.78 | 40.88 | **40.83** |
| attacking.nearest_mate_mean_m | 11.63 | 11.78 | **11.71** |
| attacking.nearest_mate_p10_m | 5.22 | 5.37 | **5.30** |
| attacking.pct_of_open_play | 50.60 | 49.40 | **50** |
| attacking.stretch_m | 18.94 | 19.26 | **19.10** |
| attacking.width_m | 44.23 | 45.35 | **44.79** |
| defending.anchor_dist_m.defender | 19.27 | 23.34 | **21.30** |
| defending.anchor_dist_m.forward | 30.53 | 26.62 | **28.58** |
| defending.anchor_dist_m.goalkeeper | 2.54 | 2.54 | **2.54** |
| defending.anchor_dist_m.midfielder | 19.40 | 20.13 | **19.77** |
| defending.anchor_dist_shape_m.defender | 18.02 | 19.94 | **18.98** |
| defending.anchor_dist_shape_m.forward | 22.61 | 20.61 | **21.61** |
| defending.anchor_dist_shape_m.midfielder | 12.28 | 13.98 | **13.13** |
| defending.bbox_area_m2 | 1508.5 | 1494.1 | **1501.3** |
| defending.bbox_depth_m | 38.05 | 37.25 | **37.65** |
| defending.bbox_width_m | 38.18 | 38.27 | **38.23** |
| defending.length_m | 38.05 | 37.25 | **37.65** |
| defending.line_x_std_m | 5.82 | 6.32 | **6.07** |
| defending.line_x_variance_m2 | 57.66 | 69.19 | **63.42** |
| defending.nearest_mate_mean_m | 10.37 | 10.16 | **10.26** |
| defending.nearest_mate_p10_m | 4.86 | 4.87 | **4.86** |
| defending.pct_of_open_play | 49.40 | 50.60 | **50** |
| defending.pct_outfield_behind_ball | 66.19 | 72.16 | **69.18** |
| defending.stretch_m | 16.77 | 16.79 | **16.78** |
| defending.swarm2_pct | 0.04 | 0.23 | **0.14** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 38.18 | 38.27 | **38.23** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 20.67 | 26 | **23.33** |
| counterpress_pct | 50.93 | 55.56 | **53.24** |
| forward_recovery_speed_mps_0_5s | 7.07 | 6.88 | **6.97** |
| forward_sprint_share_0_5s | 69.09 | 65.80 | **67.45** |
| forward_sprint_share_0_5s_7mps | 57.34 | 54.53 | **55.94** |
| forwards_staying_high_mean | 2.14 | 1.60 | **1.87** |
| in_shape_at_turnover_pct | 59.49 | 63.04 | **61.27** |
| mid_recovery_speed_mps_0_5s | 6.73 | 6.49 | **6.61** |
| mid_sprint_share_0_5s | 65.51 | 60.80 | **63.15** |
| mid_sprint_share_0_5s_7mps | 53.12 | 47.84 | **50.48** |
| outfield_stamina_end_permille | 880.6 | 889.9 | **885.3** |
| pct_outfield_behind_ball_at_3s | 67.64 | 72.15 | **69.90** |
| pct_outfield_behind_ball_at_6s | 63.60 | 71.30 | **67.45** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 19.26 | 10.63 | **14.95** |
| time_to_shape_s | 1.07 | 0.90 | **0.99** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 26.91 | 20.32 | **23.61** |
| time_to_shape_static_s | 1.17 | 0.56 | **0.87** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 13.24 | 15.58 | **14.41** |
| cluster_pct | 9.57 | 5.90 | **7.74** |
| depth_m | 40.36 | 39.55 | **39.96** |
| forward_options_mean | 0.68 | 0.44 | **0.56** |
| nearest_option_dist_m | 12.68 | 14.09 | **13.38** |
| open_options_mean | 3.53 | 3.31 | **3.42** |
| open_options_p10 | 0 | 0.33 | **0.17** |
| pass_target_open_pct | 79.00 | 73.72 | **76.36** |
| passes_completed_tracked | 124 | 119.3 | **121.7** |
| release_pass_completed_pct | 70.83 | 32.74 | **51.79** |
| releases_per_10min | 6 | 6.33 | **6.17** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.67 | 2.67 | **1.67** |
| ticks_with_le1_option_pct | 20.51 | 19.31 | **19.91** |
| width_m | 43.84 | 44.95 | **44.40** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.96 | 9.79 | **9.87** |
| accel_gt10_pct | 48.43 | 47.28 | **47.86** |
| accel_mean_mps2 | 9.93 | 9.75 | **9.84** |
| class_time_pct.0 | 6.26 | 6.44 | **6.35** |
| class_time_pct.1 | 2.76 | 2.66 | **2.71** |
| class_time_pct.2 | 72.59 | 72.23 | **72.41** |
| class_time_pct.3 | 18.39 | 18.66 | **18.53** |
| dspeed_max_mps_per_tick | 4.68 | 4.65 | **4.67** |
| heading_change_p95_deg_per_tick_gt3mps | 3.10 | 3.10 | **3.10** |
| heading_change_pct.0_10 | 99.72 | 99.72 | **99.72** |
| heading_change_pct.10_45 | 0.27 | 0.27 | **0.27** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 10.72 | 10.28 | **10.50** |
| lateral_accel_mean_mps2 | 7.29 | 7.27 | **7.28** |
| reversals_per_player_min | 0 | 0.01 | **0.00** |
| side_flips_by_class.0_per_player_min | 101.9 | 99.95 | **100.9** |
| side_flips_by_class.0_share_pct | 26.23 | 26.49 | **26.36** |
| side_flips_by_class.1_per_player_min | 57.16 | 59.97 | **58.57** |
| side_flips_by_class.1_share_pct | 6.47 | 6.57 | **6.52** |
| side_flips_by_class.2_per_player_min | 17.51 | 17.31 | **17.41** |
| side_flips_by_class.2_share_pct | 52.35 | 51.41 | **51.88** |
| side_flips_by_class.3_per_player_min | 19.78 | 20.25 | **20.01** |
| side_flips_by_class.3_share_pct | 14.94 | 15.53 | **15.24** |
| side_flips_cause.desired_per_player_min | 7.11 | 7.25 | **7.18** |
| side_flips_cause.filter_per_player_min | 14.85 | 14.77 | **14.81** |
| side_flips_cause.limiter_per_player_min | 1.28 | 1.19 | **1.23** |
| side_flips_cause.sampler_per_player_min | 1.06 | 1.12 | **1.09** |
| side_flips_per_player_min | 24.30 | 24.32 | **24.31** |
| side_flips_schmitt_per_player_min | 36.39 | 36.15 | **36.27** |
| side_flips_speed_ge3_per_player_min | 27.16 | 27.28 | **27.22** |
| side_flips_speed_lt3_per_player_min | 12.49 | 12.57 | **12.53** |
| speed_oscillation_pct | 3.34 | 3.33 | **3.33** |
| turn_rate_mean_deg_per_s | 83.38 | 82.57 | **82.97** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 2.07 | 2.07 | **2.07** |
| any.stuck_mean_ticks | 27.89 | 27.89 | **27.89** |
| any.stuck_pairs | 9 | 9 | **9** |
| any.ticks_gt1cm_per_min | 6.97 | 6.97 | **6.97** |
| any.ticks_per_min | 29.20 | 29.20 | **29.20** |
| correction_vel_corrected_p50_mps | 0.63 | 0.57 | **0.60** |
| correction_vel_corrected_p99_mps | 12.70 | 13.23 | **12.97** |
| correction_vel_corrected_pct | 0.05 | 0.04 | **0.05** |
| correction_vel_max_mps | 13.83 | 13.57 | **13.70** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.04 | 0.03 | **0.04** |
| opponent.depth_max_m | 0.02 | 0.02 | **0.02** |
| opponent.depth_mean_m | 0.01 | 0.01 | **0.01** |
| opponent.events_per_min | 2.07 | 2.07 | **2.07** |
| opponent.stuck_mean_ticks | 27.89 | 27.89 | **27.89** |
| opponent.stuck_pairs | 9 | 9 | **9** |
| opponent.ticks_gt1cm_per_min | 6.97 | 6.97 | **6.97** |
| opponent.ticks_per_min | 29.20 | 29.20 | **29.20** |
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
| depth.carrier_episode_mean_ticks | 13.03 | 13.03 | **13.03** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 884.7 | 884.7 | **884.7** |
| depth.max_cm | 1.76 | 1.76 | **1.76** |
| depth.mean_cm | 0.68 | 0.68 | **0.68** |
| depth.onset_closing_speed_mean_mps | 2.84 | 2.84 | **2.84** |
| depth.onset_closing_speed_shallow_mean_mps | 2.84 | 2.84 | **2.84** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 45.45 | 45.00 | **45.22** |
| dual_chaser_pct_of_loose | 14.85 | 14.23 | **14.54** |
| dual_chaser_ticks_per_min | 375.4 | 359.8 | **367.6** |
| engagers3_pct_of_carrier_ticks | 0.04 | 0 | **0.02** |
| engagers3_ticks_per_min | 0.27 | 0 | **0.13** |
| mark_steal_per_defender_min | 0.31 | 0.12 | **0.22** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 18 | 13.67 | **15.83** |
| headers_clear | 1 | 0.67 | **0.83** |
| headers_pass | 14 | 10.67 | **12.33** |
| headers_shot | 3 | 2.33 | **2.67** |
| jumps_gk | 4 | 3.67 | **3.83** |
| jumps_outfield | 35.67 | 30.67 | **33.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.83 | 37.65 | 31-46 |
| width_m | 44.79 | 38.23 | 35-48 |
| stretch_m | 19.10 (outside) | 16.78 (outside) | 7-16 |
| nearest_mate_mean_m | 11.71 | 10.26 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.30 | 4.86 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).


## 5v5 amateur vs amateur (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 1.33 | 5.67 | +4.33 |
| aerial.headers_clear | 0.50 | 0.83 | +0.33 |
| aerial.headers_pass | 0.33 | 3.50 | +3.17 |
| aerial.headers_shot | 0.50 | 1.33 | +0.83 |
| aerial.jumps_gk | 11.83 | 10 | -1.83 |
| aerial.jumps_outfield | 3.83 | 15.33 | +11.50 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.02 | 0.03 | +0.02 |
| collision.any.depth_mean_m | 0.01 | 0.01 | +0.00 |
| collision.any.events_per_min | 1.27 | 2.40 | +1.13 |
| collision.any.stuck_mean_ticks | 21.49 | 26.95 | +5.46 |
| collision.any.stuck_pairs | 4 | 9.33 | +5.33 |
| collision.any.ticks_gt1cm_per_min | 2.00 | 7.55 | +5.55 |
| collision.any.ticks_per_min | 11.69 | 29.77 | +18.07 |
| collision.correction_vel_corrected_p50_mps | 0.45 | 0.72 | +0.28 |
| collision.correction_vel_corrected_p99_mps | 13.01 | 10.19 | -2.82 |
| collision.correction_vel_corrected_pct | 0.05 | 0.09 | +0.04 |
| collision.correction_vel_max_mps | 13.01 | 11.53 | -1.49 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.03 | 0.07 | +0.04 |
| collision.opponent.depth_max_m | 0.02 | 0.03 | +0.02 |
| collision.opponent.depth_mean_m | 0.01 | 0.01 | +0.00 |
| collision.opponent.events_per_min | 1.20 | 2.40 | +1.20 |
| collision.opponent.stuck_mean_ticks | 21.49 | 26.95 | +5.46 |
| collision.opponent.stuck_pairs | 4 | 9.33 | +5.33 |
| collision.opponent.ticks_gt1cm_per_min | 2.00 | 7.55 | +5.55 |
| collision.opponent.ticks_per_min | 11.66 | 29.77 | +18.11 |
| collision.teammate.depth_max_m | 0.00 | 0 | -0.00 |
| collision.teammate.depth_mean_m | 0.00 | 0 | -0.00 |
| collision.teammate.events_per_min | 0.03 | 0 | -0.03 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.teammate.ticks_per_min | 0.03 | 0 | -0.03 |
| collisions.depth.carrier_episode_mean_ticks | 11.17 | 21.07 | +9.91 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 587.4 | 980.3 | +392.91 |
| collisions.depth.max_cm | 1.81 | 3.38 | +1.57 |
| collisions.depth.mean_cm | 0.55 | 0.66 | +0.11 |
| collisions.depth.onset_closing_speed_deep_mean_mps | n/a | 16.52 | n/a |
| collisions.depth.onset_closing_speed_mean_mps | 1.53 | 3.80 | +2.27 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 1.53 | 3.67 | +2.13 |
| collisions.depth.restart_onset_episodes_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0.33 | +0.33 |
| collisions.depth.ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt5cm_per_10min | 0 | 0.33 | +0.33 |
| contact.carrier_episodes_per_10min | 18.82 | 11.65 | -7.18 |
| contact.controlled_player_episodes_per_10min | 53.97 | 55.40 | +1.43 |
| contact.episodes_per_10min | 99.95 | 96.83 | -3.12 |
| contact.initiated_per_10min | 49.97 | 48.41 | -1.56 |
| contact.off_ball_episodes_per_10min | 62.30 | 73.53 | +11.23 |
| coord.cruise_over72_pct | 31.40 | 35.18 | +3.79 |
| coord.dual_chaser_pct_of_loose | 18.93 | 14.43 | -4.50 |
| coord.dual_chaser_ticks_per_min | 305.4 | 307.8 | +2.36 |
| coord.engagers3_pct_of_carrier_ticks | 0 | 0 | +0.00 |
| coord.engagers3_ticks_per_min | 0 | 0 | +0.00 |
| coord.mark_steal_per_defender_min | 0.43 | 0.13 | -0.31 |
| coord.max_simultaneous_chasers | 4.50 | 4 | -0.50 |
| def.interception_events_per_10min | 8.83 | 13.31 | +4.48 |
| def.interceptions_per_10min | 8.50 | 15.81 | +7.31 |
| def.tackle_attempts_per_10min | 6.83 | 4.33 | -2.50 |
| def.tackle_success_pct | 59.72 | 56.75 | -2.98 |
| def.tackles_won_per_10min | 4.00 | 2.33 | -1.67 |
| gk.catch_share_pct | 21.35 | 27.79 | +6.44 |
| gk.catches | 3.67 | 2.33 | -1.33 |
| gk.claims_non_save | 0.50 | 1.17 | +0.67 |
| gk.dive.count | 23.67 | 7.83 | -15.83 |
| gk.dive.down_max_ticks | 29.83 | 38.83 | +9.00 |
| gk.dive.down_mean_ticks | 20.32 | 17.47 | -2.85 |
| gk.dive.duration_max_ticks | 37.83 | 59 | +21.17 |
| gk.dive.duration_mean_ticks | 24.59 | 33.35 | +8.75 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0 | 0 | +0.00 |
| gk.dive.in_goal_scored_pct | 37.54 | 3.94 | -33.61 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 270.9 | 112.4 | -158.42 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 286.4 | 130.8 | -155.60 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 62.31 | 21.80 | -40.51 |
| gk.dive.live_ball_down_ticks | 348.8 | 152.8 | -196.00 |
| gk.dive.live_ball_down_ticks_per_10min | 348.7 | 152.6 | -196.11 |
| gk.dive.per_10min | 23.65 | 7.82 | -15.84 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 52.44 | 61.42 | +8.98 |
| gk.excursion_mean_s | 0.24 | 0.30 | +0.05 |
| gk.excursions_gt1s_per_10min | 0.17 | 0.17 | -0.00 |
| gk.gathers | 4.17 | 3.50 | -0.67 |
| gk.goals_conceded | 16.33 | 1.83 | -14.50 |
| gk.goals_conceded_gk_gt3m_off_line | 12.17 | 1.17 | -11.00 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.50 | 2.02 | +0.52 |
| gk.hands.hold_mean_s | 1.47 | 1.38 | -0.10 |
| gk.hands.holds | 4 | 2.67 | -1.33 |
| gk.line_dist_at_conceded_shot_mean_m | 3.41 | 3.10 | -0.31 |
| gk.line_dist_max_m | 5.91 | 5.72 | -0.19 |
| gk.line_dist_mean_m | 3.07 | 3.00 | -0.07 |
| gk.parries | 11.83 | 5 | -6.83 |
| gk.parry_central_rest_pct | 2.80 | 0 | -2.80 |
| gk.pct_outside_6yd | 0.07 | 0.07 | -0.01 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0.50 | 0.17 | -0.33 |
| gk.rush_count | 0.50 | 0.67 | +0.17 |
| gk.rush_per_10min | 0.50 | 0.66 | +0.16 |
| gk.saves | 15.50 | 8.33 | -7.17 |
| gk.tips_over | 0 | 1 | +1.00 |
| match.fouls | 0 | 0.17 | +0.17 |
| match.goals | 16.33 | 1.83 | -14.50 |
| match.offsides | 0.33 | 1 | +0.67 |
| match.passes_completed_pct | 92.91 | 85.18 | -7.73 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 38.17 | 18.50 | -19.67 |
| match.shots_on_target | 31.67 | 6.67 | -25.00 |
| move.accel_from_pos_mean_mps2 | 10.62 | 10.73 | +0.12 |
| move.accel_gt10_pct | 49.03 | 49.23 | +0.20 |
| move.accel_mean_mps2 | 10.60 | 10.72 | +0.11 |
| move.class_time_pct.0 | 11.43 | 11.80 | +0.37 |
| move.class_time_pct.1 | 8.05 | 7.27 | -0.78 |
| move.class_time_pct.2 | 64.26 | 65.20 | +0.95 |
| move.class_time_pct.3 | 16.26 | 15.73 | -0.53 |
| move.dspeed_max_mps_per_tick | 3.98 | 4.08 | +0.10 |
| move.heading_change_p95_deg_per_tick_gt3mps | 3.40 | 3.39 | -0.01 |
| move.heading_change_pct.0_10 | 99.46 | 99.46 | -0.00 |
| move.heading_change_pct.10_45 | 0.52 | 0.51 | -0.01 |
| move.heading_change_pct.45_90 | 0.02 | 0.03 | +0.01 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 14.09 | 13.94 | -0.15 |
| move.lateral_accel_mean_mps2 | 8.10 | 7.99 | -0.11 |
| move.reversals_per_player_min | 0.01 | 0.02 | +0.01 |
| move.side_flips_by_class.0_per_player_min | 93.54 | 95.61 | +2.07 |
| move.side_flips_by_class.0_share_pct | 33.76 | 36.00 | +2.24 |
| move.side_flips_by_class.1_per_player_min | 41.61 | 40.83 | -0.78 |
| move.side_flips_by_class.1_share_pct | 10.58 | 9.45 | -1.14 |
| move.side_flips_by_class.2_per_player_min | 22.33 | 21.02 | -1.30 |
| move.side_flips_by_class.2_share_pct | 45.36 | 43.66 | -1.70 |
| move.side_flips_by_class.3_per_player_min | 20.02 | 21.73 | +1.71 |
| move.side_flips_by_class.3_share_pct | 10.30 | 10.90 | +0.60 |
| move.side_flips_cause.desired_per_player_min | 11.38 | 11.96 | +0.58 |
| move.side_flips_cause.filter_per_player_min | 16.80 | 15.89 | -0.90 |
| move.side_flips_cause.limiter_per_player_min | 1.76 | 1.95 | +0.18 |
| move.side_flips_cause.sampler_per_player_min | 1.70 | 1.59 | -0.11 |
| move.side_flips_per_player_min | 31.64 | 31.39 | -0.25 |
| move.side_flips_schmitt_per_player_min | 36.75 | 35.14 | -1.61 |
| move.side_flips_speed_ge3_per_player_min | 42.45 | 41.45 | -1.00 |
| move.side_flips_speed_lt3_per_player_min | 9.12 | 10.18 | +1.06 |
| move.speed_oscillation_pct | 4.26 | 4.07 | -0.18 |
| move.turn_rate_mean_deg_per_s | 100.4 | 98.73 | -1.67 |
| pass.attempts_per_10min | 114.3 | 111.6 | -2.64 |
| pass.clearances_per_10min | 1.33 | 2.99 | +1.66 |
| pass.completion.ground_pct | 93.23 | 84.71 | -8.52 |
| pass.completion.lofted_pct | 25 | 31.27 | +6.27 |
| pass.completion.switch_pct | 75 | 38.10 | -36.90 |
| pass.completion.through_pct | n/a | 87.05 | n/a |
| pass.completion_pct | 92.02 | 80.43 | -11.59 |
| pass.forward_share_pct | 66.41 | 60.32 | -6.09 |
| pass.ground_share_pct | 98.39 | 72.60 | -25.78 |
| pass.intercepted_pct | 7.38 | 14.22 | +6.84 |
| pass.lofted_share_pct | 1.61 | 9.32 | +7.71 |
| pass.mean_length_m | 9.26 | 13.53 | +4.27 |
| pass.restart_passes_per_10min | 26.15 | 21.79 | -4.37 |
| pass.switch_share_pct | 0.45 | 3.18 | +2.73 |
| pass.through_share_pct | 0 | 18.08 | +18.08 |
| press.closing_down_mean_s | 0.57 | 0.51 | -0.06 |
| press.closing_down_median_s | 0.38 | 0.24 | -0.13 |
| press.closing_down_unpressed_pct | 47.00 | 50.71 | +3.71 |
| press.pressure_share_pct | 32.61 | 25.87 | -6.73 |
| press.receptions_per_10min | 153.1 | 129.9 | -23.16 |
| punish.goal_pct_of_high_turnovers | 42.84 | 13.58 | -29.25 |
| punish.goals_within_10s_per_10min | 2.50 | 0.83 | -1.67 |
| punish.high_turnovers_won_per_10min | 5.33 | 4.99 | -0.34 |
| punish.shot_pct_of_high_turnovers | 97.62 | 74.71 | -22.91 |
| punish.shots_within_10s_per_10min | 5.66 | 3.99 | -1.67 |
| ref.advantages_played | 0 | 0.17 | +0.17 |
| ref.fouls | 0 | 0.17 | +0.17 |
| ref.fouls.challenge_per_10min | 0 | 0.17 | +0.17 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 0 | 0.17 | +0.17 |
| ref.penalties_awarded | 0 | 0 | +0.00 |
| ref.penalties_conceded | 0 | 0 | +0.00 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0 | 0 | +0.00 |
| ref.yellow_cards_per_10min | 0 | 0 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 6.70 | 7.98 | +1.27 |
| shape.attacking.anchor_dist_m.forward | 14.14 | 12.56 | -1.58 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.19 | 1.19 | -0.00 |
| shape.attacking.anchor_dist_m.midfielder | 14.29 | 14.46 | +0.17 |
| shape.attacking.anchor_dist_shape_m.defender | 6.50 | 6.74 | +0.24 |
| shape.attacking.anchor_dist_shape_m.forward | 9.78 | 8.88 | -0.90 |
| shape.attacking.anchor_dist_shape_m.midfielder | 8.72 | 9.12 | +0.39 |
| shape.attacking.bbox_area_m2 | 331.3 | 411.5 | +80.17 |
| shape.attacking.bbox_depth_m | 20.24 | 22.56 | +2.32 |
| shape.attacking.bbox_width_m | 15.72 | 18.02 | +2.30 |
| shape.attacking.length_m | 20.24 | 22.56 | +2.32 |
| shape.attacking.nearest_mate_mean_m | 10.44 | 11.80 | +1.36 |
| shape.attacking.nearest_mate_p10_m | 3.55 | 4.57 | +1.03 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 9.51 | 10.78 | +1.27 |
| shape.attacking.width_m | 15.72 | 18.02 | +2.30 |
| shape.defending.anchor_dist_m.defender | 6.81 | 7.52 | +0.71 |
| shape.defending.anchor_dist_m.forward | 16.56 | 15.08 | -1.48 |
| shape.defending.anchor_dist_m.goalkeeper | 1.36 | 1.40 | +0.04 |
| shape.defending.anchor_dist_m.midfielder | 12.96 | 12.67 | -0.29 |
| shape.defending.anchor_dist_shape_m.defender | 9.06 | 8.27 | -0.80 |
| shape.defending.anchor_dist_shape_m.forward | 9.59 | 8.98 | -0.61 |
| shape.defending.anchor_dist_shape_m.midfielder | 7.50 | 7.51 | +0.01 |
| shape.defending.bbox_area_m2 | 288.2 | 345.2 | +57.02 |
| shape.defending.bbox_depth_m | 16.81 | 18.56 | +1.75 |
| shape.defending.bbox_width_m | 16.55 | 17.74 | +1.19 |
| shape.defending.length_m | 16.81 | 18.56 | +1.75 |
| shape.defending.line_x_std_m | 5.02 | 5.30 | +0.28 |
| shape.defending.line_x_variance_m2 | 45.67 | 44.20 | -1.47 |
| shape.defending.nearest_mate_mean_m | 9.92 | 10.90 | +0.98 |
| shape.defending.nearest_mate_p10_m | 3.95 | 4.44 | +0.49 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 69.25 | 66.33 | -2.92 |
| shape.defending.stretch_m | 8.73 | 9.47 | +0.74 |
| shape.defending.swarm2_pct | 0.75 | 0.43 | -0.32 |
| shape.defending.swarm3_pct | 0 | 0 | +0.00 |
| shape.defending.width_m | 16.55 | 17.74 | +1.19 |
| shot.count | 38.17 | 18.50 | -19.67 |
| shot.goals_per_shot | 0.43 | 0.10 | -0.33 |
| shot.mean_distance_m | 11.86 | 13.01 | +1.15 |
| shot.outside_box_pct | 39.63 | 57.32 | +17.69 |
| shot.penalties | 0 | 0 | +0.00 |
| shot.per_10min | 38.15 | 18.47 | -19.68 |
| shot.sot_pct | 83.08 | 35.83 | -47.25 |
| shot.xg | 6.61 | 2.92 | -3.69 |
| shot.xg_per_10min | 6.61 | 2.91 | -3.70 |
| shot.xg_per_shot | 0.17 | 0.16 | -0.02 |
| support.carrier_pct_of_open_play | 26.69 | 19.60 | -7.09 |
| support.cluster_pct | 4.49 | 2.91 | -1.59 |
| support.depth_m | 22.31 | 23.02 | +0.71 |
| support.forward_options_mean | 0.21 | 0.30 | +0.09 |
| support.nearest_option_dist_m | 12.00 | 12.73 | +0.73 |
| support.open_options_mean | 1.33 | 1.42 | +0.09 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 71.12 | 65.96 | -5.16 |
| support.passes_completed_tracked | 102.2 | 87.83 | -14.33 |
| support.release_pass_completed_pct | 98.48 | 83.61 | -14.87 |
| support.releases_per_10min | 7.00 | 5.49 | -1.51 |
| support.run_abandon_per_10min | 0.33 | 0.17 | -0.17 |
| support.runs_in_behind_per_10min | 3.33 | 2.99 | -0.34 |
| support.ticks_with_le1_option_pct | 52.55 | 49.45 | -3.10 |
| support.width_m | 15.82 | 17.61 | +1.79 |
| trans.count_per_10min | 19.32 | 13.31 | -6.01 |
| trans.counterpress_pct | 31.37 | 22.90 | -8.47 |
| trans.forward_recovery_speed_mps_0_5s | 6.60 | 6.60 | -0.00 |
| trans.forward_sprint_share_0_5s | 64.20 | 63.62 | -0.57 |
| trans.forward_sprint_share_0_5s_7mps | 49.66 | 50.89 | +1.24 |
| trans.forwards_staying_high_mean | 0.62 | 0.78 | +0.16 |
| trans.in_shape_at_turnover_pct | 63.23 | 50.16 | -13.06 |
| trans.mid_recovery_speed_mps_0_5s | 6.43 | 6.57 | +0.14 |
| trans.mid_sprint_share_0_5s | 61.28 | 64.06 | +2.78 |
| trans.mid_sprint_share_0_5s_7mps | 49.18 | 52.22 | +3.04 |
| trans.outfield_stamina_end_permille | 955.1 | 953.7 | -1.38 |
| trans.pct_outfield_behind_ball_at_3s | 60.30 | 56.76 | -3.54 |
| trans.pct_outfield_behind_ball_at_6s | 66.90 | 58.65 | -8.25 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 14.50 | 18.01 | +3.51 |
| trans.time_to_shape_s | 0.97 | 1.22 | +0.25 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 34.60 | 29.09 | -5.51 |
| trans.time_to_shape_static_s | 0.51 | 1.01 | +0.51 |

Final hashes identical to baseline: false

## 5v5 semi_pro vs semi_pro (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 1.33 | 6.17 | +4.83 |
| aerial.headers_clear | 0.50 | 0.83 | +0.33 |
| aerial.headers_pass | 0.33 | 3.67 | +3.33 |
| aerial.headers_shot | 0.50 | 1.67 | +1.17 |
| aerial.jumps_gk | 11.83 | 9 | -2.83 |
| aerial.jumps_outfield | 3.83 | 14.83 | +11.00 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.02 | 0.02 | +0.00 |
| collision.any.depth_mean_m | 0.01 | 0.01 | +0.00 |
| collision.any.events_per_min | 1.27 | 3.20 | +1.93 |
| collision.any.stuck_mean_ticks | 21.49 | 28.60 | +7.11 |
| collision.any.stuck_pairs | 4 | 12 | +8.00 |
| collision.any.ticks_gt1cm_per_min | 2.00 | 13.03 | +11.03 |
| collision.any.ticks_per_min | 11.69 | 42.98 | +31.28 |
| collision.correction_vel_corrected_p50_mps | 0.45 | 0.61 | +0.17 |
| collision.correction_vel_corrected_p99_mps | 13.01 | 12.80 | -0.21 |
| collision.correction_vel_corrected_pct | 0.05 | 0.13 | +0.08 |
| collision.correction_vel_max_mps | 13.01 | 13.77 | +0.76 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.03 | 0.11 | +0.07 |
| collision.opponent.depth_max_m | 0.02 | 0.02 | +0.00 |
| collision.opponent.depth_mean_m | 0.01 | 0.01 | +0.00 |
| collision.opponent.events_per_min | 1.20 | 3.16 | +1.97 |
| collision.opponent.stuck_mean_ticks | 21.49 | 28.60 | +7.11 |
| collision.opponent.stuck_pairs | 4 | 12 | +8.00 |
| collision.opponent.ticks_gt1cm_per_min | 2.00 | 13.03 | +11.03 |
| collision.opponent.ticks_per_min | 11.66 | 42.95 | +31.28 |
| collision.teammate.depth_max_m | 0.00 | 0.00 | +0.00 |
| collision.teammate.depth_mean_m | 0.00 | 0.00 | +0.00 |
| collision.teammate.events_per_min | 0.03 | 0.02 | -0.02 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.teammate.ticks_per_min | 0.03 | 0.02 | -0.02 |
| collisions.depth.carrier_episode_mean_ticks | 11.17 | 9.24 | -1.92 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 587.4 | 1248.9 | +661.56 |
| collisions.depth.max_cm | 1.81 | 2.03 | +0.22 |
| collisions.depth.mean_cm | 0.55 | 0.72 | +0.17 |
| collisions.depth.onset_closing_speed_mean_mps | 1.53 | 2.11 | +0.58 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 1.53 | 2.11 | +0.58 |
| collisions.depth.restart_onset_episodes_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| contact.carrier_episodes_per_10min | 18.82 | 14.49 | -4.33 |
| contact.controlled_player_episodes_per_10min | 53.97 | 63.96 | +9.99 |
| contact.episodes_per_10min | 99.95 | 121.9 | +21.98 |
| contact.initiated_per_10min | 49.97 | 60.96 | +10.99 |
| contact.off_ball_episodes_per_10min | 62.30 | 92.94 | +30.65 |
| coord.cruise_over72_pct | 31.40 | 37.46 | +6.06 |
| coord.dual_chaser_pct_of_loose | 18.93 | 18.16 | -0.77 |
| coord.dual_chaser_ticks_per_min | 305.4 | 352.9 | +47.43 |
| coord.engagers3_pct_of_carrier_ticks | 0 | 0.05 | +0.05 |
| coord.engagers3_ticks_per_min | 0 | 0.40 | +0.40 |
| coord.mark_steal_per_defender_min | 0.43 | 0.27 | -0.16 |
| coord.max_simultaneous_chasers | 4.50 | 4.67 | +0.17 |
| def.interception_events_per_10min | 8.83 | 16.82 | +7.99 |
| def.interceptions_per_10min | 8.50 | 16.82 | +8.33 |
| def.tackle_attempts_per_10min | 6.83 | 18.15 | +11.32 |
| def.tackle_success_pct | 59.72 | 60.19 | +0.47 |
| def.tackles_won_per_10min | 4.00 | 10.99 | +6.99 |
| gk.catch_share_pct | 21.35 | 49.62 | +28.27 |
| gk.catches | 3.67 | 4.67 | +1.00 |
| gk.claims_non_save | 0.50 | 2 | +1.50 |
| gk.dive.count | 23.67 | 9.17 | -14.50 |
| gk.dive.down_max_ticks | 29.83 | 34.50 | +4.67 |
| gk.dive.down_mean_ticks | 20.32 | 18.03 | -2.29 |
| gk.dive.duration_max_ticks | 37.83 | 45.33 | +7.50 |
| gk.dive.duration_mean_ticks | 24.59 | 28.16 | +3.57 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0 | 0 | +0.00 |
| gk.dive.in_goal_scored_pct | 37.54 | 13.06 | -24.49 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 270.9 | 104.1 | -166.76 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 286.4 | 121.8 | -164.60 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0.17 | +0.17 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 62.31 | 17.65 | -44.66 |
| gk.dive.live_ball_down_ticks | 348.8 | 139.7 | -209.17 |
| gk.dive.live_ball_down_ticks_per_10min | 348.7 | 139.6 | -209.08 |
| gk.dive.per_10min | 23.65 | 9.16 | -14.49 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 52.44 | 54.09 | +1.65 |
| gk.excursion_mean_s | 0.24 | 0.19 | -0.05 |
| gk.excursions_gt1s_per_10min | 0.17 | 0 | -0.17 |
| gk.gathers | 4.17 | 6.67 | +2.50 |
| gk.goals_conceded | 16.33 | 2.50 | -13.83 |
| gk.goals_conceded_gk_gt3m_off_line | 12.17 | 1.67 | -10.50 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.50 | 1.79 | +0.29 |
| gk.hands.hold_mean_s | 1.47 | 1.22 | -0.25 |
| gk.hands.holds | 4 | 5.17 | +1.17 |
| gk.line_dist_at_conceded_shot_mean_m | 3.41 | 2.98 | -0.43 |
| gk.line_dist_max_m | 5.91 | 5.64 | -0.27 |
| gk.line_dist_mean_m | 3.07 | 3.03 | -0.04 |
| gk.parries | 11.83 | 3.67 | -8.17 |
| gk.parry_central_rest_pct | 2.80 | 2.38 | -0.42 |
| gk.pct_outside_6yd | 0.07 | 0.03 | -0.04 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0.50 | 0 | -0.50 |
| gk.rush_count | 0.50 | 0.33 | -0.17 |
| gk.rush_per_10min | 0.50 | 0.33 | -0.17 |
| gk.saves | 15.50 | 9.50 | -6.00 |
| gk.tips_over | 0 | 1.17 | +1.17 |
| match.fouls | 0 | 0.17 | +0.17 |
| match.goals | 16.33 | 2.50 | -13.83 |
| match.offsides | 0.33 | 0.83 | +0.50 |
| match.passes_completed_pct | 92.91 | 86.23 | -6.68 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 38.17 | 16 | -22.17 |
| match.shots_on_target | 31.67 | 8.83 | -22.83 |
| move.accel_from_pos_mean_mps2 | 10.62 | 11.00 | +0.39 |
| move.accel_gt10_pct | 49.03 | 51.06 | +2.03 |
| move.accel_mean_mps2 | 10.60 | 10.94 | +0.34 |
| move.class_time_pct.0 | 11.43 | 11.98 | +0.55 |
| move.class_time_pct.1 | 8.05 | 7.79 | -0.26 |
| move.class_time_pct.2 | 64.26 | 65.58 | +1.32 |
| move.class_time_pct.3 | 16.26 | 14.65 | -1.61 |
| move.dspeed_max_mps_per_tick | 3.98 | 4.26 | +0.28 |
| move.heading_change_p95_deg_per_tick_gt3mps | 3.40 | 3.41 | +0.01 |
| move.heading_change_pct.0_10 | 99.46 | 99.38 | -0.08 |
| move.heading_change_pct.10_45 | 0.52 | 0.59 | +0.07 |
| move.heading_change_pct.45_90 | 0.02 | 0.03 | +0.01 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 14.09 | 17.93 | +3.84 |
| move.lateral_accel_mean_mps2 | 8.10 | 8.37 | +0.28 |
| move.reversals_per_player_min | 0.01 | 0.01 | +0.01 |
| move.side_flips_by_class.0_per_player_min | 93.54 | 114.1 | +20.60 |
| move.side_flips_by_class.0_share_pct | 33.76 | 36.37 | +2.61 |
| move.side_flips_by_class.1_per_player_min | 41.61 | 44.07 | +2.45 |
| move.side_flips_by_class.1_share_pct | 10.58 | 9.11 | -1.48 |
| move.side_flips_by_class.2_per_player_min | 22.33 | 25.84 | +3.52 |
| move.side_flips_by_class.2_share_pct | 45.36 | 45.09 | -0.27 |
| move.side_flips_by_class.3_per_player_min | 20.02 | 24.23 | +4.21 |
| move.side_flips_by_class.3_share_pct | 10.30 | 9.43 | -0.87 |
| move.side_flips_cause.desired_per_player_min | 11.38 | 15.15 | +3.77 |
| move.side_flips_cause.filter_per_player_min | 16.80 | 17.94 | +1.15 |
| move.side_flips_cause.limiter_per_player_min | 1.76 | 2.57 | +0.81 |
| move.side_flips_cause.sampler_per_player_min | 1.70 | 1.93 | +0.23 |
| move.side_flips_per_player_min | 31.64 | 37.60 | +5.96 |
| move.side_flips_schmitt_per_player_min | 36.75 | 39.17 | +2.42 |
| move.side_flips_speed_ge3_per_player_min | 42.45 | 49.05 | +6.60 |
| move.side_flips_speed_lt3_per_player_min | 9.12 | 12.82 | +3.70 |
| move.speed_oscillation_pct | 4.26 | 4.48 | +0.23 |
| move.turn_rate_mean_deg_per_s | 100.4 | 103.0 | +2.56 |
| pass.attempts_per_10min | 114.3 | 146.4 | +32.13 |
| pass.clearances_per_10min | 1.33 | 6.16 | +4.83 |
| pass.completion.ground_pct | 93.23 | 92.15 | -1.09 |
| pass.completion.lofted_pct | 25 | 35.78 | +10.78 |
| pass.completion.switch_pct | 75 | 81.67 | +6.67 |
| pass.completion.through_pct | n/a | 87.22 | n/a |
| pass.completion_pct | 92.02 | 85.37 | -6.66 |
| pass.forward_share_pct | 66.41 | 58.07 | -8.35 |
| pass.ground_share_pct | 98.39 | 53.33 | -45.06 |
| pass.intercepted_pct | 7.38 | 11.53 | +4.16 |
| pass.lofted_share_pct | 1.61 | 8.72 | +7.11 |
| pass.mean_length_m | 9.26 | 12.74 | +3.48 |
| pass.restart_passes_per_10min | 26.15 | 14.99 | -11.16 |
| pass.switch_share_pct | 0.45 | 2.83 | +2.38 |
| pass.through_share_pct | 0 | 37.95 | +37.95 |
| press.closing_down_mean_s | 0.57 | 0.37 | -0.20 |
| press.closing_down_median_s | 0.38 | 0.14 | -0.24 |
| press.closing_down_unpressed_pct | 47.00 | 50.24 | +3.24 |
| press.pressure_share_pct | 32.61 | 29.42 | -3.19 |
| press.receptions_per_10min | 153.1 | 168.4 | +15.30 |
| punish.goal_pct_of_high_turnovers | 42.84 | 6.61 | -36.22 |
| punish.goals_within_10s_per_10min | 2.50 | 0.50 | -2.00 |
| punish.high_turnovers_won_per_10min | 5.33 | 7.66 | +2.33 |
| punish.shot_pct_of_high_turnovers | 97.62 | 47.51 | -50.11 |
| punish.shots_within_10s_per_10min | 5.66 | 3.66 | -2.00 |
| ref.advantages_played | 0 | 0 | +0.00 |
| ref.fouls | 0 | 0.17 | +0.17 |
| ref.fouls.challenge_per_10min | 0 | 0.17 | +0.17 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 0 | 0.17 | +0.17 |
| ref.penalties_awarded | 0 | 0 | +0.00 |
| ref.penalties_conceded | 0 | 0 | +0.00 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0 | 0 | +0.00 |
| ref.yellow_cards_per_10min | 0 | 0 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 6.70 | 7.44 | +0.74 |
| shape.attacking.anchor_dist_m.forward | 14.14 | 13.67 | -0.47 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.19 | 1.19 | -0.00 |
| shape.attacking.anchor_dist_m.midfielder | 14.29 | 18.04 | +3.74 |
| shape.attacking.anchor_dist_shape_m.defender | 6.50 | 6.97 | +0.46 |
| shape.attacking.anchor_dist_shape_m.forward | 9.78 | 9.43 | -0.36 |
| shape.attacking.anchor_dist_shape_m.midfielder | 8.72 | 12.71 | +3.99 |
| shape.attacking.bbox_area_m2 | 331.3 | 367.5 | +36.23 |
| shape.attacking.bbox_depth_m | 20.24 | 21.43 | +1.18 |
| shape.attacking.bbox_width_m | 15.72 | 16.88 | +1.16 |
| shape.attacking.length_m | 20.24 | 21.43 | +1.18 |
| shape.attacking.nearest_mate_mean_m | 10.44 | 11.00 | +0.56 |
| shape.attacking.nearest_mate_p10_m | 3.55 | 3.90 | +0.36 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 9.51 | 10.15 | +0.64 |
| shape.attacking.width_m | 15.72 | 16.88 | +1.16 |
| shape.defending.anchor_dist_m.defender | 6.81 | 7.55 | +0.73 |
| shape.defending.anchor_dist_m.forward | 16.56 | 16.37 | -0.19 |
| shape.defending.anchor_dist_m.goalkeeper | 1.36 | 1.38 | +0.02 |
| shape.defending.anchor_dist_m.midfielder | 12.96 | 16.44 | +3.48 |
| shape.defending.anchor_dist_shape_m.defender | 9.06 | 8.71 | -0.35 |
| shape.defending.anchor_dist_shape_m.forward | 9.59 | 9.76 | +0.18 |
| shape.defending.anchor_dist_shape_m.midfielder | 7.50 | 11.39 | +3.90 |
| shape.defending.bbox_area_m2 | 288.2 | 288.3 | +0.11 |
| shape.defending.bbox_depth_m | 16.81 | 17.56 | +0.75 |
| shape.defending.bbox_width_m | 16.55 | 16.15 | -0.40 |
| shape.defending.length_m | 16.81 | 17.56 | +0.75 |
| shape.defending.line_x_std_m | 5.02 | 5.26 | +0.24 |
| shape.defending.line_x_variance_m2 | 45.67 | 47.51 | +1.84 |
| shape.defending.nearest_mate_mean_m | 9.92 | 9.87 | -0.05 |
| shape.defending.nearest_mate_p10_m | 3.95 | 3.97 | +0.02 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 69.25 | 65.72 | -3.54 |
| shape.defending.stretch_m | 8.73 | 8.88 | +0.16 |
| shape.defending.swarm2_pct | 0.75 | 1.01 | +0.26 |
| shape.defending.swarm3_pct | 0 | 0 | +0.00 |
| shape.defending.width_m | 16.55 | 16.15 | -0.40 |
| shot.count | 38.17 | 16 | -22.17 |
| shot.goals_per_shot | 0.43 | 0.17 | -0.26 |
| shot.mean_distance_m | 11.86 | 10.91 | -0.95 |
| shot.outside_box_pct | 39.63 | 33.18 | -6.45 |
| shot.penalties | 0 | 0 | +0.00 |
| shot.per_10min | 38.15 | 15.99 | -22.16 |
| shot.sot_pct | 83.08 | 53.44 | -29.64 |
| shot.xg | 6.61 | 3.18 | -3.43 |
| shot.xg_per_10min | 6.61 | 3.18 | -3.43 |
| shot.xg_per_shot | 0.17 | 0.20 | +0.02 |
| support.carrier_pct_of_open_play | 26.69 | 21.85 | -4.83 |
| support.cluster_pct | 4.49 | 4.57 | +0.07 |
| support.depth_m | 22.31 | 22.54 | +0.23 |
| support.forward_options_mean | 0.21 | 0.23 | +0.02 |
| support.nearest_option_dist_m | 12.00 | 12.71 | +0.71 |
| support.open_options_mean | 1.33 | 1.26 | -0.07 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 71.12 | 67.53 | -3.58 |
| support.passes_completed_tracked | 102.2 | 119.3 | +17.17 |
| support.release_pass_completed_pct | 98.48 | 73.05 | -25.44 |
| support.releases_per_10min | 7.00 | 12.66 | +5.66 |
| support.run_abandon_per_10min | 0.33 | 0.17 | -0.17 |
| support.runs_in_behind_per_10min | 3.33 | 2.83 | -0.50 |
| support.ticks_with_le1_option_pct | 52.55 | 57.01 | +4.46 |
| support.width_m | 15.82 | 16.52 | +0.70 |
| trans.count_per_10min | 19.32 | 27.65 | +8.32 |
| trans.counterpress_pct | 31.37 | 40.10 | +8.73 |
| trans.forward_recovery_speed_mps_0_5s | 6.60 | 6.54 | -0.07 |
| trans.forward_sprint_share_0_5s | 64.20 | 62.00 | -2.20 |
| trans.forward_sprint_share_0_5s_7mps | 49.66 | 48.14 | -1.51 |
| trans.forwards_staying_high_mean | 0.62 | 0.70 | +0.08 |
| trans.in_shape_at_turnover_pct | 63.23 | 53.69 | -9.54 |
| trans.mid_recovery_speed_mps_0_5s | 6.43 | 6.43 | +0.01 |
| trans.mid_sprint_share_0_5s | 61.28 | 62.27 | +0.99 |
| trans.mid_sprint_share_0_5s_7mps | 49.18 | 49.74 | +0.56 |
| trans.outfield_stamina_end_permille | 955.1 | 875.7 | -79.42 |
| trans.pct_outfield_behind_ball_at_3s | 60.30 | 58.74 | -1.56 |
| trans.pct_outfield_behind_ball_at_6s | 66.90 | 69.92 | +3.02 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 14.50 | 16.77 | +2.27 |
| trans.time_to_shape_s | 0.97 | 1.00 | +0.04 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 34.60 | 26.53 | -8.06 |
| trans.time_to_shape_static_s | 0.51 | 0.80 | +0.30 |

Final hashes identical to baseline: false

## 5v5 professional vs professional (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 9.67 | 10 | +0.33 |
| aerial.headers_clear | 0.83 | 0.83 | +0.00 |
| aerial.headers_pass | 6.50 | 6.83 | +0.33 |
| aerial.headers_shot | 2.33 | 2.33 | +0.00 |
| aerial.jumps_gk | 16.50 | 10.33 | -6.17 |
| aerial.jumps_outfield | 18.67 | 16.83 | -1.83 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.02 | 0.02 | -0.00 |
| collision.any.depth_mean_m | 0.01 | 0.01 | -0.00 |
| collision.any.events_per_min | 2.77 | 1.40 | -1.37 |
| collision.any.stuck_mean_ticks | 24.02 | 22.81 | -1.21 |
| collision.any.stuck_pairs | 10.33 | 6.33 | -4.00 |
| collision.any.ticks_gt1cm_per_min | 9.87 | 3.77 | -6.10 |
| collision.any.ticks_per_min | 32.87 | 17.20 | -15.67 |
| collision.correction_vel_corrected_p50_mps | 0.52 | 0.62 | +0.10 |
| collision.correction_vel_corrected_p99_mps | 4.90 | 12.86 | +7.96 |
| collision.correction_vel_corrected_pct | 0.11 | 0.08 | -0.03 |
| collision.correction_vel_max_mps | 8.67 | 13.15 | +4.48 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.09 | 0.06 | -0.02 |
| collision.opponent.depth_max_m | 0.02 | 0.02 | -0.00 |
| collision.opponent.depth_mean_m | 0.01 | 0.01 | -0.00 |
| collision.opponent.events_per_min | 2.77 | 1.40 | -1.37 |
| collision.opponent.stuck_mean_ticks | 24.02 | 22.81 | -1.21 |
| collision.opponent.stuck_pairs | 10.33 | 6.33 | -4.00 |
| collision.opponent.ticks_gt1cm_per_min | 9.87 | 3.77 | -6.10 |
| collision.opponent.ticks_per_min | 32.87 | 17.20 | -15.67 |
| collision.teammate.depth_max_m | 0 | 0 | +0.00 |
| collision.teammate.depth_mean_m | 0 | 0 | +0.00 |
| collision.teammate.events_per_min | 0 | 0 | +0.00 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.teammate.ticks_per_min | 0 | 0 | +0.00 |
| collisions.depth.carrier_episode_mean_ticks | 13.28 | 19.06 | +5.77 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 1050.3 | 688 | -362.32 |
| collisions.depth.max_cm | 1.78 | 1.77 | -0.01 |
| collisions.depth.mean_cm | 0.69 | 0.65 | -0.04 |
| collisions.depth.onset_closing_speed_mean_mps | 1.16 | 1.38 | +0.21 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 1.16 | 1.38 | +0.21 |
| collisions.depth.restart_onset_episodes_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| contact.carrier_episodes_per_10min | 15.33 | 13.17 | -2.17 |
| contact.controlled_player_episodes_per_10min | 58.50 | 50.67 | -7.83 |
| contact.episodes_per_10min | 104.0 | 106.3 | +2.33 |
| contact.initiated_per_10min | 52.00 | 53.17 | +1.17 |
| contact.off_ball_episodes_per_10min | 73.33 | 80 | +6.67 |
| coord.cruise_over72_pct | 37.20 | 36.43 | -0.77 |
| coord.dual_chaser_pct_of_loose | 17.94 | 20.24 | +2.30 |
| coord.dual_chaser_ticks_per_min | 356.6 | 404.3 | +47.69 |
| coord.engagers3_pct_of_carrier_ticks | 0.01 | 0.04 | +0.03 |
| coord.engagers3_ticks_per_min | 0.08 | 0.28 | +0.20 |
| coord.mark_steal_per_defender_min | 0.23 | 0.37 | +0.14 |
| coord.max_simultaneous_chasers | 4 | 4.33 | +0.33 |
| def.interception_events_per_10min | 10.50 | 17.33 | +6.83 |
| def.interceptions_per_10min | 12.67 | 21.33 | +8.67 |
| def.tackle_attempts_per_10min | 4.50 | 15.17 | +10.67 |
| def.tackle_success_pct | 35.04 | 60.33 | +25.29 |
| def.tackles_won_per_10min | 1.50 | 8.67 | +7.17 |
| gk.catch_share_pct | 55.85 | 46.91 | -8.94 |
| gk.catches | 11.50 | 5 | -6.50 |
| gk.claims_non_save | 1.17 | 0.83 | -0.33 |
| gk.dive.count | 18 | 9.50 | -8.50 |
| gk.dive.down_max_ticks | 40.67 | 40.83 | +0.17 |
| gk.dive.down_mean_ticks | 22.88 | 17.19 | -5.69 |
| gk.dive.duration_max_ticks | 58.33 | 59 | +0.67 |
| gk.dive.duration_mean_ticks | 31.16 | 30.49 | -0.66 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0 | 0.17 | +0.17 |
| gk.dive.in_goal_scored_pct | 1.04 | 4.88 | +3.84 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 224.3 | 121.2 | -103.16 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 232.3 | 134.2 | -98.16 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 45.83 | 22.67 | -23.17 |
| gk.dive.live_ball_down_ticks | 278.2 | 156.8 | -121.33 |
| gk.dive.live_ball_down_ticks_per_10min | 278.2 | 156.8 | -121.33 |
| gk.dive.per_10min | 18.00 | 9.50 | -8.50 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 61.21 | 60.12 | -1.09 |
| gk.excursion_mean_s | 0.46 | 0.46 | +0.01 |
| gk.excursions_gt1s_per_10min | 0.33 | 0.33 | +0.00 |
| gk.gathers | 12.67 | 5.83 | -6.83 |
| gk.goals_conceded | 1.33 | 1 | -0.33 |
| gk.goals_conceded_gk_gt3m_off_line | 0.83 | 0.50 | -0.33 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 2.23 | 2.12 | -0.10 |
| gk.hands.hold_mean_s | 1.25 | 1.31 | +0.06 |
| gk.hands.holds | 12.17 | 5.33 | -6.83 |
| gk.line_dist_at_conceded_shot_mean_m | 1.94 | 2.10 | +0.16 |
| gk.line_dist_max_m | 6.29 | 6.69 | +0.41 |
| gk.line_dist_mean_m | 3.02 | 3.04 | +0.02 |
| gk.parries | 9 | 4.67 | -4.33 |
| gk.parry_central_rest_pct | 3.18 | 0 | -3.18 |
| gk.pct_outside_6yd | 0.10 | 0.10 | +0.01 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0 | 0 | +0.00 |
| gk.rush_count | 0.67 | 0.67 | +0.00 |
| gk.rush_per_10min | 0.67 | 0.67 | +0.00 |
| gk.saves | 20.50 | 10.33 | -10.17 |
| gk.tips_over | 0 | 0.67 | +0.67 |
| match.fouls | 0 | 0 | +0.00 |
| match.goals | 1.33 | 1 | -0.33 |
| match.offsides | 0.50 | 1.17 | +0.67 |
| match.passes_completed_pct | 89.04 | 87.38 | -1.66 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 27.17 | 16 | -11.17 |
| match.shots_on_target | 21.50 | 7.50 | -14.00 |
| move.accel_from_pos_mean_mps2 | 10.75 | 11.12 | +0.37 |
| move.accel_gt10_pct | 49.76 | 51.96 | +2.19 |
| move.accel_mean_mps2 | 10.74 | 11.06 | +0.32 |
| move.class_time_pct.0 | 12.27 | 12.36 | +0.09 |
| move.class_time_pct.1 | 7.49 | 7.64 | +0.15 |
| move.class_time_pct.2 | 65.34 | 66.12 | +0.79 |
| move.class_time_pct.3 | 14.90 | 13.88 | -1.02 |
| move.dspeed_max_mps_per_tick | 3.75 | 4.18 | +0.43 |
| move.heading_change_p95_deg_per_tick_gt3mps | 3.38 | 3.44 | +0.07 |
| move.heading_change_pct.0_10 | 99.47 | 99.40 | -0.07 |
| move.heading_change_pct.10_45 | 0.51 | 0.58 | +0.07 |
| move.heading_change_pct.45_90 | 0.02 | 0.02 | -0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | -0.00 |
| move.heading_sign_flips_per_player_min | 15.91 | 18.07 | +2.16 |
| move.lateral_accel_mean_mps2 | 8.07 | 8.43 | +0.36 |
| move.reversals_per_player_min | 0.01 | 0.01 | -0.00 |
| move.side_flips_by_class.0_per_player_min | 99.73 | 114.2 | +14.46 |
| move.side_flips_by_class.0_share_pct | 35.67 | 36.82 | +1.15 |
| move.side_flips_by_class.1_per_player_min | 44.98 | 48.34 | +3.36 |
| move.side_flips_by_class.1_share_pct | 9.84 | 9.69 | -0.15 |
| move.side_flips_by_class.2_per_player_min | 23.64 | 25.92 | +2.28 |
| move.side_flips_by_class.2_share_pct | 45.07 | 44.73 | -0.34 |
| move.side_flips_by_class.3_per_player_min | 21.69 | 24.21 | +2.52 |
| move.side_flips_by_class.3_share_pct | 9.43 | 8.76 | -0.67 |
| move.side_flips_cause.desired_per_player_min | 13.50 | 15.67 | +2.17 |
| move.side_flips_cause.filter_per_player_min | 16.88 | 18.70 | +1.82 |
| move.side_flips_cause.limiter_per_player_min | 2.30 | 2.02 | -0.28 |
| move.side_flips_cause.sampler_per_player_min | 1.60 | 1.93 | +0.34 |
| move.side_flips_per_player_min | 34.28 | 38.32 | +4.05 |
| move.side_flips_schmitt_per_player_min | 39.20 | 40.22 | +1.01 |
| move.side_flips_speed_ge3_per_player_min | 44.68 | 50.07 | +5.39 |
| move.side_flips_speed_lt3_per_player_min | 10.97 | 12.24 | +1.27 |
| move.speed_oscillation_pct | 4.26 | 4.57 | +0.31 |
| move.turn_rate_mean_deg_per_s | 98.35 | 103.6 | +5.30 |
| pass.attempts_per_10min | 140.7 | 167.3 | +26.67 |
| pass.clearances_per_10min | 5.50 | 4.83 | -0.67 |
| pass.completion.ground_pct | 95.90 | 93.09 | -2.81 |
| pass.completion.lofted_pct | 41.07 | 36.43 | -4.64 |
| pass.completion.switch_pct | 65.79 | 64.11 | -1.69 |
| pass.completion.through_pct | 93.68 | 88.24 | -5.44 |
| pass.completion_pct | 87.13 | 84.40 | -2.73 |
| pass.forward_share_pct | 65.17 | 57.52 | -7.65 |
| pass.ground_share_pct | 39.76 | 48.78 | +9.01 |
| pass.intercepted_pct | 8.97 | 12.89 | +3.92 |
| pass.lofted_share_pct | 13.66 | 11.97 | -1.69 |
| pass.mean_length_m | 13.39 | 12.37 | -1.02 |
| pass.restart_passes_per_10min | 13.17 | 14.67 | +1.50 |
| pass.switch_share_pct | 5.81 | 3.96 | -1.85 |
| pass.through_share_pct | 46.57 | 39.25 | -7.32 |
| press.closing_down_mean_s | 0.48 | 0.34 | -0.13 |
| press.closing_down_median_s | 0.24 | 0.13 | -0.11 |
| press.closing_down_unpressed_pct | 55.15 | 54.74 | -0.41 |
| press.pressure_share_pct | 23.53 | 23.02 | -0.51 |
| press.receptions_per_10min | 158.5 | 187.3 | +28.83 |
| punish.goal_pct_of_high_turnovers | 4.46 | 8.33 | +3.87 |
| punish.goals_within_10s_per_10min | 0.33 | 0.50 | +0.17 |
| punish.high_turnovers_won_per_10min | 4.50 | 7.67 | +3.17 |
| punish.shot_pct_of_high_turnovers | 63.43 | 42.14 | -21.29 |
| punish.shots_within_10s_per_10min | 3.50 | 3.17 | -0.33 |
| ref.advantages_played | 0 | 0 | +0.00 |
| ref.fouls | 0 | 0 | +0.00 |
| ref.fouls.challenge_per_10min | 0 | 0 | +0.00 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0 | 0 | +0.00 |
| ref.penalties_conceded | 0 | 0 | +0.00 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0 | 0 | +0.00 |
| ref.yellow_cards_per_10min | 0 | 0 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 7.98 | 7.25 | -0.72 |
| shape.attacking.anchor_dist_m.forward | 15.33 | 14.15 | -1.18 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.26 | 1.19 | -0.07 |
| shape.attacking.anchor_dist_m.midfielder | 17.26 | 16.57 | -0.69 |
| shape.attacking.anchor_dist_shape_m.defender | 7.18 | 7.16 | -0.02 |
| shape.attacking.anchor_dist_shape_m.forward | 10.46 | 10.22 | -0.24 |
| shape.attacking.anchor_dist_shape_m.midfielder | 12.30 | 11.13 | -1.17 |
| shape.attacking.bbox_area_m2 | 353.0 | 356.0 | +3.08 |
| shape.attacking.bbox_depth_m | 19.53 | 21.35 | +1.82 |
| shape.attacking.bbox_width_m | 17.08 | 16.27 | -0.81 |
| shape.attacking.length_m | 19.53 | 21.35 | +1.82 |
| shape.attacking.nearest_mate_mean_m | 10.57 | 10.79 | +0.22 |
| shape.attacking.nearest_mate_p10_m | 3.93 | 3.77 | -0.16 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 9.59 | 9.99 | +0.40 |
| shape.attacking.width_m | 17.08 | 16.27 | -0.81 |
| shape.defending.anchor_dist_m.defender | 7.76 | 7.36 | -0.40 |
| shape.defending.anchor_dist_m.forward | 15.03 | 16.45 | +1.42 |
| shape.defending.anchor_dist_m.goalkeeper | 1.38 | 1.42 | +0.04 |
| shape.defending.anchor_dist_m.midfielder | 16.04 | 15.61 | -0.43 |
| shape.defending.anchor_dist_shape_m.defender | 8.63 | 8.60 | -0.03 |
| shape.defending.anchor_dist_shape_m.forward | 9.92 | 10.38 | +0.46 |
| shape.defending.anchor_dist_shape_m.midfielder | 11.56 | 10.54 | -1.01 |
| shape.defending.bbox_area_m2 | 338.7 | 291.6 | -47.12 |
| shape.defending.bbox_depth_m | 19.88 | 17.75 | -2.13 |
| shape.defending.bbox_width_m | 16.65 | 16.10 | -0.56 |
| shape.defending.length_m | 19.88 | 17.75 | -2.13 |
| shape.defending.line_x_std_m | 6.19 | 5.67 | -0.52 |
| shape.defending.line_x_variance_m2 | 61.39 | 53.46 | -7.93 |
| shape.defending.nearest_mate_mean_m | 10.63 | 9.82 | -0.81 |
| shape.defending.nearest_mate_p10_m | 4.22 | 3.55 | -0.67 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 66.86 | 64.91 | -1.94 |
| shape.defending.stretch_m | 9.65 | 8.96 | -0.70 |
| shape.defending.swarm2_pct | 0.28 | 0.49 | +0.21 |
| shape.defending.swarm3_pct | 0 | 0 | +0.00 |
| shape.defending.width_m | 16.65 | 16.10 | -0.56 |
| shot.count | 27.17 | 16 | -11.17 |
| shot.goals_per_shot | 0.05 | 0.06 | +0.01 |
| shot.mean_distance_m | 12.95 | 11.27 | -1.67 |
| shot.outside_box_pct | 55.93 | 43.36 | -12.57 |
| shot.penalties | 0 | 0 | +0.00 |
| shot.per_10min | 27.17 | 16 | -11.17 |
| shot.sot_pct | 79.01 | 46.43 | -32.57 |
| shot.xg | 3.86 | 2.91 | -0.96 |
| shot.xg_per_10min | 3.86 | 2.91 | -0.96 |
| shot.xg_per_shot | 0.14 | 0.18 | +0.04 |
| support.carrier_pct_of_open_play | 19.74 | 21.08 | +1.34 |
| support.cluster_pct | 5.14 | 6.19 | +1.05 |
| support.depth_m | 20.89 | 21.94 | +1.05 |
| support.forward_options_mean | 0.27 | 0.24 | -0.03 |
| support.nearest_option_dist_m | 12.32 | 12.52 | +0.19 |
| support.open_options_mean | 1.39 | 1.29 | -0.10 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 67.97 | 66.50 | -1.46 |
| support.passes_completed_tracked | 111.3 | 135.2 | +23.83 |
| support.release_pass_completed_pct | 81.00 | 70.59 | -10.41 |
| support.releases_per_10min | 12.67 | 20.17 | +7.50 |
| support.run_abandon_per_10min | 0 | 0.17 | +0.17 |
| support.runs_in_behind_per_10min | 2.83 | 4.33 | +1.50 |
| support.ticks_with_le1_option_pct | 50.49 | 55.85 | +5.36 |
| support.width_m | 16.78 | 15.55 | -1.24 |
| trans.count_per_10min | 25.50 | 28.67 | +3.17 |
| trans.counterpress_pct | 33.64 | 45.12 | +11.48 |
| trans.forward_recovery_speed_mps_0_5s | 6.64 | 6.38 | -0.26 |
| trans.forward_sprint_share_0_5s | 65.53 | 60.82 | -4.71 |
| trans.forward_sprint_share_0_5s_7mps | 51.96 | 45.81 | -6.15 |
| trans.forwards_staying_high_mean | 0.66 | 0.72 | +0.06 |
| trans.in_shape_at_turnover_pct | 82.41 | 55.75 | -26.66 |
| trans.mid_recovery_speed_mps_0_5s | 6.35 | 6.31 | -0.04 |
| trans.mid_sprint_share_0_5s | 61.02 | 60.47 | -0.55 |
| trans.mid_sprint_share_0_5s_7mps | 49.94 | 47.24 | -2.70 |
| trans.outfield_stamina_end_permille | 872.7 | 804.5 | -68.17 |
| trans.pct_outfield_behind_ball_at_3s | 67.17 | 63.44 | -3.73 |
| trans.pct_outfield_behind_ball_at_6s | 72.19 | 65.59 | -6.60 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 13.80 | 17.38 | +3.59 |
| trans.time_to_shape_s | 0.42 | 0.86 | +0.44 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 19.34 | 24.86 | +5.52 |
| trans.time_to_shape_static_s | 0.22 | 0.76 | +0.54 |

Final hashes identical to baseline: false

## 5v5 world_class vs world_class (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 8 | 7.83 | -0.17 |
| aerial.headers_clear | 0.83 | 1.17 | +0.33 |
| aerial.headers_pass | 4.50 | 3 | -1.50 |
| aerial.headers_shot | 2.67 | 3.67 | +1.00 |
| aerial.jumps_gk | 17.33 | 10.50 | -6.83 |
| aerial.jumps_outfield | 17.67 | 17.83 | +0.17 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.02 | 0.06 | +0.05 |
| collision.any.depth_mean_m | 0.01 | 0.01 | +0.00 |
| collision.any.events_per_min | 1.63 | 2.36 | +0.73 |
| collision.any.stuck_mean_ticks | 24.03 | 23.21 | -0.82 |
| collision.any.stuck_pairs | 6.67 | 6 | -0.67 |
| collision.any.ticks_gt1cm_per_min | 4.20 | 6.79 | +2.59 |
| collision.any.ticks_per_min | 19.30 | 21.87 | +2.57 |
| collision.correction_vel_corrected_p50_mps | 0.54 | 0.73 | +0.19 |
| collision.correction_vel_corrected_p99_mps | 12.84 | 13.16 | +0.32 |
| collision.correction_vel_corrected_pct | 0.08 | 0.09 | +0.02 |
| collision.correction_vel_max_mps | 13.17 | 14.00 | +0.84 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.06 | 0.08 | +0.02 |
| collision.opponent.depth_max_m | 0.02 | 0.06 | +0.05 |
| collision.opponent.depth_mean_m | 0.01 | 0.01 | +0.00 |
| collision.opponent.events_per_min | 1.60 | 2.33 | +0.73 |
| collision.opponent.stuck_mean_ticks | 24.03 | 23.21 | -0.82 |
| collision.opponent.stuck_pairs | 6.67 | 6 | -0.67 |
| collision.opponent.ticks_gt1cm_per_min | 4.20 | 6.79 | +2.59 |
| collision.opponent.ticks_per_min | 19.10 | 21.87 | +2.77 |
| collision.teammate.depth_max_m | 0.00 | 0.02 | +0.02 |
| collision.teammate.depth_mean_m | 0.00 | 0.01 | +0.01 |
| collision.teammate.events_per_min | 0.02 | 0.02 | +0.00 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0 | 0.12 | +0.12 |
| collision.teammate.ticks_per_min | 0.10 | 0.13 | +0.03 |
| collisions.depth.carrier_episode_mean_ticks | 11.70 | 10.87 | -0.83 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 1 | +1.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 2 | +2.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 733.9 | 836.2 | +102.32 |
| collisions.depth.max_cm | 1.51 | 6.03 | +4.52 |
| collisions.depth.mean_cm | 0.61 | 0.77 | +0.15 |
| collisions.depth.onset_closing_speed_deep_mean_mps | n/a | 3.39 | n/a |
| collisions.depth.onset_closing_speed_mean_mps | 2.23 | 1.50 | -0.73 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 2.23 | 1.45 | -0.78 |
| collisions.depth.restart_onset_episodes_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 1 | +1.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 2 | +2.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0 | 1 | +1.00 |
| collisions.depth.ticks_gt5cm_per_10min | 0 | 2 | +2.00 |
| contact.carrier_episodes_per_10min | 11.00 | 12.15 | +1.15 |
| contact.controlled_player_episodes_per_10min | 48.16 | 56.23 | +8.07 |
| contact.episodes_per_10min | 97.31 | 113.5 | +16.15 |
| contact.initiated_per_10min | 48.66 | 56.73 | +8.07 |
| contact.off_ball_episodes_per_10min | 75.32 | 89.17 | +13.85 |
| coord.cruise_over72_pct | 37.84 | 35.79 | -2.05 |
| coord.dual_chaser_pct_of_loose | 16.15 | 19.30 | +3.16 |
| coord.dual_chaser_ticks_per_min | 333.1 | 394.5 | +61.31 |
| coord.engagers3_pct_of_carrier_ticks | 0.01 | 0.05 | +0.04 |
| coord.engagers3_ticks_per_min | 0.07 | 0.37 | +0.30 |
| coord.mark_steal_per_defender_min | 0.27 | 0.25 | -0.02 |
| coord.max_simultaneous_chasers | 4.33 | 4.33 | +0.00 |
| def.interception_events_per_10min | 7.66 | 10.81 | +3.15 |
| def.interceptions_per_10min | 11.83 | 13.31 | +1.48 |
| def.tackle_attempts_per_10min | 8.00 | 17.97 | +9.97 |
| def.tackle_success_pct | 67.15 | 68.75 | +1.61 |
| def.tackles_won_per_10min | 5.17 | 12.31 | +7.15 |
| gk.catch_share_pct | 56.78 | 42.80 | -13.98 |
| gk.catches | 11.67 | 5 | -6.67 |
| gk.claims_non_save | 1.67 | 2.17 | +0.50 |
| gk.dive.count | 18.33 | 11.50 | -6.83 |
| gk.dive.down_max_ticks | 35.67 | 44 | +8.33 |
| gk.dive.down_mean_ticks | 23.01 | 18.46 | -4.54 |
| gk.dive.duration_max_ticks | 47.67 | 64.50 | +16.83 |
| gk.dive.duration_mean_ticks | 31.47 | 29.85 | -1.62 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0 | 0 | +0.00 |
| gk.dive.in_goal_scored_pct | 2.63 | 9.94 | +7.30 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 229.3 | 159.0 | -70.24 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 240.1 | 173.0 | -67.09 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 44.49 | 23.44 | -21.05 |
| gk.dive.live_ball_down_ticks | 284.7 | 196.8 | -87.83 |
| gk.dive.live_ball_down_ticks_per_10min | 284.6 | 196.5 | -88.14 |
| gk.dive.per_10min | 18.33 | 11.48 | -6.85 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 61.17 | 58.22 | -2.95 |
| gk.excursion_mean_s | 0.40 | 0.12 | -0.28 |
| gk.excursions_gt1s_per_10min | 0.17 | 0 | -0.17 |
| gk.gathers | 13.33 | 7.17 | -6.17 |
| gk.goals_conceded | 1.83 | 2.83 | +1.00 |
| gk.goals_conceded_gk_gt3m_off_line | 1 | 1.83 | +0.83 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.88 | 1.94 | +0.05 |
| gk.hands.hold_mean_s | 1.18 | 1.15 | -0.03 |
| gk.hands.holds | 12.67 | 6.17 | -6.50 |
| gk.line_dist_at_conceded_shot_mean_m | 1.98 | 3.25 | +1.28 |
| gk.line_dist_max_m | 5.83 | 5.57 | -0.25 |
| gk.line_dist_mean_m | 3.03 | 3.05 | +0.02 |
| gk.parries | 8.83 | 6 | -2.83 |
| gk.parry_central_rest_pct | 3.33 | 7.54 | +4.21 |
| gk.pct_outside_6yd | 0.07 | 0.04 | -0.03 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0.17 | 0.17 | +0.00 |
| gk.rush_count | 0.33 | 0.50 | +0.17 |
| gk.rush_per_10min | 0.33 | 0.50 | +0.17 |
| gk.saves | 20.50 | 11.50 | -9.00 |
| gk.tips_over | 0 | 0.50 | +0.50 |
| match.fouls | 0.17 | 0.50 | +0.33 |
| match.goals | 1.83 | 2.83 | +1.00 |
| match.offsides | 1 | 1.33 | +0.33 |
| match.passes_completed_pct | 90.06 | 89.30 | -0.76 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 25.50 | 16.83 | -8.67 |
| match.shots_on_target | 21.33 | 10.83 | -10.50 |
| move.accel_from_pos_mean_mps2 | 10.86 | 11.39 | +0.53 |
| move.accel_gt10_pct | 50.76 | 53.29 | +2.53 |
| move.accel_mean_mps2 | 10.84 | 11.33 | +0.49 |
| move.class_time_pct.0 | 12.07 | 12.41 | +0.34 |
| move.class_time_pct.1 | 7.53 | 7.62 | +0.10 |
| move.class_time_pct.2 | 66.07 | 65.25 | -0.82 |
| move.class_time_pct.3 | 14.34 | 14.71 | +0.38 |
| move.dspeed_max_mps_per_tick | 3.85 | 4.38 | +0.52 |
| move.heading_change_p95_deg_per_tick_gt3mps | 3.41 | 3.48 | +0.07 |
| move.heading_change_pct.0_10 | 99.45 | 99.35 | -0.10 |
| move.heading_change_pct.10_45 | 0.53 | 0.62 | +0.09 |
| move.heading_change_pct.45_90 | 0.02 | 0.03 | +0.01 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 16.71 | 20.61 | +3.90 |
| move.lateral_accel_mean_mps2 | 8.15 | 8.61 | +0.46 |
| move.reversals_per_player_min | 0.01 | 0.01 | +0.01 |
| move.side_flips_by_class.0_per_player_min | 110.0 | 125.8 | +15.75 |
| move.side_flips_by_class.0_share_pct | 36.78 | 37.69 | +0.91 |
| move.side_flips_by_class.1_per_player_min | 45.69 | 49.01 | +3.31 |
| move.side_flips_by_class.1_share_pct | 9.53 | 9.03 | -0.50 |
| move.side_flips_by_class.2_per_player_min | 24.16 | 28.24 | +4.08 |
| move.side_flips_by_class.2_share_pct | 44.24 | 44.47 | +0.23 |
| move.side_flips_by_class.3_per_player_min | 23.82 | 24.83 | +1.01 |
| move.side_flips_by_class.3_share_pct | 9.45 | 8.81 | -0.64 |
| move.side_flips_cause.desired_per_player_min | 14.79 | 17.75 | +2.95 |
| move.side_flips_cause.filter_per_player_min | 17.56 | 19.27 | +1.71 |
| move.side_flips_cause.limiter_per_player_min | 2.09 | 2.25 | +0.16 |
| move.side_flips_cause.sampler_per_player_min | 1.63 | 2.16 | +0.53 |
| move.side_flips_per_player_min | 36.08 | 41.43 | +5.35 |
| move.side_flips_schmitt_per_player_min | 40.03 | 41.90 | +1.87 |
| move.side_flips_speed_ge3_per_player_min | 46.75 | 53.85 | +7.10 |
| move.side_flips_speed_lt3_per_player_min | 11.89 | 14.39 | +2.49 |
| move.speed_oscillation_pct | 4.45 | 4.72 | +0.27 |
| move.turn_rate_mean_deg_per_s | 100.2 | 106.5 | +6.29 |
| pass.attempts_per_10min | 161.8 | 183.9 | +22.05 |
| pass.clearances_per_10min | 2.50 | 3.16 | +0.66 |
| pass.completion.ground_pct | 94.15 | 92.35 | -1.81 |
| pass.completion.lofted_pct | 42.10 | 48.66 | +6.56 |
| pass.completion.switch_pct | 69.93 | 81.15 | +11.22 |
| pass.completion.through_pct | 93.50 | 92.77 | -0.73 |
| pass.completion_pct | 87.81 | 88.68 | +0.87 |
| pass.forward_share_pct | 64.76 | 57.20 | -7.57 |
| pass.ground_share_pct | 45.48 | 49.73 | +4.25 |
| pass.intercepted_pct | 7.38 | 7.25 | -0.13 |
| pass.lofted_share_pct | 11.27 | 8.87 | -2.40 |
| pass.mean_length_m | 13.70 | 12.40 | -1.30 |
| pass.restart_passes_per_10min | 13.33 | 15.14 | +1.81 |
| pass.switch_share_pct | 5.75 | 2.34 | -3.41 |
| pass.through_share_pct | 43.25 | 41.40 | -1.85 |
| press.closing_down_mean_s | 0.37 | 0.35 | -0.03 |
| press.closing_down_median_s | 0.18 | 0.09 | -0.09 |
| press.closing_down_unpressed_pct | 63.52 | 60.19 | -3.33 |
| press.pressure_share_pct | 18.29 | 20.79 | +2.50 |
| press.receptions_per_10min | 176.5 | 202.3 | +25.85 |
| punish.goal_pct_of_high_turnovers | 16.67 | 7.38 | -9.29 |
| punish.goals_within_10s_per_10min | 0.67 | 0.83 | +0.17 |
| punish.high_turnovers_won_per_10min | 4.50 | 7.65 | +3.15 |
| punish.shot_pct_of_high_turnovers | 81.94 | 47.70 | -34.25 |
| punish.shots_within_10s_per_10min | 3.67 | 4.33 | +0.66 |
| ref.advantages_played | 0.17 | 0.50 | +0.33 |
| ref.fouls | 0.17 | 0.50 | +0.33 |
| ref.fouls.challenge_per_10min | 0.17 | 0.50 | +0.33 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 0.17 | 0.50 | +0.33 |
| ref.penalties_awarded | 0 | 0 | +0.00 |
| ref.penalties_conceded | 0 | 0 | +0.00 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0 | 0 | +0.00 |
| ref.yellow_cards_per_10min | 0 | 0 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 7.83 | 7.34 | -0.49 |
| shape.attacking.anchor_dist_m.forward | 15.01 | 13.78 | -1.23 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.26 | 1.17 | -0.09 |
| shape.attacking.anchor_dist_m.midfielder | 16.19 | 17.34 | +1.15 |
| shape.attacking.anchor_dist_shape_m.defender | 6.88 | 7.38 | +0.51 |
| shape.attacking.anchor_dist_shape_m.forward | 10.24 | 9.70 | -0.54 |
| shape.attacking.anchor_dist_shape_m.midfielder | 11.22 | 11.77 | +0.55 |
| shape.attacking.bbox_area_m2 | 342.7 | 359.5 | +16.80 |
| shape.attacking.bbox_depth_m | 19.19 | 21.58 | +2.39 |
| shape.attacking.bbox_width_m | 17.03 | 16.14 | -0.89 |
| shape.attacking.length_m | 19.19 | 21.58 | +2.39 |
| shape.attacking.nearest_mate_mean_m | 10.56 | 10.86 | +0.30 |
| shape.attacking.nearest_mate_p10_m | 3.96 | 3.72 | -0.24 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 9.51 | 10.01 | +0.50 |
| shape.attacking.width_m | 17.03 | 16.14 | -0.89 |
| shape.defending.anchor_dist_m.defender | 7.26 | 7.30 | +0.04 |
| shape.defending.anchor_dist_m.forward | 14.55 | 16.96 | +2.41 |
| shape.defending.anchor_dist_m.goalkeeper | 1.35 | 1.40 | +0.05 |
| shape.defending.anchor_dist_m.midfielder | 15.24 | 15.26 | +0.03 |
| shape.defending.anchor_dist_shape_m.defender | 8.06 | 8.85 | +0.79 |
| shape.defending.anchor_dist_shape_m.forward | 9.42 | 9.98 | +0.56 |
| shape.defending.anchor_dist_shape_m.midfielder | 10.83 | 10.00 | -0.83 |
| shape.defending.bbox_area_m2 | 334.6 | 280.2 | -54.45 |
| shape.defending.bbox_depth_m | 20.20 | 17.16 | -3.04 |
| shape.defending.bbox_width_m | 16.19 | 15.65 | -0.54 |
| shape.defending.length_m | 20.20 | 17.16 | -3.04 |
| shape.defending.line_x_std_m | 6.25 | 5.18 | -1.07 |
| shape.defending.line_x_variance_m2 | 60.38 | 46.53 | -13.84 |
| shape.defending.nearest_mate_mean_m | 10.60 | 9.61 | -1.00 |
| shape.defending.nearest_mate_p10_m | 4.33 | 3.68 | -0.65 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 66.56 | 66.82 | +0.26 |
| shape.defending.stretch_m | 9.61 | 8.66 | -0.95 |
| shape.defending.swarm2_pct | 0.11 | 0.63 | +0.51 |
| shape.defending.swarm3_pct | 0 | 0 | +0.00 |
| shape.defending.width_m | 16.19 | 15.65 | -0.54 |
| shot.count | 25.50 | 16.83 | -8.67 |
| shot.goals_per_shot | 0.07 | 0.17 | +0.10 |
| shot.mean_distance_m | 13.57 | 10.60 | -2.97 |
| shot.outside_box_pct | 67.27 | 27.39 | -39.88 |
| shot.penalties | 0 | 0 | +0.00 |
| shot.per_10min | 25.49 | 16.80 | -8.69 |
| shot.sot_pct | 83.86 | 65.44 | -18.42 |
| shot.xg | 3.38 | 3.43 | +0.06 |
| shot.xg_per_10min | 3.37 | 3.42 | +0.05 |
| shot.xg_per_shot | 0.13 | 0.20 | +0.07 |
| support.carrier_pct_of_open_play | 18.83 | 20.42 | +1.59 |
| support.cluster_pct | 4.66 | 5.68 | +1.02 |
| support.depth_m | 20.56 | 22.43 | +1.86 |
| support.forward_options_mean | 0.30 | 0.23 | -0.07 |
| support.nearest_option_dist_m | 12.23 | 12.83 | +0.61 |
| support.open_options_mean | 1.49 | 1.33 | -0.17 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 74.82 | 74.48 | -0.34 |
| support.passes_completed_tracked | 129.8 | 155.3 | +25.50 |
| support.release_pass_completed_pct | 77.99 | 78.14 | +0.15 |
| support.releases_per_10min | 15.83 | 21.30 | +5.47 |
| support.run_abandon_per_10min | 0 | 0.33 | +0.33 |
| support.runs_in_behind_per_10min | 2.33 | 4.50 | +2.16 |
| support.ticks_with_le1_option_pct | 47.31 | 54.68 | +7.37 |
| support.width_m | 16.49 | 15.97 | -0.52 |
| trans.count_per_10min | 26.16 | 25.45 | -0.71 |
| trans.counterpress_pct | 30.02 | 41.73 | +11.71 |
| trans.forward_recovery_speed_mps_0_5s | 6.39 | 6.46 | +0.07 |
| trans.forward_sprint_share_0_5s | 62.52 | 61.61 | -0.90 |
| trans.forward_sprint_share_0_5s_7mps | 47.38 | 46.91 | -0.47 |
| trans.forwards_staying_high_mean | 0.78 | 0.74 | -0.04 |
| trans.in_shape_at_turnover_pct | 77.88 | 58.59 | -19.30 |
| trans.mid_recovery_speed_mps_0_5s | 6.33 | 6.26 | -0.07 |
| trans.mid_sprint_share_0_5s | 62.18 | 59.70 | -2.49 |
| trans.mid_sprint_share_0_5s_7mps | 50.82 | 47.45 | -3.36 |
| trans.outfield_stamina_end_permille | 757.8 | 822.3 | +64.50 |
| trans.pct_outfield_behind_ball_at_3s | 66.69 | 62.65 | -4.05 |
| trans.pct_outfield_behind_ball_at_6s | 65.47 | 72.21 | +6.74 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 11.59 | 12.75 | +1.16 |
| trans.time_to_shape_s | 0.55 | 0.90 | +0.36 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 19.81 | 21.21 | +1.41 |
| trans.time_to_shape_static_s | 0.19 | 0.77 | +0.58 |

Final hashes identical to baseline: false

## 5v5 legendary vs legendary (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 8 | 10.33 | +2.33 |
| aerial.headers_clear | 0.83 | 1.50 | +0.67 |
| aerial.headers_pass | 4.50 | 5.33 | +0.83 |
| aerial.headers_shot | 2.67 | 3.50 | +0.83 |
| aerial.jumps_gk | 17.33 | 7.17 | -10.17 |
| aerial.jumps_outfield | 17.67 | 19.67 | +2.00 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.02 | 0.02 | +0.01 |
| collision.any.depth_mean_m | 0.01 | 0.01 | +0.00 |
| collision.any.events_per_min | 1.63 | 2.30 | +0.67 |
| collision.any.stuck_mean_ticks | 24.03 | 25.61 | +1.58 |
| collision.any.stuck_pairs | 6.67 | 10 | +3.33 |
| collision.any.ticks_gt1cm_per_min | 4.20 | 8.17 | +3.97 |
| collision.any.ticks_per_min | 19.30 | 31.46 | +12.17 |
| collision.correction_vel_corrected_p50_mps | 0.54 | 0.57 | +0.03 |
| collision.correction_vel_corrected_p99_mps | 12.84 | 12.50 | -0.34 |
| collision.correction_vel_corrected_pct | 0.08 | 0.11 | +0.04 |
| collision.correction_vel_max_mps | 13.17 | 13.46 | +0.29 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.06 | 0.08 | +0.02 |
| collision.opponent.depth_max_m | 0.02 | 0.02 | +0.01 |
| collision.opponent.depth_mean_m | 0.01 | 0.01 | +0.00 |
| collision.opponent.events_per_min | 1.60 | 2.27 | +0.67 |
| collision.opponent.stuck_mean_ticks | 24.03 | 25.61 | +1.58 |
| collision.opponent.stuck_pairs | 6.67 | 10 | +3.33 |
| collision.opponent.ticks_gt1cm_per_min | 4.20 | 8.17 | +3.97 |
| collision.opponent.ticks_per_min | 19.10 | 31.46 | +12.37 |
| collision.teammate.depth_max_m | 0.00 | 0.00 | +0.00 |
| collision.teammate.depth_mean_m | 0.00 | 0.00 | +0.00 |
| collision.teammate.events_per_min | 0.02 | 0.02 | -0.00 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0 | 0.05 | +0.05 |
| collision.teammate.ticks_per_min | 0.10 | 0.07 | -0.03 |
| collisions.depth.carrier_episode_mean_ticks | 11.70 | 9.99 | -1.71 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 733.9 | 887.6 | +153.74 |
| collisions.depth.max_cm | 1.51 | 2.04 | +0.53 |
| collisions.depth.mean_cm | 0.61 | 0.71 | +0.09 |
| collisions.depth.onset_closing_speed_mean_mps | 2.23 | 1.46 | -0.77 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 2.23 | 1.46 | -0.77 |
| collisions.depth.restart_onset_episodes_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| contact.carrier_episodes_per_10min | 11.00 | 12.33 | +1.34 |
| contact.controlled_player_episodes_per_10min | 48.16 | 57.66 | +9.51 |
| contact.episodes_per_10min | 97.31 | 108.3 | +11.02 |
| contact.initiated_per_10min | 48.66 | 54.16 | +5.51 |
| contact.off_ball_episodes_per_10min | 75.32 | 83.66 | +8.35 |
| coord.cruise_over72_pct | 37.84 | 35.99 | -1.85 |
| coord.dual_chaser_pct_of_loose | 16.15 | 18.36 | +2.21 |
| coord.dual_chaser_ticks_per_min | 333.1 | 383.7 | +50.55 |
| coord.engagers3_pct_of_carrier_ticks | 0.01 | 0.03 | +0.02 |
| coord.engagers3_ticks_per_min | 0.07 | 0.23 | +0.17 |
| coord.mark_steal_per_defender_min | 0.27 | 0.34 | +0.07 |
| coord.max_simultaneous_chasers | 4.33 | 4.17 | -0.17 |
| def.interception_events_per_10min | 7.66 | 14.83 | +7.17 |
| def.interceptions_per_10min | 11.83 | 16.83 | +5.00 |
| def.tackle_attempts_per_10min | 8.00 | 21.83 | +13.83 |
| def.tackle_success_pct | 67.15 | 66.57 | -0.58 |
| def.tackles_won_per_10min | 5.17 | 14.50 | +9.33 |
| gk.catch_share_pct | 56.78 | 50.13 | -6.65 |
| gk.catches | 11.67 | 4.83 | -6.83 |
| gk.claims_non_save | 1.67 | 1.17 | -0.50 |
| gk.dive.count | 18.33 | 10.33 | -8.00 |
| gk.dive.down_max_ticks | 35.67 | 39.50 | +3.83 |
| gk.dive.down_mean_ticks | 23.01 | 20.65 | -2.36 |
| gk.dive.duration_max_ticks | 47.67 | 55.83 | +8.17 |
| gk.dive.duration_mean_ticks | 31.47 | 28.57 | -2.90 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0 | 0 | +0.00 |
| gk.dive.in_goal_scored_pct | 2.63 | 13.44 | +10.81 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 229.3 | 122.7 | -106.62 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 240.1 | 132.8 | -107.29 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 44.49 | 23.17 | -21.33 |
| gk.dive.live_ball_down_ticks | 284.7 | 156 | -128.67 |
| gk.dive.live_ball_down_ticks_per_10min | 284.6 | 156.0 | -128.61 |
| gk.dive.per_10min | 18.33 | 10.33 | -8.00 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 61.17 | 59.92 | -1.25 |
| gk.excursion_mean_s | 0.40 | 0.35 | -0.06 |
| gk.excursions_gt1s_per_10min | 0.17 | 0.17 | +0.00 |
| gk.gathers | 13.33 | 6 | -7.33 |
| gk.goals_conceded | 1.83 | 3.17 | +1.33 |
| gk.goals_conceded_gk_gt3m_off_line | 1 | 2.17 | +1.17 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.88 | 1.97 | +0.09 |
| gk.hands.hold_mean_s | 1.18 | 1.39 | +0.21 |
| gk.hands.holds | 12.67 | 5.67 | -7.00 |
| gk.line_dist_at_conceded_shot_mean_m | 1.98 | 3.25 | +1.28 |
| gk.line_dist_max_m | 5.83 | 6.34 | +0.51 |
| gk.line_dist_mean_m | 3.03 | 3.05 | +0.03 |
| gk.parries | 8.83 | 4.33 | -4.50 |
| gk.parry_central_rest_pct | 3.33 | 0 | -3.33 |
| gk.pct_outside_6yd | 0.07 | 0.08 | +0.01 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0.17 | 0 | -0.17 |
| gk.rush_count | 0.33 | 0.83 | +0.50 |
| gk.rush_per_10min | 0.33 | 0.83 | +0.50 |
| gk.saves | 20.50 | 9.50 | -11.00 |
| gk.tips_over | 0 | 0.33 | +0.33 |
| match.fouls | 0.17 | 0.17 | +0.00 |
| match.goals | 1.83 | 3.17 | +1.33 |
| match.offsides | 1 | 0.83 | -0.17 |
| match.passes_completed_pct | 90.06 | 88.15 | -1.91 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 25.50 | 15.50 | -10.00 |
| match.shots_on_target | 21.33 | 11.33 | -10.00 |
| move.accel_from_pos_mean_mps2 | 10.86 | 11.34 | +0.48 |
| move.accel_gt10_pct | 50.76 | 53.25 | +2.49 |
| move.accel_mean_mps2 | 10.84 | 11.27 | +0.44 |
| move.class_time_pct.0 | 12.07 | 12.64 | +0.58 |
| move.class_time_pct.1 | 7.53 | 7.54 | +0.01 |
| move.class_time_pct.2 | 66.07 | 65.21 | -0.85 |
| move.class_time_pct.3 | 14.34 | 14.60 | +0.26 |
| move.dspeed_max_mps_per_tick | 3.85 | 4.26 | +0.41 |
| move.heading_change_p95_deg_per_tick_gt3mps | 3.41 | 3.46 | +0.06 |
| move.heading_change_pct.0_10 | 99.45 | 99.37 | -0.08 |
| move.heading_change_pct.10_45 | 0.53 | 0.60 | +0.08 |
| move.heading_change_pct.45_90 | 0.02 | 0.03 | +0.01 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 16.71 | 20.41 | +3.71 |
| move.lateral_accel_mean_mps2 | 8.15 | 8.54 | +0.40 |
| move.reversals_per_player_min | 0.01 | 0.02 | +0.01 |
| move.side_flips_by_class.0_per_player_min | 110.0 | 121.6 | +11.56 |
| move.side_flips_by_class.0_share_pct | 36.78 | 37.55 | +0.77 |
| move.side_flips_by_class.1_per_player_min | 45.69 | 47.46 | +1.76 |
| move.side_flips_by_class.1_share_pct | 9.53 | 8.72 | -0.81 |
| move.side_flips_by_class.2_per_player_min | 24.16 | 27.72 | +3.56 |
| move.side_flips_by_class.2_share_pct | 44.24 | 44.15 | -0.09 |
| move.side_flips_by_class.3_per_player_min | 23.82 | 26.86 | +3.04 |
| move.side_flips_by_class.3_share_pct | 9.45 | 9.58 | +0.13 |
| move.side_flips_cause.desired_per_player_min | 14.79 | 17.32 | +2.53 |
| move.side_flips_cause.filter_per_player_min | 17.56 | 19.03 | +1.47 |
| move.side_flips_cause.limiter_per_player_min | 2.09 | 2.25 | +0.15 |
| move.side_flips_cause.sampler_per_player_min | 1.63 | 2.34 | +0.71 |
| move.side_flips_per_player_min | 36.08 | 40.94 | +4.86 |
| move.side_flips_schmitt_per_player_min | 40.03 | 41.33 | +1.30 |
| move.side_flips_speed_ge3_per_player_min | 46.75 | 52.93 | +6.18 |
| move.side_flips_speed_lt3_per_player_min | 11.89 | 14.88 | +2.99 |
| move.speed_oscillation_pct | 4.45 | 4.67 | +0.22 |
| move.turn_rate_mean_deg_per_s | 100.2 | 106.2 | +5.94 |
| pass.attempts_per_10min | 161.8 | 182.8 | +21.02 |
| pass.clearances_per_10min | 2.50 | 1.83 | -0.67 |
| pass.completion.ground_pct | 94.15 | 95.21 | +1.06 |
| pass.completion.lofted_pct | 42.10 | 46.41 | +4.31 |
| pass.completion.switch_pct | 69.93 | 43.57 | -26.36 |
| pass.completion.through_pct | 93.50 | 88.58 | -4.92 |
| pass.completion_pct | 87.81 | 86.88 | -0.92 |
| pass.forward_share_pct | 64.76 | 56.89 | -7.87 |
| pass.ground_share_pct | 45.48 | 49.54 | +4.05 |
| pass.intercepted_pct | 7.38 | 9.22 | +1.84 |
| pass.lofted_share_pct | 11.27 | 11.35 | +0.08 |
| pass.mean_length_m | 13.70 | 12.26 | -1.44 |
| pass.restart_passes_per_10min | 13.33 | 13.50 | +0.17 |
| pass.switch_share_pct | 5.75 | 3.56 | -2.19 |
| pass.through_share_pct | 43.25 | 39.12 | -4.13 |
| press.closing_down_mean_s | 0.37 | 0.38 | +0.00 |
| press.closing_down_median_s | 0.18 | 0.06 | -0.11 |
| press.closing_down_unpressed_pct | 63.52 | 59.94 | -3.58 |
| press.pressure_share_pct | 18.29 | 19.86 | +1.57 |
| press.receptions_per_10min | 176.5 | 201.5 | +25.03 |
| punish.goal_pct_of_high_turnovers | 16.67 | 13.51 | -3.15 |
| punish.goals_within_10s_per_10min | 0.67 | 1.17 | +0.50 |
| punish.high_turnovers_won_per_10min | 4.50 | 9.33 | +4.83 |
| punish.shot_pct_of_high_turnovers | 81.94 | 40.10 | -41.85 |
| punish.shots_within_10s_per_10min | 3.67 | 3.67 | +0.00 |
| ref.advantages_played | 0.17 | 0.17 | +0.00 |
| ref.fouls | 0.17 | 0.17 | +0.00 |
| ref.fouls.challenge_per_10min | 0.17 | 0.17 | +0.00 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 0.17 | 0.17 | +0.00 |
| ref.penalties_awarded | 0 | 0 | +0.00 |
| ref.penalties_conceded | 0 | 0 | +0.00 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0 | 0 | +0.00 |
| ref.yellow_cards_per_10min | 0 | 0 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 7.83 | 7.06 | -0.77 |
| shape.attacking.anchor_dist_m.forward | 15.01 | 13.92 | -1.09 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.26 | 1.17 | -0.10 |
| shape.attacking.anchor_dist_m.midfielder | 16.19 | 17.09 | +0.91 |
| shape.attacking.anchor_dist_shape_m.defender | 6.88 | 7.26 | +0.38 |
| shape.attacking.anchor_dist_shape_m.forward | 10.24 | 9.92 | -0.32 |
| shape.attacking.anchor_dist_shape_m.midfielder | 11.22 | 11.88 | +0.66 |
| shape.attacking.bbox_area_m2 | 342.7 | 364.5 | +21.80 |
| shape.attacking.bbox_depth_m | 19.19 | 21.25 | +2.06 |
| shape.attacking.bbox_width_m | 17.03 | 16.51 | -0.52 |
| shape.attacking.length_m | 19.19 | 21.25 | +2.06 |
| shape.attacking.nearest_mate_mean_m | 10.56 | 10.81 | +0.26 |
| shape.attacking.nearest_mate_p10_m | 3.96 | 3.67 | -0.29 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 9.51 | 9.99 | +0.48 |
| shape.attacking.width_m | 17.03 | 16.51 | -0.52 |
| shape.defending.anchor_dist_m.defender | 7.26 | 7.42 | +0.16 |
| shape.defending.anchor_dist_m.forward | 14.55 | 16.70 | +2.14 |
| shape.defending.anchor_dist_m.goalkeeper | 1.35 | 1.40 | +0.05 |
| shape.defending.anchor_dist_m.midfielder | 15.24 | 15.82 | +0.58 |
| shape.defending.anchor_dist_shape_m.defender | 8.06 | 8.83 | +0.77 |
| shape.defending.anchor_dist_shape_m.forward | 9.42 | 10.26 | +0.84 |
| shape.defending.anchor_dist_shape_m.midfielder | 10.83 | 10.83 | -0.00 |
| shape.defending.bbox_area_m2 | 334.6 | 285.4 | -49.21 |
| shape.defending.bbox_depth_m | 20.20 | 17.15 | -3.05 |
| shape.defending.bbox_width_m | 16.19 | 16.29 | +0.10 |
| shape.defending.length_m | 20.20 | 17.15 | -3.05 |
| shape.defending.line_x_std_m | 6.25 | 5.45 | -0.80 |
| shape.defending.line_x_variance_m2 | 60.38 | 49.54 | -10.83 |
| shape.defending.nearest_mate_mean_m | 10.60 | 9.75 | -0.85 |
| shape.defending.nearest_mate_p10_m | 4.33 | 3.83 | -0.49 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 66.56 | 65.43 | -1.13 |
| shape.defending.stretch_m | 9.61 | 8.82 | -0.79 |
| shape.defending.swarm2_pct | 0.11 | 0.16 | +0.04 |
| shape.defending.swarm3_pct | 0 | 0 | +0.00 |
| shape.defending.width_m | 16.19 | 16.29 | +0.10 |
| shot.count | 25.50 | 15.50 | -10.00 |
| shot.goals_per_shot | 0.07 | 0.21 | +0.14 |
| shot.mean_distance_m | 13.57 | 9.85 | -3.72 |
| shot.outside_box_pct | 67.27 | 13.91 | -53.36 |
| shot.penalties | 0 | 0 | +0.00 |
| shot.per_10min | 25.49 | 15.50 | -10.00 |
| shot.sot_pct | 83.86 | 72.43 | -11.43 |
| shot.xg | 3.38 | 3.30 | -0.07 |
| shot.xg_per_10min | 3.37 | 3.30 | -0.07 |
| shot.xg_per_shot | 0.13 | 0.21 | +0.08 |
| support.carrier_pct_of_open_play | 18.83 | 19.66 | +0.83 |
| support.cluster_pct | 4.66 | 6.98 | +2.32 |
| support.depth_m | 20.56 | 22.15 | +1.59 |
| support.forward_options_mean | 0.30 | 0.24 | -0.06 |
| support.nearest_option_dist_m | 12.23 | 12.66 | +0.43 |
| support.open_options_mean | 1.49 | 1.37 | -0.13 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 74.82 | 74.66 | -0.16 |
| support.passes_completed_tracked | 129.8 | 150.5 | +20.67 |
| support.release_pass_completed_pct | 77.99 | 63.99 | -14.00 |
| support.releases_per_10min | 15.83 | 22.17 | +6.34 |
| support.run_abandon_per_10min | 0 | 0.17 | +0.17 |
| support.runs_in_behind_per_10min | 2.33 | 3.67 | +1.33 |
| support.ticks_with_le1_option_pct | 47.31 | 54.08 | +6.78 |
| support.width_m | 16.49 | 15.62 | -0.87 |
| trans.count_per_10min | 26.16 | 30.67 | +4.50 |
| trans.counterpress_pct | 30.02 | 44.00 | +13.98 |
| trans.forward_recovery_speed_mps_0_5s | 6.39 | 6.38 | -0.01 |
| trans.forward_sprint_share_0_5s | 62.52 | 59.66 | -2.86 |
| trans.forward_sprint_share_0_5s_7mps | 47.38 | 46.06 | -1.32 |
| trans.forwards_staying_high_mean | 0.78 | 0.75 | -0.03 |
| trans.in_shape_at_turnover_pct | 77.88 | 58.54 | -19.34 |
| trans.mid_recovery_speed_mps_0_5s | 6.33 | 6.32 | -0.02 |
| trans.mid_sprint_share_0_5s | 62.18 | 61.43 | -0.76 |
| trans.mid_sprint_share_0_5s_7mps | 50.82 | 48.06 | -2.76 |
| trans.outfield_stamina_end_permille | 757.8 | 795.1 | +37.29 |
| trans.pct_outfield_behind_ball_at_3s | 66.69 | 63.70 | -2.99 |
| trans.pct_outfield_behind_ball_at_6s | 65.47 | 65.50 | +0.02 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 11.59 | 18.80 | +7.21 |
| trans.time_to_shape_s | 0.55 | 0.76 | +0.21 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 19.81 | 25.87 | +6.06 |
| trans.time_to_shape_static_s | 0.19 | 0.76 | +0.57 |

Final hashes identical to baseline: false

## 11v11 amateur vs amateur (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 1.83 | 9.67 | +7.83 |
| aerial.headers_clear | 0 | 0.67 | +0.67 |
| aerial.headers_pass | 0.17 | 5.83 | +5.67 |
| aerial.headers_shot | 1.67 | 3.17 | +1.50 |
| aerial.jumps_gk | 11.50 | 4.33 | -7.17 |
| aerial.jumps_outfield | 3.33 | 20 | +16.67 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.02 | 0.02 | +0.01 |
| collision.any.depth_mean_m | 0.01 | 0.01 | -0.00 |
| collision.any.events_per_min | 1.20 | 2.37 | +1.17 |
| collision.any.stuck_mean_ticks | 28.56 | 27.13 | -1.43 |
| collision.any.stuck_pairs | 4.67 | 9.33 | +4.67 |
| collision.any.ticks_gt1cm_per_min | 3.79 | 6.43 | +2.64 |
| collision.any.ticks_per_min | 13.87 | 31.67 | +17.80 |
| collision.correction_vel_corrected_p50_mps | 0.94 | 0.82 | -0.12 |
| collision.correction_vel_corrected_p99_mps | 12.42 | 10.23 | -2.19 |
| collision.correction_vel_corrected_pct | 0.11 | 0.04 | -0.07 |
| collision.correction_vel_max_mps | 13.65 | 11.90 | -1.75 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.10 | 0.03 | -0.07 |
| collision.opponent.depth_max_m | 0.02 | 0.02 | +0.01 |
| collision.opponent.depth_mean_m | 0.01 | 0.01 | -0.00 |
| collision.opponent.events_per_min | 1.20 | 2.33 | +1.14 |
| collision.opponent.stuck_mean_ticks | 28.56 | 27.13 | -1.43 |
| collision.opponent.stuck_pairs | 4.67 | 9.33 | +4.67 |
| collision.opponent.ticks_gt1cm_per_min | 3.79 | 6.43 | +2.64 |
| collision.opponent.ticks_per_min | 13.87 | 31.63 | +17.76 |
| collision.teammate.depth_max_m | 0 | 0.00 | +0.00 |
| collision.teammate.depth_mean_m | 0 | 0.00 | +0.00 |
| collision.teammate.events_per_min | 0 | 0.02 | +0.02 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.teammate.ticks_per_min | 0 | 0.02 | +0.02 |
| collisions.depth.carrier_episode_mean_ticks | 5.83 | 13.72 | +7.89 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 665.9 | 947.7 | +281.74 |
| collisions.depth.max_cm | 1.69 | 2.34 | +0.65 |
| collisions.depth.mean_cm | 0.62 | 0.61 | -0.01 |
| collisions.depth.onset_closing_speed_mean_mps | 1.51 | 3.27 | +1.77 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 1.51 | 3.27 | +1.77 |
| collisions.depth.restart_onset_episodes_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| contact.carrier_episodes_per_10min | 21.47 | 8.33 | -13.14 |
| contact.controlled_player_episodes_per_10min | 51.60 | 51.50 | -0.10 |
| contact.episodes_per_10min | 101.9 | 103.3 | +1.47 |
| contact.initiated_per_10min | 50.93 | 51.67 | +0.74 |
| contact.off_ball_episodes_per_10min | 58.93 | 86.67 | +27.74 |
| coord.cruise_over72_pct | 36.80 | 38.21 | +1.41 |
| coord.dual_chaser_pct_of_loose | 14.99 | 14.35 | -0.64 |
| coord.dual_chaser_ticks_per_min | 238.3 | 330.1 | +91.75 |
| coord.engagers3_pct_of_carrier_ticks | 0.31 | 0.04 | -0.27 |
| coord.engagers3_ticks_per_min | 3.26 | 0.30 | -2.96 |
| coord.mark_steal_per_defender_min | 0.23 | 0.26 | +0.03 |
| coord.max_simultaneous_chasers | 4.67 | 4.17 | -0.50 |
| def.interception_events_per_10min | 10.15 | 11.67 | +1.51 |
| def.interceptions_per_10min | 10.15 | 13.83 | +3.68 |
| def.tackle_attempts_per_10min | 6.82 | 2.67 | -4.15 |
| def.tackle_success_pct | 67.13 | 70.83 | +3.70 |
| def.tackles_won_per_10min | 4.33 | 1.83 | -2.49 |
| gk.catch_share_pct | 25.95 | 46.49 | +20.54 |
| gk.catches | 3.33 | 2 | -1.33 |
| gk.claims_non_save | 1.17 | 1.33 | +0.17 |
| gk.dive.count | 15.33 | 4.83 | -10.50 |
| gk.dive.down_max_ticks | 36 | 41.83 | +5.83 |
| gk.dive.down_mean_ticks | 20.55 | 21.27 | +0.71 |
| gk.dive.duration_max_ticks | 45.67 | 65.33 | +19.67 |
| gk.dive.duration_mean_ticks | 27.06 | 32.84 | +5.78 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0 | 0.33 | +0.33 |
| gk.dive.in_goal_scored_pct | 17.67 | 5.83 | -11.83 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 187.4 | 60.67 | -126.73 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 196.5 | 67 | -129.55 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0.17 | 0 | -0.17 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 47.42 | 11.33 | -36.09 |
| gk.dive.live_ball_down_ticks | 244.5 | 78.33 | -166.17 |
| gk.dive.live_ball_down_ticks_per_10min | 244.1 | 78.33 | -165.80 |
| gk.dive.per_10min | 15.31 | 4.83 | -10.48 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 53.53 | 64.91 | +11.39 |
| gk.excursion_mean_s | 1.02 | 0.91 | -0.11 |
| gk.excursions_gt1s_per_10min | 3.00 | 2 | -1.00 |
| gk.gathers | 4.50 | 3.33 | -1.17 |
| gk.goals_conceded | 4.83 | 1.83 | -3.00 |
| gk.goals_conceded_gk_gt3m_off_line | 3.50 | 1.17 | -2.33 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.38 | 1.86 | +0.49 |
| gk.hands.hold_mean_s | 1.12 | 1.21 | +0.09 |
| gk.hands.holds | 3.67 | 2.50 | -1.17 |
| gk.line_dist_at_conceded_shot_mean_m | 4.43 | 3.09 | -1.34 |
| gk.line_dist_max_m | 7.65 | 7.80 | +0.15 |
| gk.line_dist_mean_m | 4.52 | 4.36 | -0.16 |
| gk.parries | 9.33 | 2.67 | -6.67 |
| gk.parry_central_rest_pct | 1.52 | 8.33 | +6.82 |
| gk.pct_outside_6yd | 1.10 | 0.98 | -0.13 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0.17 | 0.33 | +0.17 |
| gk.rush_count | 6.33 | 6.67 | +0.33 |
| gk.rush_per_10min | 6.33 | 6.67 | +0.34 |
| gk.saves | 12.67 | 4.83 | -7.83 |
| gk.tips_over | 0 | 0.17 | +0.17 |
| match.fouls | 0 | 0 | +0.00 |
| match.goals | 4.83 | 1.83 | -3.00 |
| match.offsides | 0.17 | 0.33 | +0.17 |
| match.passes_completed_pct | 91.84 | 87.16 | -4.68 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 22.83 | 11 | -11.83 |
| match.shots_on_target | 18 | 5.67 | -12.33 |
| move.accel_from_pos_mean_mps2 | 9.59 | 9.60 | +0.02 |
| move.accel_gt10_pct | 46.44 | 45.82 | -0.62 |
| move.accel_mean_mps2 | 9.57 | 9.60 | +0.03 |
| move.class_time_pct.0 | 5.14 | 5.57 | +0.42 |
| move.class_time_pct.1 | 3.81 | 3.23 | -0.58 |
| move.class_time_pct.2 | 69.90 | 69.50 | -0.40 |
| move.class_time_pct.3 | 21.15 | 21.71 | +0.56 |
| move.dspeed_max_mps_per_tick | 4.38 | 3.91 | -0.47 |
| move.heading_change_p95_deg_per_tick_gt3mps | 3.20 | 3.20 | +0.00 |
| move.heading_change_pct.0_10 | 99.68 | 99.67 | -0.02 |
| move.heading_change_pct.10_45 | 0.31 | 0.32 | +0.01 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | +0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 9.44 | 8.91 | -0.54 |
| move.lateral_accel_mean_mps2 | 7.34 | 7.06 | -0.28 |
| move.reversals_per_player_min | 0.00 | 0.01 | +0.00 |
| move.side_flips_by_class.0_per_player_min | 80.22 | 90.06 | +9.84 |
| move.side_flips_by_class.0_share_pct | 19.76 | 24.70 | +4.95 |
| move.side_flips_by_class.1_per_player_min | 41.01 | 42.63 | +1.62 |
| move.side_flips_by_class.1_share_pct | 7.47 | 6.79 | -0.68 |
| move.side_flips_by_class.2_per_player_min | 16.42 | 14.89 | -1.53 |
| move.side_flips_by_class.2_share_pct | 55.03 | 51.01 | -4.02 |
| move.side_flips_by_class.3_per_player_min | 17.46 | 16.41 | -1.04 |
| move.side_flips_by_class.3_share_pct | 17.74 | 17.50 | -0.24 |
| move.side_flips_cause.desired_per_player_min | 5.01 | 5.89 | +0.88 |
| move.side_flips_cause.filter_per_player_min | 13.94 | 12.46 | -1.48 |
| move.side_flips_cause.limiter_per_player_min | 1.06 | 1.02 | -0.04 |
| move.side_flips_cause.sampler_per_player_min | 0.84 | 0.92 | +0.09 |
| move.side_flips_per_player_min | 20.84 | 20.29 | -0.55 |
| move.side_flips_schmitt_per_player_min | 33.59 | 31.66 | -1.93 |
| move.side_flips_speed_ge3_per_player_min | 24.30 | 23.68 | -0.62 |
| move.side_flips_speed_lt3_per_player_min | 10.73 | 10.60 | -0.13 |
| move.speed_oscillation_pct | 3.20 | 3.13 | -0.07 |
| move.turn_rate_mean_deg_per_s | 88.76 | 86.92 | -1.83 |
| pass.attempts_per_10min | 119.3 | 116.3 | -3.00 |
| pass.clearances_per_10min | 0.66 | 4 | +3.34 |
| pass.completion.ground_pct | 91.50 | 88.47 | -3.04 |
| pass.completion.lofted_pct | 0 | 47.48 | +47.48 |
| pass.completion.switch_pct | n/a | 100 | n/a |
| pass.completion.through_pct | n/a | 86.66 | n/a |
| pass.completion_pct | 91.13 | 81.94 | -9.19 |
| pass.forward_share_pct | 70.39 | 71.34 | +0.95 |
| pass.ground_share_pct | 99.58 | 61.42 | -38.17 |
| pass.intercepted_pct | 8.58 | 11.99 | +3.41 |
| pass.lofted_share_pct | 0.42 | 15.13 | +14.71 |
| pass.mean_length_m | 12.63 | 15.47 | +2.83 |
| pass.restart_passes_per_10min | 9.49 | 15.50 | +6.01 |
| pass.switch_share_pct | 0 | 0.17 | +0.17 |
| pass.through_share_pct | 0 | 23.46 | +23.46 |
| press.closing_down_mean_s | 0.57 | 0.45 | -0.12 |
| press.closing_down_median_s | 0.29 | 0.15 | -0.14 |
| press.closing_down_unpressed_pct | 51.33 | 62.69 | +11.35 |
| press.pressure_share_pct | 35.69 | 23.99 | -11.70 |
| press.receptions_per_10min | 141.6 | 126.7 | -14.96 |
| punish.goal_pct_of_high_turnovers | 23.20 | 19.44 | -3.75 |
| punish.goals_within_10s_per_10min | 1.83 | 0.33 | -1.50 |
| punish.high_turnovers_won_per_10min | 7.49 | 3.67 | -3.82 |
| punish.shot_pct_of_high_turnovers | 80.54 | 54.44 | -26.10 |
| punish.shots_within_10s_per_10min | 7.16 | 2 | -5.16 |
| ref.advantages_played | 0 | 0 | +0.00 |
| ref.fouls | 0 | 0 | +0.00 |
| ref.fouls.challenge_per_10min | 0 | 0 | +0.00 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0 | 0 | +0.00 |
| ref.penalties_conceded | 0 | 0 | +0.00 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0 | 0 | +0.00 |
| ref.yellow_cards_per_10min | 0 | 0 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 21.68 | 21.15 | -0.53 |
| shape.attacking.anchor_dist_m.forward | 24.99 | 22.14 | -2.85 |
| shape.attacking.anchor_dist_m.goalkeeper | 2.21 | 2.23 | +0.02 |
| shape.attacking.anchor_dist_m.midfielder | 18.39 | 19.11 | +0.73 |
| shape.attacking.anchor_dist_shape_m.defender | 16.81 | 15.57 | -1.24 |
| shape.attacking.anchor_dist_shape_m.forward | 18.27 | 16.09 | -2.18 |
| shape.attacking.anchor_dist_shape_m.midfielder | 9.93 | 11.45 | +1.52 |
| shape.attacking.bbox_area_m2 | 1981.6 | 2078.7 | +97.16 |
| shape.attacking.bbox_depth_m | 42.79 | 44.31 | +1.52 |
| shape.attacking.bbox_width_m | 44.87 | 45.84 | +0.97 |
| shape.attacking.length_m | 42.79 | 44.31 | +1.52 |
| shape.attacking.nearest_mate_mean_m | 12.02 | 12.29 | +0.28 |
| shape.attacking.nearest_mate_p10_m | 5.44 | 5.50 | +0.05 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 19.22 | 20.24 | +1.02 |
| shape.attacking.width_m | 44.87 | 45.84 | +0.97 |
| shape.defending.anchor_dist_m.defender | 18.80 | 19.04 | +0.24 |
| shape.defending.anchor_dist_m.forward | 29.52 | 26.51 | -3.00 |
| shape.defending.anchor_dist_m.goalkeeper | 2.48 | 2.57 | +0.09 |
| shape.defending.anchor_dist_m.midfielder | 18.42 | 18.99 | +0.56 |
| shape.defending.anchor_dist_shape_m.defender | 16.63 | 16.53 | -0.10 |
| shape.defending.anchor_dist_shape_m.forward | 19.77 | 18.41 | -1.36 |
| shape.defending.anchor_dist_shape_m.midfielder | 9.26 | 10.57 | +1.31 |
| shape.defending.bbox_area_m2 | 1364.5 | 1491.7 | +127.21 |
| shape.defending.bbox_depth_m | 35.81 | 38.12 | +2.31 |
| shape.defending.bbox_width_m | 36.12 | 37.28 | +1.17 |
| shape.defending.length_m | 35.81 | 38.12 | +2.31 |
| shape.defending.line_x_std_m | 4.57 | 5.34 | +0.77 |
| shape.defending.line_x_variance_m2 | 48.13 | 59.27 | +11.14 |
| shape.defending.nearest_mate_mean_m | 10.01 | 10.43 | +0.42 |
| shape.defending.nearest_mate_p10_m | 5.00 | 5.08 | +0.07 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 76.76 | 72.37 | -4.39 |
| shape.defending.stretch_m | 15.88 | 16.74 | +0.85 |
| shape.defending.swarm2_pct | 1.00 | 0.13 | -0.87 |
| shape.defending.swarm3_pct | 0 | 0 | +0.00 |
| shape.defending.width_m | 36.12 | 37.28 | +1.17 |
| shot.count | 22.83 | 11 | -11.83 |
| shot.goals_per_shot | 0.20 | 0.17 | -0.03 |
| shot.mean_distance_m | 15.29 | 13.28 | -2.01 |
| shot.outside_box_pct | 27.12 | 11.10 | -16.03 |
| shot.penalties | 0 | 0 | +0.00 |
| shot.per_10min | 22.80 | 11 | -11.80 |
| shot.sot_pct | 78.45 | 48.51 | -29.94 |
| shot.xg | 2.65 | 1.63 | -1.02 |
| shot.xg_per_10min | 2.64 | 1.63 | -1.02 |
| shot.xg_per_shot | 0.12 | 0.15 | +0.03 |
| support.carrier_pct_of_open_play | 26.19 | 16.98 | -9.21 |
| support.cluster_pct | 5.69 | 5.69 | -0.00 |
| support.depth_m | 43.82 | 44.12 | +0.30 |
| support.forward_options_mean | 0.71 | 0.68 | -0.03 |
| support.nearest_option_dist_m | 13.29 | 13.08 | -0.21 |
| support.open_options_mean | 3.11 | 3.10 | -0.01 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 70.08 | 73.45 | +3.37 |
| support.passes_completed_tracked | 104.8 | 93.17 | -11.67 |
| support.release_pass_completed_pct | 87.50 | 36.11 | -51.39 |
| support.releases_per_10min | 1.00 | 2.50 | +1.50 |
| support.run_abandon_per_10min | 0.33 | 0 | -0.33 |
| support.runs_in_behind_per_10min | 3.50 | 3.17 | -0.33 |
| support.ticks_with_le1_option_pct | 30.07 | 25.13 | -4.94 |
| support.width_m | 46.45 | 46.05 | -0.40 |
| trans.count_per_10min | 23.13 | 9.67 | -13.47 |
| trans.counterpress_pct | 36.82 | 21.29 | -15.53 |
| trans.forward_recovery_speed_mps_0_5s | 7.36 | 7.17 | -0.19 |
| trans.forward_sprint_share_0_5s | 73.97 | 70.54 | -3.43 |
| trans.forward_sprint_share_0_5s_7mps | 63.80 | 59.54 | -4.25 |
| trans.forwards_staying_high_mean | 1.37 | 1.17 | -0.20 |
| trans.in_shape_at_turnover_pct | 63.91 | 53.92 | -9.98 |
| trans.mid_recovery_speed_mps_0_5s | 6.49 | 6.46 | -0.02 |
| trans.mid_sprint_share_0_5s | 60.79 | 60.67 | -0.12 |
| trans.mid_sprint_share_0_5s_7mps | 48.48 | 49.17 | +0.69 |
| trans.outfield_stamina_end_permille | 941.1 | 938.2 | -2.90 |
| trans.pct_outfield_behind_ball_at_3s | 68.25 | 69.03 | +0.79 |
| trans.pct_outfield_behind_ball_at_6s | 74.83 | 80.62 | +5.79 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 15.91 | 20.64 | +4.73 |
| trans.time_to_shape_s | 1.16 | 0.97 | -0.19 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 31.00 | 28.09 | -2.91 |
| trans.time_to_shape_static_s | 0.56 | 0.84 | +0.28 |

Final hashes identical to baseline: false

## 11v11 semi_pro vs semi_pro (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 1.83 | 13.33 | +11.50 |
| aerial.headers_clear | 0 | 0.17 | +0.17 |
| aerial.headers_pass | 0.17 | 10.50 | +10.33 |
| aerial.headers_shot | 1.67 | 2.67 | +1.00 |
| aerial.jumps_gk | 11.50 | 4.17 | -7.33 |
| aerial.jumps_outfield | 3.33 | 27 | +23.67 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.02 | 0.02 | +0.00 |
| collision.any.depth_mean_m | 0.01 | 0.01 | -0.00 |
| collision.any.events_per_min | 1.20 | 2.83 | +1.64 |
| collision.any.stuck_mean_ticks | 28.56 | 23.36 | -5.20 |
| collision.any.stuck_pairs | 4.67 | 10.67 | +6.00 |
| collision.any.ticks_gt1cm_per_min | 3.79 | 6.53 | +2.74 |
| collision.any.ticks_per_min | 13.87 | 31.80 | +17.93 |
| collision.correction_vel_corrected_p50_mps | 0.94 | 0.64 | -0.31 |
| collision.correction_vel_corrected_p99_mps | 12.42 | 9.94 | -2.48 |
| collision.correction_vel_corrected_pct | 0.11 | 0.05 | -0.06 |
| collision.correction_vel_max_mps | 13.65 | 12.11 | -1.54 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.10 | 0.04 | -0.06 |
| collision.opponent.depth_max_m | 0.02 | 0.02 | +0.00 |
| collision.opponent.depth_mean_m | 0.01 | 0.01 | -0.00 |
| collision.opponent.events_per_min | 1.20 | 2.83 | +1.64 |
| collision.opponent.stuck_mean_ticks | 28.56 | 23.36 | -5.20 |
| collision.opponent.stuck_pairs | 4.67 | 10.67 | +6.00 |
| collision.opponent.ticks_gt1cm_per_min | 3.79 | 6.53 | +2.74 |
| collision.opponent.ticks_per_min | 13.87 | 31.80 | +17.93 |
| collision.teammate.depth_max_m | 0 | 0 | +0.00 |
| collision.teammate.depth_mean_m | 0 | 0 | +0.00 |
| collision.teammate.events_per_min | 0 | 0 | +0.00 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.teammate.ticks_per_min | 0 | 0 | +0.00 |
| collisions.depth.carrier_episode_mean_ticks | 5.83 | 11.74 | +5.90 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 665.9 | 1139.7 | +473.74 |
| collisions.depth.max_cm | 1.69 | 1.99 | +0.30 |
| collisions.depth.mean_cm | 0.62 | 0.61 | -0.01 |
| collisions.depth.onset_closing_speed_mean_mps | 1.51 | 2.36 | +0.85 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 1.51 | 2.36 | +0.85 |
| collisions.depth.restart_onset_episodes_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| contact.carrier_episodes_per_10min | 21.47 | 12.33 | -9.14 |
| contact.controlled_player_episodes_per_10min | 51.60 | 63.17 | +11.57 |
| contact.episodes_per_10min | 101.9 | 120 | +18.14 |
| contact.initiated_per_10min | 50.93 | 60 | +9.07 |
| contact.off_ball_episodes_per_10min | 58.93 | 95.33 | +36.41 |
| coord.cruise_over72_pct | 36.80 | 43.05 | +6.25 |
| coord.dual_chaser_pct_of_loose | 14.99 | 13.81 | -1.18 |
| coord.dual_chaser_ticks_per_min | 238.3 | 308.9 | +70.55 |
| coord.engagers3_pct_of_carrier_ticks | 0.31 | 0 | -0.31 |
| coord.engagers3_ticks_per_min | 3.26 | 0 | -3.26 |
| coord.mark_steal_per_defender_min | 0.23 | 0.18 | -0.05 |
| coord.max_simultaneous_chasers | 4.67 | 3.83 | -0.83 |
| def.interception_events_per_10min | 10.15 | 18.50 | +8.35 |
| def.interceptions_per_10min | 10.15 | 22.83 | +12.68 |
| def.tackle_attempts_per_10min | 6.82 | 9.33 | +2.51 |
| def.tackle_success_pct | 67.13 | 43.30 | -23.83 |
| def.tackles_won_per_10min | 4.33 | 4.17 | -0.16 |
| gk.catch_share_pct | 25.95 | 46.27 | +20.32 |
| gk.catches | 3.33 | 1.67 | -1.67 |
| gk.claims_non_save | 1.17 | 0.50 | -0.67 |
| gk.dive.count | 15.33 | 4.83 | -10.50 |
| gk.dive.down_max_ticks | 36 | 37.83 | +1.83 |
| gk.dive.down_mean_ticks | 20.55 | 22.18 | +1.63 |
| gk.dive.duration_max_ticks | 45.67 | 52.33 | +6.67 |
| gk.dive.duration_mean_ticks | 27.06 | 30.72 | +3.66 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0 | 0.17 | +0.17 |
| gk.dive.in_goal_scored_pct | 17.67 | 16.43 | -1.24 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 187.4 | 51.83 | -135.56 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 196.5 | 54.17 | -142.38 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0.17 | 0 | -0.17 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 47.42 | 4.33 | -43.09 |
| gk.dive.live_ball_down_ticks | 244.5 | 58.50 | -186.00 |
| gk.dive.live_ball_down_ticks_per_10min | 244.1 | 58.50 | -185.63 |
| gk.dive.per_10min | 15.31 | 4.83 | -10.48 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 53.53 | 62.17 | +8.65 |
| gk.excursion_mean_s | 1.02 | 1.23 | +0.21 |
| gk.excursions_gt1s_per_10min | 3.00 | 2.33 | -0.66 |
| gk.gathers | 4.50 | 2.17 | -2.33 |
| gk.goals_conceded | 4.83 | 1.17 | -3.67 |
| gk.goals_conceded_gk_gt3m_off_line | 3.50 | 0.83 | -2.67 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.38 | 1.50 | +0.13 |
| gk.hands.hold_mean_s | 1.12 | 1.27 | +0.15 |
| gk.hands.holds | 3.67 | 2 | -1.67 |
| gk.line_dist_at_conceded_shot_mean_m | 4.43 | 2.97 | -1.47 |
| gk.line_dist_max_m | 7.65 | 7.91 | +0.26 |
| gk.line_dist_mean_m | 4.52 | 4.44 | -0.08 |
| gk.parries | 9.33 | 2.33 | -7.00 |
| gk.parry_central_rest_pct | 1.52 | 0 | -1.52 |
| gk.pct_outside_6yd | 1.10 | 0.93 | -0.17 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0.17 | 0 | -0.17 |
| gk.rush_count | 6.33 | 5.17 | -1.17 |
| gk.rush_per_10min | 6.33 | 5.17 | -1.16 |
| gk.saves | 12.67 | 4.17 | -8.50 |
| gk.tips_over | 0 | 0.17 | +0.17 |
| match.fouls | 0 | 0.17 | +0.17 |
| match.goals | 4.83 | 1.17 | -3.67 |
| match.offsides | 0.17 | 0.33 | +0.17 |
| match.passes_completed_pct | 91.84 | 82.17 | -9.66 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 22.83 | 9.67 | -13.17 |
| match.shots_on_target | 18 | 3.83 | -14.17 |
| move.accel_from_pos_mean_mps2 | 9.59 | 9.46 | -0.12 |
| move.accel_gt10_pct | 46.44 | 45.00 | -1.44 |
| move.accel_mean_mps2 | 9.57 | 9.45 | -0.12 |
| move.class_time_pct.0 | 5.14 | 5.86 | +0.72 |
| move.class_time_pct.1 | 3.81 | 3.04 | -0.77 |
| move.class_time_pct.2 | 69.90 | 71.94 | +2.04 |
| move.class_time_pct.3 | 21.15 | 19.16 | -1.99 |
| move.dspeed_max_mps_per_tick | 4.38 | 4.01 | -0.37 |
| move.heading_change_p95_deg_per_tick_gt3mps | 3.20 | 3.12 | -0.08 |
| move.heading_change_pct.0_10 | 99.68 | 99.72 | +0.04 |
| move.heading_change_pct.10_45 | 0.31 | 0.26 | -0.04 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | +0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 9.44 | 9.27 | -0.17 |
| move.lateral_accel_mean_mps2 | 7.34 | 6.93 | -0.42 |
| move.reversals_per_player_min | 0.00 | 0.01 | +0.00 |
| move.side_flips_by_class.0_per_player_min | 80.22 | 97.76 | +17.54 |
| move.side_flips_by_class.0_share_pct | 19.76 | 26.76 | +7.00 |
| move.side_flips_by_class.1_per_player_min | 41.01 | 48.39 | +7.38 |
| move.side_flips_by_class.1_share_pct | 7.47 | 6.87 | -0.60 |
| move.side_flips_by_class.2_per_player_min | 16.42 | 15.43 | -1.00 |
| move.side_flips_by_class.2_share_pct | 55.03 | 51.92 | -3.11 |
| move.side_flips_by_class.3_per_player_min | 17.46 | 16.18 | -1.28 |
| move.side_flips_by_class.3_share_pct | 17.74 | 14.45 | -3.29 |
| move.side_flips_cause.desired_per_player_min | 5.01 | 6.59 | +1.58 |
| move.side_flips_cause.filter_per_player_min | 13.94 | 12.73 | -1.21 |
| move.side_flips_cause.limiter_per_player_min | 1.06 | 1.24 | +0.18 |
| move.side_flips_cause.sampler_per_player_min | 0.84 | 0.83 | -0.01 |
| move.side_flips_per_player_min | 20.84 | 21.39 | +0.54 |
| move.side_flips_schmitt_per_player_min | 33.59 | 32.65 | -0.94 |
| move.side_flips_speed_ge3_per_player_min | 24.30 | 24.39 | +0.09 |
| move.side_flips_speed_lt3_per_player_min | 10.73 | 10.51 | -0.22 |
| move.speed_oscillation_pct | 3.20 | 3.12 | -0.08 |
| move.turn_rate_mean_deg_per_s | 88.76 | 81.03 | -7.73 |
| pass.attempts_per_10min | 119.3 | 123.3 | +4.00 |
| pass.clearances_per_10min | 0.66 | 5.33 | +4.67 |
| pass.completion.ground_pct | 91.50 | 92.12 | +0.61 |
| pass.completion.lofted_pct | 0 | 41.09 | +41.09 |
| pass.completion.switch_pct | n/a | 25 | n/a |
| pass.completion.through_pct | n/a | 87.60 | n/a |
| pass.completion_pct | 91.13 | 77.49 | -13.64 |
| pass.forward_share_pct | 70.39 | 66.65 | -3.74 |
| pass.ground_share_pct | 99.58 | 38.56 | -61.02 |
| pass.intercepted_pct | 8.58 | 18.44 | +9.86 |
| pass.lofted_share_pct | 0.42 | 25.50 | +25.08 |
| pass.mean_length_m | 12.63 | 16.79 | +4.15 |
| pass.restart_passes_per_10min | 9.49 | 11.17 | +1.68 |
| pass.switch_share_pct | 0 | 1.07 | +1.07 |
| pass.through_share_pct | 0 | 35.94 | +35.94 |
| press.closing_down_mean_s | 0.57 | 0.44 | -0.13 |
| press.closing_down_median_s | 0.29 | 0.07 | -0.22 |
| press.closing_down_unpressed_pct | 51.33 | 61.49 | +10.16 |
| press.pressure_share_pct | 35.69 | 24.04 | -11.65 |
| press.receptions_per_10min | 141.6 | 136.7 | -4.96 |
| punish.goal_pct_of_high_turnovers | 23.20 | 7.13 | -16.07 |
| punish.goals_within_10s_per_10min | 1.83 | 0.50 | -1.33 |
| punish.high_turnovers_won_per_10min | 7.49 | 7.17 | -0.32 |
| punish.shot_pct_of_high_turnovers | 80.54 | 27.82 | -52.72 |
| punish.shots_within_10s_per_10min | 7.16 | 2.17 | -4.99 |
| ref.advantages_played | 0 | 0.17 | +0.17 |
| ref.fouls | 0 | 0.17 | +0.17 |
| ref.fouls.challenge_per_10min | 0 | 0.17 | +0.17 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 0 | 0.17 | +0.17 |
| ref.fouls_per_yellow | n/a | 1 | n/a |
| ref.penalties_awarded | 0 | 0 | +0.00 |
| ref.penalties_conceded | 0 | 0 | +0.00 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0 | 0.17 | +0.17 |
| ref.yellow_cards_per_10min | 0 | 0.17 | +0.17 |
| shape.attacking.anchor_dist_m.defender | 21.68 | 21.70 | +0.02 |
| shape.attacking.anchor_dist_m.forward | 24.99 | 23.05 | -1.95 |
| shape.attacking.anchor_dist_m.goalkeeper | 2.21 | 2.22 | +0.01 |
| shape.attacking.anchor_dist_m.midfielder | 18.39 | 18.69 | +0.31 |
| shape.attacking.anchor_dist_shape_m.defender | 16.81 | 16.30 | -0.51 |
| shape.attacking.anchor_dist_shape_m.forward | 18.27 | 17.14 | -1.13 |
| shape.attacking.anchor_dist_shape_m.midfielder | 9.93 | 11.43 | +1.50 |
| shape.attacking.bbox_area_m2 | 1981.6 | 2001.5 | +19.90 |
| shape.attacking.bbox_depth_m | 42.79 | 43.04 | +0.25 |
| shape.attacking.bbox_width_m | 44.87 | 45.31 | +0.44 |
| shape.attacking.length_m | 42.79 | 43.04 | +0.25 |
| shape.attacking.nearest_mate_mean_m | 12.02 | 12.05 | +0.03 |
| shape.attacking.nearest_mate_p10_m | 5.44 | 5.56 | +0.12 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 19.22 | 19.81 | +0.59 |
| shape.attacking.width_m | 44.87 | 45.31 | +0.44 |
| shape.defending.anchor_dist_m.defender | 18.80 | 19.58 | +0.78 |
| shape.defending.anchor_dist_m.forward | 29.52 | 27.12 | -2.40 |
| shape.defending.anchor_dist_m.goalkeeper | 2.48 | 2.53 | +0.05 |
| shape.defending.anchor_dist_m.midfielder | 18.42 | 19.18 | +0.76 |
| shape.defending.anchor_dist_shape_m.defender | 16.63 | 17.16 | +0.53 |
| shape.defending.anchor_dist_shape_m.forward | 19.77 | 18.64 | -1.12 |
| shape.defending.anchor_dist_shape_m.midfielder | 9.26 | 10.94 | +1.68 |
| shape.defending.bbox_area_m2 | 1364.5 | 1514.6 | +150.08 |
| shape.defending.bbox_depth_m | 35.81 | 38.06 | +2.24 |
| shape.defending.bbox_width_m | 36.12 | 38.01 | +1.89 |
| shape.defending.length_m | 35.81 | 38.06 | +2.24 |
| shape.defending.line_x_std_m | 4.57 | 5.65 | +1.07 |
| shape.defending.line_x_variance_m2 | 48.13 | 61.16 | +13.03 |
| shape.defending.nearest_mate_mean_m | 10.01 | 10.44 | +0.43 |
| shape.defending.nearest_mate_p10_m | 5.00 | 5.06 | +0.05 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 76.76 | 68.61 | -8.15 |
| shape.defending.stretch_m | 15.88 | 16.80 | +0.92 |
| shape.defending.swarm2_pct | 1.00 | 0.18 | -0.82 |
| shape.defending.swarm3_pct | 0 | 0 | +0.00 |
| shape.defending.width_m | 36.12 | 38.01 | +1.89 |
| shot.count | 22.83 | 9.67 | -13.17 |
| shot.goals_per_shot | 0.20 | 0.13 | -0.07 |
| shot.mean_distance_m | 15.29 | 11.96 | -3.33 |
| shot.outside_box_pct | 27.12 | 3.90 | -23.23 |
| shot.penalties | 0 | 0 | +0.00 |
| shot.per_10min | 22.80 | 9.67 | -13.14 |
| shot.sot_pct | 78.45 | 42.89 | -35.56 |
| shot.xg | 2.65 | 1.61 | -1.03 |
| shot.xg_per_10min | 2.64 | 1.61 | -1.03 |
| shot.xg_per_shot | 0.12 | 0.17 | +0.05 |
| support.carrier_pct_of_open_play | 26.19 | 18.32 | -7.86 |
| support.cluster_pct | 5.69 | 5.22 | -0.47 |
| support.depth_m | 43.82 | 41.93 | -1.89 |
| support.forward_options_mean | 0.71 | 0.57 | -0.13 |
| support.nearest_option_dist_m | 13.29 | 13.39 | +0.10 |
| support.open_options_mean | 3.11 | 3.24 | +0.13 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 70.08 | 68.71 | -1.37 |
| support.passes_completed_tracked | 104.8 | 95.50 | -9.33 |
| support.release_pass_completed_pct | 87.50 | 33.33 | -54.17 |
| support.releases_per_10min | 1.00 | 2.17 | +1.17 |
| support.run_abandon_per_10min | 0.33 | 0.17 | -0.17 |
| support.runs_in_behind_per_10min | 3.50 | 2.67 | -0.83 |
| support.ticks_with_le1_option_pct | 30.07 | 25.76 | -4.31 |
| support.width_m | 46.45 | 44.72 | -1.73 |
| trans.count_per_10min | 23.13 | 16.33 | -6.80 |
| trans.counterpress_pct | 36.82 | 39.41 | +2.59 |
| trans.forward_recovery_speed_mps_0_5s | 7.36 | 7.12 | -0.24 |
| trans.forward_sprint_share_0_5s | 73.97 | 69.63 | -4.34 |
| trans.forward_sprint_share_0_5s_7mps | 63.80 | 58.83 | -4.97 |
| trans.forwards_staying_high_mean | 1.37 | 1.62 | +0.25 |
| trans.in_shape_at_turnover_pct | 63.91 | 54.54 | -9.37 |
| trans.mid_recovery_speed_mps_0_5s | 6.49 | 6.50 | +0.02 |
| trans.mid_sprint_share_0_5s | 60.79 | 61.22 | +0.43 |
| trans.mid_sprint_share_0_5s_7mps | 48.48 | 49.70 | +1.23 |
| trans.outfield_stamina_end_permille | 941.1 | 895.5 | -45.67 |
| trans.pct_outfield_behind_ball_at_3s | 68.25 | 67.83 | -0.42 |
| trans.pct_outfield_behind_ball_at_6s | 74.83 | 72.50 | -2.33 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 15.91 | 11.63 | -4.28 |
| trans.time_to_shape_s | 1.16 | 1.37 | +0.21 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 31.00 | 28.75 | -2.25 |
| trans.time_to_shape_static_s | 0.56 | 1.23 | +0.67 |

Final hashes identical to baseline: false

## 11v11 professional vs professional (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 16 | 15.17 | -0.83 |
| aerial.headers_clear | 0.33 | 0.67 | +0.33 |
| aerial.headers_pass | 13.67 | 13 | -0.67 |
| aerial.headers_shot | 2 | 1.50 | -0.50 |
| aerial.jumps_gk | 6.33 | 1.83 | -4.50 |
| aerial.jumps_outfield | 31.50 | 33.33 | +1.83 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.02 | 0.02 | -0.00 |
| collision.any.depth_mean_m | 0.01 | 0.01 | -0.00 |
| collision.any.events_per_min | 2.17 | 1.67 | -0.50 |
| collision.any.stuck_mean_ticks | 28.50 | 22.09 | -6.41 |
| collision.any.stuck_pairs | 8.67 | 7 | -1.67 |
| collision.any.ticks_gt1cm_per_min | 7.36 | 4.93 | -2.43 |
| collision.any.ticks_per_min | 28.96 | 19.77 | -9.19 |
| collision.correction_vel_corrected_p50_mps | 0.87 | 0.54 | -0.34 |
| collision.correction_vel_corrected_p99_mps | 8.10 | 13.06 | +4.96 |
| collision.correction_vel_corrected_pct | 0.04 | 0.04 | +0.00 |
| collision.correction_vel_max_mps | 10.72 | 13.75 | +3.03 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.03 | 0.03 | -0.00 |
| collision.opponent.depth_max_m | 0.02 | 0.02 | -0.00 |
| collision.opponent.depth_mean_m | 0.01 | 0.01 | -0.00 |
| collision.opponent.events_per_min | 2.17 | 1.67 | -0.50 |
| collision.opponent.stuck_mean_ticks | 28.50 | 22.09 | -6.41 |
| collision.opponent.stuck_pairs | 8.67 | 7 | -1.67 |
| collision.opponent.ticks_gt1cm_per_min | 7.36 | 4.93 | -2.43 |
| collision.opponent.ticks_per_min | 28.96 | 19.77 | -9.19 |
| collision.teammate.depth_max_m | 0 | 0 | +0.00 |
| collision.teammate.depth_mean_m | 0 | 0 | +0.00 |
| collision.teammate.events_per_min | 0 | 0 | +0.00 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.teammate.ticks_per_min | 0 | 0 | +0.00 |
| collisions.depth.carrier_episode_mean_ticks | 9.34 | 12.23 | +2.88 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 913.1 | 759.3 | -153.75 |
| collisions.depth.max_cm | 1.76 | 1.72 | -0.05 |
| collisions.depth.mean_cm | 0.72 | 0.68 | -0.03 |
| collisions.depth.onset_closing_speed_mean_mps | 1.60 | 1.86 | +0.25 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 1.60 | 1.86 | +0.25 |
| collisions.depth.restart_onset_episodes_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| contact.carrier_episodes_per_10min | 12.50 | 12.83 | +0.34 |
| contact.controlled_player_episodes_per_10min | 57.82 | 61.17 | +3.35 |
| contact.episodes_per_10min | 107.6 | 115.7 | +8.03 |
| contact.initiated_per_10min | 53.82 | 57.83 | +4.01 |
| contact.off_ball_episodes_per_10min | 82.65 | 90 | +7.35 |
| coord.cruise_over72_pct | 43.23 | 42.53 | -0.70 |
| coord.dual_chaser_pct_of_loose | 13.27 | 14.80 | +1.53 |
| coord.dual_chaser_ticks_per_min | 313.7 | 349.4 | +35.74 |
| coord.engagers3_pct_of_carrier_ticks | 0.06 | 0.01 | -0.05 |
| coord.engagers3_ticks_per_min | 0.37 | 0.07 | -0.30 |
| coord.mark_steal_per_defender_min | 0.15 | 0.21 | +0.06 |
| coord.max_simultaneous_chasers | 3.67 | 4.17 | +0.50 |
| def.interception_events_per_10min | 15.83 | 20.67 | +4.84 |
| def.interceptions_per_10min | 22.33 | 26 | +3.67 |
| def.tackle_attempts_per_10min | 4.50 | 14.33 | +9.83 |
| def.tackle_success_pct | 54.31 | 64.41 | +10.10 |
| def.tackles_won_per_10min | 2.50 | 9.17 | +6.67 |
| gk.catch_share_pct | 71.19 | 50 | -21.19 |
| gk.catches | 4.67 | 1.17 | -3.50 |
| gk.claims_non_save | 0.50 | 0.67 | +0.17 |
| gk.dive.count | 6.67 | 2.83 | -3.83 |
| gk.dive.down_max_ticks | 50.17 | 45.67 | -4.50 |
| gk.dive.down_mean_ticks | 33.84 | 28.08 | -5.75 |
| gk.dive.duration_max_ticks | 75.50 | 64.50 | -11.00 |
| gk.dive.duration_mean_ticks | 46.66 | 40.08 | -6.58 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0.50 | 0.50 | +0.00 |
| gk.dive.in_goal_scored_pct | 10.42 | 22.22 | +11.81 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 76.14 | 35.67 | -40.48 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 77.64 | 41 | -36.64 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 10.83 | 0.83 | -10.00 |
| gk.dive.live_ball_down_ticks | 88.50 | 41.83 | -46.67 |
| gk.dive.live_ball_down_ticks_per_10min | 88.47 | 41.83 | -46.64 |
| gk.dive.per_10min | 6.66 | 2.83 | -3.83 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 92.19 | 79.81 | -12.39 |
| gk.excursion_mean_s | 0.95 | 0.95 | -0.00 |
| gk.excursions_gt1s_per_10min | 2.00 | 1.17 | -0.83 |
| gk.gathers | 5 | 1.83 | -3.17 |
| gk.goals_conceded | 0.50 | 0.67 | +0.17 |
| gk.goals_conceded_gk_gt3m_off_line | 0.50 | 0.50 | +0.00 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.83 | 1.33 | -0.50 |
| gk.hands.hold_mean_s | 1.38 | 1.18 | -0.20 |
| gk.hands.holds | 5 | 1.67 | -3.33 |
| gk.line_dist_at_conceded_shot_mean_m | 1.87 | 1.92 | +0.05 |
| gk.line_dist_max_m | 7.29 | 8.03 | +0.74 |
| gk.line_dist_mean_m | 4.50 | 4.51 | +0.01 |
| gk.parries | 2.17 | 0.83 | -1.33 |
| gk.parry_central_rest_pct | 0 | 0 | +0.00 |
| gk.pct_outside_6yd | 0.78 | 0.69 | -0.08 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0 | 0 | +0.00 |
| gk.rush_count | 3.17 | 4.50 | +1.33 |
| gk.rush_per_10min | 3.17 | 4.50 | +1.33 |
| gk.saves | 6.83 | 2.33 | -4.50 |
| gk.tips_over | 0 | 0.33 | +0.33 |
| match.fouls | 0.17 | 0 | -0.17 |
| match.goals | 0.50 | 0.67 | +0.17 |
| match.offsides | 0.17 | 0.33 | +0.17 |
| match.passes_completed_pct | 83.55 | 82.22 | -1.33 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 11.33 | 5.50 | -5.83 |
| match.shots_on_target | 7.33 | 2.33 | -5.00 |
| move.accel_from_pos_mean_mps2 | 9.59 | 9.64 | +0.04 |
| move.accel_gt10_pct | 46.14 | 46.36 | +0.23 |
| move.accel_mean_mps2 | 9.59 | 9.61 | +0.02 |
| move.class_time_pct.0 | 5.98 | 6.14 | +0.16 |
| move.class_time_pct.1 | 2.94 | 2.92 | -0.02 |
| move.class_time_pct.2 | 72.05 | 71.28 | -0.77 |
| move.class_time_pct.3 | 19.03 | 19.66 | +0.63 |
| move.dspeed_max_mps_per_tick | 4.02 | 4.12 | +0.10 |
| move.heading_change_p95_deg_per_tick_gt3mps | 3.10 | 3.12 | +0.03 |
| move.heading_change_pct.0_10 | 99.74 | 99.72 | -0.02 |
| move.heading_change_pct.10_45 | 0.25 | 0.27 | +0.02 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | -0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | -0.00 |
| move.heading_sign_flips_per_player_min | 9.17 | 10.07 | +0.90 |
| move.lateral_accel_mean_mps2 | 7.09 | 7.11 | +0.03 |
| move.reversals_per_player_min | 0.01 | 0.01 | +0.00 |
| move.side_flips_by_class.0_per_player_min | 97.17 | 101.9 | +4.75 |
| move.side_flips_by_class.0_share_pct | 26.78 | 27.16 | +0.38 |
| move.side_flips_by_class.1_per_player_min | 44.78 | 49.78 | +5.00 |
| move.side_flips_by_class.1_share_pct | 6.08 | 6.32 | +0.24 |
| move.side_flips_by_class.2_per_player_min | 15.62 | 16.26 | +0.64 |
| move.side_flips_by_class.2_share_pct | 51.89 | 50.36 | -1.53 |
| move.side_flips_by_class.3_per_player_min | 17.38 | 18.93 | +1.55 |
| move.side_flips_by_class.3_share_pct | 15.25 | 16.16 | +0.91 |
| move.side_flips_cause.desired_per_player_min | 6.44 | 7.25 | +0.81 |
| move.side_flips_cause.filter_per_player_min | 13.29 | 13.75 | +0.45 |
| move.side_flips_cause.limiter_per_player_min | 1.10 | 1.07 | -0.03 |
| move.side_flips_cause.sampler_per_player_min | 0.87 | 0.95 | +0.08 |
| move.side_flips_per_player_min | 21.69 | 23.01 | +1.32 |
| move.side_flips_schmitt_per_player_min | 34.38 | 34.62 | +0.24 |
| move.side_flips_speed_ge3_per_player_min | 24.59 | 26.08 | +1.49 |
| move.side_flips_speed_lt3_per_player_min | 10.47 | 11.58 | +1.10 |
| move.speed_oscillation_pct | 3.09 | 3.24 | +0.15 |
| move.turn_rate_mean_deg_per_s | 81.61 | 82.85 | +1.24 |
| pass.attempts_per_10min | 132.5 | 146.8 | +14.36 |
| pass.clearances_per_10min | 7.50 | 5.33 | -2.16 |
| pass.completion.ground_pct | 95.05 | 91.46 | -3.59 |
| pass.completion.lofted_pct | 39.37 | 38.11 | -1.27 |
| pass.completion.switch_pct | 62.50 | 58.33 | -4.17 |
| pass.completion.through_pct | 90.87 | 91.34 | +0.47 |
| pass.completion_pct | 78.82 | 78.49 | -0.33 |
| pass.forward_share_pct | 65.31 | 61.04 | -4.27 |
| pass.ground_share_pct | 35.49 | 39.53 | +4.05 |
| pass.intercepted_pct | 16.89 | 17.85 | +0.96 |
| pass.lofted_share_pct | 26.49 | 24.07 | -2.42 |
| pass.mean_length_m | 16.95 | 16.25 | -0.71 |
| pass.restart_passes_per_10min | 8.66 | 7.50 | -1.16 |
| pass.switch_share_pct | 1.17 | 1.14 | -0.03 |
| pass.through_share_pct | 38.03 | 36.40 | -1.63 |
| press.closing_down_mean_s | 0.38 | 0.33 | -0.05 |
| press.closing_down_median_s | 0.08 | 0.02 | -0.06 |
| press.closing_down_unpressed_pct | 60.79 | 61.42 | +0.63 |
| press.pressure_share_pct | 20.33 | 21.79 | +1.46 |
| press.receptions_per_10min | 145.5 | 160.8 | +15.37 |
| punish.goal_pct_of_high_turnovers | 0 | 3.77 | +3.77 |
| punish.goals_within_10s_per_10min | 0 | 0.33 | +0.33 |
| punish.high_turnovers_won_per_10min | 5.33 | 7.33 | +2.00 |
| punish.shot_pct_of_high_turnovers | 41.06 | 34.15 | -6.91 |
| punish.shots_within_10s_per_10min | 2.67 | 2.33 | -0.33 |
| ref.advantages_played | 0.17 | 0 | -0.17 |
| ref.fouls | 0.17 | 0 | -0.17 |
| ref.fouls.challenge_per_10min | 0.17 | 0 | -0.17 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 0.17 | 0 | -0.17 |
| ref.penalties_awarded | 0 | 0 | +0.00 |
| ref.penalties_conceded | 0 | 0 | +0.00 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0 | 0 | +0.00 |
| ref.yellow_cards_per_10min | 0 | 0 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 20.34 | 20.57 | +0.23 |
| shape.attacking.anchor_dist_m.forward | 25.38 | 24.66 | -0.72 |
| shape.attacking.anchor_dist_m.goalkeeper | 2.25 | 2.24 | -0.00 |
| shape.attacking.anchor_dist_m.midfielder | 18.60 | 16.82 | -1.78 |
| shape.attacking.anchor_dist_shape_m.defender | 16.43 | 15.72 | -0.71 |
| shape.attacking.anchor_dist_shape_m.forward | 20.31 | 19.20 | -1.11 |
| shape.attacking.anchor_dist_shape_m.midfielder | 12.31 | 9.98 | -2.33 |
| shape.attacking.bbox_area_m2 | 1927.7 | 1898.3 | -29.39 |
| shape.attacking.bbox_depth_m | 41.79 | 41.17 | -0.63 |
| shape.attacking.bbox_width_m | 45.08 | 44.94 | -0.14 |
| shape.attacking.length_m | 41.79 | 41.17 | -0.63 |
| shape.attacking.nearest_mate_mean_m | 11.88 | 11.77 | -0.11 |
| shape.attacking.nearest_mate_p10_m | 5.61 | 5.37 | -0.24 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 19.30 | 19.27 | -0.02 |
| shape.attacking.width_m | 45.08 | 44.94 | -0.14 |
| shape.defending.anchor_dist_m.defender | 20.09 | 18.86 | -1.23 |
| shape.defending.anchor_dist_m.forward | 27.09 | 28.04 | +0.95 |
| shape.defending.anchor_dist_m.goalkeeper | 2.53 | 2.50 | -0.03 |
| shape.defending.anchor_dist_m.midfielder | 18.46 | 17.97 | -0.49 |
| shape.defending.anchor_dist_shape_m.defender | 17.36 | 16.80 | -0.56 |
| shape.defending.anchor_dist_shape_m.forward | 21.18 | 20.33 | -0.85 |
| shape.defending.anchor_dist_shape_m.midfielder | 11.96 | 10.26 | -1.70 |
| shape.defending.bbox_area_m2 | 1480.7 | 1443.2 | -37.48 |
| shape.defending.bbox_depth_m | 37.59 | 36.61 | -0.98 |
| shape.defending.bbox_width_m | 37.80 | 37.62 | -0.18 |
| shape.defending.length_m | 37.59 | 36.61 | -0.98 |
| shape.defending.line_x_std_m | 5.78 | 5.55 | -0.23 |
| shape.defending.line_x_variance_m2 | 59.63 | 57.20 | -2.43 |
| shape.defending.nearest_mate_mean_m | 10.27 | 10.12 | -0.15 |
| shape.defending.nearest_mate_p10_m | 5.15 | 4.97 | -0.18 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 72.91 | 70.10 | -2.81 |
| shape.defending.stretch_m | 16.66 | 16.42 | -0.24 |
| shape.defending.swarm2_pct | 0.17 | 0.26 | +0.08 |
| shape.defending.swarm3_pct | 0 | 0 | +0.00 |
| shape.defending.width_m | 37.80 | 37.62 | -0.18 |
| shot.count | 11.33 | 5.50 | -5.83 |
| shot.goals_per_shot | 0.06 | 0.11 | +0.05 |
| shot.mean_distance_m | 18.25 | 12.26 | -5.99 |
| shot.outside_box_pct | 58.24 | 5.56 | -52.69 |
| shot.penalties | 0 | 0 | +0.00 |
| shot.per_10min | 11.33 | 5.50 | -5.83 |
| shot.sot_pct | 64.89 | 46.25 | -18.64 |
| shot.xg | 0.92 | 0.91 | -0.01 |
| shot.xg_per_10min | 0.92 | 0.91 | -0.01 |
| shot.xg_per_shot | 0.08 | 0.16 | +0.08 |
| support.carrier_pct_of_open_play | 15.99 | 16.89 | +0.90 |
| support.cluster_pct | 7.43 | 6.03 | -1.39 |
| support.depth_m | 40.47 | 40.01 | -0.47 |
| support.forward_options_mean | 0.67 | 0.55 | -0.13 |
| support.nearest_option_dist_m | 12.66 | 13.21 | +0.55 |
| support.open_options_mean | 3.47 | 3.37 | -0.09 |
| support.open_options_p10 | 0.17 | 0 | -0.17 |
| support.pass_target_open_pct | 71.48 | 71.01 | -0.47 |
| support.passes_completed_tracked | 102.8 | 115.3 | +12.50 |
| support.release_pass_completed_pct | 59.72 | 54.64 | -5.08 |
| support.releases_per_10min | 3.83 | 4.33 | +0.50 |
| support.run_abandon_per_10min | 0 | 0 | +0.00 |
| support.runs_in_behind_per_10min | 2.17 | 1.67 | -0.50 |
| support.ticks_with_le1_option_pct | 19.92 | 21.49 | +1.56 |
| support.width_m | 44.26 | 44.53 | +0.27 |
| trans.count_per_10min | 20.66 | 20.83 | +0.17 |
| trans.counterpress_pct | 40.41 | 47.70 | +7.29 |
| trans.forward_recovery_speed_mps_0_5s | 7.24 | 7.05 | -0.19 |
| trans.forward_sprint_share_0_5s | 72.03 | 68.70 | -3.33 |
| trans.forward_sprint_share_0_5s_7mps | 61.56 | 57.33 | -4.23 |
| trans.forwards_staying_high_mean | 1.29 | 1.49 | +0.19 |
| trans.in_shape_at_turnover_pct | 63.65 | 62.13 | -1.52 |
| trans.mid_recovery_speed_mps_0_5s | 6.58 | 6.60 | +0.02 |
| trans.mid_sprint_share_0_5s | 61.83 | 62.62 | +0.80 |
| trans.mid_sprint_share_0_5s_7mps | 50.11 | 50.48 | +0.37 |
| trans.outfield_stamina_end_permille | 894.2 | 902.4 | +8.23 |
| trans.pct_outfield_behind_ball_at_3s | 75.93 | 67.54 | -8.39 |
| trans.pct_outfield_behind_ball_at_6s | 82.11 | 72.99 | -9.12 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 10.32 | 4.44 | -5.88 |
| trans.time_to_shape_s | 0.97 | 1.23 | +0.26 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 21.51 | 20.04 | -1.47 |
| trans.time_to_shape_static_s | 0.65 | 1.08 | +0.43 |

Final hashes identical to baseline: false

## 11v11 world_class vs world_class (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 16.50 | 12.33 | -4.17 |
| aerial.headers_clear | 0.17 | 0.83 | +0.67 |
| aerial.headers_pass | 15 | 10 | -5.00 |
| aerial.headers_shot | 1.33 | 1.50 | +0.17 |
| aerial.jumps_gk | 5.67 | 1.83 | -3.83 |
| aerial.jumps_outfield | 34.17 | 33.17 | -1.00 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.03 | 0.04 | +0.01 |
| collision.any.depth_mean_m | 0.01 | 0.01 | -0.00 |
| collision.any.events_per_min | 2.37 | 2.67 | +0.30 |
| collision.any.stuck_mean_ticks | 25.95 | 27.12 | +1.17 |
| collision.any.stuck_pairs | 8.33 | 13.67 | +5.33 |
| collision.any.ticks_gt1cm_per_min | 8.73 | 9.77 | +1.03 |
| collision.any.ticks_per_min | 28.89 | 39.67 | +10.77 |
| collision.correction_vel_corrected_p50_mps | 1.07 | 0.55 | -0.52 |
| collision.correction_vel_corrected_p99_mps | 10.76 | 12.85 | +2.08 |
| collision.correction_vel_corrected_pct | 0.05 | 0.05 | +0.01 |
| collision.correction_vel_max_mps | 12.22 | 13.49 | +1.27 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.04 | 0.04 | +0.01 |
| collision.opponent.depth_max_m | 0.03 | 0.04 | +0.01 |
| collision.opponent.depth_mean_m | 0.01 | 0.01 | -0.00 |
| collision.opponent.events_per_min | 2.37 | 2.67 | +0.30 |
| collision.opponent.stuck_mean_ticks | 25.95 | 27.12 | +1.17 |
| collision.opponent.stuck_pairs | 8.33 | 13.67 | +5.33 |
| collision.opponent.ticks_gt1cm_per_min | 8.73 | 9.77 | +1.03 |
| collision.opponent.ticks_per_min | 28.89 | 39.67 | +10.77 |
| collision.teammate.depth_max_m | 0 | 0 | +0.00 |
| collision.teammate.depth_mean_m | 0 | 0 | +0.00 |
| collision.teammate.events_per_min | 0 | 0 | +0.00 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.teammate.ticks_per_min | 0 | 0 | +0.00 |
| collisions.depth.carrier_episode_mean_ticks | 12.17 | 14.37 | +2.20 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 1081.0 | 1190.7 | +109.62 |
| collisions.depth.max_cm | 2.70 | 3.69 | +0.99 |
| collisions.depth.mean_cm | 0.70 | 0.70 | -0.00 |
| collisions.depth.onset_closing_speed_deep_mean_mps | n/a | 17.15 | n/a |
| collisions.depth.onset_closing_speed_mean_mps | 2.10 | 2.73 | +0.64 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 2.10 | 2.47 | +0.38 |
| collisions.depth.restart_onset_episodes_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0.33 | +0.33 |
| collisions.depth.ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt5cm_per_10min | 0 | 0.33 | +0.33 |
| contact.carrier_episodes_per_10min | 10.33 | 10 | -0.33 |
| contact.controlled_player_episodes_per_10min | 51.32 | 59.83 | +8.51 |
| contact.episodes_per_10min | 105.3 | 116.3 | +11.03 |
| contact.initiated_per_10min | 52.65 | 58.17 | +5.52 |
| contact.off_ball_episodes_per_10min | 84.64 | 96.33 | +11.69 |
| coord.cruise_over72_pct | 43.76 | 45.06 | +1.30 |
| coord.dual_chaser_pct_of_loose | 12.59 | 14.86 | +2.27 |
| coord.dual_chaser_ticks_per_min | 316.1 | 372.8 | +56.70 |
| coord.engagers3_pct_of_carrier_ticks | 0 | 0.07 | +0.07 |
| coord.engagers3_ticks_per_min | 0 | 0.35 | +0.35 |
| coord.mark_steal_per_defender_min | 0.18 | 0.19 | +0.00 |
| coord.max_simultaneous_chasers | 4 | 4.33 | +0.33 |
| def.interception_events_per_10min | 17.66 | 20.83 | +3.17 |
| def.interceptions_per_10min | 21.33 | 25.83 | +4.51 |
| def.tackle_attempts_per_10min | 7.66 | 14.50 | +6.84 |
| def.tackle_success_pct | 72.00 | 77.04 | +5.03 |
| def.tackles_won_per_10min | 5.50 | 11.33 | +5.84 |
| gk.catch_share_pct | 69.84 | 66.67 | -3.17 |
| gk.catches | 3.83 | 1.50 | -2.33 |
| gk.claims_non_save | 0.17 | 0.17 | +0.00 |
| gk.dive.count | 6.17 | 2.17 | -4.00 |
| gk.dive.down_max_ticks | 43.83 | 44.67 | +0.83 |
| gk.dive.down_mean_ticks | 30.51 | 34.46 | +3.95 |
| gk.dive.duration_max_ticks | 62.83 | 67 | +4.17 |
| gk.dive.duration_mean_ticks | 41.76 | 57.10 | +15.33 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0 | 0.33 | +0.33 |
| gk.dive.in_goal_scored_pct | 1.52 | 5.56 | +4.04 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 59.48 | 22.50 | -36.98 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 61.48 | 25.17 | -36.32 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 2.17 | 0 | -2.17 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 12.00 | 4.33 | -7.66 |
| gk.dive.live_ball_down_ticks | 75.67 | 29.50 | -46.17 |
| gk.dive.live_ball_down_ticks_per_10min | 75.65 | 29.50 | -46.15 |
| gk.dive.per_10min | 6.17 | 2.17 | -4.00 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 79.89 | 114.9 | +34.98 |
| gk.excursion_mean_s | 1.35 | 0.95 | -0.40 |
| gk.excursions_gt1s_per_10min | 1.50 | 1.67 | +0.17 |
| gk.gathers | 4 | 1.67 | -2.33 |
| gk.goals_conceded | 0.17 | 0.50 | +0.33 |
| gk.goals_conceded_gk_gt3m_off_line | 0 | 0.33 | +0.33 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 2.00 | 1.52 | -0.48 |
| gk.hands.hold_mean_s | 1.52 | 1.53 | +0.01 |
| gk.hands.holds | 4 | 1.50 | -2.50 |
| gk.line_dist_at_conceded_shot_mean_m | 0.30 | 1.77 | +1.46 |
| gk.line_dist_max_m | 6.53 | 7.74 | +1.21 |
| gk.line_dist_mean_m | 4.49 | 4.47 | -0.01 |
| gk.parries | 2.33 | 1 | -1.33 |
| gk.parry_central_rest_pct | 0 | 0 | +0.00 |
| gk.pct_outside_6yd | 0.44 | 0.73 | +0.29 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0 | 0.17 | +0.17 |
| gk.rush_count | 1.83 | 4.33 | +2.50 |
| gk.rush_per_10min | 1.83 | 4.33 | +2.50 |
| gk.saves | 6.17 | 2.50 | -3.67 |
| gk.tips_over | 0 | 0 | +0.00 |
| match.fouls | 0.17 | 0.17 | +0.00 |
| match.goals | 0.17 | 0.50 | +0.33 |
| match.offsides | 0.17 | 0.33 | +0.17 |
| match.passes_completed_pct | 81.85 | 79.06 | -2.79 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 9 | 4.83 | -4.17 |
| match.shots_on_target | 6.17 | 2.33 | -3.83 |
| move.accel_from_pos_mean_mps2 | 9.65 | 9.84 | +0.19 |
| move.accel_gt10_pct | 46.37 | 47.22 | +0.85 |
| move.accel_mean_mps2 | 9.64 | 9.81 | +0.17 |
| move.class_time_pct.0 | 6.16 | 6.37 | +0.22 |
| move.class_time_pct.1 | 2.79 | 2.76 | -0.03 |
| move.class_time_pct.2 | 71.84 | 72.23 | +0.39 |
| move.class_time_pct.3 | 19.21 | 18.63 | -0.58 |
| move.dspeed_max_mps_per_tick | 4.06 | 4.59 | +0.53 |
| move.heading_change_p95_deg_per_tick_gt3mps | 3.08 | 3.09 | +0.01 |
| move.heading_change_pct.0_10 | 99.74 | 99.72 | -0.02 |
| move.heading_change_pct.10_45 | 0.25 | 0.27 | +0.01 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | +0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | -0.00 |
| move.heading_sign_flips_per_player_min | 9.37 | 10.24 | +0.88 |
| move.lateral_accel_mean_mps2 | 7.05 | 7.16 | +0.11 |
| move.reversals_per_player_min | 0.01 | 0.01 | +0.00 |
| move.side_flips_by_class.0_per_player_min | 95.46 | 104.0 | +8.52 |
| move.side_flips_by_class.0_share_pct | 26.25 | 27.41 | +1.16 |
| move.side_flips_by_class.1_per_player_min | 52.83 | 55.64 | +2.81 |
| move.side_flips_by_class.1_share_pct | 6.61 | 6.37 | -0.24 |
| move.side_flips_by_class.2_per_player_min | 15.88 | 17.22 | +1.34 |
| move.side_flips_by_class.2_share_pct | 50.99 | 51.43 | +0.43 |
| move.side_flips_by_class.3_per_player_min | 18.84 | 19.22 | +0.38 |
| move.side_flips_by_class.3_share_pct | 16.15 | 14.80 | -1.35 |
| move.side_flips_cause.desired_per_player_min | 6.66 | 7.42 | +0.76 |
| move.side_flips_cause.filter_per_player_min | 13.83 | 14.49 | +0.67 |
| move.side_flips_cause.limiter_per_player_min | 1.02 | 1.24 | +0.22 |
| move.side_flips_cause.sampler_per_player_min | 0.87 | 1.03 | +0.16 |
| move.side_flips_per_player_min | 22.37 | 24.19 | +1.81 |
| move.side_flips_schmitt_per_player_min | 34.21 | 35.30 | +1.09 |
| move.side_flips_speed_ge3_per_player_min | 25.38 | 27.26 | +1.88 |
| move.side_flips_speed_lt3_per_player_min | 10.65 | 11.63 | +0.98 |
| move.speed_oscillation_pct | 3.17 | 3.24 | +0.06 |
| move.turn_rate_mean_deg_per_s | 80.85 | 81.48 | +0.62 |
| pass.attempts_per_10min | 144.5 | 154.7 | +10.20 |
| pass.clearances_per_10min | 4.00 | 2.50 | -1.50 |
| pass.completion.ground_pct | 87.45 | 87.08 | -0.37 |
| pass.completion.lofted_pct | 38.45 | 36.02 | -2.43 |
| pass.completion.switch_pct | 47.92 | 66.67 | +18.75 |
| pass.completion.through_pct | 94.69 | 93.94 | -0.75 |
| pass.completion_pct | 78.29 | 76.53 | -1.76 |
| pass.forward_share_pct | 65.95 | 61.98 | -3.98 |
| pass.ground_share_pct | 43.69 | 43.52 | -0.17 |
| pass.intercepted_pct | 14.94 | 16.70 | +1.77 |
| pass.lofted_share_pct | 23.87 | 25.01 | +1.14 |
| pass.mean_length_m | 16.65 | 16.46 | -0.19 |
| pass.restart_passes_per_10min | 10.00 | 12 | +2.00 |
| pass.switch_share_pct | 1.23 | 0.84 | -0.38 |
| pass.through_share_pct | 32.44 | 31.46 | -0.97 |
| press.closing_down_mean_s | 0.45 | 0.34 | -0.11 |
| press.closing_down_median_s | 0.10 | 0.04 | -0.06 |
| press.closing_down_unpressed_pct | 68.00 | 62.45 | -5.56 |
| press.pressure_share_pct | 17.79 | 20.12 | +2.33 |
| press.receptions_per_10min | 155.0 | 168.2 | +13.21 |
| punish.goal_pct_of_high_turnovers | 0 | 1.85 | +1.85 |
| punish.goals_within_10s_per_10min | 0 | 0.17 | +0.17 |
| punish.high_turnovers_won_per_10min | 4.50 | 9.17 | +4.67 |
| punish.shot_pct_of_high_turnovers | 35 | 16.43 | -18.57 |
| punish.shots_within_10s_per_10min | 1.33 | 1.83 | +0.50 |
| ref.advantages_played | 0 | 0 | +0.00 |
| ref.fouls | 0.17 | 0.17 | +0.00 |
| ref.fouls.challenge_per_10min | 0.17 | 0.17 | +0.00 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 0.17 | 0.17 | +0.00 |
| ref.penalties_awarded | 0 | 0.17 | +0.17 |
| ref.penalties_conceded | 0 | 0.17 | +0.17 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0 | 0 | +0.00 |
| ref.yellow_cards_per_10min | 0 | 0 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 21.32 | 20.20 | -1.12 |
| shape.attacking.anchor_dist_m.forward | 23.65 | 23.33 | -0.32 |
| shape.attacking.anchor_dist_m.goalkeeper | 2.26 | 2.24 | -0.02 |
| shape.attacking.anchor_dist_m.midfielder | 17.89 | 18.08 | +0.19 |
| shape.attacking.anchor_dist_shape_m.defender | 17.40 | 15.75 | -1.66 |
| shape.attacking.anchor_dist_shape_m.forward | 18.46 | 18.26 | -0.21 |
| shape.attacking.anchor_dist_shape_m.midfielder | 11.69 | 12.16 | +0.47 |
| shape.attacking.bbox_area_m2 | 1943.7 | 1933.5 | -10.25 |
| shape.attacking.bbox_depth_m | 41.74 | 41.55 | -0.19 |
| shape.attacking.bbox_width_m | 45.50 | 45.52 | +0.02 |
| shape.attacking.length_m | 41.74 | 41.55 | -0.19 |
| shape.attacking.nearest_mate_mean_m | 12.00 | 11.81 | -0.20 |
| shape.attacking.nearest_mate_p10_m | 5.57 | 5.33 | -0.24 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 19.46 | 19.47 | +0.01 |
| shape.attacking.width_m | 45.50 | 45.52 | +0.02 |
| shape.defending.anchor_dist_m.defender | 20.85 | 19.18 | -1.67 |
| shape.defending.anchor_dist_m.forward | 26.47 | 27.03 | +0.55 |
| shape.defending.anchor_dist_m.goalkeeper | 2.56 | 2.59 | +0.03 |
| shape.defending.anchor_dist_m.midfielder | 17.78 | 18.72 | +0.94 |
| shape.defending.anchor_dist_shape_m.defender | 18.61 | 17.20 | -1.41 |
| shape.defending.anchor_dist_shape_m.forward | 20.28 | 20.28 | -0.00 |
| shape.defending.anchor_dist_shape_m.midfielder | 11.37 | 12.17 | +0.80 |
| shape.defending.bbox_area_m2 | 1465.7 | 1468.3 | +2.62 |
| shape.defending.bbox_depth_m | 37.07 | 36.86 | -0.21 |
| shape.defending.bbox_width_m | 37.83 | 38.11 | +0.28 |
| shape.defending.length_m | 37.07 | 36.86 | -0.21 |
| shape.defending.line_x_std_m | 5.77 | 6.26 | +0.49 |
| shape.defending.line_x_variance_m2 | 59.83 | 68.53 | +8.70 |
| shape.defending.nearest_mate_mean_m | 10.28 | 10.09 | -0.19 |
| shape.defending.nearest_mate_p10_m | 5.18 | 4.91 | -0.28 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 71.89 | 69.72 | -2.17 |
| shape.defending.stretch_m | 16.56 | 16.55 | -0.01 |
| shape.defending.swarm2_pct | 0.16 | 0.30 | +0.15 |
| shape.defending.swarm3_pct | 0 | 0 | +0.00 |
| shape.defending.width_m | 37.83 | 38.11 | +0.28 |
| shot.count | 9 | 4.83 | -4.17 |
| shot.goals_per_shot | 0.01 | 0.07 | +0.05 |
| shot.mean_distance_m | 18.78 | 12.93 | -5.85 |
| shot.outside_box_pct | 59.68 | 5.83 | -53.85 |
| shot.penalties | 0 | 0.17 | +0.17 |
| shot.per_10min | 9.00 | 4.83 | -4.16 |
| shot.sot_pct | 65.09 | 46.81 | -18.29 |
| shot.xg | 0.66 | 0.93 | +0.26 |
| shot.xg_per_10min | 0.66 | 0.93 | +0.26 |
| shot.xg_per_shot | 0.07 | 0.17 | +0.10 |
| support.carrier_pct_of_open_play | 14.10 | 14.72 | +0.62 |
| support.cluster_pct | 8.79 | 10.27 | +1.48 |
| support.depth_m | 40.24 | 40.34 | +0.10 |
| support.forward_options_mean | 0.64 | 0.58 | -0.06 |
| support.nearest_option_dist_m | 12.60 | 12.59 | -0.00 |
| support.open_options_mean | 3.47 | 3.24 | -0.23 |
| support.open_options_p10 | 0.17 | 0 | -0.17 |
| support.pass_target_open_pct | 77.96 | 75.02 | -2.94 |
| support.passes_completed_tracked | 110.8 | 116.5 | +5.67 |
| support.release_pass_completed_pct | 66.67 | 80.56 | +13.89 |
| support.releases_per_10min | 3.50 | 3.67 | +0.17 |
| support.run_abandon_per_10min | 0 | 0.17 | +0.17 |
| support.runs_in_behind_per_10min | 1.83 | 0.83 | -1.00 |
| support.ticks_with_le1_option_pct | 19.76 | 22.65 | +2.89 |
| support.width_m | 45.19 | 44.84 | -0.35 |
| trans.count_per_10min | 15.33 | 22.67 | +7.34 |
| trans.counterpress_pct | 46.13 | 58.07 | +11.93 |
| trans.forward_recovery_speed_mps_0_5s | 7.23 | 7.00 | -0.23 |
| trans.forward_sprint_share_0_5s | 71.55 | 67.84 | -3.71 |
| trans.forward_sprint_share_0_5s_7mps | 61.10 | 57.44 | -3.66 |
| trans.forwards_staying_high_mean | 1.36 | 1.77 | +0.41 |
| trans.in_shape_at_turnover_pct | 72.79 | 64.60 | -8.20 |
| trans.mid_recovery_speed_mps_0_5s | 6.49 | 6.59 | +0.10 |
| trans.mid_sprint_share_0_5s | 60.76 | 62.46 | +1.69 |
| trans.mid_sprint_share_0_5s_7mps | 49.20 | 50.10 | +0.90 |
| trans.outfield_stamina_end_permille | 894.4 | 881.7 | -12.73 |
| trans.pct_outfield_behind_ball_at_3s | 75.65 | 72.14 | -3.51 |
| trans.pct_outfield_behind_ball_at_6s | 81.72 | 71.57 | -10.15 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 13.73 | 14.60 | +0.88 |
| trans.time_to_shape_s | 0.79 | 0.87 | +0.08 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 20.17 | 22.27 | +2.10 |
| trans.time_to_shape_static_s | 0.45 | 0.80 | +0.35 |

Final hashes identical to baseline: false

## 11v11 legendary vs legendary (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 16.50 | 15.83 | -0.67 |
| aerial.headers_clear | 0.17 | 0.83 | +0.67 |
| aerial.headers_pass | 15 | 12.33 | -2.67 |
| aerial.headers_shot | 1.33 | 2.67 | +1.33 |
| aerial.jumps_gk | 5.67 | 3.83 | -1.83 |
| aerial.jumps_outfield | 34.17 | 33.17 | -1.00 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.03 | 0.02 | -0.01 |
| collision.any.depth_mean_m | 0.01 | 0.01 | -0.00 |
| collision.any.events_per_min | 2.37 | 2.07 | -0.30 |
| collision.any.stuck_mean_ticks | 25.95 | 27.89 | +1.94 |
| collision.any.stuck_pairs | 8.33 | 9 | +0.67 |
| collision.any.ticks_gt1cm_per_min | 8.73 | 6.97 | -1.77 |
| collision.any.ticks_per_min | 28.89 | 29.20 | +0.31 |
| collision.correction_vel_corrected_p50_mps | 1.07 | 0.60 | -0.47 |
| collision.correction_vel_corrected_p99_mps | 10.76 | 12.97 | +2.20 |
| collision.correction_vel_corrected_pct | 0.05 | 0.05 | +0.00 |
| collision.correction_vel_max_mps | 12.22 | 13.70 | +1.48 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.04 | 0.04 | +0.00 |
| collision.opponent.depth_max_m | 0.03 | 0.02 | -0.01 |
| collision.opponent.depth_mean_m | 0.01 | 0.01 | -0.00 |
| collision.opponent.events_per_min | 2.37 | 2.07 | -0.30 |
| collision.opponent.stuck_mean_ticks | 25.95 | 27.89 | +1.94 |
| collision.opponent.stuck_pairs | 8.33 | 9 | +0.67 |
| collision.opponent.ticks_gt1cm_per_min | 8.73 | 6.97 | -1.77 |
| collision.opponent.ticks_per_min | 28.89 | 29.20 | +0.31 |
| collision.teammate.depth_max_m | 0 | 0 | +0.00 |
| collision.teammate.depth_mean_m | 0 | 0 | +0.00 |
| collision.teammate.events_per_min | 0 | 0 | +0.00 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.teammate.ticks_per_min | 0 | 0 | +0.00 |
| collisions.depth.carrier_episode_mean_ticks | 12.17 | 13.03 | +0.86 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 1081.0 | 884.7 | -196.38 |
| collisions.depth.max_cm | 2.70 | 1.76 | -0.94 |
| collisions.depth.mean_cm | 0.70 | 0.68 | -0.01 |
| collisions.depth.onset_closing_speed_mean_mps | 2.10 | 2.84 | +0.75 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 2.10 | 2.84 | +0.75 |
| collisions.depth.restart_onset_episodes_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| contact.carrier_episodes_per_10min | 10.33 | 11.50 | +1.17 |
| contact.controlled_player_episodes_per_10min | 51.32 | 59.33 | +8.01 |
| contact.episodes_per_10min | 105.3 | 125 | +19.70 |
| contact.initiated_per_10min | 52.65 | 62.50 | +9.85 |
| contact.off_ball_episodes_per_10min | 84.64 | 102 | +17.36 |
| coord.cruise_over72_pct | 43.76 | 45.22 | +1.46 |
| coord.dual_chaser_pct_of_loose | 12.59 | 14.54 | +1.95 |
| coord.dual_chaser_ticks_per_min | 316.1 | 367.6 | +51.54 |
| coord.engagers3_pct_of_carrier_ticks | 0 | 0.02 | +0.02 |
| coord.engagers3_ticks_per_min | 0 | 0.13 | +0.13 |
| coord.mark_steal_per_defender_min | 0.18 | 0.22 | +0.03 |
| coord.max_simultaneous_chasers | 4 | 4.17 | +0.17 |
| def.interception_events_per_10min | 17.66 | 21 | +3.34 |
| def.interceptions_per_10min | 21.33 | 28 | +6.67 |
| def.tackle_attempts_per_10min | 7.66 | 17.50 | +9.84 |
| def.tackle_success_pct | 72.00 | 65.79 | -6.21 |
| def.tackles_won_per_10min | 5.50 | 11.67 | +6.17 |
| gk.catch_share_pct | 69.84 | 48.89 | -20.95 |
| gk.catches | 3.83 | 2 | -1.83 |
| gk.claims_non_save | 0.17 | 0.50 | +0.33 |
| gk.dive.count | 6.17 | 3.83 | -2.33 |
| gk.dive.down_max_ticks | 43.83 | 52 | +8.17 |
| gk.dive.down_mean_ticks | 30.51 | 29.89 | -0.62 |
| gk.dive.duration_max_ticks | 62.83 | 80.50 | +17.67 |
| gk.dive.duration_mean_ticks | 41.76 | 48.88 | +7.11 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0 | 0.67 | +0.67 |
| gk.dive.in_goal_scored_pct | 1.52 | 0 | -1.52 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 59.48 | 60.33 | +0.85 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 61.48 | 65.67 | +4.18 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 2.17 | 0 | -2.17 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 12.00 | 7.33 | -4.66 |
| gk.dive.live_ball_down_ticks | 75.67 | 73 | -2.67 |
| gk.dive.live_ball_down_ticks_per_10min | 75.65 | 73 | -2.65 |
| gk.dive.per_10min | 6.17 | 3.83 | -2.33 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 79.89 | 93.28 | +13.39 |
| gk.excursion_mean_s | 1.35 | 0.96 | -0.39 |
| gk.excursions_gt1s_per_10min | 1.50 | 2 | +0.50 |
| gk.gathers | 4 | 2.50 | -1.50 |
| gk.goals_conceded | 0.17 | 0.33 | +0.17 |
| gk.goals_conceded_gk_gt3m_off_line | 0 | 0.17 | +0.17 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 2.00 | 2.04 | +0.03 |
| gk.hands.hold_mean_s | 1.52 | 1.41 | -0.11 |
| gk.hands.holds | 4 | 2.33 | -1.67 |
| gk.line_dist_at_conceded_shot_mean_m | 0.30 | 1.20 | +0.90 |
| gk.line_dist_max_m | 6.53 | 8.11 | +1.58 |
| gk.line_dist_mean_m | 4.49 | 4.49 | +0.01 |
| gk.parries | 2.33 | 2.17 | -0.17 |
| gk.parry_central_rest_pct | 0 | 0 | +0.00 |
| gk.pct_outside_6yd | 0.44 | 0.68 | +0.23 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0 | 0.17 | +0.17 |
| gk.rush_count | 1.83 | 4 | +2.17 |
| gk.rush_per_10min | 1.83 | 4 | +2.17 |
| gk.saves | 6.17 | 4.17 | -2.00 |
| gk.tips_over | 0 | 0 | +0.00 |
| match.fouls | 0.17 | 0.17 | +0.00 |
| match.goals | 0.17 | 0.33 | +0.17 |
| match.offsides | 0.17 | 0 | -0.17 |
| match.passes_completed_pct | 81.85 | 80.28 | -1.57 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 9 | 6.17 | -2.83 |
| match.shots_on_target | 6.17 | 3.17 | -3.00 |
| move.accel_from_pos_mean_mps2 | 9.65 | 9.87 | +0.22 |
| move.accel_gt10_pct | 46.37 | 47.86 | +1.49 |
| move.accel_mean_mps2 | 9.64 | 9.84 | +0.20 |
| move.class_time_pct.0 | 6.16 | 6.35 | +0.19 |
| move.class_time_pct.1 | 2.79 | 2.71 | -0.09 |
| move.class_time_pct.2 | 71.84 | 72.41 | +0.57 |
| move.class_time_pct.3 | 19.21 | 18.53 | -0.68 |
| move.dspeed_max_mps_per_tick | 4.06 | 4.67 | +0.61 |
| move.heading_change_p95_deg_per_tick_gt3mps | 3.08 | 3.10 | +0.02 |
| move.heading_change_pct.0_10 | 99.74 | 99.72 | -0.02 |
| move.heading_change_pct.10_45 | 0.25 | 0.27 | +0.02 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | +0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | -0.00 |
| move.heading_sign_flips_per_player_min | 9.37 | 10.50 | +1.14 |
| move.lateral_accel_mean_mps2 | 7.05 | 7.28 | +0.23 |
| move.reversals_per_player_min | 0.01 | 0.00 | -0.00 |
| move.side_flips_by_class.0_per_player_min | 95.46 | 100.9 | +5.44 |
| move.side_flips_by_class.0_share_pct | 26.25 | 26.36 | +0.11 |
| move.side_flips_by_class.1_per_player_min | 52.83 | 58.57 | +5.74 |
| move.side_flips_by_class.1_share_pct | 6.61 | 6.52 | -0.09 |
| move.side_flips_by_class.2_per_player_min | 15.88 | 17.41 | +1.53 |
| move.side_flips_by_class.2_share_pct | 50.99 | 51.88 | +0.88 |
| move.side_flips_by_class.3_per_player_min | 18.84 | 20.01 | +1.18 |
| move.side_flips_by_class.3_share_pct | 16.15 | 15.24 | -0.91 |
| move.side_flips_cause.desired_per_player_min | 6.66 | 7.18 | +0.52 |
| move.side_flips_cause.filter_per_player_min | 13.83 | 14.81 | +0.98 |
| move.side_flips_cause.limiter_per_player_min | 1.02 | 1.23 | +0.21 |
| move.side_flips_cause.sampler_per_player_min | 0.87 | 1.09 | +0.22 |
| move.side_flips_per_player_min | 22.37 | 24.31 | +1.94 |
| move.side_flips_schmitt_per_player_min | 34.21 | 36.27 | +2.06 |
| move.side_flips_speed_ge3_per_player_min | 25.38 | 27.22 | +1.84 |
| move.side_flips_speed_lt3_per_player_min | 10.65 | 12.53 | +1.88 |
| move.speed_oscillation_pct | 3.17 | 3.33 | +0.16 |
| move.turn_rate_mean_deg_per_s | 80.85 | 82.97 | +2.12 |
| pass.attempts_per_10min | 144.5 | 161 | +16.54 |
| pass.clearances_per_10min | 4.00 | 2.17 | -1.83 |
| pass.completion.ground_pct | 87.45 | 87.19 | -0.26 |
| pass.completion.lofted_pct | 38.45 | 39.31 | +0.86 |
| pass.completion.switch_pct | 47.92 | 25.00 | -22.92 |
| pass.completion.through_pct | 94.69 | 92.40 | -2.28 |
| pass.completion_pct | 78.29 | 77.26 | -1.02 |
| pass.forward_share_pct | 65.95 | 60.58 | -5.37 |
| pass.ground_share_pct | 43.69 | 41.15 | -2.54 |
| pass.intercepted_pct | 14.94 | 17.55 | +2.61 |
| pass.lofted_share_pct | 23.87 | 24.28 | +0.40 |
| pass.mean_length_m | 16.65 | 16.65 | +0.00 |
| pass.restart_passes_per_10min | 10.00 | 8.17 | -1.83 |
| pass.switch_share_pct | 1.23 | 1.55 | +0.32 |
| pass.through_share_pct | 32.44 | 34.58 | +2.14 |
| press.closing_down_mean_s | 0.45 | 0.34 | -0.10 |
| press.closing_down_median_s | 0.10 | 0.02 | -0.08 |
| press.closing_down_unpressed_pct | 68.00 | 64.48 | -3.52 |
| press.pressure_share_pct | 17.79 | 17.56 | -0.23 |
| press.receptions_per_10min | 155.0 | 172.3 | +17.37 |
| punish.goal_pct_of_high_turnovers | 0 | 1.67 | +1.67 |
| punish.goals_within_10s_per_10min | 0 | 0.17 | +0.17 |
| punish.high_turnovers_won_per_10min | 4.50 | 9.17 | +4.67 |
| punish.shot_pct_of_high_turnovers | 35 | 17.78 | -17.22 |
| punish.shots_within_10s_per_10min | 1.33 | 1.67 | +0.33 |
| ref.advantages_played | 0 | 0.17 | +0.17 |
| ref.fouls | 0.17 | 0.17 | +0.00 |
| ref.fouls.challenge_per_10min | 0.17 | 0.17 | +0.00 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 0.17 | 0.17 | +0.00 |
| ref.penalties_awarded | 0 | 0 | +0.00 |
| ref.penalties_conceded | 0 | 0 | +0.00 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0 | 0 | +0.00 |
| ref.yellow_cards_per_10min | 0 | 0 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 21.32 | 22.06 | +0.74 |
| shape.attacking.anchor_dist_m.forward | 23.65 | 26.32 | +2.67 |
| shape.attacking.anchor_dist_m.goalkeeper | 2.26 | 2.26 | -0.00 |
| shape.attacking.anchor_dist_m.midfielder | 17.89 | 19.56 | +1.68 |
| shape.attacking.anchor_dist_shape_m.defender | 17.40 | 17.85 | +0.45 |
| shape.attacking.anchor_dist_shape_m.forward | 18.46 | 20.71 | +2.25 |
| shape.attacking.anchor_dist_shape_m.midfielder | 11.69 | 13.37 | +1.68 |
| shape.attacking.bbox_area_m2 | 1943.7 | 1873.3 | -70.44 |
| shape.attacking.bbox_depth_m | 41.74 | 40.83 | -0.91 |
| shape.attacking.bbox_width_m | 45.50 | 44.79 | -0.71 |
| shape.attacking.length_m | 41.74 | 40.83 | -0.91 |
| shape.attacking.nearest_mate_mean_m | 12.00 | 11.71 | -0.30 |
| shape.attacking.nearest_mate_p10_m | 5.57 | 5.30 | -0.28 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 19.46 | 19.10 | -0.36 |
| shape.attacking.width_m | 45.50 | 44.79 | -0.71 |
| shape.defending.anchor_dist_m.defender | 20.85 | 21.30 | +0.45 |
| shape.defending.anchor_dist_m.forward | 26.47 | 28.58 | +2.10 |
| shape.defending.anchor_dist_m.goalkeeper | 2.56 | 2.54 | -0.02 |
| shape.defending.anchor_dist_m.midfielder | 17.78 | 19.77 | +1.98 |
| shape.defending.anchor_dist_shape_m.defender | 18.61 | 18.98 | +0.37 |
| shape.defending.anchor_dist_shape_m.forward | 20.28 | 21.61 | +1.33 |
| shape.defending.anchor_dist_shape_m.midfielder | 11.37 | 13.13 | +1.76 |
| shape.defending.bbox_area_m2 | 1465.7 | 1501.3 | +35.62 |
| shape.defending.bbox_depth_m | 37.07 | 37.65 | +0.58 |
| shape.defending.bbox_width_m | 37.83 | 38.23 | +0.39 |
| shape.defending.length_m | 37.07 | 37.65 | +0.58 |
| shape.defending.line_x_std_m | 5.77 | 6.07 | +0.31 |
| shape.defending.line_x_variance_m2 | 59.83 | 63.42 | +3.59 |
| shape.defending.nearest_mate_mean_m | 10.28 | 10.26 | -0.02 |
| shape.defending.nearest_mate_p10_m | 5.18 | 4.86 | -0.32 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 71.89 | 69.18 | -2.72 |
| shape.defending.stretch_m | 16.56 | 16.78 | +0.22 |
| shape.defending.swarm2_pct | 0.16 | 0.14 | -0.02 |
| shape.defending.swarm3_pct | 0 | 0 | +0.00 |
| shape.defending.width_m | 37.83 | 38.23 | +0.39 |
| shot.count | 9 | 6.17 | -2.83 |
| shot.goals_per_shot | 0.01 | 0.04 | +0.03 |
| shot.mean_distance_m | 18.78 | 11.32 | -7.46 |
| shot.outside_box_pct | 59.68 | 0 | -59.68 |
| shot.penalties | 0 | 0 | +0.00 |
| shot.per_10min | 9.00 | 6.17 | -2.83 |
| shot.sot_pct | 65.09 | 52.58 | -12.51 |
| shot.xg | 0.66 | 1.08 | +0.41 |
| shot.xg_per_10min | 0.66 | 1.08 | +0.41 |
| shot.xg_per_shot | 0.07 | 0.17 | +0.10 |
| support.carrier_pct_of_open_play | 14.10 | 14.41 | +0.31 |
| support.cluster_pct | 8.79 | 7.74 | -1.05 |
| support.depth_m | 40.24 | 39.96 | -0.28 |
| support.forward_options_mean | 0.64 | 0.56 | -0.08 |
| support.nearest_option_dist_m | 12.60 | 13.38 | +0.78 |
| support.open_options_mean | 3.47 | 3.42 | -0.04 |
| support.open_options_p10 | 0.17 | 0.17 | +0.00 |
| support.pass_target_open_pct | 77.96 | 76.36 | -1.60 |
| support.passes_completed_tracked | 110.8 | 121.7 | +10.83 |
| support.release_pass_completed_pct | 66.67 | 51.79 | -14.88 |
| support.releases_per_10min | 3.50 | 6.17 | +2.67 |
| support.run_abandon_per_10min | 0 | 0 | +0.00 |
| support.runs_in_behind_per_10min | 1.83 | 1.67 | -0.17 |
| support.ticks_with_le1_option_pct | 19.76 | 19.91 | +0.14 |
| support.width_m | 45.19 | 44.40 | -0.79 |
| trans.count_per_10min | 15.33 | 23.33 | +8.00 |
| trans.counterpress_pct | 46.13 | 53.24 | +7.11 |
| trans.forward_recovery_speed_mps_0_5s | 7.23 | 6.97 | -0.26 |
| trans.forward_sprint_share_0_5s | 71.55 | 67.45 | -4.11 |
| trans.forward_sprint_share_0_5s_7mps | 61.10 | 55.94 | -5.17 |
| trans.forwards_staying_high_mean | 1.36 | 1.87 | +0.51 |
| trans.in_shape_at_turnover_pct | 72.79 | 61.27 | -11.52 |
| trans.mid_recovery_speed_mps_0_5s | 6.49 | 6.61 | +0.12 |
| trans.mid_sprint_share_0_5s | 60.76 | 63.15 | +2.39 |
| trans.mid_sprint_share_0_5s_7mps | 49.20 | 50.48 | +1.28 |
| trans.outfield_stamina_end_permille | 894.4 | 885.3 | -9.15 |
| trans.pct_outfield_behind_ball_at_3s | 75.65 | 69.90 | -5.75 |
| trans.pct_outfield_behind_ball_at_6s | 81.72 | 67.45 | -14.27 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 13.73 | 14.95 | +1.22 |
| trans.time_to_shape_s | 0.79 | 0.99 | +0.20 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 20.17 | 23.61 | +3.44 |
| trans.time_to_shape_static_s | 0.45 | 0.87 | +0.41 |

Final hashes identical to baseline: false


