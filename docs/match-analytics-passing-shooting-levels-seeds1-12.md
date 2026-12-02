# Match analytics

Preset: `levels`

## Level distinctness: 11v11 CPU vs CPU, same level both sides (10 min x 12 seeds from 1)

No two levels play an identical match.

Distinguishable signature metrics (|legendary - amateur| >= 2 standard errors of the seed-to-seed noise): **20 of 24**.

Adjacent levels, signature metrics that differ by >= 2 standard errors of the two levels' seed noise: amateur -> semi_pro: **13**, semi_pro -> professional: **7**, professional -> world_class: **15**, world_class -> legendary: **6**.

| metric | amateur | semi_pro | professional | world_class | legendary | trend | top - bottom | seed SD | z | distinct | adjacent-step z |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|---|
| def.tackle_attempts_per_10min | 4.00 | 13.08 | 14.79 | 19.38 | 22.75 | increasing | +18.75 | 2.36 | +19.4 | **yes** | **+10.3** / +1.8 / **+4.9** / **+3.1** |
| def.tackles_won_per_10min | 3.29 | 7.12 | 8.79 | 12.67 | 14.54 | increasing | +11.25 | 1.99 | +13.9 | **yes** | **+5.7** / **+3.0** / **+5.1** / +1.8 |
| def.interceptions_per_10min | 20.20 | 21.42 | 21.12 | 17.75 | 17.46 | non-monotone | -2.74 | 2.68 | -2.5 | **yes** | +1.0 / -0.4 / **-3.0** / -0.3 |
| press.closing_down_mean_s | 0.59 | 0.49 | 0.48 | 0.50 | 0.44 | non-monotone | -0.15 | 0.06 | -5.8 | **yes** | **-3.6** / -0.4 / +0.5 / **-2.4** |
| press.closing_down_median_s | 0.32 | 0.09 | 0.12 | 0.12 | 0.11 | non-monotone | -0.21 | 0.08 | -7.0 | **yes** | **-5.5** / +1.3 / -0.1 / -0.5 |
| press.closing_down_unpressed_pct | 51.06 | 52.11 | 54.23 | 57.83 | 58.86 | increasing | +7.80 | 2.92 | +6.5 | **yes** | +0.9 / +1.9 / **+3.2** / +0.9 |
| press.pressure_share_pct | 30.89 | 26.98 | 23.03 | 21.44 | 24.86 | non-monotone | -6.03 | 2.74 | -5.4 | **yes** | **-3.4** / **-2.9** / -1.4 / **+3.9** |
| pass.attempts_per_10min | 142.4 | 147.0 | 160.8 | 171.2 | 180.2 | increasing | +37.75 | 6.27 | +14.8 | **yes** | +1.8 / **+5.8** / **+3.7** / **+3.5** |
| pass.through_share_pct | 29.05 | 47.99 | 51.47 | 45.31 | 45.62 | non-monotone | +16.58 | 2.34 | +17.4 | **yes** | **+21.7** / **+4.0** / **-6.2** / +0.3 |
| pass.lofted_share_pct | 3.76 | 4.95 | 4.56 | 5.51 | 5.23 | non-monotone | +1.47 | 0.96 | +3.8 | **yes** | **+2.5** / -1.0 / **+2.9** / -0.9 |
| pass.switch_share_pct | 0.20 | 0.96 | 0.92 | 0.63 | 0.74 | non-monotone | +0.54 | 0.46 | +2.8 | **yes** | **+4.0** / -0.2 / -1.4 / +0.6 |
| pass.forward_share_pct | 66.86 | 68.53 | 67.24 | 63.54 | 61.80 | non-monotone | -5.06 | 2.56 | -4.8 | **yes** | +1.8 / -1.2 / **-3.3** / -1.6 |
| pass.mean_length_m | 14.74 | 16.08 | 15.93 | 15.84 | 15.40 | non-monotone | +0.66 | 0.53 | +3.0 | **yes** | **+5.9** / -0.9 / -0.4 / -1.8 |
| pass.completion_pct | 83.90 | 83.30 | 85.80 | 88.18 | 88.80 | non-monotone | +4.90 | 1.69 | +7.1 | **yes** | -0.9 / **+4.5** / **+3.3** / +0.8 |
| shot.per_10min | 5.75 | 5.79 | 6.79 | 4.54 | 3.75 | non-monotone | -2.00 | 1.35 | -3.6 | **yes** | +0.1 / +2.0 / **-3.9** / -1.6 |
| shot.sot_pct | 41.27 | 50.80 | 54.00 | 58.47 | 58.75 | increasing | +17.48 | 16.31 | +2.6 | **yes** | +1.8 / +0.5 / +0.6 / +0.0 |
| shot.xg_per_shot | 0.17 | 0.23 | 0.17 | 0.16 | 0.18 | non-monotone | +0.01 | 0.05 | +0.6 | no | **+4.0** / **-5.2** / -0.3 / +0.7 |
| shot.goals_per_shot | 0.08 | 0.21 | 0.15 | 0.10 | 0.22 | non-monotone | +0.15 | 0.14 | +2.6 | **yes** | **+2.9** / -1.3 / -1.2 / +1.8 |
| punish.high_turnovers_won_per_10min | 4.75 | 5.92 | 6.66 | 5.54 | 5.17 | non-monotone | +0.42 | 1.51 | +0.7 | no | +1.7 / +1.4 / **-2.1** / -0.6 |
| punish.shot_pct_of_high_turnovers | 30.78 | 27.46 | 36.56 | 20.44 | 18.75 | non-monotone | -12.03 | 14.62 | -2.0 | **yes** | -0.5 / +1.3 / **-2.5** / -0.4 |
| trans.counterpress_pct | 29.17 | 35.72 | 37.58 | 31.26 | 32.10 | non-monotone | +2.93 | 7.14 | +1.0 | no | +1.9 / +0.8 / **-2.9** / +0.3 |
| ref.fouls_per_10min | 0.33 | 0.46 | 0.46 | 0.50 | 1.33 | non-monotone | +1.00 | 0.54 | +4.5 | **yes** | +0.8 / -0.0 / +0.2 / **+2.8** |
| contact.episodes_per_10min | 70.62 | 81.16 | 63.99 | 80.92 | 95.25 | non-monotone | +24.62 | 11.14 | +5.4 | **yes** | **+2.4** / **-3.6** / **+4.0** / **+3.1** |
| match.goals | 0.50 | 1.25 | 1.08 | 0.50 | 0.75 | non-monotone | +0.25 | 0.68 | +0.9 | no | **+2.6** / -0.5 / **-2.3** / +1.0 |

## Level distinctness: 5v5 CPU vs CPU, same level both sides (10 min x 12 seeds from 1)

No two levels play an identical match.

Distinguishable signature metrics (|legendary - amateur| >= 2 standard errors of the seed-to-seed noise): **16 of 24**.

Adjacent levels, signature metrics that differ by >= 2 standard errors of the two levels' seed noise: amateur -> semi_pro: **11**, semi_pro -> professional: **14**, professional -> world_class: **11**, world_class -> legendary: **5**.

| metric | amateur | semi_pro | professional | world_class | legendary | trend | top - bottom | seed SD | z | distinct | adjacent-step z |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---|---|
| def.tackle_attempts_per_10min | 5.41 | 16.44 | 21.77 | 30.72 | 33.31 | increasing | +27.90 | 3.51 | +19.5 | **yes** | **+12.0** / **+5.5** / **+6.8** / +1.3 |
| def.tackles_won_per_10min | 4.37 | 7.82 | 12.45 | 19.98 | 21.78 | increasing | +17.41 | 3.07 | +13.9 | **yes** | **+4.7** / **+7.0** / **+7.0** / +1.0 |
| def.interceptions_per_10min | 16.82 | 18.10 | 19.94 | 20.86 | 19.90 | non-monotone | +3.08 | 2.17 | +3.5 | **yes** | +1.4 / +2.0 / +1.1 / -1.2 |
| press.closing_down_mean_s | 0.48 | 0.41 | 0.35 | 0.35 | 0.32 | decreasing | -0.16 | 0.05 | -8.5 | **yes** | **-3.2** / **-3.5** / -0.0 / **-2.1** |
| press.closing_down_median_s | 0.23 | 0.12 | 0.07 | 0.05 | 0.06 | non-monotone | -0.17 | 0.05 | -7.9 | **yes** | **-3.4** / **-2.9** / -1.7 / +1.0 |
| press.closing_down_unpressed_pct | 49.17 | 48.49 | 45.17 | 47.31 | 48.88 | non-monotone | -0.29 | 3.03 | -0.2 | no | -0.5 / **-2.7** / **+2.1** / +1.4 |
| press.pressure_share_pct | 29.45 | 28.68 | 29.16 | 27.74 | 28.92 | non-monotone | -0.52 | 2.63 | -0.5 | no | -0.8 / +0.4 / -1.1 / +1.2 |
| pass.attempts_per_10min | 147.0 | 154.0 | 157.7 | 179.5 | 183.9 | increasing | +36.96 | 6.78 | +13.4 | **yes** | **+2.6** / +1.5 / **+7.5** / +1.4 |
| pass.through_share_pct | 21.09 | 35.89 | 44.44 | 44.43 | 46.54 | non-monotone | +25.44 | 3.10 | +20.1 | **yes** | **+11.7** / **+7.8** / -0.0 / +1.7 |
| pass.lofted_share_pct | 3.08 | 3.18 | 3.50 | 2.88 | 2.23 | non-monotone | -0.85 | 1.07 | -1.9 | no | +0.2 / +0.9 / -1.6 / -1.8 |
| pass.switch_share_pct | 1.48 | 2.98 | 3.97 | 4.51 | 5.87 | increasing | +4.39 | 1.00 | +10.8 | **yes** | **+4.9** / **+2.6** / +1.2 / **+2.9** |
| pass.forward_share_pct | 49.16 | 53.91 | 58.88 | 56.15 | 55.71 | non-monotone | +6.55 | 2.66 | +6.0 | **yes** | **+4.2** / **+4.7** / **-2.6** / -0.5 |
| pass.mean_length_m | 12.70 | 13.43 | 13.62 | 13.49 | 13.75 | non-monotone | +1.05 | 0.33 | +7.8 | **yes** | **+5.8** / +1.3 / -0.9 / **+2.1** |
| pass.completion_pct | 86.46 | 86.19 | 85.33 | 85.72 | 86.29 | non-monotone | -0.17 | 1.34 | -0.3 | no | -0.5 / -1.6 / +0.8 / +1.2 |
| shot.per_10min | 14.03 | 12.36 | 19.89 | 13.57 | 11.20 | non-monotone | -2.83 | 2.32 | -3.0 | **yes** | -1.8 / **+8.0** / **-6.1** / **-2.6** |
| shot.sot_pct | 35.60 | 46.11 | 49.03 | 63.60 | 70.71 | increasing | +35.10 | 11.41 | +7.5 | **yes** | **+2.2** / +0.8 / **+3.4** / +1.5 |
| shot.xg_per_shot | 0.17 | 0.19 | 0.17 | 0.17 | 0.16 | non-monotone | -0.00 | 0.02 | -0.4 | no | **+2.1** / **-2.2** / -0.3 / -1.1 |
| shot.goals_per_shot | 0.11 | 0.17 | 0.14 | 0.14 | 0.18 | non-monotone | +0.07 | 0.07 | +2.3 | **yes** | +1.8 / -1.1 / +0.2 / +1.2 |
| punish.high_turnovers_won_per_10min | 5.37 | 6.33 | 8.87 | 10.45 | 8.49 | non-monotone | +3.12 | 2.02 | +3.8 | **yes** | +1.3 / **+3.4** / +1.8 / **-2.0** |
| punish.shot_pct_of_high_turnovers | 36.97 | 39.18 | 49.86 | 34.01 | 28.18 | non-monotone | -8.79 | 11.15 | -1.9 | no | +0.5 / **+2.4** / **-3.6** / -1.4 |
| trans.counterpress_pct | 30.79 | 33.84 | 47.57 | 51.95 | 49.14 | non-monotone | +18.35 | 6.41 | +7.0 | **yes** | +1.0 / **+4.5** / +1.9 / -1.2 |
| ref.fouls_per_10min | 0.62 | 0.50 | 0.71 | 1.17 | 1.08 | non-monotone | +0.46 | 0.59 | +1.9 | no | -0.6 / +1.2 / **+2.0** / -0.3 |
| contact.episodes_per_10min | 79.36 | 76.00 | 86.98 | 114.5 | 123.2 | non-monotone | +43.81 | 13.33 | +8.1 | **yes** | -0.6 / **+2.3** / **+5.1** / +1.5 |
| match.goals | 1.58 | 2.12 | 2.79 | 1.88 | 2.12 | non-monotone | +0.54 | 0.96 | +1.4 | no | +1.6 / +1.6 / **-2.4** / +0.7 |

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
| 5v5_amateur_vs_amateur_10min_12x1 | 13.08 **high** / 15 **high** | 35.82 **low** / 35.39 **low** | 0.50 / 0.75 | 0.17 / 0.17 | 0 / 0 | 86.06 / 86.87 |
| 5v5_semi_pro_vs_semi_pro_10min_12x1 | 11.17 / 13.58 **high** | 48.71 / 43.50 | 0.42 / 0.58 | 0.08 / 0 **low** | 0 / 0 | 86.13 / 86.25 |
| 5v5_professional_vs_professional_10min_12x1 | 17.50 **high** / 22.33 **high** | 48.96 / 49.09 | 0.75 / 0.67 | 0.08 / 0.08 | 0 / 0 | 85.08 / 85.57 |
| 5v5_world_class_vs_world_class_10min_12x1 | 13.33 **high** / 13.83 **high** | 65.28 **high** / 61.91 **high** | 1.33 / 1 | 0.25 / 0 **low** | 0 / 0 | 86.74 / 84.69 |
| 5v5_legendary_vs_legendary_10min_12x1 | 9.83 / 12.58 **high** | 71.74 **high** / 69.67 **high** | 1 / 1.17 | 0 **low** / 0.17 | 0 / 0 | 86.07 / 86.51 |
| 11v11_amateur_vs_amateur_10min_12x1 | 4.75 / 6.75 | 38.46 **low** / 44.09 **low** | 0.17 **low** / 0.50 | 0.08 / 0 **low** | 0 / 0 | 83.46 / 84.35 |
| 11v11_semi_pro_vs_semi_pro_10min_12x1 | 4.67 / 6.92 | 40 **low** / 61.60 **high** | 0.33 / 0.58 | 0 **low** / 0.17 | 0 / 0 | 83.12 / 83.47 |
| 11v11_professional_vs_professional_10min_12x1 | 6.75 / 6.83 | 47.46 / 60.55 **high** | 0.33 / 0.58 | 0 **low** / 0 **low** | 0 / 0 | 85.65 / 85.95 |
| 11v11_world_class_vs_world_class_10min_12x1 | 3.58 **low** / 5.50 | 62.94 **high** / 54.01 | 0.50 / 0.50 | 0.08 / 0.08 | 0 / 0 | 88.01 / 88.36 |
| 11v11_legendary_vs_legendary_10min_12x1 | 3.67 **low** / 3.83 **low** | 55.97 **high** / 61.53 **high** | 1.25 / 1.42 | 0.25 / 0.08 | 0 / 0 | 89.46 / 88.14 |

## 5v5 amateur vs amateur (10 min x 12 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 12 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `7195f595ec217d7c` | |
| 2 | `71b9e0a08ab1777f` | |
| 3 | `f72696f36812a0b4` | |
| 4 | `3d03bbf5ce35e386` | |
| 5 | `e7f9cee347e0d221` | |
| 6 | `03864fafa76bb994` | |
| 7 | `deec602a6b7e0158` | |
| 8 | `1f28f36d95cf6959` | |
| 9 | `28bd775d514e034c` | |
| 10 | `fb57181f0eab8a79` | |
| 11 | `992974b48b81c640` | |
| 12 | `ae614e7622c1ccda` | |

