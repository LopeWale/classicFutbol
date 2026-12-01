# Match analytics

Preset: `ladder`

## Difficulty ladder: CPU vs CPU at different levels, higher level's point of view

Both orientations (higher level at home and away) are pooled, so home advantage cancels.

| format | higher vs lower | matches | W-D-L (higher) | goal diff mean (SD) | GD higher at home / away | shot share % | xG share % |
|---|---|---:|---|---:|---|---:|---:|
| 11v11 | semi_pro vs amateur | 6 | 4-1-1 | +1.00 (1.90) | +0.67 / +1.33 | 53.80 | 53.03 |
| 11v11 | professional vs semi_pro | 6 | 3-1-2 | +0.17 (1.47) | +0.00 / +0.33 | 46.54 | 45.19 |
| 11v11 | world_class vs professional | 6 | 3-1-2 | +0.33 (1.75) | +0.00 / +0.67 | 62.98 | 67.57 |
| 11v11 | legendary vs world_class | 6 | 3-2-1 | +0.50 (1.05) | +1.00 / +0.00 | 60.83 | 64.04 |
| 11v11 | legendary vs amateur | 6 | 6-0-0 | +2.67 (1.03) | +2.67 / +2.67 | 71.78 | 81.46 |
| 5v5 | semi_pro vs amateur | 6 | 5-0-1 | +2.00 (2.28) | +1.00 / +3.00 | 49.00 | 56.48 |
| 5v5 | professional vs semi_pro | 6 | 3-3-0 | +1.00 (1.26) | +0.33 / +1.67 | 56.84 | 56.29 |
| 5v5 | world_class vs professional | 6 | 5-0-1 | +3.00 (2.28) | +2.67 / +3.33 | 64.72 | 68.29 |
| 5v5 | legendary vs world_class | 6 | 3-0-3 | +1.83 (4.31) | +4.00 / -0.33 | 53.63 | 57.43 |
| 5v5 | legendary vs amateur | 6 | 6-0-0 | +9.67 (3.08) | +8.67 / +10.67 | 73.29 | 78.06 |

Per seed (higher level first; H = higher level at home):

| format | pairing | seed | higher at | score (higher-lower) | shots | xG | shot share % | xG share % |
|---|---|---:|---|---|---|---|---:|---:|
| 11v11 | semi_pro vs amateur | 1 | H | 2-2 | 5-15 | 0.70-2.28 | 25 | 23.45 |
| 11v11 | semi_pro vs amateur | 2 | H | 2-1 | 13-3 | 2.19-0.36 | 81.25 | 85.96 |
| 11v11 | semi_pro vs amateur | 3 | H | 2-1 | 11-8 | 1.25-1.80 | 57.89 | 40.89 |
| 11v11 | semi_pro vs amateur | 1 | A | 0-2 | 4-11 | 0.87-1.67 | 26.67 | 34.13 |
| 11v11 | semi_pro vs amateur | 2 | A | 4-1 | 17-8 | 3.17-1.78 | 68 | 64.05 |
| 11v11 | semi_pro vs amateur | 3 | A | 3-0 | 16-9 | 2.74-1.19 | 64 | 69.69 |
| 11v11 | professional vs semi_pro | 1 | H | 2-1 | 5-5 | 0.63-0.89 | 50 | 41.30 |
| 11v11 | professional vs semi_pro | 2 | H | 2-1 | 11-6 | 2.11-0.90 | 64.71 | 70.01 |
| 11v11 | professional vs semi_pro | 3 | H | 0-2 | 4-9 | 0.61-2.24 | 30.77 | 21.31 |
| 11v11 | professional vs semi_pro | 1 | A | 1-2 | 7-3 | 1.21-0.50 | 70 | 70.64 |
| 11v11 | professional vs semi_pro | 2 | A | 3-1 | 7-9 | 1.48-1.36 | 43.75 | 52.10 |
| 11v11 | professional vs semi_pro | 3 | A | 0-0 | 2-8 | 0.25-1.33 | 20 | 15.81 |
| 11v11 | world_class vs professional | 1 | H | 0-2 | 5-6 | 0.60-0.84 | 45.45 | 41.57 |
| 11v11 | world_class vs professional | 2 | H | 3-0 | 10-2 | 2.29-0.39 | 83.33 | 85.54 |
| 11v11 | world_class vs professional | 3 | H | 0-1 | 7-1 | 1.00-0.24 | 87.50 | 80.60 |
| 11v11 | world_class vs professional | 1 | A | 1-1 | 9-6 | 0.95-0.79 | 60 | 54.82 |
| 11v11 | world_class vs professional | 2 | A | 1-0 | 4-5 | 0.89-0.71 | 44.44 | 55.77 |
| 11v11 | world_class vs professional | 3 | A | 1-0 | 4-3 | 1.24-0.18 | 57.14 | 87.11 |
| 11v11 | legendary vs world_class | 1 | H | 1-0 | 5-2 | 2.22-0.37 | 71.43 | 85.56 |
| 11v11 | legendary vs world_class | 2 | H | 2-0 | 7-2 | 1.97-0.16 | 77.78 | 92.49 |
| 11v11 | legendary vs world_class | 3 | H | 0-0 | 3-2 | 0.52-0.21 | 60 | 71.30 |
| 11v11 | legendary vs world_class | 1 | A | 1-0 | 2-2 | 0.50-0.42 | 50 | 54.47 |
| 11v11 | legendary vs world_class | 2 | A | 0-1 | 3-1 | 0.43-0.80 | 75 | 34.78 |
| 11v11 | legendary vs world_class | 3 | A | 1-1 | 4-9 | 1.22-1.45 | 30.77 | 45.64 |
| 11v11 | legendary vs amateur | 1 | H | 3-0 | 8-1 | 2.03-0.03 | 88.89 | 98.58 |
| 11v11 | legendary vs amateur | 2 | H | 4-0 | 15-7 | 3.34-0.47 | 68.18 | 87.66 |
| 11v11 | legendary vs amateur | 3 | H | 2-1 | 8-7 | 2.12-1.02 | 53.33 | 67.63 |
| 11v11 | legendary vs amateur | 1 | A | 2-0 | 6-1 | 1.10-0.07 | 85.71 | 93.66 |
| 11v11 | legendary vs amateur | 2 | A | 3-0 | 6-5 | 0.98-0.53 | 54.55 | 65.06 |
| 11v11 | legendary vs amateur | 3 | A | 3-0 | 8-2 | 1.28-0.40 | 80 | 76.19 |
| 5v5 | semi_pro vs amateur | 1 | H | 4-3 | 14-21 | 3.50-3.89 | 40 | 47.36 |
| 5v5 | semi_pro vs amateur | 2 | H | 5-1 | 20-22 | 4.19-3.60 | 47.62 | 53.77 |
| 5v5 | semi_pro vs amateur | 3 | H | 4-6 | 20-25 | 4.67-4.82 | 44.44 | 49.22 |
| 5v5 | semi_pro vs amateur | 1 | A | 7-3 | 22-20 | 4.11-3.08 | 52.38 | 57.15 |
| 5v5 | semi_pro vs amateur | 2 | A | 5-3 | 19-19 | 5.13-2.89 | 50 | 63.94 |
| 5v5 | semi_pro vs amateur | 3 | A | 6-3 | 28-19 | 5.92-2.86 | 59.57 | 67.44 |
| 5v5 | professional vs semi_pro | 1 | H | 6-6 | 20-17 | 4.43-3.14 | 54.05 | 58.52 |
| 5v5 | professional vs semi_pro | 2 | H | 4-3 | 21-12 | 4.41-2.96 | 63.64 | 59.84 |
| 5v5 | professional vs semi_pro | 3 | H | 4-4 | 18-13 | 3.44-2.66 | 58.06 | 56.41 |
| 5v5 | professional vs semi_pro | 1 | A | 6-3 | 20-14 | 4.77-3.60 | 58.82 | 57.01 |
| 5v5 | professional vs semi_pro | 2 | A | 5-5 | 23-15 | 4.28-2.84 | 60.53 | 60.10 |
| 5v5 | professional vs semi_pro | 3 | A | 3-1 | 17-20 | 3.64-4.29 | 45.95 | 45.85 |
| 5v5 | world_class vs professional | 1 | H | 4-0 | 13-10 | 3.03-1.75 | 56.52 | 63.35 |
| 5v5 | world_class vs professional | 2 | H | 5-6 | 15-21 | 3.28-3.36 | 41.67 | 49.45 |
| 5v5 | world_class vs professional | 3 | H | 6-1 | 18-6 | 4.22-1.37 | 75 | 75.51 |
| 5v5 | world_class vs professional | 1 | A | 5-2 | 18-10 | 4.65-2.54 | 64.29 | 64.65 |
| 5v5 | world_class vs professional | 2 | A | 7-5 | 28-7 | 6.83-1.95 | 80 | 77.83 |
| 5v5 | world_class vs professional | 3 | A | 5-0 | 17-7 | 3.83-1.02 | 70.83 | 78.94 |
| 5v5 | legendary vs world_class | 1 | H | 7-2 | 15-16 | 3.05-3.57 | 48.39 | 46.08 |
| 5v5 | legendary vs world_class | 2 | H | 9-0 | 16-7 | 3.59-1.24 | 69.57 | 74.28 |
| 5v5 | legendary vs world_class | 3 | H | 3-5 | 16-9 | 3.45-1.71 | 64 | 66.80 |
| 5v5 | legendary vs world_class | 1 | A | 2-1 | 10-8 | 2.19-1.56 | 55.56 | 58.44 |
| 5v5 | legendary vs world_class | 2 | A | 5-6 | 8-13 | 2.72-2.54 | 38.10 | 51.69 |
| 5v5 | legendary vs world_class | 3 | A | 4-5 | 12-14 | 2.64-2.94 | 46.15 | 47.26 |
| 5v5 | legendary vs amateur | 1 | H | 10-1 | 25-7 | 5.79-1.47 | 78.12 | 79.75 |
| 5v5 | legendary vs amateur | 2 | H | 5-1 | 19-9 | 4.85-1.37 | 67.86 | 77.95 |
| 5v5 | legendary vs amateur | 3 | H | 13-0 | 26-10 | 5.94-1.96 | 72.22 | 75.19 |
| 5v5 | legendary vs amateur | 1 | A | 10-0 | 22-6 | 5.37-0.96 | 78.57 | 84.86 |
| 5v5 | legendary vs amateur | 2 | A | 12-1 | 23-8 | 5.82-1.20 | 74.19 | 82.87 |
| 5v5 | legendary vs amateur | 3 | A | 12-1 | 22-10 | 5.24-2.49 | 68.75 | 67.77 |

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
| 5v5_semi_pro_vs_amateur_10min_3x1 | 18 **high** / 22.67 **high** | 49.05 / 41.22 | 0.67 / 0.67 | 0 **low** / 0.33 | 0 / 0 | 84.22 / 87.91 |
| 5v5_amateur_vs_semi_pro_10min_3x1 | 19.33 **high** / 23 **high** | 45.18 / 42.04 | 0 **low** / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 86.74 / 87.46 |
| 5v5_professional_vs_semi_pro_10min_3x1 | 19.67 **high** / 14 **high** | 48.15 / 44.36 | 0 **low** / 1 | 0 **low** / 0.33 | 0 / 0 | 86.48 / 86.04 |
| 5v5_semi_pro_vs_professional_10min_3x1 | 16.33 **high** / 20 **high** | 38.33 **low** / 58.53 **high** | 1.33 / 0.67 | 0.33 / 0.33 | 0 / 0 | 87.95 / 84.44 |
| 5v5_world_class_vs_professional_10min_3x1 | 15.33 **high** / 12.33 **high** | 46.89 / 59.68 **high** | 1.33 / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 84.02 / 85.77 |
| 5v5_professional_vs_world_class_10min_3x1 | 8 / 21 **high** | 45.24 / 52.30 **high** | 0.67 / 1.33 | 0 **low** / 0 **low** | 0 / 0 | 85.82 / 87.38 |
| 5v5_legendary_vs_world_class_10min_3x1 | 15.67 **high** / 10.67 | 65.83 **high** / 64.75 **high** | 1.33 / 2 | 0 **low** / 0 **low** | 0 / 0 | 87.32 / 85.60 |
| 5v5_world_class_vs_legendary_10min_3x1 | 11.67 / 10 | 62.77 **high** / 71.67 **high** | 1 / 2.67 **high** | 0.33 / 0 **low** | 0 / 0 | 88.68 / 84.67 |
| 5v5_legendary_vs_amateur_10min_3x1 | 23.33 **high** / 8.67 | 59.34 **high** / 29.95 **low** | 2.67 **high** / 1.33 | 0.33 / 0.33 | 0 / 0 | 86.10 / 84.40 |
| 5v5_amateur_vs_legendary_10min_3x1 | 8 / 22.33 **high** | 32.78 **low** / 70.09 **high** | 0.33 / 3 **high** | 0 **low** / 0 **low** | 0 / 0 | 83.51 / 86.79 |
| 11v11_semi_pro_vs_amateur_10min_3x1 | 9.67 **high** / 8.67 **high** | 20.42 **low** / 54.17 | 0 **low** / 1 | 0 **low** / 0.33 | 0 / 0 | 78.34 / 78.79 |
| 11v11_amateur_vs_semi_pro_10min_3x1 | 9.33 **high** / 12.33 **high** | 33.16 **low** / 34.68 **low** | 0.67 / 0.33 | 0 **low** / 0 **low** | 0 / 0 | 77.04 **low** / 79.04 |
| 11v11_professional_vs_semi_pro_10min_3x1 | 6.67 / 6.67 | 37.42 **low** / 41.85 **low** | 2 / 1 | 0.33 / 0.33 | 0 / 0 | 72.74 **low** / 75.74 **low** |
| 11v11_semi_pro_vs_professional_10min_3x1 | 6.67 / 5.33 | 52.78 / 45.24 | 1 / 0.67 | 0 **low** / 0 **low** | 0 / 0 | 75.17 **low** / 75.94 **low** |
| 11v11_world_class_vs_professional_10min_3x1 | 7.33 **high** / 3 **low** | 44.29 **low** / 94.44 **high** | 1.67 / 1 | 0.33 / 0.33 | 0 / 0 | 73.07 **low** / 76.15 **low** |
| 11v11_professional_vs_world_class_10min_3x1 | 4.67 / 5.67 | 45.56 / 27.78 **low** | 2.67 **high** / 1.33 | 0.33 / 0.33 | 0 / 0 | 75.32 **low** / 75.87 **low** |
| 11v11_legendary_vs_world_class_10min_3x1 | 5 / 2 **low** | 34.29 **low** / 50 | 2.33 **high** / 2 | 0.67 **high** / 1 **high** | 0 / 0.33 **high** | 77.02 **low** / 76.63 **low** |
| 11v11_world_class_vs_legendary_10min_3x1 | 4 / 3 **low** | 61.11 **high** / 80.56 **high** | 2.33 **high** / 2 | 0.33 / 1 **high** | 0 / 0.33 **high** | 76.09 **low** / 74.96 **low** |
| 11v11_legendary_vs_amateur_10min_3x1 | 10.33 **high** / 5 | 46.67 / 14.29 **low** | 1.33 / 1.67 | 0 **low** / 0.33 | 0 / 0 | 77.10 **low** / 78.12 |
| 11v11_amateur_vs_legendary_10min_3x1 | 2.67 **low** / 6.67 | 30 **low** / 59.72 **high** | 1.33 / 1.67 | 0 **low** / 0.33 | 0 / 0 | 81.15 / 76.63 **low** |

## 5v5 semi_pro vs amateur (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty semi_pro --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `5718e8f7f1d563d6` | |
| 2 | `1d2ac9c552f105db` | |
| 3 | `9bf64f1c429304f5` | |

Match meta (mean over seeds): goals_total = 7.67, open_play_minutes = 10.01, open_play_pct_of_ticks = 91.23, shots_total = 40.67, ticks_simulated = 39496

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 0.67 | **0.67** |
| goals | 4.33 | 3.33 | **3.83** |
| offsides | 0.67 | 1 | **0.83** |
| passes_completed_pct | 83.24 | 89.44 | **86.34** |
| possession_pct | 50.26 | 49.74 | **50** |
| shots | 18 | 22.67 | **20.33** |
| shots_on_target | 8.67 | 9.33 | **9** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 18 | 22.67 | **20.33** |
| goals_per_shot | 0.25 | 0.14 | **0.19** |
| mean_distance_m | 10.16 | 11.70 | **10.93** |
| outside_box_pct | 31.19 | 51.43 | **41.31** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 17.99 | 22.65 | **20.32** |
| sot_pct | 49.05 | 41.22 | **45.13** |
| xg | 4.12 | 4.10 | **4.11** |
| xg_per_10min | 4.12 | 4.10 | **4.11** |
| xg_per_shot | 0.23 | 0.18 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 150.9 | 144.2 | **147.6** |
| clearances_per_10min | 2.33 | 2.00 | **2.17** |
| completion.ground_pct | 87.73 | 90.51 | **89.12** |
| completion.lofted_pct | 61.48 | 48.33 | **54.91** |
| completion.switch_pct | 55.56 | 33.33 | **44.44** |
| completion.through_pct | 81.57 | 84.08 | **82.83** |
| completion_pct | 84.22 | 87.91 | **86.07** |
| forward_share_pct | 50.39 | 52.27 | **51.33** |
| ground_share_pct | 58.62 | 80.78 | **69.70** |
| intercepted_pct | 13.61 | 10.06 | **11.83** |
| lofted_share_pct | 3.87 | 2.38 | **3.13** |
| mean_length_m | 13.12 | 12.17 | **12.64** |
| restart_passes_per_10min | 15.99 | 14.99 | **15.49** |
| switch_share_pct | 1.53 | 0.93 | **1.23** |
| through_share_pct | 37.51 | 16.84 | **27.17** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 13.32 | 22.99 | **18.15** |
| interceptions_per_10min | 14.66 | 20.32 | **17.49** |
| tackle_attempts_per_10min | 18.32 | 7.66 | **12.99** |
| tackle_success_pct | 46.61 | 58.53 | **52.57** |
| tackles_won_per_10min | 8.66 | 4.66 | **6.66** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.44 | 0.35 | **0.39** |
| closing_down_median_s | 0.16 | 0.07 | **0.11** |
| closing_down_unpressed_pct | 42.49 | 45.18 | **43.84** |
| pressure_share_pct | 29.54 | 38.63 | **34.09** |
| receptions_per_10min | 169.9 | 168.9 | **169.4** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 27.73 | 19.17 | **23.45** |
| goals_within_10s_per_10min | 2.33 | 1.67 | **2.00** |
| high_turnovers_won_per_10min | 9.33 | 8.66 | **9.00** |
| shot_pct_of_high_turnovers | 61.77 | 55 | **58.38** |
| shots_within_10s_per_10min | 5.33 | 4.66 | **5.00** |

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
| fouls_per_yellow | NaN | 2 | **2** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.33 | 0 | **0.17** |
| penalties_conceded | 0 | 0.33 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0.33 | **0.17** |
| yellow_cards_per_10min | 0 | 0.33 | **0.17** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 14.66 | 11.66 | **13.16** |
| controlled_player_episodes_per_10min | 66.96 | 68.96 | **67.96** |
| episodes_per_10min | 98.93 | 98.93 | **98.93** |
| initiated_per_10min | 45.97 | 52.97 | **49.47** |
| off_ball_episodes_per_10min | 72.61 | 72.61 | **72.61** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 16.67 | 47.31 | **31.99** |
| catches | 2 | 3.33 | **2.67** |
| claims_non_save | 1.67 | 0.33 | **1** |
| dive.count | 9 | 7 | **8** |
| dive.down_max_ticks | 28.33 | 32 | **30.17** |
| dive.down_mean_ticks | 15.29 | 19.93 | **17.61** |
| dive.duration_max_ticks | 36.33 | 43.33 | **39.83** |
| dive.duration_mean_ticks | 26.15 | 28.02 | **27.08** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 19.54 | 25.28 | **22.41** |
| dive.live_ball_down.airborne_ticks_per_10min | 102.9 | 61.28 | **82.10** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 123.5 | 70.93 | **97.24** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 33.32 | 24.64 | **28.98** |
| dive.live_ball_down_ticks | 157 | 95.67 | **126.3** |
| dive.live_ball_down_ticks_per_10min | 156.9 | 95.58 | **126.2** |
| dive.per_10min | 8.99 | 6.99 | **7.99** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 53.05 | 59 | **56.03** |
| excursion_mean_s | 0.06 | 0.15 | **0.11** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 3.67 | 3.67 | **3.67** |
| goals_conceded | 3.33 | 4.33 | **3.83** |
| goals_conceded_gk_gt3m_off_line | 2 | 2.33 | **2.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.04 | 1.65 | **1.34** |
| hands.hold_mean_s | 1.37 | 1.38 | **1.37** |
| hands.holds | 2.33 | 3.33 | **2.83** |
| line_dist_at_conceded_shot_mean_m | 3.80 | 2.85 | **3.33** |
| line_dist_max_m | 5.44 | 5.11 | **5.28** |
| line_dist_mean_m | 3.06 | 3.08 | **3.07** |
| parries | 5.67 | 2.67 | **4.17** |
| parry_central_rest_pct | 6.67 | 8.33 | **7.50** |
| pct_outside_6yd | 0.01 | 0.02 | **0.02** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.67 | **0.33** |
| rush_count | 0.33 | 0.33 | **0.33** |
| rush_per_10min | 0.33 | 0.33 | **0.33** |
| saves | 8.67 | 7.33 | **8** |
| tips_over | 1 | 1.33 | **1.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.16 | 9.71 | **9.43** |
| attacking.anchor_dist_m.forward | 12.30 | 12.49 | **12.40** |
| attacking.anchor_dist_m.goalkeeper | 1.16 | 1.13 | **1.15** |
| attacking.anchor_dist_m.midfielder | 16.67 | 15.94 | **16.30** |
| attacking.anchor_dist_shape_m.defender | 5.05 | 5.11 | **5.08** |
| attacking.anchor_dist_shape_m.forward | 9.40 | 9.17 | **9.29** |
| attacking.anchor_dist_shape_m.midfielder | 10.85 | 10.12 | **10.49** |
| attacking.bbox_area_m2 | 373.1 | 350.1 | **361.6** |
| attacking.bbox_depth_m | 21.01 | 20.21 | **20.61** |
| attacking.bbox_width_m | 17.70 | 17.29 | **17.50** |
| attacking.length_m | 21.01 | 20.21 | **20.61** |
| attacking.nearest_mate_mean_m | 11.47 | 11.01 | **11.24** |
| attacking.nearest_mate_p10_m | 4.65 | 4.41 | **4.53** |
| attacking.pct_of_open_play | 47.76 | 52.24 | **50** |
| attacking.stretch_m | 10.15 | 9.83 | **9.99** |
| attacking.width_m | 17.70 | 17.29 | **17.50** |
| defending.anchor_dist_m.defender | 8.36 | 8.51 | **8.43** |
| defending.anchor_dist_m.forward | 14.77 | 15.24 | **15.00** |
| defending.anchor_dist_m.goalkeeper | 1.38 | 1.32 | **1.35** |
| defending.anchor_dist_m.midfielder | 14.81 | 13.97 | **14.39** |
| defending.anchor_dist_shape_m.defender | 7.45 | 7.79 | **7.62** |
| defending.anchor_dist_shape_m.forward | 8.45 | 8.33 | **8.39** |
| defending.anchor_dist_shape_m.midfielder | 9.03 | 7.87 | **8.45** |
| defending.bbox_area_m2 | 312.8 | 287.6 | **300.2** |
| defending.bbox_depth_m | 16.76 | 16.57 | **16.67** |
| defending.bbox_width_m | 17.89 | 16.64 | **17.27** |
| defending.length_m | 16.76 | 16.57 | **16.67** |
| defending.line_x_std_m | 4.71 | 4.38 | **4.55** |
| defending.line_x_variance_m2 | 32.13 | 28.46 | **30.29** |
| defending.nearest_mate_mean_m | 10.70 | 10.27 | **10.49** |
| defending.nearest_mate_p10_m | 5.58 | 5.13 | **5.36** |
| defending.pct_of_open_play | 52.24 | 47.76 | **50** |
| defending.pct_outfield_behind_ball | 63.36 | 63.66 | **63.51** |
| defending.stretch_m | 8.93 | 8.55 | **8.74** |
| defending.swarm2_pct | 0.05 | 0.01 | **0.03** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 17.89 | 16.64 | **17.27** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 25.32 | 24.32 | **24.82** |
| counterpress_pct | 34.17 | 36.08 | **35.13** |
| forward_recovery_speed_mps_0_5s | 6.08 | 5.65 | **5.86** |
| forward_sprint_share_0_5s | 52.49 | 46.28 | **49.38** |
| forward_sprint_share_0_5s_7mps | 42.10 | 35.62 | **38.86** |
| forwards_staying_high_mean | 0.79 | 0.89 | **0.84** |
| in_shape_at_turnover_pct | 36.59 | 35.10 | **35.85** |
| mid_recovery_speed_mps_0_5s | 6.07 | 5.87 | **5.97** |
| mid_sprint_share_0_5s | 53.79 | 49.14 | **51.46** |
| mid_sprint_share_0_5s_7mps | 43.54 | 37.88 | **40.71** |
| outfield_stamina_end_permille | 988.2 | 987.8 | **988** |
| pct_outfield_behind_ball_at_3s | 63.76 | 61.79 | **62.77** |
| pct_outfield_behind_ball_at_6s | 65.83 | 61.62 | **63.73** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 14.46 | 9.52 | **11.99** |
| time_to_shape_s | 1.32 | 1.29 | **1.30** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 35.41 | 30.73 | **33.07** |
| time_to_shape_static_s | 0.94 | 1.35 | **1.15** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.97 | 22.60 | **22.78** |
| cluster_pct | 1.09 | 1.27 | **1.18** |
| depth_m | 21.23 | 20.51 | **20.87** |
| forward_options_mean | 0.20 | 0.19 | **0.20** |
| nearest_option_dist_m | 13.21 | 12.87 | **13.04** |
| open_options_mean | 1.24 | 1.33 | **1.28** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 56.08 | 65.76 | **60.92** |
| passes_completed_tracked | 124.7 | 124 | **124.3** |
| release_pass_completed_pct | 54.59 | 74.60 | **64.60** |
| releases_per_10min | 19.65 | 6.66 | **13.16** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 5.33 | 3.00 | **4.16** |
| ticks_with_le1_option_pct | 56.47 | 53.81 | **55.14** |
| width_m | 17.82 | 17.37 | **17.59** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.83 | 11.83 | **11.83** |
| accel_gt10_pct | 44.30 | 43.77 | **44.03** |
| accel_mean_mps2 | 11.81 | 11.78 | **11.80** |
| class_time_pct.0 | 11.85 | 12.41 | **12.13** |
| class_time_pct.1 | 7.68 | 7.35 | **7.52** |
| class_time_pct.2 | 60.87 | 59.53 | **60.20** |
| class_time_pct.3 | 19.61 | 20.71 | **20.16** |
| dspeed_max_mps_per_tick | 6.32 | 6.52 | **6.42** |
| heading_change_p95_deg_per_tick_gt3mps | 4.48 | 4.45 | **4.46** |
| heading_change_pct.0_10 | 98.10 | 98.18 | **98.14** |
| heading_change_pct.10_45 | 1.89 | 1.81 | **1.85** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 11.12 | 9.46 | **10.29** |
| lateral_accel_mean_mps2 | 7.89 | 7.76 | **7.83** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 98.18 | 82.08 | **90.13** |
| side_flips_by_class.0_share_pct | 43.23 | 41.37 | **42.30** |
| side_flips_by_class.1_per_player_min | 21.77 | 24.71 | **23.24** |
| side_flips_by_class.1_share_pct | 6.24 | 7.41 | **6.82** |
| side_flips_by_class.2_per_player_min | 18.12 | 16.74 | **17.43** |
| side_flips_by_class.2_share_pct | 41.01 | 40.44 | **40.73** |
| side_flips_by_class.3_per_player_min | 13.06 | 12.82 | **12.94** |
| side_flips_by_class.3_share_pct | 9.52 | 10.78 | **10.15** |
| side_flips_cause.desired_per_player_min | 12.37 | 10.59 | **11.48** |
| side_flips_cause.filter_per_player_min | 12.00 | 11.72 | **11.86** |
| side_flips_cause.limiter_per_player_min | 1.11 | 1.04 | **1.07** |
| side_flips_cause.sampler_per_player_min | 1.43 | 1.26 | **1.34** |
| side_flips_per_player_min | 26.90 | 24.61 | **25.76** |
| side_flips_schmitt_per_player_min | 39.31 | 39.11 | **39.21** |
| side_flips_speed_ge3_per_player_min | 35.62 | 32.52 | **34.07** |
| side_flips_speed_lt3_per_player_min | 10.30 | 10.05 | **10.18** |
| speed_oscillation_pct | 4.77 | 4.92 | **4.84** |
| turn_rate_mean_deg_per_s | 104.3 | 102.4 | **103.3** |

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
| correction_vel_corrected_p50_mps | 0.40 | 0.40 | **0.40** |
| correction_vel_corrected_p99_mps | 12.15 | 12.06 | **12.10** |
| correction_vel_corrected_pct | 0.07 | 0.07 | **0.07** |
| correction_vel_max_mps | 12.57 | 12.45 | **12.51** |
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
| teammate.depth_max_m | 0.07 | 0 | **0.04** |
| teammate.depth_mean_m | 0.07 | 0 | **0.04** |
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
| cruise_over72_pct | 29.62 | 28.84 | **29.23** |
| dual_chaser_pct_of_loose | 14.94 | 16.12 | **15.53** |
| dual_chaser_ticks_per_min | 285.2 | 307.6 | **296.4** |
| engagers3_pct_of_carrier_ticks | 0 | 0.01 | **0.01** |
| engagers3_ticks_per_min | 0 | 0.13 | **0.07** |
| mark_steal_per_defender_min | 0.11 | 0.07 | **0.09** |
| max_simultaneous_chasers | 3.67 | 3.67 | **3.67** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4 | 4.33 | **4.17** |
| headers_clear | 1 | 0.67 | **0.83** |
| headers_pass | 1 | 2.33 | **1.67** |
| headers_shot | 2 | 1.33 | **1.67** |
| jumps_gk | 6.67 | 6.67 | **6.67** |
| jumps_outfield | 8.67 | 13.67 | **11.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.61 | 16.67 | 31-46 |
| width_m | 17.50 | 17.27 | 35-48 |
| stretch_m | 9.99 | 8.74 | 7-16 |
| nearest_mate_mean_m | 11.24 | 10.49 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.53 | 5.36 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 amateur vs semi_pro (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `38de414008cdb46a` | |
| 2 | `fe97842e65b9aada` | |
| 3 | `3313313cb199ea39` | |

Match meta (mean over seeds): goals_total = 9, open_play_minutes = 10.01, open_play_pct_of_ticks = 90.31, shots_total = 42.33, ticks_simulated = 39890

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0 | **0** |
| goals | 3 | 6 | **4.50** |
| offsides | 0.33 | 1.33 | **0.83** |
| passes_completed_pct | 89.17 | 87.76 | **88.47** |
| possession_pct | 48.52 | 51.48 | **50** |
| shots | 19.33 | 23 | **21.17** |
| shots_on_target | 8.67 | 9.67 | **9.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 19.33 | 23 | **21.17** |
| goals_per_shot | 0.16 | 0.27 | **0.21** |
| mean_distance_m | 12.71 | 10.20 | **11.45** |
| outside_box_pct | 60.35 | 37.26 | **48.80** |
| penalties | 0 | 0 | **0** |
| per_10min | 19.32 | 22.99 | **21.15** |
| sot_pct | 45.18 | 42.04 | **43.61** |
| xg | 2.94 | 5.05 | **4.00** |
| xg_per_10min | 2.94 | 5.05 | **4.00** |
| xg_per_shot | 0.15 | 0.22 | **0.19** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 137.3 | 157.2 | **147.2** |
| clearances_per_10min | 1 | 1.00 | **1.00** |
| completion.ground_pct | 88.58 | 90.02 | **89.30** |
| completion.lofted_pct | 26.67 | 33.33 | **30** |
| completion.switch_pct | 50 | 50 | **50** |
| completion.through_pct | 86.98 | 87.71 | **87.34** |
| completion_pct | 86.74 | 87.46 | **87.10** |
| forward_share_pct | 61.74 | 49.93 | **55.84** |
| ground_share_pct | 73.25 | 62.30 | **67.77** |
| intercepted_pct | 10.95 | 10.01 | **10.48** |
| lofted_share_pct | 2.62 | 3.17 | **2.90** |
| mean_length_m | 12.26 | 12.55 | **12.41** |
| restart_passes_per_10min | 16.99 | 14.66 | **15.82** |
| switch_share_pct | 0.95 | 1.69 | **1.32** |
| through_share_pct | 24.13 | 34.54 | **29.33** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 16.66 | 14.99 | **15.82** |
| interceptions_per_10min | 15.66 | 14.99 | **15.32** |
| tackle_attempts_per_10min | 4.66 | 17.99 | **11.33** |
| tackle_success_pct | 90.48 | 35.81 | **63.14** |
| tackles_won_per_10min | 4.00 | 6.66 | **5.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.45 | 0.46 | **0.45** |
| closing_down_median_s | 0.19 | 0.19 | **0.19** |
| closing_down_unpressed_pct | 49.15 | 47.84 | **48.49** |
| pressure_share_pct | 35.66 | 33.87 | **34.76** |
| receptions_per_10min | 175.9 | 156.9 | **166.4** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 18.89 | **9.44** |
| goals_within_10s_per_10min | 0 | 1.33 | **0.67** |
| high_turnovers_won_per_10min | 2.33 | 7.33 | **4.83** |
| shot_pct_of_high_turnovers | 16.67 | 66.11 | **41.39** |
| shots_within_10s_per_10min | 1 | 4.66 | **2.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0 | **0** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0 | 0 | **0** |
| fouls.challenge_per_10min | 0 | 0 | **0** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0 | 0 | **0** |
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
| carrier_episodes_per_10min | 9.66 | 12.33 | **10.99** |
| controlled_player_episodes_per_10min | 56.63 | 57.30 | **56.97** |
| episodes_per_10min | 86.28 | 86.28 | **86.28** |
| initiated_per_10min | 43.30 | 42.98 | **43.14** |
| off_ball_episodes_per_10min | 64.29 | 64.29 | **64.29** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 39.49 | 34.72 | **37.11** |
| catches | 3.67 | 2.67 | **3.17** |
| claims_non_save | 1 | 1.67 | **1.33** |
| dive.count | 11.33 | 8 | **9.67** |
| dive.down_max_ticks | 49.67 | 26.67 | **38.17** |
| dive.down_mean_ticks | 21.55 | 13.81 | **17.68** |
| dive.duration_max_ticks | 69.67 | 36 | **52.83** |
| dive.duration_mean_ticks | 33.94 | 25.79 | **29.86** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 18.80 | 11.43 | **15.12** |
| dive.live_ball_down.airborne_ticks_per_10min | 104.9 | 97.62 | **101.3** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 130.2 | 113.9 | **122.1** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 1 | 0 | **0.50** |
| dive.live_ball_down.scramble_ticks_per_10min | 9.66 | 19.66 | **14.66** |
| dive.live_ball_down_ticks | 141 | 133.7 | **137.3** |
| dive.live_ball_down_ticks_per_10min | 140.9 | 133.6 | **137.2** |
| dive.per_10min | 11.32 | 8.00 | **9.66** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 67.35 | 50.96 | **59.15** |
| excursion_mean_s | 0.11 | 0.26 | **0.19** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 4.67 | 4.33 | **4.50** |
| goals_conceded | 6 | 3 | **4.50** |
| goals_conceded_gk_gt3m_off_line | 3 | 2 | **2.50** |
| goals_conceded_no_shot_found | 0.33 | 0 | **0.17** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.98 | 1.54 | **1.76** |
| hands.hold_mean_s | 1.53 | 1.09 | **1.31** |
| hands.holds | 4 | 3 | **3.50** |
| line_dist_at_conceded_shot_mean_m | 3.18 | 3.17 | **3.17** |
| line_dist_max_m | 5.41 | 5.66 | **5.54** |
| line_dist_mean_m | 3.03 | 3.12 | **3.08** |
| parries | 3.33 | 4.33 | **3.83** |
| parry_central_rest_pct | 11.11 | 11.11 | **11.11** |
| pct_outside_6yd | 0.04 | 0.04 | **0.04** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.67 | 0.33 | **0.50** |
| rush_count | 0.33 | 0.67 | **0.50** |
| rush_per_10min | 0.33 | 0.67 | **0.50** |
| saves | 9 | 7.67 | **8.33** |
| tips_over | 2 | 0.67 | **1.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.92 | 9.46 | **9.19** |
| attacking.anchor_dist_m.forward | 12.25 | 11.90 | **12.07** |
| attacking.anchor_dist_m.goalkeeper | 1.15 | 1.12 | **1.14** |
| attacking.anchor_dist_m.midfielder | 16.04 | 14.80 | **15.42** |
| attacking.anchor_dist_shape_m.defender | 4.92 | 5.05 | **4.99** |
| attacking.anchor_dist_shape_m.forward | 8.58 | 8.80 | **8.69** |
| attacking.anchor_dist_shape_m.midfielder | 10.80 | 8.27 | **9.54** |
| attacking.bbox_area_m2 | 326.5 | 378.1 | **352.3** |
| attacking.bbox_depth_m | 20.58 | 20.75 | **20.67** |
| attacking.bbox_width_m | 15.86 | 18.20 | **17.03** |
| attacking.length_m | 20.58 | 20.75 | **20.67** |
| attacking.nearest_mate_mean_m | 10.64 | 11.56 | **11.10** |
| attacking.nearest_mate_p10_m | 4.21 | 4.78 | **4.50** |
| attacking.pct_of_open_play | 49.74 | 50.26 | **50** |
| attacking.stretch_m | 9.59 | 10.23 | **9.91** |
| attacking.width_m | 15.86 | 18.20 | **17.03** |
| defending.anchor_dist_m.defender | 8.41 | 8.36 | **8.38** |
| defending.anchor_dist_m.forward | 15.59 | 13.99 | **14.79** |
| defending.anchor_dist_m.goalkeeper | 1.32 | 1.25 | **1.29** |
| defending.anchor_dist_m.midfielder | 14.45 | 13.18 | **13.81** |
| defending.anchor_dist_shape_m.defender | 7.80 | 7.30 | **7.55** |
| defending.anchor_dist_shape_m.forward | 8.79 | 8.37 | **8.58** |
| defending.anchor_dist_shape_m.midfielder | 8.19 | 7.22 | **7.70** |
| defending.bbox_area_m2 | 274.1 | 318.6 | **296.4** |
| defending.bbox_depth_m | 15.64 | 17.36 | **16.50** |
| defending.bbox_width_m | 16.79 | 17.69 | **17.24** |
| defending.length_m | 15.64 | 17.36 | **16.50** |
| defending.line_x_std_m | 4.20 | 4.90 | **4.55** |
| defending.line_x_variance_m2 | 26.33 | 35.58 | **30.95** |
| defending.nearest_mate_mean_m | 9.97 | 10.81 | **10.39** |
| defending.nearest_mate_p10_m | 4.95 | 5.57 | **5.26** |
| defending.pct_of_open_play | 50.26 | 49.74 | **50** |
| defending.pct_outfield_behind_ball | 60.00 | 67.25 | **63.62** |
| defending.stretch_m | 8.33 | 9.04 | **8.68** |
| defending.swarm2_pct | 0.04 | 0.07 | **0.06** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.79 | 17.69 | **17.24** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 22.65 | 20.32 | **21.49** |
| counterpress_pct | 29.97 | 40.21 | **35.09** |
| forward_recovery_speed_mps_0_5s | 5.78 | 6.24 | **6.01** |
| forward_sprint_share_0_5s | 49.16 | 55.48 | **52.32** |
| forward_sprint_share_0_5s_7mps | 36.00 | 43.98 | **39.99** |
| forwards_staying_high_mean | 0.91 | 0.85 | **0.88** |
| in_shape_at_turnover_pct | 41.27 | 42.22 | **41.75** |
| mid_recovery_speed_mps_0_5s | 5.96 | 6.33 | **6.14** |
| mid_sprint_share_0_5s | 51.74 | 56.80 | **54.27** |
| mid_sprint_share_0_5s_7mps | 38.59 | 46.09 | **42.34** |
| outfield_stamina_end_permille | 977.7 | 992.8 | **985.2** |
| pct_outfield_behind_ball_at_3s | 65.04 | 61.18 | **63.11** |
| pct_outfield_behind_ball_at_6s | 57.63 | 64.35 | **60.99** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 17.24 | 9.86 | **13.55** |
| time_to_shape_s | 1.21 | 1.39 | **1.30** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 38.40 | 27.61 | **33.01** |
| time_to_shape_static_s | 1.03 | 0.89 | **0.96** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.36 | 24.34 | **23.35** |
| cluster_pct | 1.51 | 1.46 | **1.48** |
| depth_m | 20.91 | 20.69 | **20.80** |
| forward_options_mean | 0.23 | 0.16 | **0.20** |
| nearest_option_dist_m | 12.34 | 13.09 | **12.71** |
| open_options_mean | 1.21 | 1.28 | **1.25** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 67.64 | 67.42 | **67.53** |
| passes_completed_tracked | 115.7 | 134.3 | **125** |
| release_pass_completed_pct | 78.20 | 60.71 | **69.46** |
| releases_per_10min | 10.99 | 16.65 | **13.82** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 3.33 | 4.00 | **3.66** |
| ticks_with_le1_option_pct | 59.66 | 54.56 | **57.11** |
| width_m | 15.73 | 18.34 | **17.04** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.79 | 11.59 | **11.69** |
| accel_gt10_pct | 44.04 | 43.00 | **43.52** |
| accel_mean_mps2 | 11.75 | 11.57 | **11.66** |
| class_time_pct.0 | 12.00 | 11.91 | **11.96** |
| class_time_pct.1 | 7.79 | 7.39 | **7.59** |
| class_time_pct.2 | 60.79 | 60.52 | **60.66** |
| class_time_pct.3 | 19.42 | 20.17 | **19.79** |
| dspeed_max_mps_per_tick | 6.55 | 6.75 | **6.65** |
| heading_change_p95_deg_per_tick_gt3mps | 4.44 | 4.39 | **4.41** |
| heading_change_pct.0_10 | 98.15 | 98.19 | **98.17** |
| heading_change_pct.10_45 | 1.84 | 1.80 | **1.82** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 10.26 | 10.64 | **10.45** |
| lateral_accel_mean_mps2 | 7.71 | 7.80 | **7.76** |
| reversals_per_player_min | 0.02 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 83.28 | 97.26 | **90.27** |
| side_flips_by_class.0_share_pct | 39.23 | 44.58 | **41.91** |
| side_flips_by_class.1_per_player_min | 20.42 | 20.35 | **20.38** |
| side_flips_by_class.1_share_pct | 6.24 | 5.82 | **6.03** |
| side_flips_by_class.2_per_player_min | 18.04 | 17.29 | **17.67** |
| side_flips_by_class.2_share_pct | 43.11 | 40.34 | **41.72** |
| side_flips_by_class.3_per_player_min | 14.95 | 11.96 | **13.45** |
| side_flips_by_class.3_share_pct | 11.41 | 9.26 | **10.34** |
| side_flips_cause.desired_per_player_min | 11.12 | 12.12 | **11.62** |
| side_flips_cause.filter_per_player_min | 12.29 | 11.44 | **11.87** |
| side_flips_cause.limiter_per_player_min | 0.79 | 0.95 | **0.87** |
| side_flips_cause.sampler_per_player_min | 1.26 | 1.47 | **1.37** |
| side_flips_per_player_min | 25.46 | 25.99 | **25.72** |
| side_flips_schmitt_per_player_min | 39.61 | 39.50 | **39.55** |
| side_flips_speed_ge3_per_player_min | 33.16 | 35.09 | **34.13** |
| side_flips_speed_lt3_per_player_min | 10.77 | 8.53 | **9.65** |
| speed_oscillation_pct | 4.92 | 4.80 | **4.86** |
| turn_rate_mean_deg_per_s | 102.8 | 101.1 | **101.9** |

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
| correction_vel_corrected_p50_mps | 0.43 | 0.41 | **0.42** |
| correction_vel_corrected_p99_mps | 11.22 | 12.14 | **11.68** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 12.23 | 12.68 | **12.45** |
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
| cruise_over72_pct | 30.83 | 29.70 | **30.27** |
| dual_chaser_pct_of_loose | 17.44 | 15.68 | **16.56** |
| dual_chaser_ticks_per_min | 324.3 | 291.4 | **307.9** |
| engagers3_pct_of_carrier_ticks | 0.04 | 0 | **0.02** |
| engagers3_ticks_per_min | 0.33 | 0 | **0.17** |
| mark_steal_per_defender_min | 0.03 | 0.07 | **0.05** |
| max_simultaneous_chasers | 4 | 3 | **3.50** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 2 | 7 | **4.50** |
| headers_clear | 0.67 | 1.67 | **1.17** |
| headers_pass | 0.67 | 1.67 | **1.17** |
| headers_shot | 0.67 | 3.67 | **2.17** |
| jumps_gk | 9.33 | 6.33 | **7.83** |
| jumps_outfield | 9.67 | 10.67 | **10.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.67 | 16.50 | 31-46 |
| width_m | 17.03 | 17.24 | 35-48 |
| stretch_m | 9.91 | 8.68 | 7-16 |
| nearest_mate_mean_m | 11.10 | 10.39 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.50 | 5.26 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs semi_pro (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `0058eee14b646646` | |
| 2 | `18a8cceeb5d14316` | |
| 3 | `851fe6bba21c473f` | |

Match meta (mean over seeds): goals_total = 9, open_play_minutes = 10.00, open_play_pct_of_ticks = 90.97, shots_total = 33.67, ticks_simulated = 39589

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 1 | **0.50** |
| goals | 4.67 | 4.33 | **4.50** |
| offsides | 0 | 0.67 | **0.33** |
| passes_completed_pct | 85.67 | 87.38 | **86.52** |
| possession_pct | 48.59 | 51.41 | **50** |
| shots | 19.67 | 14 | **16.83** |
| shots_on_target | 9.33 | 6.33 | **7.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 19.67 | 14 | **16.83** |
| goals_per_shot | 0.24 | 0.30 | **0.27** |
| mean_distance_m | 10.49 | 10.55 | **10.52** |
| outside_box_pct | 26.85 | 31.77 | **29.31** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 19.66 | 14.00 | **16.83** |
| sot_pct | 48.15 | 44.36 | **46.25** |
| xg | 4.09 | 2.92 | **3.51** |
| xg_per_10min | 4.09 | 2.92 | **3.51** |
| xg_per_shot | 0.21 | 0.21 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 177.7 | 177.7 | **177.7** |
| clearances_per_10min | 3.00 | 2.33 | **2.67** |
| completion.ground_pct | 93.08 | 90.24 | **91.66** |
| completion.lofted_pct | 6.67 | 45.83 | **26.25** |
| completion.switch_pct | 66.67 | 66.67 | **66.67** |
| completion.through_pct | 83.80 | 83.54 | **83.67** |
| completion_pct | 86.48 | 86.04 | **86.26** |
| forward_share_pct | 55.45 | 55.40 | **55.43** |
| ground_share_pct | 50.62 | 56.11 | **53.36** |
| intercepted_pct | 11.88 | 13.00 | **12.44** |
| lofted_share_pct | 2.27 | 3.32 | **2.80** |
| mean_length_m | 12.45 | 12.65 | **12.55** |
| restart_passes_per_10min | 13.33 | 11.67 | **12.50** |
| switch_share_pct | 0.50 | 2.27 | **1.38** |
| through_share_pct | 47.11 | 40.57 | **43.84** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 20.00 | 21.00 | **20.50** |
| interceptions_per_10min | 23.00 | 20.66 | **21.83** |
| tackle_attempts_per_10min | 21.33 | 18.00 | **19.67** |
| tackle_success_pct | 56.23 | 57.22 | **56.73** |
| tackles_won_per_10min | 12.00 | 10.33 | **11.17** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.31 | 0.35 | **0.33** |
| closing_down_median_s | 0.08 | 0.11 | **0.09** |
| closing_down_unpressed_pct | 49.51 | 45.39 | **47.45** |
| pressure_share_pct | 31.84 | 31.96 | **31.90** |
| receptions_per_10min | 198.7 | 206.0 | **202.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 11.50 | 18.52 | **15.01** |
| goals_within_10s_per_10min | 1.00 | 1.67 | **1.33** |
| high_turnovers_won_per_10min | 9.00 | 9.00 | **9.00** |
| shot_pct_of_high_turnovers | 47.28 | 51.85 | **49.57** |
| shots_within_10s_per_10min | 4.67 | 4.33 | **4.50** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0 | **0.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0 | 1 | **0.50** |
| fouls.challenge_per_10min | 0 | 0.67 | **0.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0.33 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0 | 1.00 | **0.50** |
| fouls_per_yellow | NaN | 1 | **1** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.33 | 0 | **0.17** |
| penalties_conceded | 0 | 0.33 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0.33 | **0.17** |
| yellow_cards_per_10min | 0 | 0.33 | **0.17** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 13.67 | 15.00 | **14.33** |
| controlled_player_episodes_per_10min | 56.33 | 56.66 | **56.50** |
| episodes_per_10min | 86.99 | 86.99 | **86.99** |
| initiated_per_10min | 41.66 | 45.33 | **43.50** |
| off_ball_episodes_per_10min | 58.33 | 58.33 | **58.33** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 38.89 | 56.03 | **47.46** |
| catches | 1.67 | 4 | **2.83** |
| claims_non_save | 0 | 1.67 | **0.83** |
| dive.count | 6.67 | 10 | **8.33** |
| dive.down_max_ticks | 36.33 | 38 | **37.17** |
| dive.down_mean_ticks | 19.05 | 18.05 | **18.55** |
| dive.duration_max_ticks | 47.33 | 54.33 | **50.83** |
| dive.duration_mean_ticks | 28.31 | 24.81 | **26.56** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 17.68 | 19.12 | **18.40** |
| dive.live_ball_down.airborne_ticks_per_10min | 52.00 | 74.33 | **63.16** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 58.67 | 88.33 | **73.50** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 7.33 | 12.00 | **9.67** |
| dive.live_ball_down_ticks | 66 | 100.3 | **83.17** |
| dive.live_ball_down_ticks_per_10min | 66.00 | 100.3 | **83.16** |
| dive.per_10min | 6.67 | 10.00 | **8.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 59.24 | 52.67 | **55.95** |
| excursion_mean_s | 0 | 0.81 | **0.40** |
| excursions_gt1s_per_10min | 0 | 0.33 | **0.17** |
| gathers | 1.67 | 5.67 | **3.67** |
| goals_conceded | 4.33 | 4.67 | **4.50** |
| goals_conceded_gk_gt3m_off_line | 2.67 | 3.67 | **3.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.31 | 1.66 | **1.49** |
| hands.hold_mean_s | 1.28 | 1.23 | **1.26** |
| hands.holds | 1.67 | 4.67 | **3.17** |
| line_dist_at_conceded_shot_mean_m | 3.14 | 3.87 | **3.50** |
| line_dist_max_m | 5.04 | 7.15 | **6.09** |
| line_dist_mean_m | 3.12 | 3.10 | **3.11** |
| parries | 1.67 | 2.67 | **2.17** |
| parry_central_rest_pct | 0 | 8.33 | **4.17** |
| pct_outside_6yd | 0 | 0.17 | **0.09** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.67 | **0.33** |
| rush_count | 0 | 1 | **0.50** |
| rush_per_10min | 0 | 1.00 | **0.50** |
| saves | 4.33 | 7.67 | **6** |
| tips_over | 1 | 1 | **1** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.59 | 8.81 | **8.70** |
| attacking.anchor_dist_m.forward | 12.20 | 12.52 | **12.36** |
| attacking.anchor_dist_m.goalkeeper | 1.11 | 1.14 | **1.13** |
| attacking.anchor_dist_m.midfielder | 14.07 | 15.95 | **15.01** |
| attacking.anchor_dist_shape_m.defender | 5.01 | 4.94 | **4.98** |
| attacking.anchor_dist_shape_m.forward | 9.45 | 9.15 | **9.30** |
| attacking.anchor_dist_shape_m.midfielder | 8.68 | 10.47 | **9.57** |
| attacking.bbox_area_m2 | 336.3 | 335.5 | **335.9** |
| attacking.bbox_depth_m | 19.76 | 20.13 | **19.94** |
| attacking.bbox_width_m | 16.99 | 16.58 | **16.79** |
| attacking.length_m | 19.76 | 20.13 | **19.94** |
| attacking.nearest_mate_mean_m | 10.83 | 10.84 | **10.83** |
| attacking.nearest_mate_p10_m | 4.49 | 4.43 | **4.46** |
| attacking.pct_of_open_play | 48.33 | 51.67 | **50** |
| attacking.stretch_m | 9.65 | 9.62 | **9.64** |
| attacking.width_m | 16.99 | 16.58 | **16.79** |
| defending.anchor_dist_m.defender | 8.00 | 8.13 | **8.07** |
| defending.anchor_dist_m.forward | 14.46 | 14.75 | **14.60** |
| defending.anchor_dist_m.goalkeeper | 1.27 | 1.29 | **1.28** |
| defending.anchor_dist_m.midfielder | 13.42 | 14.84 | **14.13** |
| defending.anchor_dist_shape_m.defender | 7.18 | 7.81 | **7.49** |
| defending.anchor_dist_shape_m.forward | 8.96 | 8.90 | **8.93** |
| defending.anchor_dist_shape_m.midfielder | 7.51 | 9.44 | **8.47** |
| defending.bbox_area_m2 | 288.4 | 259.2 | **273.8** |
| defending.bbox_depth_m | 17.01 | 15.55 | **16.28** |
| defending.bbox_width_m | 16.50 | 16.32 | **16.41** |
| defending.length_m | 17.01 | 15.55 | **16.28** |
| defending.line_x_std_m | 5.05 | 4.32 | **4.68** |
| defending.line_x_variance_m2 | 37.03 | 27.88 | **32.46** |
| defending.nearest_mate_mean_m | 10.21 | 9.74 | **9.98** |
| defending.nearest_mate_p10_m | 5.23 | 4.89 | **5.06** |
| defending.pct_of_open_play | 51.67 | 48.33 | **50** |
| defending.pct_outfield_behind_ball | 63.02 | 61.52 | **62.27** |
| defending.stretch_m | 8.65 | 8.23 | **8.44** |
| defending.swarm2_pct | 0.06 | 0.10 | **0.08** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.50 | 16.32 | **16.41** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 34.33 | 36.33 | **35.33** |
| counterpress_pct | 44.55 | 41.09 | **42.82** |
| forward_recovery_speed_mps_0_5s | 6.02 | 5.98 | **6.00** |
| forward_sprint_share_0_5s | 51.61 | 52.04 | **51.82** |
| forward_sprint_share_0_5s_7mps | 40.35 | 39.51 | **39.93** |
| forwards_staying_high_mean | 0.76 | 0.87 | **0.82** |
| in_shape_at_turnover_pct | 47.86 | 32.14 | **40.00** |
| mid_recovery_speed_mps_0_5s | 6.41 | 6.23 | **6.32** |
| mid_sprint_share_0_5s | 58.97 | 55.39 | **57.18** |
| mid_sprint_share_0_5s_7mps | 47.87 | 43.82 | **45.84** |
| outfield_stamina_end_permille | 982.3 | 978.2 | **980.3** |
| pct_outfield_behind_ball_at_3s | 63.50 | 59.46 | **61.48** |
| pct_outfield_behind_ball_at_6s | 68.75 | 60.99 | **64.87** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 17.57 | 10.95 | **14.26** |
| time_to_shape_s | 1.08 | 1.06 | **1.07** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 33.06 | 27.46 | **30.26** |
| time_to_shape_static_s | 1.15 | 0.76 | **0.96** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 24.03 | 24.90 | **24.47** |
| cluster_pct | 1.58 | 3.03 | **2.31** |
| depth_m | 19.70 | 20.24 | **19.97** |
| forward_options_mean | 0.19 | 0.22 | **0.21** |
| nearest_option_dist_m | 12.86 | 12.36 | **12.61** |
| open_options_mean | 1.25 | 1.28 | **1.27** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 63.43 | 68.37 | **65.90** |
| passes_completed_tracked | 153.3 | 148.3 | **150.8** |
| release_pass_completed_pct | 57.82 | 65.21 | **61.52** |
| releases_per_10min | 31.00 | 17.33 | **24.16** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 7.67 | 4.67 | **6.17** |
| ticks_with_le1_option_pct | 56.60 | 53.82 | **55.21** |
| width_m | 16.90 | 16.81 | **16.86** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.01 | 12.11 | **12.06** |
| accel_gt10_pct | 44.98 | 44.89 | **44.94** |
| accel_mean_mps2 | 11.95 | 12.04 | **11.99** |
| class_time_pct.0 | 12.14 | 12.47 | **12.30** |
| class_time_pct.1 | 7.65 | 7.62 | **7.64** |
| class_time_pct.2 | 61.72 | 60.77 | **61.25** |
| class_time_pct.3 | 18.49 | 19.14 | **18.81** |
| dspeed_max_mps_per_tick | 7.12 | 7.00 | **7.06** |
| heading_change_p95_deg_per_tick_gt3mps | 4.46 | 4.47 | **4.47** |
| heading_change_pct.0_10 | 98.10 | 98.08 | **98.09** |
| heading_change_pct.10_45 | 1.89 | 1.92 | **1.90** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 12.79 | 12.54 | **12.67** |
| lateral_accel_mean_mps2 | 8.12 | 8.14 | **8.13** |
| reversals_per_player_min | 0.02 | 0.03 | **0.02** |
| side_flips_by_class.0_per_player_min | 107.5 | 100.3 | **103.9** |
| side_flips_by_class.0_share_pct | 43.62 | 42.47 | **43.04** |
| side_flips_by_class.1_per_player_min | 23.60 | 29.43 | **26.52** |
| side_flips_by_class.1_share_pct | 6.03 | 7.62 | **6.83** |
| side_flips_by_class.2_per_player_min | 20.20 | 19.47 | **19.84** |
| side_flips_by_class.2_share_pct | 41.69 | 40.31 | **41.00** |
| side_flips_by_class.3_per_player_min | 14.05 | 14.76 | **14.40** |
| side_flips_by_class.3_share_pct | 8.66 | 9.60 | **9.13** |
| side_flips_cause.desired_per_player_min | 13.70 | 13.85 | **13.78** |
| side_flips_cause.filter_per_player_min | 13.39 | 13.09 | **13.24** |
| side_flips_cause.limiter_per_player_min | 1.06 | 0.94 | **1.00** |
| side_flips_cause.sampler_per_player_min | 1.77 | 1.51 | **1.64** |
| side_flips_per_player_min | 29.93 | 29.40 | **29.66** |
| side_flips_schmitt_per_player_min | 42.81 | 42.44 | **42.62** |
| side_flips_speed_ge3_per_player_min | 39.10 | 38.00 | **38.55** |
| side_flips_speed_lt3_per_player_min | 11.67 | 11.98 | **11.83** |
| speed_oscillation_pct | 4.93 | 5.01 | **4.97** |
| turn_rate_mean_deg_per_s | 105.1 | 104.9 | **105.0** |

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
| correction_vel_corrected_p50_mps | 0.47 | 0.51 | **0.49** |
| correction_vel_corrected_p99_mps | 12.47 | 12.40 | **12.43** |
| correction_vel_corrected_pct | 0.06 | 0.07 | **0.07** |
| correction_vel_max_mps | 12.89 | 12.76 | **12.82** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.04 | 0.05 | **0.05** |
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
| cruise_over72_pct | 30.91 | 31.52 | **31.22** |
| dual_chaser_pct_of_loose | 18.35 | 20.10 | **19.22** |
| dual_chaser_ticks_per_min | 328.3 | 359.2 | **343.8** |
| engagers3_pct_of_carrier_ticks | 0 | 0.00 | **0.00** |
| engagers3_ticks_per_min | 0 | 0.03 | **0.02** |
| mark_steal_per_defender_min | 0.13 | 0.03 | **0.08** |
| max_simultaneous_chasers | 3.33 | 3.67 | **3.50** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 2.33 | 3.67 | **3** |
| headers_clear | 0.33 | 0.33 | **0.33** |
| headers_pass | 1 | 2.67 | **1.83** |
| headers_shot | 1 | 0.67 | **0.83** |
| jumps_gk | 5.33 | 6 | **5.67** |
| jumps_outfield | 7.33 | 10 | **8.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.94 | 16.28 | 31-46 |
| width_m | 16.79 | 16.41 | 35-48 |
| stretch_m | 9.64 | 8.44 | 7-16 |
| nearest_mate_mean_m | 10.83 | 9.98 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.46 | 5.06 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 semi_pro vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty semi_pro --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `5fd6cc38fac61248` | |
| 2 | `0f5c65dd6bd74d6f` | |
| 3 | `9cbb264ff14a1f49` | |

Match meta (mean over seeds): goals_total = 7.67, open_play_minutes = 10, open_play_pct_of_ticks = 91.57, shots_total = 36.33, ticks_simulated = 39332.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 0.67 | **1** |
| goals | 3 | 4.67 | **3.83** |
| offsides | 0.67 | 0.67 | **0.67** |
| passes_completed_pct | 88.43 | 83.81 | **86.12** |
| possession_pct | 50.49 | 49.51 | **50** |
| shots | 16.33 | 20 | **18.17** |
| shots_on_target | 6 | 11.67 | **8.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 16.33 | 20 | **18.17** |
| goals_per_shot | 0.20 | 0.23 | **0.22** |
| mean_distance_m | 10.13 | 10.59 | **10.36** |
| outside_box_pct | 28.65 | 37.34 | **32.99** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 16.33 | 20 | **18.17** |
| sot_pct | 38.33 | 58.53 | **48.43** |
| xg | 3.58 | 4.23 | **3.90** |
| xg_per_10min | 3.58 | 4.23 | **3.90** |
| xg_per_shot | 0.22 | 0.21 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 155 | 184 | **169.5** |
| clearances_per_10min | 4.67 | 4.33 | **4.50** |
| completion.ground_pct | 93.91 | 90.51 | **92.21** |
| completion.lofted_pct | 12.50 | 51.19 | **31.85** |
| completion.switch_pct | 50 | 0 | **25** |
| completion.through_pct | 84.27 | 78.50 | **81.39** |
| completion_pct | 87.95 | 84.44 | **86.20** |
| forward_share_pct | 57.15 | 52.01 | **54.58** |
| ground_share_pct | 57.60 | 59.07 | **58.33** |
| intercepted_pct | 10.77 | 12.84 | **11.80** |
| lofted_share_pct | 3.03 | 3.78 | **3.41** |
| mean_length_m | 12.45 | 12.68 | **12.56** |
| restart_passes_per_10min | 13.67 | 14.33 | **14** |
| switch_share_pct | 1.71 | 0.70 | **1.21** |
| through_share_pct | 39.37 | 37.15 | **38.26** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 27.33 | 16.67 | **22** |
| interceptions_per_10min | 23.67 | 16.67 | **20.17** |
| tackle_attempts_per_10min | 17.33 | 25 | **21.17** |
| tackle_success_pct | 52.08 | 64.47 | **58.28** |
| tackles_won_per_10min | 9 | 16 | **12.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.35 | 0.35 | **0.35** |
| closing_down_median_s | 0.09 | 0.10 | **0.09** |
| closing_down_unpressed_pct | 46.66 | 43.54 | **45.10** |
| pressure_share_pct | 34.56 | 30.31 | **32.44** |
| receptions_per_10min | 206.7 | 185 | **195.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 12.17 | 14.02 | **13.09** |
| goals_within_10s_per_10min | 1 | 2 | **1.50** |
| high_turnovers_won_per_10min | 7.67 | 14.33 | **11** |
| shot_pct_of_high_turnovers | 56.61 | 35.38 | **46.00** |
| shots_within_10s_per_10min | 4.33 | 5 | **4.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0.33 | **0.17** |
| blue_cards | 0.33 | 0 | **0.17** |
| fouls | 1.33 | 0.67 | **1** |
| fouls.challenge_per_10min | 1 | 0.67 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 0.67 | **1** |
| fouls_per_yellow | 2 | 2 | **2** |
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
| carrier_episodes_per_10min | 16 | 16.67 | **16.33** |
| controlled_player_episodes_per_10min | 66 | 67.67 | **66.83** |
| episodes_per_10min | 96.33 | 96.33 | **96.33** |
| initiated_per_10min | 43.33 | 53 | **48.17** |
| off_ball_episodes_per_10min | 63.67 | 63.67 | **63.67** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 36.03 | 36.94 | **36.49** |
| catches | 3.67 | 2.33 | **3** |
| claims_non_save | 1.67 | 1 | **1.33** |
| dive.count | 12.67 | 8.33 | **10.50** |
| dive.down_max_ticks | 38.67 | 26.67 | **32.67** |
| dive.down_mean_ticks | 15.95 | 12.46 | **14.20** |
| dive.duration_max_ticks | 55 | 35 | **45** |
| dive.duration_mean_ticks | 26.94 | 22.74 | **24.84** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 13.03 | 13.89 | **13.46** |
| dive.live_ball_down.airborne_ticks_per_10min | 156 | 78.67 | **117.3** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 185 | 97.67 | **141.3** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 30.33 | 17 | **23.67** |
| dive.live_ball_down_ticks | 215.3 | 114.7 | **165** |
| dive.live_ball_down_ticks_per_10min | 215.3 | 114.7 | **165** |
| dive.per_10min | 12.67 | 8.33 | **10.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 54.49 | 43.11 | **48.80** |
| excursion_mean_s | 0.53 | 0.09 | **0.31** |
| excursions_gt1s_per_10min | 0.33 | 0 | **0.17** |
| gathers | 5.33 | 3.33 | **4.33** |
| goals_conceded | 4.67 | 3 | **3.83** |
| goals_conceded_gk_gt3m_off_line | 3.33 | 2.33 | **2.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.76 | 1.60 | **1.68** |
| hands.hold_mean_s | 1.52 | 1.31 | **1.42** |
| hands.holds | 4.33 | 3 | **3.67** |
| line_dist_at_conceded_shot_mean_m | 3.23 | 3.43 | **3.33** |
| line_dist_max_m | 6.58 | 5.53 | **6.05** |
| line_dist_mean_m | 3.07 | 3.13 | **3.10** |
| parries | 5 | 2.33 | **3.67** |
| parry_central_rest_pct | 0 | 16.67 | **8.33** |
| pct_outside_6yd | 0.09 | 0.03 | **0.06** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.33 | 0.67 | **0.50** |
| rush_per_10min | 0.33 | 0.67 | **0.50** |
| saves | 9.67 | 6.33 | **8** |
| tips_over | 1 | 1.67 | **1.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.70 | 9.59 | **9.14** |
| attacking.anchor_dist_m.forward | 13.66 | 11.63 | **12.65** |
| attacking.anchor_dist_m.goalkeeper | 1.17 | 1.10 | **1.14** |
| attacking.anchor_dist_m.midfielder | 16.15 | 14.91 | **15.53** |
| attacking.anchor_dist_shape_m.defender | 5.36 | 5.05 | **5.20** |
| attacking.anchor_dist_shape_m.forward | 9.65 | 9.28 | **9.47** |
| attacking.anchor_dist_shape_m.midfielder | 10.82 | 9.03 | **9.93** |
| attacking.bbox_area_m2 | 326.0 | 354.2 | **340.1** |
| attacking.bbox_depth_m | 19.44 | 20.04 | **19.74** |
| attacking.bbox_width_m | 16.65 | 17.44 | **17.05** |
| attacking.length_m | 19.44 | 20.04 | **19.74** |
| attacking.nearest_mate_mean_m | 10.68 | 11.08 | **10.88** |
| attacking.nearest_mate_p10_m | 4.35 | 4.65 | **4.50** |
| attacking.pct_of_open_play | 50.29 | 49.71 | **50** |
| attacking.stretch_m | 9.45 | 9.80 | **9.62** |
| attacking.width_m | 16.65 | 17.44 | **17.05** |
| defending.anchor_dist_m.defender | 8.21 | 8.45 | **8.33** |
| defending.anchor_dist_m.forward | 15.48 | 13.95 | **14.71** |
| defending.anchor_dist_m.goalkeeper | 1.32 | 1.26 | **1.29** |
| defending.anchor_dist_m.midfielder | 14.20 | 14.10 | **14.15** |
| defending.anchor_dist_shape_m.defender | 7.76 | 7.15 | **7.45** |
| defending.anchor_dist_shape_m.forward | 9.28 | 8.71 | **9.00** |
| defending.anchor_dist_shape_m.midfielder | 8.78 | 8.33 | **8.56** |
| defending.bbox_area_m2 | 255.6 | 300.8 | **278.2** |
| defending.bbox_depth_m | 15.33 | 17.28 | **16.30** |
| defending.bbox_width_m | 16.36 | 16.88 | **16.62** |
| defending.length_m | 15.33 | 17.28 | **16.30** |
| defending.line_x_std_m | 4.38 | 5.07 | **4.73** |
| defending.line_x_variance_m2 | 28.36 | 36.74 | **32.55** |
| defending.nearest_mate_mean_m | 9.74 | 10.42 | **10.08** |
| defending.nearest_mate_p10_m | 4.74 | 5.26 | **5.00** |
| defending.pct_of_open_play | 49.71 | 50.29 | **50** |
| defending.pct_outfield_behind_ball | 62.11 | 65.32 | **63.71** |
| defending.stretch_m | 8.19 | 8.83 | **8.51** |
| defending.swarm2_pct | 0.18 | 0.12 | **0.15** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.36 | 16.88 | **16.62** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 37 | 37 | **37** |
| counterpress_pct | 45.02 | 48.25 | **46.64** |
| forward_recovery_speed_mps_0_5s | 5.88 | 6.24 | **6.06** |
| forward_sprint_share_0_5s | 50.16 | 55.74 | **52.95** |
| forward_sprint_share_0_5s_7mps | 38.10 | 43.48 | **40.79** |
| forwards_staying_high_mean | 0.87 | 0.88 | **0.87** |
| in_shape_at_turnover_pct | 46.96 | 52.04 | **49.50** |
| mid_recovery_speed_mps_0_5s | 5.95 | 6.35 | **6.15** |
| mid_sprint_share_0_5s | 51.18 | 58.04 | **54.61** |
| mid_sprint_share_0_5s_7mps | 38.68 | 47.00 | **42.84** |
| outfield_stamina_end_permille | 981.6 | 980.3 | **981.0** |
| pct_outfield_behind_ball_at_3s | 59.16 | 61.15 | **60.16** |
| pct_outfield_behind_ball_at_6s | 63.43 | 59.11 | **61.27** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 13.35 | 18.80 | **16.07** |
| time_to_shape_s | 0.99 | 0.86 | **0.93** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 33.26 | 29.43 | **31.35** |
| time_to_shape_static_s | 0.97 | 0.82 | **0.90** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 24.09 | 24.02 | **24.05** |
| cluster_pct | 3.56 | 1.69 | **2.62** |
| depth_m | 19.91 | 19.92 | **19.92** |
| forward_options_mean | 0.22 | 0.23 | **0.22** |
| nearest_option_dist_m | 12.82 | 12.63 | **12.73** |
| open_options_mean | 1.28 | 1.24 | **1.26** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 67.17 | 60.73 | **63.95** |
| passes_completed_tracked | 132.7 | 152.7 | **142.7** |
| release_pass_completed_pct | 70.48 | 55.64 | **63.06** |
| releases_per_10min | 13.33 | 33 | **23.17** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 3.67 | 5.67 | **4.67** |
| ticks_with_le1_option_pct | 55.90 | 56.64 | **56.27** |
| width_m | 16.53 | 17.48 | **17.01** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.12 | 12.01 | **12.07** |
| accel_gt10_pct | 45.28 | 44.69 | **44.99** |
| accel_mean_mps2 | 12.02 | 11.96 | **11.99** |
| class_time_pct.0 | 12.20 | 12.22 | **12.21** |
| class_time_pct.1 | 8.06 | 7.32 | **7.69** |
| class_time_pct.2 | 61.56 | 61.97 | **61.76** |
| class_time_pct.3 | 18.18 | 18.50 | **18.34** |
| dspeed_max_mps_per_tick | 6.64 | 7.00 | **6.82** |
| heading_change_p95_deg_per_tick_gt3mps | 4.46 | 4.45 | **4.45** |
| heading_change_pct.0_10 | 98.09 | 98.07 | **98.08** |
| heading_change_pct.10_45 | 1.90 | 1.92 | **1.91** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 12.23 | 11.63 | **11.93** |
| lateral_accel_mean_mps2 | 7.96 | 8.07 | **8.02** |
| reversals_per_player_min | 0.01 | 0.03 | **0.02** |
| side_flips_by_class.0_per_player_min | 97.17 | 101.0 | **99.10** |
| side_flips_by_class.0_share_pct | 41.29 | 44.22 | **42.75** |
| side_flips_by_class.1_per_player_min | 26.59 | 24.17 | **25.38** |
| side_flips_by_class.1_share_pct | 7.46 | 6.28 | **6.87** |
| side_flips_by_class.2_per_player_min | 19.37 | 17.74 | **18.56** |
| side_flips_by_class.2_share_pct | 41.57 | 39.38 | **40.48** |
| side_flips_by_class.3_per_player_min | 15.28 | 15.25 | **15.27** |
| side_flips_by_class.3_share_pct | 9.68 | 10.12 | **9.90** |
| side_flips_cause.desired_per_player_min | 12.96 | 13.34 | **13.15** |
| side_flips_cause.filter_per_player_min | 13.09 | 12.10 | **12.59** |
| side_flips_cause.limiter_per_player_min | 1.19 | 0.97 | **1.08** |
| side_flips_cause.sampler_per_player_min | 1.45 | 1.50 | **1.48** |
| side_flips_per_player_min | 28.68 | 27.92 | **28.30** |
| side_flips_schmitt_per_player_min | 40.90 | 40.90 | **40.90** |
| side_flips_speed_ge3_per_player_min | 36.98 | 36.67 | **36.82** |
| side_flips_speed_lt3_per_player_min | 12.22 | 10.32 | **11.27** |
| speed_oscillation_pct | 4.88 | 4.79 | **4.84** |
| turn_rate_mean_deg_per_s | 104.8 | 104.3 | **104.6** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.08 | 0.08 | **0.08** |
| any.depth_mean_m | 0.08 | 0.08 | **0.08** |
| any.events_per_min | 0.07 | 0.07 | **0.07** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.03 | 0.03 | **0.03** |
| any.ticks_per_min | 0.20 | 0.20 | **0.20** |
| correction_vel_corrected_p50_mps | 0.42 | 0.41 | **0.41** |
| correction_vel_corrected_p99_mps | 13.13 | 12.05 | **12.59** |
| correction_vel_corrected_pct | 0.08 | 0.08 | **0.08** |
| correction_vel_max_mps | 13.29 | 12.64 | **12.96** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.05 | 0.05 | **0.05** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.03 | 0.03 | **0.03** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.17 | 0.17 | **0.17** |
| teammate.depth_max_m | 0.07 | 0 | **0.04** |
| teammate.depth_mean_m | 0.07 | 0 | **0.04** |
| teammate.events_per_min | 0.03 | 0 | **0.02** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.03 | 0 | **0.02** |
| teammate.ticks_per_min | 0.03 | 0 | **0.02** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 5 | 5 | **5** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.67 | 7.67 | **7.67** |
| depth.mean_cm | 11.44 | 11.44 | **11.44** |
| depth.onset_closing_speed_mean_mps | 6.36 | 6.36 | **6.36** |
| depth.onset_closing_speed_shallow_mean_mps | 6.36 | 6.36 | **6.36** |
| depth.restart_onset_episodes_per_10min | 0.33 | 0.33 | **0.33** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 30.97 | 32.09 | **31.53** |
| dual_chaser_pct_of_loose | 18.00 | 17.44 | **17.72** |
| dual_chaser_ticks_per_min | 325.5 | 315.3 | **320.4** |
| engagers3_pct_of_carrier_ticks | 0.01 | 0 | **0.01** |
| engagers3_ticks_per_min | 0.10 | 0 | **0.05** |
| mark_steal_per_defender_min | 0.07 | 0.06 | **0.07** |
| max_simultaneous_chasers | 3.67 | 4.33 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 3.67 | 4 | **3.83** |
| headers_clear | 1 | 0.33 | **0.67** |
| headers_pass | 1.67 | 1 | **1.33** |
| headers_shot | 1 | 2.67 | **1.83** |
| jumps_gk | 9 | 7.33 | **8.17** |
| jumps_outfield | 9.67 | 11 | **10.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.74 | 16.30 | 31-46 |
| width_m | 17.05 | 16.62 | 35-48 |
| stretch_m | 9.62 | 8.51 | 7-16 |
| nearest_mate_mean_m | 10.88 | 10.08 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.50 | 5.00 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 world_class vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `a73ed985831efef8` | |
| 2 | `d49530dc60625dd2` | |
| 3 | `d1600d25566a4f93` | |

Match meta (mean over seeds): goals_total = 7.33, open_play_minutes = 10, open_play_pct_of_ticks = 91.99, shots_total = 27.67, ticks_simulated = 39157.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 0 | **0.67** |
| goals | 5 | 2.33 | **3.67** |
| offsides | 0.67 | 1 | **0.83** |
| passes_completed_pct | 83.55 | 86.75 | **85.15** |
| possession_pct | 50.73 | 49.27 | **50** |
| shots | 15.33 | 12.33 | **13.83** |
| shots_on_target | 7.33 | 7 | **7.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 15.33 | 12.33 | **13.83** |
| goals_per_shot | 0.32 | 0.15 | **0.24** |
| mean_distance_m | 9.35 | 11.07 | **10.21** |
| outside_box_pct | 9.57 | 39.37 | **24.47** |
| penalties | 0 | 0 | **0** |
| per_10min | 15.33 | 12.33 | **13.83** |
| sot_pct | 46.89 | 59.68 | **53.29** |
| xg | 3.51 | 2.16 | **2.83** |
| xg_per_10min | 3.51 | 2.16 | **2.83** |
| xg_per_shot | 0.23 | 0.19 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 203 | 194 | **198.5** |
| clearances_per_10min | 2.67 | 2.67 | **2.67** |
| completion.ground_pct | 90.30 | 92.24 | **91.27** |
| completion.lofted_pct | 52.56 | 29.17 | **40.87** |
| completion.switch_pct | 41.67 | 22.22 | **31.94** |
| completion.through_pct | 78.42 | 82.50 | **80.46** |
| completion_pct | 84.02 | 85.77 | **84.89** |
| forward_share_pct | 53.58 | 51.28 | **52.43** |
| ground_share_pct | 59.88 | 51.07 | **55.48** |
| intercepted_pct | 12.51 | 12.71 | **12.61** |
| lofted_share_pct | 5.63 | 3.07 | **4.35** |
| mean_length_m | 12.36 | 12.25 | **12.30** |
| restart_passes_per_10min | 9 | 18 | **13.50** |
| switch_share_pct | 0.97 | 1.55 | **1.26** |
| through_share_pct | 34.48 | 45.86 | **40.17** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 25.33 | 23 | **24.17** |
| interceptions_per_10min | 24.67 | 25.33 | **25** |
| tackle_attempts_per_10min | 39.33 | 27.33 | **33.33** |
| tackle_success_pct | 69.32 | 64.88 | **67.10** |
| tackles_won_per_10min | 27.67 | 17.67 | **22.67** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.29 | **0.30** |
| closing_down_median_s | 0.11 | 0.04 | **0.08** |
| closing_down_unpressed_pct | 42.05 | 47.37 | **44.71** |
| pressure_share_pct | 31.30 | 37.35 | **34.33** |
| receptions_per_10min | 226.7 | 229.3 | **228** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 17.35 | 12.12 | **14.74** |
| goals_within_10s_per_10min | 2 | 1.33 | **1.67** |
| high_turnovers_won_per_10min | 11.67 | 13.67 | **12.67** |
| shot_pct_of_high_turnovers | 49.49 | 29.80 | **39.64** |
| shots_within_10s_per_10min | 6 | 3.67 | **4.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0.67 | **0.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 0 | **0.67** |
| fouls.challenge_per_10min | 1.33 | 0 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 0 | **0.67** |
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
| carrier_episodes_per_10min | 18.33 | 22.33 | **20.33** |
| controlled_player_episodes_per_10min | 85.67 | 85.67 | **85.67** |
| episodes_per_10min | 121.7 | 121.7 | **121.7** |
| initiated_per_10min | 67 | 54.67 | **60.83** |
| off_ball_episodes_per_10min | 81 | 81 | **81** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 33.33 | 32.78 | **33.06** |
| catches | 3 | 1.33 | **2.17** |
| claims_non_save | 0.33 | 1 | **0.67** |
| dive.count | 9.67 | 8.33 | **9** |
| dive.down_max_ticks | 24.67 | 38 | **31.33** |
| dive.down_mean_ticks | 13.20 | 20.30 | **16.75** |
| dive.duration_max_ticks | 38 | 54 | **46** |
| dive.duration_mean_ticks | 24.36 | 27.42 | **25.89** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 10.42 | 40.12 | **25.27** |
| dive.live_ball_down.airborne_ticks_per_10min | 103.3 | 70 | **86.67** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 121.3 | 78 | **99.67** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 4.33 | 0 | **2.17** |
| dive.live_ball_down.scramble_ticks_per_10min | 12.33 | 4.67 | **8.50** |
| dive.live_ball_down_ticks | 138 | 82.67 | **110.3** |
| dive.live_ball_down_ticks_per_10min | 138 | 82.67 | **110.3** |
| dive.per_10min | 9.67 | 8.33 | **9** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 50.55 | 57.22 | **53.89** |
| excursion_mean_s | 0.01 | 0.28 | **0.14** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 3.33 | 2.33 | **2.83** |
| goals_conceded | 2.33 | 5 | **3.67** |
| goals_conceded_gk_gt3m_off_line | 2 | 3 | **2.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.66 | 1.25 | **1.46** |
| hands.hold_mean_s | 1.54 | 0.84 | **1.19** |
| hands.holds | 3 | 2 | **2.50** |
| line_dist_at_conceded_shot_mean_m | 2.01 | 3.49 | **2.75** |
| line_dist_max_m | 5.42 | 5.74 | **5.58** |
| line_dist_mean_m | 3.11 | 3.10 | **3.10** |
| parries | 5 | 2 | **3.50** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.00 | 0.11 | **0.06** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.33 | 1.67 | **1** |
| rush_per_10min | 0.33 | 1.67 | **1** |
| saves | 8.33 | 4 | **6.17** |
| tips_over | 0.33 | 0.67 | **0.50** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.22 | 8.86 | **8.54** |
| attacking.anchor_dist_m.forward | 13.22 | 12.51 | **12.87** |
| attacking.anchor_dist_m.goalkeeper | 1.16 | 1.11 | **1.14** |
| attacking.anchor_dist_m.midfielder | 15.23 | 14.09 | **14.66** |
| attacking.anchor_dist_shape_m.defender | 5.28 | 5.59 | **5.44** |
| attacking.anchor_dist_shape_m.forward | 9.45 | 9.86 | **9.65** |
| attacking.anchor_dist_shape_m.midfielder | 9.96 | 9.20 | **9.58** |
| attacking.bbox_area_m2 | 326.7 | 322.4 | **324.6** |
| attacking.bbox_depth_m | 19.64 | 18.58 | **19.11** |
| attacking.bbox_width_m | 16.19 | 16.94 | **16.57** |
| attacking.length_m | 19.64 | 18.58 | **19.11** |
| attacking.nearest_mate_mean_m | 10.54 | 10.53 | **10.54** |
| attacking.nearest_mate_p10_m | 4.08 | 4.25 | **4.17** |
| attacking.pct_of_open_play | 51.36 | 48.64 | **50** |
| attacking.stretch_m | 9.37 | 9.30 | **9.34** |
| attacking.width_m | 16.19 | 16.94 | **16.57** |
| defending.anchor_dist_m.defender | 7.59 | 8.60 | **8.10** |
| defending.anchor_dist_m.forward | 15.18 | 14.18 | **14.68** |
| defending.anchor_dist_m.goalkeeper | 1.36 | 1.31 | **1.33** |
| defending.anchor_dist_m.midfielder | 13.40 | 13.51 | **13.45** |
| defending.anchor_dist_shape_m.defender | 7.96 | 7.41 | **7.68** |
| defending.anchor_dist_shape_m.forward | 9.61 | 9.35 | **9.48** |
| defending.anchor_dist_shape_m.midfielder | 8.42 | 8.14 | **8.28** |
| defending.bbox_area_m2 | 259.6 | 265.7 | **262.7** |
| defending.bbox_depth_m | 15.66 | 15.98 | **15.82** |
| defending.bbox_width_m | 15.79 | 16.26 | **16.02** |
| defending.length_m | 15.66 | 15.98 | **15.82** |
| defending.line_x_std_m | 4.62 | 4.73 | **4.67** |
| defending.line_x_variance_m2 | 32.26 | 31.90 | **32.08** |
| defending.nearest_mate_mean_m | 9.42 | 9.76 | **9.59** |
| defending.nearest_mate_p10_m | 3.64 | 4.73 | **4.18** |
| defending.pct_of_open_play | 48.64 | 51.36 | **50** |
| defending.pct_outfield_behind_ball | 61.41 | 64.36 | **62.89** |
| defending.stretch_m | 8.14 | 8.34 | **8.24** |
| defending.swarm2_pct | 1.66 | 0.25 | **0.96** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.79 | 16.26 | **16.02** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 41.67 | 49.67 | **45.67** |
| counterpress_pct | 61.70 | 44.72 | **53.21** |
| forward_recovery_speed_mps_0_5s | 6.01 | 5.92 | **5.97** |
| forward_sprint_share_0_5s | 52.03 | 50.27 | **51.15** |
| forward_sprint_share_0_5s_7mps | 39.87 | 39.75 | **39.81** |
| forwards_staying_high_mean | 0.88 | 0.82 | **0.85** |
| in_shape_at_turnover_pct | 40.52 | 45.35 | **42.93** |
| mid_recovery_speed_mps_0_5s | 6.20 | 6.00 | **6.10** |
| mid_sprint_share_0_5s | 55.89 | 51.29 | **53.59** |
| mid_sprint_share_0_5s_7mps | 44.82 | 40.32 | **42.57** |
| outfield_stamina_end_permille | 930.2 | 984.1 | **957.1** |
| pct_outfield_behind_ball_at_3s | 56.76 | 63.51 | **60.13** |
| pct_outfield_behind_ball_at_6s | 59.78 | 63.41 | **61.60** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 19.12 | 18.02 | **18.57** |
| time_to_shape_s | 1.11 | 0.72 | **0.91** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 37.43 | 31.53 | **34.48** |
| time_to_shape_static_s | 1.01 | 0.63 | **0.82** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.98 | 22.66 | **22.82** |
| cluster_pct | 3.42 | 2.69 | **3.06** |
| depth_m | 19.92 | 18.75 | **19.33** |
| forward_options_mean | 0.25 | 0.15 | **0.20** |
| nearest_option_dist_m | 12.46 | 12.85 | **12.66** |
| open_options_mean | 1.20 | 1.24 | **1.22** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 61.46 | 60.82 | **61.14** |
| passes_completed_tracked | 167 | 164.3 | **165.7** |
| release_pass_completed_pct | 55.47 | 69.31 | **62.39** |
| releases_per_10min | 28.33 | 36.33 | **32.33** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 4.33 | 4.67 | **4.50** |
| ticks_with_le1_option_pct | 58.48 | 58.25 | **58.36** |
| width_m | 15.88 | 17.06 | **16.47** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.04 | 12.77 | **12.91** |
| accel_gt10_pct | 49.33 | 47.57 | **48.45** |
| accel_mean_mps2 | 12.95 | 12.64 | **12.79** |
| class_time_pct.0 | 13.05 | 12.37 | **12.71** |
| class_time_pct.1 | 8.60 | 7.79 | **8.20** |
| class_time_pct.2 | 60.72 | 61.00 | **60.86** |
| class_time_pct.3 | 17.62 | 18.85 | **18.23** |
| dspeed_max_mps_per_tick | 6.70 | 6.90 | **6.80** |
| heading_change_p95_deg_per_tick_gt3mps | 4.55 | 4.56 | **4.55** |
| heading_change_pct.0_10 | 97.94 | 97.91 | **97.92** |
| heading_change_pct.10_45 | 2.05 | 2.08 | **2.06** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 14.43 | 14.57 | **14.50** |
| lateral_accel_mean_mps2 | 8.59 | 8.56 | **8.57** |
| reversals_per_player_min | 0.01 | 0.03 | **0.02** |
| side_flips_by_class.0_per_player_min | 103.6 | 116.7 | **110.2** |
| side_flips_by_class.0_share_pct | 39.91 | 43.32 | **41.61** |
| side_flips_by_class.1_per_player_min | 32.53 | 28.83 | **30.68** |
| side_flips_by_class.1_share_pct | 8.27 | 6.75 | **7.51** |
| side_flips_by_class.2_per_player_min | 23.54 | 22.03 | **22.79** |
| side_flips_by_class.2_share_pct | 42.20 | 40.36 | **41.28** |
| side_flips_by_class.3_per_player_min | 18.59 | 16.88 | **17.73** |
| side_flips_by_class.3_share_pct | 9.63 | 9.57 | **9.60** |
| side_flips_cause.desired_per_player_min | 15.08 | 15.52 | **15.30** |
| side_flips_cause.filter_per_player_min | 15.40 | 14.35 | **14.87** |
| side_flips_cause.limiter_per_player_min | 1.47 | 1.37 | **1.42** |
| side_flips_cause.sampler_per_player_min | 1.92 | 2.05 | **1.98** |
| side_flips_per_player_min | 33.88 | 33.30 | **33.59** |
| side_flips_schmitt_per_player_min | 46.13 | 45.52 | **45.82** |
| side_flips_speed_ge3_per_player_min | 43.42 | 42.83 | **43.13** |
| side_flips_speed_lt3_per_player_min | 14.03 | 13.71 | **13.87** |
| speed_oscillation_pct | 5.28 | 5.13 | **5.20** |
| turn_rate_mean_deg_per_s | 111.1 | 111.2 | **111.2** |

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
| correction_vel_corrected_p50_mps | 0.36 | 0.36 | **0.36** |
| correction_vel_corrected_p99_mps | 12.35 | 12.83 | **12.59** |
| correction_vel_corrected_pct | 0.11 | 0.11 | **0.11** |
| correction_vel_max_mps | 12.87 | 13.60 | **13.24** |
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
| teammate.depth_max_m | 0.07 | 0 | **0.04** |
| teammate.depth_mean_m | 0.07 | 0 | **0.04** |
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
| cruise_over72_pct | 33.14 | 30.65 | **31.90** |
| dual_chaser_pct_of_loose | 21.35 | 18.48 | **19.91** |
| dual_chaser_ticks_per_min | 409.3 | 353.9 | **381.6** |
| engagers3_pct_of_carrier_ticks | 0.22 | 0.07 | **0.14** |
| engagers3_ticks_per_min | 1.83 | 0.53 | **1.18** |
| mark_steal_per_defender_min | 0.07 | 0.03 | **0.05** |
| max_simultaneous_chasers | 4.33 | 3.67 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 5 | 4.67 | **4.83** |
| headers_clear | 1 | 1 | **1** |
| headers_pass | 1.67 | 2 | **1.83** |
| headers_shot | 2.33 | 1.67 | **2** |
| jumps_gk | 7 | 3.33 | **5.17** |
| jumps_outfield | 10 | 11 | **10.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.11 | 15.82 | 31-46 |
| width_m | 16.57 | 16.02 | 35-48 |
| stretch_m | 9.34 | 8.24 | 7-16 |
| nearest_mate_mean_m | 10.54 | 9.59 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.17 | 4.18 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `20b8528dd2d9869c` | |
| 2 | `929e005662efa603` | |
| 3 | `04f4760fdb519b74` | |

Match meta (mean over seeds): goals_total = 8, open_play_minutes = 10.00, open_play_pct_of_ticks = 91.38, shots_total = 29, ticks_simulated = 39426.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 1.33 | **1** |
| goals | 2.33 | 5.67 | **4** |
| offsides | 0.67 | 1.67 | **1.17** |
| passes_completed_pct | 86.58 | 87.13 | **86.85** |
| possession_pct | 47.74 | 52.26 | **50** |
| shots | 8 | 21 | **14.50** |
| shots_on_target | 3.67 | 10.67 | **7.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 8 | 21 | **14.50** |
| goals_per_shot | 0.30 | 0.27 | **0.29** |
| mean_distance_m | 10.35 | 9.51 | **9.93** |
| outside_box_pct | 38.57 | 15.23 | **26.90** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 8.00 | 21.00 | **14.50** |
| sot_pct | 45.24 | 52.30 | **48.77** |
| xg | 1.84 | 5.10 | **3.47** |
| xg_per_10min | 1.84 | 5.10 | **3.47** |
| xg_per_shot | 0.23 | 0.24 | **0.23** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 187.3 | 208.6 | **198.0** |
| clearances_per_10min | 3.00 | 2.33 | **2.67** |
| completion.ground_pct | 90.90 | 92.33 | **91.61** |
| completion.lofted_pct | 23.81 | 56.67 | **40.24** |
| completion.switch_pct | 0 | 46.67 | **23.33** |
| completion.through_pct | 83.50 | 81.56 | **82.53** |
| completion_pct | 85.82 | 87.38 | **86.60** |
| forward_share_pct | 54.07 | 50.79 | **52.43** |
| ground_share_pct | 49.52 | 64.24 | **56.88** |
| intercepted_pct | 13.12 | 8.95 | **11.03** |
| lofted_share_pct | 2.84 | 3.81 | **3.33** |
| mean_length_m | 12.51 | 11.84 | **12.17** |
| restart_passes_per_10min | 17.00 | 11.00 | **14.00** |
| switch_share_pct | 0.55 | 2.07 | **1.31** |
| through_share_pct | 47.63 | 31.94 | **39.79** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 16.00 | 22.66 | **19.33** |
| interceptions_per_10min | 18.66 | 24.66 | **21.66** |
| tackle_attempts_per_10min | 25.00 | 36.99 | **31.00** |
| tackle_success_pct | 68.05 | 71.15 | **69.60** |
| tackles_won_per_10min | 16.33 | 26.33 | **21.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.35 | 0.36 | **0.36** |
| closing_down_median_s | 0.06 | 0.16 | **0.11** |
| closing_down_unpressed_pct | 48.45 | 45.42 | **46.94** |
| pressure_share_pct | 29.32 | 31.38 | **30.35** |
| receptions_per_10min | 240.3 | 216.3 | **228.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 11.57 | 18.51 | **15.04** |
| goals_within_10s_per_10min | 1.00 | 3.00 | **2.00** |
| high_turnovers_won_per_10min | 8.33 | 17.33 | **12.83** |
| shot_pct_of_high_turnovers | 36.57 | 38.61 | **37.59** |
| shots_within_10s_per_10min | 3.00 | 7.00 | **5.00** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 0.33 | **0.67** |
| blue_cards | 0 | 0.33 | **0.17** |
| fouls | 0.67 | 1.33 | **1** |
| fouls.challenge_per_10min | 0.67 | 1.33 | **1.00** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 1.33 | **1.00** |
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
| carrier_episodes_per_10min | 24.66 | 15.33 | **20.00** |
| controlled_player_episodes_per_10min | 72.65 | 67.66 | **70.15** |
| episodes_per_10min | 107.3 | 107.3 | **107.3** |
| initiated_per_10min | 41.99 | 65.32 | **53.66** |
| off_ball_episodes_per_10min | 67.32 | 67.32 | **67.32** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 29.17 | 50 | **39.58** |
| catches | 2.33 | 0.33 | **1.33** |
| claims_non_save | 1 | 1.33 | **1.17** |
| dive.count | 13.67 | 3 | **8.33** |
| dive.down_max_ticks | 39.33 | 18.67 | **29** |
| dive.down_mean_ticks | 16.29 | 21.70 | **19.00** |
| dive.duration_max_ticks | 60.67 | 25.67 | **43.17** |
| dive.duration_mean_ticks | 27.43 | 27.70 | **27.57** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 14.22 | 25 | **19.61** |
| dive.live_ball_down.airborne_ticks_per_10min | 151.3 | 28.99 | **90.15** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 184.6 | 30.65 | **107.7** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0.67 | 0 | **0.33** |
| dive.live_ball_down.scramble_ticks_per_10min | 21.66 | 10.99 | **16.33** |
| dive.live_ball_down_ticks | 207 | 41.67 | **124.3** |
| dive.live_ball_down_ticks_per_10min | 207.0 | 41.65 | **124.3** |
| dive.per_10min | 13.66 | 3.00 | **8.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 52.80 | 58.90 | **55.85** |
| excursion_mean_s | 0.12 | 0.11 | **0.11** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 3.33 | 1.67 | **2.50** |
| goals_conceded | 5.67 | 2.33 | **4** |
| goals_conceded_gk_gt3m_off_line | 3.33 | 1.33 | **2.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.63 | 0.69 | **1.16** |
| hands.hold_mean_s | 1.27 | 0.69 | **0.98** |
| hands.holds | 3 | 1 | **2** |
| line_dist_at_conceded_shot_mean_m | 3.03 | 1.81 | **2.42** |
| line_dist_max_m | 5.56 | 5.58 | **5.57** |
| line_dist_mean_m | 3.04 | 3.13 | **3.09** |
| parries | 4 | 1.33 | **2.67** |
| parry_central_rest_pct | 0 | 25 | **12.50** |
| pct_outside_6yd | 0.02 | 0.06 | **0.04** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.67 | **0.33** |
| rush_count | 0.33 | 1.67 | **1** |
| rush_per_10min | 0.33 | 1.67 | **1.00** |
| saves | 7.67 | 1.67 | **4.67** |
| tips_over | 1.33 | 0 | **0.67** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.15 | 9.37 | **8.76** |
| attacking.anchor_dist_m.forward | 13.11 | 12.85 | **12.98** |
| attacking.anchor_dist_m.goalkeeper | 1.15 | 1.10 | **1.12** |
| attacking.anchor_dist_m.midfielder | 14.71 | 16.11 | **15.41** |
| attacking.anchor_dist_shape_m.defender | 5.19 | 5.40 | **5.29** |
| attacking.anchor_dist_shape_m.forward | 9.53 | 9.69 | **9.61** |
| attacking.anchor_dist_shape_m.midfielder | 9.53 | 10.08 | **9.80** |
| attacking.bbox_area_m2 | 332.5 | 328.1 | **330.3** |
| attacking.bbox_depth_m | 18.69 | 19.42 | **19.06** |
| attacking.bbox_width_m | 17.35 | 16.43 | **16.89** |
| attacking.length_m | 18.69 | 19.42 | **19.06** |
| attacking.nearest_mate_mean_m | 10.74 | 10.65 | **10.70** |
| attacking.nearest_mate_p10_m | 4.48 | 3.70 | **4.09** |
| attacking.pct_of_open_play | 47.61 | 52.39 | **50** |
| attacking.stretch_m | 9.39 | 9.42 | **9.41** |
| attacking.width_m | 17.35 | 16.43 | **16.89** |
| defending.anchor_dist_m.defender | 8.14 | 8.01 | **8.08** |
| defending.anchor_dist_m.forward | 15.82 | 14.27 | **15.05** |
| defending.anchor_dist_m.goalkeeper | 1.38 | 1.28 | **1.33** |
| defending.anchor_dist_m.midfielder | 14.42 | 13.31 | **13.86** |
| defending.anchor_dist_shape_m.defender | 7.60 | 7.58 | **7.59** |
| defending.anchor_dist_shape_m.forward | 9.49 | 9.23 | **9.36** |
| defending.anchor_dist_shape_m.midfielder | 8.81 | 7.91 | **8.36** |
| defending.bbox_area_m2 | 255.4 | 263.3 | **259.3** |
| defending.bbox_depth_m | 15.27 | 16.08 | **15.67** |
| defending.bbox_width_m | 16.38 | 15.79 | **16.08** |
| defending.length_m | 15.27 | 16.08 | **15.67** |
| defending.line_x_std_m | 4.39 | 4.90 | **4.65** |
| defending.line_x_variance_m2 | 27.35 | 36.16 | **31.76** |
| defending.nearest_mate_mean_m | 9.62 | 9.69 | **9.66** |
| defending.nearest_mate_p10_m | 4.81 | 3.87 | **4.34** |
| defending.pct_of_open_play | 52.39 | 47.61 | **50** |
| defending.pct_outfield_behind_ball | 60.67 | 68.60 | **64.64** |
| defending.stretch_m | 8.13 | 8.30 | **8.22** |
| defending.swarm2_pct | 0.14 | 2.31 | **1.23** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.38 | 15.79 | **16.08** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 46.33 | 36.66 | **41.49** |
| counterpress_pct | 39.35 | 57.17 | **48.26** |
| forward_recovery_speed_mps_0_5s | 5.78 | 6.04 | **5.91** |
| forward_sprint_share_0_5s | 46.92 | 51.92 | **49.42** |
| forward_sprint_share_0_5s_7mps | 35.45 | 39.66 | **37.55** |
| forwards_staying_high_mean | 0.86 | 0.83 | **0.85** |
| in_shape_at_turnover_pct | 46.49 | 50.07 | **48.28** |
| mid_recovery_speed_mps_0_5s | 5.90 | 6.18 | **6.04** |
| mid_sprint_share_0_5s | 49.98 | 55.04 | **52.51** |
| mid_sprint_share_0_5s_7mps | 39.23 | 45.08 | **42.16** |
| outfield_stamina_end_permille | 976.3 | 977.2 | **976.8** |
| pct_outfield_behind_ball_at_3s | 56.40 | 60.66 | **58.53** |
| pct_outfield_behind_ball_at_6s | 65.32 | 60.88 | **63.10** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 15.02 | 16.23 | **15.63** |
| time_to_shape_s | 0.95 | 0.77 | **0.86** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 33.09 | 29.86 | **31.47** |
| time_to_shape_static_s | 0.86 | 0.68 | **0.77** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.06 | 24.78 | **23.42** |
| cluster_pct | 2.61 | 5.47 | **4.04** |
| depth_m | 19.01 | 19.52 | **19.26** |
| forward_options_mean | 0.24 | 0.18 | **0.21** |
| nearest_option_dist_m | 12.43 | 12.84 | **12.63** |
| open_options_mean | 1.29 | 1.21 | **1.25** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 61.01 | 65.31 | **63.16** |
| passes_completed_tracked | 159 | 179.7 | **169.3** |
| release_pass_completed_pct | 62.14 | 65.80 | **63.97** |
| releases_per_10min | 32.66 | 30.99 | **31.83** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 2.00 | 4.33 | **3.17** |
| ticks_with_le1_option_pct | 53.77 | 58.71 | **56.24** |
| width_m | 17.45 | 16.35 | **16.90** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.79 | 12.79 | **12.79** |
| accel_gt10_pct | 48.06 | 47.78 | **47.92** |
| accel_mean_mps2 | 12.66 | 12.69 | **12.68** |
| class_time_pct.0 | 12.51 | 12.84 | **12.67** |
| class_time_pct.1 | 7.79 | 8.45 | **8.12** |
| class_time_pct.2 | 61.29 | 60.51 | **60.90** |
| class_time_pct.3 | 18.41 | 18.21 | **18.31** |
| dspeed_max_mps_per_tick | 6.06 | 6.73 | **6.40** |
| heading_change_p95_deg_per_tick_gt3mps | 4.54 | 4.60 | **4.57** |
| heading_change_pct.0_10 | 97.97 | 97.93 | **97.95** |
| heading_change_pct.10_45 | 2.02 | 2.06 | **2.04** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 15.07 | 14.74 | **14.90** |
| lateral_accel_mean_mps2 | 8.42 | 8.64 | **8.53** |
| reversals_per_player_min | 0.01 | 0.03 | **0.02** |
| side_flips_by_class.0_per_player_min | 110.5 | 115.3 | **112.9** |
| side_flips_by_class.0_share_pct | 41.48 | 42.45 | **41.97** |
| side_flips_by_class.1_per_player_min | 28.04 | 34.49 | **31.26** |
| side_flips_by_class.1_share_pct | 6.58 | 8.36 | **7.47** |
| side_flips_by_class.2_per_player_min | 22.90 | 22.80 | **22.85** |
| side_flips_by_class.2_share_pct | 42.18 | 39.56 | **40.87** |
| side_flips_by_class.3_per_player_min | 17.63 | 18.46 | **18.05** |
| side_flips_by_class.3_share_pct | 9.76 | 9.63 | **9.70** |
| side_flips_cause.desired_per_player_min | 15.64 | 16.16 | **15.90** |
| side_flips_cause.filter_per_player_min | 14.51 | 15.07 | **14.79** |
| side_flips_cause.limiter_per_player_min | 1.20 | 1.42 | **1.31** |
| side_flips_cause.sampler_per_player_min | 1.92 | 2.22 | **2.07** |
| side_flips_per_player_min | 33.27 | 34.86 | **34.07** |
| side_flips_schmitt_per_player_min | 45.74 | 45.73 | **45.73** |
| side_flips_speed_ge3_per_player_min | 42.36 | 45.45 | **43.90** |
| side_flips_speed_lt3_per_player_min | 14.48 | 13.75 | **14.12** |
| speed_oscillation_pct | 5.09 | 5.23 | **5.16** |
| turn_rate_mean_deg_per_s | 110.5 | 110.5 | **110.5** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.15 | 0.15 | **0.15** |
| any.depth_mean_m | 0.09 | 0.09 | **0.09** |
| any.events_per_min | 0.10 | 0.10 | **0.10** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.07 | 0.07 | **0.07** |
| any.ticks_per_min | 0.23 | 0.23 | **0.23** |
| correction_vel_corrected_p50_mps | 0.44 | 0.41 | **0.43** |
| correction_vel_corrected_p99_mps | 12.39 | 12.04 | **12.22** |
| correction_vel_corrected_pct | 0.11 | 0.10 | **0.10** |
| correction_vel_max_mps | 12.60 | 12.54 | **12.57** |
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
| opponent.ticks_per_min | 0.17 | 0.17 | **0.17** |
| teammate.depth_max_m | 0 | 0.15 | **0.07** |
| teammate.depth_mean_m | 0 | 0.15 | **0.07** |
| teammate.events_per_min | 0 | 0.07 | **0.03** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.07 | **0.03** |
| teammate.ticks_per_min | 0 | 0.07 | **0.03** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 5 | 5 | **5** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 14.67 | 14.67 | **14.67** |
| depth.mean_cm | 13.19 | 13.19 | **13.19** |
| depth.onset_closing_speed_mean_mps | 6.73 | 6.73 | **6.73** |
| depth.onset_closing_speed_shallow_mean_mps | 6.73 | 6.73 | **6.73** |
| depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.67 | 0.67 | **0.67** |
| depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 29.87 | 31.80 | **30.84** |
| dual_chaser_pct_of_loose | 19.08 | 19.81 | **19.44** |
| dual_chaser_ticks_per_min | 359.8 | 374.4 | **367.1** |
| engagers3_pct_of_carrier_ticks | 0 | 0.03 | **0.01** |
| engagers3_ticks_per_min | 0 | 0.23 | **0.12** |
| mark_steal_per_defender_min | 0.30 | 0.19 | **0.24** |
| max_simultaneous_chasers | 3.67 | 4 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 2.33 | 6.67 | **4.50** |
| headers_clear | 0.67 | 0.67 | **0.67** |
| headers_pass | 0.67 | 2.33 | **1.50** |
| headers_shot | 1 | 3.67 | **2.33** |
| jumps_gk | 9.67 | 1.33 | **5.50** |
| jumps_outfield | 11.67 | 12 | **11.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.06 | 15.67 | 31-46 |
| width_m | 16.89 | 16.08 | 35-48 |
| stretch_m | 9.41 | 8.22 | 7-16 |
| nearest_mate_mean_m | 10.70 | 9.66 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.09 | 4.34 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 legendary vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `23d9fa3b3911c0e3` | |
| 2 | `c6a7e59ba9cd0e82` | |
| 3 | `d1180aaab71e57c1` | |

Match meta (mean over seeds): goals_total = 8.67, open_play_minutes = 10.00, open_play_pct_of_ticks = 90.99, shots_total = 26.33, ticks_simulated = 39573.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 2 | **1.67** |
| goals | 6.33 | 2.33 | **4.33** |
| offsides | 0.33 | 1.33 | **0.83** |
| passes_completed_pct | 87.60 | 86.12 | **86.86** |
| possession_pct | 52.67 | 47.33 | **50** |
| shots | 15.67 | 10.67 | **13.17** |
| shots_on_target | 10.33 | 7 | **8.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 15.67 | 10.67 | **13.17** |
| goals_per_shot | 0.41 | 0.23 | **0.32** |
| mean_distance_m | 9.75 | 10.43 | **10.09** |
| outside_box_pct | 10.56 | 19.48 | **15.02** |
| penalties | 0 | 0 | **0** |
| per_10min | 15.66 | 10.66 | **13.16** |
| sot_pct | 65.83 | 64.75 | **65.29** |
| xg | 3.36 | 2.18 | **2.77** |
| xg_per_10min | 3.36 | 2.18 | **2.77** |
| xg_per_shot | 0.21 | 0.20 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 217.0 | 195.6 | **206.3** |
| clearances_per_10min | 1.33 | 2.33 | **1.83** |
| completion.ground_pct | 92.15 | 91.99 | **92.07** |
| completion.lofted_pct | 75 | 32.59 | **53.80** |
| completion.switch_pct | 71.67 | 41.67 | **56.67** |
| completion.through_pct | 80.64 | 81.94 | **81.29** |
| completion_pct | 87.32 | 85.60 | **86.46** |
| forward_share_pct | 49.31 | 50.64 | **49.98** |
| ground_share_pct | 61.79 | 55.17 | **58.48** |
| intercepted_pct | 8.68 | 11.31 | **9.99** |
| lofted_share_pct | 3.24 | 3.92 | **3.58** |
| mean_length_m | 12.14 | 12.31 | **12.22** |
| restart_passes_per_10min | 11.33 | 16.33 | **13.83** |
| switch_share_pct | 1.59 | 1.18 | **1.38** |
| through_share_pct | 34.96 | 40.91 | **37.94** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 20.66 | 18.00 | **19.33** |
| interceptions_per_10min | 22.00 | 18.66 | **20.33** |
| tackle_attempts_per_10min | 40.99 | 40.99 | **40.99** |
| tackle_success_pct | 70.08 | 64.44 | **67.26** |
| tackles_won_per_10min | 28.99 | 26.33 | **27.66** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.32 | **0.32** |
| closing_down_median_s | 0.12 | 0.06 | **0.09** |
| closing_down_unpressed_pct | 47.19 | 47.99 | **47.59** |
| pressure_share_pct | 32.65 | 31.61 | **32.13** |
| receptions_per_10min | 224.6 | 245.6 | **235.1** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 18.21 | 14.81 | **16.51** |
| goals_within_10s_per_10min | 2.67 | 1.67 | **2.17** |
| high_turnovers_won_per_10min | 13.66 | 13.33 | **13.50** |
| shot_pct_of_high_turnovers | 37.69 | 28.49 | **33.09** |
| shots_within_10s_per_10min | 5.33 | 3.67 | **4.50** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 2 | 1.33 | **1.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 2 | **1.67** |
| fouls.challenge_per_10min | 1.33 | 1.00 | **1.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.67 | **0.33** |
| fouls.impeding_per_10min | 0 | 0.33 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 2.00 | **1.67** |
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
| carrier_episodes_per_10min | 29.66 | 23.33 | **26.49** |
| controlled_player_episodes_per_10min | 87.32 | 89.98 | **88.65** |
| episodes_per_10min | 134.6 | 134.6 | **134.6** |
| initiated_per_10min | 69.99 | 64.65 | **67.32** |
| off_ball_episodes_per_10min | 81.65 | 81.65 | **81.65** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 28.79 | 30.56 | **29.67** |
| catches | 2.33 | 1.67 | **2** |
| claims_non_save | 1 | 1.67 | **1.33** |
| dive.count | 8.33 | 11 | **9.67** |
| dive.down_max_ticks | 42 | 34.67 | **38.33** |
| dive.down_mean_ticks | 18.44 | 23.11 | **20.77** |
| dive.duration_max_ticks | 58.67 | 56 | **57.33** |
| dive.duration_mean_ticks | 31.17 | 30.17 | **30.67** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 21.55 | 37.37 | **29.46** |
| dive.live_ball_down.airborne_ticks_per_10min | 95.97 | 124.6 | **110.3** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 116.3 | 134.0 | **125.1** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 17.66 | 29.66 | **23.66** |
| dive.live_ball_down_ticks | 134 | 163.7 | **148.8** |
| dive.live_ball_down_ticks_per_10min | 134.0 | 163.6 | **148.8** |
| dive.per_10min | 8.33 | 11.00 | **9.66** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 62.33 | 61.96 | **62.15** |
| excursion_mean_s | 0.40 | 0.38 | **0.39** |
| excursions_gt1s_per_10min | 0.33 | 0 | **0.17** |
| gathers | 3.33 | 3.33 | **3.33** |
| goals_conceded | 2.33 | 6.33 | **4.33** |
| goals_conceded_gk_gt3m_off_line | 1.67 | 5 | **3.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.67 | 1.86 | **1.76** |
| hands.hold_mean_s | 1.50 | 1.57 | **1.53** |
| hands.holds | 2.33 | 2 | **2.17** |
| line_dist_at_conceded_shot_mean_m | 2.23 | 4.07 | **3.15** |
| line_dist_max_m | 7.07 | 6.30 | **6.69** |
| line_dist_mean_m | 3.10 | 3.14 | **3.12** |
| parries | 3.67 | 3.33 | **3.50** |
| parry_central_rest_pct | 0 | 33.33 | **16.67** |
| pct_outside_6yd | 0.13 | 0.21 | **0.17** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0.33 | **0.33** |
| rush_count | 1.33 | 3 | **2.17** |
| rush_per_10min | 1.33 | 3.00 | **2.17** |
| saves | 6.67 | 5.33 | **6** |
| tips_over | 0.67 | 0.33 | **0.50** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.33 | 9.20 | **8.77** |
| attacking.anchor_dist_m.forward | 12.45 | 11.98 | **12.22** |
| attacking.anchor_dist_m.goalkeeper | 1.13 | 1.13 | **1.13** |
| attacking.anchor_dist_m.midfielder | 15.87 | 15.66 | **15.76** |
| attacking.anchor_dist_shape_m.defender | 5.35 | 5.67 | **5.51** |
| attacking.anchor_dist_shape_m.forward | 9.70 | 9.52 | **9.61** |
| attacking.anchor_dist_shape_m.midfielder | 11.15 | 10.46 | **10.80** |
| attacking.bbox_area_m2 | 332.5 | 325.8 | **329.2** |
| attacking.bbox_depth_m | 19.37 | 19.01 | **19.19** |
| attacking.bbox_width_m | 16.57 | 16.60 | **16.58** |
| attacking.length_m | 19.37 | 19.01 | **19.19** |
| attacking.nearest_mate_mean_m | 10.60 | 10.47 | **10.53** |
| attacking.nearest_mate_p10_m | 3.94 | 3.88 | **3.91** |
| attacking.pct_of_open_play | 52.51 | 47.49 | **50** |
| attacking.stretch_m | 9.40 | 9.30 | **9.35** |
| attacking.width_m | 16.57 | 16.60 | **16.58** |
| defending.anchor_dist_m.defender | 7.87 | 7.97 | **7.92** |
| defending.anchor_dist_m.forward | 15.70 | 14.15 | **14.92** |
| defending.anchor_dist_m.goalkeeper | 1.38 | 1.33 | **1.36** |
| defending.anchor_dist_m.midfielder | 13.95 | 14.54 | **14.24** |
| defending.anchor_dist_shape_m.defender | 8.17 | 7.73 | **7.95** |
| defending.anchor_dist_shape_m.forward | 10.05 | 9.31 | **9.68** |
| defending.anchor_dist_shape_m.midfielder | 9.08 | 9.87 | **9.48** |
| defending.bbox_area_m2 | 252.7 | 258.2 | **255.4** |
| defending.bbox_depth_m | 15.16 | 15.65 | **15.40** |
| defending.bbox_width_m | 15.73 | 15.92 | **15.82** |
| defending.length_m | 15.16 | 15.65 | **15.40** |
| defending.line_x_std_m | 4.45 | 4.50 | **4.47** |
| defending.line_x_variance_m2 | 30.45 | 30.56 | **30.50** |
| defending.nearest_mate_mean_m | 9.16 | 9.57 | **9.37** |
| defending.nearest_mate_p10_m | 3.00 | 4.03 | **3.52** |
| defending.pct_of_open_play | 47.49 | 52.51 | **50** |
| defending.pct_outfield_behind_ball | 64.32 | 65.90 | **65.11** |
| defending.stretch_m | 8.03 | 8.16 | **8.10** |
| defending.swarm2_pct | 3.72 | 2.79 | **3.25** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.73 | 15.92 | **15.82** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 40.66 | 43.99 | **42.33** |
| counterpress_pct | 63.75 | 48.89 | **56.32** |
| forward_recovery_speed_mps_0_5s | 6.19 | 6.04 | **6.11** |
| forward_sprint_share_0_5s | 55.14 | 51.01 | **53.07** |
| forward_sprint_share_0_5s_7mps | 43.38 | 40.02 | **41.70** |
| forwards_staying_high_mean | 0.72 | 0.82 | **0.77** |
| in_shape_at_turnover_pct | 46.14 | 46.93 | **46.53** |
| mid_recovery_speed_mps_0_5s | 6.07 | 6.07 | **6.07** |
| mid_sprint_share_0_5s | 53.03 | 52.40 | **52.71** |
| mid_sprint_share_0_5s_7mps | 41.86 | 42.31 | **42.09** |
| outfield_stamina_end_permille | 966.8 | 976.9 | **971.9** |
| pct_outfield_behind_ball_at_3s | 63.13 | 64.09 | **63.61** |
| pct_outfield_behind_ball_at_6s | 62.73 | 64.26 | **63.50** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 17.83 | 15.97 | **16.90** |
| time_to_shape_s | 0.66 | 0.72 | **0.69** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 25.33 | 29.97 | **27.65** |
| time_to_shape_static_s | 0.68 | 0.64 | **0.66** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 23.13 | 20.76 | **21.95** |
| cluster_pct | 4.01 | 4.38 | **4.19** |
| depth_m | 19.52 | 19.20 | **19.36** |
| forward_options_mean | 0.25 | 0.22 | **0.24** |
| nearest_option_dist_m | 12.56 | 12.40 | **12.48** |
| open_options_mean | 1.24 | 1.23 | **1.23** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 65.42 | 62.98 | **64.20** |
| passes_completed_tracked | 184.3 | 165.3 | **174.8** |
| release_pass_completed_pct | 55.88 | 53.67 | **54.78** |
| releases_per_10min | 37.33 | 34.66 | **35.99** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 5.67 | 6.66 | **6.17** |
| ticks_with_le1_option_pct | 57.23 | 57.64 | **57.44** |
| width_m | 16.67 | 16.49 | **16.58** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.46 | 13.39 | **13.42** |
| accel_gt10_pct | 50.92 | 50.25 | **50.58** |
| accel_mean_mps2 | 13.34 | 13.27 | **13.30** |
| class_time_pct.0 | 13.18 | 12.36 | **12.77** |
| class_time_pct.1 | 9.43 | 9.21 | **9.32** |
| class_time_pct.2 | 59.75 | 59.73 | **59.74** |
| class_time_pct.3 | 17.63 | 18.70 | **18.17** |
| dspeed_max_mps_per_tick | 6.45 | 7.02 | **6.74** |
| heading_change_p95_deg_per_tick_gt3mps | 4.72 | 4.63 | **4.67** |
| heading_change_pct.0_10 | 97.86 | 97.77 | **97.82** |
| heading_change_pct.10_45 | 2.13 | 2.22 | **2.17** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 16.18 | 15.54 | **15.86** |
| lateral_accel_mean_mps2 | 8.94 | 8.80 | **8.87** |
| reversals_per_player_min | 0 | 0.02 | **0.01** |
| side_flips_by_class.0_per_player_min | 109.4 | 121.7 | **115.6** |
| side_flips_by_class.0_share_pct | 40.22 | 41.31 | **40.76** |
| side_flips_by_class.1_per_player_min | 35.87 | 34.10 | **34.98** |
| side_flips_by_class.1_share_pct | 9.37 | 8.67 | **9.02** |
| side_flips_by_class.2_per_player_min | 24.45 | 24.26 | **24.36** |
| side_flips_by_class.2_share_pct | 40.80 | 39.85 | **40.32** |
| side_flips_by_class.3_per_player_min | 19.57 | 19.76 | **19.66** |
| side_flips_by_class.3_share_pct | 9.62 | 10.17 | **9.90** |
| side_flips_cause.desired_per_player_min | 16.28 | 16.00 | **16.14** |
| side_flips_cause.filter_per_player_min | 15.60 | 16.11 | **15.86** |
| side_flips_cause.limiter_per_player_min | 1.61 | 1.63 | **1.62** |
| side_flips_cause.sampler_per_player_min | 2.38 | 2.63 | **2.51** |
| side_flips_per_player_min | 35.87 | 36.37 | **36.12** |
| side_flips_schmitt_per_player_min | 47.97 | 47.34 | **47.65** |
| side_flips_speed_ge3_per_player_min | 45.96 | 46.32 | **46.14** |
| side_flips_speed_lt3_per_player_min | 14.74 | 15.52 | **15.13** |
| speed_oscillation_pct | 5.22 | 5.35 | **5.28** |
| turn_rate_mean_deg_per_s | 115.4 | 114.3 | **114.9** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.05 | 0.05 | **0.05** |
| any.events_per_min | 0.03 | 0.03 | **0.03** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.07 | 0.07 | **0.07** |
| any.ticks_per_min | 0.07 | 0.07 | **0.07** |
| correction_vel_corrected_p50_mps | 0.35 | 0.37 | **0.36** |
| correction_vel_corrected_p99_mps | 12.83 | 12.44 | **12.64** |
| correction_vel_corrected_pct | 0.12 | 0.12 | **0.12** |
| correction_vel_max_mps | 13.98 | 13.75 | **13.87** |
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
| teammate.depth_mean_m | 0 | 0.05 | **0.02** |
| teammate.events_per_min | 0 | 0.03 | **0.02** |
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
| depth.mean_cm | 14.31 | 14.31 | **14.31** |
| depth.restart_onset_episodes_per_10min | 0.33 | 0.33 | **0.33** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 32.39 | 31.80 | **32.09** |
| dual_chaser_pct_of_loose | 22.03 | 18.44 | **20.24** |
| dual_chaser_ticks_per_min | 435.7 | 364.6 | **400.2** |
| engagers3_pct_of_carrier_ticks | 0.26 | 0.08 | **0.17** |
| engagers3_ticks_per_min | 2.10 | 0.63 | **1.37** |
| mark_steal_per_defender_min | 0.19 | 0.11 | **0.15** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 6.67 | 4.33 | **5.50** |
| headers_clear | 1.33 | 0.33 | **0.83** |
| headers_pass | 2 | 2 | **2** |
| headers_shot | 3.33 | 2 | **2.67** |
| jumps_gk | 6 | 5 | **5.50** |
| jumps_outfield | 12 | 10.33 | **11.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.19 | 15.40 | 31-46 |
| width_m | 16.58 | 15.82 | 35-48 |
| stretch_m | 9.35 | 8.10 | 7-16 |
| nearest_mate_mean_m | 10.53 | 9.37 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.91 | 3.52 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 world_class vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `560bd5af76f5ae51` | |
| 2 | `931ab42a1276784e` | |
| 3 | `dd0f87e16f260fbf` | |

Match meta (mean over seeds): goals_total = 7.67, open_play_minutes = 10.01, open_play_pct_of_ticks = 91.70, shots_total = 21.67, ticks_simulated = 39333.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 2.67 | **1.83** |
| goals | 4 | 3.67 | **3.83** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 88.42 | 84.43 | **86.43** |
| possession_pct | 51.09 | 48.91 | **50** |
| shots | 11.67 | 10 | **10.83** |
| shots_on_target | 7.33 | 7 | **7.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 11.67 | 10 | **10.83** |
| goals_per_shot | 0.31 | 0.39 | **0.35** |
| mean_distance_m | 10.37 | 9.30 | **9.83** |
| outside_box_pct | 14.65 | 15.28 | **14.96** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 11.65 | 9.99 | **10.82** |
| sot_pct | 62.77 | 71.67 | **67.22** |
| xg | 2.35 | 2.52 | **2.43** |
| xg_per_10min | 2.35 | 2.51 | **2.43** |
| xg_per_shot | 0.20 | 0.26 | **0.23** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 210.1 | 204.8 | **207.4** |
| clearances_per_10min | 3.33 | 3.00 | **3.16** |
| completion.ground_pct | 92.06 | 90.81 | **91.43** |
| completion.lofted_pct | 60 | 37.03 | **48.51** |
| completion.switch_pct | 60 | 22.22 | **41.11** |
| completion.through_pct | 85.98 | 81.37 | **83.68** |
| completion_pct | 88.68 | 84.67 | **86.67** |
| forward_share_pct | 49.29 | 48.23 | **48.76** |
| ground_share_pct | 56.64 | 58.31 | **57.48** |
| intercepted_pct | 8.98 | 10.59 | **9.78** |
| lofted_share_pct | 2.41 | 5.05 | **3.73** |
| mean_length_m | 12.26 | 12.04 | **12.15** |
| restart_passes_per_10min | 15.32 | 12.65 | **13.99** |
| switch_share_pct | 1.72 | 1.29 | **1.51** |
| through_share_pct | 40.95 | 36.64 | **38.79** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 20.31 | 15.98 | **18.15** |
| interceptions_per_10min | 21.31 | 18.98 | **20.14** |
| tackle_attempts_per_10min | 35.96 | 44.29 | **40.12** |
| tackle_success_pct | 62.69 | 65.95 | **64.32** |
| tackles_won_per_10min | 22.31 | 29.30 | **25.81** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.29 | 0.27 | **0.28** |
| closing_down_median_s | 0.05 | 0.07 | **0.06** |
| closing_down_unpressed_pct | 45.99 | 46.58 | **46.28** |
| pressure_share_pct | 34.39 | 34.23 | **34.31** |
| receptions_per_10min | 231.4 | 245.1 | **238.2** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 14.88 | 6.67 | **10.77** |
| goals_within_10s_per_10min | 1.33 | 0.67 | **1.00** |
| high_turnovers_won_per_10min | 13.98 | 10.32 | **12.15** |
| shot_pct_of_high_turnovers | 33.69 | 22.42 | **28.06** |
| shots_within_10s_per_10min | 4.33 | 2.33 | **3.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.33 | 1 | **1.17** |
| blue_cards | 0 | 0.67 | **0.33** |
| fouls | 1 | 2.67 | **1.83** |
| fouls.challenge_per_10min | 1.00 | 2.00 | **1.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.67 | **0.33** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.00 | 2.66 | **1.83** |
| fouls_per_yellow | 2 | NaN | **2** |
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
| carrier_episodes_per_10min | 25.97 | 23.97 | **24.97** |
| controlled_player_episodes_per_10min | 94.57 | 97.56 | **96.06** |
| episodes_per_10min | 146.5 | 146.5 | **146.5** |
| initiated_per_10min | 62.60 | 83.91 | **73.26** |
| off_ball_episodes_per_10min | 96.57 | 96.57 | **96.57** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 52.38 | 52.78 | **52.58** |
| catches | 2.67 | 1.67 | **2.17** |
| claims_non_save | 0.33 | 0.67 | **0.50** |
| dive.count | 7 | 7 | **7** |
| dive.down_max_ticks | 37 | 31.67 | **34.33** |
| dive.down_mean_ticks | 18.86 | 16.67 | **17.76** |
| dive.duration_max_ticks | 50.33 | 37.33 | **43.83** |
| dive.duration_mean_ticks | 27.70 | 23.81 | **25.75** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 25.56 | 23.81 | **24.68** |
| dive.live_ball_down.airborne_ticks_per_10min | 54.61 | 60.60 | **57.61** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 61.27 | 75.26 | **68.26** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 5.66 | 11.65 | **8.66** |
| dive.live_ball_down_ticks | 67 | 87 | **77** |
| dive.live_ball_down_ticks_per_10min | 66.93 | 86.91 | **76.92** |
| dive.per_10min | 6.99 | 6.99 | **6.99** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 60.79 | 51.14 | **55.97** |
| excursion_mean_s | 0.46 | 0.15 | **0.31** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 3 | 2.33 | **2.67** |
| goals_conceded | 3.67 | 4 | **3.83** |
| goals_conceded_gk_gt3m_off_line | 2.67 | 2 | **2.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.79 | 1.62 | **1.70** |
| hands.hold_mean_s | 1.37 | 1.34 | **1.35** |
| hands.holds | 3 | 2 | **2.50** |
| line_dist_at_conceded_shot_mean_m | 4.14 | 3.81 | **3.98** |
| line_dist_max_m | 6.17 | 5.53 | **5.85** |
| line_dist_mean_m | 3.10 | 3.11 | **3.10** |
| parries | 2 | 2 | **2** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.18 | 0.06 | **0.12** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0.33 | **0.33** |
| rush_count | 3 | 1 | **2** |
| rush_per_10min | 3.00 | 1.00 | **2.00** |
| saves | 5 | 4 | **4.50** |
| tips_over | 0.33 | 0.33 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.35 | 8.91 | **9.13** |
| attacking.anchor_dist_m.forward | 12.49 | 13.42 | **12.96** |
| attacking.anchor_dist_m.goalkeeper | 1.13 | 1.13 | **1.13** |
| attacking.anchor_dist_m.midfielder | 15.73 | 15.46 | **15.60** |
| attacking.anchor_dist_shape_m.defender | 5.99 | 5.84 | **5.91** |
| attacking.anchor_dist_shape_m.forward | 10.21 | 10.22 | **10.22** |
| attacking.anchor_dist_shape_m.midfielder | 10.83 | 10.39 | **10.61** |
| attacking.bbox_area_m2 | 310.1 | 302.2 | **306.1** |
| attacking.bbox_depth_m | 18.76 | 18.66 | **18.71** |
| attacking.bbox_width_m | 16.01 | 15.78 | **15.89** |
| attacking.length_m | 18.76 | 18.66 | **18.71** |
| attacking.nearest_mate_mean_m | 10.13 | 10.31 | **10.22** |
| attacking.nearest_mate_p10_m | 3.63 | 3.69 | **3.66** |
| attacking.pct_of_open_play | 50.24 | 49.76 | **50** |
| attacking.stretch_m | 9.14 | 9.13 | **9.13** |
| attacking.width_m | 16.01 | 15.78 | **15.89** |
| defending.anchor_dist_m.defender | 7.85 | 8.06 | **7.96** |
| defending.anchor_dist_m.forward | 14.87 | 16.44 | **15.66** |
| defending.anchor_dist_m.goalkeeper | 1.39 | 1.39 | **1.39** |
| defending.anchor_dist_m.midfielder | 14.10 | 14.35 | **14.22** |
| defending.anchor_dist_shape_m.defender | 7.85 | 8.54 | **8.19** |
| defending.anchor_dist_shape_m.forward | 9.92 | 10.58 | **10.25** |
| defending.anchor_dist_shape_m.midfielder | 9.34 | 9.71 | **9.52** |
| defending.bbox_area_m2 | 255.1 | 232.8 | **244.0** |
| defending.bbox_depth_m | 15.46 | 14.58 | **15.02** |
| defending.bbox_width_m | 15.89 | 15.40 | **15.64** |
| defending.length_m | 15.46 | 14.58 | **15.02** |
| defending.line_x_std_m | 4.51 | 4.61 | **4.56** |
| defending.line_x_variance_m2 | 31.09 | 32.03 | **31.56** |
| defending.nearest_mate_mean_m | 9.38 | 9.03 | **9.21** |
| defending.nearest_mate_p10_m | 3.82 | 3.05 | **3.43** |
| defending.pct_of_open_play | 49.76 | 50.24 | **50** |
| defending.pct_outfield_behind_ball | 65.36 | 65.06 | **65.21** |
| defending.stretch_m | 8.12 | 7.88 | **8.00** |
| defending.swarm2_pct | 3.40 | 3.48 | **3.44** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.89 | 15.40 | **15.64** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 43.95 | 40.29 | **42.12** |
| counterpress_pct | 51.88 | 50.70 | **51.29** |
| forward_recovery_speed_mps_0_5s | 5.97 | 6.18 | **6.07** |
| forward_sprint_share_0_5s | 49.42 | 54.74 | **52.08** |
| forward_sprint_share_0_5s_7mps | 38.83 | 41.88 | **40.36** |
| forwards_staying_high_mean | 0.81 | 0.75 | **0.78** |
| in_shape_at_turnover_pct | 38.22 | 44.34 | **41.28** |
| mid_recovery_speed_mps_0_5s | 6.22 | 6.09 | **6.15** |
| mid_sprint_share_0_5s | 56.23 | 52.80 | **54.51** |
| mid_sprint_share_0_5s_7mps | 45.13 | 41.80 | **43.46** |
| outfield_stamina_end_permille | 991.1 | 974 | **982.5** |
| pct_outfield_behind_ball_at_3s | 67.61 | 61.54 | **64.58** |
| pct_outfield_behind_ball_at_6s | 66.08 | 62.52 | **64.30** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 15.15 | 18.32 | **16.73** |
| time_to_shape_s | 0.86 | 0.85 | **0.86** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 28.12 | 30.83 | **29.47** |
| time_to_shape_static_s | 1.01 | 0.89 | **0.95** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.05 | 21.25 | **21.65** |
| cluster_pct | 5.93 | 5.39 | **5.66** |
| depth_m | 19.05 | 18.93 | **18.99** |
| forward_options_mean | 0.20 | 0.20 | **0.20** |
| nearest_option_dist_m | 12.78 | 12.52 | **12.65** |
| open_options_mean | 1.14 | 1.16 | **1.15** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 59.77 | 61.46 | **60.62** |
| passes_completed_tracked | 184 | 173 | **178.5** |
| release_pass_completed_pct | 67.51 | 66.51 | **67.01** |
| releases_per_10min | 37.96 | 35.96 | **36.96** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 5.66 | 6.66 | **6.16** |
| ticks_with_le1_option_pct | 62.23 | 60.76 | **61.49** |
| width_m | 16.05 | 15.33 | **15.69** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.27 | 13.69 | **13.48** |
| accel_gt10_pct | 50.19 | 51.50 | **50.84** |
| accel_mean_mps2 | 13.15 | 13.58 | **13.37** |
| class_time_pct.0 | 12.96 | 12.78 | **12.87** |
| class_time_pct.1 | 8.61 | 10.43 | **9.52** |
| class_time_pct.2 | 60.36 | 59.49 | **59.93** |
| class_time_pct.3 | 18.06 | 17.30 | **17.68** |
| dspeed_max_mps_per_tick | 6.17 | 6.62 | **6.40** |
| heading_change_p95_deg_per_tick_gt3mps | 4.68 | 4.75 | **4.72** |
| heading_change_pct.0_10 | 97.82 | 97.77 | **97.80** |
| heading_change_pct.10_45 | 2.17 | 2.21 | **2.19** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 16.45 | 16.39 | **16.42** |
| lateral_accel_mean_mps2 | 8.78 | 9.13 | **8.95** |
| reversals_per_player_min | 0 | 0.01 | **0.00** |
| side_flips_by_class.0_per_player_min | 119.8 | 117.9 | **118.9** |
| side_flips_by_class.0_share_pct | 41.14 | 40.14 | **40.64** |
| side_flips_by_class.1_per_player_min | 39.23 | 32.97 | **36.10** |
| side_flips_by_class.1_share_pct | 9.01 | 9.18 | **9.10** |
| side_flips_by_class.2_per_player_min | 24.79 | 25.60 | **25.19** |
| side_flips_by_class.2_share_pct | 39.51 | 40.54 | **40.03** |
| side_flips_by_class.3_per_player_min | 21.62 | 21.99 | **21.81** |
| side_flips_by_class.3_share_pct | 10.34 | 10.14 | **10.24** |
| side_flips_cause.desired_per_player_min | 17.21 | 16.38 | **16.79** |
| side_flips_cause.filter_per_player_min | 16.20 | 16.43 | **16.31** |
| side_flips_cause.limiter_per_player_min | 1.58 | 2.03 | **1.81** |
| side_flips_cause.sampler_per_player_min | 2.83 | 2.72 | **2.77** |
| side_flips_per_player_min | 37.81 | 37.55 | **37.68** |
| side_flips_schmitt_per_player_min | 48.73 | 48.45 | **48.59** |
| side_flips_speed_ge3_per_player_min | 48.10 | 47.46 | **47.78** |
| side_flips_speed_lt3_per_player_min | 16.43 | 16.35 | **16.39** |
| speed_oscillation_pct | 5.33 | 5.39 | **5.36** |
| turn_rate_mean_deg_per_s | 114.5 | 117.0 | **115.8** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.15 | 0.15 | **0.15** |
| any.depth_mean_m | 0.12 | 0.12 | **0.12** |
| any.events_per_min | 0.13 | 0.13 | **0.13** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.10 | 0.10 | **0.10** |
| any.ticks_per_min | 0.13 | 0.13 | **0.13** |
| correction_vel_corrected_p50_mps | 0.35 | 0.36 | **0.35** |
| correction_vel_corrected_p99_mps | 13.21 | 12.42 | **12.81** |
| correction_vel_corrected_pct | 0.12 | 0.12 | **0.12** |
| correction_vel_max_mps | 13.84 | 12.76 | **13.30** |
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
| opponent.ticks_per_min | 0.03 | 0.03 | **0.03** |
| teammate.depth_max_m | 0 | 0.15 | **0.07** |
| teammate.depth_mean_m | 0 | 0.15 | **0.07** |
| teammate.events_per_min | 0 | 0.10 | **0.05** |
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
| depth.mean_cm | 18.37 | 18.37 | **18.37** |
| depth.onset_closing_speed_mean_mps | 9.61 | 9.61 | **9.61** |
| depth.onset_closing_speed_shallow_mean_mps | 9.61 | 9.61 | **9.61** |
| depth.restart_onset_episodes_per_10min | 1.00 | 1.00 | **1.00** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1.00 | 1.00 | **1.00** |
| depth.ticks_gt5cm_per_10min | 1.00 | 1.00 | **1.00** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 32.02 | 31.42 | **31.72** |
| dual_chaser_pct_of_loose | 20.00 | 20.59 | **20.29** |
| dual_chaser_ticks_per_min | 400.4 | 411.5 | **405.9** |
| engagers3_pct_of_carrier_ticks | 0.19 | 0.06 | **0.12** |
| engagers3_ticks_per_min | 1.47 | 0.50 | **0.98** |
| mark_steal_per_defender_min | 0.12 | 0.16 | **0.14** |
| max_simultaneous_chasers | 4.33 | 4.33 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 3.67 | 3.33 | **3.50** |
| headers_clear | 1.33 | 0.67 | **1** |
| headers_pass | 1.67 | 1.33 | **1.50** |
| headers_shot | 0.67 | 1.33 | **1** |
| jumps_gk | 4 | 4.33 | **4.17** |
| jumps_outfield | 9.33 | 9.67 | **9.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 18.71 | 15.02 | 31-46 |
| width_m | 15.89 | 15.64 | 35-48 |
| stretch_m | 9.13 | 8.00 | 7-16 |
| nearest_mate_mean_m | 10.22 | 9.21 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.66 | 3.43 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 legendary vs amateur (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `ad2ede91c228cca6` | |
| 2 | `e275362dfbf56e19` | |
| 3 | `08fccdbc4933833a` | |

Match meta (mean over seeds): goals_total = 10, open_play_minutes = 10.01, open_play_pct_of_ticks = 89.53, shots_total = 32, ticks_simulated = 40254.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 2.67 | 1.33 | **2** |
| goals | 9.33 | 0.67 | **5** |
| offsides | 1 | 0 | **0.50** |
| passes_completed_pct | 85.82 | 88.42 | **87.12** |
| possession_pct | 56.68 | 43.32 | **50** |
| shots | 23.33 | 8.67 | **16** |
| shots_on_target | 14 | 2.67 | **8.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 23.33 | 8.67 | **16** |
| goals_per_shot | 0.39 | 0.08 | **0.24** |
| mean_distance_m | 9.31 | 12.57 | **10.94** |
| outside_box_pct | 10.55 | 62.70 | **36.62** |
| penalties | 0 | 0 | **0** |
| per_10min | 23.32 | 8.66 | **15.99** |
| sot_pct | 59.34 | 29.95 | **44.64** |
| xg | 5.53 | 1.60 | **3.56** |
| xg_per_10min | 5.52 | 1.60 | **3.56** |
| xg_per_shot | 0.24 | 0.19 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 218.5 | 120.3 | **169.4** |
| clearances_per_10min | 3.66 | 2.00 | **2.83** |
| completion.ground_pct | 89.99 | 85.87 | **87.93** |
| completion.lofted_pct | 59.43 | 41.67 | **50.55** |
| completion.switch_pct | 58.33 | 0 | **29.17** |
| completion.through_pct | 82.24 | 82.64 | **82.44** |
| completion_pct | 86.10 | 84.40 | **85.25** |
| forward_share_pct | 46.37 | 60.47 | **53.42** |
| ground_share_pct | 63.20 | 70.91 | **67.05** |
| intercepted_pct | 8.17 | 15.05 | **11.61** |
| lofted_share_pct | 4.61 | 1.41 | **3.01** |
| mean_length_m | 12.29 | 11.79 | **12.04** |
| restart_passes_per_10min | 11.66 | 23.32 | **17.49** |
| switch_share_pct | 1.55 | 0.55 | **1.05** |
| through_share_pct | 32.19 | 27.68 | **29.93** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 13.66 | 17.32 | **15.49** |
| interceptions_per_10min | 17.99 | 17.99 | **17.99** |
| tackle_attempts_per_10min | 44.31 | 10.33 | **27.32** |
| tackle_success_pct | 74.37 | 87.78 | **81.07** |
| tackles_won_per_10min | 32.98 | 8.99 | **20.99** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.36 | 0.29 | **0.33** |
| closing_down_median_s | 0.17 | 0.02 | **0.09** |
| closing_down_unpressed_pct | 39.75 | 47.75 | **43.75** |
| pressure_share_pct | 33.97 | 36.66 | **35.32** |
| receptions_per_10min | 154.9 | 245.2 | **200.0** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 19.17 | 0 | **9.58** |
| goals_within_10s_per_10min | 3.66 | 0 | **1.83** |
| high_turnovers_won_per_10min | 19.66 | 7.33 | **13.49** |
| shot_pct_of_high_turnovers | 42.22 | 18.24 | **30.23** |
| shots_within_10s_per_10min | 8.66 | 1.33 | **5.00** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 2 | **1.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 2.67 | 1.33 | **2** |
| fouls.challenge_per_10min | 2.67 | 0.67 | **1.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.33 | **0.17** |
| fouls.impeding_per_10min | 0 | 0.33 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 2.67 | 1.33 | **2.00** |
| fouls_per_yellow | 6 | 1 | **3.50** |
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
| carrier_episodes_per_10min | 20.32 | 22.65 | **21.49** |
| controlled_player_episodes_per_10min | 85.28 | 88.95 | **87.11** |
| episodes_per_10min | 126.6 | 126.6 | **126.6** |
| initiated_per_10min | 67.29 | 59.30 | **63.29** |
| off_ball_episodes_per_10min | 83.61 | 83.61 | **83.61** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 35 | 46.03 | **40.52** |
| catches | 0.67 | 3 | **1.83** |
| claims_non_save | 0 | 1.33 | **0.67** |
| dive.count | 2 | 14.33 | **8.17** |
| dive.down_max_ticks | 12 | 50.67 | **31.33** |
| dive.down_mean_ticks | 12.90 | 23.39 | **18.15** |
| dive.duration_max_ticks | 23 | 75.67 | **49.33** |
| dive.duration_mean_ticks | 28.60 | 33.54 | **31.07** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 6.67 | 26.70 | **16.68** |
| dive.live_ball_down.airborne_ticks_per_10min | 21.66 | 145.9 | **83.79** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 22.66 | 164.9 | **93.79** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 5 | 27.00 | **16.00** |
| dive.live_ball_down_ticks | 27.67 | 192 | **109.8** |
| dive.live_ball_down_ticks_per_10min | 27.66 | 191.9 | **109.8** |
| dive.per_10min | 2.00 | 14.32 | **8.16** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 59.80 | 67.01 | **63.41** |
| excursion_mean_s | 0 | 0.33 | **0.17** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 0.67 | 4.33 | **2.50** |
| goals_conceded | 0.67 | 9.33 | **5** |
| goals_conceded_gk_gt3m_off_line | 0 | 5.67 | **2.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.01 | 1.84 | **1.43** |
| hands.hold_mean_s | 1.51 | 1.64 | **1.57** |
| hands.holds | 0.67 | 3.33 | **2** |
| line_dist_at_conceded_shot_mean_m | 0.93 | 3.29 | **2.11** |
| line_dist_max_m | 4.75 | 5.56 | **5.16** |
| line_dist_mean_m | 3.11 | 3.01 | **3.06** |
| parries | 1.67 | 2.67 | **2.17** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0 | 0.06 | **0.03** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0 | 0.67 | **0.33** |
| rush_per_10min | 0 | 0.67 | **0.33** |
| saves | 2.33 | 6.67 | **4.50** |
| tips_over | 0 | 1 | **0.50** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.59 | 9.03 | **9.31** |
| attacking.anchor_dist_m.forward | 11.62 | 15.21 | **13.41** |
| attacking.anchor_dist_m.goalkeeper | 1.11 | 1.22 | **1.16** |
| attacking.anchor_dist_m.midfielder | 15.15 | 16.27 | **15.71** |
| attacking.anchor_dist_shape_m.defender | 5.32 | 6.59 | **5.95** |
| attacking.anchor_dist_shape_m.forward | 9.30 | 10.35 | **9.82** |
| attacking.anchor_dist_shape_m.midfielder | 8.82 | 11.62 | **10.22** |
| attacking.bbox_area_m2 | 361.3 | 288.7 | **325.0** |
| attacking.bbox_depth_m | 20.46 | 17.30 | **18.88** |
| attacking.bbox_width_m | 17.34 | 16.19 | **16.76** |
| attacking.length_m | 20.46 | 17.30 | **18.88** |
| attacking.nearest_mate_mean_m | 11.05 | 9.84 | **10.45** |
| attacking.nearest_mate_p10_m | 3.92 | 3.87 | **3.89** |
| attacking.pct_of_open_play | 55.85 | 44.15 | **50** |
| attacking.stretch_m | 9.90 | 8.76 | **9.33** |
| attacking.width_m | 17.34 | 16.19 | **16.76** |
| defending.anchor_dist_m.defender | 8.58 | 8.54 | **8.56** |
| defending.anchor_dist_m.forward | 13.80 | 16.56 | **15.18** |
| defending.anchor_dist_m.goalkeeper | 1.27 | 1.39 | **1.33** |
| defending.anchor_dist_m.midfielder | 13.29 | 15.15 | **14.22** |
| defending.anchor_dist_shape_m.defender | 7.51 | 8.41 | **7.96** |
| defending.anchor_dist_shape_m.forward | 9.60 | 9.70 | **9.65** |
| defending.anchor_dist_shape_m.midfielder | 7.94 | 9.72 | **8.83** |
| defending.bbox_area_m2 | 327.3 | 230.0 | **278.7** |
| defending.bbox_depth_m | 17.79 | 14.07 | **15.93** |
| defending.bbox_width_m | 17.61 | 16.04 | **16.82** |
| defending.length_m | 17.79 | 14.07 | **15.93** |
| defending.line_x_std_m | 5.55 | 3.88 | **4.72** |
| defending.line_x_variance_m2 | 45.14 | 22.11 | **33.62** |
| defending.nearest_mate_mean_m | 10.52 | 9.19 | **9.85** |
| defending.nearest_mate_p10_m | 3.73 | 4.50 | **4.12** |
| defending.pct_of_open_play | 44.15 | 55.85 | **50** |
| defending.pct_outfield_behind_ball | 67.19 | 64.06 | **65.63** |
| defending.stretch_m | 9.23 | 7.73 | **8.48** |
| defending.swarm2_pct | 3.02 | 0.30 | **1.66** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 17.61 | 16.04 | **16.82** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 26.32 | 45.64 | **35.98** |
| counterpress_pct | 71.93 | 33.64 | **52.79** |
| forward_recovery_speed_mps_0_5s | 6.53 | 5.44 | **5.99** |
| forward_sprint_share_0_5s | 60.37 | 41.85 | **51.11** |
| forward_sprint_share_0_5s_7mps | 48.80 | 31.02 | **39.91** |
| forwards_staying_high_mean | 0.90 | 0.80 | **0.85** |
| in_shape_at_turnover_pct | 52.81 | 42.85 | **47.83** |
| mid_recovery_speed_mps_0_5s | 6.29 | 5.68 | **5.98** |
| mid_sprint_share_0_5s | 57.02 | 46.18 | **51.60** |
| mid_sprint_share_0_5s_7mps | 47.81 | 35.33 | **41.57** |
| outfield_stamina_end_permille | 938.8 | 990.7 | **964.7** |
| pct_outfield_behind_ball_at_3s | 57.62 | 66.13 | **61.87** |
| pct_outfield_behind_ball_at_6s | 55.44 | 59.01 | **57.22** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 15.33 | 13.07 | **14.20** |
| time_to_shape_s | 0.95 | 0.64 | **0.79** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 24.87 | 27.75 | **26.31** |
| time_to_shape_static_s | 0.81 | 0.79 | **0.80** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 25.47 | 18.49 | **21.98** |
| cluster_pct | 2.57 | 3.87 | **3.22** |
| depth_m | 20.65 | 17.93 | **19.29** |
| forward_options_mean | 0.21 | 0.19 | **0.20** |
| nearest_option_dist_m | 13.03 | 12.14 | **12.58** |
| open_options_mean | 1.17 | 1.18 | **1.17** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 67.42 | 60.47 | **63.94** |
| passes_completed_tracked | 185 | 98.33 | **141.7** |
| release_pass_completed_pct | 63.03 | 65.93 | **64.48** |
| releases_per_10min | 39.64 | 7.66 | **23.65** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 7.33 | 3.00 | **5.16** |
| ticks_with_le1_option_pct | 60.72 | 59.27 | **60.00** |
| width_m | 17.10 | 16.12 | **16.61** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.55 | 12.89 | **12.72** |
| accel_gt10_pct | 47.21 | 47.89 | **47.55** |
| accel_mean_mps2 | 12.50 | 12.74 | **12.62** |
| class_time_pct.0 | 13.22 | 11.39 | **12.31** |
| class_time_pct.1 | 7.82 | 9.12 | **8.47** |
| class_time_pct.2 | 61.78 | 60.46 | **61.12** |
| class_time_pct.3 | 17.18 | 19.03 | **18.10** |
| dspeed_max_mps_per_tick | 6.65 | 6.67 | **6.66** |
| heading_change_p95_deg_per_tick_gt3mps | 4.62 | 4.55 | **4.58** |
| heading_change_pct.0_10 | 98.05 | 97.90 | **97.98** |
| heading_change_pct.10_45 | 1.93 | 2.09 | **2.01** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 14.22 | 12.11 | **13.17** |
| lateral_accel_mean_mps2 | 8.55 | 8.02 | **8.28** |
| reversals_per_player_min | 0.01 | 0.02 | **0.02** |
| side_flips_by_class.0_per_player_min | 116.1 | 87.14 | **101.6** |
| side_flips_by_class.0_share_pct | 45.58 | 34.33 | **39.96** |
| side_flips_by_class.1_per_player_min | 31.67 | 28.43 | **30.05** |
| side_flips_by_class.1_share_pct | 7.29 | 8.97 | **8.13** |
| side_flips_by_class.2_per_player_min | 20.88 | 21.22 | **21.05** |
| side_flips_by_class.2_share_pct | 38.22 | 44.45 | **41.33** |
| side_flips_by_class.3_per_player_min | 17.48 | 18.58 | **18.03** |
| side_flips_by_class.3_share_pct | 8.91 | 12.25 | **10.58** |
| side_flips_cause.desired_per_player_min | 16.01 | 11.00 | **13.51** |
| side_flips_cause.filter_per_player_min | 14.27 | 14.21 | **14.24** |
| side_flips_cause.limiter_per_player_min | 1.53 | 1.72 | **1.63** |
| side_flips_cause.sampler_per_player_min | 1.91 | 1.95 | **1.93** |
| side_flips_per_player_min | 33.72 | 28.89 | **31.30** |
| side_flips_schmitt_per_player_min | 43.52 | 43.12 | **43.32** |
| side_flips_speed_ge3_per_player_min | 44.91 | 35.84 | **40.37** |
| side_flips_speed_lt3_per_player_min | 11.91 | 14.82 | **13.37** |
| speed_oscillation_pct | 4.86 | 5.27 | **5.06** |
| turn_rate_mean_deg_per_s | 108.5 | 108.6 | **108.6** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.15 | 0.15 | **0.15** |
| any.depth_mean_m | 0.11 | 0.11 | **0.11** |
| any.events_per_min | 0.10 | 0.10 | **0.10** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.10 | 0.10 | **0.10** |
| any.ticks_per_min | 0.13 | 0.13 | **0.13** |
| correction_vel_corrected_p50_mps | 0.33 | 0.35 | **0.34** |
| correction_vel_corrected_p99_mps | 12.74 | 13.05 | **12.89** |
| correction_vel_corrected_pct | 0.11 | 0.11 | **0.11** |
| correction_vel_max_mps | 13.52 | 13.44 | **13.48** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.06 | 0.06 | **0.06** |
| opponent.depth_max_m | 0 | 0 | **0** |
| opponent.depth_mean_m | 0 | 0 | **0** |
| opponent.events_per_min | 0 | 0 | **0** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0 | 0 | **0** |
| teammate.depth_max_m | 0.07 | 0.07 | **0.07** |
| teammate.depth_mean_m | 0.07 | 0.04 | **0.06** |
| teammate.events_per_min | 0.07 | 0.03 | **0.05** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.07 | 0.03 | **0.05** |
| teammate.ticks_per_min | 0.07 | 0.07 | **0.07** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 14.67 | 14.67 | **14.67** |
| depth.mean_cm | 16.67 | 16.67 | **16.67** |
| depth.restart_onset_episodes_per_10min | 1.00 | 1.00 | **1.00** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1.00 | 1.00 | **1.00** |
| depth.ticks_gt5cm_per_10min | 1.00 | 1.00 | **1.00** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 33.86 | 29.39 | **31.63** |
| dual_chaser_pct_of_loose | 16.95 | 19.06 | **18.00** |
| dual_chaser_ticks_per_min | 333.9 | 377.1 | **355.5** |
| engagers3_pct_of_carrier_ticks | 0 | 0.04 | **0.02** |
| engagers3_ticks_per_min | 0 | 0.30 | **0.15** |
| mark_steal_per_defender_min | 0.08 | 0.21 | **0.14** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 7 | 4.67 | **5.83** |
| headers_clear | 0 | 1.67 | **0.83** |
| headers_pass | 2.33 | 2.67 | **2.50** |
| headers_shot | 4.67 | 0.33 | **2.50** |
| jumps_gk | 2.33 | 8.33 | **5.33** |
| jumps_outfield | 11 | 11.67 | **11.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 18.88 | 15.93 | 31-46 |
| width_m | 16.76 | 16.82 | 35-48 |
| stretch_m | 9.33 | 8.48 | 7-16 |
| nearest_mate_mean_m | 10.45 | 9.85 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.89 | 4.12 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 amateur vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `83c54fdaaf698e1a` | |
| 2 | `704422181863265e` | |
| 3 | `327d38f11f39fcc9` | |

Match meta (mean over seeds): goals_total = 12, open_play_minutes = 10, open_play_pct_of_ticks = 88.69, shots_total = 30.33, ticks_simulated = 40596.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 3 | **1.67** |
| goals | 0.67 | 11.33 | **6** |
| offsides | 1 | 0.33 | **0.67** |
| passes_completed_pct | 89.78 | 86.49 | **88.14** |
| possession_pct | 47.33 | 52.67 | **50** |
| shots | 8 | 22.33 | **15.17** |
| shots_on_target | 2.67 | 15.67 | **9.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 8 | 22.33 | **15.17** |
| goals_per_shot | 0.07 | 0.51 | **0.29** |
| mean_distance_m | 11.77 | 9.22 | **10.49** |
| outside_box_pct | 61.39 | 10.47 | **35.93** |
| penalties | 0 | 0 | **0** |
| per_10min | 8 | 22.33 | **15.17** |
| sot_pct | 32.78 | 70.09 | **51.44** |
| xg | 1.55 | 5.48 | **3.52** |
| xg_per_10min | 1.55 | 5.48 | **3.52** |
| xg_per_shot | 0.19 | 0.25 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 134.3 | 213.3 | **173.8** |
| clearances_per_10min | 0.33 | 2.67 | **1.50** |
| completion.ground_pct | 84.94 | 92.79 | **88.87** |
| completion.lofted_pct | 41.67 | 57.53 | **49.60** |
| completion.switch_pct | 50 | 27.78 | **38.89** |
| completion.through_pct | 83.06 | 79.11 | **81.09** |
| completion_pct | 83.51 | 86.79 | **85.15** |
| forward_share_pct | 54.83 | 50.28 | **52.55** |
| ground_share_pct | 73.39 | 62.89 | **68.14** |
| intercepted_pct | 13.36 | 9.75 | **11.55** |
| lofted_share_pct | 2.76 | 4.36 | **3.56** |
| mean_length_m | 12.16 | 12.13 | **12.14** |
| restart_passes_per_10min | 21.67 | 8 | **14.83** |
| switch_share_pct | 1.22 | 1.74 | **1.48** |
| through_share_pct | 23.85 | 32.75 | **28.30** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 18 | 12.33 | **15.17** |
| interceptions_per_10min | 20.67 | 18 | **19.33** |
| tackle_attempts_per_10min | 7.33 | 39 | **23.17** |
| tackle_success_pct | 95.83 | 69.27 | **82.55** |
| tackles_won_per_10min | 7 | 27 | **17** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.36 | 0.42 | **0.39** |
| closing_down_median_s | 0.01 | 0.16 | **0.08** |
| closing_down_unpressed_pct | 53.30 | 36.10 | **44.70** |
| pressure_share_pct | 32.42 | 35.10 | **33.76** |
| receptions_per_10min | 237.3 | 163 | **200.2** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 18.86 | **9.43** |
| goals_within_10s_per_10min | 0 | 3 | **1.50** |
| high_turnovers_won_per_10min | 6.67 | 14.33 | **10.50** |
| shot_pct_of_high_turnovers | 30.95 | 42.54 | **36.75** |
| shots_within_10s_per_10min | 2.33 | 6.67 | **4.50** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.33 | 0 | **0.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.33 | 3 | **1.67** |
| fouls.challenge_per_10min | 0 | 2.67 | **1.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.33 | **0.17** |
| fouls.impeding_per_10min | 0.33 | 0 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 3 | **1.67** |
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
| carrier_episodes_per_10min | 23.33 | 16 | **19.67** |
| controlled_player_episodes_per_10min | 72.67 | 71.67 | **72.17** |
| episodes_per_10min | 102.3 | 102.3 | **102.3** |
| initiated_per_10min | 39 | 63.33 | **51.17** |
| off_ball_episodes_per_10min | 63 | 63 | **63** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 45.83 | 33.33 | **39.58** |
| catches | 2.67 | 0.33 | **1.50** |
| claims_non_save | 2 | 0.67 | **1.33** |
| dive.count | 13.67 | 2.33 | **8** |
| dive.down_max_ticks | 50 | 29.67 | **39.83** |
| dive.down_mean_ticks | 24.20 | 25.30 | **24.75** |
| dive.duration_max_ticks | 75 | 43.33 | **59.17** |
| dive.duration_mean_ticks | 30.77 | 35.10 | **32.94** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 39.60 | 6.67 | **23.13** |
| dive.live_ball_down.airborne_ticks_per_10min | 134.7 | 23.33 | **79** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 141.7 | 29 | **85.33** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 19.33 | 16 | **17.67** |
| dive.live_ball_down_ticks | 161 | 45 | **103** |
| dive.live_ball_down_ticks_per_10min | 161 | 45 | **103** |
| dive.per_10min | 13.67 | 2.33 | **8** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 63.88 | 70.40 | **67.14** |
| excursion_mean_s | 0.56 | 0.24 | **0.40** |
| excursions_gt1s_per_10min | 0.33 | 0 | **0.17** |
| gathers | 4.67 | 1 | **2.83** |
| goals_conceded | 11.33 | 0.67 | **6** |
| goals_conceded_gk_gt3m_off_line | 5.33 | 0.33 | **2.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.76 | 0.22 | **0.99** |
| hands.hold_mean_s | 1.19 | 0.33 | **0.76** |
| hands.holds | 3.33 | 0.67 | **2** |
| line_dist_at_conceded_shot_mean_m | 3.15 | 1.60 | **2.38** |
| line_dist_max_m | 7.28 | 5.46 | **6.37** |
| line_dist_mean_m | 3.06 | 3.13 | **3.10** |
| parries | 3 | 1.67 | **2.33** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.32 | 0.04 | **0.18** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 3.33 | 0.33 | **1.83** |
| rush_per_10min | 3.33 | 0.33 | **1.83** |
| saves | 6 | 2 | **4** |
| tips_over | 0.33 | 0 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.45 | 8.91 | **8.68** |
| attacking.anchor_dist_m.forward | 13.28 | 11.82 | **12.55** |
| attacking.anchor_dist_m.goalkeeper | 1.18 | 1.10 | **1.14** |
| attacking.anchor_dist_m.midfielder | 13.75 | 15.68 | **14.71** |
| attacking.anchor_dist_shape_m.defender | 5.60 | 5.10 | **5.35** |
| attacking.anchor_dist_shape_m.forward | 9.64 | 9.34 | **9.49** |
| attacking.anchor_dist_shape_m.midfielder | 8.67 | 9.76 | **9.22** |
| attacking.bbox_area_m2 | 317.6 | 362.9 | **340.2** |
| attacking.bbox_depth_m | 19.08 | 20.33 | **19.71** |
| attacking.bbox_width_m | 16.43 | 17.60 | **17.02** |
| attacking.length_m | 19.08 | 20.33 | **19.71** |
| attacking.nearest_mate_mean_m | 10.44 | 11.15 | **10.79** |
| attacking.nearest_mate_p10_m | 4.16 | 4.15 | **4.15** |
| attacking.pct_of_open_play | 47.68 | 52.32 | **50** |
| attacking.stretch_m | 9.26 | 9.92 | **9.59** |
| attacking.width_m | 16.43 | 17.60 | **17.02** |
| defending.anchor_dist_m.defender | 8.35 | 8.07 | **8.21** |
| defending.anchor_dist_m.forward | 15.35 | 14.53 | **14.94** |
| defending.anchor_dist_m.goalkeeper | 1.39 | 1.29 | **1.34** |
| defending.anchor_dist_m.midfielder | 12.76 | 13.69 | **13.22** |
| defending.anchor_dist_shape_m.defender | 8.06 | 7.62 | **7.84** |
| defending.anchor_dist_shape_m.forward | 9.16 | 9.59 | **9.38** |
| defending.anchor_dist_shape_m.midfielder | 6.64 | 8.67 | **7.66** |
| defending.bbox_area_m2 | 250.4 | 316.3 | **283.3** |
| defending.bbox_depth_m | 14.78 | 16.85 | **15.81** |
| defending.bbox_width_m | 16.53 | 17.52 | **17.02** |
| defending.length_m | 14.78 | 16.85 | **15.81** |
| defending.line_x_std_m | 3.98 | 5.32 | **4.65** |
| defending.line_x_variance_m2 | 23.12 | 41.31 | **32.21** |
| defending.nearest_mate_mean_m | 9.54 | 10.35 | **9.94** |
| defending.nearest_mate_p10_m | 4.66 | 3.20 | **3.93** |
| defending.pct_of_open_play | 52.32 | 47.68 | **50** |
| defending.pct_outfield_behind_ball | 61.94 | 65.50 | **63.72** |
| defending.stretch_m | 8.04 | 8.91 | **8.48** |
| defending.swarm2_pct | 0.07 | 4.54 | **2.31** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.53 | 17.52 | **17.02** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 43 | 26.67 | **34.83** |
| counterpress_pct | 34.05 | 50.08 | **42.07** |
| forward_recovery_speed_mps_0_5s | 5.51 | 6.41 | **5.96** |
| forward_sprint_share_0_5s | 42.93 | 56.84 | **49.88** |
| forward_sprint_share_0_5s_7mps | 30.31 | 47.41 | **38.86** |
| forwards_staying_high_mean | 0.90 | 0.64 | **0.77** |
| in_shape_at_turnover_pct | 43.15 | 38.03 | **40.59** |
| mid_recovery_speed_mps_0_5s | 5.87 | 6.34 | **6.11** |
| mid_sprint_share_0_5s | 49.33 | 57.20 | **53.26** |
| mid_sprint_share_0_5s_7mps | 38.17 | 47.70 | **42.94** |
| outfield_stamina_end_permille | 986.4 | 994.4 | **990.4** |
| pct_outfield_behind_ball_at_3s | 64.06 | 60.04 | **62.05** |
| pct_outfield_behind_ball_at_6s | 57.80 | 67.33 | **62.56** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 16.84 | 19.18 | **18.01** |
| time_to_shape_s | 0.78 | 1.11 | **0.95** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 27.74 | 33.02 | **30.38** |
| time_to_shape_static_s | 0.88 | 0.85 | **0.86** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.10 | 24.26 | **22.68** |
| cluster_pct | 3.29 | 3.08 | **3.18** |
| depth_m | 19.46 | 20.23 | **19.85** |
| forward_options_mean | 0.17 | 0.20 | **0.18** |
| nearest_option_dist_m | 12.47 | 12.68 | **12.57** |
| open_options_mean | 1.17 | 1.30 | **1.23** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 59.35 | 70.06 | **64.70** |
| passes_completed_tracked | 109 | 182.7 | **145.8** |
| release_pass_completed_pct | 44.88 | 64.05 | **54.46** |
| releases_per_10min | 7 | 39.67 | **23.33** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 4.67 | 7.33 | **6** |
| ticks_with_le1_option_pct | 60.71 | 53.10 | **56.91** |
| width_m | 16.31 | 17.48 | **16.89** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.40 | 12.42 | **12.41** |
| accel_gt10_pct | 46.38 | 46.32 | **46.35** |
| accel_mean_mps2 | 12.28 | 12.38 | **12.33** |
| class_time_pct.0 | 11.89 | 12.50 | **12.20** |
| class_time_pct.1 | 8.78 | 8.94 | **8.86** |
| class_time_pct.2 | 59.10 | 60.67 | **59.89** |
| class_time_pct.3 | 20.23 | 17.89 | **19.06** |
| dspeed_max_mps_per_tick | 6.49 | 6.36 | **6.43** |
| heading_change_p95_deg_per_tick_gt3mps | 4.48 | 4.56 | **4.52** |
| heading_change_pct.0_10 | 97.98 | 97.98 | **97.98** |
| heading_change_pct.10_45 | 2.01 | 2.01 | **2.01** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0 | **0.00** |
| heading_sign_flips_per_player_min | 11.72 | 14.25 | **12.99** |
| lateral_accel_mean_mps2 | 7.93 | 8.45 | **8.19** |
| reversals_per_player_min | 0.01 | 0 | **0.00** |
| side_flips_by_class.0_per_player_min | 84.53 | 110.8 | **97.67** |
| side_flips_by_class.0_share_pct | 35.69 | 43.39 | **39.54** |
| side_flips_by_class.1_per_player_min | 31.07 | 27.70 | **29.39** |
| side_flips_by_class.1_share_pct | 9.70 | 7.78 | **8.74** |
| side_flips_by_class.2_per_player_min | 20.13 | 20.85 | **20.49** |
| side_flips_by_class.2_share_pct | 42.25 | 39.69 | **40.97** |
| side_flips_by_class.3_per_player_min | 17.22 | 16.36 | **16.79** |
| side_flips_by_class.3_share_pct | 12.36 | 9.14 | **10.75** |
| side_flips_cause.desired_per_player_min | 11.73 | 15.16 | **13.44** |
| side_flips_cause.filter_per_player_min | 13.75 | 13.32 | **13.54** |
| side_flips_cause.limiter_per_player_min | 1.03 | 1.45 | **1.24** |
| side_flips_cause.sampler_per_player_min | 1.65 | 2.00 | **1.83** |
| side_flips_per_player_min | 28.16 | 31.94 | **30.05** |
| side_flips_schmitt_per_player_min | 42.17 | 42.61 | **42.39** |
| side_flips_speed_ge3_per_player_min | 35.92 | 41.99 | **38.95** |
| side_flips_speed_lt3_per_player_min | 13.15 | 12.46 | **12.81** |
| speed_oscillation_pct | 5.04 | 4.93 | **4.99** |
| turn_rate_mean_deg_per_s | 107.2 | 107.9 | **107.6** |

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
| correction_vel_corrected_p50_mps | 0.37 | 0.35 | **0.36** |
| correction_vel_corrected_p99_mps | 12.74 | 12.51 | **12.62** |
| correction_vel_corrected_pct | 0.09 | 0.10 | **0.10** |
| correction_vel_max_mps | 13.03 | 13.72 | **13.38** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.06 | 0.06 | **0.06** |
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
| cruise_over72_pct | 28.62 | 31.24 | **29.93** |
| dual_chaser_pct_of_loose | 17.52 | 17.18 | **17.35** |
| dual_chaser_ticks_per_min | 338.6 | 332.1 | **335.4** |
| engagers3_pct_of_carrier_ticks | 0 | 0.10 | **0.05** |
| engagers3_ticks_per_min | 0 | 0.77 | **0.38** |
| mark_steal_per_defender_min | 0.10 | 0.03 | **0.07** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 3.67 | 6.67 | **5.17** |
| headers_clear | 2 | 0 | **1** |
| headers_pass | 1.67 | 2.67 | **2.17** |
| headers_shot | 0 | 4 | **2** |
| jumps_gk | 6.33 | 2 | **4.17** |
| jumps_outfield | 8.67 | 11.33 | **10** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.71 | 15.81 | 31-46 |
| width_m | 17.02 | 17.02 | 35-48 |
| stretch_m | 9.59 | 8.48 | 7-16 |
| nearest_mate_mean_m | 10.79 | 9.94 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.15 | 3.93 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 11v11 semi_pro vs amateur (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty semi_pro --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `2ae5a857ec20c3ea` | |
| 2 | `f3c5ed8d24bd2e57` | |
| 3 | `ba7366c13c09912e` | |

Match meta (mean over seeds): goals_total = 3.33, open_play_minutes = 10.01, open_play_pct_of_ticks = 95.70, shots_total = 18.33, ticks_simulated = 37664.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 1 | **0.50** |
| goals | 2 | 1.33 | **1.67** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 79.43 | 83.47 | **81.45** |
| possession_pct | 50.77 | 49.23 | **50** |
| shots | 9.67 | 8.67 | **9.17** |
| shots_on_target | 2 | 4 | **3** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 9.67 | 8.67 | **9.17** |
| goals_per_shot | 0.25 | 0.20 | **0.22** |
| mean_distance_m | 14.44 | 13.10 | **13.77** |
| outside_box_pct | 8.62 | 6.39 | **7.51** |
| penalties | 0 | 0 | **0** |
| per_10min | 9.66 | 8.65 | **9.15** |
| sot_pct | 20.42 | 54.17 | **37.29** |
| xg | 1.38 | 1.48 | **1.43** |
| xg_per_10min | 1.38 | 1.48 | **1.43** |
| xg_per_shot | 0.14 | 0.17 | **0.15** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 136.5 | 132.2 | **134.3** |
| clearances_per_10min | 6.99 | 2.67 | **4.83** |
| completion.ground_pct | 93.29 | 87.00 | **90.15** |
| completion.lofted_pct | 43.36 | 36.53 | **39.95** |
| completion.switch_pct | 75 | NaN | **75** |
| completion.through_pct | 87.64 | 84.31 | **85.97** |
| completion_pct | 78.34 | 78.79 | **78.57** |
| forward_share_pct | 65.58 | 73.12 | **69.35** |
| ground_share_pct | 40.30 | 60.34 | **50.32** |
| intercepted_pct | 17.05 | 18.25 | **17.65** |
| lofted_share_pct | 26.03 | 15.71 | **20.87** |
| mean_length_m | 16.45 | 15.30 | **15.88** |
| restart_passes_per_10min | 7.32 | 7.99 | **7.66** |
| switch_share_pct | 0.72 | 0 | **0.36** |
| through_share_pct | 33.67 | 23.94 | **28.81** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 19.98 | 21.63 | **20.81** |
| interceptions_per_10min | 24.31 | 23.30 | **23.81** |
| tackle_attempts_per_10min | 8.66 | 5.99 | **7.33** |
| tackle_success_pct | 61.52 | 78.25 | **69.88** |
| tackles_won_per_10min | 5.00 | 4.66 | **4.83** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.38 | 0.40 | **0.39** |
| closing_down_median_s | 0.13 | 0.12 | **0.12** |
| closing_down_unpressed_pct | 55.25 | 51.63 | **53.44** |
| pressure_share_pct | 26.39 | 30.22 | **28.30** |
| receptions_per_10min | 143.8 | 151.5 | **147.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 12.50 | 0 | **6.25** |
| goals_within_10s_per_10min | 1.00 | 0 | **0.50** |
| high_turnovers_won_per_10min | 10.33 | 4.99 | **7.66** |
| shot_pct_of_high_turnovers | 38.45 | 20.83 | **29.64** |
| shots_within_10s_per_10min | 4.66 | 1.66 | **3.16** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 0 | **0.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0 | 1 | **0.50** |
| fouls.challenge_per_10min | 0 | 0.67 | **0.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0.33 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0 | 1.00 | **0.50** |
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
| carrier_episodes_per_10min | 11.32 | 7.32 | **9.32** |
| controlled_player_episodes_per_10min | 77.57 | 75.23 | **76.40** |
| episodes_per_10min | 115.2 | 115.2 | **115.2** |
| initiated_per_10min | 52.26 | 62.93 | **57.59** |
| off_ball_episodes_per_10min | 96.55 | 96.55 | **96.55** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 26.67 | 50 | **38.33** |
| catches | 1.33 | 0.33 | **0.83** |
| claims_non_save | 0 | 1 | **0.50** |
| dive.count | 2.67 | 2.33 | **2.50** |
| dive.down_max_ticks | 35.33 | 34.67 | **35** |
| dive.down_mean_ticks | 24.23 | 26 | **25.12** |
| dive.duration_max_ticks | 43.33 | 45 | **44.17** |
| dive.duration_mean_ticks | 31.10 | 34 | **32.55** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 40 | 55.56 | **47.78** |
| dive.live_ball_down.airborne_ticks_per_10min | 28.94 | 19.65 | **24.30** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 31.93 | 19.65 | **25.79** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 1.99 | 0 | **1.00** |
| dive.live_ball_down.scramble_ticks_per_10min | 6.99 | 0 | **3.49** |
| dive.live_ball_down_ticks | 41 | 19.67 | **30.33** |
| dive.live_ball_down_ticks_per_10min | 40.91 | 19.65 | **30.28** |
| dive.per_10min | 2.66 | 2.33 | **2.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 63.37 | 72 | **67.68** |
| excursion_mean_s | 1.07 | 1.03 | **1.05** |
| excursions_gt1s_per_10min | 2.33 | 2.67 | **2.50** |
| gathers | 1.33 | 1.33 | **1.33** |
| goals_conceded | 1.33 | 2 | **1.67** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 1.33 | **1** |
| goals_conceded_no_shot_found | 0 | 0.67 | **0.33** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.94 | 0.61 | **0.77** |
| hands.hold_mean_s | 1.00 | 1.82 | **1.41** |
| hands.holds | 1.33 | 0.33 | **0.83** |
| line_dist_at_conceded_shot_mean_m | 3.61 | 4.52 | **4.06** |
| line_dist_max_m | 7.73 | 9.01 | **8.37** |
| line_dist_mean_m | 4.57 | 4.43 | **4.50** |
| parries | 2.33 | 0.67 | **1.50** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.85 | 1.01 | **0.93** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 4.33 | 6.33 | **5.33** |
| rush_per_10min | 4.33 | 6.33 | **5.33** |
| saves | 3.67 | 1 | **2.33** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 20.86 | 19.73 | **20.30** |
| attacking.anchor_dist_m.forward | 20.09 | 22.93 | **21.51** |
| attacking.anchor_dist_m.goalkeeper | 2.23 | 2.24 | **2.24** |
| attacking.anchor_dist_m.midfielder | 16.98 | 17.80 | **17.39** |
| attacking.anchor_dist_shape_m.defender | 15.67 | 15.88 | **15.77** |
| attacking.anchor_dist_shape_m.forward | 13.36 | 16.36 | **14.86** |
| attacking.anchor_dist_shape_m.midfielder | 9.41 | 10.61 | **10.01** |
| attacking.bbox_area_m2 | 1970.1 | 1871.9 | **1921.0** |
| attacking.bbox_depth_m | 43.12 | 40.34 | **41.73** |
| attacking.bbox_width_m | 44.64 | 44.55 | **44.59** |
| attacking.length_m | 43.12 | 40.34 | **41.73** |
| attacking.nearest_mate_mean_m | 12.52 | 11.90 | **12.21** |
| attacking.nearest_mate_p10_m | 6.32 | 5.65 | **5.98** |
| attacking.pct_of_open_play | 48.90 | 51.10 | **50** |
| attacking.stretch_m | 19.79 | 18.92 | **19.36** |
| attacking.width_m | 44.64 | 44.55 | **44.59** |
| defending.anchor_dist_m.defender | 18.23 | 18.77 | **18.50** |
| defending.anchor_dist_m.forward | 23.48 | 26.76 | **25.12** |
| defending.anchor_dist_m.goalkeeper | 2.48 | 2.53 | **2.50** |
| defending.anchor_dist_m.midfielder | 16.42 | 18.08 | **17.25** |
| defending.anchor_dist_shape_m.defender | 15.78 | 16.65 | **16.21** |
| defending.anchor_dist_shape_m.forward | 15.27 | 17.95 | **16.61** |
| defending.anchor_dist_shape_m.midfielder | 9.05 | 9.67 | **9.36** |
| defending.bbox_area_m2 | 1555.6 | 1363.3 | **1459.4** |
| defending.bbox_depth_m | 38.49 | 34.64 | **36.56** |
| defending.bbox_width_m | 38.65 | 37.31 | **37.98** |
| defending.length_m | 38.49 | 34.64 | **36.56** |
| defending.line_x_std_m | 5.65 | 4.60 | **5.13** |
| defending.line_x_variance_m2 | 59.04 | 40.92 | **49.98** |
| defending.nearest_mate_mean_m | 11.35 | 10.24 | **10.80** |
| defending.nearest_mate_p10_m | 6.37 | 5.55 | **5.96** |
| defending.pct_of_open_play | 51.10 | 48.90 | **50** |
| defending.pct_outfield_behind_ball | 73.46 | 70.79 | **72.13** |
| defending.stretch_m | 17.42 | 15.91 | **16.66** |
| defending.swarm2_pct | 0.06 | 0.09 | **0.07** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 38.65 | 37.31 | **37.98** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 16.31 | 20.65 | **18.48** |
| counterpress_pct | 56.16 | 34.55 | **45.36** |
| forward_recovery_speed_mps_0_5s | 7.04 | 7.00 | **7.02** |
| forward_sprint_share_0_5s | 67.53 | 67.62 | **67.57** |
| forward_sprint_share_0_5s_7mps | 58.38 | 58.80 | **58.59** |
| forwards_staying_high_mean | 1.17 | 1.32 | **1.24** |
| in_shape_at_turnover_pct | 55.87 | 44.17 | **50.02** |
| mid_recovery_speed_mps_0_5s | 5.98 | 6.11 | **6.04** |
| mid_sprint_share_0_5s | 52.54 | 54.99 | **53.77** |
| mid_sprint_share_0_5s_7mps | 42.40 | 42.23 | **42.31** |
| outfield_stamina_end_permille | 931.6 | 922.2 | **926.9** |
| pct_outfield_behind_ball_at_3s | 76.53 | 64.36 | **70.44** |
| pct_outfield_behind_ball_at_6s | 80.83 | 76.70 | **78.77** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 11.33 | 12.53 | **11.93** |
| time_to_shape_s | 0.88 | 1.57 | **1.23** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 11.44 | 27.37 | **19.40** |
| time_to_shape_static_s | 0.65 | 1.42 | **1.03** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.76 | 18.22 | **18.49** |
| cluster_pct | 2.70 | 3.64 | **3.17** |
| depth_m | 42.66 | 40.75 | **41.71** |
| forward_options_mean | 0.59 | 0.70 | **0.64** |
| nearest_option_dist_m | 13.36 | 13.11 | **13.24** |
| open_options_mean | 2.97 | 3.16 | **3.06** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 66.05 | 71.58 | **68.82** |
| passes_completed_tracked | 109.7 | 102.7 | **106.2** |
| release_pass_completed_pct | 31.11 | 41.67 | **36.39** |
| releases_per_10min | 5.99 | 2.66 | **4.33** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.67 | 1.33 | **1.00** |
| ticks_with_le1_option_pct | 29.89 | 26.71 | **28.30** |
| width_m | 44.43 | 45.51 | **44.97** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.70 | 9.83 | **9.77** |
| accel_gt10_pct | 33.69 | 34.16 | **33.93** |
| accel_mean_mps2 | 9.69 | 9.82 | **9.76** |
| class_time_pct.0 | 5.67 | 5.92 | **5.80** |
| class_time_pct.1 | 3.11 | 3.14 | **3.13** |
| class_time_pct.2 | 68.12 | 70.89 | **69.51** |
| class_time_pct.3 | 23.09 | 20.04 | **21.57** |
| dspeed_max_mps_per_tick | 6.31 | 6.61 | **6.46** |
| heading_change_p95_deg_per_tick_gt3mps | 3.80 | 3.72 | **3.76** |
| heading_change_pct.0_10 | 98.66 | 98.66 | **98.66** |
| heading_change_pct.10_45 | 1.34 | 1.33 | **1.34** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0 | **0** |
| heading_sign_flips_per_player_min | 5.30 | 5.12 | **5.21** |
| lateral_accel_mean_mps2 | 5.81 | 5.85 | **5.83** |
| reversals_per_player_min | 0 | 0 | **0** |
| side_flips_by_class.0_per_player_min | 94.77 | 82.45 | **88.61** |
| side_flips_by_class.0_share_pct | 41.02 | 35.82 | **38.42** |
| side_flips_by_class.1_per_player_min | 22.69 | 25.19 | **23.94** |
| side_flips_by_class.1_share_pct | 5.38 | 5.81 | **5.60** |
| side_flips_by_class.2_per_player_min | 8.28 | 9.13 | **8.71** |
| side_flips_by_class.2_share_pct | 43.05 | 47.52 | **45.28** |
| side_flips_by_class.3_per_player_min | 5.98 | 7.32 | **6.65** |
| side_flips_by_class.3_share_pct | 10.55 | 10.85 | **10.70** |
| side_flips_cause.desired_per_player_min | 5.21 | 5.17 | **5.19** |
| side_flips_cause.filter_per_player_min | 6.63 | 7.19 | **6.91** |
| side_flips_cause.limiter_per_player_min | 0.59 | 0.62 | **0.61** |
| side_flips_cause.sampler_per_player_min | 0.67 | 0.64 | **0.65** |
| side_flips_per_player_min | 13.10 | 13.62 | **13.36** |
| side_flips_schmitt_per_player_min | 31.36 | 31.98 | **31.67** |
| side_flips_speed_ge3_per_player_min | 15.85 | 15.74 | **15.80** |
| side_flips_speed_lt3_per_player_min | 6.52 | 7.90 | **7.21** |
| speed_oscillation_pct | 3.33 | 3.50 | **3.41** |
| turn_rate_mean_deg_per_s | 79.85 | 79.52 | **79.68** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.08 | 0.08 | **0.08** |
| any.depth_mean_m | 0.04 | 0.04 | **0.04** |
| any.events_per_min | 0.13 | 0.13 | **0.13** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.10 | 0.10 | **0.10** |
| any.ticks_per_min | 0.17 | 0.17 | **0.17** |
| correction_vel_corrected_p50_mps | 0.38 | 0.38 | **0.38** |
| correction_vel_corrected_p99_mps | 11.80 | 12.62 | **12.21** |
| correction_vel_corrected_pct | 0.04 | 0.04 | **0.04** |
| correction_vel_max_mps | 13.94 | 13.08 | **13.51** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.02 | 0.03 | **0.02** |
| opponent.depth_max_m | 0 | 0 | **0** |
| opponent.depth_mean_m | 0 | 0 | **0** |
| opponent.events_per_min | 0 | 0 | **0** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0 | 0 | **0** |
| teammate.depth_max_m | 0.00 | 0.07 | **0.04** |
| teammate.depth_mean_m | 0.00 | 0.04 | **0.02** |
| teammate.events_per_min | 0.03 | 0.10 | **0.07** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.10 | **0.05** |
| teammate.ticks_per_min | 0.03 | 0.13 | **0.08** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.57 | 7.57 | **7.57** |
| depth.mean_cm | 6.07 | 6.07 | **6.07** |
| depth.onset_closing_speed_mean_mps | 10.23 | 10.23 | **10.23** |
| depth.onset_closing_speed_shallow_mean_mps | 10.23 | 10.23 | **10.23** |
| depth.restart_onset_episodes_per_10min | 1 | 1 | **1** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.67 | 0.67 | **0.67** |
| depth.ticks_gt5cm_per_10min | 1 | 1 | **1** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 34.88 | 35.77 | **35.32** |
| dual_chaser_pct_of_loose | 12.58 | 17.84 | **15.21** |
| dual_chaser_ticks_per_min | 284.3 | 401.9 | **343.1** |
| engagers3_pct_of_carrier_ticks | 0 | 0.03 | **0.02** |
| engagers3_ticks_per_min | 0 | 0.23 | **0.12** |
| mark_steal_per_defender_min | 0.14 | 0.29 | **0.22** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 18.67 | 14.33 | **16.50** |
| headers_clear | 1 | 2.67 | **1.83** |
| headers_pass | 14 | 10.67 | **12.33** |
| headers_shot | 3.67 | 1 | **2.33** |
| jumps_gk | 3 | 2.67 | **2.83** |
| jumps_outfield | 36 | 35.33 | **35.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.73 | 36.56 | 31-46 |
| width_m | 44.59 | 37.98 | 35-48 |
| stretch_m | 19.36 (outside) | 16.66 (outside) | 7-16 |
| nearest_mate_mean_m | 12.21 | 10.80 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.98 | 5.96 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 amateur vs semi_pro (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `28b55fddf9c914bb` | |
| 2 | `8f52f30293859c66` | |
| 3 | `a0a0b5415d8e9aab` | |

Match meta (mean over seeds): goals_total = 3.33, open_play_minutes = 10, open_play_pct_of_ticks = 95.50, shots_total = 21.67, ticks_simulated = 37701.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 0.33 | **0.50** |
| goals | 1 | 2.33 | **1.67** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 85.28 | 82.28 | **83.78** |
| possession_pct | 50.67 | 49.33 | **50** |
| shots | 9.33 | 12.33 | **10.83** |
| shots_on_target | 3 | 4.67 | **3.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 9.33 | 12.33 | **10.83** |
| goals_per_shot | 0.10 | 0.14 | **0.12** |
| mean_distance_m | 12.27 | 12.62 | **12.45** |
| outside_box_pct | 7.20 | 5.88 | **6.54** |
| penalties | 0 | 0 | **0** |
| per_10min | 9.33 | 12.33 | **10.83** |
| sot_pct | 33.16 | 34.68 | **33.92** |
| xg | 1.55 | 2.26 | **1.91** |
| xg_per_10min | 1.55 | 2.26 | **1.91** |
| xg_per_shot | 0.17 | 0.19 | **0.18** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 105.7 | 124 | **114.8** |
| clearances_per_10min | 3.67 | 8.33 | **6** |
| completion.ground_pct | 86.34 | 94.76 | **90.55** |
| completion.lofted_pct | 31.75 | 46.96 | **39.35** |
| completion.switch_pct | NaN | 0 | **0** |
| completion.through_pct | 84.39 | 82.62 | **83.50** |
| completion_pct | 77.04 | 79.04 | **78.04** |
| forward_share_pct | 68.88 | 66.31 | **67.59** |
| ground_share_pct | 66.41 | 41.63 | **54.02** |
| intercepted_pct | 20.61 | 16.58 | **18.60** |
| lofted_share_pct | 16.35 | 25.26 | **20.81** |
| mean_length_m | 15.29 | 15.86 | **15.57** |
| restart_passes_per_10min | 8.33 | 9.33 | **8.83** |
| switch_share_pct | 0 | 0.83 | **0.42** |
| through_share_pct | 17.24 | 33.11 | **25.17** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 19 | 14.33 | **16.67** |
| interceptions_per_10min | 20.67 | 22 | **21.33** |
| tackle_attempts_per_10min | 4 | 12.67 | **8.33** |
| tackle_success_pct | 76.67 | 27.61 | **52.14** |
| tackles_won_per_10min | 3.33 | 4 | **3.67** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.44 | 0.45 | **0.45** |
| closing_down_median_s | 0.13 | 0.11 | **0.12** |
| closing_down_unpressed_pct | 54.42 | 50.14 | **52.28** |
| pressure_share_pct | 29.74 | 32.17 | **30.96** |
| receptions_per_10min | 138.7 | 121 | **129.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 15.58 | **7.79** |
| goals_within_10s_per_10min | 0 | 1.33 | **0.67** |
| high_turnovers_won_per_10min | 5.67 | 6.33 | **6** |
| shot_pct_of_high_turnovers | 35.56 | 45.02 | **40.29** |
| shots_within_10s_per_10min | 2 | 4 | **3** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0.33 | **0.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 0.33 | **0.50** |
| fouls.challenge_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0 | **0.17** |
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
| carrier_episodes_per_10min | 8.33 | 8.67 | **8.50** |
| controlled_player_episodes_per_10min | 83.67 | 85.67 | **84.67** |
| episodes_per_10min | 119.3 | 119.3 | **119.3** |
| initiated_per_10min | 61 | 58.33 | **59.67** |
| off_ball_episodes_per_10min | 102.3 | 102.3 | **102.3** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 38.89 | 31.11 | **35** |
| catches | 1.67 | 1.67 | **1.67** |
| claims_non_save | 0.33 | 1 | **0.67** |
| dive.count | 4 | 4 | **4** |
| dive.down_max_ticks | 28.67 | 31.67 | **30.17** |
| dive.down_mean_ticks | 22.44 | 20.47 | **21.46** |
| dive.duration_max_ticks | 36.67 | 46 | **41.33** |
| dive.duration_mean_ticks | 25.30 | 28.78 | **27.04** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 20.37 | 8.33 | **14.35** |
| dive.live_ball_down.airborne_ticks_per_10min | 26 | 52.67 | **39.33** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 27 | 58.33 | **42.67** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 6 | 4.33 | **5.17** |
| dive.live_ball_down_ticks | 33 | 62.67 | **47.83** |
| dive.live_ball_down_ticks_per_10min | 33 | 62.67 | **47.83** |
| dive.per_10min | 4 | 4 | **4** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 54.70 | 59 | **56.85** |
| excursion_mean_s | 1.07 | 0.90 | **0.99** |
| excursions_gt1s_per_10min | 2.33 | 3 | **2.67** |
| gathers | 2 | 2.67 | **2.33** |
| goals_conceded | 2.33 | 1 | **1.67** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 1 | **0.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.99 | 1.32 | **1.16** |
| hands.hold_mean_s | 1.29 | 0.78 | **1.03** |
| hands.holds | 1.67 | 2 | **1.83** |
| line_dist_at_conceded_shot_mean_m | 1.85 | 2.73 | **2.29** |
| line_dist_max_m | 7.87 | 7.56 | **7.71** |
| line_dist_mean_m | 4.45 | 4.53 | **4.49** |
| parries | 1.67 | 2.33 | **2** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.72 | 1.21 | **0.96** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 3.67 | 7.67 | **5.67** |
| rush_per_10min | 3.67 | 7.67 | **5.67** |
| saves | 3.33 | 4.67 | **4** |
| tips_over | 0 | 0.67 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.90 | 21.47 | **20.68** |
| attacking.anchor_dist_m.forward | 23.90 | 20.85 | **22.38** |
| attacking.anchor_dist_m.goalkeeper | 2.22 | 2.25 | **2.23** |
| attacking.anchor_dist_m.midfielder | 17.31 | 17.71 | **17.51** |
| attacking.anchor_dist_shape_m.defender | 16.29 | 16.02 | **16.15** |
| attacking.anchor_dist_shape_m.forward | 17.82 | 14.88 | **16.35** |
| attacking.anchor_dist_shape_m.midfielder | 10.16 | 10.73 | **10.45** |
| attacking.bbox_area_m2 | 1960.5 | 2010.5 | **1985.5** |
| attacking.bbox_depth_m | 42.99 | 42.93 | **42.96** |
| attacking.bbox_width_m | 44.32 | 45.53 | **44.93** |
| attacking.length_m | 42.99 | 42.93 | **42.96** |
| attacking.nearest_mate_mean_m | 12.31 | 12.56 | **12.43** |
| attacking.nearest_mate_p10_m | 6.22 | 5.98 | **6.10** |
| attacking.pct_of_open_play | 53.16 | 46.84 | **50** |
| attacking.stretch_m | 19.57 | 19.90 | **19.73** |
| attacking.width_m | 44.32 | 45.53 | **44.93** |
| defending.anchor_dist_m.defender | 17.69 | 19.89 | **18.79** |
| defending.anchor_dist_m.forward | 26.93 | 23.96 | **25.45** |
| defending.anchor_dist_m.goalkeeper | 2.49 | 2.51 | **2.50** |
| defending.anchor_dist_m.midfielder | 17.62 | 16.95 | **17.29** |
| defending.anchor_dist_shape_m.defender | 16.42 | 17.07 | **16.74** |
| defending.anchor_dist_shape_m.forward | 18.36 | 16.50 | **17.43** |
| defending.anchor_dist_shape_m.midfielder | 9.46 | 9.28 | **9.37** |
| defending.bbox_area_m2 | 1460.5 | 1470.6 | **1465.6** |
| defending.bbox_depth_m | 37.39 | 36.68 | **37.04** |
| defending.bbox_width_m | 37.41 | 37.85 | **37.63** |
| defending.length_m | 37.39 | 36.68 | **37.04** |
| defending.line_x_std_m | 5.02 | 4.62 | **4.82** |
| defending.line_x_variance_m2 | 49.36 | 44.39 | **46.88** |
| defending.nearest_mate_mean_m | 10.63 | 10.78 | **10.70** |
| defending.nearest_mate_p10_m | 5.85 | 5.83 | **5.84** |
| defending.pct_of_open_play | 46.84 | 53.16 | **50** |
| defending.pct_outfield_behind_ball | 72.66 | 71.81 | **72.23** |
| defending.stretch_m | 16.71 | 16.58 | **16.64** |
| defending.swarm2_pct | 0.21 | 0.18 | **0.19** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.41 | 37.85 | **37.63** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 19.67 | 13.67 | **16.67** |
| counterpress_pct | 33.75 | 46.63 | **40.19** |
| forward_recovery_speed_mps_0_5s | 7.09 | 6.72 | **6.90** |
| forward_sprint_share_0_5s | 69.34 | 63.89 | **66.61** |
| forward_sprint_share_0_5s_7mps | 60.26 | 54.49 | **57.37** |
| forwards_staying_high_mean | 1.26 | 1.16 | **1.21** |
| in_shape_at_turnover_pct | 56.64 | 60.69 | **58.67** |
| mid_recovery_speed_mps_0_5s | 6.19 | 5.81 | **6.00** |
| mid_sprint_share_0_5s | 55.23 | 47.90 | **51.57** |
| mid_sprint_share_0_5s_7mps | 45.69 | 38.87 | **42.28** |
| outfield_stamina_end_permille | 940.6 | 934.0 | **937.3** |
| pct_outfield_behind_ball_at_3s | 74.18 | 78.05 | **76.12** |
| pct_outfield_behind_ball_at_6s | 77.63 | 81.85 | **79.74** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 10.03 | 15.32 | **12.67** |
| time_to_shape_s | 1.17 | 0.76 | **0.97** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 23.39 | 23.48 | **23.44** |
| time_to_shape_static_s | 0.83 | 0.43 | **0.63** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.60 | 18.39 | **18.50** |
| cluster_pct | 2.09 | 3.19 | **2.64** |
| depth_m | 43.52 | 41.80 | **42.66** |
| forward_options_mean | 0.58 | 0.64 | **0.61** |
| nearest_option_dist_m | 13.89 | 13.73 | **13.81** |
| open_options_mean | 2.90 | 3.05 | **2.97** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 64.04 | 67.12 | **65.58** |
| passes_completed_tracked | 82 | 97.67 | **89.83** |
| release_pass_completed_pct | 50 | 44.44 | **47.22** |
| releases_per_10min | 1.33 | 3 | **2.17** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 1 | 1.33 | **1.17** |
| ticks_with_le1_option_pct | 32.42 | 28.71 | **30.56** |
| width_m | 44.33 | 45.46 | **44.89** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.31 | 9.50 | **9.41** |
| accel_gt10_pct | 32.17 | 33.14 | **32.66** |
| accel_mean_mps2 | 9.30 | 9.50 | **9.40** |
| class_time_pct.0 | 6.00 | 5.84 | **5.92** |
| class_time_pct.1 | 2.99 | 2.91 | **2.95** |
| class_time_pct.2 | 68.71 | 69.13 | **68.92** |
| class_time_pct.3 | 22.30 | 22.12 | **22.21** |
| dspeed_max_mps_per_tick | 6.36 | 6.83 | **6.60** |
| heading_change_p95_deg_per_tick_gt3mps | 3.85 | 3.90 | **3.88** |
| heading_change_pct.0_10 | 98.69 | 98.67 | **98.68** |
| heading_change_pct.10_45 | 1.30 | 1.33 | **1.32** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 4.51 | 5.14 | **4.82** |
| lateral_accel_mean_mps2 | 5.78 | 5.88 | **5.83** |
| reversals_per_player_min | 0.00 | 0.01 | **0.00** |
| side_flips_by_class.0_per_player_min | 68.81 | 89.74 | **79.27** |
| side_flips_by_class.0_share_pct | 34.60 | 40.48 | **37.54** |
| side_flips_by_class.1_per_player_min | 22.93 | 21.06 | **21.99** |
| side_flips_by_class.1_share_pct | 5.79 | 4.72 | **5.26** |
| side_flips_by_class.2_per_player_min | 8.15 | 8.06 | **8.11** |
| side_flips_by_class.2_share_pct | 47.23 | 43.19 | **45.21** |
| side_flips_by_class.3_per_player_min | 6.54 | 6.80 | **6.67** |
| side_flips_by_class.3_share_pct | 12.38 | 11.60 | **11.99** |
| side_flips_cause.desired_per_player_min | 4.20 | 5.16 | **4.68** |
| side_flips_cause.filter_per_player_min | 6.41 | 6.42 | **6.41** |
| side_flips_cause.limiter_per_player_min | 0.72 | 0.78 | **0.75** |
| side_flips_cause.sampler_per_player_min | 0.53 | 0.55 | **0.54** |
| side_flips_per_player_min | 11.87 | 12.90 | **12.38** |
| side_flips_schmitt_per_player_min | 29.08 | 28.84 | **28.96** |
| side_flips_speed_ge3_per_player_min | 14.22 | 15.71 | **14.96** |
| side_flips_speed_lt3_per_player_min | 6.41 | 6.48 | **6.44** |
| speed_oscillation_pct | 3.37 | 3.53 | **3.45** |
| turn_rate_mean_deg_per_s | 78.43 | 79.58 | **79.01** |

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
| correction_vel_corrected_p50_mps | 0.33 | 0.35 | **0.34** |
| correction_vel_corrected_p99_mps | 9.05 | 9.41 | **9.23** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 11.22 | 11.46 | **11.34** |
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
| cruise_over72_pct | 34.17 | 35.10 | **34.63** |
| dual_chaser_pct_of_loose | 15.49 | 15.44 | **15.46** |
| dual_chaser_ticks_per_min | 344.5 | 345.8 | **345.2** |
| engagers3_pct_of_carrier_ticks | 0 | 0.01 | **0.01** |
| engagers3_ticks_per_min | 0 | 0.10 | **0.05** |
| mark_steal_per_defender_min | 0.17 | 0.16 | **0.17** |
| max_simultaneous_chasers | 3.33 | 4 | **3.67** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 15.33 | 18 | **16.67** |
| headers_clear | 1.33 | 0.33 | **0.83** |
| headers_pass | 13.67 | 14 | **13.83** |
| headers_shot | 0.33 | 3.67 | **2** |
| jumps_gk | 3 | 4.67 | **3.83** |
| jumps_outfield | 33.33 | 37.33 | **35.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 42.96 | 37.04 | 31-46 |
| width_m | 44.93 | 37.63 | 35-48 |
| stretch_m | 19.73 (outside) | 16.64 (outside) | 7-16 |
| nearest_mate_mean_m | 12.43 | 10.70 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.10 | 5.84 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 professional vs semi_pro (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `2b0d692bc1d3e43f` | |
| 2 | `6ec0ac35c5b45175` | |
| 3 | `f2911a445e3dfb1d` | |

Match meta (mean over seeds): goals_total = 2.67, open_play_minutes = 10.01, open_play_pct_of_ticks = 96.38, shots_total = 13.33, ticks_simulated = 37370

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 2 | 1 | **1.50** |
| goals | 1.33 | 1.33 | **1.33** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 79.00 | 79.25 | **79.12** |
| possession_pct | 47.22 | 52.78 | **50** |
| shots | 6.67 | 6.67 | **6.67** |
| shots_on_target | 2.33 | 3 | **2.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 6.67 | 6.67 | **6.67** |
| goals_per_shot | 0.19 | 0.20 | **0.20** |
| mean_distance_m | 12.79 | 11.60 | **12.19** |
| outside_box_pct | 6.67 | 3.70 | **5.19** |
| penalties | 0 | 0 | **0** |
| per_10min | 6.66 | 6.66 | **6.66** |
| sot_pct | 37.42 | 41.85 | **39.64** |
| xg | 1.11 | 1.34 | **1.23** |
| xg_per_10min | 1.11 | 1.34 | **1.23** |
| xg_per_shot | 0.16 | 0.19 | **0.17** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 148.9 | 142.3 | **145.6** |
| clearances_per_10min | 8.33 | 3.66 | **6.00** |
| completion.ground_pct | 91.84 | 88.11 | **89.98** |
| completion.lofted_pct | 36.26 | 38.06 | **37.16** |
| completion.switch_pct | NaN | 16.67 | **16.67** |
| completion.through_pct | 87.03 | 88.68 | **87.85** |
| completion_pct | 72.74 | 75.74 | **74.24** |
| forward_share_pct | 65.96 | 64.89 | **65.42** |
| ground_share_pct | 35.59 | 37.33 | **36.46** |
| intercepted_pct | 23.05 | 20.99 | **22.02** |
| lofted_share_pct | 31.45 | 24.99 | **28.22** |
| mean_length_m | 16.59 | 16.09 | **16.34** |
| restart_passes_per_10min | 7.33 | 6.66 | **7.00** |
| switch_share_pct | 0 | 0.94 | **0.47** |
| through_share_pct | 32.96 | 37.68 | **35.32** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 23.66 | 27.65 | **25.66** |
| interceptions_per_10min | 29.99 | 34.32 | **32.15** |
| tackle_attempts_per_10min | 18.32 | 8.66 | **13.49** |
| tackle_success_pct | 53.44 | 52.78 | **53.11** |
| tackles_won_per_10min | 9.66 | 4.67 | **7.16** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.34 | 0.43 | **0.38** |
| closing_down_median_s | 0.07 | 0.02 | **0.04** |
| closing_down_unpressed_pct | 51.38 | 54.90 | **53.14** |
| pressure_share_pct | 29.68 | 22.00 | **25.84** |
| receptions_per_10min | 158.3 | 160.6 | **159.4** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 7.94 | 8.93 | **8.43** |
| goals_within_10s_per_10min | 1.00 | 0.67 | **0.83** |
| high_turnovers_won_per_10min | 10.66 | 8.66 | **9.66** |
| shot_pct_of_high_turnovers | 18.65 | 16.13 | **17.39** |
| shots_within_10s_per_10min | 2.33 | 1.33 | **1.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 1.33 | **1** |
| blue_cards | 0 | 0 | **0** |
| fouls | 2 | 1 | **1.50** |
| fouls.challenge_per_10min | 1.67 | 0.33 | **1** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0.67 | **0.50** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 2.00 | 1 | **1.50** |
| fouls_per_yellow | 1 | 2 | **1.50** |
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
| carrier_episodes_per_10min | 10.66 | 12.66 | **11.66** |
| controlled_player_episodes_per_10min | 97.29 | 98.29 | **97.79** |
| episodes_per_10min | 134.6 | 134.6 | **134.6** |
| initiated_per_10min | 66.30 | 68.30 | **67.30** |
| off_ball_episodes_per_10min | 111.3 | 111.3 | **111.3** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 44.44 | 33.33 | **38.89** |
| catches | 1.33 | 1 | **1.17** |
| claims_non_save | 1.33 | 0 | **0.67** |
| dive.count | 3.33 | 3.67 | **3.50** |
| dive.down_max_ticks | 30.67 | 41.33 | **36** |
| dive.down_mean_ticks | 21.07 | 19.56 | **20.31** |
| dive.duration_max_ticks | 45 | 58.33 | **51.67** |
| dive.duration_mean_ticks | 37.14 | 35.67 | **36.41** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 11.11 | 22.22 | **16.67** |
| dive.live_ball_down.airborne_ticks_per_10min | 37.32 | 37.97 | **37.64** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 46.65 | 45.30 | **45.97** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 8 | 8.67 | **8.33** |
| dive.live_ball_down_ticks | 54.67 | 54 | **54.33** |
| dive.live_ball_down_ticks_per_10min | 54.65 | 53.96 | **54.31** |
| dive.per_10min | 3.33 | 3.66 | **3.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 72.90 | 73.44 | **73.17** |
| excursion_mean_s | 0.78 | 1.27 | **1.03** |
| excursions_gt1s_per_10min | 1.00 | 1.00 | **1.00** |
| gathers | 2.67 | 1 | **1.83** |
| goals_conceded | 1.33 | 1.33 | **1.33** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 0.67 | **0.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.42 | 1.59 | **1.50** |
| hands.hold_mean_s | 0.91 | 2.33 | **1.62** |
| hands.holds | 2.67 | 1 | **1.83** |
| line_dist_at_conceded_shot_mean_m | 5.57 | 2.94 | **4.25** |
| line_dist_max_m | 7.62 | 7.58 | **7.60** |
| line_dist_mean_m | 4.50 | 4.57 | **4.53** |
| parries | 1 | 1.33 | **1.17** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.58 | 0.39 | **0.48** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 4.33 | 2.33 | **3.33** |
| rush_per_10min | 4.33 | 2.33 | **3.33** |
| saves | 2.67 | 2.33 | **2.50** |
| tips_over | 0.33 | 0 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.03 | 21.19 | **19.61** |
| attacking.anchor_dist_m.forward | 22.42 | 24.31 | **23.36** |
| attacking.anchor_dist_m.goalkeeper | 2.22 | 2.26 | **2.24** |
| attacking.anchor_dist_m.midfielder | 15.31 | 17.56 | **16.44** |
| attacking.anchor_dist_shape_m.defender | 14.73 | 16.82 | **15.78** |
| attacking.anchor_dist_shape_m.forward | 16.69 | 19.20 | **17.95** |
| attacking.anchor_dist_shape_m.midfielder | 8.79 | 11.03 | **9.91** |
| attacking.bbox_area_m2 | 1869.7 | 1813.9 | **1841.8** |
| attacking.bbox_depth_m | 41.09 | 39.29 | **40.19** |
| attacking.bbox_width_m | 44.40 | 44.61 | **44.50** |
| attacking.length_m | 41.09 | 39.29 | **40.19** |
| attacking.nearest_mate_mean_m | 12.30 | 11.84 | **12.07** |
| attacking.nearest_mate_p10_m | 6.42 | 6.01 | **6.21** |
| attacking.pct_of_open_play | 49.49 | 50.51 | **50** |
| attacking.stretch_m | 19.16 | 18.79 | **18.98** |
| attacking.width_m | 44.40 | 44.61 | **44.50** |
| defending.anchor_dist_m.defender | 17.06 | 19.34 | **18.20** |
| defending.anchor_dist_m.forward | 26.01 | 26.22 | **26.11** |
| defending.anchor_dist_m.goalkeeper | 2.47 | 2.44 | **2.46** |
| defending.anchor_dist_m.midfielder | 16.31 | 17.25 | **16.78** |
| defending.anchor_dist_shape_m.defender | 15.59 | 16.99 | **16.29** |
| defending.anchor_dist_shape_m.forward | 18.09 | 20.07 | **19.08** |
| defending.anchor_dist_shape_m.midfielder | 8.73 | 10.29 | **9.51** |
| defending.bbox_area_m2 | 1516.0 | 1362.0 | **1439.0** |
| defending.bbox_depth_m | 37.97 | 34.87 | **36.42** |
| defending.bbox_width_m | 38.36 | 37.33 | **37.85** |
| defending.length_m | 37.97 | 34.87 | **36.42** |
| defending.line_x_std_m | 5.32 | 4.79 | **5.06** |
| defending.line_x_variance_m2 | 50.68 | 43.38 | **47.03** |
| defending.nearest_mate_mean_m | 11.16 | 10.32 | **10.74** |
| defending.nearest_mate_p10_m | 6.15 | 5.90 | **6.02** |
| defending.pct_of_open_play | 50.51 | 49.49 | **50** |
| defending.pct_outfield_behind_ball | 68.09 | 73.86 | **70.97** |
| defending.stretch_m | 16.99 | 15.99 | **16.49** |
| defending.swarm2_pct | 0.01 | 0.27 | **0.14** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 38.36 | 37.33 | **37.85** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 18.66 | 29.65 | **24.15** |
| counterpress_pct | 61.43 | 54.38 | **57.91** |
| forward_recovery_speed_mps_0_5s | 6.74 | 6.76 | **6.75** |
| forward_sprint_share_0_5s | 63.23 | 62.63 | **62.93** |
| forward_sprint_share_0_5s_7mps | 55.70 | 53.63 | **54.67** |
| forwards_staying_high_mean | 1.60 | 1.59 | **1.59** |
| in_shape_at_turnover_pct | 47.92 | 57.47 | **52.70** |
| mid_recovery_speed_mps_0_5s | 6.03 | 6.12 | **6.07** |
| mid_sprint_share_0_5s | 53.28 | 54.43 | **53.86** |
| mid_sprint_share_0_5s_7mps | 41.98 | 42.91 | **42.45** |
| outfield_stamina_end_permille | 902.6 | 896.1 | **899.4** |
| pct_outfield_behind_ball_at_3s | 66.65 | 77.45 | **72.05** |
| pct_outfield_behind_ball_at_6s | 74.07 | 75.14 | **74.61** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 15.18 | 8.29 | **11.74** |
| time_to_shape_s | 1.13 | 0.91 | **1.02** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 33.21 | 15.92 | **24.56** |
| time_to_shape_static_s | 0.79 | 0.66 | **0.73** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 16.59 | 18.69 | **17.64** |
| cluster_pct | 3.94 | 2.40 | **3.17** |
| depth_m | 39.30 | 38.76 | **39.03** |
| forward_options_mean | 0.62 | 0.48 | **0.55** |
| nearest_option_dist_m | 12.99 | 13.13 | **13.06** |
| open_options_mean | 3.62 | 3.28 | **3.45** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 66.17 | 66.04 | **66.11** |
| passes_completed_tracked | 109.3 | 107.7 | **108.5** |
| release_pass_completed_pct | 50 | 34.44 | **42.22** |
| releases_per_10min | 4.00 | 3.33 | **3.66** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 1 | 0.33 | **0.67** |
| ticks_with_le1_option_pct | 19.33 | 26.85 | **23.09** |
| width_m | 43.76 | 44.40 | **44.08** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.92 | 9.78 | **9.85** |
| accel_gt10_pct | 34.86 | 34.07 | **34.47** |
| accel_mean_mps2 | 9.91 | 9.76 | **9.84** |
| class_time_pct.0 | 6.05 | 6.31 | **6.18** |
| class_time_pct.1 | 2.84 | 2.85 | **2.84** |
| class_time_pct.2 | 70.28 | 71.29 | **70.79** |
| class_time_pct.3 | 20.82 | 19.55 | **20.19** |
| dspeed_max_mps_per_tick | 6.53 | 6.99 | **6.76** |
| heading_change_p95_deg_per_tick_gt3mps | 3.76 | 3.67 | **3.71** |
| heading_change_pct.0_10 | 98.64 | 98.70 | **98.67** |
| heading_change_pct.10_45 | 1.35 | 1.29 | **1.32** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 5.71 | 5.64 | **5.68** |
| lateral_accel_mean_mps2 | 5.90 | 5.94 | **5.92** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 96.87 | 88.46 | **92.67** |
| side_flips_by_class.0_share_pct | 40.54 | 38.66 | **39.60** |
| side_flips_by_class.1_per_player_min | 26.29 | 30.01 | **28.15** |
| side_flips_by_class.1_share_pct | 5.17 | 5.92 | **5.55** |
| side_flips_by_class.2_per_player_min | 8.93 | 9.16 | **9.04** |
| side_flips_by_class.2_share_pct | 43.41 | 45.12 | **44.26** |
| side_flips_by_class.3_per_player_min | 7.56 | 7.57 | **7.56** |
| side_flips_by_class.3_share_pct | 10.88 | 10.30 | **10.59** |
| side_flips_cause.desired_per_player_min | 5.75 | 5.66 | **5.71** |
| side_flips_cause.filter_per_player_min | 7.29 | 7.45 | **7.37** |
| side_flips_cause.limiter_per_player_min | 0.77 | 0.80 | **0.78** |
| side_flips_cause.sampler_per_player_min | 0.65 | 0.54 | **0.59** |
| side_flips_per_player_min | 14.46 | 14.45 | **14.46** |
| side_flips_schmitt_per_player_min | 32.63 | 32.88 | **32.75** |
| side_flips_speed_ge3_per_player_min | 16.27 | 16.32 | **16.29** |
| side_flips_speed_lt3_per_player_min | 9.15 | 8.58 | **8.87** |
| speed_oscillation_pct | 3.43 | 3.49 | **3.46** |
| turn_rate_mean_deg_per_s | 79.11 | 78.00 | **78.56** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.08 | 0.08 | **0.08** |
| any.depth_mean_m | 0.04 | 0.04 | **0.04** |
| any.events_per_min | 0.10 | 0.10 | **0.10** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.07 | 0.07 | **0.07** |
| any.ticks_per_min | 0.13 | 0.13 | **0.13** |
| correction_vel_corrected_p50_mps | 0.30 | 0.30 | **0.30** |
| correction_vel_corrected_p99_mps | 10.76 | 12.16 | **11.46** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 12.97 | 13.14 | **13.05** |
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
| teammate.depth_max_m | 0 | 0.08 | **0.04** |
| teammate.depth_mean_m | 0 | 0.04 | **0.02** |
| teammate.events_per_min | 0 | 0.10 | **0.05** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.07 | **0.03** |
| teammate.ticks_per_min | 0 | 0.13 | **0.07** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.67 | 7.67 | **7.67** |
| depth.mean_cm | 6.42 | 6.42 | **6.42** |
| depth.onset_closing_speed_mean_mps | 10.87 | 10.87 | **10.87** |
| depth.onset_closing_speed_shallow_mean_mps | 10.87 | 10.87 | **10.87** |
| depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.67 | 0.67 | **0.67** |
| depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 37.97 | 38.28 | **38.12** |
| dual_chaser_pct_of_loose | 14.08 | 16.03 | **15.06** |
| dual_chaser_ticks_per_min | 323.9 | 369.4 | **346.7** |
| engagers3_pct_of_carrier_ticks | 0 | 0.01 | **0.00** |
| engagers3_ticks_per_min | 0 | 0.03 | **0.02** |
| mark_steal_per_defender_min | 0.19 | 0.14 | **0.17** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 26 | 22.67 | **24.33** |
| headers_clear | 0.67 | 1.33 | **1** |
| headers_pass | 24 | 20 | **22** |
| headers_shot | 1.33 | 1.33 | **1.33** |
| jumps_gk | 3 | 3.33 | **3.17** |
| jumps_outfield | 56 | 55 | **55.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.19 | 36.42 | 31-46 |
| width_m | 44.50 | 37.85 | 35-48 |
| stretch_m | 18.98 (outside) | 16.49 (outside) | 7-16 |
| nearest_mate_mean_m | 12.07 | 10.74 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.21 | 6.02 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 semi_pro vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty semi_pro --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `121edbc71dac7849` | |
| 2 | `e8c6a7bb99e39ba6` | |
| 3 | `2e28673824bce59f` | |

Match meta (mean over seeds): goals_total = 2.33, open_play_minutes = 10, open_play_pct_of_ticks = 96.92, shots_total = 12, ticks_simulated = 37149.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 0.67 | **0.83** |
| goals | 1 | 1.33 | **1.17** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 81.31 | 79.21 | **80.26** |
| possession_pct | 50.74 | 49.26 | **50** |
| shots | 6.67 | 5.33 | **6** |
| shots_on_target | 2.67 | 2.33 | **2.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 6.67 | 5.33 | **6** |
| goals_per_shot | 0.26 | 0.19 | **0.22** |
| mean_distance_m | 11.93 | 12.12 | **12.02** |
| outside_box_pct | 3.70 | 0 | **1.85** |
| penalties | 0 | 0 | **0** |
| per_10min | 6.67 | 5.33 | **6** |
| sot_pct | 52.78 | 45.24 | **49.01** |
| xg | 1.06 | 0.98 | **1.02** |
| xg_per_10min | 1.06 | 0.98 | **1.02** |
| xg_per_shot | 0.16 | 0.17 | **0.17** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 143.7 | 160.3 | **152** |
| clearances_per_10min | 3.67 | 6.33 | **5** |
| completion.ground_pct | 88.83 | 95.36 | **92.09** |
| completion.lofted_pct | 29.51 | 35.24 | **32.38** |
| completion.switch_pct | 58.33 | 100 | **79.17** |
| completion.through_pct | 85.78 | 90.09 | **87.94** |
| completion_pct | 75.17 | 75.94 | **75.56** |
| forward_share_pct | 66.01 | 58.72 | **62.36** |
| ground_share_pct | 40.27 | 35.54 | **37.90** |
| intercepted_pct | 22.37 | 20.13 | **21.25** |
| lofted_share_pct | 21.26 | 29.36 | **25.31** |
| mean_length_m | 15.95 | 15.92 | **15.94** |
| restart_passes_per_10min | 5.33 | 6 | **5.67** |
| switch_share_pct | 1.13 | 0.40 | **0.76** |
| through_share_pct | 38.48 | 35.10 | **36.79** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 28 | 23.33 | **25.67** |
| interceptions_per_10min | 32.33 | 32 | **32.17** |
| tackle_attempts_per_10min | 15 | 18.67 | **16.83** |
| tackle_success_pct | 63.24 | 55.26 | **59.25** |
| tackles_won_per_10min | 9.67 | 10.33 | **10** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.36 | 0.39 | **0.38** |
| closing_down_median_s | 0.07 | 0.07 | **0.07** |
| closing_down_unpressed_pct | 52.11 | 50.49 | **51.30** |
| pressure_share_pct | 32.41 | 28.43 | **30.42** |
| receptions_per_10min | 175.7 | 159.3 | **167.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 4.76 | 7.69 | **6.23** |
| goals_within_10s_per_10min | 0.33 | 1 | **0.67** |
| high_turnovers_won_per_10min | 8.33 | 13 | **10.67** |
| shot_pct_of_high_turnovers | 35.60 | 24.74 | **30.17** |
| shots_within_10s_per_10min | 3.33 | 3.67 | **3.50** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 0.67 | **0.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 0.67 | **0.83** |
| fouls.challenge_per_10min | 0.33 | 0.67 | **0.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.67 | 0 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1 | 0.67 | **0.83** |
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
| carrier_episodes_per_10min | 11.67 | 14.67 | **13.17** |
| controlled_player_episodes_per_10min | 96.33 | 98 | **97.17** |
| episodes_per_10min | 127.3 | 127.3 | **127.3** |
| initiated_per_10min | 60.67 | 66.67 | **63.67** |
| off_ball_episodes_per_10min | 101 | 101 | **101** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 75 | 66.67 | **70.83** |
| catches | 0.67 | 1.67 | **1.17** |
| claims_non_save | 0.67 | 0.33 | **0.50** |
| dive.count | 2 | 2.67 | **2.33** |
| dive.down_max_ticks | 31.67 | 29.67 | **30.67** |
| dive.down_mean_ticks | 29.75 | 21.11 | **25.43** |
| dive.duration_max_ticks | 38.33 | 35 | **36.67** |
| dive.duration_mean_ticks | 36.42 | 29.33 | **32.88** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 41.67 | 41.67 | **41.67** |
| dive.live_ball_down.airborne_ticks_per_10min | 17.67 | 19.67 | **18.67** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 18 | 28.67 | **23.33** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 1.33 | 2.67 | **2** |
| dive.live_ball_down_ticks | 19.33 | 31.33 | **25.33** |
| dive.live_ball_down_ticks_per_10min | 19.33 | 31.33 | **25.33** |
| dive.per_10min | 2 | 2.67 | **2.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 77.08 | 59.94 | **68.51** |
| excursion_mean_s | 0.85 | 1.06 | **0.95** |
| excursions_gt1s_per_10min | 1.67 | 2.67 | **2.17** |
| gathers | 1.33 | 2 | **1.67** |
| goals_conceded | 1.33 | 1 | **1.17** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 1 | **0.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.12 | 1.11 | **1.11** |
| hands.hold_mean_s | 1.33 | 0.75 | **1.04** |
| hands.holds | 1 | 2 | **1.50** |
| line_dist_at_conceded_shot_mean_m | 1.92 | 3.68 | **2.80** |
| line_dist_max_m | 8.00 | 8.77 | **8.38** |
| line_dist_mean_m | 4.58 | 4.63 | **4.60** |
| parries | 0.33 | 0.67 | **0.50** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.76 | 0.82 | **0.79** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 5.67 | 4.67 | **5.17** |
| rush_per_10min | 5.67 | 4.67 | **5.17** |
| saves | 1 | 2.67 | **1.83** |
| tips_over | 0 | 0.33 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.42 | 19.65 | **19.03** |
| attacking.anchor_dist_m.forward | 24.86 | 19.08 | **21.97** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.24 | **2.24** |
| attacking.anchor_dist_m.midfielder | 16.53 | 16.11 | **16.32** |
| attacking.anchor_dist_shape_m.defender | 16.20 | 14.02 | **15.11** |
| attacking.anchor_dist_shape_m.forward | 18.60 | 15.09 | **16.85** |
| attacking.anchor_dist_shape_m.midfielder | 10.06 | 10.31 | **10.19** |
| attacking.bbox_area_m2 | 1707.2 | 1931.6 | **1819.4** |
| attacking.bbox_depth_m | 39.21 | 41.24 | **40.22** |
| attacking.bbox_width_m | 42.42 | 45.58 | **44.00** |
| attacking.length_m | 39.21 | 41.24 | **40.22** |
| attacking.nearest_mate_mean_m | 11.54 | 12.43 | **11.98** |
| attacking.nearest_mate_p10_m | 5.82 | 6.40 | **6.11** |
| attacking.pct_of_open_play | 49.80 | 50.20 | **50** |
| attacking.stretch_m | 18.21 | 19.38 | **18.79** |
| attacking.width_m | 42.42 | 45.58 | **44.00** |
| defending.anchor_dist_m.defender | 16.68 | 18.65 | **17.67** |
| defending.anchor_dist_m.forward | 27.18 | 22.02 | **24.60** |
| defending.anchor_dist_m.goalkeeper | 2.49 | 2.44 | **2.47** |
| defending.anchor_dist_m.midfielder | 16.64 | 16.45 | **16.55** |
| defending.anchor_dist_shape_m.defender | 16.62 | 15.09 | **15.85** |
| defending.anchor_dist_shape_m.forward | 19.38 | 15.99 | **17.69** |
| defending.anchor_dist_shape_m.midfielder | 9.78 | 10.11 | **9.94** |
| defending.bbox_area_m2 | 1364.5 | 1528.7 | **1446.6** |
| defending.bbox_depth_m | 35.81 | 37.26 | **36.53** |
| defending.bbox_width_m | 36.81 | 39.14 | **37.97** |
| defending.length_m | 35.81 | 37.26 | **36.53** |
| defending.line_x_std_m | 4.73 | 5.69 | **5.21** |
| defending.line_x_variance_m2 | 42.44 | 54.07 | **48.25** |
| defending.nearest_mate_mean_m | 10.41 | 11.15 | **10.78** |
| defending.nearest_mate_p10_m | 5.75 | 6.16 | **5.96** |
| defending.pct_of_open_play | 50.20 | 49.80 | **50** |
| defending.pct_outfield_behind_ball | 72.81 | 68.86 | **70.83** |
| defending.stretch_m | 16.10 | 17.07 | **16.58** |
| defending.swarm2_pct | 0.11 | 0.06 | **0.09** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 36.81 | 39.14 | **37.97** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 30.67 | 23.33 | **27** |
| counterpress_pct | 48.17 | 50.18 | **49.18** |
| forward_recovery_speed_mps_0_5s | 6.78 | 7.04 | **6.91** |
| forward_sprint_share_0_5s | 62.82 | 67.61 | **65.21** |
| forward_sprint_share_0_5s_7mps | 53.66 | 59.12 | **56.39** |
| forwards_staying_high_mean | 1.50 | 1.36 | **1.43** |
| in_shape_at_turnover_pct | 51.84 | 55.06 | **53.45** |
| mid_recovery_speed_mps_0_5s | 6.18 | 6.10 | **6.14** |
| mid_sprint_share_0_5s | 55.37 | 53.67 | **54.52** |
| mid_sprint_share_0_5s_7mps | 42.46 | 42.88 | **42.67** |
| outfield_stamina_end_permille | 893.9 | 886.1 | **890.0** |
| pct_outfield_behind_ball_at_3s | 73.77 | 72.98 | **73.37** |
| pct_outfield_behind_ball_at_6s | 77.62 | 76.94 | **77.28** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 6.64 | 14.77 | **10.71** |
| time_to_shape_s | 1.07 | 1.43 | **1.25** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 18.37 | 26.37 | **22.37** |
| time_to_shape_static_s | 0.80 | 0.84 | **0.82** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.96 | 18.31 | **18.63** |
| cluster_pct | 5.14 | 4.71 | **4.92** |
| depth_m | 38.85 | 39.64 | **39.24** |
| forward_options_mean | 0.54 | 0.63 | **0.59** |
| nearest_option_dist_m | 12.95 | 12.94 | **12.94** |
| open_options_mean | 3.43 | 3.27 | **3.35** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 66.48 | 65.49 | **65.98** |
| passes_completed_tracked | 109.7 | 124 | **116.8** |
| release_pass_completed_pct | 35 | 63.33 | **49.17** |
| releases_per_10min | 3.33 | 5.67 | **4.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0 | 1 | **0.50** |
| ticks_with_le1_option_pct | 26.49 | 27.36 | **26.92** |
| width_m | 42.21 | 44.99 | **43.60** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.09 | 9.94 | **10.01** |
| accel_gt10_pct | 35.58 | 34.77 | **35.18** |
| accel_mean_mps2 | 10.07 | 9.91 | **9.99** |
| class_time_pct.0 | 6.12 | 6.11 | **6.12** |
| class_time_pct.1 | 3.11 | 2.87 | **2.99** |
| class_time_pct.2 | 71.43 | 70.80 | **71.11** |
| class_time_pct.3 | 19.34 | 20.22 | **19.78** |
| dspeed_max_mps_per_tick | 6.49 | 6.77 | **6.63** |
| heading_change_p95_deg_per_tick_gt3mps | 3.80 | 3.75 | **3.78** |
| heading_change_pct.0_10 | 98.64 | 98.65 | **98.64** |
| heading_change_pct.10_45 | 1.36 | 1.34 | **1.35** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.07 | 6.23 | **6.15** |
| lateral_accel_mean_mps2 | 6.17 | 6.06 | **6.11** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 96.98 | 99.88 | **98.43** |
| side_flips_by_class.0_share_pct | 39.07 | 39.93 | **39.50** |
| side_flips_by_class.1_per_player_min | 30.97 | 28.93 | **29.95** |
| side_flips_by_class.1_share_pct | 6.39 | 5.45 | **5.92** |
| side_flips_by_class.2_per_player_min | 9.24 | 9.74 | **9.49** |
| side_flips_by_class.2_share_pct | 43.52 | 45.09 | **44.31** |
| side_flips_by_class.3_per_player_min | 8.62 | 7.21 | **7.92** |
| side_flips_by_class.3_share_pct | 11.02 | 9.53 | **10.27** |
| side_flips_cause.desired_per_player_min | 5.87 | 6.29 | **6.08** |
| side_flips_cause.filter_per_player_min | 7.92 | 7.46 | **7.69** |
| side_flips_cause.limiter_per_player_min | 0.73 | 0.82 | **0.78** |
| side_flips_cause.sampler_per_player_min | 0.63 | 0.72 | **0.67** |
| side_flips_per_player_min | 15.16 | 15.30 | **15.23** |
| side_flips_schmitt_per_player_min | 34.98 | 33.60 | **34.29** |
| side_flips_speed_ge3_per_player_min | 17.01 | 17.45 | **17.23** |
| side_flips_speed_lt3_per_player_min | 9.42 | 8.61 | **9.02** |
| speed_oscillation_pct | 3.45 | 3.47 | **3.46** |
| turn_rate_mean_deg_per_s | 81.92 | 79.45 | **80.69** |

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
| correction_vel_corrected_p50_mps | 0.36 | 0.38 | **0.37** |
| correction_vel_corrected_p99_mps | 12.60 | 12.65 | **12.63** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 14.23 | 13.00 | **13.61** |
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
| depth.carrier_episode_mean_ticks | 1 | 1 | **1** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 0.33 | 0.33 | **0.33** |
| depth.mean_cm | 1.00 | 1.00 | **1.00** |
| depth.onset_closing_speed_mean_mps | 14.70 | 14.70 | **14.70** |
| depth.onset_closing_speed_shallow_mean_mps | 14.70 | 14.70 | **14.70** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 37.59 | 39.92 | **38.76** |
| dual_chaser_pct_of_loose | 15.75 | 14.08 | **14.91** |
| dual_chaser_ticks_per_min | 353.1 | 315.1 | **334.1** |
| engagers3_pct_of_carrier_ticks | 0.05 | 0 | **0.03** |
| engagers3_ticks_per_min | 0.37 | 0 | **0.18** |
| mark_steal_per_defender_min | 0.20 | 0.09 | **0.14** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 22 | 24 | **23** |
| headers_clear | 0.67 | 0.67 | **0.67** |
| headers_pass | 20 | 23 | **21.50** |
| headers_shot | 1.33 | 0.33 | **0.83** |
| jumps_gk | 1.33 | 2 | **1.67** |
| jumps_outfield | 50.67 | 52.67 | **51.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.22 | 36.53 | 31-46 |
| width_m | 44.00 | 37.97 | 35-48 |
| stretch_m | 18.79 (outside) | 16.58 (outside) | 7-16 |
| nearest_mate_mean_m | 11.98 | 10.78 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.11 | 5.96 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 world_class vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `972c139c159ccac2` | |
| 2 | `cddf76eab6cdaa7e` | |
| 3 | `3d4a92ed32a43bf5` | |

Match meta (mean over seeds): goals_total = 2, open_play_minutes = 10, open_play_pct_of_ticks = 96.81, shots_total = 10.33, ticks_simulated = 37187

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.67 | 1 | **1.33** |
| goals | 1 | 1 | **1** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 78.75 | 78.91 | **78.83** |
| possession_pct | 52.49 | 47.51 | **50** |
| shots | 7.33 | 3 | **5.17** |
| shots_on_target | 3.33 | 2.67 | **3** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 7.33 | 3 | **5.17** |
| goals_per_shot | 0.10 | 0.44 | **0.27** |
| mean_distance_m | 13.31 | 11.22 | **12.27** |
| outside_box_pct | 0 | 5.56 | **2.78** |
| penalties | 0 | 0 | **0** |
| per_10min | 7.33 | 3 | **5.17** |
| sot_pct | 44.29 | 94.44 | **69.37** |
| xg | 1.30 | 0.49 | **0.89** |
| xg_per_10min | 1.30 | 0.49 | **0.89** |
| xg_per_shot | 0.16 | 0.19 | **0.18** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 154.3 | 162.3 | **158.3** |
| clearances_per_10min | 3.33 | 4.67 | **4** |
| completion.ground_pct | 88.12 | 95.05 | **91.58** |
| completion.lofted_pct | 28.65 | 29.61 | **29.13** |
| completion.switch_pct | 100 | 50 | **75** |
| completion.through_pct | 89.52 | 91.34 | **90.43** |
| completion_pct | 73.07 | 76.15 | **74.61** |
| forward_share_pct | 56.84 | 62.71 | **59.77** |
| ground_share_pct | 46.89 | 37.11 | **42.00** |
| intercepted_pct | 20.91 | 19.91 | **20.41** |
| lofted_share_pct | 25.88 | 27.42 | **26.65** |
| mean_length_m | 16.03 | 16.14 | **16.09** |
| restart_passes_per_10min | 6.33 | 8.67 | **7.50** |
| switch_share_pct | 0.22 | 0.42 | **0.32** |
| through_share_pct | 27.23 | 35.46 | **31.34** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 28.33 | 24.67 | **26.50** |
| interceptions_per_10min | 32.67 | 32.33 | **32.50** |
| tackle_attempts_per_10min | 18.67 | 16 | **17.33** |
| tackle_success_pct | 69.44 | 43.96 | **56.70** |
| tackles_won_per_10min | 12.67 | 8 | **10.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.31 | 0.41 | **0.36** |
| closing_down_median_s | 0.07 | 0.04 | **0.05** |
| closing_down_unpressed_pct | 54.44 | 48.89 | **51.67** |
| pressure_share_pct | 26.53 | 27.74 | **27.13** |
| receptions_per_10min | 175.3 | 164.7 | **170** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 2.56 | 0 | **1.28** |
| goals_within_10s_per_10min | 0.33 | 0 | **0.17** |
| high_turnovers_won_per_10min | 13.67 | 8.33 | **11** |
| shot_pct_of_high_turnovers | 20.89 | 15.76 | **18.32** |
| shots_within_10s_per_10min | 2.67 | 1.33 | **2** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.67 | **0.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.67 | 1 | **1.33** |
| fouls.challenge_per_10min | 1.33 | 0.67 | **1** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.67 | 1 | **1.33** |
| fouls_per_yellow | 1 | 3 | **2** |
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
| carrier_episodes_per_10min | 16 | 15.33 | **15.67** |
| controlled_player_episodes_per_10min | 100.7 | 102.3 | **101.5** |
| episodes_per_10min | 139.3 | 139.3 | **139.3** |
| initiated_per_10min | 70 | 69.33 | **69.67** |
| off_ball_episodes_per_10min | 108 | 108 | **108** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 100 | 50 | **75** |
| catches | 1.67 | 1.67 | **1.67** |
| claims_non_save | 0 | 0.67 | **0.33** |
| dive.count | 2.33 | 4.67 | **3.50** |
| dive.down_max_ticks | 43 | 50 | **46.50** |
| dive.down_mean_ticks | 36.83 | 25.31 | **31.07** |
| dive.duration_max_ticks | 59.67 | 75.33 | **67.50** |
| dive.duration_mean_ticks | 47.25 | 45.28 | **46.27** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 41.67 | 14.29 | **27.98** |
| dive.live_ball_down.airborne_ticks_per_10min | 27 | 52.33 | **39.67** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 27 | 69.33 | **48.17** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 0 | 6 | **3** |
| dive.live_ball_down_ticks | 27 | 75.33 | **51.17** |
| dive.live_ball_down_ticks_per_10min | 27 | 75.33 | **51.17** |
| dive.per_10min | 2.33 | 4.67 | **3.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 98.25 | 88.89 | **93.57** |
| excursion_mean_s | 0.50 | 1.34 | **0.92** |
| excursions_gt1s_per_10min | 0.33 | 2 | **1.17** |
| gathers | 1.67 | 2.33 | **2** |
| goals_conceded | 1 | 1 | **1** |
| goals_conceded_gk_gt3m_off_line | 1 | 0.67 | **0.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.66 | 2.16 | **1.91** |
| hands.hold_mean_s | 2.22 | 1.44 | **1.83** |
| hands.holds | 1.67 | 2.33 | **2** |
| line_dist_at_conceded_shot_mean_m | 3.07 | 1.38 | **2.22** |
| line_dist_max_m | 6.64 | 10.99 | **8.82** |
| line_dist_mean_m | 4.60 | 4.52 | **4.56** |
| parries | 0 | 1 | **0.50** |
| parry_central_rest_pct | NaN | 0 | **0** |
| pct_outside_6yd | 0.22 | 0.93 | **0.58** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 2.33 | 4.33 | **3.33** |
| rush_per_10min | 2.33 | 4.33 | **3.33** |
| saves | 1.67 | 3.33 | **2.50** |
| tips_over | 0 | 0.67 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.52 | 19.99 | **19.75** |
| attacking.anchor_dist_m.forward | 23.44 | 23.41 | **23.42** |
| attacking.anchor_dist_m.goalkeeper | 2.25 | 2.24 | **2.25** |
| attacking.anchor_dist_m.midfielder | 16.68 | 16.11 | **16.39** |
| attacking.anchor_dist_shape_m.defender | 15.47 | 17.08 | **16.27** |
| attacking.anchor_dist_shape_m.forward | 18.13 | 18.00 | **18.06** |
| attacking.anchor_dist_shape_m.midfielder | 10.88 | 9.98 | **10.43** |
| attacking.bbox_area_m2 | 1783.1 | 1817.5 | **1800.3** |
| attacking.bbox_depth_m | 40.49 | 39.18 | **39.83** |
| attacking.bbox_width_m | 43.11 | 45.05 | **44.08** |
| attacking.length_m | 40.49 | 39.18 | **39.83** |
| attacking.nearest_mate_mean_m | 11.76 | 11.83 | **11.79** |
| attacking.nearest_mate_p10_m | 5.54 | 5.58 | **5.56** |
| attacking.pct_of_open_play | 52.62 | 47.38 | **50** |
| attacking.stretch_m | 18.76 | 18.75 | **18.75** |
| attacking.width_m | 43.11 | 45.05 | **44.08** |
| defending.anchor_dist_m.defender | 18.68 | 18.87 | **18.77** |
| defending.anchor_dist_m.forward | 25.45 | 26.21 | **25.83** |
| defending.anchor_dist_m.goalkeeper | 2.48 | 2.51 | **2.49** |
| defending.anchor_dist_m.midfielder | 16.76 | 16.74 | **16.75** |
| defending.anchor_dist_shape_m.defender | 16.61 | 17.09 | **16.85** |
| defending.anchor_dist_shape_m.forward | 19.59 | 18.20 | **18.89** |
| defending.anchor_dist_shape_m.midfielder | 10.96 | 9.48 | **10.22** |
| defending.bbox_area_m2 | 1460.8 | 1511.4 | **1486.1** |
| defending.bbox_depth_m | 37.25 | 36.76 | **37.01** |
| defending.bbox_width_m | 37.78 | 38.87 | **38.33** |
| defending.length_m | 37.25 | 36.76 | **37.01** |
| defending.line_x_std_m | 5.52 | 5.86 | **5.69** |
| defending.line_x_variance_m2 | 54.39 | 60.16 | **57.28** |
| defending.nearest_mate_mean_m | 10.65 | 10.70 | **10.68** |
| defending.nearest_mate_p10_m | 5.91 | 5.52 | **5.72** |
| defending.pct_of_open_play | 47.38 | 52.62 | **50** |
| defending.pct_outfield_behind_ball | 73.85 | 64.92 | **69.38** |
| defending.stretch_m | 16.73 | 16.74 | **16.73** |
| defending.swarm2_pct | 1.80 | 0.21 | **1.00** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.78 | 38.87 | **38.33** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 24.33 | 31 | **27.67** |
| counterpress_pct | 61.90 | 53.74 | **57.82** |
| forward_recovery_speed_mps_0_5s | 6.90 | 6.84 | **6.87** |
| forward_sprint_share_0_5s | 64.72 | 64.01 | **64.36** |
| forward_sprint_share_0_5s_7mps | 56.16 | 54.86 | **55.51** |
| forwards_staying_high_mean | 1.62 | 1.84 | **1.73** |
| in_shape_at_turnover_pct | 58.14 | 47.82 | **52.98** |
| mid_recovery_speed_mps_0_5s | 6.20 | 6.34 | **6.27** |
| mid_sprint_share_0_5s | 56.06 | 59.53 | **57.80** |
| mid_sprint_share_0_5s_7mps | 45.03 | 45.86 | **45.45** |
| outfield_stamina_end_permille | 917 | 921.4 | **919.2** |
| pct_outfield_behind_ball_at_3s | 77.08 | 72.08 | **74.58** |
| pct_outfield_behind_ball_at_6s | 74 | 67.66 | **70.83** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 12.86 | 10.90 | **11.88** |
| time_to_shape_s | 1.04 | 1.47 | **1.26** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 22.59 | 22.90 | **22.74** |
| time_to_shape_static_s | 0.62 | 1.12 | **0.87** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 17.05 | 15.63 | **16.34** |
| cluster_pct | 4.61 | 7.86 | **6.23** |
| depth_m | 39.86 | 37.77 | **38.82** |
| forward_options_mean | 0.43 | 0.63 | **0.53** |
| nearest_option_dist_m | 13.76 | 12.60 | **13.18** |
| open_options_mean | 3.16 | 3.60 | **3.38** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 65.52 | 68.97 | **67.25** |
| passes_completed_tracked | 111.7 | 122.7 | **117.2** |
| release_pass_completed_pct | 31.11 | 61.11 | **46.11** |
| releases_per_10min | 4 | 4.33 | **4.17** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1.33 | 0.33 | **0.83** |
| ticks_with_le1_option_pct | 25.66 | 22.88 | **24.27** |
| width_m | 43.12 | 44.38 | **43.75** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.88 | 9.95 | **9.91** |
| accel_gt10_pct | 34.97 | 35.23 | **35.10** |
| accel_mean_mps2 | 9.86 | 9.92 | **9.89** |
| class_time_pct.0 | 6.56 | 6.15 | **6.35** |
| class_time_pct.1 | 2.93 | 2.75 | **2.84** |
| class_time_pct.2 | 70.63 | 70.99 | **70.81** |
| class_time_pct.3 | 19.88 | 20.11 | **19.99** |
| dspeed_max_mps_per_tick | 6.85 | 6.48 | **6.67** |
| heading_change_p95_deg_per_tick_gt3mps | 3.97 | 3.83 | **3.90** |
| heading_change_pct.0_10 | 98.69 | 98.70 | **98.69** |
| heading_change_pct.10_45 | 1.31 | 1.29 | **1.30** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0 | **0.00** |
| heading_sign_flips_per_player_min | 6.27 | 6.20 | **6.23** |
| lateral_accel_mean_mps2 | 6.29 | 6.22 | **6.26** |
| reversals_per_player_min | 0.01 | 0 | **0.00** |
| side_flips_by_class.0_per_player_min | 91.55 | 98.98 | **95.26** |
| side_flips_by_class.0_share_pct | 38.49 | 39.28 | **38.88** |
| side_flips_by_class.1_per_player_min | 35.39 | 35.21 | **35.30** |
| side_flips_by_class.1_share_pct | 6.61 | 6.32 | **6.47** |
| side_flips_by_class.2_per_player_min | 9.75 | 9.70 | **9.73** |
| side_flips_by_class.2_share_pct | 44.43 | 44.53 | **44.48** |
| side_flips_by_class.3_per_player_min | 8.26 | 7.61 | **7.93** |
| side_flips_by_class.3_share_pct | 10.47 | 9.87 | **10.17** |
| side_flips_cause.desired_per_player_min | 5.95 | 6.28 | **6.12** |
| side_flips_cause.filter_per_player_min | 8.06 | 7.53 | **7.80** |
| side_flips_cause.limiter_per_player_min | 0.86 | 0.88 | **0.87** |
| side_flips_cause.sampler_per_player_min | 0.67 | 0.79 | **0.73** |
| side_flips_per_player_min | 15.54 | 15.48 | **15.51** |
| side_flips_schmitt_per_player_min | 34.02 | 32.58 | **33.30** |
| side_flips_speed_ge3_per_player_min | 17.76 | 17.74 | **17.75** |
| side_flips_speed_lt3_per_player_min | 9.44 | 9.03 | **9.23** |
| speed_oscillation_pct | 3.53 | 3.64 | **3.58** |
| turn_rate_mean_deg_per_s | 81.33 | 79.82 | **80.57** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.03 | 0.03 | **0.03** |
| any.events_per_min | 0.17 | 0.17 | **0.17** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.20 | 0.20 | **0.20** |
| any.ticks_per_min | 0.23 | 0.23 | **0.23** |
| correction_vel_corrected_p50_mps | 0.30 | 0.32 | **0.31** |
| correction_vel_corrected_p99_mps | 10.17 | 11.83 | **11.00** |
| correction_vel_corrected_pct | 0.06 | 0.07 | **0.07** |
| correction_vel_max_mps | 12.60 | 13.20 | **12.90** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.03 | 0.04 | **0.03** |
| opponent.depth_max_m | 0 | 0 | **0** |
| opponent.depth_mean_m | 0 | 0 | **0** |
| opponent.events_per_min | 0 | 0 | **0** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0 | 0 | **0** |
| teammate.depth_max_m | 0 | 0.07 | **0.04** |
| teammate.depth_mean_m | 0 | 0.03 | **0.02** |
| teammate.events_per_min | 0 | 0.17 | **0.08** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.20 | **0.10** |
| teammate.ticks_per_min | 0 | 0.23 | **0.12** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.33 | 7.33 | **7.33** |
| depth.mean_cm | 9.98 | 9.98 | **9.98** |
| depth.restart_onset_episodes_per_10min | 1.67 | 1.67 | **1.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1.33 | 1.33 | **1.33** |
| depth.ticks_gt5cm_per_10min | 1.67 | 1.67 | **1.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 38.31 | 39.69 | **39.00** |
| dual_chaser_pct_of_loose | 13.35 | 16.45 | **14.90** |
| dual_chaser_ticks_per_min | 317.6 | 391.3 | **354.5** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.14 | 0.11 | **0.13** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 25.67 | 23 | **24.33** |
| headers_clear | 0.67 | 1 | **0.83** |
| headers_pass | 21.67 | 20.33 | **21** |
| headers_shot | 3.33 | 1.67 | **2.50** |
| jumps_gk | 1.33 | 3.67 | **2.50** |
| jumps_outfield | 59 | 61.33 | **60.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.83 | 37.01 | 31-46 |
| width_m | 44.08 | 38.33 | 35-48 |
| stretch_m | 18.75 (outside) | 16.73 (outside) | 7-16 |
| nearest_mate_mean_m | 11.79 | 10.68 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.56 | 5.72 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 professional vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `90dfaa7325e2a733` | |
| 2 | `a3e65efd4530046d` | |
| 3 | `d72faef82ec6e7c3` | |

Match meta (mean over seeds): goals_total = 1.33, open_play_minutes = 10, open_play_pct_of_ticks = 97.28, shots_total = 10.33, ticks_simulated = 37006.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 2.67 | 1.33 | **2** |
| goals | 0.33 | 1 | **0.67** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 79.62 | 79.26 | **79.44** |
| possession_pct | 50.84 | 49.16 | **50** |
| shots | 4.67 | 5.67 | **5.17** |
| shots_on_target | 2.33 | 1.67 | **2** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 4.67 | 5.67 | **5.17** |
| goals_per_shot | 0.06 | 0.20 | **0.13** |
| mean_distance_m | 15.21 | 13.54 | **14.37** |
| outside_box_pct | 0 | 7.41 | **3.70** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 4.67 | 5.67 | **5.17** |
| sot_pct | 45.56 | 27.78 | **36.67** |
| xg | 0.56 | 1.03 | **0.79** |
| xg_per_10min | 0.56 | 1.03 | **0.79** |
| xg_per_shot | 0.11 | 0.21 | **0.16** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 151.7 | 178.3 | **165** |
| clearances_per_10min | 5 | 4 | **4.50** |
| completion.ground_pct | 92.39 | 92.40 | **92.39** |
| completion.lofted_pct | 35.61 | 36.94 | **36.27** |
| completion.switch_pct | 0 | 33.33 | **16.67** |
| completion.through_pct | 87.86 | 84.07 | **85.96** |
| completion_pct | 75.32 | 75.87 | **75.60** |
| forward_share_pct | 61.70 | 63.22 | **62.46** |
| ground_share_pct | 33.81 | 44.47 | **39.14** |
| intercepted_pct | 20.03 | 19.99 | **20.01** |
| lofted_share_pct | 26.52 | 25.24 | **25.88** |
| mean_length_m | 16.27 | 16.59 | **16.43** |
| restart_passes_per_10min | 9.33 | 5 | **7.17** |
| switch_share_pct | 0.43 | 0.93 | **0.68** |
| through_share_pct | 39.67 | 30.28 | **34.98** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 26.33 | 27 | **26.67** |
| interceptions_per_10min | 35.67 | 30.33 | **33** |
| tackle_attempts_per_10min | 12.67 | 24.33 | **18.50** |
| tackle_success_pct | 64.35 | 77.42 | **70.88** |
| tackles_won_per_10min | 8 | 18.33 | **13.17** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.30 | 0.41 | **0.36** |
| closing_down_median_s | 0.02 | 0.13 | **0.07** |
| closing_down_unpressed_pct | 59.36 | 51.26 | **55.31** |
| pressure_share_pct | 23.65 | 25.95 | **24.80** |
| receptions_per_10min | 189 | 167.3 | **178.2** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 2.38 | **1.19** |
| goals_within_10s_per_10min | 0 | 0.33 | **0.17** |
| high_turnovers_won_per_10min | 11 | 12 | **11.50** |
| shot_pct_of_high_turnovers | 6.83 | 12.61 | **9.72** |
| shots_within_10s_per_10min | 1 | 2.33 | **1.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 1.33 | **1** |
| blue_cards | 0 | 0 | **0** |
| fouls | 2.67 | 1.33 | **2** |
| fouls.challenge_per_10min | 1.67 | 1.33 | **1.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 1 | 0 | **0.50** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 2.67 | 1.33 | **2** |
| fouls_per_yellow | 2 | 2 | **2** |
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
| carrier_episodes_per_10min | 19 | 9.33 | **14.17** |
| controlled_player_episodes_per_10min | 106 | 106.3 | **106.2** |
| episodes_per_10min | 143.7 | 143.7 | **143.7** |
| initiated_per_10min | 67.67 | 76 | **71.83** |
| off_ball_episodes_per_10min | 115.3 | 115.3 | **115.3** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 75 | 9.52 | **42.26** |
| catches | 0.67 | 0.67 | **0.67** |
| claims_non_save | 0.33 | 0 | **0.17** |
| dive.count | 3 | 3.67 | **3.33** |
| dive.down_max_ticks | 34.67 | 50 | **42.33** |
| dive.down_mean_ticks | 18.89 | 34 | **26.44** |
| dive.duration_max_ticks | 43 | 78.33 | **60.67** |
| dive.duration_mean_ticks | 29.92 | 50.28 | **40.10** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 36.11 | 5.56 | **20.83** |
| dive.live_ball_down.airborne_ticks_per_10min | 30.33 | 63.67 | **47** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 35 | 70 | **52.50** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 0 | 12.67 | **6.33** |
| dive.live_ball_down_ticks | 35 | 82.67 | **58.83** |
| dive.live_ball_down_ticks_per_10min | 35 | 82.67 | **58.83** |
| dive.per_10min | 3 | 3.67 | **3.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 62.42 | 91.56 | **76.99** |
| excursion_mean_s | 1.21 | 0.86 | **1.04** |
| excursions_gt1s_per_10min | 2 | 0.33 | **1.17** |
| gathers | 1 | 0.67 | **0.83** |
| goals_conceded | 1 | 0.33 | **0.67** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 0.33 | **0.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.94 | 0.21 | **0.57** |
| hands.hold_mean_s | 1.29 | 0.54 | **0.91** |
| hands.holds | 1 | 0.67 | **0.83** |
| line_dist_at_conceded_shot_mean_m | 2.93 | 1.26 | **2.10** |
| line_dist_max_m | 7.41 | 9.08 | **8.24** |
| line_dist_mean_m | 4.53 | 4.58 | **4.56** |
| parries | 0.33 | 2 | **1.17** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.70 | 0.32 | **0.51** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 3 | 2.33 | **2.67** |
| rush_per_10min | 3 | 2.33 | **2.67** |
| saves | 1 | 3.33 | **2.17** |
| tips_over | 0 | 0.67 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.68 | 20.77 | **19.72** |
| attacking.anchor_dist_m.forward | 22.30 | 22.51 | **22.41** |
| attacking.anchor_dist_m.goalkeeper | 2.22 | 2.25 | **2.24** |
| attacking.anchor_dist_m.midfielder | 14.57 | 17.02 | **15.80** |
| attacking.anchor_dist_shape_m.defender | 15.37 | 16.20 | **15.78** |
| attacking.anchor_dist_shape_m.forward | 16.63 | 17.16 | **16.89** |
| attacking.anchor_dist_shape_m.midfielder | 7.47 | 10.64 | **9.06** |
| attacking.bbox_area_m2 | 1743.3 | 1828.1 | **1785.7** |
| attacking.bbox_depth_m | 39.58 | 39.44 | **39.51** |
| attacking.bbox_width_m | 42.93 | 44.90 | **43.92** |
| attacking.length_m | 39.58 | 39.44 | **39.51** |
| attacking.nearest_mate_mean_m | 11.75 | 11.99 | **11.87** |
| attacking.nearest_mate_p10_m | 6.04 | 5.76 | **5.90** |
| attacking.pct_of_open_play | 48.64 | 51.36 | **50** |
| attacking.stretch_m | 18.61 | 18.85 | **18.73** |
| attacking.width_m | 42.93 | 44.90 | **43.92** |
| defending.anchor_dist_m.defender | 17.00 | 18.69 | **17.85** |
| defending.anchor_dist_m.forward | 26.06 | 24.94 | **25.50** |
| defending.anchor_dist_m.goalkeeper | 2.50 | 2.48 | **2.49** |
| defending.anchor_dist_m.midfielder | 15.65 | 17.25 | **16.45** |
| defending.anchor_dist_shape_m.defender | 15.75 | 16.50 | **16.12** |
| defending.anchor_dist_shape_m.forward | 18.11 | 18.38 | **18.24** |
| defending.anchor_dist_shape_m.midfielder | 7.63 | 10.32 | **8.97** |
| defending.bbox_area_m2 | 1371.7 | 1428.4 | **1400.0** |
| defending.bbox_depth_m | 35.75 | 35.61 | **35.68** |
| defending.bbox_width_m | 36.97 | 38.35 | **37.66** |
| defending.length_m | 35.75 | 35.61 | **35.68** |
| defending.line_x_std_m | 5.00 | 5.08 | **5.04** |
| defending.line_x_variance_m2 | 46.47 | 46.21 | **46.34** |
| defending.nearest_mate_mean_m | 10.51 | 10.55 | **10.53** |
| defending.nearest_mate_p10_m | 6.16 | 5.56 | **5.86** |
| defending.pct_of_open_play | 51.36 | 48.64 | **50** |
| defending.pct_outfield_behind_ball | 71.09 | 69.07 | **70.08** |
| defending.stretch_m | 16.30 | 16.40 | **16.35** |
| defending.swarm2_pct | 0.05 | 2.15 | **1.10** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 36.97 | 38.35 | **37.66** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 31.67 | 26.33 | **29** |
| counterpress_pct | 50.98 | 67.98 | **59.48** |
| forward_recovery_speed_mps_0_5s | 6.76 | 7.04 | **6.90** |
| forward_sprint_share_0_5s | 63.21 | 67.22 | **65.21** |
| forward_sprint_share_0_5s_7mps | 54.43 | 59.00 | **56.72** |
| forwards_staying_high_mean | 1.76 | 1.81 | **1.79** |
| in_shape_at_turnover_pct | 59.70 | 52.87 | **56.28** |
| mid_recovery_speed_mps_0_5s | 6.12 | 6.16 | **6.14** |
| mid_sprint_share_0_5s | 54.40 | 53.83 | **54.11** |
| mid_sprint_share_0_5s_7mps | 42.65 | 42.28 | **42.46** |
| outfield_stamina_end_permille | 889.1 | 876.9 | **883** |
| pct_outfield_behind_ball_at_3s | 73.00 | 67.22 | **70.11** |
| pct_outfield_behind_ball_at_6s | 71.96 | 75.24 | **73.60** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 8.35 | 20.49 | **14.42** |
| time_to_shape_s | 0.84 | 0.84 | **0.84** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 21.47 | 32.95 | **27.21** |
| time_to_shape_static_s | 0.57 | 0.88 | **0.73** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 17.60 | 17.17 | **17.38** |
| cluster_pct | 5.78 | 6.78 | **6.28** |
| depth_m | 38.71 | 38.33 | **38.52** |
| forward_options_mean | 0.53 | 0.59 | **0.56** |
| nearest_option_dist_m | 13.37 | 12.67 | **13.02** |
| open_options_mean | 3.26 | 3.51 | **3.38** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 65.97 | 71.44 | **68.71** |
| passes_completed_tracked | 114.7 | 136.3 | **125.5** |
| release_pass_completed_pct | 14.29 | 13.23 | **13.76** |
| releases_per_10min | 4.67 | 6.67 | **5.67** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 0.67 | 0.33 | **0.50** |
| ticks_with_le1_option_pct | 25.83 | 21.22 | **23.52** |
| width_m | 42.37 | 44.69 | **43.53** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.24 | 10.29 | **10.26** |
| accel_gt10_pct | 36.11 | 36.40 | **36.25** |
| accel_mean_mps2 | 10.20 | 10.27 | **10.24** |
| class_time_pct.0 | 6.26 | 6.43 | **6.34** |
| class_time_pct.1 | 2.93 | 3.18 | **3.06** |
| class_time_pct.2 | 71.09 | 70.94 | **71.01** |
| class_time_pct.3 | 19.72 | 19.45 | **19.59** |
| dspeed_max_mps_per_tick | 6.47 | 6.73 | **6.60** |
| heading_change_p95_deg_per_tick_gt3mps | 3.81 | 3.84 | **3.82** |
| heading_change_pct.0_10 | 98.66 | 98.62 | **98.64** |
| heading_change_pct.10_45 | 1.33 | 1.37 | **1.35** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.35 | 6.72 | **6.54** |
| lateral_accel_mean_mps2 | 6.20 | 6.23 | **6.21** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 97.77 | 102.8 | **100.3** |
| side_flips_by_class.0_share_pct | 37.80 | 39.39 | **38.59** |
| side_flips_by_class.1_per_player_min | 34.04 | 35.07 | **34.56** |
| side_flips_by_class.1_share_pct | 6.15 | 6.66 | **6.40** |
| side_flips_by_class.2_per_player_min | 10.31 | 10.35 | **10.33** |
| side_flips_by_class.2_share_pct | 45.32 | 43.70 | **44.51** |
| side_flips_by_class.3_per_player_min | 8.84 | 8.92 | **8.88** |
| side_flips_by_class.3_share_pct | 10.73 | 10.25 | **10.49** |
| side_flips_cause.desired_per_player_min | 6.47 | 6.59 | **6.53** |
| side_flips_cause.filter_per_player_min | 8.27 | 8.43 | **8.35** |
| side_flips_cause.limiter_per_player_min | 0.72 | 0.92 | **0.82** |
| side_flips_cause.sampler_per_player_min | 0.73 | 0.85 | **0.79** |
| side_flips_per_player_min | 16.19 | 16.79 | **16.49** |
| side_flips_schmitt_per_player_min | 36.05 | 35.57 | **35.81** |
| side_flips_speed_ge3_per_player_min | 17.99 | 18.43 | **18.21** |
| side_flips_speed_lt3_per_player_min | 10.29 | 11.33 | **10.81** |
| speed_oscillation_pct | 3.56 | 3.64 | **3.60** |
| turn_rate_mean_deg_per_s | 81.34 | 81.10 | **81.22** |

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
| correction_vel_corrected_p50_mps | 0.31 | 0.32 | **0.31** |
| correction_vel_corrected_p99_mps | 12.72 | 11.47 | **12.10** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 13.67 | 12.04 | **12.86** |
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
| depth.mean_cm | 14.19 | 14.19 | **14.19** |
| depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 37.65 | 39.64 | **38.65** |
| dual_chaser_pct_of_loose | 14.45 | 16.24 | **15.35** |
| dual_chaser_ticks_per_min | 337.8 | 379.5 | **358.7** |
| engagers3_pct_of_carrier_ticks | 0.04 | 0.05 | **0.04** |
| engagers3_ticks_per_min | 0.27 | 0.40 | **0.33** |
| mark_steal_per_defender_min | 0.18 | 0.11 | **0.14** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 29 | 24 | **26.50** |
| headers_clear | 0.67 | 1.67 | **1.17** |
| headers_pass | 25 | 20 | **22.50** |
| headers_shot | 3.33 | 2.33 | **2.83** |
| jumps_gk | 2.33 | 3 | **2.67** |
| jumps_outfield | 59.67 | 59.33 | **59.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.51 | 35.68 | 31-46 |
| width_m | 43.92 | 37.66 | 35-48 |
| stretch_m | 18.73 (outside) | 16.35 (outside) | 7-16 |
| nearest_mate_mean_m | 11.87 | 10.53 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.90 | 5.86 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 legendary vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `2bf3aeb73ad7daac` | |
| 2 | `2a26392c2c43225a` | |
| 3 | `6d00dffc98c06b79` | |

Match meta (mean over seeds): goals_total = 1, open_play_minutes = 10, open_play_pct_of_ticks = 97.40, shots_total = 7, ticks_simulated = 36964.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 2.33 | 2 | **2.17** |
| goals | 1 | 0 | **0.50** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 80.02 | 80.39 | **80.20** |
| possession_pct | 55.20 | 44.80 | **50** |
| shots | 5 | 2 | **3.50** |
| shots_on_target | 2 | 1 | **1.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5 | 2 | **3.50** |
| goals_per_shot | 0.16 | 0 | **0.08** |
| mean_distance_m | 11.73 | 14.61 | **13.17** |
| outside_box_pct | 0 | 16.67 | **8.33** |
| penalties | 1 | 0 | **0.50** |
| per_10min | 5 | 2 | **3.50** |
| sot_pct | 34.29 | 50 | **42.14** |
| xg | 1.57 | 0.25 | **0.91** |
| xg_per_10min | 1.57 | 0.25 | **0.91** |
| xg_per_shot | 0.30 | 0.12 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 177 | 168.3 | **172.7** |
| clearances_per_10min | 4 | 3.33 | **3.67** |
| completion.ground_pct | 90.76 | 89.28 | **90.02** |
| completion.lofted_pct | 31.28 | 32.04 | **31.66** |
| completion.switch_pct | 66.67 | 33.33 | **50** |
| completion.through_pct | 90.05 | 93.88 | **91.96** |
| completion_pct | 77.02 | 76.63 | **76.82** |
| forward_share_pct | 56.87 | 61.56 | **59.22** |
| ground_share_pct | 46.02 | 42.57 | **44.30** |
| intercepted_pct | 18.26 | 18.64 | **18.45** |
| lofted_share_pct | 22.61 | 24.77 | **23.69** |
| mean_length_m | 15.95 | 15.83 | **15.89** |
| restart_passes_per_10min | 7.67 | 7.67 | **7.67** |
| switch_share_pct | 0.58 | 0.59 | **0.59** |
| through_share_pct | 31.37 | 32.66 | **32.02** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 24 | 23 | **23.50** |
| interceptions_per_10min | 31.33 | 32 | **31.67** |
| tackle_attempts_per_10min | 26.67 | 24 | **25.33** |
| tackle_success_pct | 75.12 | 64.02 | **69.57** |
| tackles_won_per_10min | 20 | 15.33 | **17.67** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.25 | 0.37 | **0.31** |
| closing_down_median_s | 0.02 | 0.07 | **0.04** |
| closing_down_unpressed_pct | 57.88 | 55.60 | **56.74** |
| pressure_share_pct | 27.38 | 25.84 | **26.61** |
| receptions_per_10min | 186 | 193 | **189.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 0 | **0** |
| goals_within_10s_per_10min | 0 | 0 | **0** |
| high_turnovers_won_per_10min | 11.67 | 11.67 | **11.67** |
| shot_pct_of_high_turnovers | 7.87 | 15.72 | **11.79** |
| shots_within_10s_per_10min | 1 | 1.67 | **1.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 1.33 | **1.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 2.33 | 2 | **2.17** |
| fouls.challenge_per_10min | 1.67 | 1.67 | **1.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.67 | 0.33 | **0.50** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 2.33 | 2 | **2.17** |
| fouls_per_yellow | 2.50 | 2 | **2.25** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 1 | 0 | **0.50** |
| penalties_conceded | 0 | 1 | **0.50** |
| red_cards | 0 | 0.33 | **0.17** |
| red_cards_per_10min | 0 | 0.33 | **0.17** |
| yellow_cards | 0.67 | 1 | **0.83** |
| yellow_cards_per_10min | 0.67 | 1 | **0.83** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 16 | 21.33 | **18.67** |
| controlled_player_episodes_per_10min | 108.3 | 114.3 | **111.3** |
| episodes_per_10min | 150.3 | 150.3 | **150.3** |
| initiated_per_10min | 73.33 | 77 | **75.17** |
| off_ball_episodes_per_10min | 113 | 113 | **113** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 100 | 83.33 | **91.67** |
| catches | 1 | 1.33 | **1.17** |
| claims_non_save | 0.33 | 0 | **0.17** |
| dive.count | 1.33 | 2.67 | **2** |
| dive.down_max_ticks | 36 | 19.33 | **27.67** |
| dive.down_mean_ticks | 44.25 | 18.33 | **31.29** |
| dive.duration_max_ticks | 56 | 22 | **39** |
| dive.duration_mean_ticks | 65.25 | 23.97 | **44.61** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 0 | 13.33 | **6.67** |
| dive.live_ball_down.airborne_ticks_per_10min | 22.33 | 22.67 | **22.50** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 22.33 | 23.33 | **22.83** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 0 | 2.33 | **1.17** |
| dive.live_ball_down_ticks | 22.33 | 25.67 | **24** |
| dive.live_ball_down_ticks_per_10min | 22.33 | 25.67 | **24** |
| dive.per_10min | 1.33 | 2.67 | **2** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 128.2 | 51.03 | **89.64** |
| excursion_mean_s | 0.65 | 1.09 | **0.87** |
| excursions_gt1s_per_10min | 0.67 | 2 | **1.33** |
| gathers | 1.33 | 1.33 | **1.33** |
| goals_conceded | 0 | 1 | **0.50** |
| goals_conceded_gk_gt3m_off_line | 0 | 0.33 | **0.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.70 | 1.19 | **1.44** |
| hands.hold_mean_s | 2.21 | 1.01 | **1.61** |
| hands.holds | 1.33 | 1.33 | **1.33** |
| line_dist_at_conceded_shot_mean_m | 0 | 0.57 | **0.29** |
| line_dist_max_m | 7.19 | 7.88 | **7.53** |
| line_dist_mean_m | 4.62 | 4.57 | **4.59** |
| parries | 0 | 0.67 | **0.33** |
| parry_central_rest_pct | NaN | 0 | **0** |
| pct_outside_6yd | 0.25 | 1.02 | **0.64** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 2 | 5.67 | **3.83** |
| rush_per_10min | 2 | 5.67 | **3.83** |
| saves | 1 | 2 | **1.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.47 | 19.39 | **18.93** |
| attacking.anchor_dist_m.forward | 20.59 | 22.60 | **21.60** |
| attacking.anchor_dist_m.goalkeeper | 2.22 | 2.25 | **2.23** |
| attacking.anchor_dist_m.midfielder | 15.93 | 16.43 | **16.18** |
| attacking.anchor_dist_shape_m.defender | 14.49 | 17.11 | **15.80** |
| attacking.anchor_dist_shape_m.forward | 16.02 | 16.84 | **16.43** |
| attacking.anchor_dist_shape_m.midfielder | 10.89 | 10.66 | **10.78** |
| attacking.bbox_area_m2 | 1818.2 | 1694.1 | **1756.1** |
| attacking.bbox_depth_m | 40.63 | 37.33 | **38.98** |
| attacking.bbox_width_m | 43.85 | 43.90 | **43.88** |
| attacking.length_m | 40.63 | 37.33 | **38.98** |
| attacking.nearest_mate_mean_m | 11.93 | 11.48 | **11.70** |
| attacking.nearest_mate_p10_m | 6.18 | 5.34 | **5.76** |
| attacking.pct_of_open_play | 51.72 | 48.28 | **50** |
| attacking.stretch_m | 18.95 | 18.14 | **18.54** |
| attacking.width_m | 43.85 | 43.90 | **43.88** |
| defending.anchor_dist_m.defender | 17.29 | 18.28 | **17.79** |
| defending.anchor_dist_m.forward | 22.87 | 24.42 | **23.65** |
| defending.anchor_dist_m.goalkeeper | 2.46 | 2.55 | **2.51** |
| defending.anchor_dist_m.midfielder | 15.36 | 16.92 | **16.14** |
| defending.anchor_dist_shape_m.defender | 15.16 | 17.55 | **16.36** |
| defending.anchor_dist_shape_m.forward | 17.08 | 17.94 | **17.51** |
| defending.anchor_dist_shape_m.midfielder | 10.19 | 10.97 | **10.58** |
| defending.bbox_area_m2 | 1473.1 | 1335.9 | **1404.5** |
| defending.bbox_depth_m | 37.28 | 33.72 | **35.50** |
| defending.bbox_width_m | 38.10 | 37.88 | **37.99** |
| defending.length_m | 37.28 | 33.72 | **35.50** |
| defending.line_x_std_m | 5.57 | 4.93 | **5.25** |
| defending.line_x_variance_m2 | 53.12 | 41.46 | **47.29** |
| defending.nearest_mate_mean_m | 10.70 | 10.12 | **10.41** |
| defending.nearest_mate_p10_m | 5.61 | 5.04 | **5.32** |
| defending.pct_of_open_play | 48.28 | 51.72 | **50** |
| defending.pct_outfield_behind_ball | 72.73 | 69.29 | **71.01** |
| defending.stretch_m | 16.88 | 15.77 | **16.32** |
| defending.swarm2_pct | 3.23 | 1.31 | **2.27** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 38.10 | 37.88 | **37.99** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 31 | 32 | **31.50** |
| counterpress_pct | 59.17 | 53.26 | **56.22** |
| forward_recovery_speed_mps_0_5s | 7.17 | 6.87 | **7.02** |
| forward_sprint_share_0_5s | 69.89 | 65.08 | **67.48** |
| forward_sprint_share_0_5s_7mps | 61.56 | 56.16 | **58.86** |
| forwards_staying_high_mean | 1.56 | 1.57 | **1.56** |
| in_shape_at_turnover_pct | 61.97 | 56.85 | **59.41** |
| mid_recovery_speed_mps_0_5s | 6.23 | 6.16 | **6.20** |
| mid_sprint_share_0_5s | 55.61 | 54.62 | **55.11** |
| mid_sprint_share_0_5s_7mps | 44.69 | 42.98 | **43.84** |
| outfield_stamina_end_permille | 876.7 | 869.6 | **873.1** |
| pct_outfield_behind_ball_at_3s | 72.49 | 72.51 | **72.50** |
| pct_outfield_behind_ball_at_6s | 78.06 | 75.92 | **76.99** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 14.78 | 13.24 | **14.01** |
| time_to_shape_s | 0.85 | 1.03 | **0.94** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 18.73 | 27.55 | **23.14** |
| time_to_shape_static_s | 0.69 | 0.70 | **0.69** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.61 | 15.22 | **16.92** |
| cluster_pct | 5.24 | 6.21 | **5.72** |
| depth_m | 40.11 | 36.85 | **38.48** |
| forward_options_mean | 0.51 | 0.57 | **0.54** |
| nearest_option_dist_m | 13.04 | 13.01 | **13.03** |
| open_options_mean | 3.16 | 3.31 | **3.23** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 69.88 | 71.67 | **70.77** |
| passes_completed_tracked | 136.7 | 129 | **132.8** |
| release_pass_completed_pct | 19.44 | 27.78 | **23.61** |
| releases_per_10min | 7 | 3.33 | **5.17** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0 | 0.33 | **0.17** |
| ticks_with_le1_option_pct | 28.13 | 27.11 | **27.62** |
| width_m | 43.56 | 43.48 | **43.52** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.45 | 10.55 | **10.50** |
| accel_gt10_pct | 37.27 | 37.48 | **37.38** |
| accel_mean_mps2 | 10.41 | 10.51 | **10.46** |
| class_time_pct.0 | 6.58 | 6.30 | **6.44** |
| class_time_pct.1 | 3.27 | 3.63 | **3.45** |
| class_time_pct.2 | 69.94 | 72.63 | **71.28** |
| class_time_pct.3 | 20.22 | 17.44 | **18.83** |
| dspeed_max_mps_per_tick | 6.51 | 6.74 | **6.63** |
| heading_change_p95_deg_per_tick_gt3mps | 3.83 | 3.82 | **3.83** |
| heading_change_pct.0_10 | 98.63 | 98.59 | **98.61** |
| heading_change_pct.10_45 | 1.36 | 1.40 | **1.38** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.49 | 6.82 | **6.66** |
| lateral_accel_mean_mps2 | 6.38 | 6.36 | **6.37** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 94.70 | 99.37 | **97.03** |
| side_flips_by_class.0_share_pct | 37.69 | 36.60 | **37.15** |
| side_flips_by_class.1_per_player_min | 36.87 | 36.78 | **36.82** |
| side_flips_by_class.1_share_pct | 7.28 | 7.79 | **7.54** |
| side_flips_by_class.2_per_player_min | 10.36 | 10.86 | **10.61** |
| side_flips_by_class.2_share_pct | 43.85 | 45.98 | **44.92** |
| side_flips_by_class.3_per_player_min | 9.14 | 9.43 | **9.28** |
| side_flips_by_class.3_share_pct | 11.17 | 9.63 | **10.40** |
| side_flips_cause.desired_per_player_min | 6.19 | 6.34 | **6.26** |
| side_flips_cause.filter_per_player_min | 8.54 | 8.96 | **8.75** |
| side_flips_cause.limiter_per_player_min | 0.89 | 1.04 | **0.96** |
| side_flips_cause.sampler_per_player_min | 0.90 | 0.80 | **0.85** |
| side_flips_per_player_min | 16.52 | 17.14 | **16.83** |
| side_flips_schmitt_per_player_min | 36.49 | 37.08 | **36.78** |
| side_flips_speed_ge3_per_player_min | 18.26 | 18.77 | **18.51** |
| side_flips_speed_lt3_per_player_min | 10.64 | 11.20 | **10.92** |
| speed_oscillation_pct | 3.56 | 3.72 | **3.64** |
| turn_rate_mean_deg_per_s | 82.48 | 81.87 | **82.17** |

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
| correction_vel_corrected_p99_mps | 12.50 | 12.83 | **12.66** |
| correction_vel_corrected_pct | 0.06 | 0.07 | **0.06** |
| correction_vel_max_mps | 13.50 | 14.38 | **13.94** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.03 | 0.04 | **0.04** |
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
| cruise_over72_pct | 39.69 | 41.45 | **40.57** |
| dual_chaser_pct_of_loose | 14.62 | 16.80 | **15.71** |
| dual_chaser_ticks_per_min | 343.9 | 395.8 | **369.9** |
| engagers3_pct_of_carrier_ticks | 0 | 0.06 | **0.03** |
| engagers3_ticks_per_min | 0 | 0.43 | **0.22** |
| mark_steal_per_defender_min | 0.17 | 0.26 | **0.21** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 20.67 | 23.67 | **22.17** |
| headers_clear | 0 | 0.67 | **0.33** |
| headers_pass | 20 | 21.67 | **20.83** |
| headers_shot | 0.67 | 1.33 | **1** |
| jumps_gk | 1.33 | 2 | **1.67** |
| jumps_outfield | 49.67 | 52.67 | **51.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 38.98 | 35.50 | 31-46 |
| width_m | 43.88 | 37.99 | 35-48 |
| stretch_m | 18.54 (outside) | 16.32 (outside) | 7-16 |
| nearest_mate_mean_m | 11.70 | 10.41 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.76 | 5.32 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 world_class vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `195666b612e2f2ba` | |
| 2 | `e8d4fcd45d5591b8` | |
| 3 | `607dcdce4a62e16c` | |

Match meta (mean over seeds): goals_total = 1.33, open_play_minutes = 10.00, open_play_pct_of_ticks = 97.23, shots_total = 7, ticks_simulated = 37031.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 2.33 | 2 | **2.17** |
| goals | 0.67 | 0.67 | **0.67** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 78.50 | 78.14 | **78.32** |
| possession_pct | 52.52 | 47.48 | **50** |
| shots | 4 | 3 | **3.50** |
| shots_on_target | 1.67 | 2.33 | **2** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 4 | 3 | **3.50** |
| goals_per_shot | 0.37 | 0.25 | **0.31** |
| mean_distance_m | 11.72 | 12.17 | **11.95** |
| outside_box_pct | 11.11 | 0 | **5.56** |
| penalties | 0.33 | 0.33 | **0.33** |
| per_10min | 4.00 | 3.00 | **3.50** |
| sot_pct | 61.11 | 80.56 | **70.83** |
| xg | 0.89 | 0.71 | **0.80** |
| xg_per_10min | 0.89 | 0.71 | **0.80** |
| xg_per_shot | 0.39 | 0.23 | **0.31** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 166.3 | 181.0 | **173.6** |
| clearances_per_10min | 5.33 | 5.00 | **5.17** |
| completion.ground_pct | 85.79 | 89.61 | **87.70** |
| completion.lofted_pct | 35.71 | 28.78 | **32.25** |
| completion.switch_pct | 75 | 100 | **87.50** |
| completion.through_pct | 93.48 | 92.26 | **92.87** |
| completion_pct | 76.09 | 74.96 | **75.52** |
| forward_share_pct | 61.63 | 59.39 | **60.51** |
| ground_share_pct | 44.73 | 38.91 | **41.82** |
| intercepted_pct | 19.12 | 21.19 | **20.15** |
| lofted_share_pct | 24.27 | 25.53 | **24.90** |
| mean_length_m | 15.42 | 15.88 | **15.65** |
| restart_passes_per_10min | 6.00 | 8.33 | **7.17** |
| switch_share_pct | 0.62 | 0.18 | **0.40** |
| through_share_pct | 31.00 | 35.56 | **33.28** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 30.66 | 25.00 | **27.83** |
| interceptions_per_10min | 38.33 | 31.66 | **34.99** |
| tackle_attempts_per_10min | 20.00 | 30.00 | **25.00** |
| tackle_success_pct | 63.06 | 65.08 | **64.07** |
| tackles_won_per_10min | 12.66 | 19.66 | **16.16** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.28 | 0.36 | **0.32** |
| closing_down_median_s | 0.01 | 0.08 | **0.04** |
| closing_down_unpressed_pct | 55.36 | 54.15 | **54.76** |
| pressure_share_pct | 29.12 | 27.19 | **28.15** |
| receptions_per_10min | 193.0 | 184.3 | **188.6** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 2.56 | 0 | **1.28** |
| goals_within_10s_per_10min | 0.33 | 0 | **0.17** |
| high_turnovers_won_per_10min | 13.33 | 8.00 | **10.66** |
| shot_pct_of_high_turnovers | 12.82 | 3.03 | **7.93** |
| shots_within_10s_per_10min | 2.00 | 0.33 | **1.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 1.33 | **1.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 2.33 | 2 | **2.17** |
| fouls.challenge_per_10min | 1.67 | 1.67 | **1.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0 | **0.17** |
| fouls.impeding_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 2.33 | 2.00 | **2.17** |
| fouls_per_yellow | 5 | 1.75 | **3.38** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.33 | 0.33 | **0.33** |
| penalties_conceded | 0.33 | 0.33 | **0.33** |
| red_cards | 0 | 0.33 | **0.17** |
| red_cards_per_10min | 0 | 0.33 | **0.17** |
| yellow_cards | 0.33 | 1 | **0.67** |
| yellow_cards_per_10min | 0.33 | 1.00 | **0.67** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 21.00 | 20.33 | **20.66** |
| controlled_player_episodes_per_10min | 119.3 | 115.6 | **117.5** |
| episodes_per_10min | 157.0 | 157.0 | **157.0** |
| initiated_per_10min | 81.99 | 74.99 | **78.49** |
| off_ball_episodes_per_10min | 115.6 | 115.6 | **115.6** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 72.22 | 66.67 | **69.44** |
| catches | 1.33 | 1 | **1.17** |
| claims_non_save | 0.33 | 0.33 | **0.33** |
| dive.count | 2.33 | 1 | **1.67** |
| dive.down_max_ticks | 49.67 | 17 | **33.33** |
| dive.down_mean_ticks | 40.44 | 14.75 | **27.60** |
| dive.duration_max_ticks | 75 | 34.33 | **54.67** |
| dive.duration_mean_ticks | 58 | 36.50 | **47.25** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 11.11 | 0 | **5.56** |
| dive.live_ball_down.airborne_ticks_per_10min | 21.33 | 4.67 | **13.00** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 21.66 | 5 | **13.33** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 0.67 | 1.33 | **1** |
| dive.live_ball_down_ticks | 22.33 | 6.33 | **14.33** |
| dive.live_ball_down_ticks_per_10min | 22.33 | 6.33 | **14.33** |
| dive.per_10min | 2.33 | 1.00 | **1.67** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 114.2 | 77.50 | **95.86** |
| excursion_mean_s | 1.00 | 1.19 | **1.09** |
| excursions_gt1s_per_10min | 1.33 | 2.00 | **1.67** |
| gathers | 1.67 | 1.33 | **1.50** |
| goals_conceded | 0.67 | 0.67 | **0.67** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 0.33 | **0.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.18 | 0.75 | **1.46** |
| hands.hold_mean_s | 1.66 | 0.80 | **1.23** |
| hands.holds | 1.67 | 1.33 | **1.50** |
| line_dist_at_conceded_shot_mean_m | 1.40 | 1.45 | **1.42** |
| line_dist_max_m | 7.49 | 7.71 | **7.60** |
| line_dist_mean_m | 4.56 | 4.63 | **4.60** |
| parries | 0.67 | 0.67 | **0.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.42 | 0.77 | **0.59** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 3 | 4 | **3.50** |
| rush_per_10min | 3.00 | 4.00 | **3.50** |
| saves | 2 | 1.67 | **1.83** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.14 | 21.58 | **19.86** |
| attacking.anchor_dist_m.forward | 21.80 | 23.59 | **22.70** |
| attacking.anchor_dist_m.goalkeeper | 2.25 | 2.25 | **2.25** |
| attacking.anchor_dist_m.midfielder | 16.15 | 16.88 | **16.52** |
| attacking.anchor_dist_shape_m.defender | 15.27 | 18.60 | **16.94** |
| attacking.anchor_dist_shape_m.forward | 17.03 | 18.73 | **17.88** |
| attacking.anchor_dist_shape_m.midfielder | 11.06 | 11.43 | **11.25** |
| attacking.bbox_area_m2 | 1756.9 | 1721.5 | **1739.2** |
| attacking.bbox_depth_m | 39.51 | 37.62 | **38.56** |
| attacking.bbox_width_m | 43.46 | 44.39 | **43.92** |
| attacking.length_m | 39.51 | 37.62 | **38.56** |
| attacking.nearest_mate_mean_m | 11.69 | 11.67 | **11.68** |
| attacking.nearest_mate_p10_m | 6.07 | 5.44 | **5.76** |
| attacking.pct_of_open_play | 50.53 | 49.47 | **50** |
| attacking.stretch_m | 18.50 | 18.36 | **18.43** |
| attacking.width_m | 43.46 | 44.39 | **43.92** |
| defending.anchor_dist_m.defender | 17.38 | 20.57 | **18.98** |
| defending.anchor_dist_m.forward | 23.83 | 25.15 | **24.49** |
| defending.anchor_dist_m.goalkeeper | 2.50 | 2.50 | **2.50** |
| defending.anchor_dist_m.midfielder | 16.53 | 16.63 | **16.58** |
| defending.anchor_dist_shape_m.defender | 15.90 | 18.98 | **17.44** |
| defending.anchor_dist_shape_m.forward | 17.85 | 19.48 | **18.67** |
| defending.anchor_dist_shape_m.midfielder | 11.10 | 11.19 | **11.14** |
| defending.bbox_area_m2 | 1422.1 | 1370.3 | **1396.2** |
| defending.bbox_depth_m | 36.15 | 34.04 | **35.10** |
| defending.bbox_width_m | 37.95 | 38.42 | **38.18** |
| defending.length_m | 36.15 | 34.04 | **35.10** |
| defending.line_x_std_m | 5.05 | 5.13 | **5.09** |
| defending.line_x_variance_m2 | 45.34 | 44.44 | **44.89** |
| defending.nearest_mate_mean_m | 10.67 | 10.37 | **10.52** |
| defending.nearest_mate_p10_m | 6.06 | 5.10 | **5.58** |
| defending.pct_of_open_play | 49.47 | 50.53 | **50** |
| defending.pct_outfield_behind_ball | 72.39 | 70.37 | **71.38** |
| defending.stretch_m | 16.53 | 16.14 | **16.33** |
| defending.swarm2_pct | 2.25 | 3.40 | **2.82** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.95 | 38.42 | **38.18** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 30.33 | 29.00 | **29.66** |
| counterpress_pct | 62.62 | 58.02 | **60.32** |
| forward_recovery_speed_mps_0_5s | 6.86 | 7.04 | **6.95** |
| forward_sprint_share_0_5s | 64.58 | 66.97 | **65.77** |
| forward_sprint_share_0_5s_7mps | 55.28 | 58.58 | **56.93** |
| forwards_staying_high_mean | 1.56 | 1.27 | **1.41** |
| in_shape_at_turnover_pct | 65.35 | 51.83 | **58.59** |
| mid_recovery_speed_mps_0_5s | 6.13 | 6.36 | **6.24** |
| mid_sprint_share_0_5s | 54.87 | 57.80 | **56.34** |
| mid_sprint_share_0_5s_7mps | 43.79 | 47.25 | **45.52** |
| outfield_stamina_end_permille | 882.2 | 870.4 | **876.3** |
| pct_outfield_behind_ball_at_3s | 78.63 | 71.08 | **74.85** |
| pct_outfield_behind_ball_at_6s | 74.50 | 79.61 | **77.06** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 9.11 | 22.96 | **16.04** |
| time_to_shape_s | 0.62 | 1.40 | **1.01** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 15.27 | 27.41 | **21.34** |
| time_to_shape_static_s | 0.38 | 0.88 | **0.63** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 16.97 | 15.51 | **16.24** |
| cluster_pct | 4.91 | 6.96 | **5.94** |
| depth_m | 38.74 | 37.47 | **38.11** |
| forward_options_mean | 0.50 | 0.57 | **0.54** |
| nearest_option_dist_m | 13.41 | 12.99 | **13.20** |
| open_options_mean | 3.23 | 3.32 | **3.28** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 72.32 | 69.52 | **70.92** |
| passes_completed_tracked | 127 | 135.3 | **131.2** |
| release_pass_completed_pct | 39.29 | 48.33 | **43.81** |
| releases_per_10min | 4.33 | 4.33 | **4.33** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.67 | 0.67 | **0.67** |
| ticks_with_le1_option_pct | 29.47 | 27.18 | **28.33** |
| width_m | 42.41 | 43.82 | **43.11** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.40 | 10.49 | **10.44** |
| accel_gt10_pct | 36.84 | 37.34 | **37.09** |
| accel_mean_mps2 | 10.36 | 10.46 | **10.41** |
| class_time_pct.0 | 6.51 | 6.47 | **6.49** |
| class_time_pct.1 | 3.02 | 3.78 | **3.40** |
| class_time_pct.2 | 70.57 | 71.47 | **71.02** |
| class_time_pct.3 | 19.91 | 18.29 | **19.10** |
| dspeed_max_mps_per_tick | 6.49 | 6.40 | **6.44** |
| heading_change_p95_deg_per_tick_gt3mps | 3.85 | 3.82 | **3.84** |
| heading_change_pct.0_10 | 98.65 | 98.64 | **98.64** |
| heading_change_pct.10_45 | 1.34 | 1.36 | **1.35** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.42 | 7.01 | **6.72** |
| lateral_accel_mean_mps2 | 6.30 | 6.32 | **6.31** |
| reversals_per_player_min | 0 | 0.01 | **0.00** |
| side_flips_by_class.0_per_player_min | 95.13 | 103.5 | **99.33** |
| side_flips_by_class.0_share_pct | 37.66 | 38.13 | **37.90** |
| side_flips_by_class.1_per_player_min | 37.92 | 35.40 | **36.66** |
| side_flips_by_class.1_share_pct | 6.95 | 7.62 | **7.29** |
| side_flips_by_class.2_per_player_min | 10.36 | 10.68 | **10.52** |
| side_flips_by_class.2_share_pct | 44.49 | 43.40 | **43.94** |
| side_flips_by_class.3_per_player_min | 8.99 | 10.44 | **9.72** |
| side_flips_by_class.3_share_pct | 10.90 | 10.85 | **10.87** |
| side_flips_cause.desired_per_player_min | 6.23 | 6.91 | **6.57** |
| side_flips_cause.filter_per_player_min | 8.37 | 8.95 | **8.66** |
| side_flips_cause.limiter_per_player_min | 0.92 | 0.84 | **0.88** |
| side_flips_cause.sampler_per_player_min | 0.91 | 0.86 | **0.89** |
| side_flips_per_player_min | 16.44 | 17.57 | **17.01** |
| side_flips_schmitt_per_player_min | 36.48 | 36.11 | **36.30** |
| side_flips_speed_ge3_per_player_min | 18.28 | 19.47 | **18.88** |
| side_flips_speed_lt3_per_player_min | 10.30 | 10.91 | **10.61** |
| speed_oscillation_pct | 3.55 | 3.73 | **3.64** |
| turn_rate_mean_deg_per_s | 82.05 | 81.02 | **81.54** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.15 | 0.15 | **0.15** |
| any.depth_mean_m | 0.07 | 0.07 | **0.07** |
| any.events_per_min | 0.20 | 0.20 | **0.20** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.27 | 0.27 | **0.27** |
| any.ticks_per_min | 0.30 | 0.30 | **0.30** |
| correction_vel_corrected_p50_mps | 0.33 | 0.35 | **0.34** |
| correction_vel_corrected_p99_mps | 12.51 | 12.20 | **12.35** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 13.40 | 12.64 | **13.02** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.03 | 0.04 | **0.04** |
| opponent.depth_max_m | 0 | 0 | **0** |
| opponent.depth_mean_m | 0 | 0 | **0** |
| opponent.events_per_min | 0 | 0 | **0** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0 | 0 | **0** |
| teammate.depth_max_m | 0.07 | 0.07 | **0.07** |
| teammate.depth_mean_m | 0.03 | 0.03 | **0.03** |
| teammate.events_per_min | 0.10 | 0.10 | **0.10** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.13 | 0.13 | **0.13** |
| teammate.ticks_per_min | 0.13 | 0.17 | **0.15** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 14.67 | 14.67 | **14.67** |
| depth.mean_cm | 9.90 | 9.90 | **9.90** |
| depth.restart_onset_episodes_per_10min | 2.00 | 2.00 | **2.00** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1.33 | 1.33 | **1.33** |
| depth.ticks_gt5cm_per_10min | 2.00 | 2.00 | **2.00** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 39.22 | 41.49 | **40.36** |
| dual_chaser_pct_of_loose | 14.89 | 16.43 | **15.66** |
| dual_chaser_ticks_per_min | 359.2 | 395.9 | **377.6** |
| engagers3_pct_of_carrier_ticks | 0 | 0.00 | **0.00** |
| engagers3_ticks_per_min | 0 | 0.03 | **0.02** |
| mark_steal_per_defender_min | 0.15 | 0.16 | **0.15** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 22 | 23.67 | **22.83** |
| headers_clear | 0.67 | 0.33 | **0.50** |
| headers_pass | 20.67 | 21.67 | **21.17** |
| headers_shot | 0.67 | 1.67 | **1.17** |
| jumps_gk | 2 | 1.67 | **1.83** |
| jumps_outfield | 55 | 61.67 | **58.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 38.56 | 35.10 | 31-46 |
| width_m | 43.92 | 38.18 | 35-48 |
| stretch_m | 18.43 (outside) | 16.33 (outside) | 7-16 |
| nearest_mate_mean_m | 11.68 | 10.52 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.76 | 5.58 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 legendary vs amateur (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `19efe4d57027c541` | |
| 2 | `6e4da072116e3edc` | |
| 3 | `1f192d5b76b2a0b4` | |

Match meta (mean over seeds): goals_total = 3.33, open_play_minutes = 10, open_play_pct_of_ticks = 95.58, shots_total = 15.33, ticks_simulated = 37667.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 1.67 | **1.50** |
| goals | 3 | 0.33 | **1.67** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 79.53 | 85.23 | **82.38** |
| possession_pct | 48.89 | 51.11 | **50** |
| shots | 10.33 | 5 | **7.67** |
| shots_on_target | 4.67 | 1 | **2.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 10.33 | 5 | **7.67** |
| goals_per_shot | 0.30 | 0.05 | **0.17** |
| mean_distance_m | 11.63 | 19.09 | **15.36** |
| outside_box_pct | 6.39 | 52.38 | **29.38** |
| penalties | 0.67 | 0 | **0.33** |
| per_10min | 10.33 | 5 | **7.67** |
| sot_pct | 46.67 | 14.29 | **30.48** |
| xg | 2.50 | 0.51 | **1.50** |
| xg_per_10min | 2.50 | 0.51 | **1.50** |
| xg_per_shot | 0.25 | 0.08 | **0.16** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 173.7 | 126.7 | **150.2** |
| clearances_per_10min | 3 | 3.33 | **3.17** |
| completion.ground_pct | 89.13 | 86.18 | **87.65** |
| completion.lofted_pct | 45.65 | 32.35 | **39.00** |
| completion.switch_pct | 75 | 50 | **62.50** |
| completion.through_pct | 87.54 | 91.69 | **89.62** |
| completion_pct | 77.10 | 78.12 | **77.61** |
| forward_share_pct | 55.75 | 71.03 | **63.39** |
| ground_share_pct | 48.69 | 59.76 | **54.22** |
| intercepted_pct | 14.94 | 19.28 | **17.11** |
| lofted_share_pct | 26.60 | 17.59 | **22.09** |
| mean_length_m | 15.90 | 15.40 | **15.65** |
| restart_passes_per_10min | 6.33 | 10 | **8.17** |
| switch_share_pct | 0.55 | 0.52 | **0.53** |
| through_share_pct | 24.71 | 22.65 | **23.68** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 17.33 | 23.33 | **20.33** |
| interceptions_per_10min | 24.33 | 25.67 | **25** |
| tackle_attempts_per_10min | 28.33 | 7.67 | **18** |
| tackle_success_pct | 72.72 | 100 | **86.36** |
| tackles_won_per_10min | 20.67 | 7.67 | **14.17** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.33 | 0.38 | **0.36** |
| closing_down_median_s | 0.06 | 0 | **0.03** |
| closing_down_unpressed_pct | 50.50 | 57.98 | **54.24** |
| pressure_share_pct | 29.41 | 30.66 | **30.03** |
| receptions_per_10min | 145.7 | 182.7 | **164.2** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 21.37 | 0 | **10.68** |
| goals_within_10s_per_10min | 2.67 | 0 | **1.33** |
| high_turnovers_won_per_10min | 12.33 | 6.33 | **9.33** |
| shot_pct_of_high_turnovers | 45.73 | 12.50 | **29.11** |
| shots_within_10s_per_10min | 5.67 | 0.67 | **3.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 1.33 | **1.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 1.67 | **1.50** |
| fouls.challenge_per_10min | 1.33 | 0.67 | **1** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 1 | **0.50** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 1.67 | **1.50** |
| fouls_per_yellow | NaN | 2 | **2** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.67 | 0 | **0.33** |
| penalties_conceded | 0 | 0.67 | **0.33** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0.33 | **0.17** |
| yellow_cards_per_10min | 0 | 0.33 | **0.17** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 17.33 | 14 | **15.67** |
| controlled_player_episodes_per_10min | 106.3 | 102.7 | **104.5** |
| episodes_per_10min | 140.7 | 140.7 | **140.7** |
| initiated_per_10min | 76 | 64.67 | **70.33** |
| off_ball_episodes_per_10min | 109.3 | 109.3 | **109.3** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 0 | 80.56 | **40.28** |
| catches | 0 | 2.33 | **1.17** |
| claims_non_save | 0.33 | 0.67 | **0.50** |
| dive.count | 1 | 4 | **2.50** |
| dive.down_max_ticks | 28.67 | 43.33 | **36** |
| dive.down_mean_ticks | 28.67 | 24.50 | **26.58** |
| dive.duration_max_ticks | 36.67 | 63.33 | **50** |
| dive.duration_mean_ticks | 36.67 | 35.86 | **36.26** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 33.33 | 30.56 | **31.94** |
| dive.live_ball_down.airborne_ticks_per_10min | 7.67 | 34.67 | **21.17** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 8.33 | 35.67 | **22** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 7.33 | 3.33 | **5.33** |
| dive.live_ball_down_ticks | 15.67 | 39 | **27.33** |
| dive.live_ball_down_ticks_per_10min | 15.67 | 39 | **27.33** |
| dive.per_10min | 1 | 4 | **2.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 63 | 76.08 | **69.54** |
| excursion_mean_s | 0.55 | 0.86 | **0.70** |
| excursions_gt1s_per_10min | 1.33 | 1.33 | **1.33** |
| gathers | 0.33 | 3 | **1.67** |
| goals_conceded | 0.33 | 3 | **1.67** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 1.67 | **1** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.21 | 1.60 | **0.90** |
| hands.hold_mean_s | 0.62 | 1.04 | **0.83** |
| hands.holds | 0.33 | 2.67 | **1.50** |
| line_dist_at_conceded_shot_mean_m | 2.02 | 3.52 | **2.77** |
| line_dist_max_m | 6.78 | 7.64 | **7.21** |
| line_dist_mean_m | 4.62 | 4.38 | **4.50** |
| parries | 0.67 | 0.67 | **0.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.42 | 0.66 | **0.54** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 3 | 4.33 | **3.67** |
| rush_per_10min | 3 | 4.33 | **3.67** |
| saves | 0.67 | 3 | **1.83** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 20.23 | 17.12 | **18.68** |
| attacking.anchor_dist_m.forward | 20.73 | 24.03 | **22.38** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.26 | **2.25** |
| attacking.anchor_dist_m.midfielder | 16.11 | 17.51 | **16.81** |
| attacking.anchor_dist_shape_m.defender | 14.55 | 14.18 | **14.36** |
| attacking.anchor_dist_shape_m.forward | 15.95 | 17.37 | **16.66** |
| attacking.anchor_dist_shape_m.midfielder | 9.49 | 10.69 | **10.09** |
| attacking.bbox_area_m2 | 1927.2 | 1767.1 | **1847.2** |
| attacking.bbox_depth_m | 42.45 | 38.82 | **40.64** |
| attacking.bbox_width_m | 44.47 | 43.82 | **44.14** |
| attacking.length_m | 42.45 | 38.82 | **40.64** |
| attacking.nearest_mate_mean_m | 12.30 | 11.50 | **11.90** |
| attacking.nearest_mate_p10_m | 6.10 | 5.45 | **5.78** |
| attacking.pct_of_open_play | 51.91 | 48.09 | **50** |
| attacking.stretch_m | 19.58 | 18.45 | **19.02** |
| attacking.width_m | 44.47 | 43.82 | **44.14** |
| defending.anchor_dist_m.defender | 18.46 | 16.21 | **17.34** |
| defending.anchor_dist_m.forward | 23.87 | 26.73 | **25.30** |
| defending.anchor_dist_m.goalkeeper | 2.48 | 2.52 | **2.50** |
| defending.anchor_dist_m.midfielder | 15.73 | 18.47 | **17.10** |
| defending.anchor_dist_shape_m.defender | 15.42 | 15.32 | **15.37** |
| defending.anchor_dist_shape_m.forward | 17.21 | 18.12 | **17.66** |
| defending.anchor_dist_shape_m.midfielder | 9.33 | 10.64 | **9.98** |
| defending.bbox_area_m2 | 1580.3 | 1306.6 | **1443.5** |
| defending.bbox_depth_m | 38.87 | 34.12 | **36.50** |
| defending.bbox_width_m | 39.02 | 36.65 | **37.84** |
| defending.length_m | 38.87 | 34.12 | **36.50** |
| defending.line_x_std_m | 5.99 | 4.34 | **5.17** |
| defending.line_x_variance_m2 | 62.30 | 36.38 | **49.34** |
| defending.nearest_mate_mean_m | 11.25 | 9.92 | **10.58** |
| defending.nearest_mate_p10_m | 6.02 | 5.37 | **5.69** |
| defending.pct_of_open_play | 48.09 | 51.91 | **50** |
| defending.pct_outfield_behind_ball | 73.16 | 68.76 | **70.96** |
| defending.stretch_m | 17.47 | 15.66 | **16.57** |
| defending.swarm2_pct | 2.96 | 0.15 | **1.56** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 39.02 | 36.65 | **37.84** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 18 | 31.33 | **24.67** |
| counterpress_pct | 62.52 | 40.52 | **51.52** |
| forward_recovery_speed_mps_0_5s | 6.79 | 6.82 | **6.81** |
| forward_sprint_share_0_5s | 65.05 | 63.03 | **64.04** |
| forward_sprint_share_0_5s_7mps | 57.01 | 54.24 | **55.63** |
| forwards_staying_high_mean | 1.26 | 1.54 | **1.40** |
| in_shape_at_turnover_pct | 64.84 | 53.19 | **59.01** |
| mid_recovery_speed_mps_0_5s | 5.96 | 6.21 | **6.09** |
| mid_sprint_share_0_5s | 52.76 | 56.44 | **54.60** |
| mid_sprint_share_0_5s_7mps | 43.85 | 43.65 | **43.75** |
| outfield_stamina_end_permille | 917.5 | 913.9 | **915.7** |
| pct_outfield_behind_ball_at_3s | 75.74 | 68.47 | **72.11** |
| pct_outfield_behind_ball_at_6s | 82.96 | 76.63 | **79.79** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 14.26 | 15.09 | **14.67** |
| time_to_shape_s | 0.73 | 1.00 | **0.86** |
| time_to_shape_static_capped_pct | 0 | 1.23 | **0.62** |
| time_to_shape_static_excluded_pct | 20.34 | 26.77 | **23.55** |
| time_to_shape_static_s | 0.58 | 0.90 | **0.74** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 16.80 | 17.07 | **16.94** |
| cluster_pct | 5.38 | 4.83 | **5.10** |
| depth_m | 41.77 | 38.63 | **40.20** |
| forward_options_mean | 0.52 | 0.61 | **0.57** |
| nearest_option_dist_m | 13.79 | 12.69 | **13.24** |
| open_options_mean | 3.02 | 3.30 | **3.16** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 69.01 | 67.67 | **68.34** |
| passes_completed_tracked | 133.3 | 98 | **115.7** |
| release_pass_completed_pct | 59.07 | 75 | **67.04** |
| releases_per_10min | 6 | 1 | **3.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1 | 0.33 | **0.67** |
| ticks_with_le1_option_pct | 30.99 | 26.56 | **28.77** |
| width_m | 43.95 | 44.37 | **44.16** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.11 | 10.16 | **10.13** |
| accel_gt10_pct | 35.50 | 35.76 | **35.63** |
| accel_mean_mps2 | 10.09 | 10.13 | **10.11** |
| class_time_pct.0 | 6.09 | 6.10 | **6.10** |
| class_time_pct.1 | 3.52 | 3.08 | **3.30** |
| class_time_pct.2 | 67.44 | 71.94 | **69.69** |
| class_time_pct.3 | 22.94 | 18.88 | **20.91** |
| dspeed_max_mps_per_tick | 6.65 | 6.45 | **6.55** |
| heading_change_p95_deg_per_tick_gt3mps | 3.78 | 3.76 | **3.77** |
| heading_change_pct.0_10 | 98.53 | 98.62 | **98.58** |
| heading_change_pct.10_45 | 1.46 | 1.38 | **1.42** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0 | **0.00** |
| heading_sign_flips_per_player_min | 6.18 | 5.51 | **5.84** |
| lateral_accel_mean_mps2 | 6.03 | 6.01 | **6.02** |
| reversals_per_player_min | 0.01 | 0 | **0.00** |
| side_flips_by_class.0_per_player_min | 99.15 | 83.15 | **91.15** |
| side_flips_by_class.0_share_pct | 40.03 | 35.02 | **37.53** |
| side_flips_by_class.1_per_player_min | 25.72 | 30.37 | **28.04** |
| side_flips_by_class.1_share_pct | 6.02 | 6.46 | **6.24** |
| side_flips_by_class.2_per_player_min | 9.61 | 9.80 | **9.70** |
| side_flips_by_class.2_share_pct | 43.07 | 48.62 | **45.84** |
| side_flips_by_class.3_per_player_min | 7.15 | 7.63 | **7.39** |
| side_flips_by_class.3_share_pct | 10.89 | 9.89 | **10.39** |
| side_flips_cause.desired_per_player_min | 5.90 | 5.35 | **5.63** |
| side_flips_cause.filter_per_player_min | 7.42 | 7.72 | **7.57** |
| side_flips_cause.limiter_per_player_min | 0.85 | 0.79 | **0.82** |
| side_flips_cause.sampler_per_player_min | 0.91 | 0.63 | **0.77** |
| side_flips_per_player_min | 15.08 | 14.49 | **14.78** |
| side_flips_schmitt_per_player_min | 33.32 | 33.11 | **33.21** |
| side_flips_speed_ge3_per_player_min | 17.68 | 16.18 | **16.93** |
| side_flips_speed_lt3_per_player_min | 8.30 | 9.44 | **8.87** |
| speed_oscillation_pct | 3.56 | 3.71 | **3.64** |
| turn_rate_mean_deg_per_s | 81.26 | 80.43 | **80.84** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.03 | 0.03 | **0.03** |
| any.events_per_min | 0.13 | 0.13 | **0.13** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.13 | 0.13 | **0.13** |
| any.ticks_per_min | 0.20 | 0.20 | **0.20** |
| correction_vel_corrected_p50_mps | 0.33 | 0.32 | **0.33** |
| correction_vel_corrected_p99_mps | 11.99 | 12.39 | **12.19** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 12.95 | 13.67 | **13.31** |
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
| teammate.depth_max_m | 0.07 | 0.07 | **0.07** |
| teammate.depth_mean_m | 0.03 | 0.03 | **0.03** |
| teammate.events_per_min | 0.07 | 0.07 | **0.07** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.07 | 0.07 | **0.07** |
| teammate.ticks_per_min | 0.10 | 0.10 | **0.10** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.33 | 7.33 | **7.33** |
| depth.mean_cm | 9.96 | 9.96 | **9.96** |
| depth.restart_onset_episodes_per_10min | 1.33 | 1.33 | **1.33** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1 | 1 | **1** |
| depth.ticks_gt5cm_per_10min | 1.33 | 1.33 | **1.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 37.05 | 37.45 | **37.25** |
| dual_chaser_pct_of_loose | 14.16 | 18.92 | **16.54** |
| dual_chaser_ticks_per_min | 334.2 | 446.6 | **390.4** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.19 | 0.24 | **0.21** |
| max_simultaneous_chasers | 4.33 | 4.33 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 25.33 | 14 | **19.67** |
| headers_clear | 1 | 1 | **1** |
| headers_pass | 20 | 11.33 | **15.67** |
| headers_shot | 4.33 | 1.67 | **3** |
| jumps_gk | 1.33 | 3.33 | **2.33** |
| jumps_outfield | 44 | 42 | **43** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.64 | 36.50 | 31-46 |
| width_m | 44.14 | 37.84 | 35-48 |
| stretch_m | 19.02 (outside) | 16.57 (outside) | 7-16 |
| nearest_mate_mean_m | 11.90 | 10.58 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.78 | 5.69 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 amateur vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `d1994a8f463452af` | |
| 2 | `e50f8ce5193f6edd` | |
| 3 | `1a78c25c94c36dbe` | |

Match meta (mean over seeds): goals_total = 2.67, open_play_minutes = 10, open_play_pct_of_ticks = 96.24, shots_total = 9.33, ticks_simulated = 37406.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 1.67 | **1.50** |
| goals | 0 | 2.67 | **1.33** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 85.31 | 77.80 | **81.55** |
| possession_pct | 56.94 | 43.06 | **50** |
| shots | 2.67 | 6.67 | **4.67** |
| shots_on_target | 1 | 4 | **2.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 2.67 | 6.67 | **4.67** |
| goals_per_shot | 0 | 0.40 | **0.20** |
| mean_distance_m | 14.53 | 12.37 | **13.45** |
| outside_box_pct | 40 | 4.17 | **22.08** |
| penalties | 0 | 0 | **0** |
| per_10min | 2.67 | 6.67 | **4.67** |
| sot_pct | 30 | 59.72 | **44.86** |
| xg | 0.33 | 1.12 | **0.73** |
| xg_per_10min | 0.33 | 1.12 | **0.73** |
| xg_per_shot | 0.13 | 0.17 | **0.15** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 110.7 | 115.7 | **113.2** |
| clearances_per_10min | 2 | 4 | **3** |
| completion.ground_pct | 89.18 | 89.72 | **89.45** |
| completion.lofted_pct | 34.97 | 46.83 | **40.90** |
| completion.switch_pct | NaN | 25 | **25** |
| completion.through_pct | 83.03 | 88.43 | **85.73** |
| completion_pct | 81.15 | 76.63 | **78.89** |
| forward_share_pct | 71.87 | 54.40 | **63.13** |
| ground_share_pct | 61.67 | 46.34 | **54.01** |
| intercepted_pct | 16.11 | 17.12 | **16.62** |
| lofted_share_pct | 11.89 | 29.78 | **20.84** |
| mean_length_m | 14.51 | 16.35 | **15.43** |
| restart_passes_per_10min | 10.67 | 4.33 | **7.50** |
| switch_share_pct | 0 | 0.96 | **0.48** |
| through_share_pct | 26.43 | 23.87 | **25.15** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 18 | 14 | **16** |
| interceptions_per_10min | 20 | 17.67 | **18.83** |
| tackle_attempts_per_10min | 5.33 | 25 | **15.17** |
| tackle_success_pct | 91.67 | 78.30 | **84.99** |
| tackles_won_per_10min | 4.67 | 19.33 | **12** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.33 | 0.42 | **0.37** |
| closing_down_median_s | 0 | 0.19 | **0.10** |
| closing_down_unpressed_pct | 51.31 | 48.10 | **49.71** |
| pressure_share_pct | 29.24 | 28.24 | **28.74** |
| receptions_per_10min | 127 | 127.7 | **127.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 16.67 | **8.33** |
| goals_within_10s_per_10min | 0 | 2 | **1** |
| high_turnovers_won_per_10min | 4.33 | 12 | **8.17** |
| shot_pct_of_high_turnovers | 11.11 | 30.56 | **20.83** |
| shots_within_10s_per_10min | 0.33 | 3.67 | **2** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.33 | 1 | **1.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 1.67 | **1.50** |
| fouls.challenge_per_10min | 0 | 1.67 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 1.33 | 0 | **0.67** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 1.67 | **1.50** |
| fouls_per_yellow | NaN | 3 | **3** |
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
| carrier_episodes_per_10min | 14 | 9.33 | **11.67** |
| controlled_player_episodes_per_10min | 74 | 74.33 | **74.17** |
| episodes_per_10min | 107 | 107 | **107** |
| initiated_per_10min | 47.33 | 59.67 | **53.50** |
| off_ball_episodes_per_10min | 83.67 | 83.67 | **83.67** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 66.67 | 12.50 | **39.58** |
| catches | 1.33 | 0.33 | **0.83** |
| claims_non_save | 0 | 0 | **0** |
| dive.count | 2.33 | 1.67 | **2** |
| dive.down_max_ticks | 52.33 | 10.67 | **31.50** |
| dive.down_mean_ticks | 47.27 | 14.12 | **30.70** |
| dive.duration_max_ticks | 80.67 | 16.67 | **48.67** |
| dive.duration_mean_ticks | 69.47 | 18.25 | **43.86** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 20 | 0 | **10** |
| dive.live_ball_down.airborne_ticks_per_10min | 29.67 | 16.67 | **23.17** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 29.67 | 18 | **23.83** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 0 | 3 | **1.50** |
| dive.live_ball_down_ticks | 29.67 | 21 | **25.33** |
| dive.live_ball_down_ticks_per_10min | 29.67 | 21 | **25.33** |
| dive.per_10min | 2.33 | 1.67 | **2** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 137.9 | 40.25 | **89.06** |
| excursion_mean_s | 1.06 | 1.06 | **1.06** |
| excursions_gt1s_per_10min | 1 | 0.67 | **0.83** |
| gathers | 1.33 | 0.33 | **0.83** |
| goals_conceded | 2.67 | 0 | **1.33** |
| goals_conceded_gk_gt3m_off_line | 1.67 | 0 | **0.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.73 | 0.17 | **0.95** |
| hands.hold_mean_s | 2.12 | 0.50 | **1.31** |
| hands.holds | 1.33 | 0.33 | **0.83** |
| line_dist_at_conceded_shot_mean_m | 3.37 | 0 | **1.69** |
| line_dist_max_m | 7.72 | 7.29 | **7.51** |
| line_dist_mean_m | 4.48 | 4.55 | **4.52** |
| parries | 0.67 | 1.33 | **1** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.40 | 0.37 | **0.39** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 2.67 | 2 | **2.33** |
| rush_per_10min | 2.67 | 2 | **2.33** |
| saves | 2 | 1.67 | **1.83** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.76 | 19.72 | **18.74** |
| attacking.anchor_dist_m.forward | 23.80 | 29.66 | **26.73** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.52 | **2.38** |
| attacking.anchor_dist_m.midfielder | 16.71 | 19.17 | **17.94** |
| attacking.anchor_dist_shape_m.defender | 15.21 | 19.02 | **17.11** |
| attacking.anchor_dist_shape_m.forward | 17.66 | 21.72 | **19.69** |
| attacking.anchor_dist_shape_m.midfielder | 10.01 | 12.17 | **11.09** |
| attacking.bbox_area_m2 | 1789.1 | 1503.0 | **1646.0** |
| attacking.bbox_depth_m | 39.80 | 35.09 | **37.45** |
| attacking.bbox_width_m | 43.72 | 40.55 | **42.14** |
| attacking.length_m | 39.80 | 35.09 | **37.45** |
| attacking.nearest_mate_mean_m | 11.58 | 10.80 | **11.19** |
| attacking.nearest_mate_p10_m | 5.82 | 6.17 | **6.00** |
| attacking.pct_of_open_play | 41.39 | 58.61 | **50** |
| attacking.stretch_m | 18.67 | 16.91 | **17.79** |
| attacking.width_m | 43.72 | 40.55 | **42.14** |
| defending.anchor_dist_m.defender | 19.81 | 21.49 | **20.65** |
| defending.anchor_dist_m.forward | 24.29 | 26.23 | **25.26** |
| defending.anchor_dist_m.goalkeeper | 2.52 | 2.48 | **2.50** |
| defending.anchor_dist_m.midfielder | 17.85 | 17.25 | **17.55** |
| defending.anchor_dist_shape_m.defender | 14.85 | 18.50 | **16.67** |
| defending.anchor_dist_shape_m.forward | 17.82 | 20.24 | **19.03** |
| defending.anchor_dist_shape_m.midfielder | 11.12 | 10.36 | **10.74** |
| defending.bbox_area_m2 | 1785.9 | 1503.1 | **1644.5** |
| defending.bbox_depth_m | 40.49 | 36.80 | **38.64** |
| defending.bbox_width_m | 42.00 | 38.67 | **40.34** |
| defending.length_m | 40.49 | 36.80 | **38.64** |
| defending.line_x_std_m | 7.97 | 5.41 | **6.69** |
| defending.line_x_variance_m2 | 97.01 | 54.55 | **75.78** |
| defending.nearest_mate_mean_m | 11.49 | 10.78 | **11.13** |
| defending.nearest_mate_p10_m | 6.06 | 5.22 | **5.64** |
| defending.pct_of_open_play | 58.61 | 41.39 | **50** |
| defending.pct_outfield_behind_ball | 67.83 | 72.71 | **70.27** |
| defending.stretch_m | 18.70 | 16.81 | **17.76** |
| defending.swarm2_pct | 0.01 | 3.20 | **1.61** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 42.00 | 38.67 | **40.34** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 29 | 11.33 | **20.17** |
| counterpress_pct | 37.06 | 65.26 | **51.16** |
| forward_recovery_speed_mps_0_5s | 6.94 | 7.02 | **6.98** |
| forward_sprint_share_0_5s | 66.19 | 67.39 | **66.79** |
| forward_sprint_share_0_5s_7mps | 57.28 | 59.63 | **58.46** |
| forwards_staying_high_mean | 1.60 | 0.56 | **1.08** |
| in_shape_at_turnover_pct | 45.19 | 66.99 | **56.09** |
| mid_recovery_speed_mps_0_5s | 6.38 | 5.88 | **6.13** |
| mid_sprint_share_0_5s | 59.53 | 49.86 | **54.69** |
| mid_sprint_share_0_5s_7mps | 47.51 | 40.33 | **43.92** |
| outfield_stamina_end_permille | 923.4 | 931.6 | **927.5** |
| pct_outfield_behind_ball_at_3s | 71.58 | 68.15 | **69.86** |
| pct_outfield_behind_ball_at_6s | 74.85 | 94.44 | **84.65** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 16.13 | 19.51 | **17.82** |
| time_to_shape_s | 1.18 | 0.71 | **0.95** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 31.52 | 17.42 | **24.47** |
| time_to_shape_static_s | 0.83 | 0.40 | **0.61** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 15.72 | 11.98 | **13.85** |
| cluster_pct | 3.63 | 7.89 | **5.76** |
| depth_m | 40.07 | 38.38 | **39.22** |
| forward_options_mean | 0.62 | 0.47 | **0.55** |
| nearest_option_dist_m | 13.10 | 13.97 | **13.53** |
| open_options_mean | 3.30 | 3.28 | **3.29** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 67.09 | 65.43 | **66.26** |
| passes_completed_tracked | 89 | 88.67 | **88.83** |
| release_pass_completed_pct | 0 | 27.78 | **13.89** |
| releases_per_10min | 1.33 | 3 | **2.17** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.33 | 0.67 | **0.50** |
| ticks_with_le1_option_pct | 26.31 | 27.69 | **27.00** |
| width_m | 44.15 | 45.03 | **44.59** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 8.53 | 8.59 | **8.56** |
| accel_gt10_pct | 29.79 | 30.39 | **30.09** |
| accel_mean_mps2 | 8.50 | 8.58 | **8.54** |
| class_time_pct.0 | 6.94 | 6.39 | **6.66** |
| class_time_pct.1 | 2.19 | 3.25 | **2.72** |
| class_time_pct.2 | 61.98 | 66.68 | **64.33** |
| class_time_pct.3 | 28.89 | 23.68 | **26.29** |
| dspeed_max_mps_per_tick | 6.36 | 6.68 | **6.52** |
| heading_change_p95_deg_per_tick_gt3mps | 4.05 | 4.16 | **4.10** |
| heading_change_pct.0_10 | 98.72 | 98.65 | **98.69** |
| heading_change_pct.10_45 | 1.27 | 1.34 | **1.31** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 4.11 | 4.67 | **4.39** |
| lateral_accel_mean_mps2 | 6.64 | 6.76 | **6.70** |
| reversals_per_player_min | 0.00 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 59.14 | 67.98 | **63.56** |
| side_flips_by_class.0_share_pct | 35.27 | 35.46 | **35.36** |
| side_flips_by_class.1_per_player_min | 28.49 | 29.45 | **28.97** |
| side_flips_by_class.1_share_pct | 5.58 | 7.79 | **6.68** |
| side_flips_by_class.2_per_player_min | 8.73 | 8.08 | **8.41** |
| side_flips_by_class.2_share_pct | 48.40 | 44.53 | **46.47** |
| side_flips_by_class.3_per_player_min | 4.76 | 6.44 | **5.60** |
| side_flips_by_class.3_share_pct | 10.75 | 12.23 | **11.49** |
| side_flips_cause.desired_per_player_min | 4.44 | 4.38 | **4.41** |
| side_flips_cause.filter_per_player_min | 5.84 | 6.30 | **6.07** |
| side_flips_cause.limiter_per_player_min | 0.50 | 0.63 | **0.57** |
| side_flips_cause.sampler_per_player_min | 0.54 | 0.79 | **0.66** |
| side_flips_per_player_min | 11.33 | 12.10 | **11.71** |
| side_flips_schmitt_per_player_min | 26.54 | 26.52 | **26.53** |
| side_flips_speed_ge3_per_player_min | 15.86 | 17.21 | **16.53** |
| side_flips_speed_lt3_per_player_min | 4.42 | 4.81 | **4.62** |
| speed_oscillation_pct | 3.89 | 3.63 | **3.76** |
| turn_rate_mean_deg_per_s | 83.67 | 86.49 | **85.08** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.15 | 0.15 | **0.15** |
| any.depth_mean_m | 0.06 | 0.06 | **0.06** |
| any.events_per_min | 0.33 | 0.33 | **0.33** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.43 | 0.43 | **0.43** |
| any.ticks_per_min | 0.50 | 0.50 | **0.50** |
| correction_vel_corrected_p50_mps | 0.26 | 0.28 | **0.27** |
| correction_vel_corrected_p99_mps | 11.07 | 8.83 | **9.95** |
| correction_vel_corrected_pct | 0.10 | 0.10 | **0.10** |
| correction_vel_max_mps | 13.13 | 11.69 | **12.41** |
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
| teammate.depth_max_m | 0.07 | 0.15 | **0.11** |
| teammate.depth_mean_m | 0.03 | 0.06 | **0.05** |
| teammate.events_per_min | 0.07 | 0.27 | **0.17** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.07 | 0.37 | **0.22** |
| teammate.ticks_per_min | 0.10 | 0.40 | **0.25** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 14.67 | 14.67 | **14.67** |
| depth.mean_cm | 9.72 | 9.72 | **9.72** |
| depth.restart_onset_episodes_per_10min | 3.33 | 3.33 | **3.33** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 2.67 | 2.67 | **2.67** |
| depth.ticks_gt5cm_per_10min | 3.67 | 3.67 | **3.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 30.54 | 30.70 | **30.62** |
| dual_chaser_pct_of_loose | 12.53 | 10.68 | **11.61** |
| dual_chaser_ticks_per_min | 315.3 | 270 | **292.7** |
| engagers3_pct_of_carrier_ticks | 0 | 0.09 | **0.04** |
| engagers3_ticks_per_min | 0 | 0.50 | **0.25** |
| mark_steal_per_defender_min | 0.09 | 0.10 | **0.10** |
| max_simultaneous_chasers | 3.67 | 4.33 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 10.67 | 17.67 | **14.17** |
| headers_clear | 1 | 0 | **0.50** |
| headers_pass | 9.33 | 15 | **12.17** |
| headers_shot | 0.33 | 2.67 | **1.50** |
| jumps_gk | 1.67 | 0.67 | **1.17** |
| jumps_outfield | 27.67 | 34.67 | **31.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 37.45 | 38.64 | 31-46 |
| width_m | 42.14 | 40.34 | 35-48 |
| stretch_m | 17.79 (outside) | 17.76 (outside) | 7-16 |
| nearest_mate_mean_m | 11.19 | 11.13 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.00 | 5.64 | none published (in-possession mean near 9-10 m, estimate) |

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

