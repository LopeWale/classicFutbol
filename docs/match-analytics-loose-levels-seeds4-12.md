# Match analytics

Preset: `levels`

## Level distinctness: 11v11 CPU vs CPU, same level both sides (10 min x 9 seeds from 4)

No two levels play an identical match.

Distinguishable signature metrics (|legendary - amateur| >= 2 standard errors of the seed-to-seed noise): **17 of 24**.

Adjacent levels, signature metrics that differ by >= 2 standard errors of the two levels' seed noise: amateur -> semi_pro: **13**, semi_pro -> professional: **5**, professional -> world_class: **11**, world_class -> legendary: **3**.

| metric | amateur | semi_pro | professional | world_class | legendary | trend | top - bottom | seed SD | z | distinct | adjacent-step z |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|---|
| def.tackle_attempts_per_10min | 5.55 | 16.28 | 16.33 | 23.88 | 27.44 | increasing | +21.89 | 3.08 | +15.1 | **yes** | **+9.8** / +0.1 / **+4.5** / +1.9 |
| def.tackles_won_per_10min | 4.78 | 9.22 | 9.33 | 15.83 | 17.28 | increasing | +12.50 | 2.22 | +12.0 | **yes** | **+4.6** / +0.1 / **+5.8** / +1.2 |
| def.interceptions_per_10min | 26.31 | 27.72 | 32.94 | 31.04 | 31.78 | non-monotone | +5.47 | 2.11 | +5.5 | **yes** | +1.2 / **+5.2** / **-2.3** / +0.9 |
| press.closing_down_mean_s | 0.39 | 0.36 | 0.39 | 0.32 | 0.30 | non-monotone | -0.09 | 0.05 | -3.8 | **yes** | -1.1 / +1.1 / **-2.7** / -1.2 |
| press.closing_down_median_s | 0.11 | 0.03 | 0.05 | 0.02 | 0.03 | non-monotone | -0.08 | 0.04 | -3.7 | **yes** | **-2.8** / +1.9 / -2.0 / +0.8 |
| press.closing_down_unpressed_pct | 50.29 | 50.12 | 52.67 | 54.88 | 56.84 | non-monotone | +6.54 | 3.26 | +4.3 | **yes** | -0.1 / +1.6 / +1.5 / +1.5 |
| press.pressure_share_pct | 34.91 | 32.39 | 27.21 | 28.21 | 27.57 | non-monotone | -7.34 | 2.89 | -5.4 | **yes** | -1.5 / **-5.1** / +1.0 / -0.6 |
| pass.attempts_per_10min | 140.2 | 145.1 | 157.3 | 167.3 | 181.8 | increasing | +41.62 | 7.74 | +11.4 | **yes** | +1.3 / **+2.7** / **+2.4** / **+4.5** |
| pass.through_share_pct | 22.17 | 36.44 | 36.00 | 32.77 | 33.57 | non-monotone | +11.40 | 3.13 | +7.7 | **yes** | **+9.8** / -0.3 / **-2.1** / +0.6 |
| pass.lofted_share_pct | 16.74 | 23.48 | 27.95 | 23.99 | 23.41 | non-monotone | +6.67 | 2.13 | +6.6 | **yes** | **+6.9** / **+3.9** / **-3.7** / -0.6 |
| pass.switch_share_pct | 0.19 | 0.39 | 0.32 | 0.46 | 0.46 | non-monotone | +0.27 | 0.32 | +1.8 | no | +1.3 / -0.5 / +0.9 / -0.0 |
| pass.forward_share_pct | 67.90 | 66.31 | 63.37 | 59.95 | 58.71 | decreasing | -9.19 | 2.49 | -7.8 | **yes** | -1.2 / **-3.1** / **-3.4** / -1.2 |
| pass.mean_length_m | 15.41 | 16.02 | 16.18 | 16.09 | 15.69 | non-monotone | +0.28 | 0.39 | +1.5 | no | **+3.4** / +0.8 / -0.5 / **-2.5** |
| pass.completion_pct | 78.17 | 77.19 | 76.03 | 77.02 | 77.91 | non-monotone | -0.26 | 1.48 | -0.4 | no | -1.1 / -1.6 / +1.8 / +1.9 |
| shot.per_10min | 6.66 | 5.61 | 6.06 | 4.33 | 3.17 | non-monotone | -3.50 | 1.43 | -5.2 | **yes** | -1.5 / +0.6 / **-2.5** / **-2.0** |
| shot.sot_pct | 28.02 | 52.41 | 54.49 | 59.87 | 55.17 | non-monotone | +27.16 | 15.65 | +3.7 | **yes** | **+3.4** / +0.4 / +0.7 / -0.5 |
| shot.xg_per_shot | 0.16 | 0.30 | 0.28 | 0.25 | 0.22 | non-monotone | +0.06 | 0.08 | +1.5 | no | **+3.7** / -0.8 / -1.1 / -0.6 |
| shot.goals_per_shot | 0.12 | 0.38 | 0.31 | 0.29 | 0.26 | non-monotone | +0.14 | 0.17 | +1.8 | no | **+4.0** / -1.3 / -0.3 / -0.3 |
| punish.high_turnovers_won_per_10min | 9.00 | 8.72 | 9.50 | 10.50 | 10.33 | non-monotone | +1.34 | 2.13 | +1.3 | no | -0.2 / +1.1 / +1.2 / -0.2 |
| punish.shot_pct_of_high_turnovers | 28.96 | 17.43 | 21.43 | 12.94 | 13.94 | non-monotone | -15.02 | 7.73 | -4.1 | **yes** | **-2.8** / +1.1 / **-2.2** / +0.3 |
| trans.counterpress_pct | 46.44 | 49.83 | 55.70 | 59.07 | 58.55 | non-monotone | +12.11 | 7.35 | +3.5 | **yes** | +0.9 / +1.7 / +1.0 / -0.2 |
| ref.fouls_per_10min | 0.78 | 1.44 | 1.28 | 1.50 | 1.61 | non-monotone | +0.83 | 0.65 | +2.7 | **yes** | **+2.1** / -0.6 / +0.7 / +0.3 |
| contact.episodes_per_10min | 112.6 | 131.1 | 131.2 | 150.5 | 149.8 | non-monotone | +37.20 | 12.59 | +6.3 | **yes** | **+3.1** / +0.0 / **+3.2** / -0.1 |
| match.goals | 0.67 | 1.83 | 1.89 | 1.28 | 0.83 | non-monotone | +0.17 | 0.64 | +0.6 | no | **+4.2** / +0.2 / -1.9 / -1.3 |

## Level distinctness: 5v5 CPU vs CPU, same level both sides (10 min x 9 seeds from 4)

No two levels play an identical match.

Distinguishable signature metrics (|legendary - amateur| >= 2 standard errors of the seed-to-seed noise): **19 of 24**.

Adjacent levels, signature metrics that differ by >= 2 standard errors of the two levels' seed noise: amateur -> semi_pro: **13**, semi_pro -> professional: **10**, professional -> world_class: **13**, world_class -> legendary: **4**.

| metric | amateur | semi_pro | professional | world_class | legendary | trend | top - bottom | seed SD | z | distinct | adjacent-step z |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|---|
| def.tackle_attempts_per_10min | 6.77 | 20.92 | 29.82 | 38 | 41.91 | increasing | +35.14 | 3.84 | +19.4 | **yes** | **+10.0** / **+5.0** / **+4.6** / +1.8 |
| def.tackles_won_per_10min | 5.72 | 12.21 | 17.77 | 24.72 | 27.87 | increasing | +22.15 | 3.08 | +15.3 | **yes** | **+5.2** / **+3.5** / **+4.7** / +1.9 |
| def.interceptions_per_10min | 18.82 | 20.20 | 21.99 | 19.67 | 18.32 | non-monotone | -0.50 | 2.43 | -0.4 | no | +1.1 / +1.5 / **-2.0** / -1.1 |
| press.closing_down_mean_s | 0.39 | 0.34 | 0.28 | 0.32 | 0.30 | non-monotone | -0.09 | 0.04 | -5.4 | **yes** | **-2.3** / **-2.8** / **+2.2** / -1.3 |
| press.closing_down_median_s | 0.12 | 0.09 | 0.05 | 0.06 | 0.06 | non-monotone | -0.06 | 0.03 | -4.3 | **yes** | -1.6 / **-2.4** / +1.2 / -0.3 |
| press.closing_down_unpressed_pct | 48.08 | 46.45 | 44.80 | 48.04 | 49.88 | non-monotone | +1.80 | 1.93 | +2.0 | no | -1.5 / -1.5 / **+4.4** / **+2.4** |
| press.pressure_share_pct | 36.54 | 34.07 | 35.30 | 31.15 | 32.03 | non-monotone | -4.50 | 2.90 | -3.3 | **yes** | -1.5 / +0.8 / **-3.8** / +0.8 |
| pass.attempts_per_10min | 167.3 | 180.7 | 198.8 | 212.4 | 220.0 | increasing | +52.64 | 7.50 | +14.9 | **yes** | **+4.3** / **+6.2** / **+4.6** / +1.8 |
| pass.through_share_pct | 17.22 | 32.22 | 39.06 | 39.87 | 39.25 | non-monotone | +22.03 | 2.55 | +18.3 | **yes** | **+13.2** / **+5.2** / +0.6 / -0.5 |
| pass.lofted_share_pct | 2.41 | 3.66 | 3.32 | 2.53 | 2.90 | non-monotone | +0.49 | 1.02 | +1.0 | no | **+2.2** / -0.6 / -1.9 / +1.0 |
| pass.switch_share_pct | 0.78 | 1.12 | 1.07 | 1.34 | 1.52 | non-monotone | +0.74 | 0.47 | +3.4 | **yes** | +1.9 / -0.2 / +1.1 / +0.8 |
| pass.forward_share_pct | 47.42 | 49.40 | 52.96 | 50.10 | 48.02 | non-monotone | +0.60 | 1.93 | +0.7 | no | **+2.3** / **+3.1** / **-2.6** / **-3.0** |
| pass.mean_length_m | 11.91 | 12.12 | 12.21 | 12.24 | 12.36 | increasing | +0.45 | 0.31 | +3.0 | **yes** | +1.5 / +0.9 / +0.2 / +0.7 |
| pass.completion_pct | 86.25 | 86.88 | 87.33 | 87.05 | 87.73 | non-monotone | +1.48 | 1.61 | +1.9 | no | +0.8 / +0.6 / -0.4 / +0.8 |
| shot.per_10min | 11.10 | 12.37 | 13.05 | 7.50 | 6.83 | non-monotone | -4.27 | 1.81 | -5.0 | **yes** | +1.5 / +0.7 / **-6.0** / -0.9 |
| shot.sot_pct | 32.21 | 46.48 | 55.46 | 54.25 | 62.44 | non-monotone | +30.23 | 11.57 | +5.5 | **yes** | **+3.2** / +1.9 / -0.2 / +1.2 |
| shot.xg_per_shot | 0.18 | 0.27 | 0.23 | 0.24 | 0.25 | non-monotone | +0.06 | 0.04 | +3.3 | **yes** | **+4.9** / **-2.6** / +0.6 / +0.2 |
| shot.goals_per_shot | 0.12 | 0.21 | 0.25 | 0.28 | 0.34 | increasing | +0.22 | 0.11 | +4.2 | **yes** | **+2.1** / +0.8 / +0.6 / +0.9 |
| punish.high_turnovers_won_per_10min | 6.27 | 9.66 | 11.22 | 9.28 | 9.27 | non-monotone | +3.00 | 1.86 | +3.4 | **yes** | **+4.4** / **+2.2** / **-2.6** / -0.0 |
| punish.shot_pct_of_high_turnovers | 35.52 | 37.54 | 32.15 | 15.59 | 15.47 | non-monotone | -20.05 | 10.96 | -3.9 | **yes** | +0.3 / -1.4 / **-4.2** / -0.0 |
| trans.counterpress_pct | 31.11 | 41.59 | 49.43 | 48.29 | 48.22 | non-monotone | +17.11 | 5.72 | +6.3 | **yes** | **+3.2** / **+2.3** / -0.4 / -0.1 |
| ref.fouls_per_10min | 0.39 | 0.67 | 0.44 | 0.94 | 1.94 | non-monotone | +1.55 | 0.69 | +4.8 | **yes** | +1.5 / -1.3 / +1.6 / **+2.2** |
| contact.episodes_per_10min | 101.0 | 101.6 | 97.97 | 128.8 | 150.1 | non-monotone | +49.09 | 14.12 | +7.4 | **yes** | +0.1 / -0.8 / **+5.5** / **+2.4** |
| match.goals | 1.28 | 2.50 | 3.11 | 1.94 | 2.22 | non-monotone | +0.94 | 1.00 | +2.0 | **yes** | **+2.6** / +1.1 / **-2.5** / +0.6 |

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
| 5v5_amateur_vs_amateur_10min_9x4 | 10.11 / 12.11 **high** | 31.35 **low** / 33.07 **low** | 0.33 / 0.44 | 0 **low** / 0.22 | 0 / 0 | 86.97 / 85.52 |
| 5v5_semi_pro_vs_semi_pro_10min_9x4 | 10.89 / 13.89 **high** | 51.62 **high** / 41.34 | 0.33 / 1 | 0.11 / 0.22 | 0 / 0 | 85.79 / 87.97 |
| 5v5_professional_vs_professional_10min_9x4 | 12 / 14.11 **high** | 58.71 **high** / 52.21 **high** | 0.22 **low** / 0.67 | 0 **low** / 0.11 | 0 / 0 | 87.54 / 87.13 |
| 5v5_world_class_vs_world_class_10min_9x4 | 6.56 **low** / 8.44 | 51.59 **high** / 56.91 **high** | 0.78 / 1.11 | 0.11 / 0.22 | 0 / 0 | 86.43 / 87.68 |
| 5v5_legendary_vs_legendary_10min_9x4 | 6.22 **low** / 7.44 **low** | 70.40 **high** / 54.47 **high** | 1.67 / 2.22 **high** | 0.33 / 0.44 **high** | 0 / 0 | 86.85 / 88.61 |
| 11v11_amateur_vs_amateur_10min_9x4 | 5.89 / 7.44 **high** | 30.08 **low** / 25.96 **low** | 0.78 / 0.78 | 0 **low** / 0 **low** | 0 / 0 | 77.33 **low** / 79.02 |
| 11v11_semi_pro_vs_semi_pro_10min_9x4 | 6 / 5.22 | 43.47 **low** / 61.35 **high** | 1.22 / 1.67 | 0.33 / 0.11 | 0 / 0 | 77.84 **low** / 76.53 **low** |
| 11v11_professional_vs_professional_10min_9x4 | 5.78 / 6.33 | 65.20 **high** / 43.78 **low** | 1.56 / 1 | 0.11 / 0 **low** | 0 / 0 | 75.65 **low** / 76.42 **low** |
| 11v11_world_class_vs_world_class_10min_9x4 | 3.56 **low** / 5.11 | 49.38 / 69.19 **high** | 1.22 / 1.78 | 0.33 / 0.33 | 0 / 0 | 76.46 **low** / 77.58 **low** |
| 11v11_legendary_vs_legendary_10min_9x4 | 3.44 **low** / 2.89 **low** | 53.30 / 57.41 **high** | 1.56 / 1.67 | 0.33 / 0.44 **high** | 0 / 0 | 77.53 **low** / 78.30 |

## 5v5 amateur vs amateur (10 min x 9 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 9 --seed-base 4 --minutes 10 --home-difficulty amateur --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `982373037c2acbad` | |
| 5 | `292e75f8379066fb` | |
| 6 | `bf89e5331e54e2a8` | |
| 7 | `41360b43cb83c30c` | |
| 8 | `b9837c75b485bdc0` | |
| 9 | `d45ae84ac8602610` | |
| 10 | `6f50506638757823` | |
| 11 | `b39826e7a8c5317a` | |
| 12 | `564f0d55692362bd` | |

