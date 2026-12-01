# Match analytics

Preset: `levels`

## Level distinctness: 11v11 CPU vs CPU, same level both sides (10 min x 9 seeds from 4)

No two levels play an identical match.

Distinguishable signature metrics (|legendary - amateur| >= 2 standard errors of the seed-to-seed noise): **18 of 24**.

Adjacent levels, signature metrics that differ by >= 2 standard errors of the two levels' seed noise: amateur -> semi_pro: **15**, semi_pro -> professional: **10**, professional -> world_class: **9**, world_class -> legendary: **6**.

| metric | amateur | semi_pro | professional | world_class | legendary | trend | top - bottom | seed SD | z | distinct | adjacent-step z |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|---|
| def.tackle_attempts_per_10min | 3.39 | 12.22 | 18.44 | 21.61 | 25.89 | increasing | +22.50 | 3.98 | +12.0 | **yes** | **+8.1** / **+3.0** / +1.3 / **+2.1** |
| def.tackles_won_per_10min | 2.67 | 6.17 | 10.50 | 13.72 | 17.83 | increasing | +15.17 | 2.93 | +11.0 | **yes** | **+5.5** / **+3.4** / +1.7 / **+2.4** |
| def.interceptions_per_10min | 23.61 | 27 | 32.89 | 33.72 | 34.44 | increasing | +10.84 | 4.20 | +5.5 | **yes** | **+2.8** / **+2.7** / +0.3 / +0.4 |
| press.closing_down_mean_s | 0.44 | 0.41 | 0.34 | 0.38 | 0.27 | non-monotone | -0.17 | 0.07 | -5.3 | **yes** | -1.1 / **-2.2** / +1.3 / **-3.5** |
| press.closing_down_median_s | 0.13 | 0.06 | 0.03 | 0.04 | 0.03 | non-monotone | -0.10 | 0.05 | -4.3 | **yes** | **-2.0** / **-3.3** / +0.9 / -0.3 |
| press.closing_down_unpressed_pct | 53.47 | 53.96 | 51.05 | 56.53 | 56.50 | non-monotone | +3.03 | 3.40 | +1.9 | no | +0.3 / -1.7 / **+3.2** / -0.0 |
| press.pressure_share_pct | 32.52 | 28.18 | 29.58 | 25.53 | 26.63 | non-monotone | -5.90 | 2.70 | -4.6 | **yes** | **-3.6** / +1.4 / **-2.6** / +0.8 |
| pass.attempts_per_10min | 135.6 | 137.2 | 154.8 | 171.2 | 184.1 | increasing | +48.51 | 15.24 | +6.8 | **yes** | +0.4 / +1.7 / +1.6 / **+3.8** |
| pass.through_share_pct | 21.92 | 36.65 | 34.89 | 32.32 | 32.82 | non-monotone | +10.90 | 2.80 | +8.3 | **yes** | **+10.9** / -1.0 / -1.8 / +0.6 |
| pass.lofted_share_pct | 15.98 | 24.34 | 28.15 | 23.98 | 23.82 | non-monotone | +7.83 | 2.45 | +6.8 | **yes** | **+8.3** / **+2.6** / **-3.3** / -0.2 |
| pass.switch_share_pct | 0.46 | 0.29 | 0.77 | 0.46 | 0.63 | non-monotone | +0.17 | 0.30 | +1.2 | no | -1.2 / **+4.1** / **-3.0** / +1.1 |
| pass.forward_share_pct | 68.45 | 67.33 | 62.73 | 60.93 | 59.35 | decreasing | -9.11 | 2.41 | -8.0 | **yes** | -1.4 / **-4.8** / -1.5 / -1.1 |
| pass.mean_length_m | 15.33 | 16.18 | 16.09 | 16.19 | 15.78 | non-monotone | +0.45 | 0.41 | +2.3 | **yes** | **+4.4** / -0.4 / +0.4 / **-2.6** |
| pass.completion_pct | 78.36 | 76.01 | 75.02 | 76.29 | 76.75 | non-monotone | -1.62 | 2.25 | -1.5 | no | **-2.2** / -0.8 / +1.2 / +0.5 |
| shot.per_10min | 5.56 | 5.11 | 4.94 | 3.39 | 3.33 | decreasing | -2.22 | 1.36 | -3.5 | **yes** | -0.7 / -0.2 / **-2.6** / -0.1 |
| shot.sot_pct | 30.67 | 43.12 | 34.89 | 44.01 | 56.38 | non-monotone | +25.71 | 18.93 | +2.9 | **yes** | +1.4 / -0.9 / +0.9 / +1.4 |
| shot.xg_per_shot | 0.17 | 0.29 | 0.28 | 0.21 | 0.22 | non-monotone | +0.05 | 0.07 | +1.6 | no | **+4.1** / -0.3 / **-2.7** / +0.3 |
| shot.goals_per_shot | 0.12 | 0.29 | 0.27 | 0.16 | 0.13 | non-monotone | +0.01 | 0.17 | +0.1 | no | **+2.4** / -0.2 / -1.1 / -0.5 |
| punish.high_turnovers_won_per_10min | 6.11 | 7.11 | 11.50 | 11.06 | 11.83 | non-monotone | +5.72 | 2.68 | +4.5 | **yes** | +1.3 / **+3.2** / -0.3 / +0.6 |
| punish.shot_pct_of_high_turnovers | 31.59 | 18.10 | 16.18 | 11.06 | 11.55 | non-monotone | -20.04 | 11.12 | -3.8 | **yes** | **-2.2** / -0.4 / -1.0 / +0.1 |
| trans.counterpress_pct | 35.58 | 44.39 | 63.92 | 57.84 | 60.29 | non-monotone | +24.72 | 7.94 | +6.6 | **yes** | **+2.0** / **+4.9** / **-2.1** / +0.8 |
| ref.fouls_per_10min | 0.72 | 1.61 | 1.22 | 1.56 | 2.67 | non-monotone | +1.94 | 0.98 | +4.2 | **yes** | **+2.2** / -0.8 / +0.7 / **+2.1** |
| contact.episodes_per_10min | 110.1 | 118.7 | 127.2 | 160.0 | 151 | non-monotone | +40.90 | 16.03 | +5.4 | **yes** | +1.6 / +0.9 / **+3.2** / -1.4 |
| match.goals | 0.72 | 1.33 | 1.22 | 0.56 | 0.44 | non-monotone | -0.28 | 0.58 | -1.0 | no | **+2.0** / -0.3 / **-2.5** / -0.5 |

## Level distinctness: 5v5 CPU vs CPU, same level both sides (10 min x 9 seeds from 4)

No two levels play an identical match.

Distinguishable signature metrics (|legendary - amateur| >= 2 standard errors of the seed-to-seed noise): **18 of 24**.

Adjacent levels, signature metrics that differ by >= 2 standard errors of the two levels' seed noise: amateur -> semi_pro: **12**, semi_pro -> professional: **10**, professional -> world_class: **11**, world_class -> legendary: **9**.

| metric | amateur | semi_pro | professional | world_class | legendary | trend | top - bottom | seed SD | z | distinct | adjacent-step z |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|---|
| def.tackle_attempts_per_10min | 5.83 | 20.26 | 27.05 | 37.78 | 44.50 | increasing | +38.67 | 3.81 | +21.5 | **yes** | **+10.0** / **+3.4** / **+5.2** / **+3.4** |
| def.tackles_won_per_10min | 4.83 | 10.38 | 15.39 | 25.22 | 30.39 | increasing | +25.56 | 2.63 | +20.6 | **yes** | **+6.2** / **+4.3** / **+6.7** / **+3.4** |
| def.interceptions_per_10min | 17.83 | 20.48 | 25.83 | 20.44 | 20.33 | non-monotone | +2.51 | 2.95 | +1.8 | no | **+2.3** / **+3.7** / **-3.3** / -0.1 |
| press.closing_down_mean_s | 0.35 | 0.36 | 0.30 | 0.32 | 0.29 | non-monotone | -0.06 | 0.04 | -3.3 | **yes** | +0.9 / **-4.7** / +1.2 / -1.3 |
| press.closing_down_median_s | 0.12 | 0.07 | 0.06 | 0.06 | 0.05 | non-monotone | -0.06 | 0.04 | -3.6 | **yes** | **-2.1** / -0.9 / +0.4 / -0.7 |
| press.closing_down_unpressed_pct | 49.93 | 46.89 | 46.05 | 47.64 | 48.44 | non-monotone | -1.49 | 2.38 | -1.3 | no | **-2.7** / -0.7 / +1.8 / +0.7 |
| press.pressure_share_pct | 36.73 | 34.27 | 34.52 | 29.98 | 32.96 | non-monotone | -3.77 | 3.21 | -2.5 | **yes** | -1.5 / +0.2 / **-3.6** / **+2.0** |
| pass.attempts_per_10min | 163.0 | 175.0 | 199.5 | 212.3 | 221.2 | increasing | +58.24 | 10.05 | +12.3 | **yes** | **+2.9** / **+5.8** / **+2.7** / +1.6 |
| pass.through_share_pct | 18.04 | 33.15 | 39.05 | 36.67 | 37.68 | non-monotone | +19.64 | 2.60 | +16.0 | **yes** | **+17.5** / **+4.4** / -1.6 / +0.8 |
| pass.lofted_share_pct | 2.84 | 3.46 | 3.98 | 3.00 | 2.97 | non-monotone | +0.12 | 1.05 | +0.2 | no | +1.1 / +0.9 / -1.9 / -0.1 |
| pass.switch_share_pct | 0.98 | 0.91 | 1.06 | 1.36 | 1.70 | non-monotone | +0.71 | 0.62 | +2.5 | **yes** | -0.3 / +0.6 / +1.2 / +1.1 |
| pass.forward_share_pct | 48.28 | 50.87 | 53.07 | 49.70 | 47.66 | non-monotone | -0.62 | 2.55 | -0.5 | no | +1.8 / **+3.1** / **-3.7** / -1.8 |
| pass.mean_length_m | 11.94 | 12.20 | 12.17 | 12.33 | 12.20 | non-monotone | +0.27 | 0.35 | +1.6 | no | +1.6 / -0.2 / +0.9 / -0.7 |
| pass.completion_pct | 86.65 | 85.69 | 86.13 | 86.97 | 86.67 | non-monotone | +0.02 | 1.66 | +0.0 | no | -1.3 / +0.6 / +1.2 / -0.3 |
| shot.per_10min | 10.88 | 11.60 | 11.50 | 8.78 | 7.67 | non-monotone | -3.22 | 2.02 | -3.4 | **yes** | +0.6 / -0.1 / **-4.0** / -1.4 |
| shot.sot_pct | 31.13 | 54.50 | 57.28 | 48.74 | 66.81 | non-monotone | +35.68 | 12.31 | +6.1 | **yes** | **+3.6** / +0.5 / -1.7 / **+3.8** |
| shot.xg_per_shot | 0.22 | 0.25 | 0.25 | 0.21 | 0.26 | non-monotone | +0.05 | 0.04 | +2.5 | **yes** | +1.7 / -0.1 / **-2.8** / **+3.0** |
| shot.goals_per_shot | 0.07 | 0.22 | 0.25 | 0.19 | 0.40 | non-monotone | +0.33 | 0.11 | +6.4 | **yes** | **+4.3** / +0.8 / -1.5 / **+3.1** |
| punish.high_turnovers_won_per_10min | 5.27 | 8.66 | 11.72 | 11.11 | 11.83 | non-monotone | +6.56 | 1.92 | +7.3 | **yes** | **+3.8** / **+2.7** / -0.6 / +1.0 |
| punish.shot_pct_of_high_turnovers | 39.78 | 41.77 | 25.60 | 24.81 | 17.63 | non-monotone | -22.15 | 11.16 | -4.2 | **yes** | +0.3 / **-3.7** / -0.3 / **-2.8** |
| trans.counterpress_pct | 30.46 | 40.36 | 52.28 | 50.89 | 53.32 | non-monotone | +22.85 | 5.70 | +8.5 | **yes** | **+3.0** / **+4.8** / -0.7 / +1.3 |
| ref.fouls_per_10min | 0.33 | 0.44 | 0.17 | 1.28 | 1.67 | non-monotone | +1.33 | 0.68 | +4.2 | **yes** | +0.5 / -1.6 / **+5.0** / +0.9 |
| contact.episodes_per_10min | 97.17 | 99.02 | 99.43 | 125.4 | 141.6 | increasing | +44.38 | 11.53 | +8.2 | **yes** | +0.3 / +0.1 / **+5.3** / **+2.8** |
| match.goals | 0.89 | 2.50 | 2.83 | 1.33 | 2.83 | non-monotone | +1.94 | 0.91 | +4.5 | **yes** | **+4.0** / +0.7 / **-4.0** / **+3.3** |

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
| 5v5_amateur_vs_amateur_10min_9x4 | 11 / 10.78 | 25.80 **low** / 36.46 **low** | 0.44 / 0.22 **low** | 0 **low** / 0 **low** | 0 / 0 | 87.35 / 85.95 |
| 5v5_semi_pro_vs_semi_pro_10min_9x4 | 11.44 / 11.78 | 50.30 **high** / 58.69 **high** | 0.44 / 0.44 | 0 **low** / 0.11 | 0 / 0 | 84.71 / 86.68 |
| 5v5_professional_vs_professional_10min_9x4 | 11.22 / 11.78 | 49.94 / 64.62 **high** | 0.22 **low** / 0.11 **low** | 0 **low** / 0 **low** | 0 / 0 | 85.99 / 86.27 |
| 5v5_world_class_vs_world_class_10min_9x4 | 7.11 **low** / 10.44 | 43.06 / 54.42 **high** | 1.33 / 1.22 | 0 **low** / 0.33 | 0 / 0 | 86.62 / 87.32 |
| 5v5_legendary_vs_legendary_10min_9x4 | 8.11 / 7.22 **low** | 67.14 **high** / 66.47 **high** | 1.56 / 1.78 | 0 **low** / 0.22 | 0 / 0 | 85.66 / 87.68 |
| 11v11_amateur_vs_amateur_10min_9x4 | 4.56 / 6.56 | 31.98 **low** / 29.35 **low** | 0.89 / 0.56 | 0.22 / 0.11 | 0 / 0 | 78.24 / 78.49 |
| 11v11_semi_pro_vs_semi_pro_10min_9x4 | 4.89 / 5.33 | 50.08 / 36.15 **low** | 1.44 / 1.78 | 0.22 / 0.11 | 0 / 0 | 75.86 **low** / 76.17 **low** |
| 11v11_professional_vs_professional_10min_9x4 | 4.11 / 5.78 | 30.19 **low** / 39.60 **low** | 0.78 / 1.67 | 0.22 / 0.11 | 0 / 0 | 74.08 **low** / 75.95 **low** |
| 11v11_world_class_vs_world_class_10min_9x4 | 3.89 **low** / 2.89 **low** | 47.09 / 40.93 **low** | 1.56 / 1.56 | 0.33 / 0.11 | 0 / 0 | 76.71 **low** / 75.87 **low** |
| 11v11_legendary_vs_legendary_10min_9x4 | 3.78 **low** / 2.89 **low** | 52.96 / 59.79 **high** | 2.56 **high** / 2.78 **high** | 0.22 / 0.67 **high** | 0 / 0 | 76.52 **low** / 76.97 **low** |

## 5v5 amateur vs amateur (10 min x 9 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 9 --seed-base 4 --minutes 10 --home-difficulty amateur --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `373644fe313e9276` | |
| 5 | `b550e72d3b2c32d4` | |
| 6 | `f06459301ba955cf` | |
| 7 | `0f8d92f58b21c5d0` | |
| 8 | `062c01841d6d4ef8` | |
| 9 | `9e11d4d6eedd48d1` | |
| 10 | `3714f9805979d657` | |
| 11 | `26addbc74c411f00` | |
| 12 | `48819e0c47088080` | |