Match meta (mean over seeds): goals_total = 3.17, open_play_minutes = 10.01, open_play_pct_of_ticks = 95.43, shots_total = 28.08, ticks_simulated = 37762.5

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.50 | 0.75 | **0.62** |
| goals | 1.42 | 1.75 | **1.58** |
| offsides | 0.58 | 0.50 | **0.54** |
| passes_completed_pct | 87.35 | 88.05 | **87.70** |
| possession_pct | 50.07 | 49.93 | **50** |
| shots | 13.08 | 15 | **14.04** |
| shots_on_target | 4.67 | 5.17 | **4.92** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 13.08 | 15 | **14.04** |
| goals_per_shot | 0.10 | 0.12 | **0.11** |
| mean_distance_m | 12.87 | 12.91 | **12.89** |
| outside_box_pct | 65.45 | 63.57 | **64.51** |
| penalties | 0.08 | 0 | **0.04** |
| per_10min | 13.07 | 14.99 | **14.03** |
| sot_pct | 35.82 | 35.39 | **35.60** |
| xg | 2.20 | 2.53 | **2.36** |
| xg_per_10min | 2.20 | 2.52 | **2.36** |
| xg_per_shot | 0.17 | 0.17 | **0.17** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 147.0 | 147.0 | **147.0** |
| clearances_per_10min | 1.08 | 0.92 | **1.00** |
| completion.ground_pct | 88.86 | 90.00 | **89.43** |
| completion.lofted_pct | 60.34 | 62.28 | **61.31** |
| completion.switch_pct | 47.73 | 33.33 | **40.53** |
| completion.through_pct | 80.38 | 77.51 | **78.94** |
| completion_pct | 86.06 | 86.87 | **86.46** |
| forward_share_pct | 50.38 | 47.95 | **49.16** |
| ground_share_pct | 73.26 | 78.40 | **75.83** |
| intercepted_pct | 11.95 | 11.12 | **11.54** |
| lofted_share_pct | 3.21 | 2.95 | **3.08** |
| mean_length_m | 12.98 | 12.42 | **12.70** |
| restart_passes_per_10min | 10.57 | 9.74 | **10.16** |
| switch_share_pct | 1.69 | 1.27 | **1.48** |
| through_share_pct | 23.53 | 18.65 | **21.09** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 15.15 | 15.49 | **15.32** |
| interceptions_per_10min | 16.32 | 17.32 | **16.82** |
| tackle_attempts_per_10min | 5.66 | 5.16 | **5.41** |
| tackle_success_pct | 79.28 | 83.43 | **81.36** |
| tackles_won_per_10min | 4.58 | 4.16 | **4.37** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.50 | 0.46 | **0.48** |
| closing_down_median_s | 0.23 | 0.23 | **0.23** |
| closing_down_unpressed_pct | 49.66 | 48.68 | **49.17** |
| pressure_share_pct | 28.82 | 30.08 | **29.45** |
| receptions_per_10min | 161.6 | 159.4 | **160.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 6.48 | 4.40 | **5.44** |
| goals_within_10s_per_10min | 0.25 | 0.25 | **0.25** |
| high_turnovers_won_per_10min | 5.08 | 5.66 | **5.37** |
| shot_pct_of_high_turnovers | 32.82 | 41.12 | **36.97** |
| shots_within_10s_per_10min | 1.75 | 2.58 | **2.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.25 | 0 | **0.12** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.50 | 0.75 | **0.62** |
| fouls.challenge_per_10min | 0.42 | 0.67 | **0.54** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.08 | 0 | **0.04** |
| fouls.impeding_per_10min | 0 | 0.08 | **0.04** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.50 | 0.75 | **0.62** |
| fouls_per_yellow | 1.50 | 2.50 | **2** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.08 | 0 | **0.04** |
| penalties_conceded | 0 | 0.08 | **0.04** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.17 | 0.17 | **0.17** |
| yellow_cards_per_10min | 0.17 | 0.17 | **0.17** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 9.08 | 9.66 | **9.37** |
| controlled_player_episodes_per_10min | 54.21 | 53.04 | **53.63** |
| episodes_per_10min | 79.36 | 79.36 | **79.36** |
| initiated_per_10min | 40.72 | 38.64 | **39.68** |
| off_ball_episodes_per_10min | 60.62 | 60.62 | **60.62** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 40.45 | 36.52 | **38.48** |
| catches | 1.92 | 1.83 | **1.88** |
| claims_non_save | 0.83 | 0.67 | **0.75** |
| dive.count | 5.08 | 5 | **5.04** |
| dive.down_max_ticks | 36.08 | 32.92 | **34.50** |
| dive.down_mean_ticks | 19.25 | 21.44 | **20.34** |
| dive.duration_max_ticks | 55.17 | 47.75 | **51.46** |
| dive.duration_mean_ticks | 32.98 | 32.59 | **32.79** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.08 | 0 | **0.04** |
| dive.in_goal_scored_pct | 6.40 | 3.75 | **5.07** |
| dive.live_ball_down.airborne_ticks_per_10min | 68.94 | 68.13 | **68.54** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 77.69 | 74.88 | **76.28** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 12.07 | 9.57 | **10.82** |
| dive.live_ball_down_ticks | 89.83 | 84.50 | **87.17** |
| dive.live_ball_down_ticks_per_10min | 89.76 | 84.45 | **87.10** |
| dive.per_10min | 5.08 | 5.00 | **5.04** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 58.65 | 61.61 | **60.13** |
| excursion_mean_s | 0.16 | 0.16 | **0.16** |
| excursions_gt1s_per_10min | 0 | 0.08 | **0.04** |
| gathers | 2.75 | 2.50 | **2.62** |
| goals_conceded | 1.75 | 1.42 | **1.58** |
| goals_conceded_gk_gt3m_off_line | 1.08 | 0.67 | **0.88** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.42 | 1.44 | **1.43** |
| hands.hold_mean_s | 1.16 | 1.56 | **1.36** |
| hands.holds | 2.33 | 2 | **2.17** |
| line_dist_at_conceded_shot_mean_m | 2.76 | 1.91 | **2.34** |
| line_dist_max_m | 5.29 | 5.55 | **5.42** |
| line_dist_mean_m | 3.05 | 3.06 | **3.05** |
| parries | 2.17 | 2.17 | **2.17** |
| parry_central_rest_pct | 2.50 | 0 | **1.25** |
| pct_outside_6yd | 0.03 | 0.03 | **0.03** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.08 | 0.08 | **0.08** |
| rush_count | 0.33 | 0.33 | **0.33** |
| rush_per_10min | 0.33 | 0.33 | **0.33** |
| saves | 4.75 | 4.50 | **4.62** |
| tips_over | 0.67 | 0.50 | **0.58** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.18 | 9.68 | **9.43** |
| attacking.anchor_dist_m.forward | 10.88 | 11.42 | **11.15** |
| attacking.anchor_dist_m.goalkeeper | 1.13 | 1.11 | **1.12** |
| attacking.anchor_dist_m.midfielder | 14.64 | 16.27 | **15.45** |
| attacking.anchor_dist_shape_m.defender | 4.91 | 4.91 | **4.91** |
| attacking.anchor_dist_shape_m.forward | 8.66 | 9.17 | **8.92** |
| attacking.anchor_dist_shape_m.midfielder | 7.93 | 9.56 | **8.74** |
| attacking.bbox_area_m2 | 418.6 | 413.9 | **416.3** |
| attacking.bbox_depth_m | 21.14 | 20.94 | **21.04** |
| attacking.bbox_width_m | 19.62 | 19.62 | **19.62** |
| attacking.length_m | 21.14 | 20.94 | **21.04** |
| attacking.nearest_mate_mean_m | 12.16 | 12.08 | **12.12** |
| attacking.nearest_mate_p10_m | 5.63 | 5.33 | **5.48** |
| attacking.pct_of_open_play | 50.25 | 49.75 | **50** |
| attacking.stretch_m | 10.62 | 10.57 | **10.60** |
| attacking.width_m | 19.62 | 19.62 | **19.62** |
| defending.anchor_dist_m.defender | 8.09 | 8.16 | **8.13** |
| defending.anchor_dist_m.forward | 15.61 | 15.08 | **15.35** |
| defending.anchor_dist_m.goalkeeper | 1.42 | 1.41 | **1.42** |
| defending.anchor_dist_m.midfielder | 13.58 | 13.66 | **13.62** |
| defending.anchor_dist_shape_m.defender | 7.82 | 7.92 | **7.87** |
| defending.anchor_dist_shape_m.forward | 8.50 | 8.56 | **8.53** |
| defending.anchor_dist_shape_m.midfielder | 7.00 | 7.42 | **7.21** |
| defending.bbox_area_m2 | 290.7 | 288.1 | **289.4** |
| defending.bbox_depth_m | 16.34 | 16.13 | **16.23** |
| defending.bbox_width_m | 17.14 | 17.29 | **17.22** |
| defending.length_m | 16.34 | 16.13 | **16.23** |
| defending.line_x_std_m | 4.60 | 4.41 | **4.51** |
| defending.line_x_variance_m2 | 31.40 | 28.97 | **30.19** |
| defending.nearest_mate_mean_m | 10.31 | 10.35 | **10.33** |
| defending.nearest_mate_p10_m | 5.52 | 5.53 | **5.53** |
| defending.pct_of_open_play | 49.75 | 50.25 | **50** |
| defending.pct_outfield_behind_ball | 61.53 | 63.04 | **62.28** |
| defending.stretch_m | 8.63 | 8.61 | **8.62** |
| defending.swarm2_pct | 0.12 | 0.06 | **0.09** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 17.14 | 17.29 | **17.22** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 23.73 | 22.57 | **23.15** |
| counterpress_pct | 33.87 | 27.71 | **30.79** |
| forward_recovery_speed_mps_0_5s | 6.26 | 6.22 | **6.24** |
| forward_sprint_share_0_5s | 55.31 | 54.85 | **55.08** |
| forward_sprint_share_0_5s_7mps | 45.28 | 43.99 | **44.63** |
| forwards_staying_high_mean | 0.82 | 0.81 | **0.82** |
| in_shape_at_turnover_pct | 40.29 | 38.27 | **39.28** |
| mid_recovery_speed_mps_0_5s | 6.42 | 6.36 | **6.39** |
| mid_sprint_share_0_5s | 58.76 | 57.21 | **57.98** |
| mid_sprint_share_0_5s_7mps | 48.02 | 46.22 | **47.12** |
| outfield_stamina_end_permille | 992.1 | 993.8 | **993.0** |
| pct_outfield_behind_ball_at_3s | 58.27 | 57.40 | **57.83** |
| pct_outfield_behind_ball_at_6s | 67.78 | 63.29 | **65.53** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 11.01 | 12.23 | **11.62** |
| time_to_shape_s | 1.39 | 1.37 | **1.38** |
| time_to_shape_static_capped_pct | 1.01 | 0.49 | **0.75** |
| time_to_shape_static_excluded_pct | 30.83 | 28.10 | **29.46** |
| time_to_shape_static_s | 1.62 | 1.47 | **1.55** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.80 | 22.63 | **22.72** |
| cluster_pct | 0.95 | 1.16 | **1.06** |
| depth_m | 21.17 | 20.98 | **21.07** |
| forward_options_mean | 0.32 | 0.26 | **0.29** |
| nearest_option_dist_m | 13.07 | 13.19 | **13.13** |
| open_options_mean | 1.47 | 1.44 | **1.45** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 66.83 | 65.76 | **66.29** |
| passes_completed_tracked | 123.2 | 125.4 | **124.3** |
| release_pass_completed_pct | 66.36 | 66.80 | **66.58** |
| releases_per_10min | 17.57 | 15.15 | **16.36** |
| run_abandon_per_10min | 0.08 | 0.17 | **0.12** |
| runs_in_behind_per_10min | 7.41 | 6.41 | **6.91** |
| ticks_with_le1_option_pct | 46.62 | 48.09 | **47.35** |
| width_m | 20.07 | 20.36 | **20.22** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.51 | 11.57 | **11.54** |
| accel_gt10_pct | 42.69 | 42.63 | **42.66** |
| accel_mean_mps2 | 11.48 | 11.54 | **11.51** |
| class_time_pct.0 | 11.88 | 11.75 | **11.82** |
| class_time_pct.1 | 7.93 | 7.94 | **7.93** |
| class_time_pct.2 | 60.14 | 59.81 | **59.97** |
| class_time_pct.3 | 20.05 | 20.51 | **20.28** |
| dspeed_max_mps_per_tick | 6.54 | 6.83 | **6.68** |
| heading_change_p95_deg_per_tick_gt3mps | 4.37 | 4.40 | **4.38** |
| heading_change_pct.0_10 | 98.07 | 98.08 | **98.08** |
| heading_change_pct.10_45 | 1.92 | 1.92 | **1.92** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 13.54 | 12.94 | **13.24** |
| lateral_accel_mean_mps2 | 7.41 | 7.50 | **7.46** |
| reversals_per_player_min | 0.02 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 119.6 | 113.3 | **116.5** |
| side_flips_by_class.0_share_pct | 52.01 | 50.28 | **51.15** |
| side_flips_by_class.1_per_player_min | 20.21 | 21.32 | **20.77** |
| side_flips_by_class.1_share_pct | 5.92 | 6.47 | **6.20** |
| side_flips_by_class.2_per_player_min | 15.86 | 15.69 | **15.78** |
| side_flips_by_class.2_share_pct | 34.96 | 35.50 | **35.23** |
| side_flips_by_class.3_per_player_min | 9.64 | 10.00 | **9.82** |
| side_flips_by_class.3_share_pct | 7.10 | 7.74 | **7.42** |
| side_flips_cause.desired_per_player_min | 13.28 | 12.73 | **13.01** |
| side_flips_cause.filter_per_player_min | 11.76 | 11.49 | **11.62** |
| side_flips_cause.limiter_per_player_min | 1.07 | 0.98 | **1.03** |
| side_flips_cause.sampler_per_player_min | 1.19 | 1.24 | **1.22** |
| side_flips_per_player_min | 27.30 | 26.45 | **26.88** |
| side_flips_schmitt_per_player_min | 38.11 | 38.31 | **38.21** |
| side_flips_speed_ge3_per_player_min | 31.92 | 31.53 | **31.72** |
| side_flips_speed_lt3_per_player_min | 19.07 | 17.13 | **18.10** |
| speed_oscillation_pct | 5.34 | 5.35 | **5.35** |
| turn_rate_mean_deg_per_s | 101.3 | 101.2 | **101.2** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.06 | 0.06 | **0.06** |
| any.depth_mean_m | 0.06 | 0.06 | **0.06** |
| any.events_per_min | 0.05 | 0.05 | **0.05** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.04 | 0.04 | **0.04** |
| any.ticks_per_min | 0.05 | 0.05 | **0.05** |
| correction_vel_corrected_p50_mps | 0.35 | 0.35 | **0.35** |
| correction_vel_corrected_p99_mps | 11.34 | 12.34 | **11.84** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 11.67 | 12.71 | **12.19** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.03 | 0.03 | **0.03** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.01 | 0.01 | **0.01** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.01 | 0.01 | **0.01** |
| teammate.depth_max_m | 0.04 | 0.04 | **0.04** |
| teammate.depth_mean_m | 0.04 | 0.04 | **0.04** |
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
| depth.max_cm | 5.52 | 5.52 | **5.52** |
| depth.mean_cm | 16.56 | 16.56 | **16.56** |
| depth.onset_closing_speed_mean_mps | 0.94 | 0.94 | **0.94** |
| depth.onset_closing_speed_shallow_mean_mps | 0.94 | 0.94 | **0.94** |
| depth.restart_onset_episodes_per_10min | 0.42 | 0.42 | **0.42** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.42 | 0.42 | **0.42** |
| depth.ticks_gt5cm_per_10min | 0.42 | 0.42 | **0.42** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 28.49 | 28.49 | **28.49** |
| dual_chaser_pct_of_loose | 13.29 | 13.56 | **13.43** |
| dual_chaser_ticks_per_min | 255.9 | 261.2 | **258.5** |
| engagers3_pct_of_carrier_ticks | 0 | 0.00 | **0.00** |
| engagers3_ticks_per_min | 0 | 0.02 | **0.01** |
| mark_steal_per_defender_min | 0.12 | 0.11 | **0.12** |
| max_simultaneous_chasers | 3.25 | 3.42 | **3.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 3.42 | 3.25 | **3.33** |
| headers_clear | 0.50 | 1.08 | **0.79** |
| headers_pass | 0.25 | 0.50 | **0.38** |
| headers_shot | 2.67 | 1.67 | **2.17** |
| jumps_gk | 5.92 | 5.58 | **5.75** |
| jumps_outfield | 7.92 | 8.50 | **8.21** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 21.04 | 16.23 | 31-46 |
| width_m | 19.62 | 17.22 | 35-48 |
| stretch_m | 10.60 | 8.62 | 7-16 |
| nearest_mate_mean_m | 12.12 | 10.33 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.48 | 5.53 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 semi_pro vs semi_pro (10 min x 12 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 12 --seed-base 1 --minutes 10 --home-difficulty semi_pro --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `380c5ffdfdd841db` | |
| 2 | `1ddfda036b65f3b9` | |
| 3 | `e3804f2106ffd482` | |
| 4 | `171a16f2cb5f71f2` | |
| 5 | `57e23a02010b540d` | |
| 6 | `7b2af2ac9e5128b7` | |
| 7 | `f1791eec2a60dac8` | |
| 8 | `ab61e1c35b6b3d60` | |
| 9 | `f18a659000071c80` | |
| 10 | `95d9b80662f26f58` | |
| 11 | `5c28291859d1692b` | |
| 12 | `aea658f35305eb71` | |

Match meta (mean over seeds): goals_total = 4.25, open_play_minutes = 10.01, open_play_pct_of_ticks = 95.10, shots_total = 24.75, ticks_simulated = 37905.2

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.42 | 0.58 | **0.50** |
| goals | 1.92 | 2.33 | **2.12** |
| offsides | 0.25 | 0.83 | **0.54** |
| passes_completed_pct | 85.53 | 85.79 | **85.66** |
| possession_pct | 49.52 | 50.48 | **50** |
| shots | 11.17 | 13.58 | **12.38** |
| shots_on_target | 5.75 | 6.08 | **5.92** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 11.17 | 13.58 | **12.38** |
| goals_per_shot | 0.16 | 0.17 | **0.17** |
| mean_distance_m | 11.81 | 11.74 | **11.78** |
| outside_box_pct | 55.38 | 52.42 | **53.90** |
| penalties | 0.08 | 0.08 | **0.08** |
| per_10min | 11.16 | 13.57 | **12.36** |
| sot_pct | 48.71 | 43.50 | **46.11** |
| xg | 2.11 | 2.72 | **2.41** |
| xg_per_10min | 2.11 | 2.71 | **2.41** |
| xg_per_shot | 0.19 | 0.20 | **0.19** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 150.8 | 157.1 | **154.0** |
| clearances_per_10min | 0.83 | 0.67 | **0.75** |
| completion.ground_pct | 91.75 | 91.85 | **91.80** |
| completion.lofted_pct | 60.08 | 49.65 | **54.87** |
| completion.switch_pct | 31.94 | 45.33 | **38.64** |
| completion.through_pct | 79.44 | 78.77 | **79.10** |
| completion_pct | 86.13 | 86.25 | **86.19** |
| forward_share_pct | 55.17 | 52.64 | **53.91** |
| ground_share_pct | 59.79 | 62.08 | **60.93** |
| intercepted_pct | 12.05 | 11.57 | **11.81** |
| lofted_share_pct | 3.16 | 3.20 | **3.18** |
| mean_length_m | 13.63 | 13.23 | **13.43** |
| restart_passes_per_10min | 10.16 | 6.08 | **8.12** |
| switch_share_pct | 2.69 | 3.26 | **2.98** |
| through_share_pct | 37.05 | 34.72 | **35.89** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 18.73 | 17.98 | **18.35** |
| interceptions_per_10min | 18.06 | 18.15 | **18.10** |
| tackle_attempts_per_10min | 14.73 | 18.15 | **16.44** |
| tackle_success_pct | 43.43 | 51.69 | **47.56** |
| tackles_won_per_10min | 6.33 | 9.32 | **7.82** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.42 | 0.40 | **0.41** |
| closing_down_median_s | 0.13 | 0.11 | **0.12** |
| closing_down_unpressed_pct | 48.17 | 48.82 | **48.49** |
| pressure_share_pct | 29.59 | 27.78 | **28.68** |
| receptions_per_10min | 170.0 | 165.2 | **167.6** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 6.46 | 9.52 | **7.99** |
| goals_within_10s_per_10min | 0.33 | 0.50 | **0.42** |
| high_turnovers_won_per_10min | 5.41 | 7.24 | **6.33** |
| shot_pct_of_high_turnovers | 36.04 | 42.31 | **39.18** |
| shots_within_10s_per_10min | 2.00 | 3.08 | **2.54** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.17 | 0.33 | **0.25** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.42 | 0.58 | **0.50** |
| fouls.challenge_per_10min | 0.42 | 0.50 | **0.46** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.08 | **0.04** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.42 | 0.58 | **0.50** |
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
| carrier_episodes_per_10min | 12.40 | 11.82 | **12.11** |
| controlled_player_episodes_per_10min | 51.19 | 50.03 | **50.61** |
| episodes_per_10min | 76.00 | 76.00 | **76.00** |
| initiated_per_10min | 38.04 | 37.96 | **38.00** |
| off_ball_episodes_per_10min | 51.77 | 51.77 | **51.77** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 53.98 | 52.08 | **53.03** |
| catches | 3.25 | 2.83 | **3.04** |
| claims_non_save | 1 | 0.92 | **0.96** |
| dive.count | 6.75 | 6.33 | **6.54** |
| dive.down_max_ticks | 36.75 | 33.50 | **35.12** |
| dive.down_mean_ticks | 21.21 | 18.54 | **19.88** |
| dive.duration_max_ticks | 56.58 | 49.83 | **53.21** |
| dive.duration_mean_ticks | 35.09 | 32.39 | **33.74** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.08 | **0.04** |
| dive.in_goal_scored_pct | 11.82 | 6.61 | **9.21** |
| dive.live_ball_down.airborne_ticks_per_10min | 75.26 | 73.20 | **74.23** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 84.59 | 79.36 | **81.98** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0.08 | 0 | **0.04** |
| dive.live_ball_down.scramble_ticks_per_10min | 9.49 | 15.66 | **12.57** |
| dive.live_ball_down_ticks | 94.25 | 95.08 | **94.67** |
| dive.live_ball_down_ticks_per_10min | 94.17 | 95.01 | **94.59** |
| dive.per_10min | 6.74 | 6.33 | **6.54** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 66.59 | 63.06 | **64.82** |
| excursion_mean_s | 0.06 | 0.19 | **0.13** |
| excursions_gt1s_per_10min | 0 | 0.08 | **0.04** |
| gathers | 4.25 | 3.75 | **4** |
| goals_conceded | 2.33 | 1.92 | **2.12** |
| goals_conceded_gk_gt3m_off_line | 0.83 | 1.25 | **1.04** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.69 | 1.36 | **1.53** |
| hands.hold_mean_s | 1.33 | 1.22 | **1.27** |
| hands.holds | 3.75 | 3.25 | **3.50** |
| line_dist_at_conceded_shot_mean_m | 2.14 | 2.64 | **2.39** |
| line_dist_max_m | 5.28 | 5.53 | **5.41** |
| line_dist_mean_m | 3.05 | 3.09 | **3.07** |
| parries | 2 | 2.33 | **2.17** |
| parry_central_rest_pct | 4.55 | 3.03 | **3.79** |
| pct_outside_6yd | 0.01 | 0.03 | **0.02** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.17 | **0.08** |
| rush_count | 0.42 | 0.50 | **0.46** |
| rush_per_10min | 0.42 | 0.50 | **0.46** |
| saves | 5.83 | 5.42 | **5.62** |
| tips_over | 0.58 | 0.25 | **0.42** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.85 | 9.24 | **9.04** |
| attacking.anchor_dist_m.forward | 11.72 | 11.77 | **11.74** |
| attacking.anchor_dist_m.goalkeeper | 1.13 | 1.12 | **1.13** |
| attacking.anchor_dist_m.midfielder | 15.48 | 15.53 | **15.51** |
| attacking.anchor_dist_shape_m.defender | 4.86 | 4.95 | **4.90** |
| attacking.anchor_dist_shape_m.forward | 8.79 | 9.16 | **8.97** |
| attacking.anchor_dist_shape_m.midfielder | 9.35 | 8.86 | **9.10** |
| attacking.bbox_area_m2 | 408.2 | 405.7 | **406.9** |
| attacking.bbox_depth_m | 20.84 | 20.91 | **20.88** |
| attacking.bbox_width_m | 19.24 | 19.24 | **19.24** |
| attacking.length_m | 20.84 | 20.91 | **20.88** |
| attacking.nearest_mate_mean_m | 11.98 | 11.96 | **11.97** |
| attacking.nearest_mate_p10_m | 5.45 | 5.23 | **5.34** |
| attacking.pct_of_open_play | 49.54 | 50.46 | **50** |
| attacking.stretch_m | 10.43 | 10.46 | **10.44** |
| attacking.width_m | 19.24 | 19.24 | **19.24** |
| defending.anchor_dist_m.defender | 8.12 | 8.36 | **8.24** |
| defending.anchor_dist_m.forward | 15.43 | 14.67 | **15.05** |
| defending.anchor_dist_m.goalkeeper | 1.40 | 1.37 | **1.38** |
| defending.anchor_dist_m.midfielder | 14.72 | 13.49 | **14.11** |
| defending.anchor_dist_shape_m.defender | 7.71 | 7.68 | **7.70** |
| defending.anchor_dist_shape_m.forward | 8.73 | 8.64 | **8.68** |
| defending.anchor_dist_shape_m.midfielder | 8.35 | 7.28 | **7.81** |
| defending.bbox_area_m2 | 282.7 | 294.5 | **288.6** |
| defending.bbox_depth_m | 16.20 | 16.61 | **16.41** |
| defending.bbox_width_m | 16.87 | 17.18 | **17.03** |
| defending.length_m | 16.20 | 16.61 | **16.41** |
| defending.line_x_std_m | 4.71 | 4.71 | **4.71** |
| defending.line_x_variance_m2 | 33.23 | 32.73 | **32.98** |
| defending.nearest_mate_mean_m | 10.14 | 10.37 | **10.26** |
| defending.nearest_mate_p10_m | 5.26 | 5.42 | **5.34** |
| defending.pct_of_open_play | 50.46 | 49.54 | **50** |
| defending.pct_outfield_behind_ball | 59.78 | 63.23 | **61.51** |
| defending.stretch_m | 8.54 | 8.72 | **8.63** |
| defending.swarm2_pct | 0.17 | 0.06 | **0.11** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.87 | 17.18 | **17.03** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 29.47 | 27.30 | **28.38** |
| counterpress_pct | 30.15 | 37.54 | **33.84** |
| forward_recovery_speed_mps_0_5s | 6.10 | 6.43 | **6.27** |
| forward_sprint_share_0_5s | 52.57 | 58.78 | **55.68** |
| forward_sprint_share_0_5s_7mps | 41.67 | 47.48 | **44.57** |
| forwards_staying_high_mean | 0.82 | 0.83 | **0.83** |
| in_shape_at_turnover_pct | 39.18 | 40.77 | **39.98** |
| mid_recovery_speed_mps_0_5s | 6.49 | 6.52 | **6.50** |
| mid_sprint_share_0_5s | 60.29 | 60.32 | **60.31** |
| mid_sprint_share_0_5s_7mps | 49.01 | 49.81 | **49.41** |
| outfield_stamina_end_permille | 989.4 | 990.1 | **989.8** |
| pct_outfield_behind_ball_at_3s | 59.16 | 60.15 | **59.66** |
| pct_outfield_behind_ball_at_6s | 63.04 | 62.46 | **62.75** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 13.01 | 12.33 | **12.67** |
| time_to_shape_s | 1.45 | 1.33 | **1.39** |
| time_to_shape_static_capped_pct | 1.06 | 0 | **0.53** |
| time_to_shape_static_excluded_pct | 33.51 | 29.47 | **31.49** |
| time_to_shape_static_s | 1.37 | 1.26 | **1.31** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.83 | 22.46 | **22.14** |
| cluster_pct | 1.28 | 1.54 | **1.41** |
| depth_m | 21.04 | 21.06 | **21.05** |
| forward_options_mean | 0.31 | 0.25 | **0.28** |
| nearest_option_dist_m | 12.96 | 13.26 | **13.11** |
| open_options_mean | 1.47 | 1.38 | **1.42** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 65.45 | 63.98 | **64.71** |
| passes_completed_tracked | 125.3 | 131.1 | **128.2** |
| release_pass_completed_pct | 57.72 | 56.60 | **57.16** |
| releases_per_10min | 26.39 | 24.47 | **25.43** |
| run_abandon_per_10min | 0.42 | 0.17 | **0.29** |
| runs_in_behind_per_10min | 6.24 | 5.16 | **5.70** |
| ticks_with_le1_option_pct | 45.92 | 50.42 | **48.17** |
| width_m | 19.87 | 19.73 | **19.80** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.66 | 11.60 | **11.63** |
| accel_gt10_pct | 43.35 | 42.71 | **43.03** |
| accel_mean_mps2 | 11.61 | 11.56 | **11.58** |
| class_time_pct.0 | 11.91 | 11.98 | **11.94** |
| class_time_pct.1 | 7.97 | 7.72 | **7.84** |
| class_time_pct.2 | 60.68 | 60.53 | **60.61** |
| class_time_pct.3 | 19.44 | 19.78 | **19.61** |
| dspeed_max_mps_per_tick | 6.36 | 6.57 | **6.46** |
| heading_change_p95_deg_per_tick_gt3mps | 4.37 | 4.40 | **4.38** |
| heading_change_pct.0_10 | 98.11 | 98.07 | **98.09** |
| heading_change_pct.10_45 | 1.88 | 1.92 | **1.90** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 13.81 | 13.66 | **13.73** |
| lateral_accel_mean_mps2 | 7.48 | 7.59 | **7.54** |
| reversals_per_player_min | 0.00 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 118.7 | 120.9 | **119.8** |
| side_flips_by_class.0_share_pct | 50.11 | 51.42 | **50.76** |
| side_flips_by_class.1_per_player_min | 20.66 | 20.10 | **20.38** |
| side_flips_by_class.1_share_pct | 5.82 | 5.51 | **5.66** |
| side_flips_by_class.2_per_player_min | 17.06 | 16.57 | **16.81** |
| side_flips_by_class.2_share_pct | 36.69 | 35.69 | **36.19** |
| side_flips_by_class.3_per_player_min | 10.75 | 10.51 | **10.63** |
| side_flips_by_class.3_share_pct | 7.39 | 7.38 | **7.38** |
| side_flips_cause.desired_per_player_min | 14.10 | 14.05 | **14.07** |
| side_flips_cause.filter_per_player_min | 11.74 | 11.83 | **11.79** |
| side_flips_cause.limiter_per_player_min | 0.91 | 0.90 | **0.91** |
| side_flips_cause.sampler_per_player_min | 1.44 | 1.36 | **1.40** |
| side_flips_per_player_min | 28.20 | 28.13 | **28.17** |
| side_flips_schmitt_per_player_min | 39.24 | 38.95 | **39.10** |
| side_flips_speed_ge3_per_player_min | 32.95 | 33.57 | **33.26** |
| side_flips_speed_lt3_per_player_min | 19.13 | 17.88 | **18.51** |
| speed_oscillation_pct | 5.40 | 5.38 | **5.39** |
| turn_rate_mean_deg_per_s | 100.7 | 101.1 | **100.9** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.04 | 0.04 | **0.04** |
| any.depth_mean_m | 0.02 | 0.02 | **0.02** |
| any.events_per_min | 0.02 | 0.02 | **0.02** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.03 | 0.03 | **0.03** |
| any.ticks_per_min | 0.04 | 0.04 | **0.04** |
| correction_vel_corrected_p50_mps | 0.46 | 0.45 | **0.45** |
| correction_vel_corrected_p99_mps | 12.18 | 11.94 | **12.06** |
| correction_vel_corrected_pct | 0.07 | 0.07 | **0.07** |
| correction_vel_max_mps | 12.68 | 12.44 | **12.56** |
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
| teammate.depth_max_m | 0 | 0.04 | **0.02** |
| teammate.depth_mean_m | 0 | 0.02 | **0.01** |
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
| depth.max_cm | 3.75 | 3.75 | **3.75** |
| depth.mean_cm | 9.84 | 9.84 | **9.84** |
| depth.onset_closing_speed_mean_mps | 10.68 | 10.68 | **10.68** |
| depth.onset_closing_speed_shallow_mean_mps | 10.68 | 10.68 | **10.68** |
| depth.restart_onset_episodes_per_10min | 0.17 | 0.17 | **0.17** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.17 | 0.17 | **0.17** |
| depth.ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 30.41 | 30.16 | **30.29** |
| dual_chaser_pct_of_loose | 15.16 | 14.78 | **14.97** |
| dual_chaser_ticks_per_min | 295.3 | 288.3 | **291.8** |
| engagers3_pct_of_carrier_ticks | 0.03 | 0 | **0.01** |
| engagers3_ticks_per_min | 0.24 | 0 | **0.12** |
| mark_steal_per_defender_min | 0.12 | 0.10 | **0.11** |
| max_simultaneous_chasers | 3.75 | 3.50 | **3.62** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 2.83 | 3.75 | **3.29** |
| headers_clear | 1 | 1.25 | **1.12** |
| headers_pass | 0.67 | 0.75 | **0.71** |
| headers_shot | 1.17 | 1.75 | **1.46** |
| jumps_gk | 7.08 | 6.25 | **6.67** |
| jumps_outfield | 7.50 | 7.33 | **7.42** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.88 | 16.41 | 31-46 |
| width_m | 19.24 | 17.03 | 35-48 |
| stretch_m | 10.44 | 8.63 | 7-16 |
| nearest_mate_mean_m | 11.97 | 10.26 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.34 | 5.34 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs professional (10 min x 12 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 12 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `eb05ce534c1fe167` | |
| 2 | `5ec42483a223264a` | |
| 3 | `052cd7fe06365258` | |
| 4 | `a78c1538ed18ea7b` | |
| 5 | `28403d1e36f32d6a` | |
| 6 | `4bf77ef0de70a03d` | |
| 7 | `5dbd39645012bd7f` | |
| 8 | `4fc5fc64b992d658` | |
| 9 | `7fdc8d3f06cd6b23` | |
| 10 | `41364b75e28c10a6` | |
| 11 | `8ff650f4eb925745` | |
| 12 | `a4cdd4a2256bad96` | |

Match meta (mean over seeds): goals_total = 5.58, open_play_minutes = 10.01, open_play_pct_of_ticks = 93.62, shots_total = 39.83, ticks_simulated = 38507.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.75 | 0.67 | **0.71** |
| goals | 2.25 | 3.33 | **2.79** |
| offsides | 0.42 | 0.50 | **0.46** |
| passes_completed_pct | 84.99 | 85.17 | **85.08** |
| possession_pct | 50.21 | 49.79 | **50** |
| shots | 17.50 | 22.33 | **19.92** |
| shots_on_target | 8.75 | 10.83 | **9.79** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 17.50 | 22.33 | **19.92** |
| goals_per_shot | 0.12 | 0.15 | **0.14** |
| mean_distance_m | 11.99 | 12.18 | **12.08** |
| outside_box_pct | 56.73 | 60.11 | **58.42** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 17.48 | 22.31 | **19.89** |
| sot_pct | 48.96 | 49.09 | **49.03** |
| xg | 3.00 | 3.86 | **3.43** |
| xg_per_10min | 2.99 | 3.86 | **3.43** |
| xg_per_shot | 0.17 | 0.17 | **0.17** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 160.7 | 154.7 | **157.7** |
| clearances_per_10min | 1.42 | 1.83 | **1.62** |
| completion.ground_pct | 93.40 | 92.83 | **93.12** |
| completion.lofted_pct | 55.14 | 68.39 | **61.76** |
| completion.switch_pct | 32.23 | 30.55 | **31.39** |
| completion.through_pct | 77.64 | 78.57 | **78.11** |
| completion_pct | 85.08 | 85.57 | **85.33** |
| forward_share_pct | 60.36 | 57.40 | **58.88** |
| ground_share_pct | 51.64 | 52.48 | **52.06** |
| intercepted_pct | 13.14 | 12.18 | **12.66** |
| lofted_share_pct | 2.75 | 4.25 | **3.50** |
| mean_length_m | 13.82 | 13.42 | **13.62** |
| restart_passes_per_10min | 11.57 | 9.82 | **10.70** |
| switch_share_pct | 4.13 | 3.80 | **3.97** |
| through_share_pct | 45.61 | 43.28 | **44.44** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 18.15 | 19.40 | **18.77** |
| interceptions_per_10min | 18.81 | 21.06 | **19.94** |
| tackle_attempts_per_10min | 19.73 | 23.81 | **21.77** |
| tackle_success_pct | 56.85 | 57.77 | **57.31** |
| tackles_won_per_10min | 11.07 | 13.82 | **12.45** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.33 | 0.37 | **0.35** |
| closing_down_median_s | 0.07 | 0.07 | **0.07** |
| closing_down_unpressed_pct | 45.74 | 44.60 | **45.17** |
| pressure_share_pct | 29.16 | 29.17 | **29.16** |
| receptions_per_10min | 179.2 | 183.8 | **181.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 5.67 | 11.51 | **8.59** |
| goals_within_10s_per_10min | 0.42 | 1.17 | **0.79** |
| high_turnovers_won_per_10min | 7.57 | 10.16 | **8.87** |
| shot_pct_of_high_turnovers | 50.31 | 49.40 | **49.86** |
| shots_within_10s_per_10min | 3.83 | 5.41 | **4.62** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.42 | 0.33 | **0.38** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.75 | 0.67 | **0.71** |
| fouls.challenge_per_10min | 0.50 | 0.58 | **0.54** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.08 | 0.08 | **0.08** |
| fouls.impeding_per_10min | 0.17 | 0 | **0.08** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.75 | 0.67 | **0.71** |
| fouls_per_yellow | 2 | 1 | **1.50** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0.33 | **0.17** |
| penalties_conceded | 0.33 | 0 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.08 | 0.08 | **0.08** |
| yellow_cards_per_10min | 0.08 | 0.08 | **0.08** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 16.23 | 15.15 | **15.69** |
| controlled_player_episodes_per_10min | 56.68 | 58.76 | **57.72** |
| episodes_per_10min | 86.98 | 86.98 | **86.98** |
| initiated_per_10min | 41.70 | 45.28 | **43.49** |
| off_ball_episodes_per_10min | 55.60 | 55.60 | **55.60** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 45.85 | 55.44 | **50.64** |
| catches | 4.92 | 4.25 | **4.58** |
| claims_non_save | 0.33 | 0.75 | **0.54** |
| dive.count | 13.67 | 9.33 | **11.50** |
| dive.down_max_ticks | 42.75 | 42.33 | **42.54** |
| dive.down_mean_ticks | 20.60 | 21.51 | **21.06** |
| dive.duration_max_ticks | 61.25 | 62.08 | **61.67** |
| dive.duration_mean_ticks | 34.35 | 31.70 | **33.02** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.17 | 0 | **0.08** |
| dive.in_goal_scored_pct | 10.27 | 6.97 | **8.62** |
| dive.live_ball_down.airborne_ticks_per_10min | 170.0 | 112.7 | **141.3** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 192.3 | 122.7 | **157.5** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0.58 | 1.42 | **1.00** |
| dive.live_ball_down.scramble_ticks_per_10min | 23.13 | 15.97 | **19.55** |
| dive.live_ball_down_ticks | 216.2 | 140.2 | **178.2** |
| dive.live_ball_down_ticks_per_10min | 216.0 | 140.0 | **178.0** |
| dive.per_10min | 13.65 | 9.32 | **11.49** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 66.66 | 62.91 | **64.78** |
| excursion_mean_s | 0.17 | 0.08 | **0.12** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 5.25 | 5 | **5.12** |
| goals_conceded | 3.33 | 2.25 | **2.79** |
| goals_conceded_gk_gt3m_off_line | 2 | 1.67 | **1.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.93 | 1.92 | **1.93** |
| hands.hold_mean_s | 1.41 | 1.39 | **1.40** |
| hands.holds | 5.17 | 4.83 | **5** |
| line_dist_at_conceded_shot_mean_m | 2.98 | 2.51 | **2.74** |
| line_dist_max_m | 5.47 | 5.23 | **5.35** |
| line_dist_mean_m | 3.06 | 3.09 | **3.08** |
| parries | 5.25 | 2.92 | **4.08** |
| parry_central_rest_pct | 0 | 7.88 | **3.94** |
| pct_outside_6yd | 0.03 | 0.02 | **0.02** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.08 | 0.08 | **0.08** |
| rush_count | 0.67 | 0.33 | **0.50** |
| rush_per_10min | 0.67 | 0.33 | **0.50** |
| saves | 10.92 | 7.92 | **9.42** |
| tips_over | 0.75 | 0.75 | **0.75** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.42 | 8.83 | **8.62** |
| attacking.anchor_dist_m.forward | 12.44 | 11.87 | **12.16** |
| attacking.anchor_dist_m.goalkeeper | 1.16 | 1.13 | **1.14** |
| attacking.anchor_dist_m.midfielder | 13.97 | 14.12 | **14.04** |
| attacking.anchor_dist_shape_m.defender | 5.15 | 5.13 | **5.14** |
| attacking.anchor_dist_shape_m.forward | 9.03 | 8.93 | **8.98** |
| attacking.anchor_dist_shape_m.midfielder | 8.38 | 8.31 | **8.34** |
| attacking.bbox_area_m2 | 378.2 | 391.5 | **384.9** |
| attacking.bbox_depth_m | 20.04 | 20.23 | **20.13** |
| attacking.bbox_width_m | 18.55 | 18.94 | **18.75** |
| attacking.length_m | 20.04 | 20.23 | **20.13** |
| attacking.nearest_mate_mean_m | 11.59 | 11.76 | **11.67** |
| attacking.nearest_mate_p10_m | 5.31 | 5.34 | **5.32** |
| attacking.pct_of_open_play | 50.53 | 49.47 | **50** |
| attacking.stretch_m | 10.03 | 10.20 | **10.12** |
| attacking.width_m | 18.55 | 18.94 | **18.75** |
| defending.anchor_dist_m.defender | 8.20 | 8.51 | **8.35** |
| defending.anchor_dist_m.forward | 14.14 | 13.70 | **13.92** |
| defending.anchor_dist_m.goalkeeper | 1.36 | 1.31 | **1.34** |
| defending.anchor_dist_m.midfielder | 13.05 | 13.15 | **13.10** |
| defending.anchor_dist_shape_m.defender | 7.32 | 7.23 | **7.28** |
| defending.anchor_dist_shape_m.forward | 8.85 | 8.63 | **8.74** |
| defending.anchor_dist_shape_m.midfielder | 7.29 | 7.48 | **7.38** |
| defending.bbox_area_m2 | 296.5 | 307.2 | **301.8** |
| defending.bbox_depth_m | 16.97 | 17.39 | **17.18** |
| defending.bbox_width_m | 16.90 | 17.07 | **16.99** |
| defending.length_m | 16.97 | 17.39 | **17.18** |
| defending.line_x_std_m | 5.02 | 5.08 | **5.05** |
| defending.line_x_variance_m2 | 36.39 | 36.79 | **36.59** |
| defending.nearest_mate_mean_m | 10.32 | 10.52 | **10.42** |
| defending.nearest_mate_p10_m | 5.22 | 5.24 | **5.23** |
| defending.pct_of_open_play | 49.47 | 50.53 | **50** |
| defending.pct_outfield_behind_ball | 58.13 | 63.65 | **60.89** |
| defending.stretch_m | 8.75 | 8.90 | **8.82** |
| defending.swarm2_pct | 0.12 | 0.14 | **0.13** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.90 | 17.07 | **16.99** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 39.71 | 37.13 | **38.42** |
| counterpress_pct | 46.31 | 48.84 | **47.57** |
| forward_recovery_speed_mps_0_5s | 6.08 | 6.33 | **6.21** |
| forward_sprint_share_0_5s | 53.12 | 56.49 | **54.80** |
| forward_sprint_share_0_5s_7mps | 41.95 | 45.56 | **43.75** |
| forwards_staying_high_mean | 0.90 | 0.90 | **0.90** |
| in_shape_at_turnover_pct | 40.03 | 46.10 | **43.07** |
| mid_recovery_speed_mps_0_5s | 6.44 | 6.40 | **6.42** |
| mid_sprint_share_0_5s | 59.13 | 58.08 | **58.61** |
| mid_sprint_share_0_5s_7mps | 48.14 | 47.46 | **47.80** |
| outfield_stamina_end_permille | 986.6 | 986 | **986.3** |
| pct_outfield_behind_ball_at_3s | 55.98 | 63.59 | **59.79** |
| pct_outfield_behind_ball_at_6s | 57.77 | 59.38 | **58.58** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 18.29 | 15.04 | **16.67** |
| time_to_shape_s | 1.28 | 1.10 | **1.19** |
| time_to_shape_static_capped_pct | 0 | 0.26 | **0.13** |
| time_to_shape_static_excluded_pct | 44.91 | 32.44 | **38.68** |
| time_to_shape_static_s | 0.85 | 0.77 | **0.81** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.43 | 21.33 | **21.38** |
| cluster_pct | 1.76 | 1.47 | **1.62** |
| depth_m | 20.39 | 20.20 | **20.29** |
| forward_options_mean | 0.31 | 0.23 | **0.27** |
| nearest_option_dist_m | 12.87 | 13.27 | **13.07** |
| open_options_mean | 1.43 | 1.38 | **1.40** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 62.29 | 61.67 | **61.98** |
| passes_completed_tracked | 131.8 | 126.5 | **129.2** |
| release_pass_completed_pct | 53.16 | 57.28 | **55.22** |
| releases_per_10min | 36.38 | 33.55 | **34.96** |
| run_abandon_per_10min | 0.08 | 0.08 | **0.08** |
| runs_in_behind_per_10min | 6.33 | 5.58 | **5.95** |
| ticks_with_le1_option_pct | 47.45 | 49.64 | **48.54** |
| width_m | 19.08 | 19.43 | **19.26** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.71 | 11.66 | **11.68** |
| accel_gt10_pct | 43.39 | 42.88 | **43.13** |
| accel_mean_mps2 | 11.62 | 11.59 | **11.60** |
| class_time_pct.0 | 12.49 | 12.30 | **12.40** |
| class_time_pct.1 | 7.38 | 7.29 | **7.34** |
| class_time_pct.2 | 62.03 | 62.15 | **62.09** |
| class_time_pct.3 | 18.10 | 18.25 | **18.17** |
| dspeed_max_mps_per_tick | 6.48 | 6.34 | **6.41** |
| heading_change_p95_deg_per_tick_gt3mps | 4.34 | 4.36 | **4.35** |
| heading_change_pct.0_10 | 98.18 | 98.17 | **98.18** |
| heading_change_pct.10_45 | 1.81 | 1.82 | **1.82** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 13.73 | 13.40 | **13.56** |
| lateral_accel_mean_mps2 | 7.47 | 7.57 | **7.52** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 114.5 | 112.4 | **113.4** |
| side_flips_by_class.0_share_pct | 49.62 | 48.75 | **49.18** |
| side_flips_by_class.1_per_player_min | 22.74 | 24.03 | **23.38** |
| side_flips_by_class.1_share_pct | 5.82 | 6.15 | **5.99** |
| side_flips_by_class.2_per_player_min | 17.21 | 17.03 | **17.12** |
| side_flips_by_class.2_share_pct | 37.02 | 37.35 | **37.19** |
| side_flips_by_class.3_per_player_min | 12.07 | 12.06 | **12.07** |
| side_flips_by_class.3_share_pct | 7.55 | 7.75 | **7.65** |
| side_flips_cause.desired_per_player_min | 14.77 | 13.88 | **14.32** |
| side_flips_cause.filter_per_player_min | 11.55 | 11.96 | **11.75** |
| side_flips_cause.limiter_per_player_min | 1.04 | 1.03 | **1.03** |
| side_flips_cause.sampler_per_player_min | 1.48 | 1.49 | **1.49** |
| side_flips_per_player_min | 28.84 | 28.36 | **28.60** |
| side_flips_schmitt_per_player_min | 39.75 | 39.94 | **39.85** |
| side_flips_speed_ge3_per_player_min | 34.62 | 34.42 | **34.52** |
| side_flips_speed_lt3_per_player_min | 16.97 | 15.88 | **16.42** |
| speed_oscillation_pct | 5.29 | 5.23 | **5.26** |
| turn_rate_mean_deg_per_s | 98.66 | 99.03 | **98.85** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.06 | 0.06 | **0.06** |
| any.depth_mean_m | 0.05 | 0.05 | **0.05** |
| any.events_per_min | 0.06 | 0.06 | **0.06** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.04 | 0.04 | **0.04** |
| any.ticks_per_min | 0.09 | 0.09 | **0.09** |
| correction_vel_corrected_p50_mps | 0.47 | 0.45 | **0.46** |
| correction_vel_corrected_p99_mps | 12.73 | 12.63 | **12.68** |
| correction_vel_corrected_pct | 0.08 | 0.08 | **0.08** |
| correction_vel_max_mps | 13.49 | 13.28 | **13.39** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.05 | 0.05 | **0.05** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.02 | 0.02 | **0.02** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.05 | 0.05 | **0.05** |
| teammate.depth_max_m | 0.04 | 0.04 | **0.04** |
| teammate.depth_mean_m | 0.04 | 0.03 | **0.03** |
| teammate.events_per_min | 0.02 | 0.02 | **0.02** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.02 | 0.02 | **0.02** |
| teammate.ticks_per_min | 0.02 | 0.04 | **0.03** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 4 | 4 | **4** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 5.65 | 5.65 | **5.65** |
| depth.mean_cm | 11.93 | 11.93 | **11.93** |
| depth.onset_closing_speed_mean_mps | 5.63 | 5.63 | **5.63** |
| depth.onset_closing_speed_shallow_mean_mps | 5.63 | 5.63 | **5.63** |
| depth.restart_onset_episodes_per_10min | 0.33 | 0.33 | **0.33** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.42 | 0.42 | **0.42** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 33.17 | 32.14 | **32.66** |
| dual_chaser_pct_of_loose | 15.74 | 16.26 | **16.00** |
| dual_chaser_ticks_per_min | 310.7 | 321.4 | **316.1** |
| engagers3_pct_of_carrier_ticks | 0.02 | 0.01 | **0.01** |
| engagers3_ticks_per_min | 0.15 | 0.08 | **0.12** |
| mark_steal_per_defender_min | 0.16 | 0.10 | **0.13** |
| max_simultaneous_chasers | 3.75 | 3.75 | **3.75** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 3.50 | 4.17 | **3.83** |
| headers_clear | 1.42 | 0.67 | **1.04** |
| headers_pass | 0.42 | 0.25 | **0.33** |
| headers_shot | 1.67 | 3.25 | **2.46** |
| jumps_gk | 13.08 | 8.17 | **10.62** |
| jumps_outfield | 8.42 | 8.83 | **8.62** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.13 | 17.18 | 31-46 |
| width_m | 18.75 | 16.99 | 35-48 |
| stretch_m | 10.12 | 8.82 | 7-16 |
| nearest_mate_mean_m | 11.67 | 10.42 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.32 | 5.23 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 world_class vs world_class (10 min x 12 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 12 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `b693ea5b45f4fce3` | |
| 2 | `0f6d6f382bb91649` | |
| 3 | `50801303f6e19a9f` | |
| 4 | `181572b29b6a17c0` | |
| 5 | `c594302e06fc2116` | |
| 6 | `5f27904421fc59d6` | |
| 7 | `838011ac5898c1fd` | |
| 8 | `7c880665963a6d2a` | |
| 9 | `07ddc216cb98b404` | |
| 10 | `1fb6ae27525f4073` | |
| 11 | `6d3f1efe72250b54` | |
| 12 | `995d8a615b89be8f` | |

Match meta (mean over seeds): goals_total = 3.75, open_play_minutes = 10.01, open_play_pct_of_ticks = 95.39, shots_total = 27.17, ticks_simulated = 37778.9

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 1 | **1.17** |
| goals | 2.08 | 1.67 | **1.88** |
| offsides | 0.58 | 0.58 | **0.58** |
| passes_completed_pct | 85.83 | 84.33 | **85.08** |
| possession_pct | 50.14 | 49.86 | **50** |
| shots | 13.33 | 13.83 | **13.58** |
| shots_on_target | 8.33 | 8.83 | **8.58** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 13.33 | 13.83 | **13.58** |
| goals_per_shot | 0.17 | 0.12 | **0.14** |
| mean_distance_m | 11.95 | 12.84 | **12.40** |
| outside_box_pct | 54.60 | 67.60 | **61.10** |
| penalties | 0.08 | 0.17 | **0.12** |
| per_10min | 13.32 | 13.82 | **13.57** |
| sot_pct | 65.28 | 61.91 | **63.60** |
| xg | 2.31 | 2.23 | **2.27** |
| xg_per_10min | 2.30 | 2.22 | **2.26** |
| xg_per_shot | 0.18 | 0.16 | **0.17** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 177.7 | 181.4 | **179.5** |
| clearances_per_10min | 1.75 | 1.25 | **1.50** |
| completion.ground_pct | 96.09 | 93.30 | **94.69** |
| completion.lofted_pct | 48.82 | 48.46 | **48.64** |
| completion.switch_pct | 39.00 | 30.58 | **34.79** |
| completion.through_pct | 77.95 | 77.02 | **77.49** |
| completion_pct | 86.74 | 84.69 | **85.72** |
| forward_share_pct | 55.79 | 56.50 | **56.15** |
| ground_share_pct | 52.54 | 52.84 | **52.69** |
| intercepted_pct | 11.15 | 12.10 | **11.62** |
| lofted_share_pct | 2.66 | 3.10 | **2.88** |
| mean_length_m | 13.58 | 13.39 | **13.49** |
| restart_passes_per_10min | 8.74 | 8.16 | **8.45** |
| switch_share_pct | 5.06 | 3.97 | **4.51** |
| through_share_pct | 44.80 | 44.06 | **44.43** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 19.82 | 18.15 | **18.98** |
| interceptions_per_10min | 21.90 | 19.82 | **20.86** |
| tackle_attempts_per_10min | 29.89 | 31.55 | **30.72** |
| tackle_success_pct | 64.02 | 66.03 | **65.03** |
| tackles_won_per_10min | 19.07 | 20.90 | **19.98** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.35 | 0.35 | **0.35** |
| closing_down_median_s | 0.04 | 0.06 | **0.05** |
| closing_down_unpressed_pct | 47.46 | 47.17 | **47.31** |
| pressure_share_pct | 28.02 | 27.45 | **27.74** |
| receptions_per_10min | 203.1 | 201.7 | **202.4** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 7.64 | 5.55 | **6.60** |
| goals_within_10s_per_10min | 0.92 | 0.67 | **0.79** |
| high_turnovers_won_per_10min | 11.16 | 9.74 | **10.45** |
| shot_pct_of_high_turnovers | 35.48 | 32.54 | **34.01** |
| shots_within_10s_per_10min | 4.08 | 3.91 | **4.00** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.58 | 0.83 | **0.71** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 1 | **1.17** |
| fouls.challenge_per_10min | 0.92 | 0.67 | **0.79** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.08 | 0.25 | **0.17** |
| fouls.impeding_per_10min | 0.33 | 0.08 | **0.21** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 1.00 | **1.17** |
| fouls_per_yellow | 1.33 | NaN | **1.33** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.08 | 0.17 | **0.12** |
| penalties_conceded | 0.17 | 0.08 | **0.12** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.25 | 0 | **0.12** |
| yellow_cards_per_10min | 0.25 | 0 | **0.12** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 22.14 | 19.15 | **20.64** |
| controlled_player_episodes_per_10min | 77.42 | 75.17 | **76.30** |
| episodes_per_10min | 114.5 | 114.5 | **114.5** |
| initiated_per_10min | 56.86 | 57.61 | **57.24** |
| off_ball_episodes_per_10min | 73.18 | 73.18 | **73.18** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 58.01 | 57.69 | **57.85** |
| catches | 4.92 | 4.83 | **4.88** |
| claims_non_save | 0.50 | 0.42 | **0.46** |
| dive.count | 9.58 | 9.58 | **9.58** |
| dive.down_max_ticks | 39 | 46.58 | **42.79** |
| dive.down_mean_ticks | 19.47 | 23.01 | **21.24** |
| dive.duration_max_ticks | 55.83 | 68.92 | **62.38** |
| dive.duration_mean_ticks | 31.16 | 34.49 | **32.83** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.08 | 0.17 | **0.12** |
| dive.in_goal_scored_pct | 6.65 | 7.53 | **7.09** |
| dive.live_ball_down.airborne_ticks_per_10min | 117.6 | 117.9 | **117.7** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 125.5 | 125.5 | **125.5** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 19.73 | 15.40 | **17.57** |
| dive.live_ball_down_ticks | 145.3 | 141 | **143.2** |
| dive.live_ball_down_ticks_per_10min | 145.2 | 140.9 | **143.0** |
| dive.per_10min | 9.57 | 9.58 | **9.57** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 61.47 | 67.77 | **64.62** |
| excursion_mean_s | 0.18 | 0.31 | **0.24** |
| excursions_gt1s_per_10min | 0.08 | 0.08 | **0.08** |
| gathers | 5.42 | 5.17 | **5.29** |
| goals_conceded | 1.67 | 2.08 | **1.88** |
| goals_conceded_gk_gt3m_off_line | 1.25 | 1.58 | **1.42** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.85 | 1.79 | **1.82** |
| hands.hold_mean_s | 1.37 | 1.41 | **1.39** |
| hands.holds | 5.17 | 5 | **5.08** |
| line_dist_at_conceded_shot_mean_m | 3.38 | 3.46 | **3.42** |
| line_dist_max_m | 5.39 | 5.56 | **5.47** |
| line_dist_mean_m | 3.08 | 3.08 | **3.08** |
| parries | 3.42 | 3.17 | **3.29** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.05 | 0.07 | **0.06** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.08 | 0 | **0.04** |
| rush_count | 0.67 | 0.92 | **0.79** |
| rush_per_10min | 0.67 | 0.92 | **0.79** |
| saves | 8.58 | 8.17 | **8.38** |
| tips_over | 0.25 | 0.17 | **0.21** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.19 | 8.29 | **8.24** |
| attacking.anchor_dist_m.forward | 12.03 | 12.05 | **12.04** |
| attacking.anchor_dist_m.goalkeeper | 1.16 | 1.14 | **1.15** |
| attacking.anchor_dist_m.midfielder | 14.85 | 14.59 | **14.72** |
| attacking.anchor_dist_shape_m.defender | 5.24 | 5.24 | **5.24** |
| attacking.anchor_dist_shape_m.forward | 9.39 | 9.44 | **9.42** |
| attacking.anchor_dist_shape_m.midfielder | 10.01 | 9.56 | **9.78** |
| attacking.bbox_area_m2 | 377.0 | 375.7 | **376.3** |
| attacking.bbox_depth_m | 19.66 | 19.54 | **19.60** |
| attacking.bbox_width_m | 18.64 | 18.67 | **18.66** |
| attacking.length_m | 19.66 | 19.54 | **19.60** |
| attacking.nearest_mate_mean_m | 11.38 | 11.39 | **11.39** |
| attacking.nearest_mate_p10_m | 4.85 | 4.84 | **4.84** |
| attacking.pct_of_open_play | 50.58 | 49.42 | **50** |
| attacking.stretch_m | 9.95 | 9.95 | **9.95** |
| attacking.width_m | 18.64 | 18.67 | **18.66** |
| defending.anchor_dist_m.defender | 8.20 | 8.22 | **8.21** |
| defending.anchor_dist_m.forward | 13.70 | 13.50 | **13.60** |
| defending.anchor_dist_m.goalkeeper | 1.36 | 1.36 | **1.36** |
| defending.anchor_dist_m.midfielder | 14.04 | 13.45 | **13.74** |
| defending.anchor_dist_shape_m.defender | 7.60 | 7.56 | **7.58** |
| defending.anchor_dist_shape_m.forward | 9.39 | 9.12 | **9.25** |
| defending.anchor_dist_shape_m.midfielder | 9.34 | 8.68 | **9.01** |
| defending.bbox_area_m2 | 280.8 | 292.3 | **286.6** |
| defending.bbox_depth_m | 16.56 | 16.80 | **16.68** |
| defending.bbox_width_m | 16.29 | 16.59 | **16.44** |
| defending.length_m | 16.56 | 16.80 | **16.68** |
| defending.line_x_std_m | 4.91 | 4.84 | **4.87** |
| defending.line_x_variance_m2 | 35.58 | 34.04 | **34.81** |
| defending.nearest_mate_mean_m | 9.91 | 10.09 | **10.00** |
| defending.nearest_mate_p10_m | 4.40 | 4.46 | **4.43** |
| defending.pct_of_open_play | 49.42 | 50.58 | **50** |
| defending.pct_outfield_behind_ball | 63.33 | 64.18 | **63.75** |
| defending.stretch_m | 8.51 | 8.65 | **8.58** |
| defending.swarm2_pct | 1.25 | 1.40 | **1.33** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.29 | 16.59 | **16.44** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 43.21 | 42.13 | **42.67** |
| counterpress_pct | 52.87 | 51.02 | **51.95** |
| forward_recovery_speed_mps_0_5s | 6.20 | 6.25 | **6.22** |
| forward_sprint_share_0_5s | 54.45 | 55.05 | **54.75** |
| forward_sprint_share_0_5s_7mps | 43.30 | 43.31 | **43.30** |
| forwards_staying_high_mean | 0.86 | 0.88 | **0.87** |
| in_shape_at_turnover_pct | 49.68 | 43.65 | **46.66** |
| mid_recovery_speed_mps_0_5s | 6.28 | 6.24 | **6.26** |
| mid_sprint_share_0_5s | 56.91 | 55.45 | **56.18** |
| mid_sprint_share_0_5s_7mps | 46.36 | 44.46 | **45.41** |
| outfield_stamina_end_permille | 988.3 | 988.8 | **988.5** |
| pct_outfield_behind_ball_at_3s | 62.54 | 64.71 | **63.63** |
| pct_outfield_behind_ball_at_6s | 62.10 | 65.79 | **63.95** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 17.13 | 15.75 | **16.44** |
| time_to_shape_s | 0.91 | 1.01 | **0.96** |
| time_to_shape_static_capped_pct | 0 | 0.30 | **0.15** |
| time_to_shape_static_excluded_pct | 32.69 | 33.12 | **32.91** |
| time_to_shape_static_s | 0.82 | 0.88 | **0.85** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.75 | 19.70 | **19.72** |
| cluster_pct | 1.40 | 2.79 | **2.10** |
| depth_m | 20.12 | 19.78 | **19.95** |
| forward_options_mean | 0.35 | 0.30 | **0.33** |
| nearest_option_dist_m | 12.89 | 13.03 | **12.96** |
| open_options_mean | 1.47 | 1.38 | **1.43** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 64.99 | 62.66 | **63.82** |
| passes_completed_tracked | 148.3 | 148.8 | **148.6** |
| release_pass_completed_pct | 58.09 | 54.51 | **56.30** |
| releases_per_10min | 44.88 | 41.63 | **43.25** |
| run_abandon_per_10min | 0.17 | 0.08 | **0.12** |
| runs_in_behind_per_10min | 7.08 | 8.24 | **7.66** |
| ticks_with_le1_option_pct | 46.73 | 50.39 | **48.56** |
| width_m | 18.90 | 18.99 | **18.95** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.47 | 12.58 | **12.53** |
| accel_gt10_pct | 46.50 | 46.63 | **46.56** |
| accel_mean_mps2 | 12.36 | 12.48 | **12.42** |
| class_time_pct.0 | 12.66 | 12.65 | **12.65** |
| class_time_pct.1 | 8.54 | 8.39 | **8.46** |
| class_time_pct.2 | 60.24 | 60.42 | **60.33** |
| class_time_pct.3 | 18.56 | 18.54 | **18.55** |
| dspeed_max_mps_per_tick | 6.43 | 6.03 | **6.23** |
| heading_change_p95_deg_per_tick_gt3mps | 4.51 | 4.54 | **4.53** |
| heading_change_pct.0_10 | 98.00 | 97.99 | **97.99** |
| heading_change_pct.10_45 | 2.00 | 2.00 | **2.00** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 15.58 | 15.75 | **15.67** |
| lateral_accel_mean_mps2 | 8.05 | 8.14 | **8.09** |
| reversals_per_player_min | 0.02 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 126.1 | 125.9 | **126.0** |
| side_flips_by_class.0_share_pct | 48.55 | 48.46 | **48.51** |
| side_flips_by_class.1_per_player_min | 25.76 | 27.43 | **26.60** |
| side_flips_by_class.1_share_pct | 6.71 | 6.99 | **6.85** |
| side_flips_by_class.2_per_player_min | 20.24 | 20.04 | **20.14** |
| side_flips_by_class.2_share_pct | 37.18 | 36.84 | **37.01** |
| side_flips_by_class.3_per_player_min | 13.38 | 13.72 | **13.55** |
| side_flips_by_class.3_share_pct | 7.56 | 7.71 | **7.63** |
| side_flips_cause.desired_per_player_min | 16.10 | 15.74 | **15.92** |
| side_flips_cause.filter_per_player_min | 13.31 | 13.72 | **13.51** |
| side_flips_cause.limiter_per_player_min | 1.30 | 1.39 | **1.35** |
| side_flips_cause.sampler_per_player_min | 2.12 | 2.03 | **2.07** |
| side_flips_per_player_min | 32.82 | 32.89 | **32.85** |
| side_flips_schmitt_per_player_min | 42.94 | 43.35 | **43.14** |
| side_flips_speed_ge3_per_player_min | 39.23 | 39.79 | **39.51** |
| side_flips_speed_lt3_per_player_min | 19.68 | 18.50 | **19.09** |
| speed_oscillation_pct | 5.39 | 5.50 | **5.45** |
| turn_rate_mean_deg_per_s | 106.4 | 106.4 | **106.4** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.04 | 0.04 | **0.04** |
| any.depth_mean_m | 0.04 | 0.04 | **0.04** |
| any.events_per_min | 0.03 | 0.03 | **0.03** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.02 | 0.02 | **0.02** |
| any.ticks_per_min | 0.04 | 0.04 | **0.04** |
| correction_vel_corrected_p50_mps | 0.42 | 0.42 | **0.42** |
| correction_vel_corrected_p99_mps | 12.99 | 12.61 | **12.80** |
| correction_vel_corrected_pct | 0.10 | 0.10 | **0.10** |
| correction_vel_max_mps | 13.57 | 13.33 | **13.45** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.06 | 0.06 | **0.06** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.02 | 0.02 | **0.02** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.03 | 0.03 | **0.03** |
| teammate.depth_max_m | 0.02 | 0.02 | **0.02** |
| teammate.depth_mean_m | 0.02 | 0.02 | **0.02** |
| teammate.events_per_min | 0.01 | 0.01 | **0.01** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.01 | 0.01 | **0.01** |
| teammate.ticks_per_min | 0.01 | 0.01 | **0.01** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 1.50 | 1.50 | **1.50** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 3.70 | 3.70 | **3.70** |
| depth.mean_cm | 11.08 | 11.08 | **11.08** |
| depth.onset_closing_speed_mean_mps | 6.86 | 6.86 | **6.86** |
| depth.onset_closing_speed_shallow_mean_mps | 6.86 | 6.86 | **6.86** |
| depth.restart_onset_episodes_per_10min | 0.17 | 0.17 | **0.17** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.17 | 0.17 | **0.17** |
| depth.ticks_gt5cm_per_10min | 0.17 | 0.17 | **0.17** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 32.82 | 31.88 | **32.35** |
| dual_chaser_pct_of_loose | 17.64 | 17.24 | **17.44** |
| dual_chaser_ticks_per_min | 369.4 | 361.0 | **365.2** |
| engagers3_pct_of_carrier_ticks | 0.02 | 0.08 | **0.05** |
| engagers3_ticks_per_min | 0.16 | 0.64 | **0.40** |
| mark_steal_per_defender_min | 0.10 | 0.11 | **0.10** |
| max_simultaneous_chasers | 4.08 | 4.08 | **4.08** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 3.17 | 2.67 | **2.92** |
| headers_clear | 1.08 | 0.83 | **0.96** |
| headers_pass | 0.25 | 0.25 | **0.25** |
| headers_shot | 1.83 | 1.58 | **1.71** |
| jumps_gk | 8.67 | 8.92 | **8.79** |
| jumps_outfield | 7.17 | 6.42 | **6.79** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.60 | 16.68 | 31-46 |
| width_m | 18.66 | 16.44 | 35-48 |
| stretch_m | 9.95 | 8.58 | 7-16 |
| nearest_mate_mean_m | 11.39 | 10.00 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.84 | 4.43 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 legendary vs legendary (10 min x 12 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 12 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `ba37259c329f611c` | |
| 2 | `081519b29aa10ad7` | |
| 3 | `65659211d91f8c33` | |
| 4 | `b5d0d2cb7fad96e9` | |
| 5 | `61f1aa88159a7293` | |
| 6 | `9df352bdc2f4e610` | |
| 7 | `a5ab0556b8b06517` | |
| 8 | `b8938566b7d44561` | |
| 9 | `67e4761c2b42feae` | |
| 10 | `728a89f301136999` | |
| 11 | `fe18d582e8e13fc6` | |
| 12 | `b914aeffcac3be93` | |

Match meta (mean over seeds): goals_total = 4.25, open_play_minutes = 10.01, open_play_pct_of_ticks = 95.23, shots_total = 22.42, ticks_simulated = 37840.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 1.17 | **1.08** |
| goals | 1.92 | 2.33 | **2.12** |
| offsides | 0.58 | 0.67 | **0.62** |
| passes_completed_pct | 85.09 | 85.84 | **85.47** |
| possession_pct | 50.47 | 49.53 | **50** |
| shots | 9.83 | 12.58 | **11.21** |
| shots_on_target | 7.08 | 8.50 | **7.79** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 9.83 | 12.58 | **11.21** |
| goals_per_shot | 0.18 | 0.18 | **0.18** |
| mean_distance_m | 11.90 | 12.49 | **12.20** |
| outside_box_pct | 54.74 | 61.90 | **58.32** |
| penalties | 0 | 0.08 | **0.04** |
| per_10min | 9.83 | 12.57 | **11.20** |
| sot_pct | 71.74 | 69.67 | **70.71** |
| xg | 1.65 | 2.01 | **1.83** |
| xg_per_10min | 1.65 | 2.01 | **1.83** |
| xg_per_shot | 0.17 | 0.16 | **0.16** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 177.8 | 190.0 | **183.9** |
| clearances_per_10min | 1.17 | 1.16 | **1.17** |
| completion.ground_pct | 95.29 | 96.09 | **95.69** |
| completion.lofted_pct | 64.86 | 50.38 | **57.62** |
| completion.switch_pct | 46.66 | 40.81 | **43.74** |
| completion.through_pct | 77.08 | 78.02 | **77.55** |
| completion_pct | 86.07 | 86.51 | **86.29** |
| forward_share_pct | 56.96 | 54.47 | **55.71** |
| ground_share_pct | 51.47 | 51.00 | **51.24** |
| intercepted_pct | 11.19 | 10.57 | **10.88** |
| lofted_share_pct | 2.11 | 2.34 | **2.23** |
| mean_length_m | 13.77 | 13.73 | **13.75** |
| restart_passes_per_10min | 8.58 | 6.91 | **7.75** |
| switch_share_pct | 5.55 | 6.19 | **5.87** |
| through_share_pct | 46.42 | 46.66 | **46.54** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 19.07 | 16.74 | **17.90** |
| interceptions_per_10min | 20.07 | 19.73 | **19.90** |
| tackle_attempts_per_10min | 32.56 | 34.06 | **33.31** |
| tackle_success_pct | 61.09 | 68.24 | **64.66** |
| tackles_won_per_10min | 20.15 | 23.40 | **21.78** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.29 | 0.34 | **0.32** |
| closing_down_median_s | 0.05 | 0.07 | **0.06** |
| closing_down_unpressed_pct | 49.23 | 48.53 | **48.88** |
| pressure_share_pct | 28.25 | 29.60 | **28.92** |
| receptions_per_10min | 211.0 | 199.7 | **205.4** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 6.40 | 9.79 | **8.09** |
| goals_within_10s_per_10min | 0.58 | 0.92 | **0.75** |
| high_turnovers_won_per_10min | 8.16 | 8.83 | **8.49** |
| shot_pct_of_high_turnovers | 24.93 | 31.43 | **28.18** |
| shots_within_10s_per_10min | 2.16 | 2.91 | **2.54** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.83 | 0.75 | **0.79** |
| blue_cards | 0 | 0.08 | **0.04** |
| fouls | 1 | 1.17 | **1.08** |
| fouls.challenge_per_10min | 0.92 | 1.08 | **1.00** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.08 | 0.08 | **0.08** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.00 | 1.17 | **1.08** |
| fouls_per_yellow | NaN | 2.50 | **2.50** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0.08 | **0.04** |
| penalties_conceded | 0.08 | 0 | **0.04** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0.17 | **0.08** |
| yellow_cards_per_10min | 0 | 0.17 | **0.08** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 22.07 | 19.15 | **20.61** |
| controlled_player_episodes_per_10min | 83.11 | 80.45 | **81.78** |
| episodes_per_10min | 123.2 | 123.2 | **123.2** |
| initiated_per_10min | 59.79 | 63.38 | **61.59** |
| off_ball_episodes_per_10min | 81.95 | 81.95 | **81.95** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 52.09 | 64.72 | **58.41** |
| catches | 3.67 | 3.50 | **3.58** |
| claims_non_save | 0.42 | 0.50 | **0.46** |
| dive.count | 9.17 | 7.50 | **8.33** |
| dive.down_max_ticks | 42.42 | 39 | **40.71** |
| dive.down_mean_ticks | 23.20 | 24.06 | **23.63** |
| dive.duration_max_ticks | 61.33 | 55.42 | **58.38** |
| dive.duration_mean_ticks | 34.80 | 35.01 | **34.91** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.08 | 0.08 | **0.08** |
| dive.in_goal_scored_pct | 7.72 | 7.25 | **7.49** |
| dive.live_ball_down.airborne_ticks_per_10min | 118.2 | 88.04 | **103.1** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 129.6 | 96.45 | **113.0** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 1.41 | **0.71** |
| dive.live_ball_down.scramble_ticks_per_10min | 22.81 | 10.83 | **16.82** |
| dive.live_ball_down_ticks | 152.6 | 108.8 | **130.7** |
| dive.live_ball_down_ticks_per_10min | 152.5 | 108.7 | **130.6** |
| dive.per_10min | 9.16 | 7.50 | **8.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 66.53 | 67.78 | **67.15** |
| excursion_mean_s | 0.11 | 0.23 | **0.17** |
| excursions_gt1s_per_10min | 0 | 0.08 | **0.04** |
| gathers | 4.08 | 4 | **4.04** |
| goals_conceded | 2.33 | 1.92 | **2.12** |
| goals_conceded_gk_gt3m_off_line | 1.83 | 1.75 | **1.79** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.60 | 1.83 | **1.72** |
| hands.hold_mean_s | 1.48 | 1.57 | **1.52** |
| hands.holds | 3.83 | 3.75 | **3.79** |
| line_dist_at_conceded_shot_mean_m | 3.36 | 3.75 | **3.56** |
| line_dist_max_m | 5.43 | 5.49 | **5.46** |
| line_dist_mean_m | 3.08 | 3.09 | **3.09** |
| parries | 3.08 | 1.83 | **2.46** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.02 | 0.06 | **0.04** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.17 | 0 | **0.08** |
| rush_count | 0.75 | 1 | **0.88** |
| rush_per_10min | 0.75 | 1.00 | **0.87** |
| saves | 7.08 | 5.67 | **6.38** |
| tips_over | 0.33 | 0.33 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.00 | 8.16 | **8.08** |
| attacking.anchor_dist_m.forward | 12.22 | 12.22 | **12.22** |
| attacking.anchor_dist_m.goalkeeper | 1.14 | 1.14 | **1.14** |
| attacking.anchor_dist_m.midfielder | 14.90 | 15.63 | **15.27** |
| attacking.anchor_dist_shape_m.defender | 5.28 | 5.31 | **5.29** |
| attacking.anchor_dist_shape_m.forward | 9.77 | 9.87 | **9.82** |
| attacking.anchor_dist_shape_m.midfielder | 10.36 | 11.15 | **10.75** |
| attacking.bbox_area_m2 | 368.6 | 368.7 | **368.7** |
| attacking.bbox_depth_m | 19.42 | 19.24 | **19.33** |
| attacking.bbox_width_m | 18.39 | 18.59 | **18.49** |
| attacking.length_m | 19.42 | 19.24 | **19.33** |
| attacking.nearest_mate_mean_m | 11.20 | 11.26 | **11.23** |
| attacking.nearest_mate_p10_m | 4.69 | 4.77 | **4.73** |
| attacking.pct_of_open_play | 49.45 | 50.55 | **50** |
| attacking.stretch_m | 9.83 | 9.84 | **9.84** |
| attacking.width_m | 18.39 | 18.59 | **18.49** |
| defending.anchor_dist_m.defender | 8.22 | 8.24 | **8.23** |
| defending.anchor_dist_m.forward | 13.43 | 13.58 | **13.51** |
| defending.anchor_dist_m.goalkeeper | 1.36 | 1.36 | **1.36** |
| defending.anchor_dist_m.midfielder | 13.55 | 14.20 | **13.87** |
| defending.anchor_dist_shape_m.defender | 7.69 | 7.72 | **7.70** |
| defending.anchor_dist_shape_m.forward | 9.59 | 9.64 | **9.61** |
| defending.anchor_dist_shape_m.midfielder | 9.27 | 9.96 | **9.62** |
| defending.bbox_area_m2 | 276.1 | 280.6 | **278.4** |
| defending.bbox_depth_m | 16.21 | 16.10 | **16.15** |
| defending.bbox_width_m | 16.30 | 16.57 | **16.44** |
| defending.length_m | 16.21 | 16.10 | **16.15** |
| defending.line_x_std_m | 4.90 | 4.84 | **4.87** |
| defending.line_x_variance_m2 | 34.77 | 34.17 | **34.47** |
| defending.nearest_mate_mean_m | 9.74 | 9.84 | **9.79** |
| defending.nearest_mate_p10_m | 3.95 | 3.87 | **3.91** |
| defending.pct_of_open_play | 50.55 | 49.45 | **50** |
| defending.pct_outfield_behind_ball | 63.23 | 63.23 | **63.23** |
| defending.stretch_m | 8.44 | 8.48 | **8.46** |
| defending.swarm2_pct | 1.49 | 2.84 | **2.17** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.30 | 16.57 | **16.44** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 41.22 | 39.06 | **40.14** |
| counterpress_pct | 45.77 | 52.51 | **49.14** |
| forward_recovery_speed_mps_0_5s | 6.12 | 6.30 | **6.21** |
| forward_sprint_share_0_5s | 52.48 | 55.49 | **53.99** |
| forward_sprint_share_0_5s_7mps | 42.16 | 44.83 | **43.50** |
| forwards_staying_high_mean | 0.83 | 0.85 | **0.84** |
| in_shape_at_turnover_pct | 43.20 | 46.33 | **44.77** |
| mid_recovery_speed_mps_0_5s | 6.26 | 6.29 | **6.28** |
| mid_sprint_share_0_5s | 56.00 | 56.15 | **56.07** |
| mid_sprint_share_0_5s_7mps | 45.92 | 46.00 | **45.96** |
| outfield_stamina_end_permille | 987.2 | 986.8 | **987.0** |
| pct_outfield_behind_ball_at_3s | 63.36 | 62.94 | **63.15** |
| pct_outfield_behind_ball_at_6s | 64.43 | 60.25 | **62.34** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 19.18 | 16.56 | **17.87** |
| time_to_shape_s | 0.95 | 1.00 | **0.98** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 29.65 | 30.79 | **30.22** |
| time_to_shape_static_s | 0.84 | 0.83 | **0.83** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.28 | 18.84 | **19.06** |
| cluster_pct | 2.97 | 2.46 | **2.72** |
| depth_m | 19.86 | 19.56 | **19.71** |
| forward_options_mean | 0.35 | 0.32 | **0.34** |
| nearest_option_dist_m | 12.93 | 12.87 | **12.90** |
| open_options_mean | 1.37 | 1.38 | **1.37** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 63.95 | 64.56 | **64.26** |
| passes_completed_tracked | 148.8 | 160.2 | **154.5** |
| release_pass_completed_pct | 58.19 | 55.13 | **56.66** |
| releases_per_10min | 48.80 | 48.72 | **48.76** |
| run_abandon_per_10min | 0.42 | 0.17 | **0.29** |
| runs_in_behind_per_10min | 7.58 | 6.16 | **6.87** |
| ticks_with_le1_option_pct | 51.61 | 51.49 | **51.55** |
| width_m | 18.48 | 18.72 | **18.60** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.70 | 12.78 | **12.74** |
| accel_gt10_pct | 47.47 | 47.49 | **47.48** |
| accel_mean_mps2 | 12.60 | 12.69 | **12.64** |
| class_time_pct.0 | 12.69 | 12.75 | **12.72** |
| class_time_pct.1 | 9.36 | 9.27 | **9.31** |
| class_time_pct.2 | 59.63 | 59.53 | **59.58** |
| class_time_pct.3 | 18.32 | 18.44 | **18.38** |
| dspeed_max_mps_per_tick | 6.51 | 6.05 | **6.28** |
| heading_change_p95_deg_per_tick_gt3mps | 4.56 | 4.62 | **4.59** |
| heading_change_pct.0_10 | 97.96 | 97.99 | **97.97** |
| heading_change_pct.10_45 | 2.03 | 2.00 | **2.02** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 15.50 | 16.37 | **15.94** |
| lateral_accel_mean_mps2 | 8.24 | 8.34 | **8.29** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 121.3 | 129.9 | **125.6** |
| side_flips_by_class.0_share_pct | 46.85 | 48.07 | **47.46** |
| side_flips_by_class.1_per_player_min | 27.08 | 27.87 | **27.47** |
| side_flips_by_class.1_share_pct | 7.73 | 7.53 | **7.63** |
| side_flips_by_class.2_per_player_min | 20.27 | 20.91 | **20.59** |
| side_flips_by_class.2_share_pct | 36.84 | 36.22 | **36.53** |
| side_flips_by_class.3_per_player_min | 15.38 | 15.25 | **15.31** |
| side_flips_by_class.3_share_pct | 8.58 | 8.18 | **8.38** |
| side_flips_cause.desired_per_player_min | 15.49 | 16.60 | **16.05** |
| side_flips_cause.filter_per_player_min | 13.82 | 14.23 | **14.02** |
| side_flips_cause.limiter_per_player_min | 1.41 | 1.49 | **1.45** |
| side_flips_cause.sampler_per_player_min | 2.11 | 2.09 | **2.10** |
| side_flips_per_player_min | 32.83 | 34.42 | **33.62** |
| side_flips_schmitt_per_player_min | 44.22 | 44.75 | **44.48** |
| side_flips_speed_ge3_per_player_min | 39.46 | 41.69 | **40.58** |
| side_flips_speed_lt3_per_player_min | 19.13 | 19.25 | **19.19** |
| speed_oscillation_pct | 5.38 | 5.49 | **5.43** |
| turn_rate_mean_deg_per_s | 108.5 | 108.2 | **108.4** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.09 | 0.09 | **0.09** |
| any.depth_mean_m | 0.09 | 0.09 | **0.09** |
| any.events_per_min | 0.06 | 0.06 | **0.06** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.05 | 0.05 | **0.05** |
| any.ticks_per_min | 0.06 | 0.06 | **0.06** |
| correction_vel_corrected_p50_mps | 0.38 | 0.38 | **0.38** |
| correction_vel_corrected_p99_mps | 12.34 | 12.37 | **12.36** |
| correction_vel_corrected_pct | 0.11 | 0.11 | **0.11** |
| correction_vel_max_mps | 13.17 | 13.37 | **13.27** |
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
| teammate.depth_max_m | 0.06 | 0.06 | **0.06** |
| teammate.depth_mean_m | 0.06 | 0.06 | **0.06** |
| teammate.events_per_min | 0.02 | 0.02 | **0.02** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.02 | 0.02 | **0.02** |
| teammate.ticks_per_min | 0.02 | 0.02 | **0.02** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 1 | 1 | **1** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 9.17 | 9.17 | **9.17** |
| depth.mean_cm | 18.34 | 18.34 | **18.34** |
| depth.onset_closing_speed_mean_mps | 2.33 | 2.33 | **2.33** |
| depth.onset_closing_speed_shallow_mean_mps | 2.33 | 2.33 | **2.33** |
| depth.restart_onset_episodes_per_10min | 0.50 | 0.50 | **0.50** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.50 | 0.50 | **0.50** |
| depth.ticks_gt5cm_per_10min | 0.50 | 0.50 | **0.50** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 32.24 | 32.15 | **32.19** |
| dual_chaser_pct_of_loose | 18.01 | 16.87 | **17.44** |
| dual_chaser_ticks_per_min | 389.0 | 364.0 | **376.5** |
| engagers3_pct_of_carrier_ticks | 0.07 | 0.05 | **0.06** |
| engagers3_ticks_per_min | 0.52 | 0.39 | **0.46** |
| mark_steal_per_defender_min | 0.15 | 0.09 | **0.12** |
| max_simultaneous_chasers | 4.25 | 4 | **4.12** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 2.42 | 2.58 | **2.50** |
| headers_clear | 1.08 | 0.58 | **0.83** |
| headers_pass | 0 | 0.33 | **0.17** |
| headers_shot | 1.33 | 1.67 | **1.50** |
| jumps_gk | 7.92 | 6.42 | **7.17** |
| jumps_outfield | 5.75 | 5.83 | **5.79** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.33 | 16.15 | 31-46 |
| width_m | 18.49 | 16.44 | 35-48 |
| stretch_m | 9.84 | 8.46 | 7-16 |
| nearest_mate_mean_m | 11.23 | 9.79 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.73 | 3.91 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 11v11 amateur vs amateur (10 min x 12 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 12 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `21323805f9dfa1cf` | |
| 2 | `d4a34c5f16a1ae38` | |
| 3 | `9e0e37ee31893521` | |
| 4 | `b970db4732e56810` | |
| 5 | `6ba0db6ddeaddc9b` | |
| 6 | `90f918822939e820` | |
| 7 | `e26a33dd5b461a67` | |
| 8 | `a227a434a788d9c7` | |
| 9 | `25ba167364224c3d` | |
| 10 | `2b7d71cdc3be9f30` | |
| 11 | `035509bdd529c5ee` | |
| 12 | `7f1b7776942363eb` | |

Match meta (mean over seeds): goals_total = 1, open_play_minutes = 10.01, open_play_pct_of_ticks = 98.16, shots_total = 11.50, ticks_simulated = 36699.6

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.17 | 0.50 | **0.33** |
| goals | 0.33 | 0.67 | **0.50** |
| offsides | 0.08 | 0.33 | **0.21** |
| passes_completed_pct | 84.22 | 85.08 | **84.65** |
| possession_pct | 49.32 | 50.68 | **50** |
| shots | 4.75 | 6.75 | **5.75** |
| shots_on_target | 1.75 | 3.08 | **2.42** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 4.75 | 6.75 | **5.75** |
| goals_per_shot | 0.06 | 0.09 | **0.08** |
| mean_distance_m | 13.53 | 12.42 | **12.97** |
| outside_box_pct | 16.25 | 5.17 | **10.71** |
| penalties | 0 | 0.08 | **0.04** |
| per_10min | 4.75 | 6.75 | **5.75** |
| sot_pct | 38.46 | 44.09 | **41.27** |
| xg | 0.80 | 1.30 | **1.05** |
| xg_per_10min | 0.80 | 1.30 | **1.05** |
| xg_per_shot | 0.15 | 0.19 | **0.17** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 140.6 | 144.2 | **142.4** |
| clearances_per_10min | 0.33 | 0.42 | **0.38** |
| completion.ground_pct | 90.00 | 88.79 | **89.40** |
| completion.lofted_pct | 26.18 | 31.96 | **29.07** |
| completion.switch_pct | 33.33 | 83.33 | **58.33** |
| completion.through_pct | 74.38 | 81.77 | **78.07** |
| completion_pct | 83.46 | 84.35 | **83.90** |
| forward_share_pct | 67.53 | 66.18 | **66.86** |
| ground_share_pct | 68.08 | 66.32 | **67.20** |
| intercepted_pct | 14.90 | 13.60 | **14.25** |
| lofted_share_pct | 3.48 | 4.03 | **3.76** |
| mean_length_m | 14.64 | 14.84 | **14.74** |
| restart_passes_per_10min | 4.66 | 4.00 | **4.33** |
| switch_share_pct | 0.18 | 0.22 | **0.20** |
| through_share_pct | 28.44 | 29.65 | **29.05** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 15.66 | 17.16 | **16.41** |
| interceptions_per_10min | 19.57 | 20.82 | **20.20** |
| tackle_attempts_per_10min | 3.58 | 4.41 | **4.00** |
| tackle_success_pct | 88.77 | 77.71 | **83.24** |
| tackles_won_per_10min | 3.08 | 3.50 | **3.29** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.60 | 0.57 | **0.59** |
| closing_down_median_s | 0.32 | 0.32 | **0.32** |
| closing_down_unpressed_pct | 50.84 | 51.28 | **51.06** |
| pressure_share_pct | 30.05 | 31.74 | **30.89** |
| receptions_per_10min | 149.4 | 145.3 | **147.4** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 2.78 | 3.54 | **3.16** |
| goals_within_10s_per_10min | 0.08 | 0.33 | **0.21** |
| high_turnovers_won_per_10min | 3.67 | 5.83 | **4.75** |
| shot_pct_of_high_turnovers | 32.41 | 29.15 | **30.78** |
| shots_within_10s_per_10min | 0.92 | 1.58 | **1.25** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.25 | 0 | **0.12** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.17 | 0.50 | **0.33** |
| fouls.challenge_per_10min | 0.17 | 0.50 | **0.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.17 | 0.50 | **0.33** |
| fouls_per_yellow | 1 | NaN | **1** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0.08 | **0.04** |
| penalties_conceded | 0.08 | 0 | **0.04** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.08 | 0 | **0.04** |
| yellow_cards_per_10min | 0.08 | 0 | **0.04** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 8.66 | 7.41 | **8.04** |
| controlled_player_episodes_per_10min | 43.89 | 44.64 | **44.27** |
| episodes_per_10min | 70.62 | 70.62 | **70.62** |
| initiated_per_10min | 36.98 | 33.65 | **35.31** |
| off_ball_episodes_per_10min | 54.55 | 54.55 | **54.55** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 61.06 | 57.58 | **59.32** |
| catches | 1.50 | 1.17 | **1.33** |
| claims_non_save | 0.75 | 1 | **0.88** |
| dive.count | 2.92 | 2 | **2.46** |
| dive.down_max_ticks | 40.25 | 29.08 | **34.67** |
| dive.down_mean_ticks | 27.99 | 23.68 | **25.84** |
| dive.duration_max_ticks | 63.25 | 44.92 | **54.08** |
| dive.duration_mean_ticks | 46.01 | 39.03 | **42.52** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0.17 | **0.25** |
| dive.in_goal_scored_pct | 1.39 | 2.08 | **1.74** |
| dive.live_ball_down.airborne_ticks_per_10min | 44.41 | 26.39 | **35.40** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 49.40 | 28.81 | **39.11** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 3.33 | 2.83 | **3.08** |
| dive.live_ball_down_ticks | 52.75 | 31.67 | **42.21** |
| dive.live_ball_down_ticks_per_10min | 52.74 | 31.64 | **42.19** |
| dive.per_10min | 2.92 | 2.00 | **2.46** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 86.47 | 77.36 | **81.92** |
| excursion_mean_s | 0.78 | 0.80 | **0.79** |
| excursions_gt1s_per_10min | 1.50 | 1.25 | **1.37** |
| gathers | 2.25 | 2.17 | **2.21** |
| goals_conceded | 0.67 | 0.33 | **0.50** |
| goals_conceded_gk_gt3m_off_line | 0.25 | 0.17 | **0.21** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.98 | 1.28 | **1.63** |
| hands.hold_mean_s | 1.75 | 1.20 | **1.47** |
| hands.holds | 2 | 1.58 | **1.79** |
| line_dist_at_conceded_shot_mean_m | 0.97 | 1.08 | **1.03** |
| line_dist_max_m | 7.60 | 7.65 | **7.62** |
| line_dist_mean_m | 4.46 | 4.55 | **4.51** |
| parries | 1.17 | 0.83 | **1** |
| parry_central_rest_pct | 0 | 5.56 | **2.78** |
| pct_outside_6yd | 0.89 | 0.79 | **0.84** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 6.67 | 6 | **6.33** |
| rush_per_10min | 6.66 | 6.00 | **6.33** |
| saves | 2.83 | 2.08 | **2.46** |
| tips_over | 0.17 | 0.08 | **0.12** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 21.35 | 22.81 | **22.08** |
| attacking.anchor_dist_m.forward | 24.27 | 23.42 | **23.85** |
| attacking.anchor_dist_m.goalkeeper | 2.18 | 2.20 | **2.19** |
| attacking.anchor_dist_m.midfielder | 18.31 | 18.22 | **18.26** |
| attacking.anchor_dist_shape_m.defender | 16.12 | 15.44 | **15.78** |
| attacking.anchor_dist_shape_m.forward | 16.55 | 16.78 | **16.67** |
| attacking.anchor_dist_shape_m.midfielder | 10.33 | 9.87 | **10.10** |
| attacking.bbox_area_m2 | 1947.5 | 2013.9 | **1980.7** |
| attacking.bbox_depth_m | 41.80 | 41.73 | **41.77** |
| attacking.bbox_width_m | 45.35 | 46.97 | **46.16** |
| attacking.length_m | 41.80 | 41.73 | **41.77** |
| attacking.nearest_mate_mean_m | 12.35 | 12.55 | **12.45** |
| attacking.nearest_mate_p10_m | 6.45 | 6.41 | **6.43** |
| attacking.pct_of_open_play | 49.27 | 50.73 | **50** |
| attacking.stretch_m | 19.48 | 19.86 | **19.67** |
| attacking.width_m | 45.35 | 46.97 | **46.16** |
| defending.anchor_dist_m.defender | 17.41 | 19.19 | **18.30** |
| defending.anchor_dist_m.forward | 30.38 | 28.84 | **29.61** |
| defending.anchor_dist_m.goalkeeper | 2.52 | 2.54 | **2.53** |
| defending.anchor_dist_m.midfielder | 19.93 | 19.44 | **19.68** |
| defending.anchor_dist_shape_m.defender | 16.58 | 16.56 | **16.57** |
| defending.anchor_dist_shape_m.forward | 19.00 | 19.03 | **19.02** |
| defending.anchor_dist_shape_m.midfielder | 9.93 | 9.57 | **9.75** |
| defending.bbox_area_m2 | 1293.1 | 1295.9 | **1294.5** |
| defending.bbox_depth_m | 34.64 | 34.02 | **34.33** |
| defending.bbox_width_m | 35.61 | 35.97 | **35.79** |
| defending.length_m | 34.64 | 34.02 | **34.33** |
| defending.line_x_std_m | 4.23 | 4.42 | **4.32** |
| defending.line_x_variance_m2 | 41.33 | 43.82 | **42.58** |
| defending.nearest_mate_mean_m | 10.06 | 9.98 | **10.02** |
| defending.nearest_mate_p10_m | 5.40 | 5.26 | **5.33** |
| defending.pct_of_open_play | 50.73 | 49.27 | **50** |
| defending.pct_outfield_behind_ball | 71.34 | 72.13 | **71.73** |
| defending.stretch_m | 15.71 | 15.66 | **15.69** |
| defending.swarm2_pct | 0.16 | 0.22 | **0.19** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 35.61 | 35.97 | **35.79** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 21.74 | 19.99 | **20.86** |
| counterpress_pct | 27.32 | 31.02 | **29.17** |
| forward_recovery_speed_mps_0_5s | 7.32 | 7.55 | **7.44** |
| forward_sprint_share_0_5s | 72.51 | 75.28 | **73.89** |
| forward_sprint_share_0_5s_7mps | 63.52 | 67.20 | **65.36** |
| forwards_staying_high_mean | 1.78 | 1.83 | **1.80** |
| in_shape_at_turnover_pct | 53.09 | 43.92 | **48.50** |
| mid_recovery_speed_mps_0_5s | 6.49 | 6.61 | **6.55** |
| mid_sprint_share_0_5s | 60.76 | 62.45 | **61.61** |
| mid_sprint_share_0_5s_7mps | 50.04 | 52.13 | **51.09** |
| outfield_stamina_end_permille | 931.4 | 932.7 | **932.1** |
| pct_outfield_behind_ball_at_3s | 70.31 | 69.87 | **70.09** |
| pct_outfield_behind_ball_at_6s | 74.22 | 74.22 | **74.22** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 10.79 | 9.40 | **10.10** |
| time_to_shape_s | 1.37 | 1.93 | **1.65** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 18.24 | 15.50 | **16.87** |
| time_to_shape_static_s | 1.10 | 1.32 | **1.21** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 23.12 | 23.98 | **23.55** |
| cluster_pct | 2.15 | 2.80 | **2.47** |
| depth_m | 42.71 | 42.19 | **42.45** |
| forward_options_mean | 0.66 | 0.64 | **0.65** |
| nearest_option_dist_m | 13.45 | 13.48 | **13.47** |
| open_options_mean | 3.19 | 3.16 | **3.18** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 63.14 | 64.42 | **63.78** |
| passes_completed_tracked | 114.8 | 118.7 | **116.8** |
| release_pass_completed_pct | 24.02 | 25.14 | **24.58** |
| releases_per_10min | 6.83 | 6.75 | **6.79** |
| run_abandon_per_10min | 0 | 0.25 | **0.12** |
| runs_in_behind_per_10min | 1.33 | 1.67 | **1.50** |
| ticks_with_le1_option_pct | 25.22 | 24.09 | **24.65** |
| width_m | 46.85 | 48.45 | **47.65** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.16 | 9.04 | **9.10** |
| accel_gt10_pct | 31.39 | 30.70 | **31.04** |
| accel_mean_mps2 | 9.15 | 9.04 | **9.09** |
| class_time_pct.0 | 5.23 | 5.33 | **5.28** |
| class_time_pct.1 | 3.82 | 3.72 | **3.77** |
| class_time_pct.2 | 68.69 | 68.62 | **68.65** |
| class_time_pct.3 | 22.26 | 22.32 | **22.29** |
| dspeed_max_mps_per_tick | 6.13 | 6.19 | **6.16** |
| heading_change_p95_deg_per_tick_gt3mps | 3.65 | 3.61 | **3.63** |
| heading_change_pct.0_10 | 98.74 | 98.83 | **98.79** |
| heading_change_pct.10_45 | 1.25 | 1.17 | **1.21** |
| heading_change_pct.45_90 | 0.00 | 0.00 | **0.00** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.44 | 6.21 | **6.33** |
| lateral_accel_mean_mps2 | 5.55 | 5.52 | **5.53** |
| reversals_per_player_min | 0.00 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 119.9 | 114.3 | **117.1** |
| side_flips_by_class.0_share_pct | 43.77 | 43.99 | **43.88** |
| side_flips_by_class.1_per_player_min | 19.58 | 18.50 | **19.04** |
| side_flips_by_class.1_share_pct | 5.24 | 4.99 | **5.12** |
| side_flips_by_class.2_per_player_min | 8.73 | 8.43 | **8.58** |
| side_flips_by_class.2_share_pct | 41.98 | 41.83 | **41.90** |
| side_flips_by_class.3_per_player_min | 5.81 | 5.68 | **5.75** |
| side_flips_by_class.3_share_pct | 9.01 | 9.19 | **9.10** |
| side_flips_cause.desired_per_player_min | 6.35 | 6.17 | **6.26** |
| side_flips_cause.filter_per_player_min | 6.97 | 6.70 | **6.83** |
| side_flips_cause.limiter_per_player_min | 0.42 | 0.36 | **0.39** |
| side_flips_cause.sampler_per_player_min | 0.58 | 0.62 | **0.60** |
| side_flips_per_player_min | 14.31 | 13.84 | **14.08** |
| side_flips_schmitt_per_player_min | 32.33 | 31.79 | **32.06** |
| side_flips_speed_ge3_per_player_min | 15.03 | 14.79 | **14.91** |
| side_flips_speed_lt3_per_player_min | 12.41 | 11.28 | **11.84** |
| speed_oscillation_pct | 3.76 | 3.77 | **3.76** |
| turn_rate_mean_deg_per_s | 75.85 | 74.01 | **74.93** |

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
| correction_vel_corrected_p50_mps | 0.33 | 0.34 | **0.33** |
| correction_vel_corrected_p99_mps | 10.90 | 10.85 | **10.88** |
| correction_vel_corrected_pct | 0.02 | 0.02 | **0.02** |
| correction_vel_max_mps | 10.95 | 10.86 | **10.91** |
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
| cruise_over72_pct | 33.03 | 33.85 | **33.44** |
| dual_chaser_pct_of_loose | 14.14 | 14.97 | **14.56** |
| dual_chaser_ticks_per_min | 264.6 | 280.2 | **272.4** |
| engagers3_pct_of_carrier_ticks | 0.02 | 0.11 | **0.07** |
| engagers3_ticks_per_min | 0.21 | 0.91 | **0.56** |
| mark_steal_per_defender_min | 0.14 | 0.16 | **0.15** |
| max_simultaneous_chasers | 3.83 | 3.92 | **3.88** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 2.33 | 3.17 | **2.75** |
| headers_clear | 0.08 | 0.42 | **0.25** |
| headers_pass | 1.33 | 0.92 | **1.12** |
| headers_shot | 0.92 | 1.83 | **1.38** |
| jumps_gk | 3.08 | 2.17 | **2.62** |
| jumps_outfield | 6.08 | 6.25 | **6.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.77 | 34.33 | 31-46 |
| width_m | 46.16 | 35.79 | 35-48 |
| stretch_m | 19.67 (outside) | 15.69 | 7-16 |
| nearest_mate_mean_m | 12.45 | 10.02 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.43 | 5.33 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 semi_pro vs semi_pro (10 min x 12 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 12 --seed-base 1 --minutes 10 --home-difficulty semi_pro --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `dcda745b10dfc1af` | |
| 2 | `fc0b8a40764d5315` | |
| 3 | `21e82c52641f3bcb` | |
| 4 | `6af971095a8a1c68` | |
| 5 | `a5d8057ba961d680` | |
| 6 | `f4ea03b408bf66c8` | |
| 7 | `415ba50ac555ca43` | |
| 8 | `59c0f1a01790aac0` | |
| 9 | `a493f5f14a0e8a92` | |
| 10 | `19fbeb3f8995ab6d` | |
| 11 | `30c78cf9c2b85268` | |
| 12 | `6de42601c03916bf` | |

Match meta (mean over seeds): goals_total = 2.50, open_play_minutes = 10.00, open_play_pct_of_ticks = 96.93, shots_total = 11.58, ticks_simulated = 37147.1

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 0.58 | **0.46** |
| goals | 0.83 | 1.67 | **1.25** |
| offsides | 0.17 | 0.25 | **0.21** |
| passes_completed_pct | 82.53 | 83.64 | **83.09** |
| possession_pct | 49.59 | 50.41 | **50** |
| shots | 4.67 | 6.92 | **5.79** |
| shots_on_target | 1.92 | 4.08 | **3** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 4.67 | 6.92 | **5.79** |
| goals_per_shot | 0.16 | 0.27 | **0.21** |
| mean_distance_m | 11.27 | 10.11 | **10.69** |
| outside_box_pct | 11.11 | 3.75 | **7.43** |
| penalties | 0 | 0.08 | **0.04** |
| per_10min | 4.67 | 6.92 | **5.79** |
| sot_pct | 40 | 61.60 | **50.80** |
| xg | 1.01 | 1.74 | **1.37** |
| xg_per_10min | 1.01 | 1.74 | **1.37** |
| xg_per_shot | 0.21 | 0.25 | **0.23** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 150.7 | 143.2 | **147.0** |
| clearances_per_10min | 0.33 | 0.33 | **0.33** |
| completion.ground_pct | 90.89 | 89.17 | **90.03** |
| completion.lofted_pct | 27.23 | 34.78 | **31.00** |
| completion.switch_pct | 41.67 | 37.50 | **39.58** |
| completion.through_pct | 80.91 | 83.15 | **82.03** |
| completion_pct | 83.12 | 83.47 | **83.30** |
| forward_share_pct | 68.86 | 68.19 | **68.53** |
| ground_share_pct | 47.90 | 46.23 | **47.06** |
| intercepted_pct | 14.60 | 14.61 | **14.60** |
| lofted_share_pct | 4.72 | 5.17 | **4.95** |
| mean_length_m | 16.01 | 16.15 | **16.08** |
| restart_passes_per_10min | 5.25 | 4.33 | **4.79** |
| switch_share_pct | 0.87 | 1.06 | **0.96** |
| through_share_pct | 47.38 | 48.60 | **47.99** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 16.50 | 18.75 | **17.62** |
| interceptions_per_10min | 20.92 | 21.92 | **21.42** |
| tackle_attempts_per_10min | 12.42 | 13.75 | **13.08** |
| tackle_success_pct | 57.47 | 52.60 | **55.04** |
| tackles_won_per_10min | 7.08 | 7.17 | **7.12** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.51 | 0.48 | **0.49** |
| closing_down_median_s | 0.09 | 0.09 | **0.09** |
| closing_down_unpressed_pct | 51.26 | 52.96 | **52.11** |
| pressure_share_pct | 27.10 | 26.85 | **26.98** |
| receptions_per_10min | 151.7 | 158.2 | **155.0** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 10.97 | 9.87 | **10.42** |
| goals_within_10s_per_10min | 0.58 | 0.58 | **0.58** |
| high_turnovers_won_per_10min | 5.25 | 6.58 | **5.92** |
| shot_pct_of_high_turnovers | 31.64 | 23.27 | **27.46** |
| shots_within_10s_per_10min | 1.25 | 1.75 | **1.50** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.25 | 0.17 | **0.21** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.33 | 0.58 | **0.46** |
| fouls.challenge_per_10min | 0.33 | 0.58 | **0.46** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 0.58 | **0.46** |
| fouls_per_yellow | NaN | 1.50 | **1.50** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0.08 | **0.04** |
| penalties_conceded | 0.08 | 0 | **0.04** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0.17 | **0.08** |
| yellow_cards_per_10min | 0 | 0.17 | **0.08** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 11.00 | 10.67 | **10.83** |
| controlled_player_episodes_per_10min | 51.50 | 52.41 | **51.96** |
| episodes_per_10min | 81.16 | 81.16 | **81.16** |
| initiated_per_10min | 38.92 | 42.25 | **40.58** |
| off_ball_episodes_per_10min | 59.50 | 59.50 | **59.50** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 70.28 | 71.21 | **70.74** |
| catches | 2 | 1.42 | **1.71** |
| claims_non_save | 0.25 | 0.58 | **0.42** |
| dive.count | 2.92 | 2.75 | **2.83** |
| dive.down_max_ticks | 54.25 | 38.08 | **46.17** |
| dive.down_mean_ticks | 39.27 | 26.26 | **32.77** |
| dive.duration_max_ticks | 85.17 | 54.58 | **69.88** |
| dive.duration_mean_ticks | 59.04 | 38.78 | **48.91** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 1 | 0.17 | **0.58** |
| dive.in_goal_scored_pct | 10.42 | 16.94 | **13.68** |
| dive.live_ball_down.airborne_ticks_per_10min | 40.33 | 28.25 | **34.29** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 41.08 | 30.17 | **35.62** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 3.67 | 4.17 | **3.92** |
| dive.live_ball_down_ticks | 44.75 | 34.33 | **39.54** |
| dive.live_ball_down_ticks_per_10min | 44.75 | 34.33 | **39.54** |
| dive.per_10min | 2.92 | 2.75 | **2.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 114.6 | 78.79 | **96.69** |
| excursion_mean_s | 0.81 | 0.98 | **0.89** |
| excursions_gt1s_per_10min | 1.33 | 1.42 | **1.37** |
| gathers | 2.25 | 2 | **2.12** |
| goals_conceded | 1.67 | 0.83 | **1.25** |
| goals_conceded_gk_gt3m_off_line | 0.25 | 0.33 | **0.29** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.42 | 1.80 | **2.11** |
| hands.hold_mean_s | 2.11 | 1.59 | **1.85** |
| hands.holds | 2 | 1.58 | **1.79** |
| line_dist_at_conceded_shot_mean_m | 1.95 | 1.80 | **1.88** |
| line_dist_max_m | 7.74 | 7.47 | **7.60** |
| line_dist_mean_m | 4.46 | 4.57 | **4.51** |
| parries | 1.08 | 0.58 | **0.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.81 | 0.83 | **0.82** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.17 | 0 | **0.08** |
| rush_count | 5.92 | 5.42 | **5.67** |
| rush_per_10min | 5.92 | 5.42 | **5.67** |
| saves | 3.08 | 2.17 | **2.62** |
| tips_over | 0 | 0.17 | **0.08** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.35 | 20.79 | **20.07** |
| attacking.anchor_dist_m.forward | 24.42 | 23.58 | **24.00** |
| attacking.anchor_dist_m.goalkeeper | 2.17 | 2.20 | **2.18** |
| attacking.anchor_dist_m.midfielder | 17.81 | 17.31 | **17.56** |
| attacking.anchor_dist_shape_m.defender | 15.33 | 14.99 | **15.16** |
| attacking.anchor_dist_shape_m.forward | 17.34 | 17.31 | **17.33** |
| attacking.anchor_dist_shape_m.midfielder | 10.74 | 9.96 | **10.35** |
| attacking.bbox_area_m2 | 1903.6 | 1928.0 | **1915.8** |
| attacking.bbox_depth_m | 41.19 | 40.49 | **40.84** |
| attacking.bbox_width_m | 44.98 | 46.21 | **45.60** |
| attacking.length_m | 41.19 | 40.49 | **40.84** |
| attacking.nearest_mate_mean_m | 12.25 | 12.31 | **12.28** |
| attacking.nearest_mate_p10_m | 6.44 | 6.38 | **6.41** |
| attacking.pct_of_open_play | 50.25 | 49.75 | **50** |
| attacking.stretch_m | 19.24 | 19.32 | **19.28** |
| attacking.width_m | 44.98 | 46.21 | **45.60** |
| defending.anchor_dist_m.defender | 17.59 | 18.44 | **18.01** |
| defending.anchor_dist_m.forward | 28.86 | 27.03 | **27.95** |
| defending.anchor_dist_m.goalkeeper | 2.51 | 2.52 | **2.51** |
| defending.anchor_dist_m.midfielder | 19.01 | 18.06 | **18.54** |
| defending.anchor_dist_shape_m.defender | 16.32 | 15.78 | **16.05** |
| defending.anchor_dist_shape_m.forward | 19.37 | 18.66 | **19.01** |
| defending.anchor_dist_shape_m.midfielder | 10.45 | 9.81 | **10.13** |
| defending.bbox_area_m2 | 1339.2 | 1297.7 | **1318.5** |
| defending.bbox_depth_m | 35.40 | 34.12 | **34.76** |
| defending.bbox_width_m | 36.15 | 36.10 | **36.13** |
| defending.length_m | 35.40 | 34.12 | **34.76** |
| defending.line_x_std_m | 4.75 | 4.25 | **4.50** |
| defending.line_x_variance_m2 | 46.98 | 39.44 | **43.21** |
| defending.nearest_mate_mean_m | 10.28 | 10.19 | **10.24** |
| defending.nearest_mate_p10_m | 5.43 | 5.51 | **5.47** |
| defending.pct_of_open_play | 49.75 | 50.25 | **50** |
| defending.pct_outfield_behind_ball | 71.31 | 74.04 | **72.67** |
| defending.stretch_m | 16.01 | 15.74 | **15.88** |
| defending.swarm2_pct | 0.15 | 0.09 | **0.12** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 36.15 | 36.10 | **36.13** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 24.67 | 22.58 | **23.62** |
| counterpress_pct | 34.75 | 36.69 | **35.72** |
| forward_recovery_speed_mps_0_5s | 7.21 | 7.23 | **7.22** |
| forward_sprint_share_0_5s | 70.70 | 70.72 | **70.71** |
| forward_sprint_share_0_5s_7mps | 62.52 | 62.18 | **62.35** |
| forwards_staying_high_mean | 1.91 | 1.62 | **1.77** |
| in_shape_at_turnover_pct | 53.89 | 48.67 | **51.28** |
| mid_recovery_speed_mps_0_5s | 6.43 | 6.46 | **6.45** |
| mid_sprint_share_0_5s | 60.25 | 59.56 | **59.90** |
| mid_sprint_share_0_5s_7mps | 48.69 | 48.86 | **48.77** |
| outfield_stamina_end_permille | 914.9 | 916.5 | **915.7** |
| pct_outfield_behind_ball_at_3s | 69.54 | 70.64 | **70.09** |
| pct_outfield_behind_ball_at_6s | 71.52 | 76.55 | **74.03** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 10.29 | 7.75 | **9.02** |
| time_to_shape_s | 1.45 | 1.64 | **1.54** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 23.69 | 21.52 | **22.61** |
| time_to_shape_static_s | 0.80 | 0.98 | **0.89** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.10 | 21.74 | **21.42** |
| cluster_pct | 2.27 | 2.55 | **2.41** |
| depth_m | 41.85 | 40.79 | **41.32** |
| forward_options_mean | 0.67 | 0.60 | **0.63** |
| nearest_option_dist_m | 12.96 | 13.49 | **13.23** |
| open_options_mean | 3.33 | 3.25 | **3.29** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 66.43 | 65.23 | **65.83** |
| passes_completed_tracked | 122.7 | 116.4 | **119.5** |
| release_pass_completed_pct | 25.25 | 28.66 | **26.96** |
| releases_per_10min | 13.00 | 12.25 | **12.62** |
| run_abandon_per_10min | 0.17 | 0.17 | **0.17** |
| runs_in_behind_per_10min | 1.00 | 1.17 | **1.08** |
| ticks_with_le1_option_pct | 25.01 | 25.49 | **25.25** |
| width_m | 46.27 | 47.96 | **47.11** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.29 | 9.16 | **9.23** |
| accel_gt10_pct | 31.89 | 31.28 | **31.58** |
| accel_mean_mps2 | 9.27 | 9.14 | **9.21** |
| class_time_pct.0 | 5.42 | 5.41 | **5.41** |
| class_time_pct.1 | 3.67 | 3.62 | **3.65** |
| class_time_pct.2 | 69.38 | 70.14 | **69.76** |
| class_time_pct.3 | 21.53 | 20.82 | **21.18** |
| dspeed_max_mps_per_tick | 6.45 | 6.67 | **6.56** |
| heading_change_p95_deg_per_tick_gt3mps | 3.67 | 3.62 | **3.64** |
| heading_change_pct.0_10 | 98.79 | 98.89 | **98.84** |
| heading_change_pct.10_45 | 1.21 | 1.11 | **1.16** |
| heading_change_pct.45_90 | 0.00 | 0.00 | **0.00** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 7.13 | 6.56 | **6.84** |
| lateral_accel_mean_mps2 | 5.67 | 5.65 | **5.66** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 127.5 | 122.5 | **125.0** |
| side_flips_by_class.0_share_pct | 44.82 | 45.33 | **45.07** |
| side_flips_by_class.1_per_player_min | 19.51 | 18.40 | **18.96** |
| side_flips_by_class.1_share_pct | 4.63 | 4.58 | **4.60** |
| side_flips_by_class.2_per_player_min | 9.18 | 8.58 | **8.88** |
| side_flips_by_class.2_share_pct | 41.29 | 41.18 | **41.24** |
| side_flips_by_class.3_per_player_min | 6.63 | 6.25 | **6.44** |
| side_flips_by_class.3_share_pct | 9.26 | 8.91 | **9.09** |
| side_flips_cause.desired_per_player_min | 7.01 | 6.63 | **6.82** |
| side_flips_cause.filter_per_player_min | 7.29 | 6.84 | **7.06** |
| side_flips_cause.limiter_per_player_min | 0.46 | 0.48 | **0.47** |
| side_flips_cause.sampler_per_player_min | 0.66 | 0.65 | **0.66** |
| side_flips_per_player_min | 15.42 | 14.61 | **15.01** |
| side_flips_schmitt_per_player_min | 33.81 | 33.36 | **33.59** |
| side_flips_speed_ge3_per_player_min | 15.83 | 15.43 | **15.63** |
| side_flips_speed_lt3_per_player_min | 14.25 | 12.13 | **13.19** |
| speed_oscillation_pct | 3.75 | 3.70 | **3.72** |
| turn_rate_mean_deg_per_s | 76.01 | 74.17 | **75.09** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 0.04 | 0.04 | **0.04** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.05 | 0.05 | **0.05** |
| any.ticks_per_min | 0.08 | 0.08 | **0.08** |
| correction_vel_corrected_p50_mps | 0.38 | 0.41 | **0.39** |
| correction_vel_corrected_p99_mps | 12.23 | 12.15 | **12.19** |
| correction_vel_corrected_pct | 0.03 | 0.03 | **0.03** |
| correction_vel_max_mps | 12.68 | 12.94 | **12.81** |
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
| teammate.depth_max_m | 0 | 0.02 | **0.01** |
| teammate.depth_mean_m | 0 | 0.01 | **0.00** |
| teammate.events_per_min | 0 | 0.02 | **0.01** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.05 | **0.02** |
| teammate.ticks_per_min | 0 | 0.05 | **0.02** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 2 | 2 | **2** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 2.09 | 2.09 | **2.09** |
| depth.mean_cm | 3.95 | 3.95 | **3.95** |
| depth.onset_closing_speed_mean_mps | 5.79 | 5.79 | **5.79** |
| depth.onset_closing_speed_shallow_mean_mps | 5.79 | 5.79 | **5.79** |
| depth.restart_onset_episodes_per_10min | 0.25 | 0.25 | **0.25** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.42 | 0.42 | **0.42** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 35.08 | 35.54 | **35.31** |
| dual_chaser_pct_of_loose | 14.31 | 13.13 | **13.72** |
| dual_chaser_ticks_per_min | 288.4 | 264.8 | **276.6** |
| engagers3_pct_of_carrier_ticks | 0.02 | 0.02 | **0.02** |
| engagers3_ticks_per_min | 0.18 | 0.14 | **0.16** |
| mark_steal_per_defender_min | 0.19 | 0.15 | **0.17** |
| max_simultaneous_chasers | 4.17 | 3.92 | **4.04** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 3.17 | 5 | **4.08** |
| headers_clear | 0.42 | 0.42 | **0.42** |
| headers_pass | 1.83 | 2.33 | **2.08** |
| headers_shot | 0.92 | 2.25 | **1.58** |
| jumps_gk | 3.33 | 2.33 | **2.83** |
| jumps_outfield | 7.42 | 8.42 | **7.92** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.84 | 34.76 | 31-46 |
| width_m | 45.60 | 36.13 | 35-48 |
| stretch_m | 19.28 (outside) | 15.88 | 7-16 |
| nearest_mate_mean_m | 12.28 | 10.24 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.41 | 5.47 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 professional vs professional (10 min x 12 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 12 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `f2eaf45f48137bc3` | |
| 2 | `32d2e7f1a16012ba` | |
| 3 | `f5967b6dd98efdcf` | |
| 4 | `c938ab37b7d8a970` | |
| 5 | `498238c354427b57` | |
| 6 | `e235c0fffdf08eb6` | |
| 7 | `d7931e18482fc073` | |
| 8 | `3650b0d04d214cf7` | |
| 9 | `769a787b5212b9cb` | |
| 10 | `0b2d97c980bdc1a4` | |
| 11 | `6cfc5b7433480b87` | |
| 12 | `74ecddd1df3ab84b` | |

Match meta (mean over seeds): goals_total = 2.17, open_play_minutes = 10.00, open_play_pct_of_ticks = 97.39, shots_total = 13.58, ticks_simulated = 36979.2

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 0.58 | **0.46** |
| goals | 0.67 | 1.50 | **1.08** |
| offsides | 0.25 | 0.17 | **0.21** |
| passes_completed_pct | 84.69 | 85.10 | **84.89** |
| possession_pct | 50.40 | 49.60 | **50** |
| shots | 6.75 | 6.83 | **6.79** |
| shots_on_target | 3.42 | 3.83 | **3.62** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 6.75 | 6.83 | **6.79** |
| goals_per_shot | 0.10 | 0.19 | **0.15** |
| mean_distance_m | 12.10 | 11.74 | **11.92** |
| outside_box_pct | 2.08 | 4.08 | **3.08** |
| penalties | 0.08 | 0 | **0.04** |
| per_10min | 6.75 | 6.83 | **6.79** |
| sot_pct | 47.46 | 60.55 | **54.00** |
| xg | 1.13 | 1.16 | **1.14** |
| xg_per_10min | 1.13 | 1.16 | **1.14** |
| xg_per_shot | 0.16 | 0.17 | **0.17** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 160.4 | 161.3 | **160.8** |
| clearances_per_10min | 0.50 | 0.50 | **0.50** |
| completion.ground_pct | 95.06 | 94.42 | **94.74** |
| completion.lofted_pct | 23.18 | 23.91 | **23.54** |
| completion.switch_pct | 76.85 | 25.83 | **51.34** |
| completion.through_pct | 82.83 | 84.33 | **83.58** |
| completion_pct | 85.65 | 85.95 | **85.80** |
| forward_share_pct | 67.86 | 66.62 | **67.24** |
| ground_share_pct | 45.02 | 42.93 | **43.97** |
| intercepted_pct | 13.31 | 13.04 | **13.17** |
| lofted_share_pct | 4.52 | 4.59 | **4.56** |
| mean_length_m | 15.84 | 16.01 | **15.93** |
| restart_passes_per_10min | 4.33 | 3.58 | **3.96** |
| switch_share_pct | 0.91 | 0.93 | **0.92** |
| through_share_pct | 50.46 | 52.48 | **51.47** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 15.91 | 15.50 | **15.70** |
| interceptions_per_10min | 20.99 | 21.25 | **21.12** |
| tackle_attempts_per_10min | 14.58 | 15.00 | **14.79** |
| tackle_success_pct | 60.98 | 59.59 | **60.28** |
| tackles_won_per_10min | 8.66 | 8.92 | **8.79** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.48 | 0.49 | **0.48** |
| closing_down_median_s | 0.10 | 0.14 | **0.12** |
| closing_down_unpressed_pct | 54.64 | 53.83 | **54.23** |
| pressure_share_pct | 22.63 | 23.42 | **23.03** |
| receptions_per_10min | 173.3 | 171.8 | **172.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 6.60 | 8.34 | **7.47** |
| goals_within_10s_per_10min | 0.25 | 0.58 | **0.42** |
| high_turnovers_won_per_10min | 6.67 | 6.66 | **6.66** |
| shot_pct_of_high_turnovers | 37.33 | 35.79 | **36.56** |
| shots_within_10s_per_10min | 2.67 | 2.50 | **2.58** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.08 | **0.21** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.33 | 0.58 | **0.46** |
| fouls.challenge_per_10min | 0.33 | 0.58 | **0.46** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 0.58 | **0.46** |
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
| carrier_episodes_per_10min | 11.33 | 8.92 | **10.12** |
| controlled_player_episodes_per_10min | 40.24 | 39.66 | **39.95** |
| episodes_per_10min | 63.99 | 63.99 | **63.99** |
| initiated_per_10min | 31.58 | 32.41 | **31.99** |
| off_ball_episodes_per_10min | 43.74 | 43.74 | **43.74** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 43.65 | 60.17 | **51.91** |
| catches | 1.83 | 2.25 | **2.04** |
| claims_non_save | 0.33 | 0.33 | **0.33** |
| dive.count | 4.75 | 3.92 | **4.33** |
| dive.down_max_ticks | 38.92 | 46.75 | **42.83** |
| dive.down_mean_ticks | 21.10 | 23.72 | **22.41** |
| dive.duration_max_ticks | 58.67 | 73.58 | **66.12** |
| dive.duration_mean_ticks | 32.45 | 39.63 | **36.04** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.17 | 0.67 | **0.42** |
| dive.in_goal_scored_pct | 18.24 | 6.94 | **12.59** |
| dive.live_ball_down.airborne_ticks_per_10min | 58.33 | 47.15 | **52.74** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 62.91 | 49.98 | **56.45** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 8.00 | 9.83 | **8.92** |
| dive.live_ball_down_ticks | 70.92 | 59.83 | **65.38** |
| dive.live_ball_down_ticks_per_10min | 70.91 | 59.82 | **65.36** |
| dive.per_10min | 4.75 | 3.92 | **4.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 64.77 | 78.23 | **71.50** |
| excursion_mean_s | 0.94 | 0.93 | **0.94** |
| excursions_gt1s_per_10min | 1.50 | 1.58 | **1.54** |
| gathers | 2.17 | 2.58 | **2.38** |
| goals_conceded | 1.50 | 0.67 | **1.08** |
| goals_conceded_gk_gt3m_off_line | 1.25 | 0.58 | **0.92** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.63 | 1.85 | **1.74** |
| hands.hold_mean_s | 1.41 | 1.49 | **1.45** |
| hands.holds | 2 | 2.42 | **2.21** |
| line_dist_at_conceded_shot_mean_m | 3.51 | 1.72 | **2.62** |
| line_dist_max_m | 7.47 | 7.73 | **7.60** |
| line_dist_mean_m | 4.52 | 4.55 | **4.54** |
| parries | 1.75 | 1.50 | **1.62** |
| parry_central_rest_pct | 0 | 2.78 | **1.39** |
| pct_outside_6yd | 0.60 | 0.76 | **0.68** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.08 | **0.04** |
| rush_count | 3.58 | 4.75 | **4.17** |
| rush_per_10min | 3.58 | 4.75 | **4.17** |
| saves | 3.67 | 3.75 | **3.71** |
| tips_over | 0.08 | 0 | **0.04** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.25 | 18.99 | **18.62** |
| attacking.anchor_dist_m.forward | 23.35 | 22.29 | **22.82** |
| attacking.anchor_dist_m.goalkeeper | 2.16 | 2.19 | **2.17** |
| attacking.anchor_dist_m.midfielder | 15.61 | 15.90 | **15.76** |
| attacking.anchor_dist_shape_m.defender | 14.28 | 14.08 | **14.18** |
| attacking.anchor_dist_shape_m.forward | 17.03 | 16.26 | **16.65** |
| attacking.anchor_dist_shape_m.midfielder | 8.56 | 8.92 | **8.74** |
| attacking.bbox_area_m2 | 1917.0 | 1952.6 | **1934.8** |
| attacking.bbox_depth_m | 41.40 | 41.06 | **41.23** |
| attacking.bbox_width_m | 45.13 | 46.21 | **45.67** |
| attacking.length_m | 41.40 | 41.06 | **41.23** |
| attacking.nearest_mate_mean_m | 12.30 | 12.38 | **12.34** |
| attacking.nearest_mate_p10_m | 6.51 | 6.25 | **6.38** |
| attacking.pct_of_open_play | 49.66 | 50.34 | **50** |
| attacking.stretch_m | 19.23 | 19.39 | **19.31** |
| attacking.width_m | 45.13 | 46.21 | **45.67** |
| defending.anchor_dist_m.defender | 16.62 | 17.53 | **17.07** |
| defending.anchor_dist_m.forward | 27.24 | 26.35 | **26.79** |
| defending.anchor_dist_m.goalkeeper | 2.49 | 2.52 | **2.51** |
| defending.anchor_dist_m.midfielder | 16.82 | 17.32 | **17.07** |
| defending.anchor_dist_shape_m.defender | 15.31 | 15.52 | **15.42** |
| defending.anchor_dist_shape_m.forward | 18.98 | 18.33 | **18.65** |
| defending.anchor_dist_shape_m.midfielder | 9.01 | 9.39 | **9.20** |
| defending.bbox_area_m2 | 1322.8 | 1246.2 | **1284.5** |
| defending.bbox_depth_m | 35.31 | 33.37 | **34.34** |
| defending.bbox_width_m | 35.87 | 35.51 | **35.69** |
| defending.length_m | 35.31 | 33.37 | **34.34** |
| defending.line_x_std_m | 4.55 | 4.02 | **4.29** |
| defending.line_x_variance_m2 | 44.21 | 35.97 | **40.09** |
| defending.nearest_mate_mean_m | 10.28 | 9.93 | **10.10** |
| defending.nearest_mate_p10_m | 5.72 | 5.43 | **5.58** |
| defending.pct_of_open_play | 50.34 | 49.66 | **50** |
| defending.pct_outfield_behind_ball | 75.81 | 75.43 | **75.62** |
| defending.stretch_m | 15.96 | 15.35 | **15.66** |
| defending.swarm2_pct | 0.12 | 0.24 | **0.18** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 35.87 | 35.51 | **35.69** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 28.33 | 28.24 | **28.29** |
| counterpress_pct | 36.77 | 38.38 | **37.58** |
| forward_recovery_speed_mps_0_5s | 7.26 | 7.30 | **7.28** |
| forward_sprint_share_0_5s | 71.29 | 72.15 | **71.72** |
| forward_sprint_share_0_5s_7mps | 62.99 | 63.69 | **63.34** |
| forwards_staying_high_mean | 1.67 | 1.58 | **1.62** |
| in_shape_at_turnover_pct | 61.96 | 54.61 | **58.29** |
| mid_recovery_speed_mps_0_5s | 6.43 | 6.37 | **6.40** |
| mid_sprint_share_0_5s | 59.72 | 57.53 | **58.62** |
| mid_sprint_share_0_5s_7mps | 49.39 | 47.18 | **48.29** |
| outfield_stamina_end_permille | 906.6 | 908.1 | **907.4** |
| pct_outfield_behind_ball_at_3s | 74.20 | 71.80 | **73.00** |
| pct_outfield_behind_ball_at_6s | 76.35 | 77.56 | **76.96** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 7.24 | 10.41 | **8.82** |
| time_to_shape_s | 1.07 | 1.17 | **1.12** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 18.34 | 22.16 | **20.25** |
| time_to_shape_static_s | 0.57 | 0.58 | **0.58** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.38 | 20.94 | **21.16** |
| cluster_pct | 3.36 | 3.86 | **3.61** |
| depth_m | 42.08 | 40.99 | **41.53** |
| forward_options_mean | 0.64 | 0.67 | **0.66** |
| nearest_option_dist_m | 13.15 | 13.09 | **13.12** |
| open_options_mean | 3.38 | 3.47 | **3.43** |
| open_options_p10 | 0.08 | 0 | **0.04** |
| pass_target_open_pct | 70.58 | 68.30 | **69.44** |
| passes_completed_tracked | 134.7 | 135.6 | **135.1** |
| release_pass_completed_pct | 22.16 | 22.22 | **22.19** |
| releases_per_10min | 14.58 | 14.58 | **14.58** |
| run_abandon_per_10min | 0.17 | 0.08 | **0.12** |
| runs_in_behind_per_10min | 0.75 | 0.58 | **0.67** |
| ticks_with_le1_option_pct | 22.78 | 20.65 | **21.72** |
| width_m | 46.36 | 48.08 | **47.22** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.33 | 9.27 | **9.30** |
| accel_gt10_pct | 32.31 | 31.91 | **32.11** |
| accel_mean_mps2 | 9.31 | 9.25 | **9.28** |
| class_time_pct.0 | 5.47 | 5.53 | **5.50** |
| class_time_pct.1 | 3.63 | 3.59 | **3.61** |
| class_time_pct.2 | 69.21 | 69.93 | **69.57** |
| class_time_pct.3 | 21.69 | 20.95 | **21.32** |
| dspeed_max_mps_per_tick | 5.96 | 6.01 | **5.99** |
| heading_change_p95_deg_per_tick_gt3mps | 3.74 | 3.69 | **3.71** |
| heading_change_pct.0_10 | 98.78 | 98.84 | **98.81** |
| heading_change_pct.10_45 | 1.22 | 1.16 | **1.19** |
| heading_change_pct.45_90 | 0.00 | 0.00 | **0.00** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 7.09 | 6.87 | **6.98** |
| lateral_accel_mean_mps2 | 5.79 | 5.75 | **5.77** |
| reversals_per_player_min | 0.00 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 124.2 | 122.4 | **123.3** |
| side_flips_by_class.0_share_pct | 43.82 | 44.53 | **44.18** |
| side_flips_by_class.1_per_player_min | 20.25 | 20.63 | **20.44** |
| side_flips_by_class.1_share_pct | 4.74 | 4.89 | **4.82** |
| side_flips_by_class.2_per_player_min | 9.34 | 9.01 | **9.17** |
| side_flips_by_class.2_share_pct | 41.82 | 41.49 | **41.66** |
| side_flips_by_class.3_per_player_min | 6.85 | 6.60 | **6.73** |
| side_flips_by_class.3_share_pct | 9.61 | 9.08 | **9.35** |
| side_flips_cause.desired_per_player_min | 7.15 | 7.14 | **7.14** |
| side_flips_cause.filter_per_player_min | 7.35 | 7.05 | **7.20** |
| side_flips_cause.limiter_per_player_min | 0.33 | 0.32 | **0.33** |
| side_flips_cause.sampler_per_player_min | 0.64 | 0.68 | **0.66** |
| side_flips_per_player_min | 15.48 | 15.19 | **15.34** |
| side_flips_schmitt_per_player_min | 34.90 | 34.17 | **34.54** |
| side_flips_speed_ge3_per_player_min | 16.35 | 15.88 | **16.12** |
| side_flips_speed_lt3_per_player_min | 12.74 | 12.97 | **12.85** |
| speed_oscillation_pct | 3.65 | 3.72 | **3.68** |
| turn_rate_mean_deg_per_s | 77.13 | 75.79 | **76.46** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.00 | 0.00 | **0.00** |
| any.depth_mean_m | 0.00 | 0.00 | **0.00** |
| any.events_per_min | 0.02 | 0.02 | **0.02** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0 | 0 | **0** |
| any.ticks_per_min | 0.06 | 0.06 | **0.06** |
| correction_vel_corrected_p50_mps | 0.43 | 0.42 | **0.42** |
| correction_vel_corrected_p99_mps | 13.14 | 13.03 | **13.09** |
| correction_vel_corrected_pct | 0.02 | 0.02 | **0.02** |
| correction_vel_max_mps | 13.40 | 13.49 | **13.45** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.01 | 0.02 | **0.02** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.02 | 0.02 | **0.02** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.06 | 0.06 | **0.06** |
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
| depth.carrier_episode_mean_ticks | 6 | 6 | **6** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 0.16 | 0.16 | **0.16** |
| depth.mean_cm | 0.91 | 0.91 | **0.91** |
| depth.onset_closing_speed_mean_mps | 7.80 | 7.80 | **7.80** |
| depth.onset_closing_speed_shallow_mean_mps | 7.80 | 7.80 | **7.80** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 34.88 | 35.35 | **35.11** |
| dual_chaser_pct_of_loose | 13.97 | 14.33 | **14.15** |
| dual_chaser_ticks_per_min | 284.5 | 292.2 | **288.4** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.15 | 0.14 | **0.14** |
| max_simultaneous_chasers | 4.17 | 4.25 | **4.21** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 2.83 | 3.33 | **3.08** |
| headers_clear | 0.42 | 0.25 | **0.33** |
| headers_pass | 1.17 | 2.17 | **1.67** |
| headers_shot | 1.25 | 0.92 | **1.08** |
| jumps_gk | 3.25 | 3.42 | **3.33** |
| jumps_outfield | 7.42 | 7.17 | **7.29** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.23 | 34.34 | 31-46 |
| width_m | 45.67 | 35.69 | 35-48 |
| stretch_m | 19.31 (outside) | 15.66 | 7-16 |
| nearest_mate_mean_m | 12.34 | 10.10 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.38 | 5.58 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 world_class vs world_class (10 min x 12 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 12 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `964fce1fad44db88` | |
| 2 | `a9f448ab53b8cf02` | |
| 3 | `bdaa3404f7ea9fec` | |
| 4 | `9b99d03f970c73a3` | |
| 5 | `95465b2da5844acf` | |
| 6 | `8cabe54cce8288c4` | |
| 7 | `cda45c6b852aa157` | |
| 8 | `ac9f5b2e327943a9` | |
| 9 | `9a90787a0215ea7c` | |
| 10 | `3a6e55cb746e5748` | |
| 11 | `d7ff56c8962209a8` | |
| 12 | `098cbfa327201969` | |

Match meta (mean over seeds): goals_total = 1, open_play_minutes = 10, open_play_pct_of_ticks = 98.44, shots_total = 9.08, ticks_simulated = 36574.6

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.50 | 0.50 | **0.50** |
| goals | 0.33 | 0.67 | **0.50** |
| offsides | 0 | 0.17 | **0.08** |
| passes_completed_pct | 87.00 | 87.47 | **87.23** |
| possession_pct | 49.87 | 50.13 | **50** |
| shots | 3.58 | 5.50 | **4.54** |
| shots_on_target | 2.25 | 3 | **2.62** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 3.58 | 5.50 | **4.54** |
| goals_per_shot | 0.09 | 0.10 | **0.10** |
| mean_distance_m | 12.75 | 12.85 | **12.80** |
| outside_box_pct | 3.97 | 5.84 | **4.91** |
| penalties | 0 | 0.17 | **0.08** |
| per_10min | 3.58 | 5.50 | **4.54** |
| sot_pct | 62.94 | 54.01 | **58.47** |
| xg | 0.56 | 0.97 | **0.76** |
| xg_per_10min | 0.56 | 0.97 | **0.76** |
| xg_per_shot | 0.16 | 0.16 | **0.16** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 175.8 | 166.6 | **171.2** |
| clearances_per_10min | 0.50 | 0.75 | **0.62** |
| completion.ground_pct | 96.03 | 96.23 | **96.13** |
| completion.lofted_pct | 25.78 | 28.02 | **26.90** |
| completion.switch_pct | 41.67 | 0 | **20.83** |
| completion.through_pct | 87.11 | 87.10 | **87.10** |
| completion_pct | 88.01 | 88.36 | **88.18** |
| forward_share_pct | 63.61 | 63.46 | **63.54** |
| ground_share_pct | 50.04 | 48.32 | **49.18** |
| intercepted_pct | 10.97 | 9.97 | **10.47** |
| lofted_share_pct | 5.66 | 5.36 | **5.51** |
| mean_length_m | 15.88 | 15.80 | **15.84** |
| restart_passes_per_10min | 3.42 | 2.83 | **3.12** |
| switch_share_pct | 0.85 | 0.41 | **0.63** |
| through_share_pct | 44.29 | 46.32 | **45.31** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 12.17 | 13.50 | **12.83** |
| interceptions_per_10min | 16.58 | 18.92 | **17.75** |
| tackle_attempts_per_10min | 19.33 | 19.42 | **19.38** |
| tackle_success_pct | 68.80 | 61.64 | **65.22** |
| tackles_won_per_10min | 13.25 | 12.08 | **12.67** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.53 | 0.47 | **0.50** |
| closing_down_median_s | 0.13 | 0.10 | **0.12** |
| closing_down_unpressed_pct | 58.09 | 57.57 | **57.83** |
| pressure_share_pct | 20.97 | 21.91 | **21.44** |
| receptions_per_10min | 178.8 | 185.4 | **182.1** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 4.17 | 2.22 | **3.19** |
| goals_within_10s_per_10min | 0.08 | 0.17 | **0.12** |
| high_turnovers_won_per_10min | 5.25 | 5.83 | **5.54** |
| shot_pct_of_high_turnovers | 19.72 | 21.15 | **20.44** |
| shots_within_10s_per_10min | 0.92 | 1.50 | **1.21** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.25 | **0.29** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.50 | 0.50 | **0.50** |
| fouls.challenge_per_10min | 0.33 | 0.42 | **0.38** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.17 | 0.08 | **0.12** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.50 | 0.50 | **0.50** |
| fouls_per_yellow | 1 | 1 | **1** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0.17 | **0.08** |
| penalties_conceded | 0.17 | 0 | **0.08** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.08 | 0.08 | **0.08** |
| yellow_cards_per_10min | 0.08 | 0.08 | **0.08** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 14.58 | 14.42 | **14.50** |
| controlled_player_episodes_per_10min | 47.50 | 49.42 | **48.46** |
| episodes_per_10min | 80.92 | 80.92 | **80.92** |
| initiated_per_10min | 41.50 | 39.42 | **40.46** |
| off_ball_episodes_per_10min | 51.92 | 51.92 | **51.92** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 66.11 | 51.11 | **58.61** |
| catches | 2.08 | 1.58 | **1.83** |
| claims_non_save | 0.83 | 0.42 | **0.62** |
| dive.count | 3.08 | 2.75 | **2.92** |
| dive.down_max_ticks | 41 | 45.67 | **43.33** |
| dive.down_mean_ticks | 29.45 | 31.84 | **30.65** |
| dive.duration_max_ticks | 61.25 | 70.08 | **65.67** |
| dive.duration_mean_ticks | 44.55 | 50.53 | **47.54** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.50 | 0.58 | **0.54** |
| dive.in_goal_scored_pct | 11.39 | 3.33 | **7.36** |
| dive.live_ball_down.airborne_ticks_per_10min | 33.75 | 34.50 | **34.12** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 35.83 | 36.92 | **36.38** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 1.83 | 4 | **2.92** |
| dive.live_ball_down_ticks | 37.67 | 40.92 | **39.29** |
| dive.live_ball_down_ticks_per_10min | 37.67 | 40.92 | **39.29** |
| dive.per_10min | 3.08 | 2.75 | **2.92** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 89.73 | 99.29 | **94.51** |
| excursion_mean_s | 0.85 | 0.73 | **0.79** |
| excursions_gt1s_per_10min | 1 | 1.17 | **1.08** |
| gathers | 2.92 | 2 | **2.46** |
| goals_conceded | 0.67 | 0.33 | **0.50** |
| goals_conceded_gk_gt3m_off_line | 0.42 | 0.25 | **0.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.00 | 1.78 | **1.89** |
| hands.hold_mean_s | 1.42 | 1.57 | **1.50** |
| hands.holds | 2.58 | 1.83 | **2.21** |
| line_dist_at_conceded_shot_mean_m | 1.17 | 1.32 | **1.24** |
| line_dist_max_m | 7.24 | 7.40 | **7.32** |
| line_dist_mean_m | 4.49 | 4.53 | **4.51** |
| parries | 0.75 | 0.83 | **0.79** |
| parry_central_rest_pct | 0 | 11.11 | **5.56** |
| pct_outside_6yd | 0.51 | 0.61 | **0.56** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.08 | 0 | **0.04** |
| rush_count | 2.92 | 4.08 | **3.50** |
| rush_per_10min | 2.92 | 4.08 | **3.50** |
| saves | 2.83 | 2.50 | **2.67** |
| tips_over | 0 | 0.08 | **0.04** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.84 | 19.61 | **18.73** |
| attacking.anchor_dist_m.forward | 24.32 | 23.06 | **23.69** |
| attacking.anchor_dist_m.goalkeeper | 2.16 | 2.19 | **2.18** |
| attacking.anchor_dist_m.midfielder | 16.87 | 17.46 | **17.17** |
| attacking.anchor_dist_shape_m.defender | 14.04 | 14.83 | **14.43** |
| attacking.anchor_dist_shape_m.forward | 17.85 | 17.17 | **17.51** |
| attacking.anchor_dist_shape_m.midfielder | 10.38 | 11.11 | **10.74** |
| attacking.bbox_area_m2 | 1914.7 | 1924.9 | **1919.8** |
| attacking.bbox_depth_m | 41.23 | 40.45 | **40.84** |
| attacking.bbox_width_m | 45.24 | 46.25 | **45.75** |
| attacking.length_m | 41.23 | 40.45 | **40.84** |
| attacking.nearest_mate_mean_m | 12.23 | 12.25 | **12.24** |
| attacking.nearest_mate_p10_m | 6.39 | 6.07 | **6.23** |
| attacking.pct_of_open_play | 50.98 | 49.02 | **50** |
| attacking.stretch_m | 19.37 | 19.34 | **19.36** |
| attacking.width_m | 45.24 | 46.25 | **45.75** |
| defending.anchor_dist_m.defender | 16.52 | 18.28 | **17.40** |
| defending.anchor_dist_m.forward | 27.71 | 26.50 | **27.11** |
| defending.anchor_dist_m.goalkeeper | 2.53 | 2.58 | **2.56** |
| defending.anchor_dist_m.midfielder | 17.58 | 18.22 | **17.90** |
| defending.anchor_dist_shape_m.defender | 15.43 | 16.12 | **15.77** |
| defending.anchor_dist_shape_m.forward | 19.52 | 19.05 | **19.28** |
| defending.anchor_dist_shape_m.midfielder | 10.45 | 11.34 | **10.90** |
| defending.bbox_area_m2 | 1303.5 | 1247.8 | **1275.6** |
| defending.bbox_depth_m | 35.00 | 33.55 | **34.28** |
| defending.bbox_width_m | 35.74 | 35.40 | **35.57** |
| defending.length_m | 35.00 | 33.55 | **34.28** |
| defending.line_x_std_m | 4.79 | 4.21 | **4.50** |
| defending.line_x_variance_m2 | 46.65 | 38.91 | **42.78** |
| defending.nearest_mate_mean_m | 10.06 | 9.81 | **9.93** |
| defending.nearest_mate_p10_m | 5.31 | 5.02 | **5.16** |
| defending.pct_of_open_play | 49.02 | 50.98 | **50** |
| defending.pct_outfield_behind_ball | 74.57 | 75.24 | **74.91** |
| defending.stretch_m | 15.87 | 15.43 | **15.65** |
| defending.swarm2_pct | 2.27 | 1.81 | **2.04** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 35.74 | 35.40 | **35.57** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 24.67 | 25.17 | **24.92** |
| counterpress_pct | 31.39 | 31.13 | **31.26** |
| forward_recovery_speed_mps_0_5s | 7.30 | 7.35 | **7.33** |
| forward_sprint_share_0_5s | 71.73 | 72.30 | **72.02** |
| forward_sprint_share_0_5s_7mps | 63.65 | 63.82 | **63.73** |
| forwards_staying_high_mean | 1.80 | 1.63 | **1.71** |
| in_shape_at_turnover_pct | 55.47 | 47.22 | **51.34** |
| mid_recovery_speed_mps_0_5s | 6.39 | 6.38 | **6.38** |
| mid_sprint_share_0_5s | 58.72 | 57.64 | **58.18** |
| mid_sprint_share_0_5s_7mps | 48.37 | 47.20 | **47.78** |
| outfield_stamina_end_permille | 903.2 | 903.5 | **903.3** |
| pct_outfield_behind_ball_at_3s | 73.70 | 73.66 | **73.68** |
| pct_outfield_behind_ball_at_6s | 74.50 | 76.07 | **75.28** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 6.76 | 8.57 | **7.66** |
| time_to_shape_s | 1.13 | 1.29 | **1.21** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 17.96 | 16.28 | **17.12** |
| time_to_shape_static_s | 0.71 | 0.91 | **0.81** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.63 | 19.91 | **19.77** |
| cluster_pct | 3.71 | 4.56 | **4.14** |
| depth_m | 41.70 | 40.31 | **41.00** |
| forward_options_mean | 0.66 | 0.64 | **0.65** |
| nearest_option_dist_m | 13.01 | 13.22 | **13.11** |
| open_options_mean | 3.32 | 3.44 | **3.38** |
| open_options_p10 | 0 | 0.08 | **0.04** |
| pass_target_open_pct | 73.15 | 74.25 | **73.70** |
| passes_completed_tracked | 151.4 | 144.4 | **147.9** |
| release_pass_completed_pct | 27.14 | 27.42 | **27.28** |
| releases_per_10min | 13.75 | 12.50 | **13.12** |
| run_abandon_per_10min | 0.08 | 0.50 | **0.29** |
| runs_in_behind_per_10min | 0.58 | 1.08 | **0.83** |
| ticks_with_le1_option_pct | 22.18 | 20.71 | **21.45** |
| width_m | 46.46 | 48.02 | **47.24** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.47 | 9.40 | **9.44** |
| accel_gt10_pct | 32.91 | 32.55 | **32.73** |
| accel_mean_mps2 | 9.45 | 9.37 | **9.41** |
| class_time_pct.0 | 5.75 | 5.64 | **5.69** |
| class_time_pct.1 | 3.94 | 3.97 | **3.96** |
| class_time_pct.2 | 68.56 | 69.73 | **69.15** |
| class_time_pct.3 | 21.75 | 20.66 | **21.21** |
| dspeed_max_mps_per_tick | 5.88 | 6.10 | **5.99** |
| heading_change_p95_deg_per_tick_gt3mps | 3.75 | 3.71 | **3.73** |
| heading_change_pct.0_10 | 98.76 | 98.85 | **98.80** |
| heading_change_pct.10_45 | 1.24 | 1.15 | **1.19** |
| heading_change_pct.45_90 | 0.00 | 0.00 | **0.00** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 7.51 | 7.26 | **7.38** |
| lateral_accel_mean_mps2 | 5.86 | 5.85 | **5.85** |
| reversals_per_player_min | 0.00 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 126.7 | 125.1 | **125.9** |
| side_flips_by_class.0_share_pct | 44.37 | 43.94 | **44.16** |
| side_flips_by_class.1_per_player_min | 24.08 | 23.88 | **23.98** |
| side_flips_by_class.1_share_pct | 5.81 | 5.92 | **5.86** |
| side_flips_by_class.2_per_player_min | 9.61 | 9.44 | **9.52** |
| side_flips_by_class.2_share_pct | 40.28 | 41.00 | **40.64** |
| side_flips_by_class.3_per_player_min | 7.17 | 7.11 | **7.14** |
| side_flips_by_class.3_share_pct | 9.54 | 9.13 | **9.33** |
| side_flips_cause.desired_per_player_min | 7.38 | 7.26 | **7.32** |
| side_flips_cause.filter_per_player_min | 7.81 | 7.64 | **7.72** |
| side_flips_cause.limiter_per_player_min | 0.49 | 0.38 | **0.44** |
| side_flips_cause.sampler_per_player_min | 0.69 | 0.76 | **0.73** |
| side_flips_per_player_min | 16.38 | 16.05 | **16.21** |
| side_flips_schmitt_per_player_min | 35.94 | 35.43 | **35.68** |
| side_flips_speed_ge3_per_player_min | 17.14 | 16.92 | **17.03** |
| side_flips_speed_lt3_per_player_min | 14.00 | 13.33 | **13.66** |
| speed_oscillation_pct | 3.81 | 3.82 | **3.82** |
| turn_rate_mean_deg_per_s | 78.01 | 76.76 | **77.38** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.00 | 0.00 | **0.00** |
| any.depth_mean_m | 0.00 | 0.00 | **0.00** |
| any.events_per_min | 0.01 | 0.01 | **0.01** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0 | 0 | **0** |
| any.ticks_per_min | 0.02 | 0.02 | **0.02** |
| correction_vel_corrected_p50_mps | 0.37 | 0.39 | **0.38** |
| correction_vel_corrected_p99_mps | 12.40 | 12.76 | **12.58** |
| correction_vel_corrected_pct | 0.03 | 0.03 | **0.03** |
| correction_vel_max_mps | 13.21 | 13.66 | **13.44** |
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
| opponent.ticks_per_min | 0.02 | 0.02 | **0.02** |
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
| depth.carrier_episode_mean_ticks | 3 | 3 | **3** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 0.08 | 0.08 | **0.08** |
| depth.mean_cm | 0.83 | 0.83 | **0.83** |
| depth.onset_closing_speed_mean_mps | 6.06 | 6.06 | **6.06** |
| depth.onset_closing_speed_shallow_mean_mps | 6.06 | 6.06 | **6.06** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 35.27 | 35.73 | **35.50** |
| dual_chaser_pct_of_loose | 14.64 | 15.41 | **15.03** |
| dual_chaser_ticks_per_min | 313.2 | 328.9 | **321.1** |
| engagers3_pct_of_carrier_ticks | 0.00 | 0.05 | **0.03** |
| engagers3_ticks_per_min | 0.03 | 0.38 | **0.20** |
| mark_steal_per_defender_min | 0.14 | 0.14 | **0.14** |
| max_simultaneous_chasers | 4.33 | 4.42 | **4.38** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 3.67 | 3.92 | **3.79** |
| headers_clear | 0.58 | 0.58 | **0.58** |
| headers_pass | 2.17 | 2 | **2.08** |
| headers_shot | 0.92 | 1.33 | **1.12** |
| jumps_gk | 2.50 | 2.50 | **2.50** |
| jumps_outfield | 8.33 | 8.67 | **8.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.84 | 34.28 | 31-46 |
| width_m | 45.75 | 35.57 | 35-48 |
| stretch_m | 19.36 (outside) | 15.65 | 7-16 |
| nearest_mate_mean_m | 12.24 | 9.93 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.23 | 5.16 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 legendary vs legendary (10 min x 12 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 12 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `34e531f3242f65ac` | |
| 2 | `2517fa1f250c15e9` | |
| 3 | `464915673e05e4ee` | |
| 4 | `660a4a7d24173333` | |
| 5 | `6a7b1939bb8914f4` | |
| 6 | `18315d41a56c9fd6` | |
| 7 | `4ac951e4d0b928f6` | |
| 8 | `8ad0e717ae578008` | |
| 9 | `7607f0096fb86ffa` | |
| 10 | `f537bdf39fd3dee3` | |
| 11 | `7df977502a38ba89` | |
| 12 | `d6145541e3c7ac7f` | |

Match meta (mean over seeds): goals_total = 1.50, open_play_minutes = 10.00, open_play_pct_of_ticks = 97.96, shots_total = 7.50, ticks_simulated = 36758

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.25 | 1.42 | **1.33** |
| goals | 0.67 | 0.83 | **0.75** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 88.28 | 87.65 | **87.97** |
| possession_pct | 50.02 | 49.98 | **50** |
| shots | 3.67 | 3.83 | **3.75** |
| shots_on_target | 2.08 | 2.50 | **2.29** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 3.67 | 3.83 | **3.75** |
| goals_per_shot | 0.26 | 0.19 | **0.22** |
| mean_distance_m | 12.09 | 12.81 | **12.45** |
| outside_box_pct | 4.44 | 7.50 | **5.97** |
| penalties | 0.08 | 0.25 | **0.17** |
| per_10min | 3.67 | 3.83 | **3.75** |
| sot_pct | 55.97 | 61.53 | **58.75** |
| xg | 0.64 | 0.71 | **0.67** |
| xg_per_10min | 0.64 | 0.71 | **0.67** |
| xg_per_shot | 0.18 | 0.18 | **0.18** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 178.3 | 182.0 | **180.2** |
| clearances_per_10min | 0.50 | 0.42 | **0.46** |
| completion.ground_pct | 96.72 | 96.41 | **96.56** |
| completion.lofted_pct | 24.70 | 19.21 | **21.96** |
| completion.switch_pct | 30.56 | 23.33 | **26.94** |
| completion.through_pct | 88.92 | 87.28 | **88.10** |
| completion_pct | 89.46 | 88.14 | **88.80** |
| forward_share_pct | 61.75 | 61.85 | **61.80** |
| ground_share_pct | 49.35 | 48.93 | **49.14** |
| intercepted_pct | 9.25 | 10.21 | **9.73** |
| lofted_share_pct | 5.28 | 5.19 | **5.23** |
| mean_length_m | 15.28 | 15.53 | **15.40** |
| restart_passes_per_10min | 3.58 | 3.33 | **3.46** |
| switch_share_pct | 0.69 | 0.79 | **0.74** |
| through_share_pct | 45.37 | 45.88 | **45.62** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 12.92 | 12.75 | **12.83** |
| interceptions_per_10min | 18.50 | 16.42 | **17.46** |
| tackle_attempts_per_10min | 20.25 | 25.25 | **22.75** |
| tackle_success_pct | 67.47 | 61.71 | **64.59** |
| tackles_won_per_10min | 13.58 | 15.50 | **14.54** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.43 | 0.44 | **0.44** |
| closing_down_median_s | 0.09 | 0.12 | **0.11** |
| closing_down_unpressed_pct | 58.55 | 59.16 | **58.86** |
| pressure_share_pct | 25.18 | 24.54 | **24.86** |
| receptions_per_10min | 193.1 | 191.6 | **192.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 10.00 | 2.08 | **6.04** |
| goals_within_10s_per_10min | 0.42 | 0.08 | **0.25** |
| high_turnovers_won_per_10min | 4.83 | 5.50 | **5.17** |
| shot_pct_of_high_turnovers | 19.66 | 17.84 | **18.75** |
| shots_within_10s_per_10min | 0.92 | 0.83 | **0.87** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 0.83 | **0.92** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.25 | 1.42 | **1.33** |
| fouls.challenge_per_10min | 1.08 | 1.33 | **1.21** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.08 | **0.04** |
| fouls.impeding_per_10min | 0.17 | 0 | **0.08** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.25 | 1.42 | **1.33** |
| fouls_per_yellow | 1 | 1 | **1** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.08 | 0.25 | **0.17** |
| penalties_conceded | 0.25 | 0.08 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.25 | 0.08 | **0.17** |
| yellow_cards_per_10min | 0.25 | 0.08 | **0.17** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 17.67 | 17.17 | **17.42** |
| controlled_player_episodes_per_10min | 58.08 | 58.00 | **58.04** |
| episodes_per_10min | 95.25 | 95.25 | **95.25** |
| initiated_per_10min | 42.92 | 52.33 | **47.62** |
| off_ball_episodes_per_10min | 60.42 | 60.42 | **60.42** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 65.97 | 50.56 | **58.26** |
| catches | 1.42 | 0.83 | **1.12** |
| claims_non_save | 0.58 | 0.42 | **0.50** |
| dive.count | 2.75 | 2.67 | **2.71** |
| dive.down_max_ticks | 39.58 | 35.25 | **37.42** |
| dive.down_mean_ticks | 24.25 | 25.30 | **24.77** |
| dive.duration_max_ticks | 62.17 | 53.25 | **57.71** |
| dive.duration_mean_ticks | 41.40 | 36.18 | **38.79** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0.33 | **0.33** |
| dive.in_goal_scored_pct | 16.67 | 25 | **20.83** |
| dive.live_ball_down.airborne_ticks_per_10min | 32.83 | 29.08 | **30.96** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 36.50 | 30.25 | **33.37** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 4.42 | 7.42 | **5.92** |
| dive.live_ball_down_ticks | 40.92 | 37.67 | **39.29** |
| dive.live_ball_down_ticks_per_10min | 40.92 | 37.66 | **39.29** |
| dive.per_10min | 2.75 | 2.67 | **2.71** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 82.28 | 73.82 | **78.05** |
| excursion_mean_s | 0.98 | 0.81 | **0.89** |
| excursions_gt1s_per_10min | 0.83 | 0.58 | **0.71** |
| gathers | 2 | 1.17 | **1.58** |
| goals_conceded | 0.83 | 0.67 | **0.75** |
| goals_conceded_gk_gt3m_off_line | 0.42 | 0.50 | **0.46** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.82 | 1.07 | **1.45** |
| hands.hold_mean_s | 1.49 | 1.91 | **1.70** |
| hands.holds | 1.75 | 0.83 | **1.29** |
| line_dist_at_conceded_shot_mean_m | 2.05 | 2.28 | **2.16** |
| line_dist_max_m | 7.57 | 7.29 | **7.43** |
| line_dist_mean_m | 4.50 | 4.54 | **4.52** |
| parries | 0.50 | 0.83 | **0.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.46 | 0.39 | **0.42** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.08 | **0.04** |
| rush_count | 2.92 | 2.83 | **2.88** |
| rush_per_10min | 2.92 | 2.83 | **2.87** |
| saves | 2.08 | 1.67 | **1.88** |
| tips_over | 0.17 | 0 | **0.08** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.25 | 19.15 | **18.20** |
| attacking.anchor_dist_m.forward | 23.97 | 22.99 | **23.48** |
| attacking.anchor_dist_m.goalkeeper | 2.17 | 2.20 | **2.19** |
| attacking.anchor_dist_m.midfielder | 16.87 | 16.75 | **16.81** |
| attacking.anchor_dist_shape_m.defender | 13.90 | 14.30 | **14.10** |
| attacking.anchor_dist_shape_m.forward | 17.80 | 17.41 | **17.60** |
| attacking.anchor_dist_shape_m.midfielder | 11.16 | 10.85 | **11.01** |
| attacking.bbox_area_m2 | 1921.3 | 1932.2 | **1926.8** |
| attacking.bbox_depth_m | 41.41 | 40.58 | **40.99** |
| attacking.bbox_width_m | 45.20 | 46.25 | **45.72** |
| attacking.length_m | 41.41 | 40.58 | **40.99** |
| attacking.nearest_mate_mean_m | 12.21 | 12.27 | **12.24** |
| attacking.nearest_mate_p10_m | 6.28 | 6.10 | **6.19** |
| attacking.pct_of_open_play | 49.38 | 50.62 | **50** |
| attacking.stretch_m | 19.34 | 19.45 | **19.39** |
| attacking.width_m | 45.20 | 46.25 | **45.72** |
| defending.anchor_dist_m.defender | 16.02 | 17.93 | **16.97** |
| defending.anchor_dist_m.forward | 27.63 | 26.27 | **26.95** |
| defending.anchor_dist_m.goalkeeper | 2.58 | 2.58 | **2.58** |
| defending.anchor_dist_m.midfielder | 17.50 | 17.59 | **17.55** |
| defending.anchor_dist_shape_m.defender | 15.40 | 15.99 | **15.69** |
| defending.anchor_dist_shape_m.forward | 19.63 | 19.52 | **19.57** |
| defending.anchor_dist_shape_m.midfielder | 11.12 | 11.43 | **11.28** |
| defending.bbox_area_m2 | 1267.6 | 1241.3 | **1254.4** |
| defending.bbox_depth_m | 34.30 | 33.23 | **33.77** |
| defending.bbox_width_m | 35.46 | 35.56 | **35.51** |
| defending.length_m | 34.30 | 33.23 | **33.77** |
| defending.line_x_std_m | 4.41 | 4.42 | **4.42** |
| defending.line_x_variance_m2 | 42.21 | 41.80 | **42.01** |
| defending.nearest_mate_mean_m | 9.81 | 9.65 | **9.73** |
| defending.nearest_mate_p10_m | 4.81 | 4.59 | **4.70** |
| defending.pct_of_open_play | 50.62 | 49.38 | **50** |
| defending.pct_outfield_behind_ball | 76.38 | 75.40 | **75.89** |
| defending.stretch_m | 15.72 | 15.42 | **15.57** |
| defending.swarm2_pct | 2.75 | 2.96 | **2.85** |
| defending.swarm3_pct | 0.02 | 0 | **0.01** |
| defending.width_m | 35.46 | 35.56 | **35.51** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 25.00 | 23.75 | **24.37** |
| counterpress_pct | 32.57 | 31.63 | **32.10** |
| forward_recovery_speed_mps_0_5s | 7.12 | 7.26 | **7.19** |
| forward_sprint_share_0_5s | 69.09 | 71.48 | **70.28** |
| forward_sprint_share_0_5s_7mps | 59.98 | 63.09 | **61.54** |
| forwards_staying_high_mean | 1.57 | 1.46 | **1.51** |
| in_shape_at_turnover_pct | 57.90 | 46.56 | **52.23** |
| mid_recovery_speed_mps_0_5s | 6.32 | 6.36 | **6.34** |
| mid_sprint_share_0_5s | 57.61 | 57.56 | **57.58** |
| mid_sprint_share_0_5s_7mps | 46.81 | 47.18 | **46.99** |
| outfield_stamina_end_permille | 902.9 | 902.7 | **902.8** |
| pct_outfield_behind_ball_at_3s | 76.81 | 73.99 | **75.40** |
| pct_outfield_behind_ball_at_6s | 78.55 | 78.11 | **78.33** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 7.02 | 9.16 | **8.09** |
| time_to_shape_s | 0.98 | 1.36 | **1.17** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 12.51 | 18.11 | **15.31** |
| time_to_shape_static_s | 0.83 | 0.85 | **0.84** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.65 | 18.81 | **18.73** |
| cluster_pct | 3.84 | 4.60 | **4.22** |
| depth_m | 42.11 | 41.14 | **41.63** |
| forward_options_mean | 0.68 | 0.72 | **0.70** |
| nearest_option_dist_m | 13.16 | 13.38 | **13.27** |
| open_options_mean | 3.13 | 3.24 | **3.18** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 75.49 | 73.83 | **74.66** |
| passes_completed_tracked | 157.4 | 158.8 | **158.1** |
| release_pass_completed_pct | 28.01 | 25.79 | **26.90** |
| releases_per_10min | 11.58 | 12.67 | **12.12** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 1.92 | 0.92 | **1.42** |
| ticks_with_le1_option_pct | 25.49 | 24.65 | **25.07** |
| width_m | 46.41 | 47.82 | **47.12** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.79 | 9.69 | **9.74** |
| accel_gt10_pct | 34.16 | 33.73 | **33.94** |
| accel_mean_mps2 | 9.76 | 9.67 | **9.71** |
| class_time_pct.0 | 5.70 | 5.74 | **5.72** |
| class_time_pct.1 | 4.46 | 4.33 | **4.39** |
| class_time_pct.2 | 67.65 | 67.91 | **67.78** |
| class_time_pct.3 | 22.19 | 22.03 | **22.11** |
| dspeed_max_mps_per_tick | 6.03 | 6.11 | **6.07** |
| heading_change_p95_deg_per_tick_gt3mps | 3.81 | 3.78 | **3.80** |
| heading_change_pct.0_10 | 98.73 | 98.77 | **98.75** |
| heading_change_pct.10_45 | 1.27 | 1.23 | **1.25** |
| heading_change_pct.45_90 | 0.00 | 0.00 | **0.00** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 7.66 | 7.80 | **7.73** |
| lateral_accel_mean_mps2 | 6.12 | 6.06 | **6.09** |
| reversals_per_player_min | 0.00 | 0.01 | **0.00** |
| side_flips_by_class.0_per_player_min | 132.2 | 132.3 | **132.3** |
| side_flips_by_class.0_share_pct | 44.01 | 44.30 | **44.15** |
| side_flips_by_class.1_per_player_min | 24.81 | 25.44 | **25.13** |
| side_flips_by_class.1_share_pct | 6.44 | 6.44 | **6.44** |
| side_flips_by_class.2_per_player_min | 10.05 | 10.07 | **10.06** |
| side_flips_by_class.2_share_pct | 39.78 | 39.92 | **39.85** |
| side_flips_by_class.3_per_player_min | 7.55 | 7.26 | **7.41** |
| side_flips_by_class.3_share_pct | 9.77 | 9.34 | **9.56** |
| side_flips_cause.desired_per_player_min | 7.54 | 7.52 | **7.53** |
| side_flips_cause.filter_per_player_min | 8.30 | 8.19 | **8.24** |
| side_flips_cause.limiter_per_player_min | 0.47 | 0.55 | **0.51** |
| side_flips_cause.sampler_per_player_min | 0.80 | 0.88 | **0.84** |
| side_flips_per_player_min | 17.11 | 17.14 | **17.12** |
| side_flips_schmitt_per_player_min | 37.72 | 36.74 | **37.23** |
| side_flips_speed_ge3_per_player_min | 18.17 | 18.25 | **18.21** |
| side_flips_speed_lt3_per_player_min | 13.79 | 13.67 | **13.73** |
| speed_oscillation_pct | 3.86 | 3.89 | **3.87** |
| turn_rate_mean_deg_per_s | 81.42 | 80.20 | **80.81** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.02 | 0.02 | **0.02** |
| any.depth_mean_m | 0.01 | 0.01 | **0.01** |
| any.events_per_min | 0.03 | 0.03 | **0.03** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.02 | 0.02 | **0.02** |
| any.ticks_per_min | 0.03 | 0.03 | **0.03** |
| correction_vel_corrected_p50_mps | 0.36 | 0.36 | **0.36** |
| correction_vel_corrected_p99_mps | 12.62 | 12.42 | **12.52** |
| correction_vel_corrected_pct | 0.04 | 0.04 | **0.04** |
| correction_vel_max_mps | 13.22 | 13.28 | **13.25** |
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
| teammate.depth_max_m | 0 | 0.02 | **0.01** |
| teammate.depth_mean_m | 0 | 0.01 | **0.01** |
| teammate.events_per_min | 0 | 0.02 | **0.01** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.02 | **0.01** |
| teammate.ticks_per_min | 0 | 0.02 | **0.01** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 1 | 1 | **1** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 1.86 | 1.86 | **1.86** |
| depth.mean_cm | 7.33 | 7.33 | **7.33** |
| depth.onset_closing_speed_mean_mps | 4.63 | 4.63 | **4.63** |
| depth.onset_closing_speed_shallow_mean_mps | 4.63 | 4.63 | **4.63** |
| depth.restart_onset_episodes_per_10min | 0.17 | 0.17 | **0.17** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.08 | 0.08 | **0.08** |
| depth.ticks_gt5cm_per_10min | 0.17 | 0.17 | **0.17** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 33.73 | 34.66 | **34.19** |
| dual_chaser_pct_of_loose | 16.12 | 15.89 | **16.00** |
| dual_chaser_ticks_per_min | 358.1 | 353.7 | **355.9** |
| engagers3_pct_of_carrier_ticks | 0.09 | 0.04 | **0.06** |
| engagers3_ticks_per_min | 0.61 | 0.25 | **0.43** |
| mark_steal_per_defender_min | 0.19 | 0.16 | **0.18** |
| max_simultaneous_chasers | 4.42 | 4.25 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 3.50 | 4.17 | **3.83** |
| headers_clear | 0.75 | 0.33 | **0.54** |
| headers_pass | 2.08 | 2.75 | **2.42** |
| headers_shot | 0.67 | 1.08 | **0.88** |
| jumps_gk | 2.33 | 1.75 | **2.04** |
| jumps_outfield | 7.67 | 7.50 | **7.58** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.99 | 33.77 | 31-46 |
| width_m | 45.72 | 35.51 | 35-48 |
| stretch_m | 19.39 (outside) | 15.57 | 7-16 |
| nearest_mate_mean_m | 12.24 | 9.73 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.19 | 4.70 | none published (in-possession mean near 9-10 m, estimate) |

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