Match meta (mean over seeds): goals_total = 2.56, open_play_minutes = 10.01, open_play_pct_of_ticks = 95.88, shots_total = 22.22, ticks_simulated = 37590.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 0.44 | **0.39** |
| goals | 0.89 | 1.67 | **1.28** |
| offsides | 1.11 | 0.67 | **0.89** |
| passes_completed_pct | 89.03 | 87.95 | **88.49** |
| possession_pct | 51.59 | 48.41 | **50** |
| shots | 10.11 | 12.11 | **11.11** |
| shots_on_target | 3 | 4.33 | **3.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 10.11 | 12.11 | **11.11** |
| goals_per_shot | 0.09 | 0.14 | **0.12** |
| mean_distance_m | 12.18 | 12.29 | **12.23** |
| outside_box_pct | 60.07 | 65.34 | **62.71** |
| penalties | 0 | 0 | **0** |
| per_10min | 10.10 | 12.10 | **11.10** |
| sot_pct | 31.35 | 33.07 | **32.21** |
| xg | 1.76 | 2.32 | **2.04** |
| xg_per_10min | 1.76 | 2.31 | **2.04** |
| xg_per_shot | 0.18 | 0.19 | **0.18** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 178.5 | 156.2 | **167.3** |
| clearances_per_10min | 2.33 | 1.67 | **2.00** |
| completion.ground_pct | 88.58 | 87.55 | **88.06** |
| completion.lofted_pct | 35.93 | 47.81 | **41.87** |
| completion.switch_pct | 32.08 | 55.56 | **43.82** |
| completion.through_pct | 84.29 | 82.18 | **83.23** |
| completion_pct | 86.97 | 85.52 | **86.25** |
| forward_share_pct | 48.20 | 46.64 | **47.42** |
| ground_share_pct | 80.52 | 80.23 | **80.37** |
| intercepted_pct | 10.83 | 11.61 | **11.22** |
| lofted_share_pct | 1.96 | 2.85 | **2.41** |
| mean_length_m | 12.10 | 11.71 | **11.91** |
| restart_passes_per_10min | 12.21 | 8.32 | **10.27** |
| switch_share_pct | 0.98 | 0.59 | **0.78** |
| through_share_pct | 17.52 | 16.92 | **17.22** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 14.65 | 15.76 | **15.21** |
| interceptions_per_10min | 18.20 | 19.43 | **18.82** |
| tackle_attempts_per_10min | 5.77 | 7.77 | **6.77** |
| tackle_success_pct | 85.78 | 86.79 | **86.29** |
| tackles_won_per_10min | 4.88 | 6.55 | **5.72** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.42 | 0.36 | **0.39** |
| closing_down_median_s | 0.13 | 0.11 | **0.12** |
| closing_down_unpressed_pct | 47.98 | 48.19 | **48.08** |
| pressure_share_pct | 35.94 | 37.13 | **36.54** |
| receptions_per_10min | 169.3 | 192.0 | **180.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 4.07 | 2.40 | **3.24** |
| goals_within_10s_per_10min | 0.22 | 0.22 | **0.22** |
| high_turnovers_won_per_10min | 6.00 | 6.55 | **6.27** |
| shot_pct_of_high_turnovers | 40.09 | 30.95 | **35.52** |
| shots_within_10s_per_10min | 2.55 | 2.77 | **2.66** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.22 | 0.33 | **0.28** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.33 | 0.44 | **0.39** |
| fouls.challenge_per_10min | 0.33 | 0.44 | **0.39** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 0.44 | **0.39** |
| fouls_per_yellow | NaN | 1 | **1** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0.22 | **0.11** |
| yellow_cards_per_10min | 0 | 0.22 | **0.11** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 11.99 | 11.66 | **11.82** |
| controlled_player_episodes_per_10min | 74.59 | 73.26 | **73.92** |
| episodes_per_10min | 101.0 | 101.0 | **101.0** |
| initiated_per_10min | 47.84 | 53.17 | **50.50** |
| off_ball_episodes_per_10min | 77.36 | 77.36 | **77.36** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 16.25 | 46.67 | **31.46** |
| catches | 0.78 | 1.22 | **1** |
| claims_non_save | 1.11 | 0.67 | **0.89** |
| dive.count | 4.11 | 3.56 | **3.83** |
| dive.down_max_ticks | 36.33 | 36 | **36.17** |
| dive.down_mean_ticks | 20.88 | 21.38 | **21.13** |
| dive.duration_max_ticks | 56 | 50.33 | **53.17** |
| dive.duration_mean_ticks | 35.04 | 32.58 | **33.81** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.22 | 0.22 | **0.22** |
| dive.in_goal_scored_pct | 2.78 | 2.78 | **2.78** |
| dive.live_ball_down.airborne_ticks_per_10min | 60.23 | 38.83 | **49.53** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 68.23 | 45.59 | **56.91** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 13.75 | 6.98 | **10.37** |
| dive.live_ball_down_ticks | 82.11 | 52.67 | **67.39** |
| dive.live_ball_down_ticks_per_10min | 81.98 | 52.57 | **67.27** |
| dive.per_10min | 4.10 | 3.55 | **3.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 66.40 | 60.29 | **63.34** |
| excursion_mean_s | 0.04 | 0.23 | **0.13** |
| excursions_gt1s_per_10min | 0 | 0.11 | **0.06** |
| gathers | 1.89 | 1.89 | **1.89** |
| goals_conceded | 1.67 | 0.89 | **1.28** |
| goals_conceded_gk_gt3m_off_line | 0.56 | 0.33 | **0.44** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.09 | 1.48 | **1.29** |
| hands.hold_mean_s | 1.31 | 1.42 | **1.37** |
| hands.holds | 1.11 | 1.44 | **1.28** |
| line_dist_at_conceded_shot_mean_m | 1.99 | 1.84 | **1.91** |
| line_dist_max_m | 5.24 | 5.66 | **5.45** |
| line_dist_mean_m | 3.06 | 3.10 | **3.08** |
| parries | 2.44 | 1.33 | **1.89** |
| parry_central_rest_pct | 0 | 7.14 | **3.57** |
| pct_outside_6yd | 0.01 | 0.04 | **0.02** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.22 | 0.22 | **0.22** |
| rush_per_10min | 0.22 | 0.22 | **0.22** |
| saves | 3.56 | 3.11 | **3.33** |
| tips_over | 0.33 | 0.56 | **0.44** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.89 | 10.08 | **9.98** |
| attacking.anchor_dist_m.forward | 11.72 | 12.39 | **12.05** |
| attacking.anchor_dist_m.goalkeeper | 1.12 | 1.11 | **1.12** |
| attacking.anchor_dist_m.midfielder | 15.68 | 17.15 | **16.42** |
| attacking.anchor_dist_shape_m.defender | 4.92 | 5.38 | **5.15** |
| attacking.anchor_dist_shape_m.forward | 8.97 | 9.26 | **9.11** |
| attacking.anchor_dist_shape_m.midfielder | 8.85 | 10.83 | **9.84** |
| attacking.bbox_area_m2 | 368.8 | 354.9 | **361.9** |
| attacking.bbox_depth_m | 20.81 | 20.19 | **20.50** |
| attacking.bbox_width_m | 17.87 | 17.67 | **17.77** |
| attacking.length_m | 20.81 | 20.19 | **20.50** |
| attacking.nearest_mate_mean_m | 11.35 | 11.10 | **11.22** |
| attacking.nearest_mate_p10_m | 4.64 | 4.37 | **4.51** |
| attacking.pct_of_open_play | 52.37 | 47.63 | **50** |
| attacking.stretch_m | 10.14 | 9.93 | **10.03** |
| attacking.width_m | 17.87 | 17.67 | **17.77** |
| defending.anchor_dist_m.defender | 8.59 | 8.05 | **8.32** |
| defending.anchor_dist_m.forward | 15.50 | 15.73 | **15.62** |
| defending.anchor_dist_m.goalkeeper | 1.37 | 1.32 | **1.34** |
| defending.anchor_dist_m.midfielder | 13.89 | 15.02 | **14.45** |
| defending.anchor_dist_shape_m.defender | 7.81 | 7.76 | **7.79** |
| defending.anchor_dist_shape_m.forward | 8.75 | 8.48 | **8.62** |
| defending.anchor_dist_shape_m.midfielder | 7.11 | 9.03 | **8.07** |
| defending.bbox_area_m2 | 277.1 | 278.3 | **277.7** |
| defending.bbox_depth_m | 15.72 | 15.97 | **15.85** |
| defending.bbox_width_m | 17.14 | 16.88 | **17.01** |
| defending.length_m | 15.72 | 15.97 | **15.85** |
| defending.line_x_std_m | 4.38 | 4.25 | **4.32** |
| defending.line_x_variance_m2 | 29.07 | 26.70 | **27.88** |
| defending.nearest_mate_mean_m | 10.07 | 10.18 | **10.12** |
| defending.nearest_mate_p10_m | 5.20 | 5.51 | **5.36** |
| defending.pct_of_open_play | 47.63 | 52.37 | **50** |
| defending.pct_outfield_behind_ball | 61.50 | 66.13 | **63.81** |
| defending.stretch_m | 8.46 | 8.43 | **8.44** |
| defending.swarm2_pct | 0.16 | 0.07 | **0.11** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 17.14 | 16.88 | **17.01** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 25.86 | 22.09 | **23.98** |
| counterpress_pct | 32.86 | 29.36 | **31.11** |
| forward_recovery_speed_mps_0_5s | 6.11 | 5.95 | **6.03** |
| forward_sprint_share_0_5s | 52.73 | 51.20 | **51.97** |
| forward_sprint_share_0_5s_7mps | 42.49 | 40.45 | **41.47** |
| forwards_staying_high_mean | 0.82 | 0.84 | **0.83** |
| in_shape_at_turnover_pct | 31.43 | 31.47 | **31.45** |
| mid_recovery_speed_mps_0_5s | 6.19 | 6.14 | **6.16** |
| mid_sprint_share_0_5s | 55.05 | 53.52 | **54.29** |
| mid_sprint_share_0_5s_7mps | 43.54 | 42.59 | **43.07** |
| outfield_stamina_end_permille | 981.6 | 990.8 | **986.2** |
| pct_outfield_behind_ball_at_3s | 59.04 | 67.62 | **63.33** |
| pct_outfield_behind_ball_at_6s | 68.18 | 67.09 | **67.64** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 14.90 | 9.52 | **12.21** |
| time_to_shape_s | 1.51 | 1.47 | **1.49** |
| time_to_shape_static_capped_pct | 1.38 | 1.26 | **1.32** |
| time_to_shape_static_excluded_pct | 30.56 | 22.46 | **26.51** |
| time_to_shape_static_s | 1.84 | 2.13 | **1.99** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 24.29 | 22.77 | **23.53** |
| cluster_pct | 1.40 | 1.97 | **1.69** |
| depth_m | 20.78 | 20.02 | **20.40** |
| forward_options_mean | 0.21 | 0.17 | **0.19** |
| nearest_option_dist_m | 12.79 | 12.70 | **12.75** |
| open_options_mean | 1.23 | 1.23 | **1.23** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 63.07 | 66.74 | **64.91** |
| passes_completed_tracked | 154 | 132.6 | **143.3** |
| release_pass_completed_pct | 77.26 | 71.27 | **74.26** |
| releases_per_10min | 13.10 | 9.66 | **11.38** |
| run_abandon_per_10min | 0.11 | 0 | **0.06** |
| runs_in_behind_per_10min | 4.88 | 5.22 | **5.05** |
| ticks_with_le1_option_pct | 57.91 | 57.12 | **57.51** |
| width_m | 17.79 | 17.59 | **17.69** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.76 | 11.97 | **11.87** |
| accel_gt10_pct | 43.80 | 44.43 | **44.11** |
| accel_mean_mps2 | 11.72 | 11.94 | **11.83** |
| class_time_pct.0 | 12.45 | 11.55 | **12.00** |
| class_time_pct.1 | 7.52 | 8.28 | **7.90** |
| class_time_pct.2 | 59.94 | 59.63 | **59.79** |
| class_time_pct.3 | 20.08 | 20.54 | **20.31** |
| dspeed_max_mps_per_tick | 6.91 | 6.44 | **6.68** |
| heading_change_p95_deg_per_tick_gt3mps | 4.51 | 4.53 | **4.52** |
| heading_change_pct.0_10 | 98.04 | 97.96 | **98.00** |
| heading_change_pct.10_45 | 1.94 | 2.03 | **1.99** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 11.07 | 10.41 | **10.74** |
| lateral_accel_mean_mps2 | 7.84 | 7.94 | **7.89** |
| reversals_per_player_min | 0.01 | 0.00 | **0.01** |
| side_flips_by_class.0_per_player_min | 93.63 | 88.80 | **91.21** |
| side_flips_by_class.0_share_pct | 43.38 | 40.28 | **41.83** |
| side_flips_by_class.1_per_player_min | 23.86 | 25.56 | **24.71** |
| side_flips_by_class.1_share_pct | 6.72 | 8.31 | **7.51** |
| side_flips_by_class.2_per_player_min | 17.64 | 17.19 | **17.41** |
| side_flips_by_class.2_share_pct | 39.36 | 40.27 | **39.82** |
| side_flips_by_class.3_per_player_min | 14.11 | 13.88 | **14.00** |
| side_flips_by_class.3_share_pct | 10.54 | 11.14 | **10.84** |
| side_flips_cause.desired_per_player_min | 12.24 | 10.55 | **11.39** |
| side_flips_cause.filter_per_player_min | 12.06 | 12.35 | **12.20** |
| side_flips_cause.limiter_per_player_min | 1.23 | 1.38 | **1.30** |
| side_flips_cause.sampler_per_player_min | 1.34 | 1.21 | **1.28** |
| side_flips_per_player_min | 26.86 | 25.48 | **26.17** |
| side_flips_schmitt_per_player_min | 40.41 | 39.91 | **40.16** |
| side_flips_speed_ge3_per_player_min | 35.88 | 33.96 | **34.92** |
| side_flips_speed_lt3_per_player_min | 10.53 | 10.25 | **10.39** |
| speed_oscillation_pct | 5.04 | 5.14 | **5.09** |
| turn_rate_mean_deg_per_s | 105.0 | 107.2 | **106.1** |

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
| correction_vel_corrected_p50_mps | 0.35 | 0.35 | **0.35** |
| correction_vel_corrected_p99_mps | 11.56 | 11.50 | **11.53** |
| correction_vel_corrected_pct | 0.08 | 0.08 | **0.08** |
| correction_vel_max_mps | 12.23 | 12.53 | **12.38** |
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
| cruise_over72_pct | 28.96 | 27.69 | **28.33** |
| dual_chaser_pct_of_loose | 14.75 | 13.82 | **14.28** |
| dual_chaser_ticks_per_min | 277.2 | 259.7 | **268.5** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.15 | 0.08 | **0.11** |
| max_simultaneous_chasers | 3.44 | 3.78 | **3.61** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 3.33 | 3 | **3.17** |
| headers_clear | 0.22 | 0.44 | **0.33** |
| headers_pass | 2 | 1.44 | **1.72** |
| headers_shot | 1.11 | 1.11 | **1.11** |
| jumps_gk | 5 | 3.67 | **4.33** |
| jumps_outfield | 8.22 | 6.89 | **7.56** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.50 | 15.85 | 31-46 |
| width_m | 17.77 | 17.01 | 35-48 |
| stretch_m | 10.03 | 8.44 | 7-16 |
| nearest_mate_mean_m | 11.22 | 10.12 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.51 | 5.36 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 semi_pro vs semi_pro (10 min x 9 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 9 --seed-base 4 --minutes 10 --home-difficulty semi_pro --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `6a242095783cc456` | |
| 5 | `3dbdc8a37be14974` | |
| 6 | `e6d741d7cb0ea040` | |
| 7 | `89a73252162dbb0c` | |
| 8 | `5e81ceddf5272c02` | |
| 9 | `ccc403af1ca4b55e` | |
| 10 | `823af42f62c582cc` | |
| 11 | `1b386c2247658e25` | |
| 12 | `d5ffc6d11dd87fee` | |

Match meta (mean over seeds): goals_total = 5, open_play_minutes = 10.01, open_play_pct_of_ticks = 94.12, shots_total = 24.78, ticks_simulated = 38307.8

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 1 | **0.67** |
| goals | 2.22 | 2.78 | **2.50** |
| offsides | 0.78 | 0.67 | **0.72** |
| passes_completed_pct | 86.31 | 87.97 | **87.14** |
| possession_pct | 48.12 | 51.88 | **50** |
| shots | 10.89 | 13.89 | **12.39** |
| shots_on_target | 5.44 | 5.89 | **5.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 10.89 | 13.89 | **12.39** |
| goals_per_shot | 0.21 | 0.20 | **0.21** |
| mean_distance_m | 9.34 | 10.15 | **9.75** |
| outside_box_pct | 38.20 | 40.39 | **39.29** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 10.88 | 13.87 | **12.37** |
| sot_pct | 51.62 | 41.34 | **46.48** |
| xg | 3.21 | 3.43 | **3.32** |
| xg_per_10min | 3.21 | 3.42 | **3.32** |
| xg_per_shot | 0.29 | 0.25 | **0.27** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 178.9 | 182.5 | **180.7** |
| clearances_per_10min | 1.55 | 1.11 | **1.33** |
| completion.ground_pct | 89.31 | 90.85 | **90.08** |
| completion.lofted_pct | 44.42 | 50.93 | **47.67** |
| completion.switch_pct | 51.11 | 47.62 | **49.37** |
| completion.through_pct | 83.86 | 85.30 | **84.58** |
| completion_pct | 85.79 | 87.97 | **86.88** |
| forward_share_pct | 51.02 | 47.77 | **49.40** |
| ground_share_pct | 61.76 | 66.49 | **64.12** |
| intercepted_pct | 12.10 | 10.34 | **11.22** |
| lofted_share_pct | 4.15 | 3.17 | **3.66** |
| mean_length_m | 12.21 | 12.04 | **12.12** |
| restart_passes_per_10min | 11.87 | 8.43 | **10.15** |
| switch_share_pct | 1.10 | 1.13 | **1.12** |
| through_share_pct | 34.09 | 30.35 | **32.22** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 19.98 | 21.31 | **20.64** |
| interceptions_per_10min | 18.87 | 21.53 | **20.20** |
| tackle_attempts_per_10min | 21.42 | 20.42 | **20.92** |
| tackle_success_pct | 53.06 | 62.27 | **57.66** |
| tackles_won_per_10min | 11.65 | 12.76 | **12.21** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.36 | 0.33 | **0.34** |
| closing_down_median_s | 0.09 | 0.10 | **0.09** |
| closing_down_unpressed_pct | 45.73 | 47.16 | **46.45** |
| pressure_share_pct | 34.09 | 34.05 | **34.07** |
| receptions_per_10min | 203.0 | 196.8 | **199.9** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 10.49 | 7.69 | **9.09** |
| goals_within_10s_per_10min | 0.67 | 0.89 | **0.78** |
| high_turnovers_won_per_10min | 6.66 | 12.65 | **9.66** |
| shot_pct_of_high_turnovers | 37.51 | 37.56 | **37.54** |
| shots_within_10s_per_10min | 2.22 | 4.77 | **3.50** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.22 | 0.22 | **0.22** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.33 | 1 | **0.67** |
| fouls.challenge_per_10min | 0.22 | 0.55 | **0.39** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.11 | **0.06** |
| fouls.impeding_per_10min | 0.11 | 0.33 | **0.22** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 1.00 | **0.67** |
| fouls_per_yellow | 1 | 1.50 | **1.25** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.33 | 0 | **0.17** |
| penalties_conceded | 0 | 0.33 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.11 | 0.22 | **0.17** |
| yellow_cards_per_10min | 0.11 | 0.22 | **0.17** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 14.54 | 15.43 | **14.98** |
| controlled_player_episodes_per_10min | 72.14 | 69.92 | **71.03** |
| episodes_per_10min | 101.6 | 101.6 | **101.6** |
| initiated_per_10min | 50.50 | 51.05 | **50.78** |
| off_ball_episodes_per_10min | 71.58 | 71.58 | **71.58** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 35.42 | 33.33 | **34.38** |
| catches | 2 | 1.67 | **1.83** |
| claims_non_save | 1.11 | 1 | **1.06** |
| dive.count | 6.44 | 4.56 | **5.50** |
| dive.down_max_ticks | 35.33 | 39 | **37.17** |
| dive.down_mean_ticks | 13.76 | 23.25 | **18.51** |
| dive.duration_max_ticks | 50.67 | 56 | **53.33** |
| dive.duration_mean_ticks | 27.87 | 37.46 | **32.66** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.11 | 0.11 | **0.11** |
| dive.in_goal_scored_pct | 7.56 | 11.48 | **9.52** |
| dive.live_ball_down.airborne_ticks_per_10min | 71.66 | 51.72 | **61.69** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 88.97 | 61.49 | **75.23** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0.22 | 0 | **0.11** |
| dive.live_ball_down.scramble_ticks_per_10min | 12.64 | 10.41 | **11.53** |
| dive.live_ball_down_ticks | 102 | 72 | **87** |
| dive.live_ball_down_ticks_per_10min | 101.8 | 71.90 | **86.87** |
| dive.per_10min | 6.44 | 4.55 | **5.49** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 53.99 | 73.96 | **63.97** |
| excursion_mean_s | 0.15 | 0.14 | **0.15** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 3.11 | 2.67 | **2.89** |
| goals_conceded | 2.78 | 2.22 | **2.50** |
| goals_conceded_gk_gt3m_off_line | 1.44 | 0.89 | **1.17** |
| goals_conceded_no_shot_found | 0 | 0.11 | **0.06** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.76 | 1.19 | **1.47** |
| hands.hold_mean_s | 1.39 | 1.21 | **1.30** |
| hands.holds | 2.44 | 1.89 | **2.17** |
| line_dist_at_conceded_shot_mean_m | 2.55 | 2.21 | **2.38** |
| line_dist_max_m | 5.39 | 5.52 | **5.45** |
| line_dist_mean_m | 3.08 | 3.10 | **3.09** |
| parries | 2.67 | 2.56 | **2.61** |
| parry_central_rest_pct | 14.81 | 0 | **7.41** |
| pct_outside_6yd | 0.03 | 0.03 | **0.03** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.11 | 0 | **0.06** |
| rush_count | 0.33 | 0.56 | **0.44** |
| rush_per_10min | 0.33 | 0.56 | **0.44** |
| saves | 5.44 | 4.89 | **5.17** |
| tips_over | 0.78 | 0.67 | **0.72** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.30 | 9.64 | **9.47** |
| attacking.anchor_dist_m.forward | 12.79 | 12.07 | **12.43** |
| attacking.anchor_dist_m.goalkeeper | 1.13 | 1.12 | **1.12** |
| attacking.anchor_dist_m.midfielder | 16.97 | 16.54 | **16.76** |
| attacking.anchor_dist_shape_m.defender | 5.05 | 4.99 | **5.02** |
| attacking.anchor_dist_shape_m.forward | 9.32 | 9.09 | **9.20** |
| attacking.anchor_dist_shape_m.midfielder | 10.70 | 9.87 | **10.29** |
| attacking.bbox_area_m2 | 348.7 | 358.9 | **353.8** |
| attacking.bbox_depth_m | 20.45 | 20.76 | **20.61** |
| attacking.bbox_width_m | 17.01 | 17.23 | **17.12** |
| attacking.length_m | 20.45 | 20.76 | **20.61** |
| attacking.nearest_mate_mean_m | 10.97 | 11.12 | **11.05** |
| attacking.nearest_mate_p10_m | 4.35 | 4.34 | **4.35** |
| attacking.pct_of_open_play | 48.64 | 51.36 | **50** |
| attacking.stretch_m | 9.84 | 9.98 | **9.91** |
| attacking.width_m | 17.01 | 17.23 | **17.12** |
| defending.anchor_dist_m.defender | 8.00 | 8.50 | **8.25** |
| defending.anchor_dist_m.forward | 16.33 | 15.17 | **15.75** |
| defending.anchor_dist_m.goalkeeper | 1.32 | 1.32 | **1.32** |
| defending.anchor_dist_m.midfielder | 15.53 | 14.92 | **15.22** |
| defending.anchor_dist_shape_m.defender | 7.58 | 7.48 | **7.53** |
| defending.anchor_dist_shape_m.forward | 8.85 | 8.51 | **8.68** |
| defending.anchor_dist_shape_m.midfielder | 9.13 | 8.47 | **8.80** |
| defending.bbox_area_m2 | 266.6 | 279.5 | **273.1** |
| defending.bbox_depth_m | 15.68 | 16.53 | **16.11** |
| defending.bbox_width_m | 16.52 | 16.46 | **16.49** |
| defending.length_m | 15.68 | 16.53 | **16.11** |
| defending.line_x_std_m | 4.47 | 4.61 | **4.54** |
| defending.line_x_variance_m2 | 29.86 | 32.19 | **31.02** |
| defending.nearest_mate_mean_m | 9.85 | 10.09 | **9.97** |
| defending.nearest_mate_p10_m | 5.09 | 5.08 | **5.09** |
| defending.pct_of_open_play | 51.36 | 48.64 | **50** |
| defending.pct_outfield_behind_ball | 60.91 | 63.60 | **62.26** |
| defending.stretch_m | 8.31 | 8.51 | **8.41** |
| defending.swarm2_pct | 0.29 | 0.10 | **0.20** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.52 | 16.46 | **16.49** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 33.63 | 31.41 | **32.52** |
| counterpress_pct | 38.47 | 44.71 | **41.59** |
| forward_recovery_speed_mps_0_5s | 5.98 | 5.96 | **5.97** |
| forward_sprint_share_0_5s | 51.09 | 50.11 | **50.60** |
| forward_sprint_share_0_5s_7mps | 40.19 | 37.50 | **38.85** |
| forwards_staying_high_mean | 0.86 | 0.88 | **0.87** |
| in_shape_at_turnover_pct | 37.69 | 39.60 | **38.64** |
| mid_recovery_speed_mps_0_5s | 6.02 | 6.17 | **6.10** |
| mid_sprint_share_0_5s | 52.06 | 54.36 | **53.21** |
| mid_sprint_share_0_5s_7mps | 41.21 | 43.11 | **42.16** |
| outfield_stamina_end_permille | 980.6 | 982.8 | **981.7** |
| pct_outfield_behind_ball_at_3s | 60.96 | 63.80 | **62.38** |
| pct_outfield_behind_ball_at_6s | 65.34 | 59.02 | **62.18** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 14.89 | 15.15 | **15.02** |
| time_to_shape_s | 1.30 | 1.22 | **1.26** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 34.33 | 32.19 | **33.26** |
| time_to_shape_static_s | 1.34 | 1.21 | **1.27** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 23.01 | 25.00 | **24.00** |
| cluster_pct | 1.72 | 1.67 | **1.69** |
| depth_m | 20.69 | 20.87 | **20.78** |
| forward_options_mean | 0.22 | 0.17 | **0.19** |
| nearest_option_dist_m | 12.72 | 12.90 | **12.81** |
| open_options_mean | 1.22 | 1.23 | **1.22** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 62.09 | 61.70 | **61.90** |
| passes_completed_tracked | 151 | 157.7 | **154.3** |
| release_pass_completed_pct | 63.16 | 63.05 | **63.10** |
| releases_per_10min | 20.75 | 17.43 | **19.09** |
| run_abandon_per_10min | 0.11 | 0.22 | **0.17** |
| runs_in_behind_per_10min | 5.88 | 5.55 | **5.71** |
| ticks_with_le1_option_pct | 57.69 | 56.65 | **57.17** |
| width_m | 16.98 | 17.29 | **17.14** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.19 | 12.11 | **12.15** |
| accel_gt10_pct | 45.61 | 44.88 | **45.25** |
| accel_mean_mps2 | 12.11 | 12.03 | **12.07** |
| class_time_pct.0 | 11.94 | 12.31 | **12.12** |
| class_time_pct.1 | 8.05 | 7.51 | **7.78** |
| class_time_pct.2 | 60.75 | 60.25 | **60.50** |
| class_time_pct.3 | 19.27 | 19.93 | **19.60** |
| dspeed_max_mps_per_tick | 6.52 | 6.70 | **6.61** |
| heading_change_p95_deg_per_tick_gt3mps | 4.54 | 4.55 | **4.55** |
| heading_change_pct.0_10 | 97.94 | 97.99 | **97.96** |
| heading_change_pct.10_45 | 2.05 | 2.00 | **2.03** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 12.73 | 12.20 | **12.47** |
| lateral_accel_mean_mps2 | 8.04 | 8.15 | **8.09** |
| reversals_per_player_min | 0.02 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 103.6 | 100.7 | **102.2** |
| side_flips_by_class.0_share_pct | 41.96 | 42.53 | **42.25** |
| side_flips_by_class.1_per_player_min | 23.78 | 24.03 | **23.91** |
| side_flips_by_class.1_share_pct | 6.48 | 6.20 | **6.34** |
| side_flips_by_class.2_per_player_min | 20.03 | 20.00 | **20.01** |
| side_flips_by_class.2_share_pct | 41.27 | 41.36 | **41.32** |
| side_flips_by_class.3_per_player_min | 15.72 | 14.47 | **15.10** |
| side_flips_by_class.3_share_pct | 10.29 | 9.90 | **10.10** |
| side_flips_cause.desired_per_player_min | 13.53 | 13.19 | **13.36** |
| side_flips_cause.filter_per_player_min | 12.93 | 12.83 | **12.88** |
| side_flips_cause.limiter_per_player_min | 1.21 | 1.42 | **1.31** |
| side_flips_cause.sampler_per_player_min | 1.81 | 1.70 | **1.75** |
| side_flips_per_player_min | 29.48 | 29.13 | **29.30** |
| side_flips_schmitt_per_player_min | 42.49 | 42.17 | **42.33** |
| side_flips_speed_ge3_per_player_min | 38.60 | 38.50 | **38.55** |
| side_flips_speed_lt3_per_player_min | 12.59 | 11.81 | **12.20** |
| speed_oscillation_pct | 5.16 | 5.19 | **5.18** |
| turn_rate_mean_deg_per_s | 108.1 | 107.2 | **107.7** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.05 | 0.05 | **0.05** |
| any.depth_mean_m | 0.05 | 0.05 | **0.05** |
| any.events_per_min | 0.03 | 0.03 | **0.03** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.02 | 0.02 | **0.02** |
| any.ticks_per_min | 0.03 | 0.03 | **0.03** |
| correction_vel_corrected_p50_mps | 0.38 | 0.38 | **0.38** |
| correction_vel_corrected_p99_mps | 12.09 | 12.66 | **12.38** |
| correction_vel_corrected_pct | 0.08 | 0.08 | **0.08** |
| correction_vel_max_mps | 12.89 | 13.42 | **13.15** |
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
| teammate.depth_max_m | 0.02 | 0.02 | **0.02** |
| teammate.depth_mean_m | 0.02 | 0.02 | **0.02** |
| teammate.events_per_min | 0.01 | 0.02 | **0.02** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.01 | 0.01 | **0.01** |
| teammate.ticks_per_min | 0.01 | 0.02 | **0.02** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 1 | 1 | **1** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 4.90 | 4.90 | **4.90** |
| depth.mean_cm | 14.70 | 14.70 | **14.70** |
| depth.onset_closing_speed_mean_mps | -0.10 | -0.10 | **-0.10** |
| depth.onset_closing_speed_shallow_mean_mps | -0.10 | -0.10 | **-0.10** |
| depth.restart_onset_episodes_per_10min | 0.22 | 0.22 | **0.22** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.22 | 0.22 | **0.22** |
| depth.ticks_gt5cm_per_10min | 0.22 | 0.22 | **0.22** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 29.44 | 29.23 | **29.34** |
| dual_chaser_pct_of_loose | 17.12 | 17.22 | **17.17** |
| dual_chaser_ticks_per_min | 313.3 | 315.1 | **314.2** |
| engagers3_pct_of_carrier_ticks | 0.03 | 0 | **0.01** |
| engagers3_ticks_per_min | 0.24 | 0 | **0.12** |
| mark_steal_per_defender_min | 0.07 | 0.11 | **0.09** |
| max_simultaneous_chasers | 3.67 | 3.56 | **3.61** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 5.33 | 4.78 | **5.06** |
| headers_clear | 1.44 | 1.22 | **1.33** |
| headers_pass | 2 | 2 | **2** |
| headers_shot | 1.89 | 1.56 | **1.72** |
| jumps_gk | 7.11 | 4.33 | **5.72** |
| jumps_outfield | 11 | 10.11 | **10.56** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.61 | 16.11 | 31-46 |
| width_m | 17.12 | 16.49 | 35-48 |
| stretch_m | 9.91 | 8.41 | 7-16 |
| nearest_mate_mean_m | 11.05 | 9.97 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.35 | 5.09 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs professional (10 min x 9 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 9 --seed-base 4 --minutes 10 --home-difficulty professional --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `9cadcc63999b01e1` | |
| 5 | `89a865f76d39905d` | |
| 6 | `71a66aaafb6d1c34` | |
| 7 | `cbdd0426775620a6` | |
| 8 | `d8807f8ab737587e` | |
| 9 | `ffcf0c4b902b1031` | |
| 10 | `20db32aff48ad16a` | |
| 11 | `8854cc3c05fb19ff` | |
| 12 | `f4e2feb75f69c508` | |

Match meta (mean over seeds): goals_total = 6.22, open_play_minutes = 10.00, open_play_pct_of_ticks = 93.23, shots_total = 26.11, ticks_simulated = 38638.4

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.22 | 0.67 | **0.44** |
| goals | 3.11 | 3.11 | **3.11** |
| offsides | 0.67 | 0.78 | **0.72** |
| passes_completed_pct | 87.80 | 87.52 | **87.66** |
| possession_pct | 49.47 | 50.53 | **50** |
| shots | 12 | 14.11 | **13.06** |
| shots_on_target | 6.89 | 7.33 | **7.11** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 12 | 14.11 | **13.06** |
| goals_per_shot | 0.26 | 0.23 | **0.25** |
| mean_distance_m | 10.17 | 9.95 | **10.06** |
| outside_box_pct | 38.63 | 27.26 | **32.94** |
| penalties | 0.11 | 0 | **0.06** |
| per_10min | 12.00 | 14.11 | **13.05** |
| sot_pct | 58.71 | 52.21 | **55.46** |
| xg | 2.76 | 3.22 | **2.99** |
| xg_per_10min | 2.76 | 3.22 | **2.99** |
| xg_per_shot | 0.23 | 0.23 | **0.23** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 194.9 | 202.7 | **198.8** |
| clearances_per_10min | 3.22 | 3.00 | **3.11** |
| completion.ground_pct | 92.00 | 92.37 | **92.19** |
| completion.lofted_pct | 56.92 | 51.64 | **54.28** |
| completion.switch_pct | 66.67 | 50 | **58.33** |
| completion.through_pct | 83.95 | 82.83 | **83.39** |
| completion_pct | 87.54 | 87.13 | **87.33** |
| forward_share_pct | 54.01 | 51.92 | **52.96** |
| ground_share_pct | 58.00 | 57.23 | **57.61** |
| intercepted_pct | 10.87 | 11.39 | **11.13** |
| lofted_share_pct | 3.19 | 3.45 | **3.32** |
| mean_length_m | 12.19 | 12.24 | **12.21** |
| restart_passes_per_10min | 11.44 | 9.89 | **10.66** |
| switch_share_pct | 1.19 | 0.95 | **1.07** |
| through_share_pct | 38.81 | 39.32 | **39.06** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 22.55 | 20.55 | **21.55** |
| interceptions_per_10min | 22.99 | 20.99 | **21.99** |
| tackle_attempts_per_10min | 28.10 | 31.54 | **29.82** |
| tackle_success_pct | 57.74 | 61.62 | **59.68** |
| tackles_won_per_10min | 16.10 | 19.44 | **17.77** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.28 | 0.28 | **0.28** |
| closing_down_median_s | 0.04 | 0.06 | **0.05** |
| closing_down_unpressed_pct | 46.05 | 43.54 | **44.80** |
| pressure_share_pct | 34.01 | 36.58 | **35.30** |
| receptions_per_10min | 228.0 | 222.8 | **225.4** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 10.70 | 8.29 | **9.49** |
| goals_within_10s_per_10min | 0.89 | 1.11 | **1.00** |
| high_turnovers_won_per_10min | 8.88 | 13.55 | **11.22** |
| shot_pct_of_high_turnovers | 30.57 | 33.72 | **32.15** |
| shots_within_10s_per_10min | 2.55 | 4.78 | **3.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.11 | **0.22** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.22 | 0.67 | **0.44** |
| fouls.challenge_per_10min | 0.22 | 0.56 | **0.39** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0.11 | **0.06** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.22 | 0.67 | **0.44** |
| fouls_per_yellow | NaN | 2 | **2** |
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
| carrier_episodes_per_10min | 17.55 | 17.11 | **17.33** |
| controlled_player_episodes_per_10min | 67.09 | 67.42 | **67.25** |
| episodes_per_10min | 97.97 | 97.97 | **97.97** |
| initiated_per_10min | 48.54 | 49.43 | **48.98** |
| off_ball_episodes_per_10min | 63.31 | 63.31 | **63.31** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 38.12 | 34.36 | **36.24** |
| catches | 2.33 | 1.78 | **2.06** |
| claims_non_save | 0.22 | 0.56 | **0.39** |
| dive.count | 8.56 | 7 | **7.78** |
| dive.down_max_ticks | 39.78 | 42.11 | **40.94** |
| dive.down_mean_ticks | 17.26 | 21.03 | **19.14** |
| dive.duration_max_ticks | 59.44 | 61.22 | **60.33** |
| dive.duration_mean_ticks | 29.62 | 31.44 | **30.53** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.11 | **0.06** |
| dive.in_goal_scored_pct | 13.30 | 18.81 | **16.06** |
| dive.live_ball_down.airborne_ticks_per_10min | 101.3 | 85.41 | **93.36** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 119.6 | 97.63 | **108.6** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 13.88 | 20.54 | **17.21** |
| dive.live_ball_down_ticks | 133.6 | 118.2 | **125.9** |
| dive.live_ball_down_ticks_per_10min | 133.5 | 118.2 | **125.8** |
| dive.per_10min | 8.55 | 7.00 | **7.78** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 57.20 | 62.74 | **59.97** |
| excursion_mean_s | 0.14 | 0.08 | **0.11** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 2.56 | 2.33 | **2.44** |
| goals_conceded | 3.11 | 3.11 | **3.11** |
| goals_conceded_gk_gt3m_off_line | 1.78 | 1 | **1.39** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.42 | 1.89 | **1.66** |
| hands.hold_mean_s | 1.47 | 1.76 | **1.61** |
| hands.holds | 2.44 | 1.78 | **2.11** |
| line_dist_at_conceded_shot_mean_m | 3.15 | 2.68 | **2.91** |
| line_dist_max_m | 5.40 | 5.46 | **5.43** |
| line_dist_mean_m | 3.07 | 3.10 | **3.09** |
| parries | 3 | 3.22 | **3.11** |
| parry_central_rest_pct | 6.25 | 1.39 | **3.82** |
| pct_outside_6yd | 0.03 | 0.02 | **0.02** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.11 | 0 | **0.06** |
| rush_count | 0.44 | 0.44 | **0.44** |
| rush_per_10min | 0.44 | 0.44 | **0.44** |
| saves | 6.11 | 5.56 | **5.83** |
| tips_over | 0.78 | 0.56 | **0.67** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.59 | 9.41 | **9.00** |
| attacking.anchor_dist_m.forward | 12.89 | 12.26 | **12.57** |
| attacking.anchor_dist_m.goalkeeper | 1.12 | 1.10 | **1.11** |
| attacking.anchor_dist_m.midfielder | 16.08 | 15.51 | **15.79** |
| attacking.anchor_dist_shape_m.defender | 4.96 | 5.13 | **5.05** |
| attacking.anchor_dist_shape_m.forward | 9.28 | 9.26 | **9.27** |
| attacking.anchor_dist_shape_m.midfielder | 10.34 | 9.42 | **9.88** |
| attacking.bbox_area_m2 | 345.4 | 347.0 | **346.2** |
| attacking.bbox_depth_m | 20.10 | 20.31 | **20.21** |
| attacking.bbox_width_m | 16.97 | 16.91 | **16.94** |
| attacking.length_m | 20.10 | 20.31 | **20.21** |
| attacking.nearest_mate_mean_m | 10.95 | 10.96 | **10.95** |
| attacking.nearest_mate_p10_m | 4.46 | 4.41 | **4.44** |
| attacking.pct_of_open_play | 49.13 | 50.87 | **50** |
| attacking.stretch_m | 9.70 | 9.75 | **9.73** |
| attacking.width_m | 16.97 | 16.91 | **16.94** |
| defending.anchor_dist_m.defender | 8.03 | 8.40 | **8.22** |
| defending.anchor_dist_m.forward | 15.74 | 14.90 | **15.32** |
| defending.anchor_dist_m.goalkeeper | 1.33 | 1.28 | **1.30** |
| defending.anchor_dist_m.midfielder | 14.81 | 14.07 | **14.44** |
| defending.anchor_dist_shape_m.defender | 7.51 | 7.43 | **7.47** |
| defending.anchor_dist_shape_m.forward | 9.06 | 9.10 | **9.08** |
| defending.anchor_dist_shape_m.midfielder | 8.83 | 7.97 | **8.40** |
| defending.bbox_area_m2 | 257.5 | 262.4 | **259.9** |
| defending.bbox_depth_m | 15.89 | 16.03 | **15.96** |
| defending.bbox_width_m | 15.79 | 16.04 | **15.91** |
| defending.length_m | 15.89 | 16.03 | **15.96** |
| defending.line_x_std_m | 4.54 | 4.78 | **4.66** |
| defending.line_x_variance_m2 | 30.20 | 33.85 | **32.03** |
| defending.nearest_mate_mean_m | 9.58 | 9.73 | **9.66** |
| defending.nearest_mate_p10_m | 4.70 | 4.77 | **4.74** |
| defending.pct_of_open_play | 50.87 | 49.13 | **50** |
| defending.pct_outfield_behind_ball | 60.86 | 63.33 | **62.09** |
| defending.stretch_m | 8.20 | 8.29 | **8.25** |
| defending.swarm2_pct | 0.34 | 0.10 | **0.22** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.79 | 16.04 | **15.91** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 40.65 | 39.87 | **40.26** |
| counterpress_pct | 49.72 | 49.15 | **49.43** |
| forward_recovery_speed_mps_0_5s | 5.83 | 6.01 | **5.92** |
| forward_sprint_share_0_5s | 48.88 | 52.34 | **50.61** |
| forward_sprint_share_0_5s_7mps | 37.00 | 39.59 | **38.29** |
| forwards_staying_high_mean | 0.88 | 0.89 | **0.89** |
| in_shape_at_turnover_pct | 36.01 | 40.79 | **38.40** |
| mid_recovery_speed_mps_0_5s | 6.07 | 6.15 | **6.11** |
| mid_sprint_share_0_5s | 53.05 | 53.92 | **53.48** |
| mid_sprint_share_0_5s_7mps | 41.30 | 42.67 | **41.98** |
| outfield_stamina_end_permille | 980.7 | 986.5 | **983.6** |
| pct_outfield_behind_ball_at_3s | 58.30 | 61.12 | **59.71** |
| pct_outfield_behind_ball_at_6s | 57.26 | 59.29 | **58.27** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 14.91 | 17.75 | **16.33** |
| time_to_shape_s | 1.03 | 1.00 | **1.01** |
| time_to_shape_static_capped_pct | 0.37 | 0 | **0.19** |
| time_to_shape_static_excluded_pct | 30.55 | 31.11 | **30.83** |
| time_to_shape_static_s | 1.10 | 0.91 | **1.01** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 23.51 | 24.12 | **23.82** |
| cluster_pct | 2.17 | 2.63 | **2.40** |
| depth_m | 20.10 | 20.05 | **20.08** |
| forward_options_mean | 0.20 | 0.17 | **0.19** |
| nearest_option_dist_m | 12.80 | 12.89 | **12.84** |
| open_options_mean | 1.20 | 1.22 | **1.21** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 58.69 | 60.69 | **59.69** |
| passes_completed_tracked | 168.4 | 174.7 | **171.6** |
| release_pass_completed_pct | 64.61 | 65.32 | **64.97** |
| releases_per_10min | 31.32 | 33.55 | **32.43** |
| run_abandon_per_10min | 0.33 | 0.22 | **0.28** |
| runs_in_behind_per_10min | 6.77 | 6.33 | **6.55** |
| ticks_with_le1_option_pct | 58.27 | 57.69 | **57.98** |
| width_m | 17.14 | 16.90 | **17.02** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.39 | 12.33 | **12.36** |
| accel_gt10_pct | 46.51 | 45.78 | **46.15** |
| accel_mean_mps2 | 12.27 | 12.24 | **12.25** |
| class_time_pct.0 | 12.48 | 12.68 | **12.58** |
| class_time_pct.1 | 7.65 | 7.35 | **7.50** |
| class_time_pct.2 | 61.41 | 61.30 | **61.35** |
| class_time_pct.3 | 18.46 | 18.68 | **18.57** |
| dspeed_max_mps_per_tick | 6.46 | 6.43 | **6.45** |
| heading_change_p95_deg_per_tick_gt3mps | 4.56 | 4.59 | **4.57** |
| heading_change_pct.0_10 | 97.97 | 97.97 | **97.97** |
| heading_change_pct.10_45 | 2.02 | 2.02 | **2.02** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 13.37 | 13.71 | **13.54** |
| lateral_accel_mean_mps2 | 8.21 | 8.33 | **8.27** |
| reversals_per_player_min | 0.02 | 0.02 | **0.02** |
| side_flips_by_class.0_per_player_min | 103.9 | 110.3 | **107.1** |
| side_flips_by_class.0_share_pct | 41.79 | 43.70 | **42.75** |
| side_flips_by_class.1_per_player_min | 25.75 | 28.12 | **26.93** |
| side_flips_by_class.1_share_pct | 6.37 | 6.46 | **6.42** |
| side_flips_by_class.2_per_player_min | 21.64 | 21.28 | **21.46** |
| side_flips_by_class.2_share_pct | 42.85 | 40.85 | **41.85** |
| side_flips_by_class.3_per_player_min | 15.09 | 15.40 | **15.25** |
| side_flips_by_class.3_share_pct | 8.99 | 8.99 | **8.99** |
| side_flips_cause.desired_per_player_min | 14.67 | 15.24 | **14.96** |
| side_flips_cause.filter_per_player_min | 13.35 | 13.58 | **13.46** |
| side_flips_cause.limiter_per_player_min | 1.15 | 1.25 | **1.20** |
| side_flips_cause.sampler_per_player_min | 1.86 | 1.88 | **1.87** |
| side_flips_per_player_min | 31.03 | 31.96 | **31.50** |
| side_flips_schmitt_per_player_min | 43.34 | 43.59 | **43.46** |
| side_flips_speed_ge3_per_player_min | 40.22 | 42.04 | **41.13** |
| side_flips_speed_lt3_per_player_min | 13.16 | 12.32 | **12.74** |
| speed_oscillation_pct | 5.24 | 5.21 | **5.22** |
| turn_rate_mean_deg_per_s | 108.7 | 108.7 | **108.7** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.02 | 0.02 | **0.02** |
| any.events_per_min | 0.02 | 0.02 | **0.02** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.01 | 0.01 | **0.01** |
| any.ticks_per_min | 0.02 | 0.02 | **0.02** |
| correction_vel_corrected_p50_mps | 0.37 | 0.38 | **0.38** |
| correction_vel_corrected_p99_mps | 12.77 | 12.79 | **12.78** |
| correction_vel_corrected_pct | 0.09 | 0.08 | **0.09** |
| correction_vel_max_mps | 13.65 | 13.69 | **13.67** |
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
| opponent.ticks_per_min | 0.01 | 0.01 | **0.01** |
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
| depth.carrier_episode_mean_ticks | 1 | 1 | **1** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 2.45 | 2.45 | **2.45** |
| depth.mean_cm | 11.01 | 11.01 | **11.01** |
| depth.onset_closing_speed_mean_mps | 5.42 | 5.42 | **5.42** |
| depth.onset_closing_speed_shallow_mean_mps | 5.42 | 5.42 | **5.42** |
| depth.restart_onset_episodes_per_10min | 0.11 | 0.11 | **0.11** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.11 | 0.11 | **0.11** |
| depth.ticks_gt5cm_per_10min | 0.11 | 0.11 | **0.11** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 30.21 | 30.05 | **30.13** |
| dual_chaser_pct_of_loose | 19.70 | 19.74 | **19.72** |
| dual_chaser_ticks_per_min | 363.5 | 364.2 | **363.9** |
| engagers3_pct_of_carrier_ticks | 0.02 | 0.02 | **0.02** |
| engagers3_ticks_per_min | 0.12 | 0.14 | **0.13** |
| mark_steal_per_defender_min | 0.09 | 0.14 | **0.12** |
| max_simultaneous_chasers | 3.67 | 4 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4.11 | 4.22 | **4.17** |
| headers_clear | 1.22 | 0.89 | **1.06** |
| headers_pass | 0.78 | 1.33 | **1.06** |
| headers_shot | 2.11 | 2 | **2.06** |
| jumps_gk | 8.33 | 5.67 | **7** |
| jumps_outfield | 10.56 | 8.78 | **9.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.21 | 15.96 | 31-46 |
| width_m | 16.94 | 15.91 | 35-48 |
| stretch_m | 9.73 | 8.25 | 7-16 |
| nearest_mate_mean_m | 10.95 | 9.66 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.44 | 4.74 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 world_class vs world_class (10 min x 9 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 9 --seed-base 4 --minutes 10 --home-difficulty world_class --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `7095fcc5be33e950` | |
| 5 | `f0637c8ad52e0b43` | |
| 6 | `7a50a041bb299cfc` | |
| 7 | `d10682bd0802e547` | |
| 8 | `b9414c0080700f0c` | |
| 9 | `53f69deb102af506` | |
| 10 | `8e3c47fab4122aaa` | |
| 11 | `e50f2aa0966b53ad` | |
| 12 | `6044c19ddee6b221` | |

Match meta (mean over seeds): goals_total = 3.89, open_play_minutes = 10, open_play_pct_of_ticks = 94.62, shots_total = 15, ticks_simulated = 38055.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.78 | 1.11 | **0.94** |
| goals | 2 | 1.89 | **1.94** |
| offsides | 0.33 | 0.56 | **0.44** |
| passes_completed_pct | 86.42 | 87.94 | **87.18** |
| possession_pct | 49.49 | 50.51 | **50** |
| shots | 6.56 | 8.44 | **7.50** |
| shots_on_target | 3.44 | 4.67 | **4.06** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 6.56 | 8.44 | **7.50** |
| goals_per_shot | 0.32 | 0.24 | **0.28** |
| mean_distance_m | 9.84 | 10.09 | **9.97** |
| outside_box_pct | 32.68 | 33.88 | **33.28** |
| penalties | 0.11 | 0.11 | **0.11** |
| per_10min | 6.56 | 8.44 | **7.50** |
| sot_pct | 51.59 | 56.91 | **54.25** |
| xg | 1.59 | 1.92 | **1.75** |
| xg_per_10min | 1.59 | 1.92 | **1.75** |
| xg_per_shot | 0.25 | 0.24 | **0.24** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 211 | 213.9 | **212.4** |
| clearances_per_10min | 1.89 | 2.33 | **2.11** |
| completion.ground_pct | 90.88 | 92.17 | **91.53** |
| completion.lofted_pct | 42.06 | 59.63 | **50.85** |
| completion.switch_pct | 31.11 | 58.72 | **44.92** |
| completion.through_pct | 83.43 | 83.13 | **83.28** |
| completion_pct | 86.43 | 87.68 | **87.05** |
| forward_share_pct | 51.11 | 49.10 | **50.10** |
| ground_share_pct | 57.01 | 58.18 | **57.59** |
| intercepted_pct | 9.71 | 8.84 | **9.28** |
| lofted_share_pct | 2.67 | 2.39 | **2.53** |
| mean_length_m | 12.31 | 12.18 | **12.24** |
| restart_passes_per_10min | 12.22 | 11.78 | **12** |
| switch_share_pct | 1.11 | 1.56 | **1.34** |
| through_share_pct | 40.32 | 39.42 | **39.87** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 16.22 | 18 | **17.11** |
| interceptions_per_10min | 19 | 20.33 | **19.67** |
| tackle_attempts_per_10min | 38.56 | 37.44 | **38** |
| tackle_success_pct | 62.81 | 67.40 | **65.10** |
| tackles_won_per_10min | 24.33 | 25.11 | **24.72** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.31 | 0.33 | **0.32** |
| closing_down_median_s | 0.06 | 0.06 | **0.06** |
| closing_down_unpressed_pct | 47.80 | 48.27 | **48.04** |
| pressure_share_pct | 31.13 | 31.17 | **31.15** |
| receptions_per_10min | 241.1 | 235.6 | **238.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 4.07 | 1.11 | **2.59** |
| goals_within_10s_per_10min | 0.33 | 0.11 | **0.22** |
| high_turnovers_won_per_10min | 9.33 | 9.22 | **9.28** |
| shot_pct_of_high_turnovers | 16.32 | 14.86 | **15.59** |
| shots_within_10s_per_10min | 1.78 | 1.33 | **1.56** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.56 | 0.22 | **0.39** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.78 | 1.11 | **0.94** |
| fouls.challenge_per_10min | 0.78 | 1 | **0.89** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0.11 | **0.06** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.78 | 1.11 | **0.94** |
| fouls_per_yellow | 2 | 1.50 | **1.75** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.11 | 0.11 | **0.11** |
| penalties_conceded | 0.11 | 0.11 | **0.11** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.11 | 0.22 | **0.17** |
| yellow_cards_per_10min | 0.11 | 0.22 | **0.17** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 23 | 19.67 | **21.33** |
| controlled_player_episodes_per_10min | 83.56 | 85 | **84.28** |
| episodes_per_10min | 128.8 | 128.8 | **128.8** |
| initiated_per_10min | 62.89 | 65.89 | **64.39** |
| off_ball_episodes_per_10min | 86.11 | 86.11 | **86.11** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 48.12 | 53.70 | **50.91** |
| catches | 1.67 | 1.33 | **1.50** |
| claims_non_save | 1.33 | 0.56 | **0.94** |
| dive.count | 5.78 | 3.89 | **4.83** |
| dive.down_max_ticks | 42.33 | 42.67 | **42.50** |
| dive.down_mean_ticks | 21.45 | 26.86 | **24.15** |
| dive.duration_max_ticks | 62.67 | 61.22 | **61.94** |
| dive.duration_mean_ticks | 32.98 | 40.80 | **36.89** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.11 | 0.22 | **0.17** |
| dive.in_goal_scored_pct | 11.70 | 22.22 | **16.96** |
| dive.live_ball_down.airborne_ticks_per_10min | 61.89 | 46.89 | **54.39** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 69.78 | 51.11 | **60.44** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 11 | 4.11 | **7.56** |
| dive.live_ball_down_ticks | 80.78 | 55.22 | **68** |
| dive.live_ball_down_ticks_per_10min | 80.78 | 55.22 | **68** |
| dive.per_10min | 5.78 | 3.89 | **4.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 61.85 | 81.76 | **71.80** |
| excursion_mean_s | 0.33 | 0.26 | **0.29** |
| excursions_gt1s_per_10min | 0 | 0.22 | **0.11** |
| gathers | 3 | 1.89 | **2.44** |
| goals_conceded | 1.89 | 2 | **1.94** |
| goals_conceded_gk_gt3m_off_line | 1.56 | 1.22 | **1.39** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.47 | 1.73 | **1.60** |
| hands.hold_mean_s | 1.14 | 1.44 | **1.29** |
| hands.holds | 2.67 | 1.78 | **2.22** |
| line_dist_at_conceded_shot_mean_m | 3.76 | 2.49 | **3.13** |
| line_dist_max_m | 6.06 | 6.48 | **6.27** |
| line_dist_mean_m | 3.09 | 3.12 | **3.10** |
| parries | 1.44 | 1.33 | **1.39** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.09 | 0.10 | **0.10** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 1.22 | 1.33 | **1.28** |
| rush_per_10min | 1.22 | 1.33 | **1.28** |
| saves | 3.33 | 2.67 | **3** |
| tips_over | 0.22 | 0 | **0.11** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.90 | 9.11 | **9.00** |
| attacking.anchor_dist_m.forward | 12.28 | 12.82 | **12.55** |
| attacking.anchor_dist_m.goalkeeper | 1.11 | 1.11 | **1.11** |
| attacking.anchor_dist_m.midfielder | 15.68 | 16.46 | **16.07** |
| attacking.anchor_dist_shape_m.defender | 5.57 | 5.82 | **5.69** |
| attacking.anchor_dist_shape_m.forward | 9.75 | 10.19 | **9.97** |
| attacking.anchor_dist_shape_m.midfielder | 10.67 | 11.42 | **11.05** |
| attacking.bbox_area_m2 | 309.8 | 317.1 | **313.5** |
| attacking.bbox_depth_m | 18.92 | 18.97 | **18.95** |
| attacking.bbox_width_m | 15.91 | 16.20 | **16.06** |
| attacking.length_m | 18.92 | 18.97 | **18.95** |
| attacking.nearest_mate_mean_m | 10.26 | 10.31 | **10.29** |
| attacking.nearest_mate_p10_m | 3.94 | 3.81 | **3.87** |
| attacking.pct_of_open_play | 49.64 | 50.36 | **50** |
| attacking.stretch_m | 9.12 | 9.22 | **9.17** |
| attacking.width_m | 15.91 | 16.20 | **16.06** |
| defending.anchor_dist_m.defender | 8.05 | 7.67 | **7.86** |
| defending.anchor_dist_m.forward | 14.81 | 14.54 | **14.67** |
| defending.anchor_dist_m.goalkeeper | 1.38 | 1.33 | **1.35** |
| defending.anchor_dist_m.midfielder | 14.41 | 14.66 | **14.54** |
| defending.anchor_dist_shape_m.defender | 8.11 | 7.79 | **7.95** |
| defending.anchor_dist_shape_m.forward | 9.66 | 9.69 | **9.67** |
| defending.anchor_dist_shape_m.midfielder | 9.40 | 9.97 | **9.69** |
| defending.bbox_area_m2 | 246.3 | 252.7 | **249.5** |
| defending.bbox_depth_m | 15.39 | 15.62 | **15.51** |
| defending.bbox_width_m | 15.28 | 15.62 | **15.45** |
| defending.length_m | 15.39 | 15.62 | **15.51** |
| defending.line_x_std_m | 4.40 | 4.67 | **4.53** |
| defending.line_x_variance_m2 | 29.58 | 32.90 | **31.24** |
| defending.nearest_mate_mean_m | 9.16 | 9.36 | **9.26** |
| defending.nearest_mate_p10_m | 3.67 | 3.83 | **3.75** |
| defending.pct_of_open_play | 50.36 | 49.64 | **50** |
| defending.pct_outfield_behind_ball | 63.27 | 65.70 | **64.48** |
| defending.stretch_m | 7.97 | 8.10 | **8.03** |
| defending.swarm2_pct | 2.26 | 2.26 | **2.26** |
| defending.swarm3_pct | 0.01 | 0.02 | **0.01** |
| defending.width_m | 15.28 | 15.62 | **15.45** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 40.11 | 41.22 | **40.67** |
| counterpress_pct | 48.26 | 48.32 | **48.29** |
| forward_recovery_speed_mps_0_5s | 5.92 | 6.06 | **5.99** |
| forward_sprint_share_0_5s | 49.23 | 52.03 | **50.63** |
| forward_sprint_share_0_5s_7mps | 37.95 | 40.37 | **39.16** |
| forwards_staying_high_mean | 0.87 | 0.85 | **0.86** |
| in_shape_at_turnover_pct | 44.36 | 46.42 | **45.39** |
| mid_recovery_speed_mps_0_5s | 6.21 | 6.26 | **6.24** |
| mid_sprint_share_0_5s | 55.72 | 56.14 | **55.93** |
| mid_sprint_share_0_5s_7mps | 44.72 | 45.42 | **45.07** |
| outfield_stamina_end_permille | 974.3 | 971.5 | **972.9** |
| pct_outfield_behind_ball_at_3s | 61.55 | 66.45 | **64.00** |
| pct_outfield_behind_ball_at_6s | 62.83 | 62.48 | **62.66** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 13.93 | 13.73 | **13.83** |
| time_to_shape_s | 0.85 | 0.92 | **0.89** |
| time_to_shape_static_capped_pct | 0.38 | 0 | **0.19** |
| time_to_shape_static_excluded_pct | 27.80 | 26.12 | **26.96** |
| time_to_shape_static_s | 0.69 | 0.83 | **0.76** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.46 | 22.98 | **22.72** |
| cluster_pct | 4.68 | 5.14 | **4.91** |
| depth_m | 19.11 | 19.00 | **19.05** |
| forward_options_mean | 0.23 | 0.18 | **0.21** |
| nearest_option_dist_m | 12.46 | 12.55 | **12.51** |
| open_options_mean | 1.25 | 1.22 | **1.24** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 62.14 | 62.37 | **62.25** |
| passes_completed_tracked | 180.2 | 185.3 | **182.8** |
| release_pass_completed_pct | 63.44 | 61.98 | **62.71** |
| releases_per_10min | 38.56 | 38.89 | **38.72** |
| run_abandon_per_10min | 0.22 | 0.44 | **0.33** |
| runs_in_behind_per_10min | 4 | 6.33 | **5.17** |
| ticks_with_le1_option_pct | 57.65 | 58.04 | **57.84** |
| width_m | 15.84 | 16.12 | **15.98** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.24 | 13.22 | **13.23** |
| accel_gt10_pct | 50.03 | 49.51 | **49.77** |
| accel_mean_mps2 | 13.12 | 13.10 | **13.11** |
| class_time_pct.0 | 12.69 | 12.72 | **12.71** |
| class_time_pct.1 | 9.16 | 8.90 | **9.03** |
| class_time_pct.2 | 60.19 | 60.38 | **60.29** |
| class_time_pct.3 | 17.96 | 17.99 | **17.98** |
| dspeed_max_mps_per_tick | 6.30 | 6.30 | **6.30** |
| heading_change_p95_deg_per_tick_gt3mps | 4.65 | 4.64 | **4.64** |
| heading_change_pct.0_10 | 97.94 | 97.89 | **97.91** |
| heading_change_pct.10_45 | 2.05 | 2.10 | **2.08** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 15.69 | 15.44 | **15.56** |
| lateral_accel_mean_mps2 | 8.74 | 8.75 | **8.74** |
| reversals_per_player_min | 0.01 | 0.02 | **0.01** |
| side_flips_by_class.0_per_player_min | 114.1 | 117.1 | **115.6** |
| side_flips_by_class.0_share_pct | 40.21 | 42.16 | **41.19** |
| side_flips_by_class.1_per_player_min | 33.78 | 33.44 | **33.61** |
| side_flips_by_class.1_share_pct | 8.58 | 8.43 | **8.50** |
| side_flips_by_class.2_per_player_min | 24.76 | 23.26 | **24.01** |
| side_flips_by_class.2_share_pct | 41.36 | 39.78 | **40.57** |
| side_flips_by_class.3_per_player_min | 19.79 | 18.89 | **19.34** |
| side_flips_by_class.3_share_pct | 9.85 | 9.62 | **9.74** |
| side_flips_cause.desired_per_player_min | 16.19 | 16.19 | **16.19** |
| side_flips_cause.filter_per_player_min | 15.78 | 15.37 | **15.57** |
| side_flips_cause.limiter_per_player_min | 1.55 | 1.43 | **1.49** |
| side_flips_cause.sampler_per_player_min | 2.52 | 2.32 | **2.42** |
| side_flips_per_player_min | 36.03 | 35.32 | **35.67** |
| side_flips_schmitt_per_player_min | 47.61 | 46.67 | **47.14** |
| side_flips_speed_ge3_per_player_min | 45.90 | 45.26 | **45.58** |
| side_flips_speed_lt3_per_player_min | 15.13 | 14.28 | **14.70** |
| speed_oscillation_pct | 5.45 | 5.43 | **5.44** |
| turn_rate_mean_deg_per_s | 113.2 | 112.4 | **112.8** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.05 | 0.05 | **0.05** |
| any.depth_mean_m | 0.03 | 0.03 | **0.03** |
| any.events_per_min | 0.04 | 0.04 | **0.04** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.04 | 0.04 | **0.04** |
| any.ticks_per_min | 0.11 | 0.11 | **0.11** |
| correction_vel_corrected_p50_mps | 0.39 | 0.38 | **0.38** |
| correction_vel_corrected_p99_mps | 12.68 | 12.89 | **12.79** |
| correction_vel_corrected_pct | 0.10 | 0.10 | **0.10** |
| correction_vel_max_mps | 13.84 | 13.75 | **13.79** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.06 | 0.06 | **0.06** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.02 | 0.02 | **0.02** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0.01 | 0.01 | **0.01** |
| opponent.ticks_per_min | 0.08 | 0.08 | **0.08** |
| teammate.depth_max_m | 0 | 0.05 | **0.02** |
| teammate.depth_mean_m | 0 | 0.04 | **0.02** |
| teammate.events_per_min | 0 | 0.02 | **0.01** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.03 | **0.02** |
| teammate.ticks_per_min | 0 | 0.03 | **0.02** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 3.50 | 3.50 | **3.50** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 4.91 | 4.91 | **4.91** |
| depth.mean_cm | 8.82 | 8.82 | **8.82** |
| depth.onset_closing_speed_mean_mps | 7.03 | 7.03 | **7.03** |
| depth.onset_closing_speed_shallow_mean_mps | 7.03 | 7.03 | **7.03** |
| depth.restart_onset_episodes_per_10min | 0.22 | 0.22 | **0.22** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.22 | 0.22 | **0.22** |
| depth.ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 32.66 | 32.82 | **32.74** |
| dual_chaser_pct_of_loose | 21.42 | 20.65 | **21.04** |
| dual_chaser_ticks_per_min | 413.1 | 398.4 | **405.8** |
| engagers3_pct_of_carrier_ticks | 0.24 | 0.22 | **0.23** |
| engagers3_ticks_per_min | 2.02 | 1.92 | **1.97** |
| mark_steal_per_defender_min | 0.07 | 0.11 | **0.09** |
| max_simultaneous_chasers | 4.22 | 4 | **4.11** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 2.11 | 4.11 | **3.11** |
| headers_clear | 0.33 | 0.56 | **0.44** |
| headers_pass | 1 | 2.11 | **1.56** |
| headers_shot | 0.78 | 1.44 | **1.11** |
| jumps_gk | 5.11 | 3.89 | **4.50** |
| jumps_outfield | 7.11 | 8.44 | **7.78** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 18.95 | 15.51 | 31-46 |
| width_m | 16.06 | 15.45 | 35-48 |
| stretch_m | 9.17 | 8.03 | 7-16 |
| nearest_mate_mean_m | 10.29 | 9.26 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.87 | 3.75 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 legendary vs legendary (10 min x 9 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 9 --seed-base 4 --minutes 10 --home-difficulty legendary --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `6caf893f24f894f2` | |
| 5 | `232d7ad391661878` | |
| 6 | `efaf3fed68b58cb0` | |
| 7 | `e3b762de4ab3ef28` | |
| 8 | `2d7d2b38fe520142` | |
| 9 | `f3b016ac4f8175a8` | |
| 10 | `2eab29088a771f66` | |
| 11 | `de6269a2a90d4c56` | |
| 12 | `ac945d86183b9633` | |

Match meta (mean over seeds): goals_total = 4.44, open_play_minutes = 10.01, open_play_pct_of_ticks = 94.16, shots_total = 13.67, ticks_simulated = 38274.6

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.67 | 2.22 | **1.94** |
| goals | 2.22 | 2.22 | **2.22** |
| offsides | 0.67 | 0.44 | **0.56** |
| passes_completed_pct | 86.93 | 88.34 | **87.63** |
| possession_pct | 49.40 | 50.60 | **50** |
| shots | 6.22 | 7.44 | **6.83** |
| shots_on_target | 4.22 | 4 | **4.11** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 6.22 | 7.44 | **6.83** |
| goals_per_shot | 0.37 | 0.30 | **0.34** |
| mean_distance_m | 9.62 | 9.55 | **9.59** |
| outside_box_pct | 25.22 | 21.94 | **23.58** |
| penalties | 0.22 | 0.11 | **0.17** |
| per_10min | 6.22 | 7.44 | **6.83** |
| sot_pct | 70.40 | 54.47 | **62.44** |
| xg | 1.59 | 1.80 | **1.70** |
| xg_per_10min | 1.59 | 1.80 | **1.69** |
| xg_per_shot | 0.25 | 0.24 | **0.25** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 216.1 | 223.8 | **220.0** |
| clearances_per_10min | 3.11 | 1.67 | **2.39** |
| completion.ground_pct | 91.52 | 92.72 | **92.12** |
| completion.lofted_pct | 47.50 | 44.33 | **45.91** |
| completion.switch_pct | 45.62 | 41.35 | **43.49** |
| completion.through_pct | 82.99 | 86.10 | **84.54** |
| completion_pct | 86.85 | 88.61 | **87.73** |
| forward_share_pct | 47.78 | 48.27 | **48.02** |
| ground_share_pct | 56.75 | 58.95 | **57.85** |
| intercepted_pct | 8.96 | 7.83 | **8.40** |
| lofted_share_pct | 2.82 | 2.98 | **2.90** |
| mean_length_m | 12.66 | 12.06 | **12.36** |
| restart_passes_per_10min | 12.10 | 12.54 | **12.32** |
| switch_share_pct | 1.49 | 1.56 | **1.52** |
| through_share_pct | 40.43 | 38.08 | **39.25** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 16.54 | 17.54 | **17.04** |
| interceptions_per_10min | 17.43 | 19.20 | **18.32** |
| tackle_attempts_per_10min | 44.74 | 39.08 | **41.91** |
| tackle_success_pct | 67.34 | 65.55 | **66.44** |
| tackles_won_per_10min | 30.08 | 25.65 | **27.87** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.29 | 0.30 | **0.30** |
| closing_down_median_s | 0.07 | 0.05 | **0.06** |
| closing_down_unpressed_pct | 49.72 | 50.05 | **49.88** |
| pressure_share_pct | 31.91 | 32.15 | **32.03** |
| receptions_per_10min | 250.0 | 240.1 | **245.1** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 3.02 | 6.59 | **4.80** |
| goals_within_10s_per_10min | 0.44 | 0.67 | **0.55** |
| high_turnovers_won_per_10min | 9.54 | 8.99 | **9.27** |
| shot_pct_of_high_turnovers | 11.76 | 19.19 | **15.47** |
| shots_within_10s_per_10min | 1.22 | 2.11 | **1.66** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.67 | 1.33 | **1.50** |
| blue_cards | 0.11 | 0 | **0.06** |
| fouls | 1.67 | 2.22 | **1.94** |
| fouls.challenge_per_10min | 1.11 | 1.78 | **1.44** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0.22 | **0.28** |
| fouls.impeding_per_10min | 0.22 | 0.22 | **0.22** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.67 | 2.22 | **1.94** |
| fouls_per_yellow | 1.75 | 3.75 | **2.75** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.22 | 0.11 | **0.17** |
| penalties_conceded | 0.11 | 0.22 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.33 | 0.44 | **0.39** |
| yellow_cards_per_10min | 0.33 | 0.44 | **0.39** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 26.75 | 27.65 | **27.20** |
| controlled_player_episodes_per_10min | 100.7 | 98.14 | **99.42** |
| episodes_per_10min | 150.1 | 150.1 | **150.1** |
| initiated_per_10min | 76.82 | 73.28 | **75.05** |
| off_ball_episodes_per_10min | 95.70 | 95.70 | **95.70** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 43.52 | 62.04 | **52.78** |
| catches | 1.44 | 1.78 | **1.61** |
| claims_non_save | 0.67 | 1.11 | **0.89** |
| dive.count | 5.11 | 4 | **4.56** |
| dive.down_max_ticks | 43.11 | 37.44 | **40.28** |
| dive.down_mean_ticks | 21.14 | 25.81 | **23.47** |
| dive.duration_max_ticks | 62.78 | 58.89 | **60.83** |
| dive.duration_mean_ticks | 36.26 | 36.47 | **36.37** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.22 | 0.11 | **0.17** |
| dive.in_goal_scored_pct | 20.19 | 19.10 | **19.64** |
| dive.live_ball_down.airborne_ticks_per_10min | 53.51 | 43.62 | **48.57** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 59.83 | 46.17 | **53.00** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 6.77 | 9.55 | **8.16** |
| dive.live_ball_down_ticks | 66.67 | 55.78 | **61.22** |
| dive.live_ball_down_ticks_per_10min | 66.60 | 55.72 | **61.16** |
| dive.per_10min | 5.11 | 4.00 | **4.55** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 74.51 | 67.27 | **70.89** |
| excursion_mean_s | 0.22 | 0.16 | **0.19** |
| excursions_gt1s_per_10min | 0.11 | 0 | **0.06** |
| gathers | 2.11 | 2.89 | **2.50** |
| goals_conceded | 2.22 | 2.22 | **2.22** |
| goals_conceded_gk_gt3m_off_line | 1.67 | 1.67 | **1.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.42 | 1.29 | **1.35** |
| hands.hold_mean_s | 1.52 | 1.13 | **1.32** |
| hands.holds | 1.67 | 2.33 | **2** |
| line_dist_at_conceded_shot_mean_m | 2.79 | 3.49 | **3.14** |
| line_dist_max_m | 5.74 | 5.60 | **5.67** |
| line_dist_mean_m | 3.10 | 3.10 | **3.10** |
| parries | 1.44 | 0.56 | **1** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.04 | 0.05 | **0.04** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.67 | 1.67 | **1.17** |
| rush_per_10min | 0.67 | 1.67 | **1.17** |
| saves | 3 | 2.44 | **2.72** |
| tips_over | 0.11 | 0.11 | **0.11** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.56 | 9.15 | **8.86** |
| attacking.anchor_dist_m.forward | 12.33 | 12.65 | **12.49** |
| attacking.anchor_dist_m.goalkeeper | 1.12 | 1.11 | **1.12** |
| attacking.anchor_dist_m.midfielder | 15.02 | 16.03 | **15.53** |
| attacking.anchor_dist_shape_m.defender | 5.50 | 5.97 | **5.73** |
| attacking.anchor_dist_shape_m.forward | 9.92 | 10.37 | **10.14** |
| attacking.anchor_dist_shape_m.midfielder | 10.37 | 11.18 | **10.78** |
| attacking.bbox_area_m2 | 327.4 | 317.8 | **322.6** |
| attacking.bbox_depth_m | 18.93 | 18.64 | **18.79** |
| attacking.bbox_width_m | 16.78 | 16.46 | **16.62** |
| attacking.length_m | 18.93 | 18.64 | **18.79** |
| attacking.nearest_mate_mean_m | 10.52 | 10.26 | **10.39** |
| attacking.nearest_mate_p10_m | 4.00 | 3.81 | **3.90** |
| attacking.pct_of_open_play | 50.14 | 49.86 | **50** |
| attacking.stretch_m | 9.35 | 9.20 | **9.27** |
| attacking.width_m | 16.78 | 16.46 | **16.62** |
| defending.anchor_dist_m.defender | 8.01 | 8.12 | **8.06** |
| defending.anchor_dist_m.forward | 14.91 | 14.45 | **14.68** |
| defending.anchor_dist_m.goalkeeper | 1.37 | 1.34 | **1.35** |
| defending.anchor_dist_m.midfielder | 13.83 | 14.41 | **14.12** |
| defending.anchor_dist_shape_m.defender | 7.96 | 8.05 | **8.01** |
| defending.anchor_dist_shape_m.forward | 10.09 | 9.96 | **10.02** |
| defending.anchor_dist_shape_m.midfielder | 9.35 | 10.08 | **9.72** |
| defending.bbox_area_m2 | 243.6 | 247.5 | **245.5** |
| defending.bbox_depth_m | 15.25 | 15.31 | **15.28** |
| defending.bbox_width_m | 15.34 | 15.49 | **15.41** |
| defending.length_m | 15.25 | 15.31 | **15.28** |
| defending.line_x_std_m | 4.55 | 4.56 | **4.55** |
| defending.line_x_variance_m2 | 30.93 | 30.75 | **30.84** |
| defending.nearest_mate_mean_m | 9.08 | 9.16 | **9.12** |
| defending.nearest_mate_p10_m | 3.24 | 3.26 | **3.25** |
| defending.pct_of_open_play | 49.86 | 50.14 | **50** |
| defending.pct_outfield_behind_ball | 65.05 | 65.37 | **65.21** |
| defending.stretch_m | 7.97 | 8.01 | **7.99** |
| defending.swarm2_pct | 4.01 | 3.35 | **3.68** |
| defending.swarm3_pct | 0 | 0.00 | **0.00** |
| defending.width_m | 15.34 | 15.49 | **15.41** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 38.75 | 39.75 | **39.25** |
| counterpress_pct | 47.98 | 48.45 | **48.22** |
| forward_recovery_speed_mps_0_5s | 6.09 | 6.17 | **6.13** |
| forward_sprint_share_0_5s | 52.80 | 53.62 | **53.21** |
| forward_sprint_share_0_5s_7mps | 40.61 | 42.48 | **41.55** |
| forwards_staying_high_mean | 0.87 | 0.83 | **0.85** |
| in_shape_at_turnover_pct | 39.59 | 41.71 | **40.65** |
| mid_recovery_speed_mps_0_5s | 6.15 | 6.21 | **6.18** |
| mid_sprint_share_0_5s | 54.39 | 55.13 | **54.76** |
| mid_sprint_share_0_5s_7mps | 43.53 | 44.40 | **43.97** |
| outfield_stamina_end_permille | 978.1 | 969.4 | **973.8** |
| pct_outfield_behind_ball_at_3s | 64.19 | 64.43 | **64.31** |
| pct_outfield_behind_ball_at_6s | 61.29 | 61.93 | **61.61** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 12.24 | 16.65 | **14.45** |
| time_to_shape_s | 0.99 | 0.82 | **0.91** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 23.12 | 26.21 | **24.66** |
| time_to_shape_static_s | 0.97 | 0.71 | **0.84** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.19 | 21.74 | **21.47** |
| cluster_pct | 3.10 | 5.14 | **4.12** |
| depth_m | 19.27 | 18.89 | **19.08** |
| forward_options_mean | 0.26 | 0.22 | **0.24** |
| nearest_option_dist_m | 12.64 | 12.51 | **12.57** |
| open_options_mean | 1.23 | 1.19 | **1.21** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 63.42 | 65.83 | **64.62** |
| passes_completed_tracked | 186.1 | 195.6 | **190.8** |
| release_pass_completed_pct | 62.24 | 65.16 | **63.70** |
| releases_per_10min | 42.74 | 35.98 | **39.36** |
| run_abandon_per_10min | 0.11 | 0.44 | **0.28** |
| runs_in_behind_per_10min | 7.77 | 6.44 | **7.11** |
| ticks_with_le1_option_pct | 58.10 | 60.52 | **59.31** |
| width_m | 16.65 | 16.25 | **16.45** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.49 | 13.66 | **13.57** |
| accel_gt10_pct | 51.14 | 51.21 | **51.18** |
| accel_mean_mps2 | 13.38 | 13.52 | **13.45** |
| class_time_pct.0 | 12.85 | 12.86 | **12.85** |
| class_time_pct.1 | 9.95 | 9.71 | **9.83** |
| class_time_pct.2 | 59.58 | 59.56 | **59.57** |
| class_time_pct.3 | 17.62 | 17.87 | **17.74** |
| dspeed_max_mps_per_tick | 6.10 | 6.45 | **6.27** |
| heading_change_p95_deg_per_tick_gt3mps | 4.70 | 4.74 | **4.72** |
| heading_change_pct.0_10 | 97.82 | 97.78 | **97.80** |
| heading_change_pct.10_45 | 2.17 | 2.21 | **2.19** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 16.10 | 16.29 | **16.19** |
| lateral_accel_mean_mps2 | 8.96 | 9.12 | **9.04** |
| reversals_per_player_min | 0.02 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 116.5 | 119.1 | **117.8** |
| side_flips_by_class.0_share_pct | 40.26 | 40.78 | **40.52** |
| side_flips_by_class.1_per_player_min | 35.11 | 36.73 | **35.92** |
| side_flips_by_class.1_share_pct | 9.39 | 9.53 | **9.46** |
| side_flips_by_class.2_per_player_min | 25.24 | 24.79 | **25.01** |
| side_flips_by_class.2_share_pct | 40.42 | 39.31 | **39.87** |
| side_flips_by_class.3_per_player_min | 21.01 | 21.86 | **21.43** |
| side_flips_by_class.3_share_pct | 9.93 | 10.38 | **10.15** |
| side_flips_cause.desired_per_player_min | 16.26 | 16.87 | **16.56** |
| side_flips_cause.filter_per_player_min | 16.44 | 16.27 | **16.35** |
| side_flips_cause.limiter_per_player_min | 1.89 | 1.77 | **1.83** |
| side_flips_cause.sampler_per_player_min | 2.60 | 2.66 | **2.63** |
| side_flips_per_player_min | 37.19 | 37.56 | **37.38** |
| side_flips_schmitt_per_player_min | 48.64 | 48.80 | **48.72** |
| side_flips_speed_ge3_per_player_min | 47.25 | 47.85 | **47.55** |
| side_flips_speed_lt3_per_player_min | 15.92 | 15.77 | **15.85** |
| speed_oscillation_pct | 5.33 | 5.48 | **5.40** |
| turn_rate_mean_deg_per_s | 116.4 | 117.0 | **116.7** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.15 | 0.15 | **0.15** |
| any.depth_mean_m | 0.13 | 0.13 | **0.13** |
| any.events_per_min | 0.13 | 0.13 | **0.13** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.12 | 0.12 | **0.12** |
| any.ticks_per_min | 0.14 | 0.14 | **0.14** |
| correction_vel_corrected_p50_mps | 0.34 | 0.34 | **0.34** |
| correction_vel_corrected_p99_mps | 12.60 | 12.83 | **12.71** |
| correction_vel_corrected_pct | 0.13 | 0.13 | **0.13** |
| correction_vel_max_mps | 14.03 | 14.09 | **14.06** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.07 | 0.08 | **0.07** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.01 | 0.01 | **0.01** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.01 | 0.01 | **0.01** |
| teammate.depth_max_m | 0.10 | 0.12 | **0.11** |
| teammate.depth_mean_m | 0.10 | 0.11 | **0.10** |
| teammate.events_per_min | 0.06 | 0.07 | **0.06** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.06 | 0.07 | **0.06** |
| teammate.ticks_per_min | 0.06 | 0.08 | **0.07** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 1 | 1 | **1** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 14.67 | 14.67 | **14.67** |
| depth.mean_cm | 17.31 | 17.31 | **17.31** |
| depth.onset_closing_speed_mean_mps | 11.65 | 11.65 | **11.65** |
| depth.onset_closing_speed_shallow_mean_mps | 11.65 | 11.65 | **11.65** |
| depth.restart_onset_episodes_per_10min | 1.22 | 1.22 | **1.22** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1.22 | 1.22 | **1.22** |
| depth.ticks_gt5cm_per_10min | 1.22 | 1.22 | **1.22** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 31.61 | 32.08 | **31.84** |
| dual_chaser_pct_of_loose | 20.48 | 21.05 | **20.77** |
| dual_chaser_ticks_per_min | 413.4 | 425.2 | **419.3** |
| engagers3_pct_of_carrier_ticks | 0.05 | 0.20 | **0.12** |
| engagers3_ticks_per_min | 0.42 | 1.51 | **0.97** |
| mark_steal_per_defender_min | 0.08 | 0.06 | **0.07** |
| max_simultaneous_chasers | 4.11 | 4 | **4.06** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4.78 | 2.78 | **3.78** |
| headers_clear | 1 | 0.44 | **0.72** |
| headers_pass | 2.22 | 1.33 | **1.78** |
| headers_shot | 1.56 | 1 | **1.28** |
| jumps_gk | 5.22 | 3.44 | **4.33** |
| jumps_outfield | 8.89 | 8.56 | **8.72** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 18.79 | 15.28 | 31-46 |
| width_m | 16.62 | 15.41 | 35-48 |
| stretch_m | 9.27 | 7.99 | 7-16 |
| nearest_mate_mean_m | 10.39 | 9.12 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.90 | 3.25 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 11v11 amateur vs amateur (10 min x 9 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 9 --seed-base 4 --minutes 10 --home-difficulty amateur --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `6f7f22dc4a35a32e` | |
| 5 | `6d5dfc3aa82d670f` | |
| 6 | `7e5d27d71e9de4a8` | |
| 7 | `a2a33e31e1b5f098` | |
| 8 | `41594f04e0b682cc` | |
| 9 | `72bd9c7d4f5748ff` | |
| 10 | `8008bbe36db47d85` | |
| 11 | `3f0128fdb095725f` | |
| 12 | `7d42ecf644e699e6` | |

Match meta (mean over seeds): goals_total = 1.33, open_play_minutes = 10.01, open_play_pct_of_ticks = 97.46, shots_total = 13.33, ticks_simulated = 36975.2

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.78 | 0.78 | **0.78** |
| goals | 0.67 | 0.67 | **0.67** |
| offsides | 0.11 | 0 | **0.06** |
| passes_completed_pct | 82.33 | 83.13 | **82.73** |
| possession_pct | 48.55 | 51.45 | **50** |
| shots | 5.89 | 7.44 | **6.67** |
| shots_on_target | 1.67 | 1.89 | **1.78** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5.89 | 7.44 | **6.67** |
| goals_per_shot | 0.15 | 0.08 | **0.12** |
| mean_distance_m | 14.51 | 13.68 | **14.09** |
| outside_box_pct | 10.27 | 9.21 | **9.74** |
| penalties | 0.11 | 0 | **0.06** |
| per_10min | 5.89 | 7.44 | **6.66** |
| sot_pct | 30.08 | 25.96 | **28.02** |
| xg | 0.92 | 1.21 | **1.06** |
| xg_per_10min | 0.92 | 1.21 | **1.06** |
| xg_per_shot | 0.17 | 0.16 | **0.16** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 135.8 | 144.5 | **140.2** |
| clearances_per_10min | 3.89 | 3.22 | **3.55** |
| completion.ground_pct | 87.16 | 89.57 | **88.37** |
| completion.lofted_pct | 37.91 | 34.00 | **35.95** |
| completion.switch_pct | 0 | 0 | **0** |
| completion.through_pct | 80.66 | 83.55 | **82.10** |
| completion_pct | 77.33 | 79.02 | **78.17** |
| forward_share_pct | 68.86 | 66.93 | **67.90** |
| ground_share_pct | 61.12 | 61.05 | **61.09** |
| intercepted_pct | 19.89 | 17.78 | **18.83** |
| lofted_share_pct | 17.12 | 16.36 | **16.74** |
| mean_length_m | 15.61 | 15.21 | **15.41** |
| restart_passes_per_10min | 6.89 | 5.99 | **6.44** |
| switch_share_pct | 0.23 | 0.15 | **0.19** |
| through_share_pct | 21.76 | 22.59 | **22.17** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 20.87 | 20.10 | **20.49** |
| interceptions_per_10min | 25.65 | 26.98 | **26.31** |
| tackle_attempts_per_10min | 5.89 | 5.22 | **5.55** |
| tackle_success_pct | 88.74 | 75.25 | **81.99** |
| tackles_won_per_10min | 5.22 | 4.33 | **4.78** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.39 | 0.39 | **0.39** |
| closing_down_median_s | 0.11 | 0.11 | **0.11** |
| closing_down_unpressed_pct | 49.83 | 50.75 | **50.29** |
| pressure_share_pct | 35.31 | 34.51 | **34.91** |
| receptions_per_10min | 154.1 | 146.2 | **150.1** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 4.37 | 2.13 | **3.25** |
| goals_within_10s_per_10min | 0.33 | 0.33 | **0.33** |
| high_turnovers_won_per_10min | 7.44 | 10.55 | **9.00** |
| shot_pct_of_high_turnovers | 30.16 | 27.75 | **28.96** |
| shots_within_10s_per_10min | 2.22 | 3.44 | **2.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.22 | 0.56 | **0.39** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.78 | 0.78 | **0.78** |
| fouls.challenge_per_10min | 0.44 | 0.44 | **0.44** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.78 | 0.78 | **0.78** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.11 | 0 | **0.06** |
| penalties_conceded | 0 | 0.11 | **0.06** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 9.88 | 11.66 | **10.77** |
| controlled_player_episodes_per_10min | 80.71 | 81.49 | **81.10** |
| episodes_per_10min | 112.6 | 112.6 | **112.6** |
| initiated_per_10min | 59.40 | 53.17 | **56.29** |
| off_ball_episodes_per_10min | 91.04 | 91.04 | **91.04** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 50 | 50 | **50** |
| catches | 1 | 0.67 | **0.83** |
| claims_non_save | 0.22 | 0.56 | **0.39** |
| dive.count | 2.11 | 1.89 | **2** |
| dive.down_max_ticks | 39.22 | 16.44 | **27.83** |
| dive.down_mean_ticks | 28.85 | 17.66 | **23.26** |
| dive.duration_max_ticks | 56.22 | 26.78 | **41.50** |
| dive.duration_mean_ticks | 44.60 | 30.89 | **37.74** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 12.04 | 33.33 | **22.69** |
| dive.live_ball_down.airborne_ticks_per_10min | 25.42 | 24.65 | **25.03** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 29.41 | 26.98 | **28.20** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 6.66 | 4.78 | **5.72** |
| dive.live_ball_down_ticks | 36.11 | 31.78 | **33.94** |
| dive.live_ball_down_ticks_per_10min | 36.08 | 31.76 | **33.92** |
| dive.per_10min | 2.11 | 1.89 | **2.00** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 87.75 | 63.03 | **75.39** |
| excursion_mean_s | 0.90 | 0.85 | **0.87** |
| excursions_gt1s_per_10min | 1.66 | 1.22 | **1.44** |
| gathers | 1.22 | 1.22 | **1.22** |
| goals_conceded | 0.67 | 0.67 | **0.67** |
| goals_conceded_gk_gt3m_off_line | 0.44 | 0.44 | **0.44** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.36 | 0.52 | **0.94** |
| hands.hold_mean_s | 1.37 | 1.02 | **1.19** |
| hands.holds | 1.11 | 0.78 | **0.94** |
| line_dist_at_conceded_shot_mean_m | 2.51 | 1.58 | **2.05** |
| line_dist_max_m | 7.49 | 8.84 | **8.16** |
| line_dist_mean_m | 4.45 | 4.55 | **4.50** |
| parries | 0.78 | 0.89 | **0.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.84 | 0.95 | **0.89** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 5.56 | 6.56 | **6.06** |
| rush_per_10min | 5.55 | 6.55 | **6.05** |
| saves | 1.89 | 1.78 | **1.83** |
| tips_over | 0.11 | 0.22 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.33 | 21.64 | **20.48** |
| attacking.anchor_dist_m.forward | 24.31 | 20.60 | **22.46** |
| attacking.anchor_dist_m.goalkeeper | 2.19 | 2.25 | **2.22** |
| attacking.anchor_dist_m.midfielder | 18.06 | 17.97 | **18.01** |
| attacking.anchor_dist_shape_m.defender | 15.36 | 15.43 | **15.39** |
| attacking.anchor_dist_shape_m.forward | 17.00 | 15.01 | **16.01** |
| attacking.anchor_dist_shape_m.midfielder | 10.42 | 10.76 | **10.59** |
| attacking.bbox_area_m2 | 1890.7 | 1947.9 | **1919.3** |
| attacking.bbox_depth_m | 41.62 | 41.25 | **41.43** |
| attacking.bbox_width_m | 44.25 | 45.78 | **45.01** |
| attacking.length_m | 41.62 | 41.25 | **41.43** |
| attacking.nearest_mate_mean_m | 12.01 | 12.24 | **12.12** |
| attacking.nearest_mate_p10_m | 5.88 | 6.03 | **5.95** |
| attacking.pct_of_open_play | 49.54 | 50.46 | **50** |
| attacking.stretch_m | 19.22 | 19.54 | **19.38** |
| attacking.width_m | 44.25 | 45.78 | **45.01** |
| defending.anchor_dist_m.defender | 16.64 | 19.69 | **18.17** |
| defending.anchor_dist_m.forward | 28.14 | 24.80 | **26.47** |
| defending.anchor_dist_m.goalkeeper | 2.51 | 2.51 | **2.51** |
| defending.anchor_dist_m.midfielder | 18.24 | 18.55 | **18.40** |
| defending.anchor_dist_shape_m.defender | 15.85 | 16.27 | **16.06** |
| defending.anchor_dist_shape_m.forward | 18.37 | 16.91 | **17.64** |
| defending.anchor_dist_shape_m.midfielder | 9.47 | 10.31 | **9.89** |
| defending.bbox_area_m2 | 1377.0 | 1428.8 | **1402.9** |
| defending.bbox_depth_m | 35.82 | 35.96 | **35.89** |
| defending.bbox_width_m | 36.83 | 37.65 | **37.24** |
| defending.length_m | 35.82 | 35.96 | **35.89** |
| defending.line_x_std_m | 4.77 | 5.07 | **4.92** |
| defending.line_x_variance_m2 | 46.12 | 48.87 | **47.49** |
| defending.nearest_mate_mean_m | 10.42 | 10.55 | **10.49** |
| defending.nearest_mate_p10_m | 5.67 | 5.72 | **5.70** |
| defending.pct_of_open_play | 50.46 | 49.54 | **50** |
| defending.pct_outfield_behind_ball | 71.73 | 71.91 | **71.82** |
| defending.stretch_m | 16.18 | 16.39 | **16.28** |
| defending.swarm2_pct | 0.16 | 0.20 | **0.18** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 36.83 | 37.65 | **37.24** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 21.54 | 20.87 | **21.21** |
| counterpress_pct | 41.25 | 51.62 | **46.44** |
| forward_recovery_speed_mps_0_5s | 6.79 | 7.03 | **6.91** |
| forward_sprint_share_0_5s | 63.54 | 67.71 | **65.62** |
| forward_sprint_share_0_5s_7mps | 54.62 | 58.71 | **56.66** |
| forwards_staying_high_mean | 1.61 | 1.44 | **1.53** |
| in_shape_at_turnover_pct | 43.37 | 45.48 | **44.42** |
| mid_recovery_speed_mps_0_5s | 6.05 | 6.05 | **6.05** |
| mid_sprint_share_0_5s | 53.84 | 52.92 | **53.38** |
| mid_sprint_share_0_5s_7mps | 41.89 | 41.99 | **41.94** |
| outfield_stamina_end_permille | 926.1 | 923.6 | **924.9** |
| pct_outfield_behind_ball_at_3s | 69.00 | 71.27 | **70.14** |
| pct_outfield_behind_ball_at_6s | 73.98 | 76.32 | **75.15** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 7.62 | 15.33 | **11.47** |
| time_to_shape_s | 1.52 | 1.36 | **1.44** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 19.04 | 23.68 | **21.36** |
| time_to_shape_static_s | 1.32 | 1.09 | **1.21** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.64 | 20.94 | **20.29** |
| cluster_pct | 3.84 | 4.05 | **3.94** |
| depth_m | 41.82 | 40.78 | **41.30** |
| forward_options_mean | 0.65 | 0.54 | **0.59** |
| nearest_option_dist_m | 13.02 | 13.26 | **13.14** |
| open_options_mean | 3.08 | 3.02 | **3.05** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 62.60 | 61.98 | **62.29** |
| passes_completed_tracked | 105.6 | 113.7 | **109.6** |
| release_pass_completed_pct | 8.33 | 27.78 | **18.06** |
| releases_per_10min | 2.66 | 3.11 | **2.89** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.89 | 0.55 | **0.72** |
| ticks_with_le1_option_pct | 29.09 | 30.54 | **29.82** |
| width_m | 44.71 | 46.02 | **45.37** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.74 | 9.69 | **9.71** |
| accel_gt10_pct | 33.90 | 33.59 | **33.75** |
| accel_mean_mps2 | 9.73 | 9.68 | **9.70** |
| class_time_pct.0 | 5.68 | 5.77 | **5.73** |
| class_time_pct.1 | 3.38 | 3.22 | **3.30** |
| class_time_pct.2 | 69.22 | 69.05 | **69.14** |
| class_time_pct.3 | 21.72 | 21.96 | **21.84** |
| dspeed_max_mps_per_tick | 6.70 | 6.71 | **6.71** |
| heading_change_p95_deg_per_tick_gt3mps | 3.80 | 3.73 | **3.77** |
| heading_change_pct.0_10 | 98.63 | 98.66 | **98.64** |
| heading_change_pct.10_45 | 1.36 | 1.34 | **1.35** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 5.30 | 5.14 | **5.22** |
| lateral_accel_mean_mps2 | 5.82 | 5.87 | **5.85** |
| reversals_per_player_min | 0.00 | 0.01 | **0.00** |
| side_flips_by_class.0_per_player_min | 85.77 | 87.71 | **86.74** |
| side_flips_by_class.0_share_pct | 35.83 | 37.85 | **36.84** |
| side_flips_by_class.1_per_player_min | 24.27 | 21.08 | **22.67** |
| side_flips_by_class.1_share_pct | 6.02 | 5.09 | **5.56** |
| side_flips_by_class.2_per_player_min | 9.14 | 8.77 | **8.96** |
| side_flips_by_class.2_share_pct | 46.58 | 45.34 | **45.96** |
| side_flips_by_class.3_per_player_min | 7.25 | 7.12 | **7.19** |
| side_flips_by_class.3_share_pct | 11.57 | 11.71 | **11.64** |
| side_flips_cause.desired_per_player_min | 5.05 | 5.12 | **5.08** |
| side_flips_cause.filter_per_player_min | 7.19 | 6.98 | **7.08** |
| side_flips_cause.limiter_per_player_min | 0.71 | 0.65 | **0.68** |
| side_flips_cause.sampler_per_player_min | 0.66 | 0.61 | **0.63** |
| side_flips_per_player_min | 13.60 | 13.36 | **13.48** |
| side_flips_schmitt_per_player_min | 32.40 | 32.30 | **32.35** |
| side_flips_speed_ge3_per_player_min | 15.94 | 15.70 | **15.82** |
| side_flips_speed_lt3_per_player_min | 7.69 | 7.33 | **7.51** |
| speed_oscillation_pct | 3.50 | 3.54 | **3.52** |
| turn_rate_mean_deg_per_s | 80.19 | 79.63 | **79.91** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.03 | 0.03 | **0.03** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 0.07 | 0.07 | **0.07** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.02 | 0.02 | **0.02** |
| any.ticks_per_min | 0.08 | 0.08 | **0.08** |
| correction_vel_corrected_p50_mps | 0.33 | 0.33 | **0.33** |
| correction_vel_corrected_p99_mps | 10.21 | 11.04 | **10.62** |
| correction_vel_corrected_pct | 0.04 | 0.04 | **0.04** |
| correction_vel_max_mps | 11.39 | 12.36 | **11.87** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.02 | 0.02 | **0.02** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.02 | 0.02 | **0.02** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.03 | 0.03 | **0.03** |
| teammate.depth_max_m | 0.02 | 0.00 | **0.01** |
| teammate.depth_mean_m | 0.01 | 0.00 | **0.01** |
| teammate.events_per_min | 0.03 | 0.01 | **0.02** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.02 | 0 | **0.01** |
| teammate.ticks_per_min | 0.06 | 0.01 | **0.03** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 2 | 2 | **2** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 2.51 | 2.51 | **2.51** |
| depth.mean_cm | 3.51 | 3.51 | **3.51** |
| depth.onset_closing_speed_mean_mps | 3.91 | 3.91 | **3.91** |
| depth.onset_closing_speed_shallow_mean_mps | 3.91 | 3.91 | **3.91** |
| depth.restart_onset_episodes_per_10min | 0.22 | 0.22 | **0.22** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.22 | 0.22 | **0.22** |
| depth.ticks_gt5cm_per_10min | 0.22 | 0.22 | **0.22** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 34.00 | 35.51 | **34.75** |
| dual_chaser_pct_of_loose | 16.37 | 15.85 | **16.11** |
| dual_chaser_ticks_per_min | 347.4 | 336.6 | **342.0** |
| engagers3_pct_of_carrier_ticks | 0.02 | 0.02 | **0.02** |
| engagers3_ticks_per_min | 0.13 | 0.13 | **0.13** |
| mark_steal_per_defender_min | 0.12 | 0.11 | **0.12** |
| max_simultaneous_chasers | 3.78 | 3.67 | **3.72** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 15.44 | 13.22 | **14.33** |
| headers_clear | 0.78 | 0.56 | **0.67** |
| headers_pass | 12.89 | 10.22 | **11.56** |
| headers_shot | 1.78 | 2.44 | **2.11** |
| jumps_gk | 2.22 | 1.67 | **1.94** |
| jumps_outfield | 31.67 | 30.56 | **31.11** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.43 | 35.89 | 31-46 |
| width_m | 45.01 | 37.24 | 35-48 |
| stretch_m | 19.38 (outside) | 16.28 (outside) | 7-16 |
| nearest_mate_mean_m | 12.12 | 10.49 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.95 | 5.70 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 semi_pro vs semi_pro (10 min x 9 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 9 --seed-base 4 --minutes 10 --home-difficulty semi_pro --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `131d5f3dafe4eacc` | |
| 5 | `6f270078a5541a24` | |
| 6 | `eb043d64d9d52b1d` | |
| 7 | `5af354f6697a1fba` | |
| 8 | `ad9fd98f3caf7a15` | |
| 9 | `2d7ad6ea086d1b80` | |
| 10 | `defeb79edcfa6985` | |
| 11 | `d0d17999285aba21` | |
| 12 | `32c95225323eee9e` | |

Match meta (mean over seeds): goals_total = 3.67, open_play_minutes = 10, open_play_pct_of_ticks = 95.73, shots_total = 11.22, ticks_simulated = 37607

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.22 | 1.67 | **1.44** |
| goals | 1.67 | 2 | **1.83** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 80.97 | 83.49 | **82.23** |
| possession_pct | 52.36 | 47.64 | **50** |
| shots | 6 | 5.22 | **5.61** |
| shots_on_target | 2.56 | 2.89 | **2.72** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 6 | 5.22 | **5.61** |
| goals_per_shot | 0.29 | 0.47 | **0.38** |
| mean_distance_m | 11.40 | 10.21 | **10.81** |
| outside_box_pct | 5.29 | 5.56 | **5.42** |
| penalties | 0 | 0.22 | **0.11** |
| per_10min | 6 | 5.22 | **5.61** |
| sot_pct | 43.47 | 61.35 | **52.41** |
| xg | 1.57 | 1.60 | **1.59** |
| xg_per_10min | 1.57 | 1.60 | **1.59** |
| xg_per_shot | 0.26 | 0.34 | **0.30** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 147.2 | 142.9 | **145.1** |
| clearances_per_10min | 4.78 | 6.44 | **5.61** |
| completion.ground_pct | 90.99 | 89.68 | **90.34** |
| completion.lofted_pct | 40.42 | 37.10 | **38.76** |
| completion.switch_pct | 0 | 16.67 | **8.33** |
| completion.through_pct | 87.89 | 86.72 | **87.30** |
| completion_pct | 77.84 | 76.53 | **77.19** |
| forward_share_pct | 65.02 | 67.60 | **66.31** |
| ground_share_pct | 42.36 | 37.79 | **40.07** |
| intercepted_pct | 18.86 | 19.61 | **19.23** |
| lofted_share_pct | 24.14 | 22.82 | **23.48** |
| mean_length_m | 15.92 | 16.11 | **16.02** |
| restart_passes_per_10min | 6.67 | 6.22 | **6.44** |
| switch_share_pct | 0.24 | 0.54 | **0.39** |
| through_share_pct | 33.50 | 39.39 | **36.44** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 18.67 | 23.67 | **21.17** |
| interceptions_per_10min | 27.67 | 27.78 | **27.72** |
| tackle_attempts_per_10min | 14.11 | 18.44 | **16.28** |
| tackle_success_pct | 59.43 | 54.85 | **57.14** |
| tackles_won_per_10min | 8.33 | 10.11 | **9.22** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.38 | 0.35 | **0.36** |
| closing_down_median_s | 0.03 | 0.02 | **0.03** |
| closing_down_unpressed_pct | 52.13 | 48.11 | **50.12** |
| pressure_share_pct | 31.67 | 33.11 | **32.39** |
| receptions_per_10min | 156.4 | 160.9 | **158.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 6.79 | 4.53 | **5.66** |
| goals_within_10s_per_10min | 0.56 | 0.56 | **0.56** |
| high_turnovers_won_per_10min | 7.56 | 9.89 | **8.72** |
| shot_pct_of_high_turnovers | 24.80 | 10.07 | **17.43** |
| shots_within_10s_per_10min | 1.78 | 1.22 | **1.50** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.89 | 0.44 | **0.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.22 | 1.67 | **1.44** |
| fouls.challenge_per_10min | 0.56 | 1 | **0.78** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.67 | 0.67 | **0.67** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.22 | 1.67 | **1.44** |
| fouls_per_yellow | 2.25 | 2 | **2.12** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0.22 | **0.11** |
| penalties_conceded | 0.22 | 0 | **0.11** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.33 | 0.11 | **0.22** |
| yellow_cards_per_10min | 0.33 | 0.11 | **0.22** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 15.67 | 11.56 | **13.61** |
| controlled_player_episodes_per_10min | 101.1 | 99.56 | **100.3** |
| episodes_per_10min | 131.1 | 131.1 | **131.1** |
| initiated_per_10min | 65.67 | 65.44 | **65.56** |
| off_ball_episodes_per_10min | 103.9 | 103.9 | **103.9** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 47.92 | 63.54 | **55.73** |
| catches | 1 | 1.11 | **1.06** |
| claims_non_save | 0.33 | 0.67 | **0.50** |
| dive.count | 1.78 | 2.33 | **2.06** |
| dive.down_max_ticks | 21.78 | 38.56 | **30.17** |
| dive.down_mean_ticks | 21.04 | 30.31 | **25.67** |
| dive.duration_max_ticks | 41.89 | 60.11 | **51** |
| dive.duration_mean_ticks | 41.61 | 45.53 | **43.57** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.11 | 0.44 | **0.28** |
| dive.in_goal_scored_pct | 0 | 13.89 | **6.94** |
| dive.live_ball_down.airborne_ticks_per_10min | 22.78 | 30.89 | **26.83** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 25.44 | 33.56 | **29.50** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 2.33 | 2.44 | **2.39** |
| dive.live_ball_down_ticks | 27.78 | 36 | **31.89** |
| dive.live_ball_down_ticks_per_10min | 27.78 | 36 | **31.89** |
| dive.per_10min | 1.78 | 2.33 | **2.06** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 74.25 | 88.32 | **81.29** |
| excursion_mean_s | 0.91 | 0.89 | **0.90** |
| excursions_gt1s_per_10min | 1.67 | 1.22 | **1.44** |
| gathers | 1.33 | 1.78 | **1.56** |
| goals_conceded | 2 | 1.67 | **1.83** |
| goals_conceded_gk_gt3m_off_line | 0.22 | 0.33 | **0.28** |
| goals_conceded_no_shot_found | 0.11 | 0.22 | **0.17** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.94 | 1.17 | **1.06** |
| hands.hold_mean_s | 1.59 | 1.42 | **1.51** |
| hands.holds | 1 | 1.22 | **1.11** |
| line_dist_at_conceded_shot_mean_m | 1.93 | 1.73 | **1.83** |
| line_dist_max_m | 7.98 | 7.68 | **7.83** |
| line_dist_mean_m | 4.55 | 4.52 | **4.54** |
| parries | 0.89 | 0.67 | **0.78** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.78 | 0.72 | **0.75** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.11 | 0 | **0.06** |
| rush_count | 4.67 | 4.89 | **4.78** |
| rush_per_10min | 4.67 | 4.89 | **4.78** |
| saves | 2 | 1.89 | **1.94** |
| tips_over | 0.11 | 0.11 | **0.11** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.78 | 19.53 | **19.15** |
| attacking.anchor_dist_m.forward | 23.23 | 22.32 | **22.77** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.25 | **2.24** |
| attacking.anchor_dist_m.midfielder | 16.77 | 16.13 | **16.45** |
| attacking.anchor_dist_shape_m.defender | 14.43 | 14.76 | **14.60** |
| attacking.anchor_dist_shape_m.forward | 16.83 | 17.21 | **17.02** |
| attacking.anchor_dist_shape_m.midfielder | 9.83 | 9.24 | **9.54** |
| attacking.bbox_area_m2 | 1866.1 | 1842.1 | **1854.1** |
| attacking.bbox_depth_m | 41.08 | 39.61 | **40.34** |
| attacking.bbox_width_m | 44.22 | 44.96 | **44.59** |
| attacking.length_m | 41.08 | 39.61 | **40.34** |
| attacking.nearest_mate_mean_m | 12.10 | 11.94 | **12.02** |
| attacking.nearest_mate_p10_m | 6.22 | 5.98 | **6.10** |
| attacking.pct_of_open_play | 50.90 | 49.10 | **50** |
| attacking.stretch_m | 19.05 | 18.85 | **18.95** |
| attacking.width_m | 44.22 | 44.96 | **44.59** |
| defending.anchor_dist_m.defender | 16.23 | 18.14 | **17.18** |
| defending.anchor_dist_m.forward | 26.25 | 26.37 | **26.31** |
| defending.anchor_dist_m.goalkeeper | 2.46 | 2.46 | **2.46** |
| defending.anchor_dist_m.midfielder | 16.99 | 17.35 | **17.17** |
| defending.anchor_dist_shape_m.defender | 15.13 | 15.78 | **15.45** |
| defending.anchor_dist_shape_m.forward | 17.88 | 18.66 | **18.27** |
| defending.anchor_dist_shape_m.midfielder | 9.39 | 9.06 | **9.23** |
| defending.bbox_area_m2 | 1436.4 | 1360.9 | **1398.6** |
| defending.bbox_depth_m | 36.62 | 34.67 | **35.65** |
| defending.bbox_width_m | 37.62 | 37.36 | **37.49** |
| defending.length_m | 36.62 | 34.67 | **35.65** |
| defending.line_x_std_m | 5.03 | 4.75 | **4.89** |
| defending.line_x_variance_m2 | 47.42 | 42.33 | **44.88** |
| defending.nearest_mate_mean_m | 10.79 | 10.32 | **10.55** |
| defending.nearest_mate_p10_m | 6.07 | 5.59 | **5.83** |
| defending.pct_of_open_play | 49.10 | 50.90 | **50** |
| defending.pct_outfield_behind_ball | 71.57 | 70.03 | **70.80** |
| defending.stretch_m | 16.60 | 15.98 | **16.29** |
| defending.swarm2_pct | 0.42 | 0.13 | **0.28** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.62 | 37.36 | **37.49** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 24.67 | 22.78 | **23.72** |
| counterpress_pct | 48.74 | 50.92 | **49.83** |
| forward_recovery_speed_mps_0_5s | 6.80 | 6.82 | **6.81** |
| forward_sprint_share_0_5s | 63.50 | 64.83 | **64.17** |
| forward_sprint_share_0_5s_7mps | 54.84 | 55.85 | **55.35** |
| forwards_staying_high_mean | 1.46 | 1.38 | **1.42** |
| in_shape_at_turnover_pct | 58.96 | 53.16 | **56.06** |
| mid_recovery_speed_mps_0_5s | 6.14 | 6.01 | **6.08** |
| mid_sprint_share_0_5s | 54.94 | 52.33 | **53.63** |
| mid_sprint_share_0_5s_7mps | 43.36 | 41.09 | **42.23** |
| outfield_stamina_end_permille | 907.0 | 907.0 | **907.0** |
| pct_outfield_behind_ball_at_3s | 74.06 | 73.91 | **73.98** |
| pct_outfield_behind_ball_at_6s | 78.70 | 79.23 | **78.97** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 6.65 | 7.48 | **7.07** |
| time_to_shape_s | 0.93 | 1.08 | **1.00** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 19.06 | 20.21 | **19.64** |
| time_to_shape_static_s | 0.69 | 0.67 | **0.68** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.97 | 18.10 | **19.04** |
| cluster_pct | 2.92 | 3.92 | **3.42** |
| depth_m | 40.78 | 39.15 | **39.97** |
| forward_options_mean | 0.54 | 0.55 | **0.55** |
| nearest_option_dist_m | 13.27 | 12.89 | **13.08** |
| open_options_mean | 3.05 | 3.21 | **3.13** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 62.57 | 67.11 | **64.84** |
| passes_completed_tracked | 114.6 | 110 | **112.3** |
| release_pass_completed_pct | 46.99 | 31.67 | **39.33** |
| releases_per_10min | 4.56 | 4.11 | **4.33** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.67 | 1.22 | **0.94** |
| ticks_with_le1_option_pct | 30.09 | 28.60 | **29.35** |
| width_m | 44.36 | 44.80 | **44.58** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.90 | 9.88 | **9.89** |
| accel_gt10_pct | 34.56 | 34.46 | **34.51** |
| accel_mean_mps2 | 9.87 | 9.86 | **9.87** |
| class_time_pct.0 | 6.10 | 5.92 | **6.01** |
| class_time_pct.1 | 2.94 | 3.15 | **3.05** |
| class_time_pct.2 | 69.49 | 70.94 | **70.22** |
| class_time_pct.3 | 21.47 | 19.99 | **20.73** |
| dspeed_max_mps_per_tick | 6.64 | 6.74 | **6.69** |
| heading_change_p95_deg_per_tick_gt3mps | 3.77 | 3.76 | **3.77** |
| heading_change_pct.0_10 | 98.65 | 98.67 | **98.66** |
| heading_change_pct.10_45 | 1.34 | 1.33 | **1.33** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 5.72 | 5.72 | **5.72** |
| lateral_accel_mean_mps2 | 5.95 | 5.92 | **5.93** |
| reversals_per_player_min | 0.00 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 93.83 | 97.13 | **95.48** |
| side_flips_by_class.0_share_pct | 39.02 | 39.64 | **39.33** |
| side_flips_by_class.1_per_player_min | 28.15 | 25.91 | **27.03** |
| side_flips_by_class.1_share_pct | 5.64 | 5.63 | **5.64** |
| side_flips_by_class.2_per_player_min | 9.35 | 9.18 | **9.26** |
| side_flips_by_class.2_share_pct | 44.24 | 44.89 | **44.57** |
| side_flips_by_class.3_per_player_min | 7.62 | 7.15 | **7.39** |
| side_flips_by_class.3_share_pct | 11.10 | 9.83 | **10.46** |
| side_flips_cause.desired_per_player_min | 5.67 | 5.83 | **5.75** |
| side_flips_cause.filter_per_player_min | 7.55 | 7.21 | **7.38** |
| side_flips_cause.limiter_per_player_min | 0.76 | 0.79 | **0.78** |
| side_flips_cause.sampler_per_player_min | 0.71 | 0.66 | **0.68** |
| side_flips_per_player_min | 14.68 | 14.50 | **14.59** |
| side_flips_schmitt_per_player_min | 33.58 | 32.60 | **33.09** |
| side_flips_speed_ge3_per_player_min | 16.91 | 16.43 | **16.67** |
| side_flips_speed_lt3_per_player_min | 8.39 | 8.84 | **8.62** |
| speed_oscillation_pct | 3.55 | 3.61 | **3.58** |
| turn_rate_mean_deg_per_s | 80.10 | 79.29 | **79.70** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.04 | 0.04 | **0.04** |
| any.events_per_min | 0.08 | 0.08 | **0.08** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.09 | 0.09 | **0.09** |
| any.ticks_per_min | 0.10 | 0.10 | **0.10** |
| correction_vel_corrected_p50_mps | 0.36 | 0.34 | **0.35** |
| correction_vel_corrected_p99_mps | 11.77 | 12.01 | **11.89** |
| correction_vel_corrected_pct | 0.06 | 0.05 | **0.05** |
| correction_vel_max_mps | 12.51 | 12.96 | **12.74** |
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
| teammate.depth_max_m | 0.02 | 0.05 | **0.04** |
| teammate.depth_mean_m | 0.01 | 0.03 | **0.02** |
| teammate.events_per_min | 0.03 | 0.04 | **0.04** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.04 | 0.04 | **0.04** |
| teammate.ticks_per_min | 0.04 | 0.06 | **0.05** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.33 | 7.33 | **7.33** |
| depth.mean_cm | 12.13 | 12.13 | **12.13** |
| depth.restart_onset_episodes_per_10min | 0.78 | 0.78 | **0.78** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.44 | 0.44 | **0.44** |
| depth.ticks_gt5cm_per_10min | 0.78 | 0.78 | **0.78** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 36.32 | 36.83 | **36.58** |
| dual_chaser_pct_of_loose | 15.30 | 16.73 | **16.01** |
| dual_chaser_ticks_per_min | 337.2 | 369.1 | **353.1** |
| engagers3_pct_of_carrier_ticks | 0.12 | 0.04 | **0.08** |
| engagers3_ticks_per_min | 0.86 | 0.28 | **0.57** |
| mark_steal_per_defender_min | 0.15 | 0.20 | **0.18** |
| max_simultaneous_chasers | 3.67 | 4.33 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 19.11 | 23.89 | **21.50** |
| headers_clear | 0.56 | 1.22 | **0.89** |
| headers_pass | 16.33 | 21.22 | **18.78** |
| headers_shot | 2.22 | 1.44 | **1.83** |
| jumps_gk | 2.11 | 2.67 | **2.39** |
| jumps_outfield | 44.67 | 46.33 | **45.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.34 | 35.65 | 31-46 |
| width_m | 44.59 | 37.49 | 35-48 |
| stretch_m | 18.95 (outside) | 16.29 (outside) | 7-16 |
| nearest_mate_mean_m | 12.02 | 10.55 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.10 | 5.83 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 professional vs professional (10 min x 9 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 9 --seed-base 4 --minutes 10 --home-difficulty professional --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `e93f7399d9fc844c` | |
| 5 | `f1aa18c52c358f10` | |
| 6 | `05581b09b123c438` | |
| 7 | `01f7afcd62f6b9e8` | |
| 8 | `fc92c2e3062b9b5e` | |
| 9 | `2ea60a506f8351b8` | |
| 10 | `454a5d308efae0c3` | |
| 11 | `43633cd15bc4c676` | |
| 12 | `182be403de8b1036` | |

Match meta (mean over seeds): goals_total = 3.78, open_play_minutes = 10, open_play_pct_of_ticks = 95.66, shots_total = 12.11, ticks_simulated = 37635.1

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.56 | 1 | **1.28** |
| goals | 2.44 | 1.33 | **1.89** |
| offsides | 0 | 0.22 | **0.11** |
| passes_completed_pct | 81.92 | 82.08 | **82.00** |
| possession_pct | 47.78 | 52.22 | **50** |
| shots | 5.78 | 6.33 | **6.06** |
| shots_on_target | 4 | 2.78 | **3.39** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5.78 | 6.33 | **6.06** |
| goals_per_shot | 0.42 | 0.20 | **0.31** |
| mean_distance_m | 9.40 | 11.45 | **10.42** |
| outside_box_pct | 0 | 7.51 | **3.76** |
| penalties | 0.11 | 0 | **0.06** |
| per_10min | 5.78 | 6.33 | **6.06** |
| sot_pct | 65.20 | 43.78 | **54.49** |
| xg | 1.73 | 1.69 | **1.71** |
| xg_per_10min | 1.73 | 1.69 | **1.71** |
| xg_per_shot | 0.29 | 0.26 | **0.28** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 154.4 | 160.1 | **157.3** |
| clearances_per_10min | 6.11 | 4 | **5.06** |
| completion.ground_pct | 95.40 | 94.72 | **95.06** |
| completion.lofted_pct | 36.09 | 34.80 | **35.45** |
| completion.switch_pct | 33.33 | 12.50 | **22.92** |
| completion.through_pct | 88.78 | 88.24 | **88.51** |
| completion_pct | 75.65 | 76.42 | **76.03** |
| forward_share_pct | 63.99 | 62.75 | **63.37** |
| ground_share_pct | 35.13 | 36.97 | **36.05** |
| intercepted_pct | 21.51 | 20.48 | **21.00** |
| lofted_share_pct | 29.18 | 26.73 | **27.95** |
| mean_length_m | 16.22 | 16.15 | **16.18** |
| restart_passes_per_10min | 6.22 | 6.78 | **6.50** |
| switch_share_pct | 0.22 | 0.41 | **0.32** |
| through_share_pct | 35.69 | 36.31 | **36.00** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 23.56 | 22.56 | **23.06** |
| interceptions_per_10min | 32.78 | 33.11 | **32.94** |
| tackle_attempts_per_10min | 18.78 | 13.89 | **16.33** |
| tackle_success_pct | 52.59 | 64.51 | **58.55** |
| tackles_won_per_10min | 9.89 | 8.78 | **9.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.39 | 0.39 | **0.39** |
| closing_down_median_s | 0.07 | 0.03 | **0.05** |
| closing_down_unpressed_pct | 51.23 | 54.11 | **52.67** |
| pressure_share_pct | 29.06 | 25.36 | **27.21** |
| receptions_per_10min | 173.7 | 171.1 | **172.4** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 11.16 | 4.98 | **8.07** |
| goals_within_10s_per_10min | 1 | 0.56 | **0.78** |
| high_turnovers_won_per_10min | 8.22 | 10.78 | **9.50** |
| shot_pct_of_high_turnovers | 17.11 | 25.75 | **21.43** |
| shots_within_10s_per_10min | 1.67 | 2.89 | **2.28** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 1 | **0.83** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.56 | 1 | **1.28** |
| fouls.challenge_per_10min | 0.89 | 0.56 | **0.72** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.11 | **0.06** |
| fouls.impeding_per_10min | 0.67 | 0.33 | **0.50** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.56 | 1 | **1.28** |
| fouls_per_yellow | 2 | NaN | **2** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.11 | 0 | **0.06** |
| penalties_conceded | 0 | 0.11 | **0.06** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.11 | 0 | **0.06** |
| yellow_cards_per_10min | 0.11 | 0 | **0.06** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 11.44 | 12.44 | **11.94** |
| controlled_player_episodes_per_10min | 98 | 94.33 | **96.17** |
| episodes_per_10min | 131.2 | 131.2 | **131.2** |
| initiated_per_10min | 66.11 | 65.11 | **65.61** |
| off_ball_episodes_per_10min | 107.3 | 107.3 | **107.3** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 41.67 | 44.58 | **43.12** |
| catches | 0.67 | 1 | **0.83** |
| claims_non_save | 0.22 | 0.56 | **0.39** |
| dive.count | 2.22 | 2.67 | **2.44** |
| dive.down_max_ticks | 31.67 | 38.22 | **34.94** |
| dive.down_mean_ticks | 23.29 | 33.21 | **28.25** |
| dive.duration_max_ticks | 45.78 | 58.78 | **52.28** |
| dive.duration_mean_ticks | 33.94 | 49.63 | **41.79** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.11 | 0.56 | **0.33** |
| dive.in_goal_scored_pct | 4.44 | 12.17 | **8.31** |
| dive.live_ball_down.airborne_ticks_per_10min | 23.44 | 34.78 | **29.11** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 24.33 | 37 | **30.67** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 4.56 | 3.78 | **4.17** |
| dive.live_ball_down_ticks | 28.89 | 40.78 | **34.83** |
| dive.live_ball_down_ticks_per_10min | 28.89 | 40.78 | **34.83** |
| dive.per_10min | 2.22 | 2.67 | **2.44** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 67.33 | 98.16 | **82.75** |
| excursion_mean_s | 0.86 | 0.98 | **0.92** |
| excursions_gt1s_per_10min | 1.33 | 1.78 | **1.56** |
| gathers | 0.89 | 1.56 | **1.22** |
| goals_conceded | 1.33 | 2.44 | **1.89** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 0.89 | **0.61** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.14 | 1.38 | **1.26** |
| hands.hold_mean_s | 1.65 | 1.96 | **1.80** |
| hands.holds | 0.78 | 1.11 | **0.94** |
| line_dist_at_conceded_shot_mean_m | 1.56 | 2.57 | **2.06** |
| line_dist_max_m | 7.43 | 7.56 | **7.49** |
| line_dist_mean_m | 4.53 | 4.63 | **4.58** |
| parries | 0.78 | 1.22 | **1** |
| parry_central_rest_pct | 8.33 | 11.11 | **9.72** |
| pct_outside_6yd | 0.59 | 0.65 | **0.62** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.11 | **0.06** |
| rush_count | 3.67 | 3.78 | **3.72** |
| rush_per_10min | 3.67 | 3.78 | **3.72** |
| saves | 1.44 | 2.33 | **1.89** |
| tips_over | 0 | 0.11 | **0.06** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.62 | 19.49 | **18.56** |
| attacking.anchor_dist_m.forward | 21.33 | 20.74 | **21.03** |
| attacking.anchor_dist_m.goalkeeper | 2.22 | 2.24 | **2.23** |
| attacking.anchor_dist_m.midfielder | 14.96 | 14.87 | **14.92** |
| attacking.anchor_dist_shape_m.defender | 14.96 | 13.87 | **14.41** |
| attacking.anchor_dist_shape_m.forward | 15.32 | 16.22 | **15.77** |
| attacking.anchor_dist_shape_m.midfielder | 8.68 | 8.09 | **8.39** |
| attacking.bbox_area_m2 | 1811.2 | 1858.8 | **1835.0** |
| attacking.bbox_depth_m | 40.42 | 39.75 | **40.08** |
| attacking.bbox_width_m | 43.66 | 45.43 | **44.54** |
| attacking.length_m | 40.42 | 39.75 | **40.08** |
| attacking.nearest_mate_mean_m | 11.99 | 12.12 | **12.06** |
| attacking.nearest_mate_p10_m | 6.20 | 6.17 | **6.18** |
| attacking.pct_of_open_play | 49.58 | 50.42 | **50** |
| attacking.stretch_m | 18.71 | 19.02 | **18.87** |
| attacking.width_m | 43.66 | 45.43 | **44.54** |
| defending.anchor_dist_m.defender | 15.88 | 17.49 | **16.69** |
| defending.anchor_dist_m.forward | 25.96 | 23.00 | **24.48** |
| defending.anchor_dist_m.goalkeeper | 2.45 | 2.44 | **2.45** |
| defending.anchor_dist_m.midfielder | 16.06 | 15.19 | **15.62** |
| defending.anchor_dist_shape_m.defender | 15.74 | 14.78 | **15.26** |
| defending.anchor_dist_shape_m.forward | 17.04 | 16.91 | **16.97** |
| defending.anchor_dist_shape_m.midfielder | 8.39 | 8.09 | **8.24** |
| defending.bbox_area_m2 | 1342.9 | 1391.3 | **1367.1** |
| defending.bbox_depth_m | 35.14 | 35.38 | **35.26** |
| defending.bbox_width_m | 36.79 | 37.62 | **37.20** |
| defending.length_m | 35.14 | 35.38 | **35.26** |
| defending.line_x_std_m | 4.63 | 4.83 | **4.73** |
| defending.line_x_variance_m2 | 41.48 | 42.65 | **42.07** |
| defending.nearest_mate_mean_m | 10.36 | 10.56 | **10.46** |
| defending.nearest_mate_p10_m | 5.90 | 5.92 | **5.91** |
| defending.pct_of_open_play | 50.42 | 49.58 | **50** |
| defending.pct_outfield_behind_ball | 70.93 | 72.33 | **71.63** |
| defending.stretch_m | 15.98 | 16.25 | **16.11** |
| defending.swarm2_pct | 0.10 | 0.11 | **0.11** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 36.79 | 37.62 | **37.20** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 25 | 25.56 | **25.28** |
| counterpress_pct | 54.59 | 56.82 | **55.70** |
| forward_recovery_speed_mps_0_5s | 6.74 | 6.98 | **6.86** |
| forward_sprint_share_0_5s | 62.56 | 66.68 | **64.62** |
| forward_sprint_share_0_5s_7mps | 53.74 | 58.16 | **55.95** |
| forwards_staying_high_mean | 1.60 | 1.66 | **1.63** |
| in_shape_at_turnover_pct | 56.42 | 56.48 | **56.45** |
| mid_recovery_speed_mps_0_5s | 6.04 | 6.16 | **6.10** |
| mid_sprint_share_0_5s | 53.18 | 54.75 | **53.96** |
| mid_sprint_share_0_5s_7mps | 41.02 | 42.54 | **41.78** |
| outfield_stamina_end_permille | 895.9 | 892.1 | **894.0** |
| pct_outfield_behind_ball_at_3s | 73.43 | 71.52 | **72.48** |
| pct_outfield_behind_ball_at_6s | 71.20 | 73.33 | **72.26** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 7.19 | 10.51 | **8.85** |
| time_to_shape_s | 0.87 | 1.00 | **0.94** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 21.85 | 21.04 | **21.44** |
| time_to_shape_static_s | 0.65 | 0.51 | **0.58** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 17.78 | 19.32 | **18.55** |
| cluster_pct | 4.33 | 3.90 | **4.11** |
| depth_m | 39.46 | 38.44 | **38.95** |
| forward_options_mean | 0.58 | 0.52 | **0.55** |
| nearest_option_dist_m | 13.13 | 13.28 | **13.20** |
| open_options_mean | 3.50 | 3.37 | **3.43** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 67.01 | 63.23 | **65.12** |
| passes_completed_tracked | 119.6 | 121.8 | **120.7** |
| release_pass_completed_pct | 36.60 | 29.27 | **32.93** |
| releases_per_10min | 4.33 | 5.56 | **4.94** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.22 | 0.78 | **0.50** |
| ticks_with_le1_option_pct | 23.23 | 26.84 | **25.04** |
| width_m | 43.13 | 45.07 | **44.10** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.08 | 9.90 | **9.99** |
| accel_gt10_pct | 35.50 | 34.64 | **35.07** |
| accel_mean_mps2 | 10.05 | 9.87 | **9.96** |
| class_time_pct.0 | 6.16 | 6.32 | **6.24** |
| class_time_pct.1 | 2.95 | 2.80 | **2.87** |
| class_time_pct.2 | 71.14 | 71.50 | **71.32** |
| class_time_pct.3 | 19.75 | 19.38 | **19.56** |
| dspeed_max_mps_per_tick | 6.43 | 6.58 | **6.50** |
| heading_change_p95_deg_per_tick_gt3mps | 3.85 | 3.75 | **3.80** |
| heading_change_pct.0_10 | 98.69 | 98.73 | **98.71** |
| heading_change_pct.10_45 | 1.31 | 1.26 | **1.28** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.06 | 5.81 | **5.94** |
| lateral_accel_mean_mps2 | 6.09 | 6.02 | **6.06** |
| reversals_per_player_min | 0.00 | 0.01 | **0.00** |
| side_flips_by_class.0_per_player_min | 95.18 | 93.83 | **94.51** |
| side_flips_by_class.0_share_pct | 38.77 | 39.82 | **39.29** |
| side_flips_by_class.1_per_player_min | 28.98 | 29.18 | **29.08** |
| side_flips_by_class.1_share_pct | 5.65 | 5.48 | **5.56** |
| side_flips_by_class.2_per_player_min | 9.59 | 9.26 | **9.42** |
| side_flips_by_class.2_share_pct | 45.06 | 44.43 | **44.74** |
| side_flips_by_class.3_per_player_min | 8.04 | 7.91 | **7.97** |
| side_flips_by_class.3_share_pct | 10.53 | 10.28 | **10.40** |
| side_flips_cause.desired_per_player_min | 6.07 | 5.82 | **5.95** |
| side_flips_cause.filter_per_player_min | 7.59 | 7.61 | **7.60** |
| side_flips_cause.limiter_per_player_min | 0.78 | 0.80 | **0.79** |
| side_flips_cause.sampler_per_player_min | 0.69 | 0.66 | **0.68** |
| side_flips_per_player_min | 15.13 | 14.90 | **15.01** |
| side_flips_schmitt_per_player_min | 34.42 | 33.27 | **33.85** |
| side_flips_speed_ge3_per_player_min | 16.83 | 16.66 | **16.74** |
| side_flips_speed_lt3_per_player_min | 9.67 | 9.13 | **9.40** |
| speed_oscillation_pct | 3.54 | 3.57 | **3.56** |
| turn_rate_mean_deg_per_s | 80.61 | 78.13 | **79.37** |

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
| correction_vel_corrected_p99_mps | 12.10 | 11.93 | **12.01** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 12.85 | 12.76 | **12.81** |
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
| cruise_over72_pct | 37.47 | 39.52 | **38.50** |
| dual_chaser_pct_of_loose | 15.27 | 14.83 | **15.05** |
| dual_chaser_ticks_per_min | 342.3 | 332.4 | **337.3** |
| engagers3_pct_of_carrier_ticks | 0.03 | 0.01 | **0.02** |
| engagers3_ticks_per_min | 0.17 | 0.08 | **0.12** |
| mark_steal_per_defender_min | 0.16 | 0.16 | **0.16** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 29.56 | 25.33 | **27.44** |
| headers_clear | 1.33 | 0.44 | **0.89** |
| headers_pass | 27 | 22.78 | **24.89** |
| headers_shot | 1.22 | 2.11 | **1.67** |
| jumps_gk | 2.56 | 2.44 | **2.50** |
| jumps_outfield | 61.22 | 59.11 | **60.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.08 | 35.26 | 31-46 |
| width_m | 44.54 | 37.20 | 35-48 |
| stretch_m | 18.87 (outside) | 16.11 (outside) | 7-16 |
| nearest_mate_mean_m | 12.06 | 10.46 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.18 | 5.91 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 world_class vs world_class (10 min x 9 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 9 --seed-base 4 --minutes 10 --home-difficulty world_class --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `9c145f4d072c2bf9` | |
| 5 | `3f088721590a3429` | |
| 6 | `0b01eaa09f8441a0` | |
| 7 | `644929ec62acebef` | |
| 8 | `403f87d13c37179f` | |
| 9 | `71135436132ea62d` | |
| 10 | `aae65b055a77f218` | |
| 11 | `7811462b4ae17534` | |
| 12 | `3a672cd053028cc3` | |

Match meta (mean over seeds): goals_total = 2.56, open_play_minutes = 10.00, open_play_pct_of_ticks = 96.29, shots_total = 8.67, ticks_simulated = 37410.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.22 | 1.78 | **1.50** |
| goals | 0.56 | 2 | **1.28** |
| offsides | 0 | 0.22 | **0.11** |
| passes_completed_pct | 81.57 | 80.98 | **81.28** |
| possession_pct | 46.77 | 53.23 | **50** |
| shots | 3.56 | 5.11 | **4.33** |
| shots_on_target | 1.56 | 3.56 | **2.56** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 3.56 | 5.11 | **4.33** |
| goals_per_shot | 0.22 | 0.34 | **0.28** |
| mean_distance_m | 10.68 | 10.94 | **10.81** |
| outside_box_pct | 7.29 | 1.85 | **4.57** |
| penalties | 0.22 | 0.11 | **0.17** |
| per_10min | 3.55 | 5.11 | **4.33** |
| sot_pct | 49.38 | 69.19 | **59.28** |
| xg | 0.93 | 1.23 | **1.08** |
| xg_per_10min | 0.92 | 1.23 | **1.08** |
| xg_per_shot | 0.27 | 0.23 | **0.25** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 161.9 | 172.7 | **167.3** |
| clearances_per_10min | 4.66 | 3.55 | **4.11** |
| completion.ground_pct | 91.18 | 89.97 | **90.58** |
| completion.lofted_pct | 30.71 | 38.40 | **34.56** |
| completion.switch_pct | 60 | 91.67 | **75.83** |
| completion.through_pct | 89.59 | 90.69 | **90.14** |
| completion_pct | 76.46 | 77.58 | **77.02** |
| forward_share_pct | 61.83 | 58.07 | **59.95** |
| ground_share_pct | 43.83 | 42.63 | **43.23** |
| intercepted_pct | 18.73 | 18.49 | **18.61** |
| lofted_share_pct | 23.53 | 24.46 | **23.99** |
| mean_length_m | 16.00 | 16.17 | **16.09** |
| restart_passes_per_10min | 8.44 | 7.22 | **7.83** |
| switch_share_pct | 0.34 | 0.58 | **0.46** |
| through_share_pct | 32.64 | 32.91 | **32.77** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 24.33 | 21.32 | **22.82** |
| interceptions_per_10min | 31.76 | 30.32 | **31.04** |
| tackle_attempts_per_10min | 21.66 | 26.10 | **23.88** |
| tackle_success_pct | 66.10 | 67.00 | **66.55** |
| tackles_won_per_10min | 14.33 | 17.33 | **15.83** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.35 | 0.30 | **0.32** |
| closing_down_median_s | 0.02 | 0.03 | **0.02** |
| closing_down_unpressed_pct | 54.89 | 54.87 | **54.88** |
| pressure_share_pct | 27.67 | 28.76 | **28.21** |
| receptions_per_10min | 189.3 | 179.4 | **184.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 1.23 | 7.34 | **4.29** |
| goals_within_10s_per_10min | 0.11 | 0.67 | **0.39** |
| high_turnovers_won_per_10min | 9.22 | 11.78 | **10.50** |
| shot_pct_of_high_turnovers | 12.82 | 13.07 | **12.94** |
| shots_within_10s_per_10min | 1.33 | 1.55 | **1.44** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.33 | 1 | **1.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.22 | 1.78 | **1.50** |
| fouls.challenge_per_10min | 0.78 | 0.78 | **0.78** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.11 | 0.11 | **0.11** |
| fouls.impeding_per_10min | 0.33 | 0.89 | **0.61** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.22 | 1.78 | **1.50** |
| fouls_per_yellow | 2.33 | 2.67 | **2.50** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.22 | 0.11 | **0.17** |
| penalties_conceded | 0.11 | 0.22 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.33 | 0.33 | **0.33** |
| yellow_cards_per_10min | 0.33 | 0.33 | **0.33** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 19.33 | 16.88 | **18.10** |
| controlled_player_episodes_per_10min | 108.9 | 110.6 | **109.8** |
| episodes_per_10min | 150.5 | 150.5 | **150.5** |
| initiated_per_10min | 71.75 | 78.74 | **75.25** |
| off_ball_episodes_per_10min | 114.3 | 114.3 | **114.3** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 67.71 | 66.67 | **67.19** |
| catches | 1.22 | 0.56 | **0.89** |
| claims_non_save | 0.44 | 0.44 | **0.44** |
| dive.count | 2.67 | 1.22 | **1.94** |
| dive.down_max_ticks | 40.78 | 27 | **33.89** |
| dive.down_mean_ticks | 27.83 | 30.11 | **28.97** |
| dive.duration_max_ticks | 65.78 | 41.11 | **53.44** |
| dive.duration_mean_ticks | 46.69 | 48.03 | **47.36** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0.44 | **0.39** |
| dive.in_goal_scored_pct | 15.74 | 14.81 | **15.28** |
| dive.live_ball_down.airborne_ticks_per_10min | 37.54 | 18.22 | **27.88** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 42.98 | 19.67 | **31.33** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 3.00 | 0.44 | **1.72** |
| dive.live_ball_down_ticks | 46 | 20.11 | **33.06** |
| dive.live_ball_down_ticks_per_10min | 45.98 | 20.11 | **33.05** |
| dive.per_10min | 2.67 | 1.22 | **1.94** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 92.13 | 94.64 | **93.38** |
| excursion_mean_s | 0.72 | 0.96 | **0.84** |
| excursions_gt1s_per_10min | 1.44 | 1.11 | **1.28** |
| gathers | 1.67 | 1 | **1.33** |
| goals_conceded | 2 | 0.56 | **1.28** |
| goals_conceded_gk_gt3m_off_line | 0.89 | 0.33 | **0.61** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.00 | 0.91 | **1.45** |
| hands.hold_mean_s | 1.71 | 1.51 | **1.61** |
| hands.holds | 1.44 | 0.89 | **1.17** |
| line_dist_at_conceded_shot_mean_m | 2.71 | 1.61 | **2.16** |
| line_dist_max_m | 7.17 | 7.94 | **7.55** |
| line_dist_mean_m | 4.53 | 4.64 | **4.58** |
| parries | 0.78 | 0.33 | **0.56** |
| parry_central_rest_pct | 8.33 | 0 | **4.17** |
| pct_outside_6yd | 0.67 | 0.59 | **0.63** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.11 | 0 | **0.06** |
| rush_count | 4.33 | 3.67 | **4** |
| rush_per_10min | 4.33 | 3.66 | **4.00** |
| saves | 2.11 | 0.89 | **1.50** |
| tips_over | 0.11 | 0 | **0.06** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 16.48 | 20.85 | **18.67** |
| attacking.anchor_dist_m.forward | 24.04 | 20.97 | **22.51** |
| attacking.anchor_dist_m.goalkeeper | 2.23 | 2.25 | **2.24** |
| attacking.anchor_dist_m.midfielder | 15.91 | 16.30 | **16.11** |
| attacking.anchor_dist_shape_m.defender | 14.03 | 15.53 | **14.78** |
| attacking.anchor_dist_shape_m.forward | 18.31 | 16.76 | **17.54** |
| attacking.anchor_dist_shape_m.midfielder | 9.93 | 10.38 | **10.15** |
| attacking.bbox_area_m2 | 1748.5 | 1830.2 | **1789.3** |
| attacking.bbox_depth_m | 39.39 | 39.33 | **39.36** |
| attacking.bbox_width_m | 43.29 | 45.25 | **44.27** |
| attacking.length_m | 39.39 | 39.33 | **39.36** |
| attacking.nearest_mate_mean_m | 11.77 | 12.00 | **11.89** |
| attacking.nearest_mate_p10_m | 6.02 | 5.98 | **6.00** |
| attacking.pct_of_open_play | 48.10 | 51.90 | **50** |
| attacking.stretch_m | 18.51 | 18.99 | **18.75** |
| attacking.width_m | 43.29 | 45.25 | **44.27** |
| defending.anchor_dist_m.defender | 15.48 | 19.12 | **17.30** |
| defending.anchor_dist_m.forward | 27.51 | 23.68 | **25.59** |
| defending.anchor_dist_m.goalkeeper | 2.52 | 2.47 | **2.49** |
| defending.anchor_dist_m.midfielder | 16.64 | 16.16 | **16.40** |
| defending.anchor_dist_shape_m.defender | 15.06 | 16.44 | **15.75** |
| defending.anchor_dist_shape_m.forward | 19.80 | 18.30 | **19.05** |
| defending.anchor_dist_shape_m.midfielder | 9.90 | 10.17 | **10.03** |
| defending.bbox_area_m2 | 1364.3 | 1398.0 | **1381.1** |
| defending.bbox_depth_m | 35.43 | 35.21 | **35.32** |
| defending.bbox_width_m | 37.13 | 38.00 | **37.56** |
| defending.length_m | 35.43 | 35.21 | **35.32** |
| defending.line_x_std_m | 4.88 | 5.11 | **4.99** |
| defending.line_x_variance_m2 | 43.73 | 46.54 | **45.13** |
| defending.nearest_mate_mean_m | 10.23 | 10.46 | **10.34** |
| defending.nearest_mate_p10_m | 5.39 | 5.69 | **5.54** |
| defending.pct_of_open_play | 51.90 | 48.10 | **50** |
| defending.pct_outfield_behind_ball | 69.47 | 71.83 | **70.65** |
| defending.stretch_m | 16.06 | 16.27 | **16.17** |
| defending.swarm2_pct | 2.85 | 3.15 | **3.00** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.13 | 38.00 | **37.56** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 29.43 | 27.10 | **28.27** |
| counterpress_pct | 57.60 | 60.54 | **59.07** |
| forward_recovery_speed_mps_0_5s | 6.76 | 7.05 | **6.91** |
| forward_sprint_share_0_5s | 62.85 | 67.37 | **65.11** |
| forward_sprint_share_0_5s_7mps | 53.96 | 58.97 | **56.47** |
| forwards_staying_high_mean | 1.65 | 1.59 | **1.62** |
| in_shape_at_turnover_pct | 62.62 | 63.92 | **63.27** |
| mid_recovery_speed_mps_0_5s | 6.10 | 6.30 | **6.20** |
| mid_sprint_share_0_5s | 54.38 | 57.02 | **55.70** |
| mid_sprint_share_0_5s_7mps | 42.11 | 45.31 | **43.71** |
| outfield_stamina_end_permille | 882.5 | 881.7 | **882.1** |
| pct_outfield_behind_ball_at_3s | 72.86 | 72.39 | **72.62** |
| pct_outfield_behind_ball_at_6s | 74.09 | 73.79 | **73.94** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 7.70 | 12.28 | **9.99** |
| time_to_shape_s | 0.76 | 0.94 | **0.85** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 17.42 | 20.31 | **18.86** |
| time_to_shape_static_s | 0.53 | 0.63 | **0.58** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 16.21 | 18.65 | **17.43** |
| cluster_pct | 5.72 | 6.09 | **5.91** |
| depth_m | 38.77 | 38.09 | **38.43** |
| forward_options_mean | 0.57 | 0.47 | **0.52** |
| nearest_option_dist_m | 12.80 | 13.16 | **12.98** |
| open_options_mean | 3.40 | 3.17 | **3.29** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 70.76 | 67.86 | **69.31** |
| passes_completed_tracked | 124 | 134.1 | **129.1** |
| release_pass_completed_pct | 42.17 | 44.87 | **43.52** |
| releases_per_10min | 4.66 | 5.22 | **4.94** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.11 | 0.67 | **0.39** |
| ticks_with_le1_option_pct | 26.40 | 28.32 | **27.36** |
| width_m | 42.74 | 44.79 | **43.76** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.47 | 10.27 | **10.37** |
| accel_gt10_pct | 37.31 | 36.37 | **36.84** |
| accel_mean_mps2 | 10.43 | 10.24 | **10.33** |
| class_time_pct.0 | 6.30 | 6.53 | **6.41** |
| class_time_pct.1 | 3.46 | 3.06 | **3.26** |
| class_time_pct.2 | 71.04 | 70.88 | **70.96** |
| class_time_pct.3 | 19.20 | 19.53 | **19.37** |
| dspeed_max_mps_per_tick | 6.47 | 6.51 | **6.49** |
| heading_change_p95_deg_per_tick_gt3mps | 3.87 | 3.80 | **3.84** |
| heading_change_pct.0_10 | 98.66 | 98.70 | **98.68** |
| heading_change_pct.10_45 | 1.33 | 1.30 | **1.31** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.54 | 6.44 | **6.49** |
| lateral_accel_mean_mps2 | 6.32 | 6.27 | **6.29** |
| reversals_per_player_min | 0.00 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 96.98 | 96.28 | **96.63** |
| side_flips_by_class.0_share_pct | 37.06 | 38.42 | **37.74** |
| side_flips_by_class.1_per_player_min | 33.47 | 34.97 | **34.22** |
| side_flips_by_class.1_share_pct | 7.02 | 6.53 | **6.77** |
| side_flips_by_class.2_per_player_min | 10.58 | 10.34 | **10.46** |
| side_flips_by_class.2_share_pct | 45.65 | 44.84 | **45.24** |
| side_flips_by_class.3_per_player_min | 8.83 | 8.60 | **8.71** |
| side_flips_by_class.3_share_pct | 10.27 | 10.21 | **10.24** |
| side_flips_cause.desired_per_player_min | 6.32 | 6.34 | **6.33** |
| side_flips_cause.filter_per_player_min | 8.50 | 8.33 | **8.41** |
| side_flips_cause.limiter_per_player_min | 0.82 | 0.88 | **0.85** |
| side_flips_cause.sampler_per_player_min | 0.83 | 0.82 | **0.82** |
| side_flips_per_player_min | 16.47 | 16.36 | **16.42** |
| side_flips_schmitt_per_player_min | 36.95 | 35.67 | **36.31** |
| side_flips_speed_ge3_per_player_min | 18.18 | 18.14 | **18.16** |
| side_flips_speed_lt3_per_player_min | 10.55 | 10.28 | **10.42** |
| speed_oscillation_pct | 3.64 | 3.63 | **3.64** |
| turn_rate_mean_deg_per_s | 82.05 | 80.18 | **81.12** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.05 | 0.05 | **0.05** |
| any.depth_mean_m | 0.02 | 0.02 | **0.02** |
| any.events_per_min | 0.09 | 0.09 | **0.09** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.10 | 0.10 | **0.10** |
| any.ticks_per_min | 0.12 | 0.12 | **0.12** |
| correction_vel_corrected_p50_mps | 0.34 | 0.34 | **0.34** |
| correction_vel_corrected_p99_mps | 12.13 | 12.38 | **12.26** |
| correction_vel_corrected_pct | 0.07 | 0.07 | **0.07** |
| correction_vel_max_mps | 13.07 | 13.07 | **13.07** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.04 | 0.04 | **0.04** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.03 | 0.03 | **0.03** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0.02 | 0.02 | **0.02** |
| opponent.ticks_per_min | 0.04 | 0.04 | **0.04** |
| teammate.depth_max_m | 0.05 | 0 | **0.02** |
| teammate.depth_mean_m | 0.02 | 0 | **0.01** |
| teammate.events_per_min | 0.06 | 0 | **0.03** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.08 | 0 | **0.04** |
| teammate.ticks_per_min | 0.08 | 0 | **0.04** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 5.08 | 5.08 | **5.08** |
| depth.mean_cm | 5.48 | 5.48 | **5.48** |
| depth.onset_closing_speed_mean_mps | 4.08 | 4.08 | **4.08** |
| depth.onset_closing_speed_shallow_mean_mps | 4.08 | 4.08 | **4.08** |
| depth.restart_onset_episodes_per_10min | 0.56 | 0.56 | **0.56** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.44 | 0.44 | **0.44** |
| depth.ticks_gt5cm_per_10min | 0.56 | 0.56 | **0.56** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 38.94 | 40.51 | **39.73** |
| dual_chaser_pct_of_loose | 16.13 | 16.02 | **16.07** |
| dual_chaser_ticks_per_min | 374.7 | 371.3 | **373.0** |
| engagers3_pct_of_carrier_ticks | 0.05 | 0.12 | **0.09** |
| engagers3_ticks_per_min | 0.34 | 0.68 | **0.51** |
| mark_steal_per_defender_min | 0.10 | 0.10 | **0.10** |
| max_simultaneous_chasers | 4.44 | 4.33 | **4.39** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 23.78 | 22.78 | **23.28** |
| headers_clear | 0.22 | 0.67 | **0.44** |
| headers_pass | 22.44 | 20.44 | **21.44** |
| headers_shot | 1.11 | 1.67 | **1.39** |
| jumps_gk | 2.33 | 1.33 | **1.83** |
| jumps_outfield | 55 | 51.44 | **53.22** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.36 | 35.32 | 31-46 |
| width_m | 44.27 | 37.56 | 35-48 |
| stretch_m | 18.75 (outside) | 16.17 (outside) | 7-16 |
| nearest_mate_mean_m | 11.89 | 10.34 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.00 | 5.54 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 legendary vs legendary (10 min x 9 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 9 --seed-base 4 --minutes 10 --home-difficulty legendary --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `657352a1225bc213` | |
| 5 | `9ecd5b6acae98cf6` | |
| 6 | `72d0ed436adaa1ad` | |
| 7 | `e1a3fe5cc0e399a3` | |
| 8 | `4485af038c12a283` | |
| 9 | `83020ea0e47fcf0c` | |
| 10 | `775ea5e79373d36d` | |
| 11 | `1837667587c677b3` | |
| 12 | `6ed918c3e410dd80` | |

Match meta (mean over seeds): goals_total = 1.67, open_play_minutes = 10, open_play_pct_of_ticks = 96.93, shots_total = 6.33, ticks_simulated = 37146.1

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.56 | 1.67 | **1.61** |
| goals | 0.78 | 0.89 | **0.83** |
| offsides | 0.22 | 0.22 | **0.22** |
| passes_completed_pct | 81.18 | 81.28 | **81.23** |
| possession_pct | 52.74 | 47.26 | **50** |
| shots | 3.44 | 2.89 | **3.17** |
| shots_on_target | 2.11 | 1.67 | **1.89** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 3.44 | 2.89 | **3.17** |
| goals_per_shot | 0.20 | 0.29 | **0.24** |
| mean_distance_m | 11.70 | 13.86 | **12.78** |
| outside_box_pct | 2.08 | 3.70 | **2.89** |
| penalties | 0 | 0.22 | **0.11** |
| per_10min | 3.44 | 2.89 | **3.17** |
| sot_pct | 53.30 | 57.41 | **55.36** |
| xg | 0.77 | 0.64 | **0.70** |
| xg_per_10min | 0.77 | 0.64 | **0.70** |
| xg_per_shot | 0.22 | 0.20 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 175.9 | 187.7 | **181.8** |
| clearances_per_10min | 3.67 | 4 | **3.83** |
| completion.ground_pct | 91.53 | 92.76 | **92.14** |
| completion.lofted_pct | 31.12 | 30.33 | **30.73** |
| completion.switch_pct | 25 | 41.67 | **33.33** |
| completion.through_pct | 90.95 | 94.10 | **92.52** |
| completion_pct | 77.53 | 78.30 | **77.91** |
| forward_share_pct | 58.56 | 58.85 | **58.71** |
| ground_share_pct | 45.03 | 41.01 | **43.02** |
| intercepted_pct | 18.12 | 16.92 | **17.52** |
| lofted_share_pct | 22.86 | 23.95 | **23.41** |
| mean_length_m | 15.60 | 15.79 | **15.69** |
| restart_passes_per_10min | 8.22 | 7.78 | **8** |
| switch_share_pct | 0.49 | 0.42 | **0.46** |
| through_share_pct | 32.11 | 35.04 | **33.57** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 23.67 | 24.11 | **23.89** |
| interceptions_per_10min | 31.67 | 31.89 | **31.78** |
| tackle_attempts_per_10min | 25.22 | 29.67 | **27.44** |
| tackle_success_pct | 64.07 | 62.40 | **63.23** |
| tackles_won_per_10min | 16.33 | 18.22 | **17.28** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.29 | 0.30 | **0.30** |
| closing_down_median_s | 0.03 | 0.03 | **0.03** |
| closing_down_unpressed_pct | 59.08 | 54.59 | **56.84** |
| pressure_share_pct | 25.67 | 29.46 | **27.57** |
| receptions_per_10min | 202.6 | 192.3 | **197.4** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 1.94 | 2.98 | **2.46** |
| goals_within_10s_per_10min | 0.22 | 0.22 | **0.22** |
| high_turnovers_won_per_10min | 10.56 | 10.11 | **10.33** |
| shot_pct_of_high_turnovers | 14.56 | 13.32 | **13.94** |
| shots_within_10s_per_10min | 1.44 | 1.22 | **1.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 0.89 | **0.94** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.56 | 1.67 | **1.61** |
| fouls.challenge_per_10min | 0.56 | 1 | **0.78** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.11 | 0.11 | **0.11** |
| fouls.impeding_per_10min | 0.89 | 0.56 | **0.72** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.56 | 1.67 | **1.61** |
| fouls_per_yellow | 1.50 | 2 | **1.75** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0.22 | **0.11** |
| penalties_conceded | 0.22 | 0 | **0.11** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.33 | 0.44 | **0.39** |
| yellow_cards_per_10min | 0.33 | 0.44 | **0.39** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 18.78 | 16.89 | **17.83** |
| controlled_player_episodes_per_10min | 110.2 | 108 | **109.1** |
| episodes_per_10min | 149.8 | 149.8 | **149.8** |
| initiated_per_10min | 70.33 | 79.44 | **74.89** |
| off_ball_episodes_per_10min | 114.1 | 114.1 | **114.1** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 83.33 | 65.48 | **74.40** |
| catches | 0.67 | 1 | **0.83** |
| claims_non_save | 0.22 | 0.33 | **0.28** |
| dive.count | 1.33 | 1.67 | **1.50** |
| dive.down_max_ticks | 39.89 | 38.56 | **39.22** |
| dive.down_mean_ticks | 40.60 | 30.17 | **35.38** |
| dive.duration_max_ticks | 61.78 | 64.67 | **63.22** |
| dive.duration_mean_ticks | 63.12 | 52.46 | **57.79** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.44 | 0.56 | **0.50** |
| dive.in_goal_scored_pct | 0 | 0 | **0** |
| dive.live_ball_down.airborne_ticks_per_10min | 16.67 | 23 | **19.83** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 17 | 24.44 | **20.72** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 5.11 | 3.22 | **4.17** |
| dive.live_ball_down_ticks | 22.11 | 27.67 | **24.89** |
| dive.live_ball_down_ticks_per_10min | 22.11 | 27.67 | **24.89** |
| dive.per_10min | 1.33 | 1.67 | **1.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 118.5 | 101.0 | **109.8** |
| excursion_mean_s | 0.46 | 0.85 | **0.66** |
| excursions_gt1s_per_10min | 0.33 | 0.78 | **0.56** |
| gathers | 0.89 | 1.33 | **1.11** |
| goals_conceded | 0.89 | 0.78 | **0.83** |
| goals_conceded_gk_gt3m_off_line | 0.44 | 0.44 | **0.44** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.61 | 1.51 | **1.56** |
| hands.hold_mean_s | 1.90 | 1.60 | **1.75** |
| hands.holds | 0.89 | 1.33 | **1.11** |
| line_dist_at_conceded_shot_mean_m | 1.48 | 1.25 | **1.36** |
| line_dist_max_m | 6.51 | 7.39 | **6.95** |
| line_dist_mean_m | 4.58 | 4.61 | **4.60** |
| parries | 0.22 | 0.67 | **0.44** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.21 | 0.56 | **0.39** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 1.78 | 3.89 | **2.83** |
| rush_per_10min | 1.78 | 3.89 | **2.83** |
| saves | 0.89 | 1.67 | **1.28** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.97 | 18.70 | **18.34** |
| attacking.anchor_dist_m.forward | 21.28 | 21.20 | **21.24** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.24 | **2.24** |
| attacking.anchor_dist_m.midfielder | 15.47 | 16.29 | **15.88** |
| attacking.anchor_dist_shape_m.defender | 14.81 | 15.22 | **15.02** |
| attacking.anchor_dist_shape_m.forward | 16.63 | 16.71 | **16.67** |
| attacking.anchor_dist_shape_m.midfielder | 10.23 | 11.20 | **10.72** |
| attacking.bbox_area_m2 | 1780.9 | 1778.2 | **1779.5** |
| attacking.bbox_depth_m | 39.85 | 38.65 | **39.25** |
| attacking.bbox_width_m | 43.63 | 44.69 | **44.16** |
| attacking.length_m | 39.85 | 38.65 | **39.25** |
| attacking.nearest_mate_mean_m | 11.86 | 11.77 | **11.81** |
| attacking.nearest_mate_p10_m | 6.01 | 5.67 | **5.84** |
| attacking.pct_of_open_play | 49.74 | 50.26 | **50** |
| attacking.stretch_m | 18.75 | 18.62 | **18.68** |
| attacking.width_m | 43.63 | 44.69 | **44.16** |
| defending.anchor_dist_m.defender | 16.85 | 17.93 | **17.39** |
| defending.anchor_dist_m.forward | 23.57 | 23.17 | **23.37** |
| defending.anchor_dist_m.goalkeeper | 2.51 | 2.50 | **2.50** |
| defending.anchor_dist_m.midfielder | 15.33 | 16.39 | **15.86** |
| defending.anchor_dist_shape_m.defender | 15.76 | 16.30 | **16.03** |
| defending.anchor_dist_shape_m.forward | 17.57 | 17.52 | **17.55** |
| defending.anchor_dist_shape_m.midfielder | 10.15 | 11.02 | **10.59** |
| defending.bbox_area_m2 | 1421.4 | 1387.8 | **1404.6** |
| defending.bbox_depth_m | 36.36 | 34.98 | **35.67** |
| defending.bbox_width_m | 37.73 | 38.01 | **37.87** |
| defending.length_m | 36.36 | 34.98 | **35.67** |
| defending.line_x_std_m | 5.33 | 5.11 | **5.22** |
| defending.line_x_variance_m2 | 49.08 | 45.33 | **47.21** |
| defending.nearest_mate_mean_m | 10.59 | 10.26 | **10.43** |
| defending.nearest_mate_p10_m | 5.65 | 5.10 | **5.37** |
| defending.pct_of_open_play | 50.26 | 49.74 | **50** |
| defending.pct_outfield_behind_ball | 72.13 | 69.20 | **70.67** |
| defending.stretch_m | 16.53 | 16.13 | **16.33** |
| defending.swarm2_pct | 2.12 | 3.43 | **2.77** |
| defending.swarm3_pct | 0 | 0.00 | **0.00** |
| defending.width_m | 37.73 | 38.01 | **37.87** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 28.56 | 27.78 | **28.17** |
| counterpress_pct | 56.58 | 60.51 | **58.55** |
| forward_recovery_speed_mps_0_5s | 6.89 | 6.95 | **6.92** |
| forward_sprint_share_0_5s | 65.26 | 65.92 | **65.59** |
| forward_sprint_share_0_5s_7mps | 56.57 | 56.60 | **56.58** |
| forwards_staying_high_mean | 1.63 | 1.55 | **1.59** |
| in_shape_at_turnover_pct | 58.13 | 52.70 | **55.41** |
| mid_recovery_speed_mps_0_5s | 6.14 | 6.29 | **6.21** |
| mid_sprint_share_0_5s | 55.23 | 57.00 | **56.12** |
| mid_sprint_share_0_5s_7mps | 42.75 | 45.15 | **43.95** |
| outfield_stamina_end_permille | 878.1 | 877.4 | **877.8** |
| pct_outfield_behind_ball_at_3s | 77.56 | 73.34 | **75.45** |
| pct_outfield_behind_ball_at_6s | 76.64 | 77.44 | **77.04** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 9.57 | 14.76 | **12.16** |
| time_to_shape_s | 0.87 | 1.03 | **0.95** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 15.57 | 23.79 | **19.68** |
| time_to_shape_static_s | 0.54 | 0.65 | **0.59** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 16.86 | 14.99 | **15.92** |
| cluster_pct | 6.32 | 6.79 | **6.55** |
| depth_m | 39.10 | 37.74 | **38.42** |
| forward_options_mean | 0.48 | 0.58 | **0.53** |
| nearest_option_dist_m | 13.33 | 12.64 | **12.99** |
| open_options_mean | 3.08 | 3.39 | **3.24** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 70.18 | 73.40 | **71.79** |
| passes_completed_tracked | 137.2 | 147.1 | **142.2** |
| release_pass_completed_pct | 40.85 | 38.89 | **39.87** |
| releases_per_10min | 6.33 | 3.56 | **4.94** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.78 | 0.33 | **0.56** |
| ticks_with_le1_option_pct | 29.59 | 26.02 | **27.80** |
| width_m | 43.06 | 43.91 | **43.48** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.54 | 10.57 | **10.55** |
| accel_gt10_pct | 37.58 | 37.58 | **37.58** |
| accel_mean_mps2 | 10.50 | 10.53 | **10.52** |
| class_time_pct.0 | 6.46 | 6.45 | **6.45** |
| class_time_pct.1 | 3.40 | 3.62 | **3.51** |
| class_time_pct.2 | 70.50 | 71.18 | **70.84** |
| class_time_pct.3 | 19.64 | 18.76 | **19.20** |
| dspeed_max_mps_per_tick | 6.41 | 6.49 | **6.45** |
| heading_change_p95_deg_per_tick_gt3mps | 3.88 | 3.86 | **3.87** |
| heading_change_pct.0_10 | 98.63 | 98.64 | **98.63** |
| heading_change_pct.10_45 | 1.37 | 1.35 | **1.36** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.65 | 6.93 | **6.79** |
| lateral_accel_mean_mps2 | 6.42 | 6.38 | **6.40** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 97.86 | 102.6 | **100.2** |
| side_flips_by_class.0_share_pct | 37.07 | 37.97 | **37.52** |
| side_flips_by_class.1_per_player_min | 39.36 | 37.22 | **38.29** |
| side_flips_by_class.1_share_pct | 7.85 | 7.74 | **7.80** |
| side_flips_by_class.2_per_player_min | 10.79 | 10.71 | **10.75** |
| side_flips_by_class.2_share_pct | 44.54 | 43.74 | **44.14** |
| side_flips_by_class.3_per_player_min | 9.16 | 9.77 | **9.47** |
| side_flips_by_class.3_share_pct | 10.54 | 10.55 | **10.54** |
| side_flips_cause.desired_per_player_min | 6.42 | 6.83 | **6.62** |
| side_flips_cause.filter_per_player_min | 8.91 | 8.69 | **8.80** |
| side_flips_cause.limiter_per_player_min | 0.87 | 0.93 | **0.90** |
| side_flips_cause.sampler_per_player_min | 0.87 | 0.96 | **0.92** |
| side_flips_per_player_min | 17.06 | 17.41 | **17.24** |
| side_flips_schmitt_per_player_min | 37.55 | 36.63 | **37.09** |
| side_flips_speed_ge3_per_player_min | 18.94 | 19.24 | **19.09** |
| side_flips_speed_lt3_per_player_min | 10.66 | 11.10 | **10.88** |
| speed_oscillation_pct | 3.65 | 3.77 | **3.71** |
| turn_rate_mean_deg_per_s | 83.23 | 82.08 | **82.66** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.05 | 0.05 | **0.05** |
| any.depth_mean_m | 0.02 | 0.02 | **0.02** |
| any.events_per_min | 0.08 | 0.08 | **0.08** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.07 | 0.07 | **0.07** |
| any.ticks_per_min | 0.09 | 0.09 | **0.09** |
| correction_vel_corrected_p50_mps | 0.31 | 0.32 | **0.31** |
| correction_vel_corrected_p99_mps | 12.30 | 12.60 | **12.45** |
| correction_vel_corrected_pct | 0.06 | 0.07 | **0.07** |
| correction_vel_max_mps | 13.23 | 13.27 | **13.25** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.03 | 0.03 | **0.03** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.02 | 0.02 | **0.02** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.01 | 0.01 | **0.01** |
| teammate.depth_max_m | 0.02 | 0.02 | **0.02** |
| teammate.depth_mean_m | 0.01 | 0.01 | **0.01** |
| teammate.events_per_min | 0.02 | 0.03 | **0.03** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.02 | 0.04 | **0.03** |
| teammate.ticks_per_min | 0.03 | 0.04 | **0.04** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 1 | 1 | **1** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 4.91 | 4.91 | **4.91** |
| depth.mean_cm | 6.86 | 6.86 | **6.86** |
| depth.onset_closing_speed_mean_mps | 3.67 | 3.67 | **3.67** |
| depth.onset_closing_speed_shallow_mean_mps | 3.67 | 3.67 | **3.67** |
| depth.restart_onset_episodes_per_10min | 0.56 | 0.56 | **0.56** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.56 | 0.56 | **0.56** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 39.38 | 40.90 | **40.14** |
| dual_chaser_pct_of_loose | 15.04 | 17.46 | **16.25** |
| dual_chaser_ticks_per_min | 365.8 | 424.7 | **395.3** |
| engagers3_pct_of_carrier_ticks | 0.05 | 0.22 | **0.13** |
| engagers3_ticks_per_min | 0.26 | 1.40 | **0.83** |
| mark_steal_per_defender_min | 0.13 | 0.17 | **0.15** |
| max_simultaneous_chasers | 4 | 4.11 | **4.06** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 22.44 | 22.56 | **22.50** |
| headers_clear | 0.44 | 0.33 | **0.39** |
| headers_pass | 20.67 | 20.89 | **20.78** |
| headers_shot | 1.33 | 1.33 | **1.33** |
| jumps_gk | 1.44 | 1.78 | **1.61** |
| jumps_outfield | 55 | 57.11 | **56.06** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.25 | 35.67 | 31-46 |
| width_m | 44.16 | 37.87 | 35-48 |
| stretch_m | 18.68 (outside) | 16.33 (outside) | 7-16 |
| nearest_mate_mean_m | 11.81 | 10.43 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.84 | 5.37 | none published (in-possession mean near 9-10 m, estimate) |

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