Match meta (mean over seeds): goals_total = 1.78, open_play_minutes = 10.00, open_play_pct_of_ticks = 96.70, shots_total = 21.78, ticks_simulated = 37250.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.44 | 0.22 | **0.33** |
| goals | 0.78 | 1 | **0.89** |
| offsides | 0.56 | 0.67 | **0.61** |
| passes_completed_pct | 88.69 | 89.50 | **89.10** |
| possession_pct | 51.91 | 48.09 | **50** |
| shots | 11 | 10.78 | **10.89** |
| shots_on_target | 3.11 | 4.44 | **3.78** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 11 | 10.78 | **10.89** |
| goals_per_shot | 0.06 | 0.08 | **0.07** |
| mean_distance_m | 11.39 | 10.60 | **11.00** |
| outside_box_pct | 53.33 | 44.04 | **48.69** |
| penalties | 0 | 0.11 | **0.06** |
| per_10min | 10.99 | 10.77 | **10.88** |
| sot_pct | 25.80 | 36.46 | **31.13** |
| xg | 2.31 | 2.39 | **2.35** |
| xg_per_10min | 2.31 | 2.39 | **2.35** |
| xg_per_shot | 0.20 | 0.24 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 164.8 | 161.1 | **163.0** |
| clearances_per_10min | 1.55 | 1.33 | **1.44** |
| completion.ground_pct | 88.49 | 87.01 | **87.75** |
| completion.lofted_pct | 53.92 | 51.20 | **52.56** |
| completion.switch_pct | 40.48 | 19.44 | **29.96** |
| completion.through_pct | 87.65 | 86.34 | **86.99** |
| completion_pct | 87.35 | 85.95 | **86.65** |
| forward_share_pct | 51.08 | 45.48 | **48.28** |
| ground_share_pct | 77.33 | 80.90 | **79.12** |
| intercepted_pct | 11.23 | 11.12 | **11.17** |
| lofted_share_pct | 3.20 | 2.49 | **2.84** |
| mean_length_m | 12.05 | 11.83 | **11.94** |
| restart_passes_per_10min | 9.11 | 8.66 | **8.88** |
| switch_share_pct | 0.92 | 1.05 | **0.98** |
| through_share_pct | 19.47 | 16.61 | **18.04** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 13.66 | 16.33 | **14.99** |
| interceptions_per_10min | 17.44 | 18.21 | **17.83** |
| tackle_attempts_per_10min | 6.22 | 5.44 | **5.83** |
| tackle_success_pct | 81.47 | 87.43 | **84.45** |
| tackles_won_per_10min | 5.11 | 4.55 | **4.83** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.33 | 0.37 | **0.35** |
| closing_down_median_s | 0.11 | 0.13 | **0.12** |
| closing_down_unpressed_pct | 49.61 | 50.25 | **49.93** |
| pressure_share_pct | 36.25 | 37.21 | **36.73** |
| receptions_per_10min | 171.9 | 177.3 | **174.6** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 5.09 | **2.55** |
| goals_within_10s_per_10min | 0 | 0.33 | **0.17** |
| high_turnovers_won_per_10min | 4.66 | 5.89 | **5.27** |
| shot_pct_of_high_turnovers | 46.46 | 33.11 | **39.78** |
| shots_within_10s_per_10min | 2.33 | 2.22 | **2.28** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.11 | 0.22 | **0.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.44 | 0.22 | **0.33** |
| fouls.challenge_per_10min | 0.33 | 0.11 | **0.22** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.11 | 0.11 | **0.11** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.44 | 0.22 | **0.33** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0.11 | **0.06** |
| penalties_conceded | 0.11 | 0 | **0.06** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 12.33 | 9.55 | **10.94** |
| controlled_player_episodes_per_10min | 65.97 | 66.42 | **66.19** |
| episodes_per_10min | 97.17 | 97.17 | **97.17** |
| initiated_per_10min | 45.19 | 51.98 | **48.59** |
| off_ball_episodes_per_10min | 75.29 | 75.29 | **75.29** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 33.54 | 40.74 | **37.14** |
| catches | 1.67 | 1.33 | **1.50** |
| claims_non_save | 1.11 | 1.67 | **1.39** |
| dive.count | 4.22 | 4.22 | **4.22** |
| dive.down_max_ticks | 33.33 | 41.44 | **37.39** |
| dive.down_mean_ticks | 17.39 | 23.94 | **20.66** |
| dive.duration_max_ticks | 47.33 | 61 | **54.17** |
| dive.duration_mean_ticks | 32.86 | 40.69 | **36.77** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.22 | **0.11** |
| dive.in_goal_scored_pct | 10.93 | 3.44 | **7.18** |
| dive.live_ball_down.airborne_ticks_per_10min | 52.76 | 50.65 | **51.70** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 60.86 | 62.31 | **61.59** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 2.10 | **1.05** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 6 | 6.44 | **6.22** |
| dive.live_ball_down_ticks | 66.89 | 70.89 | **68.89** |
| dive.live_ball_down_ticks_per_10min | 66.86 | 70.85 | **68.86** |
| dive.per_10min | 4.22 | 4.22 | **4.22** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 66.34 | 77.63 | **71.99** |
| excursion_mean_s | 0.26 | 0.17 | **0.22** |
| excursions_gt1s_per_10min | 0.11 | 0 | **0.06** |
| gathers | 2.78 | 3 | **2.89** |
| goals_conceded | 1 | 0.78 | **0.89** |
| goals_conceded_gk_gt3m_off_line | 0.56 | 0.56 | **0.56** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.53 | 1.44 | **1.49** |
| hands.hold_mean_s | 1.33 | 1.26 | **1.29** |
| hands.holds | 2.22 | 2 | **2.11** |
| line_dist_at_conceded_shot_mean_m | 1.98 | 2.06 | **2.02** |
| line_dist_max_m | 5.80 | 5.34 | **5.57** |
| line_dist_mean_m | 3.06 | 3.09 | **3.07** |
| parries | 3 | 1.44 | **2.22** |
| parry_central_rest_pct | 9.38 | 8.33 | **8.85** |
| pct_outside_6yd | 0.04 | 0.03 | **0.04** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.22 | 0.11 | **0.17** |
| rush_count | 0.44 | 0.44 | **0.44** |
| rush_per_10min | 0.44 | 0.44 | **0.44** |
| saves | 5 | 3.44 | **4.22** |
| tips_over | 0.33 | 0.67 | **0.50** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.77 | 9.93 | **9.85** |
| attacking.anchor_dist_m.forward | 12.01 | 12.55 | **12.28** |
| attacking.anchor_dist_m.goalkeeper | 1.12 | 1.13 | **1.13** |
| attacking.anchor_dist_m.midfielder | 15.98 | 15.42 | **15.70** |
| attacking.anchor_dist_shape_m.defender | 4.94 | 5.27 | **5.11** |
| attacking.anchor_dist_shape_m.forward | 9.00 | 9.38 | **9.19** |
| attacking.anchor_dist_shape_m.midfielder | 9.26 | 8.37 | **8.82** |
| attacking.bbox_area_m2 | 362.7 | 358.1 | **360.4** |
| attacking.bbox_depth_m | 21.01 | 20.70 | **20.85** |
| attacking.bbox_width_m | 17.43 | 17.48 | **17.45** |
| attacking.length_m | 21.01 | 20.70 | **20.85** |
| attacking.nearest_mate_mean_m | 11.20 | 11.14 | **11.17** |
| attacking.nearest_mate_p10_m | 4.52 | 4.37 | **4.44** |
| attacking.pct_of_open_play | 50.56 | 49.44 | **50** |
| attacking.stretch_m | 10.11 | 10.03 | **10.07** |
| attacking.width_m | 17.43 | 17.48 | **17.45** |
| defending.anchor_dist_m.defender | 8.71 | 8.58 | **8.65** |
| defending.anchor_dist_m.forward | 15.10 | 15.17 | **15.14** |
| defending.anchor_dist_m.goalkeeper | 1.36 | 1.35 | **1.35** |
| defending.anchor_dist_m.midfielder | 13.94 | 13.47 | **13.71** |
| defending.anchor_dist_shape_m.defender | 7.68 | 7.94 | **7.81** |
| defending.anchor_dist_shape_m.forward | 8.42 | 8.33 | **8.37** |
| defending.anchor_dist_shape_m.midfielder | 6.97 | 6.84 | **6.91** |
| defending.bbox_area_m2 | 297.7 | 281.3 | **289.5** |
| defending.bbox_depth_m | 16.58 | 16.22 | **16.40** |
| defending.bbox_width_m | 17.25 | 16.83 | **17.04** |
| defending.length_m | 16.58 | 16.22 | **16.40** |
| defending.line_x_std_m | 4.57 | 4.27 | **4.42** |
| defending.line_x_variance_m2 | 31.57 | 28.41 | **29.99** |
| defending.nearest_mate_mean_m | 10.40 | 10.14 | **10.27** |
| defending.nearest_mate_p10_m | 5.45 | 5.25 | **5.35** |
| defending.pct_of_open_play | 49.44 | 50.56 | **50** |
| defending.pct_outfield_behind_ball | 61.96 | 64.00 | **62.98** |
| defending.stretch_m | 8.72 | 8.51 | **8.61** |
| defending.swarm2_pct | 0.05 | 0.11 | **0.08** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 17.25 | 16.83 | **17.04** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 22.21 | 20.54 | **21.38** |
| counterpress_pct | 31.38 | 29.54 | **30.46** |
| forward_recovery_speed_mps_0_5s | 5.87 | 6.02 | **5.94** |
| forward_sprint_share_0_5s | 49.68 | 52.71 | **51.19** |
| forward_sprint_share_0_5s_7mps | 38.93 | 40.77 | **39.85** |
| forwards_staying_high_mean | 0.77 | 0.80 | **0.78** |
| in_shape_at_turnover_pct | 31.36 | 32.87 | **32.12** |
| mid_recovery_speed_mps_0_5s | 6.21 | 6.24 | **6.22** |
| mid_sprint_share_0_5s | 55.15 | 55.65 | **55.40** |
| mid_sprint_share_0_5s_7mps | 45.05 | 45.27 | **45.16** |
| outfield_stamina_end_permille | 992.8 | 990.3 | **991.5** |
| pct_outfield_behind_ball_at_3s | 59.55 | 56.88 | **58.22** |
| pct_outfield_behind_ball_at_6s | 67.88 | 65.21 | **66.54** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 12.16 | 12.50 | **12.33** |
| time_to_shape_s | 1.55 | 1.52 | **1.54** |
| time_to_shape_static_capped_pct | 0.79 | 1.97 | **1.38** |
| time_to_shape_static_excluded_pct | 31.55 | 28.92 | **30.23** |
| time_to_shape_static_s | 1.94 | 2.00 | **1.97** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.98 | 21.13 | **22.05** |
| cluster_pct | 1.39 | 1.64 | **1.52** |
| depth_m | 20.93 | 20.63 | **20.78** |
| forward_options_mean | 0.21 | 0.17 | **0.19** |
| nearest_option_dist_m | 12.88 | 12.76 | **12.82** |
| open_options_mean | 1.21 | 1.18 | **1.20** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 65.77 | 66.93 | **66.35** |
| passes_completed_tracked | 141.9 | 136.6 | **139.2** |
| release_pass_completed_pct | 68.29 | 73.78 | **71.04** |
| releases_per_10min | 12.44 | 8.55 | **10.50** |
| run_abandon_per_10min | 0.22 | 0.11 | **0.17** |
| runs_in_behind_per_10min | 4.33 | 3.78 | **4.05** |
| ticks_with_le1_option_pct | 59.16 | 60.10 | **59.63** |
| width_m | 17.55 | 17.67 | **17.61** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.74 | 11.93 | **11.83** |
| accel_gt10_pct | 43.74 | 44.16 | **43.95** |
| accel_mean_mps2 | 11.71 | 11.90 | **11.81** |
| class_time_pct.0 | 12.30 | 11.78 | **12.04** |
| class_time_pct.1 | 7.48 | 8.08 | **7.78** |
| class_time_pct.2 | 59.52 | 59.27 | **59.39** |
| class_time_pct.3 | 20.70 | 20.87 | **20.78** |
| dspeed_max_mps_per_tick | 6.38 | 6.69 | **6.54** |
| heading_change_p95_deg_per_tick_gt3mps | 4.50 | 4.52 | **4.51** |
| heading_change_pct.0_10 | 98.01 | 97.97 | **97.99** |
| heading_change_pct.10_45 | 1.98 | 2.02 | **2.00** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 11.02 | 10.94 | **10.98** |
| lateral_accel_mean_mps2 | 7.82 | 7.93 | **7.88** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 91.86 | 92.52 | **92.19** |
| side_flips_by_class.0_share_pct | 42.00 | 40.95 | **41.47** |
| side_flips_by_class.1_per_player_min | 25.40 | 24.68 | **25.04** |
| side_flips_by_class.1_share_pct | 7.14 | 7.43 | **7.29** |
| side_flips_by_class.2_per_player_min | 18.18 | 18.37 | **18.28** |
| side_flips_by_class.2_share_pct | 40.21 | 41.07 | **40.64** |
| side_flips_by_class.3_per_player_min | 13.86 | 13.50 | **13.68** |
| side_flips_by_class.3_share_pct | 10.66 | 10.55 | **10.60** |
| side_flips_cause.desired_per_player_min | 11.90 | 11.46 | **11.68** |
| side_flips_cause.filter_per_player_min | 12.49 | 12.47 | **12.48** |
| side_flips_cause.limiter_per_player_min | 1.24 | 1.25 | **1.25** |
| side_flips_cause.sampler_per_player_min | 1.31 | 1.42 | **1.36** |
| side_flips_per_player_min | 26.93 | 26.60 | **26.77** |
| side_flips_schmitt_per_player_min | 40.02 | 39.77 | **39.90** |
| side_flips_speed_ge3_per_player_min | 36.33 | 35.57 | **35.95** |
| side_flips_speed_lt3_per_player_min | 10.64 | 10.73 | **10.69** |
| speed_oscillation_pct | 4.99 | 5.05 | **5.02** |
| turn_rate_mean_deg_per_s | 105.5 | 106.6 | **106.1** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.02 | 0.02 | **0.02** |
| any.events_per_min | 0.01 | 0.01 | **0.01** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.01 | 0.01 | **0.01** |
| any.ticks_per_min | 0.01 | 0.01 | **0.01** |
| correction_vel_corrected_p50_mps | 0.40 | 0.40 | **0.40** |
| correction_vel_corrected_p99_mps | 10.40 | 10.75 | **10.57** |
| correction_vel_corrected_pct | 0.07 | 0.07 | **0.07** |
| correction_vel_max_mps | 12.42 | 12.13 | **12.27** |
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
| teammate.depth_max_m | 0 | 0.02 | **0.01** |
| teammate.depth_mean_m | 0 | 0.02 | **0.01** |
| teammate.events_per_min | 0 | 0.01 | **0.01** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.01 | **0.01** |
| teammate.ticks_per_min | 0 | 0.01 | **0.01** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 2.44 | 2.44 | **2.44** |
| depth.mean_cm | 22.00 | 22.00 | **22.00** |
| depth.restart_onset_episodes_per_10min | 0.11 | 0.11 | **0.11** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.11 | 0.11 | **0.11** |
| depth.ticks_gt5cm_per_10min | 0.11 | 0.11 | **0.11** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 28.81 | 28.24 | **28.53** |
| dual_chaser_pct_of_loose | 14.25 | 14.34 | **14.29** |
| dual_chaser_ticks_per_min | 281.8 | 282.3 | **282.0** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.13 | 0.11 | **0.12** |
| max_simultaneous_chasers | 3.33 | 3.44 | **3.39** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 3.11 | 4.22 | **3.67** |
| headers_clear | 0.89 | 1 | **0.94** |
| headers_pass | 1.22 | 1.78 | **1.50** |
| headers_shot | 1 | 1.44 | **1.22** |
| jumps_gk | 5.44 | 5.22 | **5.33** |
| jumps_outfield | 9.33 | 8.67 | **9** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.85 | 16.40 | 31-46 |
| width_m | 17.45 | 17.04 | 35-48 |
| stretch_m | 10.07 | 8.61 | 7-16 |
| nearest_mate_mean_m | 11.17 | 10.27 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.44 | 5.35 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 semi_pro vs semi_pro (10 min x 9 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 9 --seed-base 4 --minutes 10 --home-difficulty semi_pro --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `89a1343d25934ab4` | |
| 5 | `93d0ce4bf2de896a` | |
| 6 | `c10a1bac04e055cb` | |
| 7 | `dde4eedc72d775c7` | |
| 8 | `2994a644bf9b9c4f` | |
| 9 | `5d21a3bd20f7b632` | |
| 10 | `f3f49b5376d60081` | |
| 11 | `e754b6f3a9672ecf` | |
| 12 | `6b3e50d3dcb1bd86` | |

Match meta (mean over seeds): goals_total = 5, open_play_minutes = 10.01, open_play_pct_of_ticks = 94.19, shots_total = 23.22, ticks_simulated = 38262.1

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.44 | 0.44 | **0.44** |
| goals | 2.78 | 2.22 | **2.50** |
| offsides | 0.89 | 0.67 | **0.78** |
| passes_completed_pct | 85.89 | 87.21 | **86.55** |
| possession_pct | 47.05 | 52.95 | **50** |
| shots | 11.44 | 11.78 | **11.61** |
| shots_on_target | 5.67 | 6.78 | **6.22** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 11.44 | 11.78 | **11.61** |
| goals_per_shot | 0.25 | 0.19 | **0.22** |
| mean_distance_m | 10.30 | 9.77 | **10.04** |
| outside_box_pct | 48.10 | 38.37 | **43.23** |
| penalties | 0.11 | 0 | **0.06** |
| per_10min | 11.43 | 11.76 | **11.60** |
| sot_pct | 50.30 | 58.69 | **54.50** |
| xg | 2.75 | 3.03 | **2.89** |
| xg_per_10min | 2.75 | 3.03 | **2.89** |
| xg_per_shot | 0.24 | 0.26 | **0.25** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 165.4 | 184.6 | **175.0** |
| clearances_per_10min | 1.78 | 2.33 | **2.05** |
| completion.ground_pct | 88.31 | 88.96 | **88.64** |
| completion.lofted_pct | 52.90 | 51.48 | **52.19** |
| completion.switch_pct | 40.48 | 64.58 | **52.53** |
| completion.through_pct | 82.02 | 84.80 | **83.41** |
| completion_pct | 84.71 | 86.68 | **85.69** |
| forward_share_pct | 52.09 | 49.66 | **50.87** |
| ground_share_pct | 61.49 | 65.29 | **63.39** |
| intercepted_pct | 12.38 | 11.23 | **11.80** |
| lofted_share_pct | 3.95 | 2.98 | **3.46** |
| mean_length_m | 12.31 | 12.09 | **12.20** |
| restart_passes_per_10min | 9.99 | 9.88 | **9.93** |
| switch_share_pct | 0.95 | 0.87 | **0.91** |
| through_share_pct | 34.56 | 31.73 | **33.15** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 19.65 | 19.54 | **19.60** |
| interceptions_per_10min | 20.65 | 20.32 | **20.48** |
| tackle_attempts_per_10min | 19.54 | 20.98 | **20.26** |
| tackle_success_pct | 52.36 | 50.89 | **51.62** |
| tackles_won_per_10min | 10.33 | 10.43 | **10.38** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.35 | 0.38 | **0.36** |
| closing_down_median_s | 0.07 | 0.08 | **0.07** |
| closing_down_unpressed_pct | 46.52 | 47.26 | **46.89** |
| pressure_share_pct | 36.11 | 32.43 | **34.27** |
| receptions_per_10min | 201.8 | 180.4 | **191.1** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 12.45 | 11.03 | **11.74** |
| goals_within_10s_per_10min | 0.89 | 0.89 | **0.89** |
| high_turnovers_won_per_10min | 7.66 | 9.66 | **8.66** |
| shot_pct_of_high_turnovers | 44.29 | 39.25 | **41.77** |
| shots_within_10s_per_10min | 3.44 | 3.66 | **3.55** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.11 | 0.11 | **0.11** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.44 | 0.44 | **0.44** |
| fouls.challenge_per_10min | 0.33 | 0.44 | **0.39** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.11 | 0 | **0.06** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.44 | 0.44 | **0.44** |
| fouls_per_yellow | NaN | 1 | **1** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.11 | 0 | **0.06** |
| penalties_conceded | 0 | 0.11 | **0.06** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0.11 | **0.06** |
| yellow_cards_per_10min | 0 | 0.11 | **0.06** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 15.32 | 15.99 | **15.65** |
| controlled_player_episodes_per_10min | 70.71 | 68.94 | **69.82** |
| episodes_per_10min | 99.02 | 99.02 | **99.02** |
| initiated_per_10min | 50.95 | 48.07 | **49.51** |
| off_ball_episodes_per_10min | 67.72 | 67.72 | **67.72** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 42.37 | 51.07 | **46.72** |
| catches | 3 | 2.33 | **2.67** |
| claims_non_save | 1.56 | 1 | **1.28** |
| dive.count | 6.78 | 5.56 | **6.17** |
| dive.down_max_ticks | 35.22 | 36.56 | **35.89** |
| dive.down_mean_ticks | 19.66 | 18.69 | **19.18** |
| dive.duration_max_ticks | 49.56 | 48.11 | **48.83** |
| dive.duration_mean_ticks | 30.16 | 30.17 | **30.16** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 6.63 | 12.04 | **9.33** |
| dive.live_ball_down.airborne_ticks_per_10min | 89.02 | 58.62 | **73.82** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 95.46 | 66.95 | **81.21** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 1.78 | **0.89** |
| dive.live_ball_down.scramble_ticks_per_10min | 17.10 | 9.32 | **13.21** |
| dive.live_ball_down_ticks | 112.7 | 78.11 | **95.39** |
| dive.live_ball_down_ticks_per_10min | 112.6 | 78.05 | **95.31** |
| dive.per_10min | 6.77 | 5.55 | **6.16** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 58.88 | 59.76 | **59.32** |
| excursion_mean_s | 0.04 | 0.13 | **0.09** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 4.56 | 3.33 | **3.94** |
| goals_conceded | 2.22 | 2.78 | **2.50** |
| goals_conceded_gk_gt3m_off_line | 0.56 | 1.11 | **0.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.55 | 1.72 | **1.63** |
| hands.hold_mean_s | 1.15 | 1.47 | **1.31** |
| hands.holds | 3.56 | 2.56 | **3.06** |
| line_dist_at_conceded_shot_mean_m | 2.23 | 2.47 | **2.35** |
| line_dist_max_m | 5.39 | 5.60 | **5.50** |
| line_dist_mean_m | 3.07 | 3.10 | **3.09** |
| parries | 3.44 | 1.78 | **2.61** |
| parry_central_rest_pct | 0 | 4.17 | **2.08** |
| pct_outside_6yd | 0.01 | 0.05 | **0.03** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0.11 | **0.22** |
| rush_count | 0.56 | 0.89 | **0.72** |
| rush_per_10min | 0.55 | 0.89 | **0.72** |
| saves | 6.67 | 4.67 | **5.67** |
| tips_over | 0.22 | 0.56 | **0.39** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.06 | 9.59 | **9.32** |
| attacking.anchor_dist_m.forward | 12.67 | 12.20 | **12.44** |
| attacking.anchor_dist_m.goalkeeper | 1.15 | 1.10 | **1.13** |
| attacking.anchor_dist_m.midfielder | 14.88 | 17.22 | **16.05** |
| attacking.anchor_dist_shape_m.defender | 5.10 | 5.24 | **5.17** |
| attacking.anchor_dist_shape_m.forward | 9.04 | 8.87 | **8.96** |
| attacking.anchor_dist_shape_m.midfielder | 8.51 | 10.95 | **9.73** |
| attacking.bbox_area_m2 | 358.6 | 356.5 | **357.6** |
| attacking.bbox_depth_m | 20.42 | 20.76 | **20.59** |
| attacking.bbox_width_m | 17.47 | 17.21 | **17.34** |
| attacking.length_m | 20.42 | 20.76 | **20.59** |
| attacking.nearest_mate_mean_m | 11.12 | 11.15 | **11.14** |
| attacking.nearest_mate_p10_m | 4.41 | 4.26 | **4.34** |
| attacking.pct_of_open_play | 48.08 | 51.92 | **50** |
| attacking.stretch_m | 9.94 | 9.98 | **9.96** |
| attacking.width_m | 17.47 | 17.21 | **17.34** |
| defending.anchor_dist_m.defender | 8.28 | 8.50 | **8.39** |
| defending.anchor_dist_m.forward | 16.10 | 14.63 | **15.36** |
| defending.anchor_dist_m.goalkeeper | 1.34 | 1.32 | **1.33** |
| defending.anchor_dist_m.midfielder | 13.61 | 15.63 | **14.62** |
| defending.anchor_dist_shape_m.defender | 7.68 | 7.37 | **7.53** |
| defending.anchor_dist_shape_m.forward | 8.94 | 8.44 | **8.69** |
| defending.anchor_dist_shape_m.midfielder | 6.66 | 9.75 | **8.20** |
| defending.bbox_area_m2 | 267.7 | 290.8 | **279.3** |
| defending.bbox_depth_m | 15.61 | 16.97 | **16.29** |
| defending.bbox_width_m | 16.73 | 16.68 | **16.71** |
| defending.length_m | 15.61 | 16.97 | **16.29** |
| defending.line_x_std_m | 4.43 | 4.80 | **4.62** |
| defending.line_x_variance_m2 | 29.55 | 34.19 | **31.87** |
| defending.nearest_mate_mean_m | 9.88 | 10.28 | **10.08** |
| defending.nearest_mate_p10_m | 4.95 | 5.21 | **5.08** |
| defending.pct_of_open_play | 51.92 | 48.08 | **50** |
| defending.pct_outfield_behind_ball | 61.27 | 63.06 | **62.16** |
| defending.stretch_m | 8.35 | 8.70 | **8.52** |
| defending.swarm2_pct | 0.10 | 0.03 | **0.07** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.73 | 16.68 | **16.71** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 30.75 | 31.97 | **31.36** |
| counterpress_pct | 41.45 | 39.26 | **40.36** |
| forward_recovery_speed_mps_0_5s | 5.97 | 6.17 | **6.07** |
| forward_sprint_share_0_5s | 51.81 | 54.45 | **53.13** |
| forward_sprint_share_0_5s_7mps | 40.92 | 42.84 | **41.88** |
| forwards_staying_high_mean | 0.83 | 0.84 | **0.84** |
| in_shape_at_turnover_pct | 34.17 | 42.84 | **38.50** |
| mid_recovery_speed_mps_0_5s | 6.12 | 6.23 | **6.17** |
| mid_sprint_share_0_5s | 53.26 | 55.65 | **54.46** |
| mid_sprint_share_0_5s_7mps | 42.48 | 45.10 | **43.79** |
| outfield_stamina_end_permille | 982.9 | 983.2 | **983.0** |
| pct_outfield_behind_ball_at_3s | 58.99 | 61.02 | **60.00** |
| pct_outfield_behind_ball_at_6s | 61.03 | 63.29 | **62.16** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 12.87 | 12.93 | **12.90** |
| time_to_shape_s | 1.30 | 1.27 | **1.28** |
| time_to_shape_static_capped_pct | 0.58 | 0.44 | **0.51** |
| time_to_shape_static_excluded_pct | 31.36 | 31.58 | **31.47** |
| time_to_shape_static_s | 1.64 | 1.12 | **1.38** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.85 | 24.90 | **23.38** |
| cluster_pct | 1.83 | 1.95 | **1.89** |
| depth_m | 20.69 | 20.74 | **20.71** |
| forward_options_mean | 0.20 | 0.17 | **0.18** |
| nearest_option_dist_m | 12.90 | 12.98 | **12.94** |
| open_options_mean | 1.26 | 1.19 | **1.23** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 63.00 | 65.45 | **64.23** |
| passes_completed_tracked | 136.1 | 157 | **146.6** |
| release_pass_completed_pct | 57.95 | 65.85 | **61.90** |
| releases_per_10min | 15.43 | 19.65 | **17.54** |
| run_abandon_per_10min | 0.11 | 0.11 | **0.11** |
| runs_in_behind_per_10min | 4.00 | 4.55 | **4.27** |
| ticks_with_le1_option_pct | 56.16 | 58.56 | **57.36** |
| width_m | 17.57 | 17.42 | **17.49** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.06 | 12.01 | **12.04** |
| accel_gt10_pct | 45.10 | 44.54 | **44.82** |
| accel_mean_mps2 | 12.00 | 11.95 | **11.98** |
| class_time_pct.0 | 11.76 | 12.47 | **12.12** |
| class_time_pct.1 | 8.10 | 7.25 | **7.68** |
| class_time_pct.2 | 60.93 | 60.11 | **60.52** |
| class_time_pct.3 | 19.21 | 20.17 | **19.69** |
| dspeed_max_mps_per_tick | 6.92 | 6.80 | **6.86** |
| heading_change_p95_deg_per_tick_gt3mps | 4.54 | 4.57 | **4.55** |
| heading_change_pct.0_10 | 97.97 | 98.05 | **98.01** |
| heading_change_pct.10_45 | 2.02 | 1.94 | **1.98** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 12.38 | 12.01 | **12.20** |
| lateral_accel_mean_mps2 | 8.00 | 8.16 | **8.08** |
| reversals_per_player_min | 0.01 | 0.02 | **0.01** |
| side_flips_by_class.0_per_player_min | 98.85 | 101.8 | **100.3** |
| side_flips_by_class.0_share_pct | 40.59 | 43.70 | **42.15** |
| side_flips_by_class.1_per_player_min | 27.02 | 24.50 | **25.76** |
| side_flips_by_class.1_share_pct | 7.66 | 6.14 | **6.90** |
| side_flips_by_class.2_per_player_min | 19.63 | 19.19 | **19.41** |
| side_flips_by_class.2_share_pct | 41.75 | 39.72 | **40.73** |
| side_flips_by_class.3_per_player_min | 14.92 | 15.02 | **14.97** |
| side_flips_by_class.3_share_pct | 10.01 | 10.44 | **10.23** |
| side_flips_cause.desired_per_player_min | 12.81 | 13.52 | **13.16** |
| side_flips_cause.filter_per_player_min | 13.06 | 12.79 | **12.92** |
| side_flips_cause.limiter_per_player_min | 1.27 | 1.10 | **1.19** |
| side_flips_cause.sampler_per_player_min | 1.50 | 1.62 | **1.56** |
| side_flips_per_player_min | 28.64 | 29.03 | **28.83** |
| side_flips_schmitt_per_player_min | 41.73 | 41.49 | **41.61** |
| side_flips_speed_ge3_per_player_min | 37.63 | 39.01 | **38.32** |
| side_flips_speed_lt3_per_player_min | 11.88 | 10.65 | **11.27** |
| speed_oscillation_pct | 4.99 | 5.08 | **5.03** |
| turn_rate_mean_deg_per_s | 107.6 | 106.8 | **107.2** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.05 | 0.05 | **0.05** |
| any.depth_mean_m | 0.05 | 0.05 | **0.05** |
| any.events_per_min | 0.09 | 0.09 | **0.09** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.02 | 0.02 | **0.02** |
| any.ticks_per_min | 0.09 | 0.09 | **0.09** |
| correction_vel_corrected_p50_mps | 0.41 | 0.42 | **0.42** |
| correction_vel_corrected_p99_mps | 12.00 | 12.15 | **12.07** |
| correction_vel_corrected_pct | 0.09 | 0.08 | **0.09** |
| correction_vel_max_mps | 13.51 | 12.72 | **13.11** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.05 | 0.05 | **0.05** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.04 | 0.04 | **0.04** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.07 | 0.07 | **0.07** |
| teammate.depth_max_m | 0.02 | 0.03 | **0.02** |
| teammate.depth_mean_m | 0.02 | 0.02 | **0.02** |
| teammate.events_per_min | 0.01 | 0.03 | **0.02** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.01 | 0.01 | **0.01** |
| teammate.ticks_per_min | 0.01 | 0.04 | **0.03** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 1.50 | 1.50 | **1.50** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 5.00 | 5.00 | **5.00** |
| depth.mean_cm | 8.92 | 8.92 | **8.92** |
| depth.onset_closing_speed_mean_mps | 4.08 | 4.08 | **4.08** |
| depth.onset_closing_speed_shallow_mean_mps | 4.08 | 4.08 | **4.08** |
| depth.restart_onset_episodes_per_10min | 0.22 | 0.22 | **0.22** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.22 | 0.22 | **0.22** |
| depth.ticks_gt5cm_per_10min | 0.22 | 0.22 | **0.22** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 29.32 | 29.79 | **29.55** |
| dual_chaser_pct_of_loose | 16.89 | 17.49 | **17.19** |
| dual_chaser_ticks_per_min | 314.7 | 326.2 | **320.4** |
| engagers3_pct_of_carrier_ticks | 0.01 | 0 | **0.00** |
| engagers3_ticks_per_min | 0.07 | 0 | **0.03** |
| mark_steal_per_defender_min | 0.13 | 0.06 | **0.10** |
| max_simultaneous_chasers | 3.78 | 3.56 | **3.67** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4.67 | 3.11 | **3.89** |
| headers_clear | 1.11 | 0.44 | **0.78** |
| headers_pass | 1.78 | 1 | **1.39** |
| headers_shot | 1.78 | 1.67 | **1.72** |
| jumps_gk | 7.11 | 4.56 | **5.83** |
| jumps_outfield | 9 | 8.11 | **8.56** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.59 | 16.29 | 31-46 |
| width_m | 17.34 | 16.71 | 35-48 |
| stretch_m | 9.96 | 8.52 | 7-16 |
| nearest_mate_mean_m | 11.14 | 10.08 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.34 | 5.08 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs professional (10 min x 9 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 9 --seed-base 4 --minutes 10 --home-difficulty professional --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `1347835175b72009` | |
| 5 | `90ab5f94892754e1` | |
| 6 | `a68d4ebf548a35b4` | |
| 7 | `57ddd7a9f1a5013d` | |
| 8 | `2818fd69a5fe76b3` | |
| 9 | `448a99f8a2bd891e` | |
| 10 | `cbf3d667eec1624f` | |
| 11 | `eaf15656a2196d2b` | |
| 12 | `e9806ed4b8fd371f` | |

Match meta (mean over seeds): goals_total = 5.67, open_play_minutes = 10.00, open_play_pct_of_ticks = 94.11, shots_total = 23, ticks_simulated = 38270.1

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.22 | 0.11 | **0.17** |
| goals | 2.78 | 2.89 | **2.83** |
| offsides | 0.44 | 0.44 | **0.44** |
| passes_completed_pct | 86.13 | 85.83 | **85.98** |
| possession_pct | 50.32 | 49.68 | **50** |
| shots | 11.22 | 11.78 | **11.50** |
| shots_on_target | 5.89 | 7.44 | **6.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 11.22 | 11.78 | **11.50** |
| goals_per_shot | 0.25 | 0.26 | **0.25** |
| mean_distance_m | 9.73 | 9.66 | **9.70** |
| outside_box_pct | 35.45 | 35.34 | **35.40** |
| penalties | 0 | 0.11 | **0.06** |
| per_10min | 11.22 | 11.78 | **11.50** |
| sot_pct | 49.94 | 64.62 | **57.28** |
| xg | 2.68 | 2.94 | **2.81** |
| xg_per_10min | 2.68 | 2.94 | **2.81** |
| xg_per_shot | 0.24 | 0.25 | **0.25** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 189.2 | 209.7 | **199.5** |
| clearances_per_10min | 2.56 | 2.89 | **2.72** |
| completion.ground_pct | 91.71 | 91.19 | **91.45** |
| completion.lofted_pct | 55.90 | 55.31 | **55.61** |
| completion.switch_pct | 50.00 | 47.29 | **48.65** |
| completion.through_pct | 81.11 | 82.13 | **81.62** |
| completion_pct | 85.99 | 86.27 | **86.13** |
| forward_share_pct | 53.07 | 53.06 | **53.07** |
| ground_share_pct | 56.39 | 57.55 | **56.97** |
| intercepted_pct | 13.12 | 12.77 | **12.94** |
| lofted_share_pct | 3.88 | 4.08 | **3.98** |
| mean_length_m | 12.14 | 12.19 | **12.17** |
| restart_passes_per_10min | 8.11 | 8.11 | **8.11** |
| switch_share_pct | 0.87 | 1.24 | **1.06** |
| through_share_pct | 39.73 | 38.37 | **39.05** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 26.55 | 23.89 | **25.22** |
| interceptions_per_10min | 26.77 | 24.89 | **25.83** |
| tackle_attempts_per_10min | 26.44 | 27.66 | **27.05** |
| tackle_success_pct | 55.26 | 59.01 | **57.14** |
| tackles_won_per_10min | 14.67 | 16.11 | **15.39** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.30 | 0.30 | **0.30** |
| closing_down_median_s | 0.06 | 0.05 | **0.06** |
| closing_down_unpressed_pct | 48.01 | 44.08 | **46.05** |
| pressure_share_pct | 32.48 | 36.57 | **34.52** |
| receptions_per_10min | 231.3 | 213.4 | **222.4** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 5.65 | 6.87 | **6.26** |
| goals_within_10s_per_10min | 0.67 | 0.67 | **0.67** |
| high_turnovers_won_per_10min | 12.66 | 10.78 | **11.72** |
| shot_pct_of_high_turnovers | 22.79 | 28.41 | **25.60** |
| shots_within_10s_per_10min | 3.00 | 3.44 | **3.22** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0 | **0** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.22 | 0.11 | **0.17** |
| fouls.challenge_per_10min | 0.22 | 0.11 | **0.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.22 | 0.11 | **0.17** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0.11 | **0.06** |
| penalties_conceded | 0.11 | 0 | **0.06** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 19.00 | 14.55 | **16.78** |
| controlled_player_episodes_per_10min | 67.32 | 67.55 | **67.43** |
| episodes_per_10min | 99.43 | 99.43 | **99.43** |
| initiated_per_10min | 50.99 | 48.44 | **49.71** |
| off_ball_episodes_per_10min | 65.88 | 65.88 | **65.88** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 40.13 | 51.73 | **45.93** |
| catches | 2.11 | 2.44 | **2.28** |
| claims_non_save | 0.89 | 0.67 | **0.78** |
| dive.count | 6.67 | 5.89 | **6.28** |
| dive.down_max_ticks | 49.44 | 28.11 | **38.78** |
| dive.down_mean_ticks | 22.04 | 15.46 | **18.75** |
| dive.duration_max_ticks | 73.22 | 41.11 | **57.17** |
| dive.duration_mean_ticks | 35.26 | 27.73 | **31.50** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 13.45 | 7.05 | **10.25** |
| dive.live_ball_down.airborne_ticks_per_10min | 78.21 | 67.32 | **72.77** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 89.32 | 77.54 | **83.43** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 9.22 | 11.22 | **10.22** |
| dive.live_ball_down_ticks | 98.56 | 88.78 | **93.67** |
| dive.live_ball_down_ticks_per_10min | 98.54 | 88.76 | **93.65** |
| dive.per_10min | 6.67 | 5.89 | **6.28** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 70.37 | 56.18 | **63.28** |
| excursion_mean_s | 0.28 | 0.17 | **0.23** |
| excursions_gt1s_per_10min | 0.11 | 0 | **0.06** |
| gathers | 3 | 3.11 | **3.06** |
| goals_conceded | 2.89 | 2.78 | **2.83** |
| goals_conceded_gk_gt3m_off_line | 1.33 | 1.44 | **1.39** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.05 | 1.54 | **1.79** |
| hands.hold_mean_s | 1.64 | 1.35 | **1.49** |
| hands.holds | 2.44 | 2.78 | **2.61** |
| line_dist_at_conceded_shot_mean_m | 2.86 | 2.48 | **2.67** |
| line_dist_max_m | 5.98 | 5.46 | **5.72** |
| line_dist_mean_m | 3.10 | 3.11 | **3.11** |
| parries | 3.11 | 2 | **2.56** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.08 | 0.03 | **0.06** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.11 | **0.06** |
| rush_count | 0.89 | 0.56 | **0.72** |
| rush_per_10min | 0.89 | 0.56 | **0.72** |
| saves | 5.67 | 5 | **5.33** |
| tips_over | 0.44 | 0.56 | **0.50** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.58 | 9.03 | **8.80** |
| attacking.anchor_dist_m.forward | 12.32 | 12.84 | **12.58** |
| attacking.anchor_dist_m.goalkeeper | 1.10 | 1.11 | **1.11** |
| attacking.anchor_dist_m.midfielder | 16.13 | 15.81 | **15.97** |
| attacking.anchor_dist_shape_m.defender | 4.84 | 5.07 | **4.96** |
| attacking.anchor_dist_shape_m.forward | 8.89 | 9.57 | **9.23** |
| attacking.anchor_dist_shape_m.midfielder | 10.76 | 9.81 | **10.29** |
| attacking.bbox_area_m2 | 344.2 | 343.2 | **343.7** |
| attacking.bbox_depth_m | 20.23 | 19.94 | **20.09** |
| attacking.bbox_width_m | 16.83 | 17.00 | **16.91** |
| attacking.length_m | 20.23 | 19.94 | **20.09** |
| attacking.nearest_mate_mean_m | 10.93 | 10.88 | **10.90** |
| attacking.nearest_mate_p10_m | 4.36 | 4.36 | **4.36** |
| attacking.pct_of_open_play | 49.39 | 50.61 | **50** |
| attacking.stretch_m | 9.70 | 9.67 | **9.69** |
| attacking.width_m | 16.83 | 17.00 | **16.91** |
| defending.anchor_dist_m.defender | 8.28 | 8.03 | **8.15** |
| defending.anchor_dist_m.forward | 15.26 | 15.27 | **15.27** |
| defending.anchor_dist_m.goalkeeper | 1.30 | 1.27 | **1.29** |
| defending.anchor_dist_m.midfielder | 15.10 | 14.42 | **14.76** |
| defending.anchor_dist_shape_m.defender | 7.48 | 7.38 | **7.43** |
| defending.anchor_dist_shape_m.forward | 8.98 | 9.25 | **9.12** |
| defending.anchor_dist_shape_m.midfielder | 9.48 | 8.55 | **9.02** |
| defending.bbox_area_m2 | 257.2 | 258.5 | **257.9** |
| defending.bbox_depth_m | 15.91 | 15.78 | **15.84** |
| defending.bbox_width_m | 15.86 | 16.20 | **16.03** |
| defending.length_m | 15.91 | 15.78 | **15.84** |
| defending.line_x_std_m | 4.64 | 4.73 | **4.68** |
| defending.line_x_variance_m2 | 31.04 | 32.30 | **31.67** |
| defending.nearest_mate_mean_m | 9.64 | 9.68 | **9.66** |
| defending.nearest_mate_p10_m | 4.88 | 4.80 | **4.84** |
| defending.pct_of_open_play | 50.61 | 49.39 | **50** |
| defending.pct_outfield_behind_ball | 62.45 | 63.12 | **62.79** |
| defending.stretch_m | 8.22 | 8.28 | **8.25** |
| defending.swarm2_pct | 0.11 | 0.14 | **0.12** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.86 | 16.20 | **16.03** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 41.33 | 42.66 | **41.99** |
| counterpress_pct | 54.52 | 50.05 | **52.28** |
| forward_recovery_speed_mps_0_5s | 5.97 | 5.95 | **5.96** |
| forward_sprint_share_0_5s | 51.71 | 50.63 | **51.17** |
| forward_sprint_share_0_5s_7mps | 40.15 | 38.31 | **39.23** |
| forwards_staying_high_mean | 0.89 | 0.86 | **0.88** |
| in_shape_at_turnover_pct | 40.97 | 36.12 | **38.55** |
| mid_recovery_speed_mps_0_5s | 6.06 | 6.11 | **6.08** |
| mid_sprint_share_0_5s | 52.96 | 53.85 | **53.40** |
| mid_sprint_share_0_5s_7mps | 41.83 | 42.33 | **42.08** |
| outfield_stamina_end_permille | 973.7 | 973.3 | **973.5** |
| pct_outfield_behind_ball_at_3s | 60.75 | 65.34 | **63.05** |
| pct_outfield_behind_ball_at_6s | 57.99 | 59.46 | **58.72** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 17.21 | 15.94 | **16.58** |
| time_to_shape_s | 0.94 | 1.07 | **1.01** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 31.10 | 30.00 | **30.55** |
| time_to_shape_static_s | 1.04 | 0.96 | **1.00** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 24.34 | 24.07 | **24.21** |
| cluster_pct | 2.09 | 2.43 | **2.26** |
| depth_m | 20.09 | 19.78 | **19.94** |
| forward_options_mean | 0.20 | 0.20 | **0.20** |
| nearest_option_dist_m | 12.81 | 12.69 | **12.75** |
| open_options_mean | 1.21 | 1.26 | **1.23** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 61.93 | 60.74 | **61.34** |
| passes_completed_tracked | 160 | 177.4 | **168.7** |
| release_pass_completed_pct | 52.99 | 63.18 | **58.08** |
| releases_per_10min | 28.22 | 33.77 | **30.99** |
| run_abandon_per_10min | 0.11 | 0.44 | **0.28** |
| runs_in_behind_per_10min | 7.00 | 6.89 | **6.94** |
| ticks_with_le1_option_pct | 57.63 | 55.99 | **56.81** |
| width_m | 16.96 | 16.93 | **16.94** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.31 | 12.36 | **12.33** |
| accel_gt10_pct | 46.05 | 45.99 | **46.02** |
| accel_mean_mps2 | 12.21 | 12.27 | **12.24** |
| class_time_pct.0 | 12.44 | 12.57 | **12.50** |
| class_time_pct.1 | 7.66 | 7.56 | **7.61** |
| class_time_pct.2 | 61.27 | 61.07 | **61.17** |
| class_time_pct.3 | 18.63 | 18.80 | **18.72** |
| dspeed_max_mps_per_tick | 6.78 | 6.85 | **6.81** |
| heading_change_p95_deg_per_tick_gt3mps | 4.55 | 4.61 | **4.58** |
| heading_change_pct.0_10 | 97.96 | 97.98 | **97.97** |
| heading_change_pct.10_45 | 2.03 | 2.01 | **2.02** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 13.60 | 14.16 | **13.88** |
| lateral_accel_mean_mps2 | 8.33 | 8.39 | **8.36** |
| reversals_per_player_min | 0.01 | 0.03 | **0.02** |
| side_flips_by_class.0_per_player_min | 104.4 | 111.3 | **107.9** |
| side_flips_by_class.0_share_pct | 41.85 | 43.14 | **42.50** |
| side_flips_by_class.1_per_player_min | 26.64 | 27.23 | **26.93** |
| side_flips_by_class.1_share_pct | 6.58 | 6.33 | **6.46** |
| side_flips_by_class.2_per_player_min | 21.37 | 21.89 | **21.63** |
| side_flips_by_class.2_share_pct | 42.19 | 41.26 | **41.73** |
| side_flips_by_class.3_per_player_min | 15.60 | 16.01 | **15.81** |
| side_flips_by_class.3_share_pct | 9.38 | 9.26 | **9.32** |
| side_flips_cause.desired_per_player_min | 14.11 | 15.51 | **14.81** |
| side_flips_cause.filter_per_player_min | 13.99 | 13.80 | **13.89** |
| side_flips_cause.limiter_per_player_min | 1.07 | 1.26 | **1.17** |
| side_flips_cause.sampler_per_player_min | 1.86 | 1.85 | **1.85** |
| side_flips_per_player_min | 31.02 | 32.42 | **31.72** |
| side_flips_schmitt_per_player_min | 43.69 | 43.82 | **43.76** |
| side_flips_speed_ge3_per_player_min | 40.69 | 42.33 | **41.51** |
| side_flips_speed_lt3_per_player_min | 12.53 | 13.14 | **12.83** |
| speed_oscillation_pct | 5.14 | 5.12 | **5.13** |
| turn_rate_mean_deg_per_s | 109.6 | 109.4 | **109.5** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.03 | 0.03 | **0.03** |
| any.depth_mean_m | 0.03 | 0.03 | **0.03** |
| any.events_per_min | 0.02 | 0.02 | **0.02** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.01 | 0.01 | **0.01** |
| any.ticks_per_min | 0.06 | 0.06 | **0.06** |
| correction_vel_corrected_p50_mps | 0.43 | 0.43 | **0.43** |
| correction_vel_corrected_p99_mps | 13.03 | 12.62 | **12.83** |
| correction_vel_corrected_pct | 0.09 | 0.09 | **0.09** |
| correction_vel_max_mps | 13.92 | 13.83 | **13.87** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.06 | 0.06 | **0.06** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.01 | 0.01 | **0.01** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.04 | 0.04 | **0.04** |
| teammate.depth_max_m | 0.02 | 0 | **0.01** |
| teammate.depth_mean_m | 0.02 | 0 | **0.01** |
| teammate.events_per_min | 0.01 | 0 | **0.01** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.01 | 0 | **0.01** |
| teammate.ticks_per_min | 0.01 | 0 | **0.01** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 4 | 4 | **4** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 2.56 | 2.56 | **2.56** |
| depth.mean_cm | 11.39 | 11.39 | **11.39** |
| depth.onset_closing_speed_mean_mps | 5.96 | 5.96 | **5.96** |
| depth.onset_closing_speed_shallow_mean_mps | 5.96 | 5.96 | **5.96** |
| depth.restart_onset_episodes_per_10min | 0.11 | 0.11 | **0.11** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.11 | 0.11 | **0.11** |
| depth.ticks_gt5cm_per_10min | 0.11 | 0.11 | **0.11** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 30.06 | 29.93 | **29.99** |
| dual_chaser_pct_of_loose | 18.68 | 19.71 | **19.20** |
| dual_chaser_ticks_per_min | 338.5 | 357.3 | **347.9** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.12 | 0.17 | **0.15** |
| max_simultaneous_chasers | 4.11 | 3.78 | **3.94** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4.22 | 4.78 | **4.50** |
| headers_clear | 1.33 | 1 | **1.17** |
| headers_pass | 1.56 | 1.78 | **1.67** |
| headers_shot | 1.33 | 2 | **1.67** |
| jumps_gk | 5.67 | 5.56 | **5.61** |
| jumps_outfield | 10 | 11 | **10.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.09 | 15.84 | 31-46 |
| width_m | 16.91 | 16.03 | 35-48 |
| stretch_m | 9.69 | 8.25 | 7-16 |
| nearest_mate_mean_m | 10.90 | 9.66 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.36 | 4.84 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 world_class vs world_class (10 min x 9 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 9 --seed-base 4 --minutes 10 --home-difficulty world_class --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `dbe892284d6ea0d2` | |
| 5 | `148f11aa2c9c3a6a` | |
| 6 | `0c7a87aaeb77164a` | |
| 7 | `a7e3659047711750` | |
| 8 | `814d8f918a2019f5` | |
| 9 | `485bcb8daa117c13` | |
| 10 | `945be25409471abc` | |
| 11 | `a2a3c9150ab55b99` | |
| 12 | `2290e6f3b754820c` | |

Match meta (mean over seeds): goals_total = 2.67, open_play_minutes = 10.00, open_play_pct_of_ticks = 95.69, shots_total = 17.56, ticks_simulated = 37627.9

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 1.22 | **1.28** |
| goals | 1.33 | 1.33 | **1.33** |
| offsides | 0.44 | 0.44 | **0.44** |
| passes_completed_pct | 86.61 | 87.16 | **86.89** |
| possession_pct | 48.67 | 51.33 | **50** |
| shots | 7.11 | 10.44 | **8.78** |
| shots_on_target | 3 | 5.67 | **4.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 7.11 | 10.44 | **8.78** |
| goals_per_shot | 0.25 | 0.13 | **0.19** |
| mean_distance_m | 10.63 | 11.17 | **10.90** |
| outside_box_pct | 46.59 | 40.37 | **43.48** |
| penalties | 0.11 | 0.11 | **0.11** |
| per_10min | 7.11 | 10.44 | **8.78** |
| sot_pct | 43.06 | 54.42 | **48.74** |
| xg | 1.48 | 1.99 | **1.74** |
| xg_per_10min | 1.48 | 1.99 | **1.74** |
| xg_per_shot | 0.22 | 0.20 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 208.5 | 216.1 | **212.3** |
| clearances_per_10min | 3.44 | 2.00 | **2.72** |
| completion.ground_pct | 92.52 | 91.74 | **92.13** |
| completion.lofted_pct | 42.47 | 44.37 | **43.42** |
| completion.switch_pct | 50.93 | 62.50 | **56.71** |
| completion.through_pct | 80.16 | 83.96 | **82.06** |
| completion_pct | 86.62 | 87.32 | **86.97** |
| forward_share_pct | 50.25 | 49.14 | **49.70** |
| ground_share_pct | 60.43 | 60.22 | **60.33** |
| intercepted_pct | 10.00 | 9.35 | **9.67** |
| lofted_share_pct | 2.73 | 3.27 | **3.00** |
| mean_length_m | 12.42 | 12.24 | **12.33** |
| restart_passes_per_10min | 11.00 | 10.89 | **10.94** |
| switch_share_pct | 1.42 | 1.30 | **1.36** |
| through_share_pct | 36.83 | 36.51 | **36.67** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 17.33 | 18.33 | **17.83** |
| interceptions_per_10min | 20.00 | 20.89 | **20.44** |
| tackle_attempts_per_10min | 37.33 | 38.22 | **37.78** |
| tackle_success_pct | 65.72 | 67.96 | **66.84** |
| tackles_won_per_10min | 24.33 | 26.11 | **25.22** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.32 | **0.32** |
| closing_down_median_s | 0.06 | 0.06 | **0.06** |
| closing_down_unpressed_pct | 48.65 | 46.63 | **47.64** |
| pressure_share_pct | 29.72 | 30.24 | **29.98** |
| receptions_per_10min | 244.3 | 234.2 | **239.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 6.42 | 7.35 | **6.88** |
| goals_within_10s_per_10min | 0.44 | 1 | **0.72** |
| high_turnovers_won_per_10min | 9.33 | 12.89 | **11.11** |
| shot_pct_of_high_turnovers | 17.18 | 32.45 | **24.81** |
| shots_within_10s_per_10min | 1.56 | 4.67 | **3.11** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 0.78 | **0.89** |
| blue_cards | 0.11 | 0 | **0.06** |
| fouls | 1.33 | 1.22 | **1.28** |
| fouls.challenge_per_10min | 1.11 | 0.78 | **0.94** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.11 | 0.22 | **0.17** |
| fouls.impeding_per_10min | 0.11 | 0.22 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 1.22 | **1.28** |
| fouls_per_yellow | NaN | 1 | **1** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.11 | 0.11 | **0.11** |
| penalties_conceded | 0.11 | 0.11 | **0.11** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0.33 | **0.17** |
| yellow_cards_per_10min | 0 | 0.33 | **0.17** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 19.33 | 22.67 | **21.00** |
| controlled_player_episodes_per_10min | 81.00 | 79.44 | **80.22** |
| episodes_per_10min | 125.4 | 125.4 | **125.4** |
| initiated_per_10min | 65.11 | 60.33 | **62.72** |
| off_ball_episodes_per_10min | 83.44 | 83.44 | **83.44** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 39.50 | 41.94 | **40.72** |
| catches | 2.67 | 1 | **1.83** |
| claims_non_save | 1 | 0.56 | **0.78** |
| dive.count | 8 | 4.22 | **6.11** |
| dive.down_max_ticks | 42.89 | 34.22 | **38.56** |
| dive.down_mean_ticks | 20.84 | 27.68 | **24.26** |
| dive.duration_max_ticks | 63 | 51.67 | **57.33** |
| dive.duration_mean_ticks | 34.08 | 41.88 | **37.98** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.22 | 0 | **0.11** |
| dive.in_goal_scored_pct | 7.52 | 7.91 | **7.72** |
| dive.live_ball_down.airborne_ticks_per_10min | 98.00 | 54.67 | **76.33** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 114.2 | 60.33 | **87.28** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 16.78 | 10.11 | **13.44** |
| dive.live_ball_down_ticks | 131 | 70.44 | **100.7** |
| dive.live_ball_down_ticks_per_10min | 131.0 | 70.44 | **100.7** |
| dive.per_10min | 8.00 | 4.22 | **6.11** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 65.45 | 77.28 | **71.37** |
| excursion_mean_s | 0.31 | 0.28 | **0.29** |
| excursions_gt1s_per_10min | 0.11 | 0 | **0.06** |
| gathers | 3.67 | 1.56 | **2.61** |
| goals_conceded | 1.33 | 1.33 | **1.33** |
| goals_conceded_gk_gt3m_off_line | 1 | 1.11 | **1.06** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.76 | 1.17 | **1.47** |
| hands.hold_mean_s | 1.32 | 1.41 | **1.37** |
| hands.holds | 3.22 | 1.33 | **2.28** |
| line_dist_at_conceded_shot_mean_m | 2.24 | 3.34 | **2.79** |
| line_dist_max_m | 5.92 | 5.75 | **5.84** |
| line_dist_mean_m | 3.09 | 3.12 | **3.10** |
| parries | 3.33 | 1.33 | **2.33** |
| parry_central_rest_pct | 7.14 | 0 | **3.57** |
| pct_outside_6yd | 0.09 | 0.07 | **0.08** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.11 | 0 | **0.06** |
| rush_count | 1.11 | 1.11 | **1.11** |
| rush_per_10min | 1.11 | 1.11 | **1.11** |
| saves | 6.67 | 2.56 | **4.61** |
| tips_over | 0.67 | 0.22 | **0.44** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.72 | 9.15 | **8.93** |
| attacking.anchor_dist_m.forward | 12.89 | 12.50 | **12.70** |
| attacking.anchor_dist_m.goalkeeper | 1.14 | 1.11 | **1.12** |
| attacking.anchor_dist_m.midfielder | 17.24 | 15.75 | **16.50** |
| attacking.anchor_dist_shape_m.defender | 5.67 | 5.64 | **5.65** |
| attacking.anchor_dist_shape_m.forward | 10.05 | 10.03 | **10.04** |
| attacking.anchor_dist_shape_m.midfielder | 12.58 | 10.50 | **11.54** |
| attacking.bbox_area_m2 | 316.0 | 322.8 | **319.4** |
| attacking.bbox_depth_m | 18.88 | 19.15 | **19.02** |
| attacking.bbox_width_m | 16.22 | 16.43 | **16.32** |
| attacking.length_m | 18.88 | 19.15 | **19.02** |
| attacking.nearest_mate_mean_m | 10.35 | 10.45 | **10.40** |
| attacking.nearest_mate_p10_m | 3.98 | 4.03 | **4.00** |
| attacking.pct_of_open_play | 49.08 | 50.92 | **50** |
| attacking.stretch_m | 9.19 | 9.33 | **9.26** |
| attacking.width_m | 16.22 | 16.43 | **16.32** |
| defending.anchor_dist_m.defender | 7.77 | 8.12 | **7.94** |
| defending.anchor_dist_m.forward | 15.09 | 14.28 | **14.68** |
| defending.anchor_dist_m.goalkeeper | 1.34 | 1.32 | **1.33** |
| defending.anchor_dist_m.midfielder | 16.18 | 14.39 | **15.28** |
| defending.anchor_dist_shape_m.defender | 8.02 | 7.66 | **7.84** |
| defending.anchor_dist_shape_m.forward | 9.74 | 9.69 | **9.72** |
| defending.anchor_dist_shape_m.midfielder | 11.65 | 9.45 | **10.55** |
| defending.bbox_area_m2 | 241.9 | 260.1 | **251.0** |
| defending.bbox_depth_m | 15.25 | 16.04 | **15.65** |
| defending.bbox_width_m | 15.18 | 15.66 | **15.42** |
| defending.length_m | 15.25 | 16.04 | **15.65** |
| defending.line_x_std_m | 4.38 | 4.80 | **4.59** |
| defending.line_x_variance_m2 | 29.83 | 34.58 | **32.20** |
| defending.nearest_mate_mean_m | 9.15 | 9.47 | **9.31** |
| defending.nearest_mate_p10_m | 3.71 | 3.87 | **3.79** |
| defending.pct_of_open_play | 50.92 | 49.08 | **50** |
| defending.pct_outfield_behind_ball | 64.55 | 66.40 | **65.47** |
| defending.stretch_m | 7.91 | 8.23 | **8.07** |
| defending.swarm2_pct | 1.93 | 1.88 | **1.91** |
| defending.swarm3_pct | 0.00 | 0 | **0.00** |
| defending.width_m | 15.18 | 15.66 | **15.42** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 42.66 | 41.77 | **42.22** |
| counterpress_pct | 49.25 | 52.53 | **50.89** |
| forward_recovery_speed_mps_0_5s | 6.08 | 6.09 | **6.08** |
| forward_sprint_share_0_5s | 52.34 | 52.79 | **52.57** |
| forward_sprint_share_0_5s_7mps | 41.06 | 41.60 | **41.33** |
| forwards_staying_high_mean | 0.85 | 0.87 | **0.86** |
| in_shape_at_turnover_pct | 40.22 | 47.90 | **44.06** |
| mid_recovery_speed_mps_0_5s | 6.14 | 6.20 | **6.17** |
| mid_sprint_share_0_5s | 54.20 | 54.97 | **54.59** |
| mid_sprint_share_0_5s_7mps | 42.92 | 44.38 | **43.65** |
| outfield_stamina_end_permille | 970.9 | 966.1 | **968.5** |
| pct_outfield_behind_ball_at_3s | 65.58 | 64.75 | **65.16** |
| pct_outfield_behind_ball_at_6s | 61.64 | 65.17 | **63.41** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 16.23 | 13.56 | **14.89** |
| time_to_shape_s | 0.90 | 0.79 | **0.84** |
| time_to_shape_static_capped_pct | 0.40 | 0.33 | **0.36** |
| time_to_shape_static_excluded_pct | 28.74 | 27.31 | **28.02** |
| time_to_shape_static_s | 0.94 | 0.65 | **0.79** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.29 | 22.81 | **22.05** |
| cluster_pct | 4.49 | 4.22 | **4.35** |
| depth_m | 19.09 | 19.15 | **19.12** |
| forward_options_mean | 0.25 | 0.20 | **0.22** |
| nearest_option_dist_m | 12.40 | 12.59 | **12.50** |
| open_options_mean | 1.28 | 1.26 | **1.27** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 61.90 | 62.10 | **62.00** |
| passes_completed_tracked | 178.3 | 187.6 | **182.9** |
| release_pass_completed_pct | 59.59 | 68.09 | **63.84** |
| releases_per_10min | 35.78 | 39.33 | **37.55** |
| run_abandon_per_10min | 0.33 | 0.11 | **0.22** |
| runs_in_behind_per_10min | 5.67 | 5.00 | **5.33** |
| ticks_with_le1_option_pct | 55.24 | 57.18 | **56.21** |
| width_m | 16.08 | 16.35 | **16.22** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.33 | 13.26 | **13.29** |
| accel_gt10_pct | 50.43 | 49.67 | **50.05** |
| accel_mean_mps2 | 13.20 | 13.14 | **13.17** |
| class_time_pct.0 | 12.65 | 12.88 | **12.77** |
| class_time_pct.1 | 9.32 | 8.57 | **8.95** |
| class_time_pct.2 | 60.46 | 60.53 | **60.49** |
| class_time_pct.3 | 17.58 | 18.02 | **17.80** |
| dspeed_max_mps_per_tick | 6.49 | 6.38 | **6.44** |
| heading_change_p95_deg_per_tick_gt3mps | 4.66 | 4.68 | **4.67** |
| heading_change_pct.0_10 | 97.84 | 97.83 | **97.83** |
| heading_change_pct.10_45 | 2.15 | 2.16 | **2.15** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 16.21 | 15.76 | **15.99** |
| lateral_accel_mean_mps2 | 8.79 | 8.88 | **8.84** |
| reversals_per_player_min | 0.02 | 0.01 | **0.02** |
| side_flips_by_class.0_per_player_min | 113.5 | 118.8 | **116.2** |
| side_flips_by_class.0_share_pct | 39.74 | 42.23 | **40.99** |
| side_flips_by_class.1_per_player_min | 35.46 | 34.05 | **34.76** |
| side_flips_by_class.1_share_pct | 9.16 | 8.09 | **8.62** |
| side_flips_by_class.2_per_player_min | 24.52 | 23.84 | **24.18** |
| side_flips_by_class.2_share_pct | 41.04 | 39.86 | **40.45** |
| side_flips_by_class.3_per_player_min | 20.66 | 19.73 | **20.20** |
| side_flips_by_class.3_share_pct | 10.06 | 9.83 | **9.94** |
| side_flips_cause.desired_per_player_min | 15.74 | 16.75 | **16.25** |
| side_flips_cause.filter_per_player_min | 16.19 | 15.87 | **16.03** |
| side_flips_cause.limiter_per_player_min | 1.61 | 1.34 | **1.48** |
| side_flips_cause.sampler_per_player_min | 2.58 | 2.25 | **2.42** |
| side_flips_per_player_min | 36.12 | 36.21 | **36.17** |
| side_flips_schmitt_per_player_min | 47.41 | 47.75 | **47.58** |
| side_flips_speed_ge3_per_player_min | 45.51 | 46.50 | **46.01** |
| side_flips_speed_lt3_per_player_min | 16.27 | 14.92 | **15.60** |
| speed_oscillation_pct | 5.33 | 5.30 | **5.32** |
| turn_rate_mean_deg_per_s | 114.3 | 114.2 | **114.2** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.17 | 0.17 | **0.17** |
| any.depth_mean_m | 0.15 | 0.15 | **0.15** |
| any.events_per_min | 0.11 | 0.11 | **0.11** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.11 | 0.11 | **0.11** |
| any.ticks_per_min | 0.16 | 0.16 | **0.16** |
| correction_vel_corrected_p50_mps | 0.43 | 0.42 | **0.42** |
| correction_vel_corrected_p99_mps | 12.60 | 12.73 | **12.66** |
| correction_vel_corrected_pct | 0.10 | 0.10 | **0.10** |
| correction_vel_max_mps | 13.43 | 13.20 | **13.31** |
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
| opponent.ticks_per_min | 0.04 | 0.04 | **0.04** |
| teammate.depth_max_m | 0.10 | 0.10 | **0.10** |
| teammate.depth_mean_m | 0.10 | 0.09 | **0.09** |
| teammate.events_per_min | 0.06 | 0.04 | **0.05** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.06 | 0.06 | **0.06** |
| teammate.ticks_per_min | 0.06 | 0.06 | **0.06** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 4 | 4 | **4** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 17.11 | 17.11 | **17.11** |
| depth.mean_cm | 18.89 | 18.89 | **18.89** |
| depth.onset_closing_speed_mean_mps | 6.57 | 6.57 | **6.57** |
| depth.onset_closing_speed_shallow_mean_mps | 6.57 | 6.57 | **6.57** |
| depth.restart_onset_episodes_per_10min | 1.00 | 1.00 | **1.00** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1.00 | 1.00 | **1.00** |
| depth.ticks_gt5cm_per_10min | 1.11 | 1.11 | **1.11** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 32.55 | 32.32 | **32.43** |
| dual_chaser_pct_of_loose | 20.45 | 20.10 | **20.28** |
| dual_chaser_ticks_per_min | 404.2 | 397.8 | **401.0** |
| engagers3_pct_of_carrier_ticks | 0.10 | 0.17 | **0.13** |
| engagers3_ticks_per_min | 0.81 | 1.28 | **1.04** |
| mark_steal_per_defender_min | 0.09 | 0.08 | **0.08** |
| max_simultaneous_chasers | 4.11 | 4 | **4.06** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4.22 | 4.67 | **4.44** |
| headers_clear | 0.78 | 0.78 | **0.78** |
| headers_pass | 1.89 | 1.89 | **1.89** |
| headers_shot | 1.56 | 2 | **1.78** |
| jumps_gk | 7.33 | 3.78 | **5.56** |
| jumps_outfield | 10.22 | 8.89 | **9.56** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.02 | 15.65 | 31-46 |
| width_m | 16.32 | 15.42 | 35-48 |
| stretch_m | 9.26 | 8.07 | 7-16 |
| nearest_mate_mean_m | 10.40 | 9.31 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.00 | 3.79 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 legendary vs legendary (10 min x 9 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 9 --seed-base 4 --minutes 10 --home-difficulty legendary --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `5019863fc233b28f` | |
| 5 | `edc0bae9b2110a8f` | |
| 6 | `6f287469812079a9` | |
| 7 | `fbcd3607e10cda7b` | |
| 8 | `b361509f05060f0e` | |
| 9 | `9eaf647a45be818c` | |
| 10 | `42cc31fc88f85535` | |
| 11 | `56b3be7b1509a67c` | |
| 12 | `261f6ac91f2e464f` | |

Match meta (mean over seeds): goals_total = 5.67, open_play_minutes = 10, open_play_pct_of_ticks = 93.18, shots_total = 15.33, ticks_simulated = 38651.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.56 | 1.78 | **1.67** |
| goals | 2.78 | 2.89 | **2.83** |
| offsides | 0.56 | 0.89 | **0.72** |
| passes_completed_pct | 86.14 | 87.47 | **86.80** |
| possession_pct | 48.23 | 51.77 | **50** |
| shots | 8.11 | 7.22 | **7.67** |
| shots_on_target | 5 | 4.89 | **4.94** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 8.11 | 7.22 | **7.67** |
| goals_per_shot | 0.39 | 0.40 | **0.40** |
| mean_distance_m | 9.35 | 9.63 | **9.49** |
| outside_box_pct | 24.71 | 27.48 | **26.09** |
| penalties | 0.44 | 0 | **0.22** |
| per_10min | 8.11 | 7.22 | **7.67** |
| sot_pct | 67.14 | 66.47 | **66.81** |
| xg | 2.31 | 1.80 | **2.06** |
| xg_per_10min | 2.31 | 1.80 | **2.06** |
| xg_per_shot | 0.28 | 0.25 | **0.26** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 215.1 | 227.3 | **221.2** |
| clearances_per_10min | 2.44 | 2 | **2.22** |
| completion.ground_pct | 89.89 | 91.37 | **90.63** |
| completion.lofted_pct | 51.02 | 48.94 | **49.98** |
| completion.switch_pct | 50.86 | 38.70 | **44.78** |
| completion.through_pct | 81.85 | 85.14 | **83.49** |
| completion_pct | 85.66 | 87.68 | **86.67** |
| forward_share_pct | 49.02 | 46.30 | **47.66** |
| ground_share_pct | 59.08 | 59.63 | **59.35** |
| intercepted_pct | 9.63 | 8.93 | **9.28** |
| lofted_share_pct | 2.98 | 2.96 | **2.97** |
| mean_length_m | 12.30 | 12.10 | **12.20** |
| restart_passes_per_10min | 12 | 14 | **13** |
| switch_share_pct | 1.63 | 1.76 | **1.70** |
| through_share_pct | 37.95 | 37.41 | **37.68** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 17.67 | 18.89 | **18.28** |
| interceptions_per_10min | 20.11 | 20.56 | **20.33** |
| tackle_attempts_per_10min | 47.67 | 41.33 | **44.50** |
| tackle_success_pct | 67.27 | 69.09 | **68.18** |
| tackles_won_per_10min | 32.11 | 28.67 | **30.39** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.29 | 0.30 | **0.29** |
| closing_down_median_s | 0.06 | 0.05 | **0.05** |
| closing_down_unpressed_pct | 47.36 | 49.51 | **48.44** |
| pressure_share_pct | 33.85 | 32.06 | **32.96** |
| receptions_per_10min | 256.9 | 243.2 | **250.1** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 3.67 | 11.23 | **7.45** |
| goals_within_10s_per_10min | 0.44 | 1.33 | **0.89** |
| high_turnovers_won_per_10min | 10.44 | 13.22 | **11.83** |
| shot_pct_of_high_turnovers | 15.23 | 20.03 | **17.63** |
| shots_within_10s_per_10min | 1.78 | 2.78 | **2.28** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.44 | 0.78 | **1.11** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.56 | 1.78 | **1.67** |
| fouls.challenge_per_10min | 1.33 | 1.44 | **1.39** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.22 | 0.22 | **0.22** |
| fouls.impeding_per_10min | 0 | 0.11 | **0.06** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.56 | 1.78 | **1.67** |
| fouls_per_yellow | NaN | 2 | **2** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.44 | 0 | **0.22** |
| penalties_conceded | 0 | 0.44 | **0.22** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0.22 | **0.11** |
| yellow_cards_per_10min | 0 | 0.22 | **0.11** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 25 | 27.33 | **26.17** |
| controlled_player_episodes_per_10min | 92.89 | 94.11 | **93.50** |
| episodes_per_10min | 141.6 | 141.6 | **141.6** |
| initiated_per_10min | 70.44 | 71.11 | **70.78** |
| off_ball_episodes_per_10min | 89.22 | 89.22 | **89.22** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 58.33 | 39.58 | **48.96** |
| catches | 1.33 | 1.11 | **1.22** |
| claims_non_save | 0.67 | 1.33 | **1** |
| dive.count | 4.11 | 4.33 | **4.22** |
| dive.down_max_ticks | 45.11 | 36 | **40.56** |
| dive.down_mean_ticks | 28.43 | 22.48 | **25.45** |
| dive.duration_max_ticks | 70.67 | 53.11 | **61.89** |
| dive.duration_mean_ticks | 44.02 | 32.83 | **38.43** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0.22 | **0.28** |
| dive.in_goal_scored_pct | 12.83 | 20.74 | **16.79** |
| dive.live_ball_down.airborne_ticks_per_10min | 55.78 | 53.22 | **54.50** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 62.44 | 57.33 | **59.89** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0.22 | 0 | **0.11** |
| dive.live_ball_down.scramble_ticks_per_10min | 5.78 | 7.89 | **6.83** |
| dive.live_ball_down_ticks | 68.44 | 65.22 | **66.83** |
| dive.live_ball_down_ticks_per_10min | 68.44 | 65.22 | **66.83** |
| dive.per_10min | 4.11 | 4.33 | **4.22** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 84.12 | 66.57 | **75.34** |
| excursion_mean_s | 0.28 | 0.44 | **0.36** |
| excursions_gt1s_per_10min | 0.22 | 0.22 | **0.22** |
| gathers | 2 | 2.44 | **2.22** |
| goals_conceded | 2.89 | 2.78 | **2.83** |
| goals_conceded_gk_gt3m_off_line | 1.78 | 2 | **1.89** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.31 | 1.22 | **1.27** |
| hands.hold_mean_s | 1.28 | 1.28 | **1.28** |
| hands.holds | 1.67 | 1.78 | **1.72** |
| line_dist_at_conceded_shot_mean_m | 3.40 | 2.90 | **3.15** |
| line_dist_max_m | 6.36 | 6.32 | **6.34** |
| line_dist_mean_m | 3.08 | 3.11 | **3.10** |
| parries | 0.89 | 1.44 | **1.17** |
| parry_central_rest_pct | 0 | 9.72 | **4.86** |
| pct_outside_6yd | 0.11 | 0.13 | **0.12** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.11 | **0.06** |
| rush_count | 1.56 | 1.44 | **1.50** |
| rush_per_10min | 1.56 | 1.44 | **1.50** |
| saves | 2.44 | 2.78 | **2.61** |
| tips_over | 0.22 | 0.22 | **0.22** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.37 | 9.53 | **8.95** |
| attacking.anchor_dist_m.forward | 13.28 | 12.54 | **12.91** |
| attacking.anchor_dist_m.goalkeeper | 1.13 | 1.12 | **1.13** |
| attacking.anchor_dist_m.midfielder | 15.39 | 16.53 | **15.96** |
| attacking.anchor_dist_shape_m.defender | 5.76 | 5.94 | **5.85** |
| attacking.anchor_dist_shape_m.forward | 10.35 | 10.28 | **10.32** |
| attacking.anchor_dist_shape_m.midfielder | 10.83 | 11.60 | **11.22** |
| attacking.bbox_area_m2 | 308.3 | 313.5 | **310.9** |
| attacking.bbox_depth_m | 18.27 | 18.80 | **18.54** |
| attacking.bbox_width_m | 16.32 | 16.12 | **16.22** |
| attacking.length_m | 18.27 | 18.80 | **18.54** |
| attacking.nearest_mate_mean_m | 10.15 | 10.21 | **10.18** |
| attacking.nearest_mate_p10_m | 3.82 | 3.68 | **3.75** |
| attacking.pct_of_open_play | 48.76 | 51.24 | **50** |
| attacking.stretch_m | 9.03 | 9.15 | **9.09** |
| attacking.width_m | 16.32 | 16.12 | **16.22** |
| defending.anchor_dist_m.defender | 8.26 | 8.29 | **8.28** |
| defending.anchor_dist_m.forward | 15.44 | 13.90 | **14.67** |
| defending.anchor_dist_m.goalkeeper | 1.39 | 1.33 | **1.36** |
| defending.anchor_dist_m.midfielder | 14.53 | 14.81 | **14.67** |
| defending.anchor_dist_shape_m.defender | 8.23 | 7.88 | **8.05** |
| defending.anchor_dist_shape_m.forward | 10.30 | 9.88 | **10.09** |
| defending.anchor_dist_shape_m.midfielder | 9.88 | 10.65 | **10.27** |
| defending.bbox_area_m2 | 237.9 | 252.8 | **245.3** |
| defending.bbox_depth_m | 14.99 | 15.48 | **15.24** |
| defending.bbox_width_m | 15.16 | 15.61 | **15.39** |
| defending.length_m | 14.99 | 15.48 | **15.24** |
| defending.line_x_std_m | 4.43 | 4.54 | **4.48** |
| defending.line_x_variance_m2 | 29.63 | 29.94 | **29.79** |
| defending.nearest_mate_mean_m | 8.90 | 9.27 | **9.08** |
| defending.nearest_mate_p10_m | 3.02 | 3.34 | **3.18** |
| defending.pct_of_open_play | 51.24 | 48.76 | **50** |
| defending.pct_outfield_behind_ball | 64.61 | 65.64 | **65.12** |
| defending.stretch_m | 7.84 | 8.07 | **7.96** |
| defending.swarm2_pct | 3.95 | 3.25 | **3.60** |
| defending.swarm3_pct | 0.00 | 0 | **0.00** |
| defending.width_m | 15.16 | 15.61 | **15.39** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 43.89 | 44.33 | **44.11** |
| counterpress_pct | 54.06 | 52.57 | **53.32** |
| forward_recovery_speed_mps_0_5s | 6.08 | 6.04 | **6.06** |
| forward_sprint_share_0_5s | 53.01 | 51.67 | **52.34** |
| forward_sprint_share_0_5s_7mps | 41.66 | 40.43 | **41.04** |
| forwards_staying_high_mean | 0.82 | 0.84 | **0.83** |
| in_shape_at_turnover_pct | 43.89 | 46.62 | **45.25** |
| mid_recovery_speed_mps_0_5s | 6.12 | 6.12 | **6.12** |
| mid_sprint_share_0_5s | 54.19 | 52.84 | **53.52** |
| mid_sprint_share_0_5s_7mps | 43.50 | 42.82 | **43.16** |
| outfield_stamina_end_permille | 959.7 | 975.9 | **967.8** |
| pct_outfield_behind_ball_at_3s | 60.60 | 63.85 | **62.22** |
| pct_outfield_behind_ball_at_6s | 64.03 | 59.14 | **61.58** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 22.16 | 19.17 | **20.67** |
| time_to_shape_s | 0.81 | 0.74 | **0.78** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 33.33 | 27.60 | **30.47** |
| time_to_shape_static_s | 0.80 | 0.70 | **0.75** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.79 | 22.35 | **21.57** |
| cluster_pct | 4.27 | 5.86 | **5.07** |
| depth_m | 18.81 | 18.96 | **18.88** |
| forward_options_mean | 0.24 | 0.22 | **0.23** |
| nearest_option_dist_m | 12.55 | 12.39 | **12.47** |
| open_options_mean | 1.17 | 1.20 | **1.19** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 65.66 | 63.91 | **64.78** |
| passes_completed_tracked | 182.9 | 196.7 | **189.8** |
| release_pass_completed_pct | 61.65 | 64.34 | **62.99** |
| releases_per_10min | 35.56 | 39.33 | **37.44** |
| run_abandon_per_10min | 0.11 | 0.11 | **0.11** |
| runs_in_behind_per_10min | 6.67 | 6.56 | **6.61** |
| ticks_with_le1_option_pct | 60.93 | 59.72 | **60.32** |
| width_m | 16.28 | 15.91 | **16.09** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.71 | 13.70 | **13.70** |
| accel_gt10_pct | 52.04 | 51.53 | **51.79** |
| accel_mean_mps2 | 13.58 | 13.56 | **13.57** |
| class_time_pct.0 | 12.63 | 12.97 | **12.80** |
| class_time_pct.1 | 10.27 | 9.46 | **9.86** |
| class_time_pct.2 | 59.63 | 59.05 | **59.34** |
| class_time_pct.3 | 17.48 | 18.53 | **18.00** |
| dspeed_max_mps_per_tick | 6.44 | 6.46 | **6.45** |
| heading_change_p95_deg_per_tick_gt3mps | 4.70 | 4.74 | **4.72** |
| heading_change_pct.0_10 | 97.77 | 97.78 | **97.78** |
| heading_change_pct.10_45 | 2.22 | 2.21 | **2.21** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 16.62 | 16.25 | **16.43** |
| lateral_accel_mean_mps2 | 9.09 | 9.18 | **9.13** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 118.2 | 119.8 | **119.0** |
| side_flips_by_class.0_share_pct | 38.96 | 41.12 | **40.04** |
| side_flips_by_class.1_per_player_min | 37.41 | 34.88 | **36.15** |
| side_flips_by_class.1_share_pct | 10.05 | 8.75 | **9.40** |
| side_flips_by_class.2_per_player_min | 26.23 | 25.46 | **25.85** |
| side_flips_by_class.2_share_pct | 40.90 | 39.81 | **40.35** |
| side_flips_by_class.3_per_player_min | 22.12 | 21.10 | **21.61** |
| side_flips_by_class.3_share_pct | 10.10 | 10.33 | **10.21** |
| side_flips_cause.desired_per_player_min | 16.73 | 17.19 | **16.96** |
| side_flips_cause.filter_per_player_min | 17.15 | 16.49 | **16.82** |
| side_flips_cause.limiter_per_player_min | 1.62 | 1.54 | **1.58** |
| side_flips_cause.sampler_per_player_min | 2.77 | 2.57 | **2.67** |
| side_flips_per_player_min | 38.27 | 37.80 | **38.03** |
| side_flips_schmitt_per_player_min | 49.65 | 49.30 | **49.48** |
| side_flips_speed_ge3_per_player_min | 48.24 | 48.54 | **48.39** |
| side_flips_speed_lt3_per_player_min | 17.18 | 15.08 | **16.13** |
| speed_oscillation_pct | 5.33 | 5.35 | **5.34** |
| turn_rate_mean_deg_per_s | 117.7 | 117.6 | **117.7** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.05 | 0.05 | **0.05** |
| any.depth_mean_m | 0.04 | 0.04 | **0.04** |
| any.events_per_min | 0.04 | 0.04 | **0.04** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.03 | 0.03 | **0.03** |
| any.ticks_per_min | 0.04 | 0.04 | **0.04** |
| correction_vel_corrected_p50_mps | 0.37 | 0.37 | **0.37** |
| correction_vel_corrected_p99_mps | 12.53 | 12.43 | **12.48** |
| correction_vel_corrected_pct | 0.11 | 0.11 | **0.11** |
| correction_vel_max_mps | 13.79 | 13.77 | **13.78** |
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
| teammate.depth_max_m | 0.05 | 0 | **0.02** |
| teammate.depth_mean_m | 0.05 | 0 | **0.02** |
| teammate.events_per_min | 0.03 | 0 | **0.02** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.03 | 0 | **0.02** |
| teammate.ticks_per_min | 0.03 | 0 | **0.02** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 4.89 | 4.89 | **4.89** |
| depth.mean_cm | 18.39 | 18.39 | **18.39** |
| depth.onset_closing_speed_mean_mps | 4.22 | 4.22 | **4.22** |
| depth.onset_closing_speed_shallow_mean_mps | 4.22 | 4.22 | **4.22** |
| depth.restart_onset_episodes_per_10min | 0.33 | 0.33 | **0.33** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 31.88 | 31.84 | **31.86** |
| dual_chaser_pct_of_loose | 21.01 | 20.31 | **20.66** |
| dual_chaser_ticks_per_min | 424.0 | 410.1 | **417.0** |
| engagers3_pct_of_carrier_ticks | 0.20 | 0.07 | **0.13** |
| engagers3_ticks_per_min | 1.66 | 0.52 | **1.09** |
| mark_steal_per_defender_min | 0.07 | 0.06 | **0.06** |
| max_simultaneous_chasers | 4.11 | 4 | **4.06** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 3.67 | 3.11 | **3.39** |
| headers_clear | 0.67 | 0.22 | **0.44** |
| headers_pass | 1.33 | 1.33 | **1.33** |
| headers_shot | 1.67 | 1.56 | **1.61** |
| jumps_gk | 3.78 | 2.89 | **3.33** |
| jumps_outfield | 7 | 7.78 | **7.39** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 18.54 | 15.24 | 31-46 |
| width_m | 16.22 | 15.39 | 35-48 |
| stretch_m | 9.09 | 7.96 | 7-16 |
| nearest_mate_mean_m | 10.18 | 9.08 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.75 | 3.18 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 11v11 amateur vs amateur (10 min x 9 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 9 --seed-base 4 --minutes 10 --home-difficulty amateur --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `e87321d0b54f63be` | |
| 5 | `f0bc3d285980afaa` | |
| 6 | `3bd6d3f2b310fc6c` | |
| 7 | `7eecd9c0673ef078` | |
| 8 | `a3969e7a1f95e949` | |
| 9 | `bc0a2e7cee2cd98c` | |
| 10 | `3764682a06f7724d` | |
| 11 | `a6970d13a84d9d37` | |
| 12 | `9f9ac11c74f95515` | |

Match meta (mean over seeds): goals_total = 1.44, open_play_minutes = 10.00, open_play_pct_of_ticks = 97.31, shots_total = 11.11, ticks_simulated = 37006.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.89 | 0.56 | **0.72** |
| goals | 0.33 | 1.11 | **0.72** |
| offsides | 0.11 | 0.11 | **0.11** |
| passes_completed_pct | 83.38 | 83.11 | **83.24** |
| possession_pct | 49.43 | 50.57 | **50** |
| shots | 4.56 | 6.56 | **5.56** |
| shots_on_target | 1.44 | 2.44 | **1.94** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 4.56 | 6.56 | **5.56** |
| goals_per_shot | 0.05 | 0.18 | **0.12** |
| mean_distance_m | 13.58 | 14.43 | **14.00** |
| outside_box_pct | 17.04 | 19.44 | **18.24** |
| penalties | 0 | 0.22 | **0.11** |
| per_10min | 4.56 | 6.56 | **5.56** |
| sot_pct | 31.98 | 29.35 | **30.67** |
| xg | 0.82 | 1.34 | **1.08** |
| xg_per_10min | 0.82 | 1.34 | **1.08** |
| xg_per_shot | 0.16 | 0.18 | **0.17** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 136.0 | 135.2 | **135.6** |
| clearances_per_10min | 3.22 | 3.56 | **3.39** |
| completion.ground_pct | 86.34 | 85.87 | **86.10** |
| completion.lofted_pct | 42.31 | 42.35 | **42.33** |
| completion.switch_pct | 33.33 | 25 | **29.17** |
| completion.through_pct | 80.90 | 84.40 | **82.65** |
| completion_pct | 78.24 | 78.49 | **78.36** |
| forward_share_pct | 68.72 | 68.18 | **68.45** |
| ground_share_pct | 62.83 | 61.38 | **62.10** |
| intercepted_pct | 17.78 | 17.06 | **17.42** |
| lofted_share_pct | 15.70 | 16.27 | **15.98** |
| mean_length_m | 15.33 | 15.32 | **15.33** |
| restart_passes_per_10min | 7.44 | 6.00 | **6.72** |
| switch_share_pct | 0.36 | 0.57 | **0.46** |
| through_share_pct | 21.47 | 22.36 | **21.92** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 19.22 | 18.44 | **18.83** |
| interceptions_per_10min | 23.11 | 24.11 | **23.61** |
| tackle_attempts_per_10min | 3.89 | 2.89 | **3.39** |
| tackle_success_pct | 68.41 | 92.24 | **80.33** |
| tackles_won_per_10min | 2.78 | 2.56 | **2.67** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.43 | 0.46 | **0.44** |
| closing_down_median_s | 0.10 | 0.16 | **0.13** |
| closing_down_unpressed_pct | 51.98 | 54.96 | **53.47** |
| pressure_share_pct | 34.69 | 30.36 | **32.52** |
| receptions_per_10min | 141.0 | 140.9 | **140.9** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 2.22 | 7.14 | **4.68** |
| goals_within_10s_per_10min | 0.11 | 0.33 | **0.22** |
| high_turnovers_won_per_10min | 5.00 | 7.22 | **6.11** |
| shot_pct_of_high_turnovers | 25.73 | 37.45 | **31.59** |
| shots_within_10s_per_10min | 1.00 | 2.56 | **1.78** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.22 | 0.56 | **0.39** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.89 | 0.56 | **0.72** |
| fouls.challenge_per_10min | 0.56 | 0.22 | **0.39** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.11 | **0.06** |
| fouls.impeding_per_10min | 0.33 | 0.22 | **0.28** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.89 | 0.56 | **0.72** |
| fouls_per_yellow | 1.50 | 1 | **1.25** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0.22 | **0.11** |
| penalties_conceded | 0.22 | 0 | **0.11** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.22 | 0.11 | **0.17** |
| yellow_cards_per_10min | 0.22 | 0.11 | **0.17** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 7.44 | 8.22 | **7.83** |
| controlled_player_episodes_per_10min | 77.99 | 78.77 | **78.38** |
| episodes_per_10min | 110.1 | 110.1 | **110.1** |
| initiated_per_10min | 53.22 | 56.88 | **55.05** |
| off_ball_episodes_per_10min | 94.44 | 94.44 | **94.44** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 58.33 | 57.14 | **57.74** |
| catches | 0.89 | 0.78 | **0.83** |
| claims_non_save | 0.67 | 0.56 | **0.61** |
| dive.count | 2.33 | 1.44 | **1.89** |
| dive.down_max_ticks | 34.11 | 30 | **32.06** |
| dive.down_mean_ticks | 28.72 | 29.12 | **28.92** |
| dive.duration_max_ticks | 50.78 | 43 | **46.89** |
| dive.duration_mean_ticks | 40.94 | 41.06 | **41.00** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.11 | 0.11 | **0.11** |
| dive.in_goal_scored_pct | 22.22 | 0 | **11.11** |
| dive.live_ball_down.airborne_ticks_per_10min | 26.78 | 21.88 | **24.33** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 27.44 | 23.88 | **25.66** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 6.56 | 3.44 | **5.00** |
| dive.live_ball_down_ticks | 34 | 27.33 | **30.67** |
| dive.live_ball_down_ticks_per_10min | 34 | 27.33 | **30.66** |
| dive.per_10min | 2.33 | 1.44 | **1.89** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 77.37 | 76.50 | **76.93** |
| excursion_mean_s | 0.97 | 0.87 | **0.92** |
| excursions_gt1s_per_10min | 1.78 | 1.33 | **1.56** |
| gathers | 1.56 | 1.33 | **1.44** |
| goals_conceded | 1.11 | 0.33 | **0.72** |
| goals_conceded_gk_gt3m_off_line | 0.56 | 0.11 | **0.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.13 | 0.99 | **1.06** |
| hands.hold_mean_s | 1.24 | 1.33 | **1.28** |
| hands.holds | 1.22 | 1.11 | **1.17** |
| line_dist_at_conceded_shot_mean_m | 2.35 | 0.58 | **1.46** |
| line_dist_max_m | 8.16 | 7.60 | **7.88** |
| line_dist_mean_m | 4.44 | 4.55 | **4.49** |
| parries | 1 | 0.56 | **0.78** |
| parry_central_rest_pct | 0 | 12.50 | **6.25** |
| pct_outside_6yd | 0.97 | 0.68 | **0.82** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 6.67 | 5 | **5.83** |
| rush_per_10min | 6.67 | 5.00 | **5.83** |
| saves | 1.89 | 1.44 | **1.67** |
| tips_over | 0 | 0.11 | **0.06** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.58 | 21.67 | **20.62** |
| attacking.anchor_dist_m.forward | 22.53 | 22.33 | **22.43** |
| attacking.anchor_dist_m.goalkeeper | 2.21 | 2.23 | **2.22** |
| attacking.anchor_dist_m.midfielder | 18.26 | 18.48 | **18.37** |
| attacking.anchor_dist_shape_m.defender | 15.19 | 16.29 | **15.74** |
| attacking.anchor_dist_shape_m.forward | 15.68 | 16.62 | **16.15** |
| attacking.anchor_dist_shape_m.midfielder | 11.24 | 11.83 | **11.54** |
| attacking.bbox_area_m2 | 1940.8 | 1974.1 | **1957.5** |
| attacking.bbox_depth_m | 42.44 | 41.81 | **42.12** |
| attacking.bbox_width_m | 44.44 | 45.76 | **45.10** |
| attacking.length_m | 42.44 | 41.81 | **42.12** |
| attacking.nearest_mate_mean_m | 12.24 | 12.27 | **12.26** |
| attacking.nearest_mate_p10_m | 6.07 | 5.87 | **5.97** |
| attacking.pct_of_open_play | 49.60 | 50.40 | **50** |
| attacking.stretch_m | 19.48 | 19.64 | **19.56** |
| attacking.width_m | 44.44 | 45.76 | **45.10** |
| defending.anchor_dist_m.defender | 17.90 | 19.47 | **18.68** |
| defending.anchor_dist_m.forward | 26.82 | 25.60 | **26.21** |
| defending.anchor_dist_m.goalkeeper | 2.56 | 2.51 | **2.53** |
| defending.anchor_dist_m.midfielder | 18.51 | 18.27 | **18.39** |
| defending.anchor_dist_shape_m.defender | 16.46 | 16.66 | **16.56** |
| defending.anchor_dist_shape_m.forward | 17.68 | 17.73 | **17.70** |
| defending.anchor_dist_shape_m.midfielder | 10.58 | 10.39 | **10.48** |
| defending.bbox_area_m2 | 1426.4 | 1414.8 | **1420.6** |
| defending.bbox_depth_m | 36.59 | 35.73 | **36.16** |
| defending.bbox_width_m | 37.24 | 37.52 | **37.38** |
| defending.length_m | 36.59 | 35.73 | **36.16** |
| defending.line_x_std_m | 4.97 | 4.97 | **4.97** |
| defending.line_x_variance_m2 | 48.56 | 49.21 | **48.89** |
| defending.nearest_mate_mean_m | 10.62 | 10.54 | **10.58** |
| defending.nearest_mate_p10_m | 5.74 | 5.73 | **5.74** |
| defending.pct_of_open_play | 50.40 | 49.60 | **50** |
| defending.pct_outfield_behind_ball | 70.81 | 73.44 | **72.13** |
| defending.stretch_m | 16.47 | 16.28 | **16.37** |
| defending.swarm2_pct | 0.15 | 0.18 | **0.17** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.24 | 37.52 | **37.38** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 18.11 | 16.33 | **17.22** |
| counterpress_pct | 29.13 | 42.03 | **35.58** |
| forward_recovery_speed_mps_0_5s | 7.01 | 7.10 | **7.05** |
| forward_sprint_share_0_5s | 67.22 | 69.18 | **68.20** |
| forward_sprint_share_0_5s_7mps | 58.80 | 60.46 | **59.63** |
| forwards_staying_high_mean | 1.33 | 1.20 | **1.26** |
| in_shape_at_turnover_pct | 41.06 | 51.08 | **46.07** |
| mid_recovery_speed_mps_0_5s | 6.06 | 6.05 | **6.06** |
| mid_sprint_share_0_5s | 53.84 | 52.93 | **53.38** |
| mid_sprint_share_0_5s_7mps | 43.13 | 42.55 | **42.84** |
| outfield_stamina_end_permille | 930.3 | 929.1 | **929.7** |
| pct_outfield_behind_ball_at_3s | 70.33 | 78.65 | **74.49** |
| pct_outfield_behind_ball_at_6s | 78.48 | 81.91 | **80.19** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 11.00 | 6.69 | **8.85** |
| time_to_shape_s | 1.54 | 1.19 | **1.37** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 25.63 | 16.20 | **20.92** |
| time_to_shape_static_s | 1.37 | 0.99 | **1.18** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.64 | 19.02 | **18.83** |
| cluster_pct | 3.22 | 3.82 | **3.52** |
| depth_m | 42.97 | 42.06 | **42.51** |
| forward_options_mean | 0.69 | 0.60 | **0.64** |
| nearest_option_dist_m | 12.88 | 13.43 | **13.15** |
| open_options_mean | 3.14 | 2.90 | **3.02** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 66.81 | 65.52 | **66.17** |
| passes_completed_tracked | 105.1 | 105.6 | **105.3** |
| release_pass_completed_pct | 27.78 | 17.04 | **22.41** |
| releases_per_10min | 3.11 | 2.67 | **2.89** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.78 | 0.56 | **0.67** |
| ticks_with_le1_option_pct | 26.66 | 32.43 | **29.55** |
| width_m | 44.96 | 46.33 | **45.64** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.69 | 9.66 | **9.67** |
| accel_gt10_pct | 33.52 | 33.41 | **33.46** |
| accel_mean_mps2 | 9.68 | 9.65 | **9.67** |
| class_time_pct.0 | 5.74 | 5.74 | **5.74** |
| class_time_pct.1 | 3.25 | 3.16 | **3.21** |
| class_time_pct.2 | 68.10 | 68.05 | **68.08** |
| class_time_pct.3 | 22.91 | 23.05 | **22.98** |
| dspeed_max_mps_per_tick | 6.49 | 6.71 | **6.60** |
| heading_change_p95_deg_per_tick_gt3mps | 3.79 | 3.77 | **3.78** |
| heading_change_pct.0_10 | 98.62 | 98.65 | **98.63** |
| heading_change_pct.10_45 | 1.38 | 1.35 | **1.36** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 4.98 | 4.93 | **4.96** |
| lateral_accel_mean_mps2 | 5.82 | 5.83 | **5.82** |
| reversals_per_player_min | 0.00 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 83.38 | 85.18 | **84.28** |
| side_flips_by_class.0_share_pct | 36.73 | 38.12 | **37.43** |
| side_flips_by_class.1_per_player_min | 21.37 | 23.48 | **22.43** |
| side_flips_by_class.1_share_pct | 5.35 | 5.79 | **5.57** |
| side_flips_by_class.2_per_player_min | 8.81 | 8.31 | **8.56** |
| side_flips_by_class.2_share_pct | 46.06 | 44.05 | **45.05** |
| side_flips_by_class.3_per_player_min | 6.76 | 6.69 | **6.73** |
| side_flips_by_class.3_share_pct | 11.86 | 12.04 | **11.95** |
| side_flips_cause.desired_per_player_min | 4.81 | 4.84 | **4.82** |
| side_flips_cause.filter_per_player_min | 6.97 | 6.73 | **6.85** |
| side_flips_cause.limiter_per_player_min | 0.67 | 0.66 | **0.66** |
| side_flips_cause.sampler_per_player_min | 0.57 | 0.60 | **0.58** |
| side_flips_per_player_min | 13.02 | 12.82 | **12.92** |
| side_flips_schmitt_per_player_min | 31.75 | 31.24 | **31.50** |
| side_flips_speed_ge3_per_player_min | 15.57 | 15.42 | **15.49** |
| side_flips_speed_lt3_per_player_min | 7.00 | 6.67 | **6.83** |
| speed_oscillation_pct | 3.45 | 3.47 | **3.46** |
| turn_rate_mean_deg_per_s | 81.33 | 80.90 | **81.11** |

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
| correction_vel_corrected_p50_mps | 0.35 | 0.36 | **0.35** |
| correction_vel_corrected_p99_mps | 8.33 | 8.49 | **8.41** |
| correction_vel_corrected_pct | 0.04 | 0.04 | **0.04** |
| correction_vel_max_mps | 9.69 | 11.86 | **10.78** |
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
| cruise_over72_pct | 32.89 | 33.64 | **33.26** |
| dual_chaser_pct_of_loose | 16.11 | 16.05 | **16.08** |
| dual_chaser_ticks_per_min | 358.9 | 356.4 | **357.6** |
| engagers3_pct_of_carrier_ticks | 0.06 | 0.01 | **0.03** |
| engagers3_ticks_per_min | 0.48 | 0.04 | **0.26** |
| mark_steal_per_defender_min | 0.17 | 0.14 | **0.16** |
| max_simultaneous_chasers | 4 | 3.78 | **3.89** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 14.89 | 13.89 | **14.39** |
| headers_clear | 0.89 | 0.33 | **0.61** |
| headers_pass | 12.33 | 10.89 | **11.61** |
| headers_shot | 1.67 | 2.67 | **2.17** |
| jumps_gk | 2.44 | 1.67 | **2.06** |
| jumps_outfield | 28 | 29.33 | **28.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 42.12 | 36.16 | 31-46 |
| width_m | 45.10 | 37.38 | 35-48 |
| stretch_m | 19.56 (outside) | 16.37 (outside) | 7-16 |
| nearest_mate_mean_m | 12.26 | 10.58 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.97 | 5.74 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 semi_pro vs semi_pro (10 min x 9 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 9 --seed-base 4 --minutes 10 --home-difficulty semi_pro --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `7c57dc99d90ae708` | |
| 5 | `4f65e2d5b1d69df8` | |
| 6 | `db7db28abdc17f8d` | |
| 7 | `b579d2cc2e2c81be` | |
| 8 | `9e552dbd2ed49ce9` | |
| 9 | `5d687d40f6742b77` | |
| 10 | `2b19cd44c2ab2187` | |
| 11 | `adc5e5f400fdbb09` | |
| 12 | `f5d8835982fbe9f1` | |

Match meta (mean over seeds): goals_total = 2.67, open_play_minutes = 10, open_play_pct_of_ticks = 96.37, shots_total = 10.22, ticks_simulated = 37359.6

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.44 | 1.78 | **1.61** |
| goals | 1.78 | 0.89 | **1.33** |
| offsides | 0.22 | 0.11 | **0.17** |
| passes_completed_pct | 81.13 | 81.36 | **81.24** |
| possession_pct | 50.71 | 49.29 | **50** |
| shots | 4.89 | 5.33 | **5.11** |
| shots_on_target | 2.56 | 2 | **2.28** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 4.89 | 5.33 | **5.11** |
| goals_per_shot | 0.39 | 0.19 | **0.29** |
| mean_distance_m | 9.19 | 11.88 | **10.54** |
| outside_box_pct | 1.59 | 4.56 | **3.08** |
| penalties | 0 | 0.22 | **0.11** |
| per_10min | 4.89 | 5.33 | **5.11** |
| sot_pct | 50.08 | 36.15 | **43.12** |
| xg | 1.60 | 1.34 | **1.47** |
| xg_per_10min | 1.60 | 1.34 | **1.47** |
| xg_per_shot | 0.33 | 0.25 | **0.29** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 134.3 | 140 | **137.2** |
| clearances_per_10min | 5.22 | 5.22 | **5.22** |
| completion.ground_pct | 88.97 | 87.86 | **88.42** |
| completion.lofted_pct | 35.77 | 41.74 | **38.75** |
| completion.switch_pct | 0 | 33.33 | **16.67** |
| completion.through_pct | 87.32 | 87.42 | **87.37** |
| completion_pct | 75.86 | 76.17 | **76.01** |
| forward_share_pct | 68.50 | 66.16 | **67.33** |
| ground_share_pct | 40.95 | 37.07 | **39.01** |
| intercepted_pct | 20.17 | 19.44 | **19.80** |
| lofted_share_pct | 23.69 | 25.00 | **24.34** |
| mean_length_m | 16.16 | 16.20 | **16.18** |
| restart_passes_per_10min | 6.33 | 7.44 | **6.89** |
| switch_share_pct | 0.33 | 0.25 | **0.29** |
| through_share_pct | 35.36 | 37.93 | **36.65** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 21.56 | 21.44 | **21.50** |
| interceptions_per_10min | 27 | 27 | **27** |
| tackle_attempts_per_10min | 12.89 | 11.56 | **12.22** |
| tackle_success_pct | 49.80 | 55.09 | **52.45** |
| tackles_won_per_10min | 6.33 | 6 | **6.17** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.38 | 0.43 | **0.41** |
| closing_down_median_s | 0.05 | 0.08 | **0.06** |
| closing_down_unpressed_pct | 53.51 | 54.41 | **53.96** |
| pressure_share_pct | 28.42 | 27.94 | **28.18** |
| receptions_per_10min | 149.7 | 144.8 | **147.2** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 7.61 | 1.39 | **4.50** |
| goals_within_10s_per_10min | 0.44 | 0.11 | **0.28** |
| high_turnovers_won_per_10min | 7.11 | 7.11 | **7.11** |
| shot_pct_of_high_turnovers | 23.28 | 12.92 | **18.10** |
| shots_within_10s_per_10min | 1.78 | 1.11 | **1.44** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.11 | 0.22 | **0.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.44 | 1.78 | **1.61** |
| fouls.challenge_per_10min | 0.89 | 0.89 | **0.89** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.11 | 0 | **0.06** |
| fouls.impeding_per_10min | 0.44 | 0.89 | **0.67** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.44 | 1.78 | **1.61** |
| fouls_per_yellow | 2.50 | 2 | **2.25** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0.22 | **0.11** |
| penalties_conceded | 0.22 | 0 | **0.11** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.22 | 0.11 | **0.17** |
| yellow_cards_per_10min | 0.22 | 0.11 | **0.17** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 9.44 | 8.11 | **8.78** |
| controlled_player_episodes_per_10min | 87 | 86.67 | **86.83** |
| episodes_per_10min | 118.7 | 118.7 | **118.7** |
| initiated_per_10min | 60.11 | 58.56 | **59.33** |
| off_ball_episodes_per_10min | 101.1 | 101.1 | **101.1** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 75.62 | 33.33 | **54.48** |
| catches | 1.44 | 0.67 | **1.06** |
| claims_non_save | 0.56 | 0.89 | **0.72** |
| dive.count | 2.33 | 2 | **2.17** |
| dive.down_max_ticks | 38.33 | 26.44 | **32.39** |
| dive.down_mean_ticks | 27.98 | 18.86 | **23.42** |
| dive.duration_max_ticks | 57.33 | 51.22 | **54.28** |
| dive.duration_mean_ticks | 44.59 | 39.47 | **42.03** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.22 | 0.22 | **0.22** |
| dive.in_goal_scored_pct | 11.11 | 26.67 | **18.89** |
| dive.live_ball_down.airborne_ticks_per_10min | 24 | 23.44 | **23.72** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 25.33 | 28.67 | **27** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0.22 | **0.11** |
| dive.live_ball_down.scramble_ticks_per_10min | 1 | 1.89 | **1.44** |
| dive.live_ball_down_ticks | 26.33 | 30.78 | **28.56** |
| dive.live_ball_down_ticks_per_10min | 26.33 | 30.78 | **28.56** |
| dive.per_10min | 2.33 | 2 | **2.17** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 89.84 | 78.98 | **84.41** |
| excursion_mean_s | 1.14 | 1.03 | **1.08** |
| excursions_gt1s_per_10min | 2.56 | 2.22 | **2.39** |
| gathers | 2 | 1.56 | **1.78** |
| goals_conceded | 0.89 | 1.78 | **1.33** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 0.56 | **0.44** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.62 | 1.10 | **1.36** |
| hands.hold_mean_s | 1.63 | 1.52 | **1.57** |
| hands.holds | 1.67 | 1 | **1.33** |
| line_dist_at_conceded_shot_mean_m | 1.69 | 2.19 | **1.94** |
| line_dist_max_m | 7.75 | 8.07 | **7.91** |
| line_dist_mean_m | 4.50 | 4.53 | **4.52** |
| parries | 0.33 | 0.67 | **0.50** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.95 | 0.80 | **0.88** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 5.33 | 4.89 | **5.11** |
| rush_per_10min | 5.33 | 4.89 | **5.11** |
| saves | 1.89 | 1.56 | **1.72** |
| tips_over | 0.11 | 0.22 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.77 | 20.26 | **19.51** |
| attacking.anchor_dist_m.forward | 21.86 | 22.29 | **22.07** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.26 | **2.25** |
| attacking.anchor_dist_m.midfielder | 16.73 | 16.76 | **16.74** |
| attacking.anchor_dist_shape_m.defender | 15.04 | 15.20 | **15.12** |
| attacking.anchor_dist_shape_m.forward | 15.43 | 16.75 | **16.09** |
| attacking.anchor_dist_shape_m.midfielder | 9.94 | 9.75 | **9.85** |
| attacking.bbox_area_m2 | 1875.7 | 1879.4 | **1877.6** |
| attacking.bbox_depth_m | 41.64 | 40.39 | **41.02** |
| attacking.bbox_width_m | 43.87 | 44.88 | **44.37** |
| attacking.length_m | 41.64 | 40.39 | **41.02** |
| attacking.nearest_mate_mean_m | 12.06 | 11.99 | **12.03** |
| attacking.nearest_mate_p10_m | 6.05 | 5.88 | **5.96** |
| attacking.pct_of_open_play | 49.39 | 50.61 | **50** |
| attacking.stretch_m | 19.07 | 19.11 | **19.09** |
| attacking.width_m | 43.87 | 44.88 | **44.37** |
| defending.anchor_dist_m.defender | 17.12 | 18.85 | **17.98** |
| defending.anchor_dist_m.forward | 25.35 | 24.67 | **25.01** |
| defending.anchor_dist_m.goalkeeper | 2.51 | 2.49 | **2.50** |
| defending.anchor_dist_m.midfielder | 17.44 | 17.09 | **17.27** |
| defending.anchor_dist_shape_m.defender | 15.67 | 15.96 | **15.81** |
| defending.anchor_dist_shape_m.forward | 16.58 | 17.58 | **17.08** |
| defending.anchor_dist_shape_m.midfielder | 9.52 | 9.62 | **9.57** |
| defending.bbox_area_m2 | 1468.3 | 1460.7 | **1464.5** |
| defending.bbox_depth_m | 37.26 | 36.27 | **36.76** |
| defending.bbox_width_m | 37.73 | 38.20 | **37.96** |
| defending.length_m | 37.26 | 36.27 | **36.76** |
| defending.line_x_std_m | 5.25 | 5.36 | **5.30** |
| defending.line_x_variance_m2 | 51.90 | 51.93 | **51.91** |
| defending.nearest_mate_mean_m | 10.85 | 10.69 | **10.77** |
| defending.nearest_mate_p10_m | 5.87 | 5.74 | **5.80** |
| defending.pct_of_open_play | 50.61 | 49.39 | **50** |
| defending.pct_outfield_behind_ball | 71.11 | 70.11 | **70.61** |
| defending.stretch_m | 16.82 | 16.60 | **16.71** |
| defending.swarm2_pct | 0.09 | 0.16 | **0.12** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.73 | 38.20 | **37.96** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 18.33 | 20.33 | **19.33** |
| counterpress_pct | 49.78 | 39.00 | **44.39** |
| forward_recovery_speed_mps_0_5s | 6.98 | 6.89 | **6.93** |
| forward_sprint_share_0_5s | 66.66 | 65.06 | **65.86** |
| forward_sprint_share_0_5s_7mps | 58.37 | 57.04 | **57.70** |
| forwards_staying_high_mean | 1.33 | 1.28 | **1.31** |
| in_shape_at_turnover_pct | 59.83 | 44.67 | **52.25** |
| mid_recovery_speed_mps_0_5s | 6.20 | 6.14 | **6.17** |
| mid_sprint_share_0_5s | 56.51 | 54.10 | **55.31** |
| mid_sprint_share_0_5s_7mps | 44.99 | 42.79 | **43.89** |
| outfield_stamina_end_permille | 913.0 | 911.1 | **912.0** |
| pct_outfield_behind_ball_at_3s | 74.42 | 72.56 | **73.49** |
| pct_outfield_behind_ball_at_6s | 78.82 | 78.02 | **78.42** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 11.90 | 14.84 | **13.37** |
| time_to_shape_s | 0.89 | 1.32 | **1.10** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 20.92 | 26.02 | **23.47** |
| time_to_shape_static_s | 0.56 | 0.94 | **0.75** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.03 | 17.74 | **17.88** |
| cluster_pct | 3.61 | 3.42 | **3.51** |
| depth_m | 41.74 | 39.59 | **40.66** |
| forward_options_mean | 0.55 | 0.56 | **0.55** |
| nearest_option_dist_m | 13.39 | 13.13 | **13.26** |
| open_options_mean | 3.16 | 3.23 | **3.20** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 65.14 | 66.84 | **65.99** |
| passes_completed_tracked | 101.9 | 107.3 | **104.6** |
| release_pass_completed_pct | 30.56 | 17.59 | **24.07** |
| releases_per_10min | 3.89 | 2.33 | **3.11** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.22 | 0.67 | **0.44** |
| ticks_with_le1_option_pct | 27.97 | 28.29 | **28.13** |
| width_m | 43.98 | 44.66 | **44.32** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.70 | 9.68 | **9.69** |
| accel_gt10_pct | 33.67 | 33.58 | **33.63** |
| accel_mean_mps2 | 9.68 | 9.66 | **9.67** |
| class_time_pct.0 | 5.96 | 5.92 | **5.94** |
| class_time_pct.1 | 2.95 | 3.00 | **2.98** |
| class_time_pct.2 | 69.88 | 70.13 | **70.00** |
| class_time_pct.3 | 21.21 | 20.94 | **21.08** |
| dspeed_max_mps_per_tick | 6.60 | 6.68 | **6.64** |
| heading_change_p95_deg_per_tick_gt3mps | 3.72 | 3.70 | **3.71** |
| heading_change_pct.0_10 | 98.69 | 98.75 | **98.72** |
| heading_change_pct.10_45 | 1.30 | 1.24 | **1.27** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 5.32 | 5.51 | **5.41** |
| lateral_accel_mean_mps2 | 5.81 | 5.84 | **5.82** |
| reversals_per_player_min | 0.00 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 90.56 | 94.97 | **92.77** |
| side_flips_by_class.0_share_pct | 39.31 | 39.74 | **39.52** |
| side_flips_by_class.1_per_player_min | 24.83 | 24.59 | **24.71** |
| side_flips_by_class.1_share_pct | 5.33 | 5.21 | **5.27** |
| side_flips_by_class.2_per_player_min | 8.74 | 8.95 | **8.85** |
| side_flips_by_class.2_share_pct | 44.51 | 44.40 | **44.46** |
| side_flips_by_class.3_per_player_min | 7.02 | 7.22 | **7.12** |
| side_flips_by_class.3_share_pct | 10.85 | 10.66 | **10.75** |
| side_flips_cause.desired_per_player_min | 5.30 | 5.67 | **5.49** |
| side_flips_cause.filter_per_player_min | 7.08 | 7.05 | **7.06** |
| side_flips_cause.limiter_per_player_min | 0.72 | 0.74 | **0.73** |
| side_flips_cause.sampler_per_player_min | 0.63 | 0.69 | **0.66** |
| side_flips_per_player_min | 13.72 | 14.14 | **13.93** |
| side_flips_schmitt_per_player_min | 32.41 | 32.56 | **32.48** |
| side_flips_speed_ge3_per_player_min | 15.93 | 16.50 | **16.21** |
| side_flips_speed_lt3_per_player_min | 7.72 | 7.58 | **7.65** |
| speed_oscillation_pct | 3.42 | 3.52 | **3.47** |
| turn_rate_mean_deg_per_s | 78.58 | 77.95 | **78.26** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.05 | 0.05 | **0.05** |
| any.depth_mean_m | 0.03 | 0.03 | **0.03** |
| any.events_per_min | 0.04 | 0.04 | **0.04** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.04 | 0.04 | **0.04** |
| any.ticks_per_min | 0.06 | 0.06 | **0.06** |
| correction_vel_corrected_p50_mps | 0.34 | 0.35 | **0.35** |
| correction_vel_corrected_p99_mps | 11.16 | 10.48 | **10.82** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 12.78 | 12.93 | **12.86** |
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
| teammate.depth_max_m | 0 | 0.05 | **0.02** |
| teammate.depth_mean_m | 0 | 0.03 | **0.01** |
| teammate.events_per_min | 0 | 0.04 | **0.02** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.04 | **0.02** |
| teammate.ticks_per_min | 0 | 0.06 | **0.03** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 4.89 | 4.89 | **4.89** |
| depth.mean_cm | 12.11 | 12.11 | **12.11** |
| depth.restart_onset_episodes_per_10min | 0.44 | 0.44 | **0.44** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.22 | 0.22 | **0.22** |
| depth.ticks_gt5cm_per_10min | 0.44 | 0.44 | **0.44** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 36.12 | 37.18 | **36.65** |
| dual_chaser_pct_of_loose | 15.97 | 15.74 | **15.85** |
| dual_chaser_ticks_per_min | 364.6 | 359.5 | **362.0** |
| engagers3_pct_of_carrier_ticks | 0.07 | 0 | **0.03** |
| engagers3_ticks_per_min | 0.46 | 0 | **0.23** |
| mark_steal_per_defender_min | 0.17 | 0.14 | **0.16** |
| max_simultaneous_chasers | 4.11 | 4.11 | **4.11** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 19.67 | 22.22 | **20.94** |
| headers_clear | 0.67 | 1.22 | **0.94** |
| headers_pass | 17.89 | 19.11 | **18.50** |
| headers_shot | 1.11 | 1.89 | **1.50** |
| jumps_gk | 2.78 | 2.78 | **2.78** |
| jumps_outfield | 43.22 | 45.67 | **44.44** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.02 | 36.76 | 31-46 |
| width_m | 44.37 | 37.96 | 35-48 |
| stretch_m | 19.09 (outside) | 16.71 (outside) | 7-16 |
| nearest_mate_mean_m | 12.03 | 10.77 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.96 | 5.80 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 professional vs professional (10 min x 9 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 9 --seed-base 4 --minutes 10 --home-difficulty professional --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `10420789e77e4f52` | |
| 5 | `7003e24b2da3ce81` | |
| 6 | `fb4f8a3c0c005870` | |
| 7 | `296efe06d96648d9` | |
| 8 | `8b744bbf55ba48e4` | |
| 9 | `30338b6f9cb620f0` | |
| 10 | `cb3146a776083275` | |
| 11 | `7e62f8379f842d6d` | |
| 12 | `7838ce4182d8152b` | |

Match meta (mean over seeds): goals_total = 2.44, open_play_minutes = 10, open_play_pct_of_ticks = 96.79, shots_total = 9.89, ticks_simulated = 37197.9

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.78 | 1.67 | **1.22** |
| goals | 1.44 | 1 | **1.22** |
| offsides | 0 | 0.22 | **0.11** |
| passes_completed_pct | 79.44 | 80.04 | **79.74** |
| possession_pct | 50.15 | 49.85 | **50** |
| shots | 4.11 | 5.78 | **4.94** |
| shots_on_target | 1.44 | 2.33 | **1.89** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 4.11 | 5.78 | **4.94** |
| goals_per_shot | 0.34 | 0.19 | **0.27** |
| mean_distance_m | 8.81 | 11.69 | **10.25** |
| outside_box_pct | 0 | 7.14 | **3.57** |
| penalties | 0 | 0.11 | **0.06** |
| per_10min | 4.11 | 5.78 | **4.94** |
| sot_pct | 30.19 | 39.60 | **34.89** |
| xg | 1.17 | 1.32 | **1.25** |
| xg_per_10min | 1.17 | 1.32 | **1.25** |
| xg_per_shot | 0.31 | 0.25 | **0.28** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 150.8 | 158.9 | **154.8** |
| clearances_per_10min | 5.33 | 4.89 | **5.11** |
| completion.ground_pct | 91.93 | 92.41 | **92.17** |
| completion.lofted_pct | 33.42 | 34.88 | **34.15** |
| completion.switch_pct | 30 | 61.11 | **45.56** |
| completion.through_pct | 90.08 | 88.70 | **89.39** |
| completion_pct | 74.08 | 75.95 | **75.02** |
| forward_share_pct | 63.41 | 62.05 | **62.73** |
| ground_share_pct | 37.49 | 36.43 | **36.96** |
| intercepted_pct | 22.66 | 20.49 | **21.58** |
| lofted_share_pct | 29.86 | 26.45 | **28.15** |
| mean_length_m | 16.17 | 16.02 | **16.09** |
| restart_passes_per_10min | 5.89 | 5.67 | **5.78** |
| switch_share_pct | 0.63 | 0.91 | **0.77** |
| through_share_pct | 32.65 | 37.12 | **34.89** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 26.22 | 25.22 | **25.72** |
| interceptions_per_10min | 32.44 | 33.33 | **32.89** |
| tackle_attempts_per_10min | 17.78 | 19.11 | **18.44** |
| tackle_success_pct | 58.04 | 55.69 | **56.86** |
| tackles_won_per_10min | 10.56 | 10.44 | **10.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.33 | 0.34 | **0.34** |
| closing_down_median_s | 0.04 | 0.01 | **0.03** |
| closing_down_unpressed_pct | 50.60 | 51.50 | **51.05** |
| pressure_share_pct | 29.96 | 29.19 | **29.58** |
| receptions_per_10min | 172.9 | 166.6 | **169.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 3.52 | 5.13 | **4.32** |
| goals_within_10s_per_10min | 0.44 | 0.56 | **0.50** |
| high_turnovers_won_per_10min | 12.33 | 10.67 | **11.50** |
| shot_pct_of_high_turnovers | 12.24 | 20.12 | **16.18** |
| shots_within_10s_per_10min | 1.89 | 2.11 | **2** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.78 | 0.44 | **0.61** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.78 | 1.67 | **1.22** |
| fouls.challenge_per_10min | 0.22 | 1 | **0.61** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.11 | 0.11 | **0.11** |
| fouls.impeding_per_10min | 0.44 | 0.56 | **0.50** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.78 | 1.67 | **1.22** |
| fouls_per_yellow | 1.50 | 3 | **2.25** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0.11 | **0.06** |
| penalties_conceded | 0.11 | 0 | **0.06** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.22 | 0.11 | **0.17** |
| yellow_cards_per_10min | 0.22 | 0.11 | **0.17** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 14 | 11.11 | **12.56** |
| controlled_player_episodes_per_10min | 95.67 | 94.67 | **95.17** |
| episodes_per_10min | 127.2 | 127.2 | **127.2** |
| initiated_per_10min | 66.89 | 60.33 | **63.61** |
| off_ball_episodes_per_10min | 102.1 | 102.1 | **102.1** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 61.11 | 60 | **60.56** |
| catches | 0.89 | 0.44 | **0.67** |
| claims_non_save | 0.33 | 0.33 | **0.33** |
| dive.count | 1.67 | 1.22 | **1.44** |
| dive.down_max_ticks | 38.44 | 14.44 | **26.44** |
| dive.down_mean_ticks | 37.74 | 14.33 | **26.04** |
| dive.duration_max_ticks | 57.33 | 31 | **44.17** |
| dive.duration_mean_ticks | 54.62 | 32.25 | **43.43** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.22 | 0.11 | **0.17** |
| dive.in_goal_scored_pct | 0 | 3.70 | **1.85** |
| dive.live_ball_down.airborne_ticks_per_10min | 22 | 8.78 | **15.39** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 22.44 | 9.11 | **15.78** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 1.56 | 4.44 | **3** |
| dive.live_ball_down_ticks | 24 | 13.56 | **18.78** |
| dive.live_ball_down_ticks_per_10min | 24 | 13.56 | **18.78** |
| dive.per_10min | 1.67 | 1.22 | **1.44** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 107.8 | 64.31 | **86.06** |
| excursion_mean_s | 0.87 | 0.87 | **0.87** |
| excursions_gt1s_per_10min | 1.56 | 1.67 | **1.61** |
| gathers | 1.22 | 0.78 | **1** |
| goals_conceded | 1 | 1.44 | **1.22** |
| goals_conceded_gk_gt3m_off_line | 0.11 | 0.44 | **0.28** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.33 | 0.53 | **0.93** |
| hands.hold_mean_s | 1.61 | 1.39 | **1.50** |
| hands.holds | 1.22 | 0.44 | **0.83** |
| line_dist_at_conceded_shot_mean_m | 1.55 | 1.56 | **1.56** |
| line_dist_max_m | 7.35 | 7.43 | **7.39** |
| line_dist_mean_m | 4.54 | 4.63 | **4.59** |
| parries | 0.56 | 0.22 | **0.39** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.57 | 0.61 | **0.59** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 3.33 | 4 | **3.67** |
| rush_per_10min | 3.33 | 4 | **3.67** |
| saves | 1.44 | 0.67 | **1.06** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 16.62 | 20.08 | **18.35** |
| attacking.anchor_dist_m.forward | 23.00 | 20.51 | **21.76** |
| attacking.anchor_dist_m.goalkeeper | 2.20 | 2.25 | **2.23** |
| attacking.anchor_dist_m.midfielder | 15.41 | 15.96 | **15.68** |
| attacking.anchor_dist_shape_m.defender | 13.83 | 15.36 | **14.60** |
| attacking.anchor_dist_shape_m.forward | 16.89 | 15.62 | **16.26** |
| attacking.anchor_dist_shape_m.midfielder | 9.01 | 9.67 | **9.34** |
| attacking.bbox_area_m2 | 1732.3 | 1829.4 | **1780.9** |
| attacking.bbox_depth_m | 39.19 | 39.58 | **39.39** |
| attacking.bbox_width_m | 42.68 | 44.85 | **43.77** |
| attacking.length_m | 39.19 | 39.58 | **39.39** |
| attacking.nearest_mate_mean_m | 11.64 | 11.96 | **11.80** |
| attacking.nearest_mate_p10_m | 5.95 | 5.96 | **5.95** |
| attacking.pct_of_open_play | 52.94 | 47.06 | **50** |
| attacking.stretch_m | 18.38 | 18.79 | **18.59** |
| attacking.width_m | 42.68 | 44.85 | **43.77** |
| defending.anchor_dist_m.defender | 15.26 | 18.59 | **16.92** |
| defending.anchor_dist_m.forward | 26.10 | 25.18 | **25.64** |
| defending.anchor_dist_m.goalkeeper | 2.44 | 2.44 | **2.44** |
| defending.anchor_dist_m.midfielder | 15.98 | 16.16 | **16.07** |
| defending.anchor_dist_shape_m.defender | 14.50 | 15.71 | **15.11** |
| defending.anchor_dist_shape_m.forward | 18.04 | 18.59 | **18.31** |
| defending.anchor_dist_shape_m.midfielder | 8.41 | 9.71 | **9.06** |
| defending.bbox_area_m2 | 1376.1 | 1495.8 | **1436.0** |
| defending.bbox_depth_m | 35.82 | 36.17 | **35.99** |
| defending.bbox_width_m | 37.00 | 39.09 | **38.05** |
| defending.length_m | 35.82 | 36.17 | **35.99** |
| defending.line_x_std_m | 4.64 | 5.27 | **4.96** |
| defending.line_x_variance_m2 | 41.33 | 49.80 | **45.57** |
| defending.nearest_mate_mean_m | 10.54 | 10.97 | **10.75** |
| defending.nearest_mate_p10_m | 6.06 | 5.89 | **5.98** |
| defending.pct_of_open_play | 47.06 | 52.94 | **50** |
| defending.pct_outfield_behind_ball | 71.73 | 68.90 | **70.32** |
| defending.stretch_m | 16.24 | 16.67 | **16.45** |
| defending.swarm2_pct | 0.27 | 0.23 | **0.25** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.00 | 39.09 | **38.05** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 28.33 | 29.33 | **28.83** |
| counterpress_pct | 64.23 | 63.61 | **63.92** |
| forward_recovery_speed_mps_0_5s | 6.82 | 6.72 | **6.77** |
| forward_sprint_share_0_5s | 63.69 | 62.15 | **62.92** |
| forward_sprint_share_0_5s_7mps | 55.39 | 53.12 | **54.25** |
| forwards_staying_high_mean | 1.54 | 1.67 | **1.60** |
| in_shape_at_turnover_pct | 58.80 | 52.83 | **55.82** |
| mid_recovery_speed_mps_0_5s | 6.13 | 6.13 | **6.13** |
| mid_sprint_share_0_5s | 54.64 | 53.60 | **54.12** |
| mid_sprint_share_0_5s_7mps | 42.36 | 42.40 | **42.38** |
| outfield_stamina_end_permille | 907.4 | 900.5 | **904.0** |
| pct_outfield_behind_ball_at_3s | 71.04 | 73.69 | **72.36** |
| pct_outfield_behind_ball_at_6s | 73.33 | 71.80 | **72.57** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 10.97 | 11.01 | **10.99** |
| time_to_shape_s | 0.94 | 1.00 | **0.97** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 21.68 | 21.70 | **21.69** |
| time_to_shape_static_s | 0.68 | 0.63 | **0.66** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 17.18 | 17.19 | **17.19** |
| cluster_pct | 3.96 | 4.34 | **4.15** |
| depth_m | 39.88 | 38.35 | **39.12** |
| forward_options_mean | 0.57 | 0.55 | **0.56** |
| nearest_option_dist_m | 13.19 | 13.12 | **13.16** |
| open_options_mean | 3.28 | 3.41 | **3.35** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 63.56 | 65.09 | **64.32** |
| passes_completed_tracked | 114.1 | 120.7 | **117.4** |
| release_pass_completed_pct | 32.67 | 45.37 | **39.02** |
| releases_per_10min | 4.78 | 4 | **4.39** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.11 | 0.44 | **0.28** |
| ticks_with_le1_option_pct | 26.85 | 26.18 | **26.52** |
| width_m | 43.37 | 44.39 | **43.88** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.68 | 9.81 | **9.74** |
| accel_gt10_pct | 34.11 | 34.51 | **34.31** |
| accel_mean_mps2 | 9.65 | 9.78 | **9.71** |
| class_time_pct.0 | 5.95 | 6.45 | **6.20** |
| class_time_pct.1 | 3.18 | 2.73 | **2.95** |
| class_time_pct.2 | 69.66 | 69.98 | **69.82** |
| class_time_pct.3 | 21.20 | 20.85 | **21.03** |
| dspeed_max_mps_per_tick | 6.65 | 6.77 | **6.71** |
| heading_change_p95_deg_per_tick_gt3mps | 3.86 | 3.87 | **3.86** |
| heading_change_pct.0_10 | 98.62 | 98.66 | **98.64** |
| heading_change_pct.10_45 | 1.37 | 1.34 | **1.35** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 5.75 | 5.97 | **5.86** |
| lateral_accel_mean_mps2 | 6.19 | 6.40 | **6.30** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 92.79 | 93.31 | **93.05** |
| side_flips_by_class.0_share_pct | 37.75 | 39.41 | **38.58** |
| side_flips_by_class.1_per_player_min | 30.16 | 28.92 | **29.54** |
| side_flips_by_class.1_share_pct | 5.96 | 5.17 | **5.57** |
| side_flips_by_class.2_per_player_min | 9.57 | 9.69 | **9.63** |
| side_flips_by_class.2_share_pct | 45.91 | 44.96 | **45.44** |
| side_flips_by_class.3_per_player_min | 7.37 | 8.16 | **7.77** |
| side_flips_by_class.3_share_pct | 10.38 | 10.46 | **10.42** |
| side_flips_cause.desired_per_player_min | 5.77 | 6.15 | **5.96** |
| side_flips_cause.filter_per_player_min | 7.48 | 7.54 | **7.51** |
| side_flips_cause.limiter_per_player_min | 0.75 | 0.73 | **0.74** |
| side_flips_cause.sampler_per_player_min | 0.64 | 0.74 | **0.69** |
| side_flips_per_player_min | 14.64 | 15.16 | **14.90** |
| side_flips_schmitt_per_player_min | 32.98 | 32.41 | **32.70** |
| side_flips_speed_ge3_per_player_min | 17.27 | 17.72 | **17.50** |
| side_flips_speed_lt3_per_player_min | 8.62 | 8.93 | **8.77** |
| speed_oscillation_pct | 3.51 | 3.59 | **3.55** |
| turn_rate_mean_deg_per_s | 82.10 | 82.28 | **82.19** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 0.02 | 0.02 | **0.02** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.03 | 0.03 | **0.03** |
| any.ticks_per_min | 0.04 | 0.04 | **0.04** |
| correction_vel_corrected_p50_mps | 0.32 | 0.33 | **0.33** |
| correction_vel_corrected_p99_mps | 12.08 | 11.73 | **11.91** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 13.14 | 13.06 | **13.10** |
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
| teammate.depth_max_m | 0 | 0.02 | **0.01** |
| teammate.depth_mean_m | 0 | 0.01 | **0.01** |
| teammate.events_per_min | 0 | 0.02 | **0.01** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.03 | **0.02** |
| teammate.ticks_per_min | 0 | 0.04 | **0.02** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 2.44 | 2.44 | **2.44** |
| depth.mean_cm | 10.66 | 10.66 | **10.66** |
| depth.restart_onset_episodes_per_10min | 0.22 | 0.22 | **0.22** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.22 | 0.22 | **0.22** |
| depth.ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 35.29 | 37.04 | **36.17** |
| dual_chaser_pct_of_loose | 13.83 | 15.67 | **14.75** |
| dual_chaser_ticks_per_min | 319.4 | 360.5 | **339.9** |
| engagers3_pct_of_carrier_ticks | 0.01 | 0.05 | **0.03** |
| engagers3_ticks_per_min | 0.03 | 0.36 | **0.19** |
| mark_steal_per_defender_min | 0.12 | 0.15 | **0.13** |
| max_simultaneous_chasers | 4 | 3.89 | **3.94** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 26.11 | 25.44 | **25.78** |
| headers_clear | 1.33 | 0.67 | **1** |
| headers_pass | 23.78 | 22.11 | **22.94** |
| headers_shot | 1 | 2.67 | **1.83** |
| jumps_gk | 2.11 | 1.78 | **1.94** |
| jumps_outfield | 55.44 | 56 | **55.72** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.39 | 35.99 | 31-46 |
| width_m | 43.77 | 38.05 | 35-48 |
| stretch_m | 18.59 (outside) | 16.45 (outside) | 7-16 |
| nearest_mate_mean_m | 11.80 | 10.75 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.95 | 5.98 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 world_class vs world_class (10 min x 9 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 9 --seed-base 4 --minutes 10 --home-difficulty world_class --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `4355d01e0e2f67d4` | |
| 5 | `e291688612308e9e` | |
| 6 | `547a08a3ada02f87` | |
| 7 | `7c5de957386a375b` | |
| 8 | `258807c2e0cc8201` | |
| 9 | `e16cc6aa665f84d0` | |
| 10 | `b91e702e1d3e05da` | |
| 11 | `3b6bf75225927646` | |
| 12 | `a985175a7ddc62f6` | |

Match meta (mean over seeds): goals_total = 1.11, open_play_minutes = 10.00, open_play_pct_of_ticks = 97.67, shots_total = 6.78, ticks_simulated = 36863.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.56 | 1.56 | **1.56** |
| goals | 0.67 | 0.44 | **0.56** |
| offsides | 0.11 | 0.33 | **0.22** |
| passes_completed_pct | 78.56 | 79.45 | **79.01** |
| possession_pct | 49.66 | 50.34 | **50** |
| shots | 3.89 | 2.89 | **3.39** |
| shots_on_target | 1.89 | 1.33 | **1.61** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 3.89 | 2.89 | **3.39** |
| goals_per_shot | 0.17 | 0.16 | **0.16** |
| mean_distance_m | 12.94 | 11.55 | **12.25** |
| outside_box_pct | 3.70 | 8.70 | **6.20** |
| penalties | 0.22 | 0 | **0.11** |
| per_10min | 3.89 | 2.89 | **3.39** |
| sot_pct | 47.09 | 40.93 | **44.01** |
| xg | 0.80 | 0.58 | **0.69** |
| xg_per_10min | 0.80 | 0.58 | **0.69** |
| xg_per_shot | 0.20 | 0.22 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 171.7 | 170.8 | **171.2** |
| clearances_per_10min | 4.33 | 3.78 | **4.06** |
| completion.ground_pct | 90.62 | 89.48 | **90.05** |
| completion.lofted_pct | 36.84 | 31.24 | **34.04** |
| completion.switch_pct | 0 | 38.89 | **19.44** |
| completion.through_pct | 87.53 | 90.27 | **88.90** |
| completion_pct | 76.71 | 75.87 | **76.29** |
| forward_share_pct | 60.25 | 61.61 | **60.93** |
| ground_share_pct | 44.18 | 43.21 | **43.70** |
| intercepted_pct | 18.98 | 20.48 | **19.73** |
| lofted_share_pct | 24.08 | 23.87 | **23.98** |
| mean_length_m | 16.41 | 15.97 | **16.19** |
| restart_passes_per_10min | 5.89 | 6.78 | **6.33** |
| switch_share_pct | 0.39 | 0.52 | **0.46** |
| through_share_pct | 31.73 | 32.92 | **32.32** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 25.78 | 26.33 | **26.05** |
| interceptions_per_10min | 34.89 | 32.55 | **33.72** |
| tackle_attempts_per_10min | 22.33 | 20.89 | **21.61** |
| tackle_success_pct | 59.29 | 66.35 | **62.82** |
| tackles_won_per_10min | 13.33 | 14.11 | **13.72** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.37 | 0.39 | **0.38** |
| closing_down_median_s | 0.05 | 0.02 | **0.04** |
| closing_down_unpressed_pct | 56.22 | 56.84 | **56.53** |
| pressure_share_pct | 27.71 | 23.35 | **25.53** |
| receptions_per_10min | 183.8 | 185.9 | **184.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 2.90 | 1.39 | **2.15** |
| goals_within_10s_per_10min | 0.33 | 0.11 | **0.22** |
| high_turnovers_won_per_10min | 10.67 | 11.44 | **11.06** |
| shot_pct_of_high_turnovers | 12.99 | 9.14 | **11.06** |
| shots_within_10s_per_10min | 1.67 | 0.89 | **1.28** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.78 | 1.22 | **1** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.56 | 1.56 | **1.56** |
| fouls.challenge_per_10min | 0.78 | 0.89 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.22 | **0.11** |
| fouls.impeding_per_10min | 0.78 | 0.44 | **0.61** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.56 | 1.56 | **1.56** |
| fouls_per_yellow | 2 | 2 | **2** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.22 | 0 | **0.11** |
| penalties_conceded | 0 | 0.22 | **0.11** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.33 | 0.11 | **0.22** |
| yellow_cards_per_10min | 0.33 | 0.11 | **0.22** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 17.67 | 20.44 | **19.05** |
| controlled_player_episodes_per_10min | 115.3 | 115.9 | **115.6** |
| episodes_per_10min | 160.0 | 160.0 | **160.0** |
| initiated_per_10min | 81.88 | 78.11 | **80.00** |
| off_ball_episodes_per_10min | 121.9 | 121.9 | **121.9** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 97.22 | 52.78 | **75** |
| catches | 1.44 | 0.67 | **1.06** |
| claims_non_save | 0 | 0.33 | **0.17** |
| dive.count | 1.44 | 1.44 | **1.44** |
| dive.down_max_ticks | 34.56 | 38.33 | **36.44** |
| dive.down_mean_ticks | 46.31 | 37.17 | **41.74** |
| dive.duration_max_ticks | 53.56 | 55.89 | **54.72** |
| dive.duration_mean_ticks | 71.61 | 53.81 | **62.71** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.44 | 0.11 | **0.28** |
| dive.in_goal_scored_pct | 0 | 3.70 | **1.85** |
| dive.live_ball_down.airborne_ticks_per_10min | 18.55 | 23.67 | **21.11** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 18.55 | 24.22 | **21.39** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 0 | 2.78 | **1.39** |
| dive.live_ball_down_ticks | 18.56 | 27 | **22.78** |
| dive.live_ball_down_ticks_per_10min | 18.55 | 27.00 | **22.77** |
| dive.per_10min | 1.44 | 1.44 | **1.44** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 140.6 | 102.5 | **121.6** |
| excursion_mean_s | 0.81 | 0.92 | **0.87** |
| excursions_gt1s_per_10min | 1.11 | 1.22 | **1.17** |
| gathers | 1.44 | 1 | **1.22** |
| goals_conceded | 0.44 | 0.67 | **0.56** |
| goals_conceded_gk_gt3m_off_line | 0.22 | 0.33 | **0.28** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.33 | 1.19 | **1.26** |
| hands.hold_mean_s | 1.37 | 1.77 | **1.57** |
| hands.holds | 1.44 | 0.89 | **1.17** |
| line_dist_at_conceded_shot_mean_m | 0.96 | 1.67 | **1.31** |
| line_dist_max_m | 7.63 | 7.62 | **7.63** |
| line_dist_mean_m | 4.56 | 4.58 | **4.57** |
| parries | 0.11 | 0.56 | **0.33** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.55 | 0.52 | **0.53** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 4 | 3.67 | **3.83** |
| rush_per_10min | 4.00 | 3.67 | **3.83** |
| saves | 1.56 | 1.22 | **1.39** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.19 | 20.08 | **19.64** |
| attacking.anchor_dist_m.forward | 23.61 | 23.15 | **23.38** |
| attacking.anchor_dist_m.goalkeeper | 2.22 | 2.25 | **2.24** |
| attacking.anchor_dist_m.midfielder | 17.12 | 16.22 | **16.67** |
| attacking.anchor_dist_shape_m.defender | 16.05 | 15.77 | **15.91** |
| attacking.anchor_dist_shape_m.forward | 17.76 | 18.47 | **18.11** |
| attacking.anchor_dist_shape_m.midfielder | 11.28 | 10.19 | **10.73** |
| attacking.bbox_area_m2 | 1794.4 | 1778.8 | **1786.6** |
| attacking.bbox_depth_m | 39.93 | 38.56 | **39.25** |
| attacking.bbox_width_m | 43.81 | 44.76 | **44.28** |
| attacking.length_m | 39.93 | 38.56 | **39.25** |
| attacking.nearest_mate_mean_m | 11.91 | 11.71 | **11.81** |
| attacking.nearest_mate_p10_m | 6.01 | 5.69 | **5.85** |
| attacking.pct_of_open_play | 50.51 | 49.49 | **50** |
| attacking.stretch_m | 18.74 | 18.63 | **18.68** |
| attacking.width_m | 43.81 | 44.76 | **44.28** |
| defending.anchor_dist_m.defender | 17.78 | 18.59 | **18.19** |
| defending.anchor_dist_m.forward | 26.28 | 25.32 | **25.80** |
| defending.anchor_dist_m.goalkeeper | 2.48 | 2.48 | **2.48** |
| defending.anchor_dist_m.midfielder | 17.21 | 16.65 | **16.93** |
| defending.anchor_dist_shape_m.defender | 16.78 | 16.26 | **16.52** |
| defending.anchor_dist_shape_m.forward | 19.09 | 19.11 | **19.10** |
| defending.anchor_dist_shape_m.midfielder | 10.94 | 10.07 | **10.50** |
| defending.bbox_area_m2 | 1415.7 | 1368.3 | **1392.0** |
| defending.bbox_depth_m | 36.11 | 34.87 | **35.49** |
| defending.bbox_width_m | 37.73 | 37.52 | **37.63** |
| defending.length_m | 36.11 | 34.87 | **35.49** |
| defending.line_x_std_m | 5.28 | 4.79 | **5.03** |
| defending.line_x_variance_m2 | 50.43 | 42.42 | **46.42** |
| defending.nearest_mate_mean_m | 10.55 | 10.35 | **10.45** |
| defending.nearest_mate_p10_m | 5.71 | 5.56 | **5.64** |
| defending.pct_of_open_play | 49.49 | 50.51 | **50** |
| defending.pct_outfield_behind_ball | 70.12 | 71.55 | **70.84** |
| defending.stretch_m | 16.43 | 16.06 | **16.25** |
| defending.swarm2_pct | 3.24 | 2.10 | **2.67** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.73 | 37.52 | **37.63** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 28.33 | 30.67 | **29.50** |
| counterpress_pct | 57.43 | 58.26 | **57.84** |
| forward_recovery_speed_mps_0_5s | 6.86 | 7.07 | **6.96** |
| forward_sprint_share_0_5s | 65.28 | 68.29 | **66.78** |
| forward_sprint_share_0_5s_7mps | 56.27 | 59.39 | **57.83** |
| forwards_staying_high_mean | 1.67 | 1.61 | **1.64** |
| in_shape_at_turnover_pct | 59.24 | 60.04 | **59.64** |
| mid_recovery_speed_mps_0_5s | 6.15 | 6.31 | **6.23** |
| mid_sprint_share_0_5s | 55.13 | 57.26 | **56.20** |
| mid_sprint_share_0_5s_7mps | 43.47 | 46.10 | **44.79** |
| outfield_stamina_end_permille | 882.6 | 881.0 | **881.8** |
| pct_outfield_behind_ball_at_3s | 71.71 | 74.70 | **73.20** |
| pct_outfield_behind_ball_at_6s | 73.69 | 74.24 | **73.97** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 10.94 | 15.74 | **13.34** |
| time_to_shape_s | 0.92 | 0.95 | **0.93** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 19.67 | 21.80 | **20.74** |
| time_to_shape_static_s | 0.77 | 0.88 | **0.82** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 16.50 | 16.84 | **16.67** |
| cluster_pct | 5.76 | 6.68 | **6.22** |
| depth_m | 38.93 | 37.86 | **38.40** |
| forward_options_mean | 0.56 | 0.51 | **0.54** |
| nearest_option_dist_m | 13.04 | 12.95 | **13.00** |
| open_options_mean | 3.47 | 3.26 | **3.37** |
| open_options_p10 | 0.11 | 0 | **0.06** |
| pass_target_open_pct | 69.77 | 68.38 | **69.08** |
| passes_completed_tracked | 131.4 | 129.9 | **130.7** |
| release_pass_completed_pct | 32.96 | 35.07 | **34.01** |
| releases_per_10min | 4.56 | 5.78 | **5.17** |
| run_abandon_per_10min | 0 | 0.11 | **0.06** |
| runs_in_behind_per_10min | 0.78 | 0.78 | **0.78** |
| ticks_with_le1_option_pct | 22.05 | 27.45 | **24.75** |
| width_m | 43.46 | 44.45 | **43.95** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.37 | 10.30 | **10.34** |
| accel_gt10_pct | 36.83 | 36.58 | **36.70** |
| accel_mean_mps2 | 10.34 | 10.28 | **10.31** |
| class_time_pct.0 | 6.45 | 6.43 | **6.44** |
| class_time_pct.1 | 3.18 | 3.14 | **3.16** |
| class_time_pct.2 | 70.50 | 71.93 | **71.22** |
| class_time_pct.3 | 19.87 | 18.49 | **19.18** |
| dspeed_max_mps_per_tick | 6.69 | 6.65 | **6.67** |
| heading_change_p95_deg_per_tick_gt3mps | 3.81 | 3.83 | **3.82** |
| heading_change_pct.0_10 | 98.61 | 98.63 | **98.62** |
| heading_change_pct.10_45 | 1.39 | 1.36 | **1.37** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.77 | 6.74 | **6.76** |
| lateral_accel_mean_mps2 | 6.24 | 6.30 | **6.27** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 98.50 | 99.72 | **99.11** |
| side_flips_by_class.0_share_pct | 37.75 | 38.72 | **38.24** |
| side_flips_by_class.1_per_player_min | 36.33 | 35.22 | **35.78** |
| side_flips_by_class.1_share_pct | 6.91 | 6.67 | **6.79** |
| side_flips_by_class.2_per_player_min | 10.63 | 10.23 | **10.43** |
| side_flips_by_class.2_share_pct | 44.51 | 44.44 | **44.47** |
| side_flips_by_class.3_per_player_min | 9.19 | 9.12 | **9.15** |
| side_flips_by_class.3_share_pct | 10.83 | 10.16 | **10.50** |
| side_flips_cause.desired_per_player_min | 6.37 | 6.52 | **6.45** |
| side_flips_cause.filter_per_player_min | 8.67 | 8.40 | **8.54** |
| side_flips_cause.limiter_per_player_min | 0.97 | 0.86 | **0.92** |
| side_flips_cause.sampler_per_player_min | 0.82 | 0.78 | **0.80** |
| side_flips_per_player_min | 16.84 | 16.56 | **16.70** |
| side_flips_schmitt_per_player_min | 36.34 | 36.07 | **36.20** |
| side_flips_speed_ge3_per_player_min | 18.61 | 18.25 | **18.43** |
| side_flips_speed_lt3_per_player_min | 10.99 | 10.69 | **10.84** |
| speed_oscillation_pct | 3.70 | 3.70 | **3.70** |
| turn_rate_mean_deg_per_s | 81.80 | 81.35 | **81.58** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.05 | 0.05 | **0.05** |
| any.depth_mean_m | 0.03 | 0.03 | **0.03** |
| any.events_per_min | 0.07 | 0.07 | **0.07** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.07 | 0.07 | **0.07** |
| any.ticks_per_min | 0.09 | 0.09 | **0.09** |
| correction_vel_corrected_p50_mps | 0.34 | 0.34 | **0.34** |
| correction_vel_corrected_p99_mps | 11.78 | 11.74 | **11.76** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 13.12 | 12.81 | **12.96** |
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
| teammate.depth_max_m | 0.05 | 0.00 | **0.02** |
| teammate.depth_mean_m | 0.03 | 0.00 | **0.01** |
| teammate.events_per_min | 0.06 | 0.01 | **0.03** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.07 | 0 | **0.03** |
| teammate.ticks_per_min | 0.08 | 0.01 | **0.04** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 1 | 1 | **1** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 4.89 | 4.89 | **4.89** |
| depth.mean_cm | 8.13 | 8.13 | **8.13** |
| depth.onset_closing_speed_mean_mps | 0.83 | 0.83 | **0.83** |
| depth.onset_closing_speed_shallow_mean_mps | 0.83 | 0.83 | **0.83** |
| depth.restart_onset_episodes_per_10min | 0.56 | 0.56 | **0.56** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.56 | 0.56 | **0.56** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 39.42 | 40.47 | **39.95** |
| dual_chaser_pct_of_loose | 15.91 | 15.83 | **15.87** |
| dual_chaser_ticks_per_min | 378.2 | 376.1 | **377.1** |
| engagers3_pct_of_carrier_ticks | 0.17 | 0.07 | **0.12** |
| engagers3_ticks_per_min | 1.03 | 0.48 | **0.76** |
| mark_steal_per_defender_min | 0.19 | 0.22 | **0.20** |
| max_simultaneous_chasers | 4.22 | 4.11 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 24.33 | 25.11 | **24.72** |
| headers_clear | 0.67 | 1.44 | **1.06** |
| headers_pass | 21.89 | 22.33 | **22.11** |
| headers_shot | 1.78 | 1.33 | **1.56** |
| jumps_gk | 1.67 | 1.56 | **1.61** |
| jumps_outfield | 57.56 | 57 | **57.28** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.25 | 35.49 | 31-46 |
| width_m | 44.28 | 37.63 | 35-48 |
| stretch_m | 18.68 (outside) | 16.25 (outside) | 7-16 |
| nearest_mate_mean_m | 11.81 | 10.45 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.85 | 5.64 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 legendary vs legendary (10 min x 9 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 9 --seed-base 4 --minutes 10 --home-difficulty legendary --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `99b03e155ad6389e` | |
| 5 | `41871ca0c01103c3` | |
| 6 | `67699cae3689d6bc` | |
| 7 | `377119385648e5c5` | |
| 8 | `e9fd838ebb421e1e` | |
| 9 | `3dc8368e7f41375d` | |
| 10 | `dcdbd361f81891f7` | |
| 11 | `31cd43c9b426276d` | |
| 12 | `52ab8c5ebcf6355a` | |

Match meta (mean over seeds): goals_total = 0.89, open_play_minutes = 10, open_play_pct_of_ticks = 97.43, shots_total = 6.67, ticks_simulated = 36951.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 2.56 | 2.78 | **2.67** |
| goals | 0.56 | 0.33 | **0.44** |
| offsides | 0.22 | 0.33 | **0.28** |
| passes_completed_pct | 80.52 | 80.38 | **80.45** |
| possession_pct | 49.44 | 50.56 | **50** |
| shots | 3.78 | 2.89 | **3.33** |
| shots_on_target | 1.78 | 1.78 | **1.78** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 3.78 | 2.89 | **3.33** |
| goals_per_shot | 0.18 | 0.07 | **0.13** |
| mean_distance_m | 13.69 | 11.77 | **12.73** |
| outside_box_pct | 10 | 20.37 | **15.19** |
| penalties | 0.11 | 0.11 | **0.11** |
| per_10min | 3.78 | 2.89 | **3.33** |
| sot_pct | 52.96 | 59.79 | **56.38** |
| xg | 0.65 | 0.71 | **0.68** |
| xg_per_10min | 0.65 | 0.71 | **0.68** |
| xg_per_shot | 0.20 | 0.24 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 181.7 | 186.6 | **184.1** |
| clearances_per_10min | 3.89 | 3.11 | **3.50** |
| completion.ground_pct | 91.30 | 89.88 | **90.59** |
| completion.lofted_pct | 33.18 | 29.02 | **31.10** |
| completion.switch_pct | 28.57 | 37.50 | **33.04** |
| completion.through_pct | 90.11 | 93.24 | **91.68** |
| completion_pct | 76.52 | 76.97 | **76.75** |
| forward_share_pct | 58.62 | 60.07 | **59.35** |
| ground_share_pct | 42.59 | 44.14 | **43.36** |
| intercepted_pct | 19.01 | 18.50 | **18.76** |
| lofted_share_pct | 24.68 | 22.95 | **23.82** |
| mean_length_m | 15.84 | 15.72 | **15.78** |
| restart_passes_per_10min | 8.22 | 8 | **8.11** |
| switch_share_pct | 0.71 | 0.55 | **0.63** |
| through_share_pct | 32.72 | 32.92 | **32.82** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 25.11 | 26.22 | **25.67** |
| interceptions_per_10min | 34.33 | 34.56 | **34.44** |
| tackle_attempts_per_10min | 26.11 | 25.67 | **25.89** |
| tackle_success_pct | 69.76 | 69.62 | **69.69** |
| tackles_won_per_10min | 17.78 | 17.89 | **17.83** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.28 | 0.26 | **0.27** |
| closing_down_median_s | 0.04 | 0.03 | **0.03** |
| closing_down_unpressed_pct | 57.61 | 55.39 | **56.50** |
| pressure_share_pct | 25.60 | 27.66 | **26.63** |
| receptions_per_10min | 203 | 197.7 | **200.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 1.90 | 1.11 | **1.51** |
| goals_within_10s_per_10min | 0.22 | 0.11 | **0.17** |
| high_turnovers_won_per_10min | 12 | 11.67 | **11.83** |
| shot_pct_of_high_turnovers | 13.06 | 10.04 | **11.55** |
| shots_within_10s_per_10min | 1.44 | 1.11 | **1.28** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.78 | 1.89 | **1.83** |
| blue_cards | 0 | 0 | **0** |
| fouls | 2.56 | 2.78 | **2.67** |
| fouls.challenge_per_10min | 1.44 | 1.78 | **1.61** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.22 | 0.44 | **0.33** |
| fouls.impeding_per_10min | 0.89 | 0.56 | **0.72** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 2.56 | 2.78 | **2.67** |
| fouls_per_yellow | 3 | 2.88 | **2.94** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.11 | 0.11 | **0.11** |
| penalties_conceded | 0.11 | 0.11 | **0.11** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.22 | 0.67 | **0.44** |
| yellow_cards_per_10min | 0.22 | 0.67 | **0.44** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 17.22 | 17.22 | **17.22** |
| controlled_player_episodes_per_10min | 104.4 | 106.4 | **105.4** |
| episodes_per_10min | 151 | 151 | **151** |
| initiated_per_10min | 73.89 | 77.11 | **75.50** |
| off_ball_episodes_per_10min | 116.6 | 116.6 | **116.6** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 13.10 | 50 | **31.55** |
| catches | 0.33 | 0.78 | **0.56** |
| claims_non_save | 0.33 | 0.67 | **0.50** |
| dive.count | 2.11 | 1.89 | **2** |
| dive.down_max_ticks | 30.89 | 38.56 | **34.72** |
| dive.down_mean_ticks | 22.84 | 28.92 | **25.88** |
| dive.duration_max_ticks | 55.22 | 58.67 | **56.94** |
| dive.duration_mean_ticks | 40.34 | 45.06 | **42.70** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.22 | 0.44 | **0.33** |
| dive.in_goal_scored_pct | 2.22 | 19.44 | **10.83** |
| dive.live_ball_down.airborne_ticks_per_10min | 33.78 | 20.78 | **27.28** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 36.22 | 23 | **29.61** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 3.44 | 3.56 | **3.50** |
| dive.live_ball_down_ticks | 39.67 | 26.56 | **33.11** |
| dive.live_ball_down_ticks_per_10min | 39.67 | 26.56 | **33.11** |
| dive.per_10min | 2.11 | 1.89 | **2** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 74.40 | 86.71 | **80.55** |
| excursion_mean_s | 0.66 | 0.91 | **0.79** |
| excursions_gt1s_per_10min | 1 | 1.44 | **1.22** |
| gathers | 0.67 | 1.44 | **1.06** |
| goals_conceded | 0.33 | 0.56 | **0.44** |
| goals_conceded_gk_gt3m_off_line | 0.11 | 0.22 | **0.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.49 | 0.84 | **0.67** |
| hands.hold_mean_s | 1.04 | 0.87 | **0.95** |
| hands.holds | 0.56 | 1.11 | **0.83** |
| line_dist_at_conceded_shot_mean_m | 0.89 | 1.45 | **1.17** |
| line_dist_max_m | 7.28 | 8.03 | **7.65** |
| line_dist_mean_m | 4.58 | 4.62 | **4.60** |
| parries | 1.22 | 0.44 | **0.83** |
| parry_central_rest_pct | 4.76 | 0 | **2.38** |
| pct_outside_6yd | 0.54 | 0.49 | **0.51** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 4 | 3.11 | **3.56** |
| rush_per_10min | 4 | 3.11 | **3.56** |
| saves | 1.56 | 1.33 | **1.44** |
| tips_over | 0 | 0.11 | **0.06** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.42 | 19.74 | **18.58** |
| attacking.anchor_dist_m.forward | 23.29 | 21.32 | **22.31** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.25 | **2.25** |
| attacking.anchor_dist_m.midfielder | 15.43 | 16.15 | **15.79** |
| attacking.anchor_dist_shape_m.defender | 15.01 | 15.93 | **15.47** |
| attacking.anchor_dist_shape_m.forward | 18.15 | 17.30 | **17.73** |
| attacking.anchor_dist_shape_m.midfielder | 9.98 | 11.22 | **10.60** |
| attacking.bbox_area_m2 | 1739.5 | 1792.8 | **1766.2** |
| attacking.bbox_depth_m | 39.26 | 38.93 | **39.10** |
| attacking.bbox_width_m | 43.20 | 44.74 | **43.97** |
| attacking.length_m | 39.26 | 38.93 | **39.10** |
| attacking.nearest_mate_mean_m | 11.64 | 11.80 | **11.72** |
| attacking.nearest_mate_p10_m | 5.72 | 5.84 | **5.78** |
| attacking.pct_of_open_play | 49.77 | 50.23 | **50** |
| attacking.stretch_m | 18.47 | 18.71 | **18.59** |
| attacking.width_m | 43.20 | 44.74 | **43.97** |
| defending.anchor_dist_m.defender | 16.23 | 18.67 | **17.45** |
| defending.anchor_dist_m.forward | 25.29 | 23.72 | **24.50** |
| defending.anchor_dist_m.goalkeeper | 2.53 | 2.50 | **2.51** |
| defending.anchor_dist_m.midfielder | 15.26 | 16.25 | **15.76** |
| defending.anchor_dist_shape_m.defender | 15.67 | 16.53 | **16.10** |
| defending.anchor_dist_shape_m.forward | 19.18 | 18.57 | **18.87** |
| defending.anchor_dist_shape_m.midfielder | 9.89 | 11.07 | **10.48** |
| defending.bbox_area_m2 | 1389.5 | 1401.0 | **1395.3** |
| defending.bbox_depth_m | 35.74 | 35.15 | **35.44** |
| defending.bbox_width_m | 37.53 | 38.19 | **37.86** |
| defending.length_m | 35.74 | 35.15 | **35.44** |
| defending.line_x_std_m | 5.16 | 5.30 | **5.23** |
| defending.line_x_variance_m2 | 46.58 | 47.65 | **47.12** |
| defending.nearest_mate_mean_m | 10.38 | 10.33 | **10.35** |
| defending.nearest_mate_p10_m | 5.44 | 5.41 | **5.43** |
| defending.pct_of_open_play | 50.23 | 49.77 | **50** |
| defending.pct_outfield_behind_ball | 71.51 | 70.61 | **71.06** |
| defending.stretch_m | 16.32 | 16.30 | **16.31** |
| defending.swarm2_pct | 2.70 | 3.21 | **2.96** |
| defending.swarm3_pct | 0 | 0.01 | **0.00** |
| defending.width_m | 37.53 | 38.19 | **37.86** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 32.22 | 31.67 | **31.94** |
| counterpress_pct | 59.93 | 60.66 | **60.29** |
| forward_recovery_speed_mps_0_5s | 6.80 | 6.93 | **6.87** |
| forward_sprint_share_0_5s | 63.74 | 65.61 | **64.68** |
| forward_sprint_share_0_5s_7mps | 54.81 | 56.81 | **55.81** |
| forwards_staying_high_mean | 1.52 | 1.60 | **1.56** |
| in_shape_at_turnover_pct | 58.17 | 57.79 | **57.98** |
| mid_recovery_speed_mps_0_5s | 6.16 | 6.27 | **6.22** |
| mid_sprint_share_0_5s | 55.70 | 56.74 | **56.22** |
| mid_sprint_share_0_5s_7mps | 43.54 | 44.81 | **44.18** |
| outfield_stamina_end_permille | 880.0 | 880.4 | **880.2** |
| pct_outfield_behind_ball_at_3s | 73.73 | 72.08 | **72.90** |
| pct_outfield_behind_ball_at_6s | 73.42 | 74.33 | **73.88** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 12.07 | 15.44 | **13.75** |
| time_to_shape_s | 0.88 | 0.93 | **0.91** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 20.25 | 22.14 | **21.19** |
| time_to_shape_static_s | 0.71 | 0.69 | **0.70** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 15.43 | 15.70 | **15.56** |
| cluster_pct | 6.28 | 6.07 | **6.17** |
| depth_m | 38.67 | 37.97 | **38.32** |
| forward_options_mean | 0.53 | 0.56 | **0.55** |
| nearest_option_dist_m | 12.88 | 12.88 | **12.88** |
| open_options_mean | 3.27 | 3.31 | **3.29** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 71.64 | 71.40 | **71.52** |
| passes_completed_tracked | 139.2 | 144.1 | **141.7** |
| release_pass_completed_pct | 34.85 | 36.68 | **35.77** |
| releases_per_10min | 4.44 | 5.44 | **4.94** |
| run_abandon_per_10min | 0.11 | 0 | **0.06** |
| runs_in_behind_per_10min | 0.56 | 0.78 | **0.67** |
| ticks_with_le1_option_pct | 28.09 | 26.57 | **27.33** |
| width_m | 42.63 | 44.16 | **43.39** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.76 | 10.65 | **10.71** |
| accel_gt10_pct | 38.48 | 37.89 | **38.19** |
| accel_mean_mps2 | 10.72 | 10.61 | **10.67** |
| class_time_pct.0 | 6.37 | 6.52 | **6.45** |
| class_time_pct.1 | 3.56 | 3.35 | **3.45** |
| class_time_pct.2 | 70.36 | 70.89 | **70.62** |
| class_time_pct.3 | 19.71 | 19.24 | **19.47** |
| dspeed_max_mps_per_tick | 6.65 | 6.66 | **6.66** |
| heading_change_p95_deg_per_tick_gt3mps | 3.90 | 3.86 | **3.88** |
| heading_change_pct.0_10 | 98.55 | 98.61 | **98.58** |
| heading_change_pct.10_45 | 1.44 | 1.38 | **1.41** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 7.01 | 6.97 | **6.99** |
| lateral_accel_mean_mps2 | 6.52 | 6.46 | **6.49** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 102.2 | 102.3 | **102.2** |
| side_flips_by_class.0_share_pct | 37.30 | 37.93 | **37.61** |
| side_flips_by_class.1_per_player_min | 37.62 | 40.37 | **39.00** |
| side_flips_by_class.1_share_pct | 7.67 | 7.65 | **7.66** |
| side_flips_by_class.2_per_player_min | 10.86 | 10.94 | **10.90** |
| side_flips_by_class.2_share_pct | 43.78 | 44.11 | **43.95** |
| side_flips_by_class.3_per_player_min | 9.97 | 9.45 | **9.71** |
| side_flips_by_class.3_share_pct | 11.25 | 10.30 | **10.77** |
| side_flips_cause.desired_per_player_min | 6.69 | 6.84 | **6.76** |
| side_flips_cause.filter_per_player_min | 9.05 | 8.98 | **9.01** |
| side_flips_cause.limiter_per_player_min | 0.82 | 0.88 | **0.85** |
| side_flips_cause.sampler_per_player_min | 0.89 | 0.89 | **0.89** |
| side_flips_per_player_min | 17.46 | 17.59 | **17.52** |
| side_flips_schmitt_per_player_min | 37.71 | 37.11 | **37.41** |
| side_flips_speed_ge3_per_player_min | 19.39 | 19.52 | **19.46** |
| side_flips_speed_lt3_per_player_min | 11.04 | 10.97 | **11.01** |
| speed_oscillation_pct | 3.66 | 3.71 | **3.69** |
| turn_rate_mean_deg_per_s | 85.01 | 83.17 | **84.09** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.17 | 0.17 | **0.17** |
| any.depth_mean_m | 0.09 | 0.09 | **0.09** |
| any.events_per_min | 0.24 | 0.24 | **0.24** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.36 | 0.36 | **0.36** |
| any.ticks_per_min | 0.40 | 0.40 | **0.40** |
| correction_vel_corrected_p50_mps | 0.33 | 0.33 | **0.33** |
| correction_vel_corrected_p99_mps | 12.44 | 12.23 | **12.34** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 13.20 | 13.13 | **13.17** |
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
| teammate.depth_max_m | 0.12 | 0.08 | **0.10** |
| teammate.depth_mean_m | 0.06 | 0.04 | **0.05** |
| teammate.events_per_min | 0.13 | 0.11 | **0.12** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.18 | 0.18 | **0.18** |
| teammate.ticks_per_min | 0.20 | 0.20 | **0.20** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 17.31 | 17.31 | **17.31** |
| depth.mean_cm | 10.97 | 10.97 | **10.97** |
| depth.restart_onset_episodes_per_10min | 2.44 | 2.44 | **2.44** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 2 | 2 | **2** |
| depth.ticks_gt5cm_per_10min | 3.11 | 3.11 | **3.11** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 38.94 | 40.85 | **39.89** |
| dual_chaser_pct_of_loose | 16.25 | 16.58 | **16.42** |
| dual_chaser_ticks_per_min | 400.7 | 409.3 | **405.0** |
| engagers3_pct_of_carrier_ticks | 0.05 | 0.11 | **0.08** |
| engagers3_ticks_per_min | 0.33 | 0.63 | **0.48** |
| mark_steal_per_defender_min | 0.15 | 0.17 | **0.16** |
| max_simultaneous_chasers | 4.22 | 4.11 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 26.22 | 23 | **24.61** |
| headers_clear | 0.78 | 0.22 | **0.50** |
| headers_pass | 23.67 | 21.67 | **22.67** |
| headers_shot | 1.78 | 1.11 | **1.44** |
| jumps_gk | 1.89 | 1.56 | **1.72** |
| jumps_outfield | 56.22 | 53.78 | **55** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.10 | 35.44 | 31-46 |
| width_m | 43.97 | 37.86 | 35-48 |
| stretch_m | 18.59 (outside) | 16.31 (outside) | 7-16 |
| nearest_mate_mean_m | 11.72 | 10.35 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.78 | 5.43 | none published (in-possession mean near 9-10 m, estimate) |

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

