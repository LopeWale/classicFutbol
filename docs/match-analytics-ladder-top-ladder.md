# Match analytics

Preset: `ladder`

## Difficulty ladder: CPU vs CPU at different levels, higher level's point of view

Both orientations (higher level at home and away) are pooled, so home advantage cancels.

| format | higher vs lower | matches | W-D-L (higher) | goal diff mean (SD) | GD higher at home / away | shot share % | xG share % |
|---|---|---:|---|---:|---|---:|---:|
| 11v11 | semi_pro vs amateur | 6 | 4-1-1 | +1.00 (1.41) | +0.67 / +1.33 | 54.47 | 61.95 |
| 11v11 | professional vs semi_pro | 6 | 3-2-1 | +0.50 (1.05) | +0.67 / +0.33 | 41.75 | 41.46 |
| 11v11 | world_class vs professional | 6 | 4-2-0 | +1.17 (0.98) | +1.67 / +0.67 | 62.21 | 64.44 |
| 11v11 | legendary vs world_class | 6 | 4-1-1 | +0.67 (1.51) | +0.00 / +1.33 | 66.01 | 71.29 |
| 11v11 | legendary vs amateur | 6 | 5-0-1 | +1.50 (1.76) | +1.00 / +2.00 | 75.56 | 70.86 |
| 5v5 | semi_pro vs amateur | 6 | 4-2-0 | +3.67 (3.01) | +1.33 / +6.00 | 61.86 | 69.10 |
| 5v5 | professional vs semi_pro | 6 | 3-1-2 | +0.17 (1.47) | +0.67 / -0.33 | 55.30 | 55.52 |
| 5v5 | world_class vs professional | 6 | 4-1-1 | +1.83 (2.86) | +1.00 / +2.67 | 62.27 | 60.52 |
| 5v5 | legendary vs world_class | 6 | 5-1-0 | +1.33 (0.82) | +1.33 / +1.33 | 52.10 | 50.75 |
| 5v5 | legendary vs amateur | 6 | 6-0-0 | +8.00 (2.37) | +7.33 / +8.67 | 67.85 | 76.15 |

Per seed (higher level first; H = higher level at home):

| format | pairing | seed | higher at | score (higher-lower) | shots | xG | shot share % | xG share % |
|---|---|---:|---|---|---|---|---:|---:|
| 11v11 | semi_pro vs amateur | 1 | H | 1-1 | 3-11 | 0.82-1.97 | 21.43 | 29.44 |
| 11v11 | semi_pro vs amateur | 2 | H | 2-1 | 5-7 | 1.12-0.80 | 41.67 | 58.22 |
| 11v11 | semi_pro vs amateur | 3 | H | 1-0 | 8-9 | 1.60-1.10 | 47.06 | 59.30 |
| 11v11 | semi_pro vs amateur | 1 | A | 2-0 | 17-4 | 4.03-0.49 | 80.95 | 89.20 |
| 11v11 | semi_pro vs amateur | 2 | A | 3-0 | 18-3 | 3.38-0.31 | 85.71 | 91.59 |
| 11v11 | semi_pro vs amateur | 3 | A | 0-1 | 5-5 | 0.59-0.76 | 50 | 43.96 |
| 11v11 | professional vs semi_pro | 1 | H | 2-0 | 4-9 | 0.98-1.50 | 30.77 | 39.41 |
| 11v11 | professional vs semi_pro | 2 | H | 3-2 | 7-14 | 1.14-3.34 | 33.33 | 25.48 |
| 11v11 | professional vs semi_pro | 3 | H | 1-2 | 5-10 | 1.06-1.71 | 33.33 | 38.26 |
| 11v11 | professional vs semi_pro | 1 | A | 1-1 | 6-2 | 0.96-0.37 | 75 | 72.08 |
| 11v11 | professional vs semi_pro | 2 | A | 2-1 | 6-5 | 1.03-1.03 | 54.55 | 50.19 |
| 11v11 | professional vs semi_pro | 3 | A | 1-1 | 4-13 | 1.11-3.66 | 23.53 | 23.35 |
| 11v11 | world_class vs professional | 1 | H | 3-1 | 11-5 | 1.64-0.61 | 68.75 | 72.74 |
| 11v11 | world_class vs professional | 2 | H | 2-0 | 6-2 | 0.93-0.30 | 75 | 75.86 |
| 11v11 | world_class vs professional | 3 | H | 2-1 | 4-5 | 0.64-0.64 | 44.44 | 49.99 |
| 11v11 | world_class vs professional | 1 | A | 0-0 | 3-4 | 0.33-0.41 | 42.86 | 44.28 |
| 11v11 | world_class vs professional | 2 | A | 2-0 | 11-3 | 1.94-0.32 | 78.57 | 85.97 |
| 11v11 | world_class vs professional | 3 | A | 2-2 | 7-4 | 0.94-0.69 | 63.64 | 57.81 |
| 11v11 | legendary vs world_class | 1 | H | 1-1 | 3-3 | 0.77-0.42 | 50 | 64.62 |
| 11v11 | legendary vs world_class | 2 | H | 2-0 | 5-4 | 1.51-0.47 | 55.56 | 76.43 |
| 11v11 | legendary vs world_class | 3 | H | 0-2 | 4-4 | 0.70-0.46 | 50 | 60.32 |
| 11v11 | legendary vs world_class | 1 | A | 1-0 | 5-1 | 0.75-0.13 | 83.33 | 85.14 |
| 11v11 | legendary vs world_class | 2 | A | 1-0 | 2-0 | 0.30-0.00 | 100 | 100 |
| 11v11 | legendary vs world_class | 3 | A | 2-0 | 4-3 | 0.53-0.76 | 57.14 | 41.25 |
| 11v11 | legendary vs amateur | 1 | H | 3-0 | 13-2 | 3.06-0.23 | 86.67 | 93.07 |
| 11v11 | legendary vs amateur | 2 | H | 2-1 | 9-3 | 1.96-0.92 | 75 | 67.92 |
| 11v11 | legendary vs amateur | 3 | H | 0-1 | 12-2 | 1.93-0.61 | 85.71 | 75.97 |
| 11v11 | legendary vs amateur | 1 | A | 1-0 | 6-8 | 0.69-1.70 | 42.86 | 28.94 |
| 11v11 | legendary vs amateur | 2 | A | 1-0 | 5-2 | 1.40-0.88 | 71.43 | 61.36 |
| 11v11 | legendary vs amateur | 3 | A | 4-0 | 11-1 | 2.08-0.04 | 91.67 | 97.90 |
| 5v5 | semi_pro vs amateur | 1 | H | 4-0 | 20-14 | 4.19-2.40 | 58.82 | 63.58 |
| 5v5 | semi_pro vs amateur | 2 | H | 3-3 | 19-15 | 3.69-3.33 | 55.88 | 52.61 |
| 5v5 | semi_pro vs amateur | 3 | H | 1-1 | 21-16 | 4.29-2.54 | 56.76 | 62.81 |
| 5v5 | semi_pro vs amateur | 1 | A | 6-0 | 32-10 | 6.81-1.45 | 76.19 | 82.43 |
| 5v5 | semi_pro vs amateur | 2 | A | 7-2 | 26-19 | 7.11-2.42 | 57.78 | 74.59 |
| 5v5 | semi_pro vs amateur | 3 | A | 7-0 | 23-12 | 5.67-1.55 | 65.71 | 78.56 |
| 5v5 | professional vs semi_pro | 1 | H | 3-2 | 17-18 | 3.94-3.36 | 48.57 | 53.93 |
| 5v5 | professional vs semi_pro | 2 | H | 4-2 | 17-15 | 3.14-2.91 | 53.12 | 51.83 |
| 5v5 | professional vs semi_pro | 3 | H | 2-3 | 22-19 | 4.50-3.83 | 53.66 | 54.01 |
| 5v5 | professional vs semi_pro | 1 | A | 3-3 | 23-14 | 4.73-3.63 | 62.16 | 56.62 |
| 5v5 | professional vs semi_pro | 2 | A | 2-4 | 28-14 | 5.97-2.98 | 66.67 | 66.72 |
| 5v5 | professional vs semi_pro | 3 | A | 5-4 | 20-22 | 4.69-4.68 | 47.62 | 50.04 |
| 5v5 | world_class vs professional | 1 | H | 5-5 | 21-12 | 4.53-3.01 | 63.64 | 60.09 |
| 5v5 | world_class vs professional | 2 | H | 2-0 | 15-6 | 3.27-1.46 | 71.43 | 69.18 |
| 5v5 | world_class vs professional | 3 | H | 2-1 | 8-22 | 1.58-4.68 | 26.67 | 25.27 |
| 5v5 | world_class vs professional | 1 | A | 3-5 | 21-12 | 5.06-2.96 | 63.64 | 63.11 |
| 5v5 | world_class vs professional | 2 | A | 6-0 | 27-5 | 6.64-0.96 | 84.38 | 87.31 |
| 5v5 | world_class vs professional | 3 | A | 7-3 | 23-13 | 5.17-3.72 | 63.89 | 58.16 |
| 5v5 | legendary vs world_class | 1 | H | 3-1 | 11-14 | 2.66-3.41 | 44 | 43.83 |
| 5v5 | legendary vs world_class | 2 | H | 4-3 | 16-13 | 3.83-3.04 | 55.17 | 55.78 |
| 5v5 | legendary vs world_class | 3 | H | 2-1 | 10-18 | 2.46-4.16 | 35.71 | 37.15 |
| 5v5 | legendary vs world_class | 1 | A | 5-3 | 13-7 | 3.10-2.24 | 65 | 58.00 |
| 5v5 | legendary vs world_class | 2 | A | 4-4 | 12-13 | 2.69-3.08 | 48 | 46.68 |
| 5v5 | legendary vs world_class | 3 | A | 4-2 | 11-6 | 2.20-1.29 | 64.71 | 63.06 |
| 5v5 | legendary vs amateur | 1 | H | 7-2 | 25-17 | 5.76-2.77 | 59.52 | 67.55 |
| 5v5 | legendary vs amateur | 2 | H | 12-1 | 30-14 | 8.34-2.57 | 68.18 | 76.45 |
| 5v5 | legendary vs amateur | 3 | H | 9-3 | 18-15 | 4.01-2.79 | 54.55 | 59.01 |
| 5v5 | legendary vs amateur | 1 | A | 7-0 | 23-8 | 5.30-1.03 | 74.19 | 83.67 |
| 5v5 | legendary vs amateur | 2 | A | 9-0 | 25-9 | 5.83-1.09 | 73.53 | 84.30 |
| 5v5 | legendary vs amateur | 3 | A | 11-1 | 27-8 | 6.52-1.07 | 77.14 | 85.93 |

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
| 5v5_semi_pro_vs_amateur_10min_3x1 | 20 **high** / 15 **high** | 39.72 **low** / 32.96 **low** | 1.33 / 1.67 | 0.33 / 0.67 **high** | 0 / 0 | 81.20 / 82.11 |
| 5v5_amateur_vs_semi_pro_10min_3x1 | 13.67 **high** / 27 **high** | 8.04 **low** / 55.80 **high** | 1.33 / 0.67 | 0.33 / 0 **low** | 0 / 0 | 83.20 / 86.60 |
| 5v5_professional_vs_semi_pro_10min_3x1 | 18.67 **high** / 17.33 **high** | 37.61 **low** / 50.41 **high** | 0.67 / 1 | 0.33 / 0 **low** | 0 / 0 | 84.92 / 85.85 |
| 5v5_semi_pro_vs_professional_10min_3x1 | 16.67 **high** / 23.67 **high** | 42.21 / 47.87 | 2 / 0.33 | 0.33 / 0 **low** | 0 / 0 | 84.51 / 86.61 |
| 5v5_world_class_vs_professional_10min_3x1 | 14.67 **high** / 13.33 **high** | 59.25 **high** / 44.19 | 0.33 / 0.33 | 0 **low** / 0 **low** | 0 / 0 | 87.63 / 85.20 |
| 5v5_professional_vs_world_class_10min_3x1 | 10 / 23.67 **high** | 45.51 / 57.86 **high** | 1.33 / 2.33 **high** | 0.67 **high** / 0 **low** | 0 / 0 | 84.63 / 88.25 |
| 5v5_legendary_vs_world_class_10min_3x1 | 12.33 **high** / 15 **high** | 64.13 **high** / 58.79 **high** | 2.33 **high** / 1.33 | 0 **low** / 0 **low** | 0 / 0 | 86.81 / 88.53 |
| 5v5_world_class_vs_legendary_10min_3x1 | 8.67 / 12 | 61.78 **high** / 69.54 **high** | 1 / 0.67 | 0 **low** / 0 **low** | 0 / 0 | 85.75 / 85.55 |
| 5v5_legendary_vs_amateur_10min_3x1 | 24.33 **high** / 15.33 **high** | 60 **high** / 45.11 | 1 / 1 | 0 **low** / 0.33 | 0 / 0 | 87.16 / 86.55 |
| 5v5_amateur_vs_legendary_10min_3x1 | 8.33 / 25 **high** | 48.15 / 65.61 **high** | 1.67 / 2 | 0 **low** / 0 **low** | 0 / 0 | 82.54 / 87.31 |
| 11v11_semi_pro_vs_amateur_10min_3x1 | 5.33 / 9 **high** | 47.78 / 29.73 **low** | 0.67 / 0.67 | 0.33 / 0 **low** | 0 / 0 | 76.02 **low** / 77.62 **low** |
| 11v11_amateur_vs_semi_pro_10min_3x1 | 4 / 13.33 **high** | 17.78 **low** / 37.06 **low** | 0.67 / 0.67 | 0.67 **high** / 0 **low** | 0 / 0 | 77.20 **low** / 76.83 **low** |
| 11v11_professional_vs_semi_pro_10min_3x1 | 5.33 / 11 **high** | 66.90 **high** / 43.02 **low** | 1.67 / 0.33 | 0.67 **high** / 0 **low** | 0 / 0 | 79.75 / 77.60 **low** |
| 11v11_semi_pro_vs_professional_10min_3x1 | 6.67 / 5.33 | 46.92 / 44.44 **low** | 0.67 / 0.67 | 0 **low** / 0.33 | 0 / 0 | 77.21 **low** / 76.72 **low** |
| 11v11_world_class_vs_professional_10min_3x1 | 7 / 4 | 48.74 / 40 **low** | 1 / 1.33 | 0.67 **high** / 0.67 **high** | 0 / 0 | 76.59 **low** / 77.18 **low** |
| 11v11_professional_vs_world_class_10min_3x1 | 3.67 **low** / 7 | 36.11 **low** / 40.26 **low** | 0.67 / 0.67 | 0.33 / 0 **low** | 0 / 0 | 74.80 **low** / 77.67 **low** |
| 11v11_legendary_vs_world_class_10min_3x1 | 4 / 3.67 **low** | 52.78 / 58.33 **high** | 1 / 1.33 | 0.33 / 0.33 | 0 / 0 | 76.17 **low** / 78.96 |
| 11v11_world_class_vs_legendary_10min_3x1 | 1.33 **low** / 3.67 **low** | 66.67 **high** / 65 **high** | 1.33 / 1.33 | 1 **high** / 0.67 **high** | 0 / 0 | 77.60 **low** / 79.00 |
| 11v11_legendary_vs_amateur_10min_3x1 | 11.33 **high** / 2.33 **low** | 45.73 / 61.11 **high** | 2.33 **high** / 1.33 | 1 **high** / 1 **high** | 0 / 0 | 73.90 **low** / 76.92 **low** |
| 11v11_amateur_vs_legendary_10min_3x1 | 3.67 **low** / 7.33 **high** | 16.67 **low** / 50.10 | 1 / 2 | 0.33 / 0 **low** | 0 / 0 | 78.37 / 74.53 **low** |

## 5v5 semi_pro vs amateur (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty semi_pro --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `2a908779a8a1eb08` | |
| 2 | `8ad95a51c38027f6` | |
| 3 | `49f06d3b93ba0643` | |

Match meta (mean over seeds): goals_total = 4, open_play_minutes = 10, open_play_pct_of_ticks = 94.25, shots_total = 35, ticks_simulated = 38206

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 1.67 | **1.50** |
| goals | 2.67 | 1.33 | **2** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 84.42 | 87.97 | **86.19** |
| possession_pct | 50.50 | 49.50 | **50** |
| shots | 20 | 15 | **17.50** |
| shots_on_target | 8 | 5 | **6.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 20 | 15 | **17.50** |
| goals_per_shot | 0.14 | 0.09 | **0.11** |
| mean_distance_m | 10.62 | 11.59 | **11.10** |
| outside_box_pct | 34.64 | 51.13 | **42.89** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 20 | 15 | **17.50** |
| sot_pct | 39.72 | 32.96 | **36.34** |
| xg | 4.06 | 2.76 | **3.41** |
| xg_per_10min | 4.06 | 2.76 | **3.41** |
| xg_per_shot | 0.20 | 0.18 | **0.19** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 154 | 153.7 | **153.8** |
| clearances_per_10min | 3 | 5.33 | **4.17** |
| completion.ground_pct | 87.92 | 86.34 | **87.13** |
| completion.lofted_pct | 39.06 | 31.31 | **35.19** |
| completion.switch_pct | 0 | 16.67 | **8.33** |
| completion.through_pct | 89.00 | 84.40 | **86.70** |
| completion_pct | 81.20 | 82.11 | **81.66** |
| forward_share_pct | 53.64 | 57.69 | **55.66** |
| ground_share_pct | 54.05 | 74.37 | **64.21** |
| intercepted_pct | 15.13 | 14.41 | **14.77** |
| lofted_share_pct | 14.69 | 6.99 | **10.84** |
| mean_length_m | 11.64 | 12.40 | **12.02** |
| restart_passes_per_10min | 14.67 | 11.33 | **13** |
| switch_share_pct | 2.01 | 2.21 | **2.11** |
| through_share_pct | 31.26 | 18.64 | **24.95** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 14.67 | 22.67 | **18.67** |
| interceptions_per_10min | 22 | 23 | **22.50** |
| tackle_attempts_per_10min | 21.67 | 8.33 | **15** |
| tackle_success_pct | 33.51 | 79.05 | **56.28** |
| tackles_won_per_10min | 7.33 | 6.67 | **7** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.37 | 0.39 | **0.38** |
| closing_down_median_s | 0.14 | 0.19 | **0.17** |
| closing_down_unpressed_pct | 38.16 | 37.87 | **38.01** |
| pressure_share_pct | 33.46 | 39.06 | **36.26** |
| receptions_per_10min | 169.7 | 174 | **171.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 3.70 | 7.87 | **5.79** |
| goals_within_10s_per_10min | 0.33 | 0.67 | **0.50** |
| high_turnovers_won_per_10min | 10.67 | 8.67 | **9.67** |
| shot_pct_of_high_turnovers | 52.36 | 62.04 | **57.20** |
| shots_within_10s_per_10min | 6 | 5.67 | **5.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 0.67 | **0.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 1.67 | **1.50** |
| fouls.challenge_per_10min | 1 | 1 | **1** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0 | **0.17** |
| fouls.impeding_per_10min | 0 | 0.67 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 1.67 | **1.50** |
| fouls_per_yellow | 2 | 2.50 | **2.25** |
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
| carrier_episodes_per_10min | 17.33 | 16.33 | **16.83** |
| controlled_player_episodes_per_10min | 90.67 | 90 | **90.33** |
| episodes_per_10min | 120 | 120 | **120** |
| initiated_per_10min | 56.67 | 63.33 | **60** |
| off_ball_episodes_per_10min | 86.33 | 86.33 | **86.33** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 27.78 | 66.30 | **47.04** |
| catches | 1.33 | 5.33 | **3.33** |
| claims_non_save | 0.33 | 1.67 | **1** |
| dive.count | 4.67 | 9.67 | **7.17** |
| dive.down_max_ticks | 34.33 | 41.67 | **38** |
| dive.down_mean_ticks | 16.48 | 21.47 | **18.97** |
| dive.duration_max_ticks | 56.33 | 61 | **58.67** |
| dive.duration_mean_ticks | 35.50 | 34.73 | **35.11** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 0 | 7.04 | **3.52** |
| dive.live_ball_down.airborne_ticks_per_10min | 57 | 103.7 | **80.33** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 70.67 | 110.3 | **90.50** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 17.67 | 2.33 | **10** |
| dive.live_ball_down_ticks | 88.33 | 112.7 | **100.5** |
| dive.live_ball_down_ticks_per_10min | 88.33 | 112.7 | **100.5** |
| dive.per_10min | 4.67 | 9.67 | **7.17** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 62.26 | 70.13 | **66.20** |
| excursion_mean_s | 0 | 0.03 | **0.01** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 1.67 | 7 | **4.33** |
| goals_conceded | 1.33 | 2.67 | **2** |
| goals_conceded_gk_gt3m_off_line | 1.33 | 1.33 | **1.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.32 | 1.88 | **1.60** |
| hands.hold_mean_s | 1.25 | 1.45 | **1.35** |
| hands.holds | 1.67 | 5.33 | **3.50** |
| line_dist_at_conceded_shot_mean_m | 2.57 | 2.54 | **2.56** |
| line_dist_max_m | 4.56 | 5.36 | **4.96** |
| line_dist_mean_m | 3.06 | 3.02 | **3.04** |
| parries | 3 | 3 | **3** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0 | 0.00 | **0.00** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 0 | 0.33 | **0.17** |
| rush_per_10min | 0 | 0.33 | **0.17** |
| saves | 5 | 8.33 | **6.67** |
| tips_over | 0.67 | 0 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 5.96 | 7.18 | **6.57** |
| attacking.anchor_dist_m.forward | 12.36 | 13.28 | **12.82** |
| attacking.anchor_dist_m.goalkeeper | 1.13 | 1.19 | **1.16** |
| attacking.anchor_dist_m.midfielder | 15.58 | 14.44 | **15.01** |
| attacking.anchor_dist_shape_m.defender | 6.64 | 6.33 | **6.48** |
| attacking.anchor_dist_shape_m.forward | 9.14 | 9.21 | **9.17** |
| attacking.anchor_dist_shape_m.midfielder | 10.30 | 9.02 | **9.66** |
| attacking.bbox_area_m2 | 400.9 | 370.4 | **385.6** |
| attacking.bbox_depth_m | 23.34 | 21.00 | **22.17** |
| attacking.bbox_width_m | 17.22 | 17.76 | **17.49** |
| attacking.length_m | 23.34 | 21.00 | **22.17** |
| attacking.nearest_mate_mean_m | 11.65 | 11.21 | **11.43** |
| attacking.nearest_mate_p10_m | 4.09 | 4.08 | **4.09** |
| attacking.pct_of_open_play | 47.02 | 52.98 | **50** |
| attacking.stretch_m | 10.78 | 10.25 | **10.51** |
| attacking.width_m | 17.22 | 17.76 | **17.49** |
| defending.anchor_dist_m.defender | 6.65 | 7.21 | **6.93** |
| defending.anchor_dist_m.forward | 14.63 | 16.39 | **15.51** |
| defending.anchor_dist_m.goalkeeper | 1.30 | 1.42 | **1.36** |
| defending.anchor_dist_m.midfielder | 13.21 | 13.26 | **13.23** |
| defending.anchor_dist_shape_m.defender | 8.10 | 8.42 | **8.26** |
| defending.anchor_dist_shape_m.forward | 8.78 | 9.43 | **9.11** |
| defending.anchor_dist_shape_m.midfielder | 7.75 | 7.37 | **7.56** |
| defending.bbox_area_m2 | 323.0 | 279.9 | **301.5** |
| defending.bbox_depth_m | 18.24 | 16.01 | **17.12** |
| defending.bbox_width_m | 17.11 | 16.89 | **17.00** |
| defending.length_m | 18.24 | 16.01 | **17.12** |
| defending.line_x_std_m | 5.61 | 4.66 | **5.14** |
| defending.line_x_variance_m2 | 51.89 | 35.80 | **43.84** |
| defending.nearest_mate_mean_m | 10.58 | 9.92 | **10.25** |
| defending.nearest_mate_p10_m | 4.59 | 4.40 | **4.50** |
| defending.pct_of_open_play | 52.98 | 47.02 | **50** |
| defending.pct_outfield_behind_ball | 71.14 | 66.10 | **68.62** |
| defending.stretch_m | 9.25 | 8.59 | **8.92** |
| defending.swarm2_pct | 0.28 | 0.72 | **0.50** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 17.11 | 16.89 | **17.00** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 30 | 26.33 | **28.17** |
| counterpress_pct | 41.88 | 51.91 | **46.89** |
| forward_recovery_speed_mps_0_5s | 6.53 | 6.27 | **6.40** |
| forward_sprint_share_0_5s | 60.25 | 54.90 | **57.58** |
| forward_sprint_share_0_5s_7mps | 50.45 | 44.83 | **47.64** |
| forwards_staying_high_mean | 0.79 | 0.60 | **0.69** |
| in_shape_at_turnover_pct | 59.61 | 44.70 | **52.15** |
| mid_recovery_speed_mps_0_5s | 6.27 | 6.34 | **6.31** |
| mid_sprint_share_0_5s | 56.99 | 56.76 | **56.88** |
| mid_sprint_share_0_5s_7mps | 48.72 | 47.84 | **48.28** |
| outfield_stamina_end_permille | 979.8 | 979.3 | **979.6** |
| pct_outfield_behind_ball_at_3s | 69.30 | 70.60 | **69.95** |
| pct_outfield_behind_ball_at_6s | 66.11 | 77.30 | **71.70** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 10.08 | 22.53 | **16.31** |
| time_to_shape_s | 0.75 | 1.01 | **0.88** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 14.43 | 32.46 | **23.44** |
| time_to_shape_static_s | 0.95 | 1.45 | **1.20** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.52 | 20.90 | **21.71** |
| cluster_pct | 2.02 | 2.57 | **2.29** |
| depth_m | 23.78 | 21.90 | **22.84** |
| forward_options_mean | 0.21 | 0.26 | **0.23** |
| nearest_option_dist_m | 12.76 | 12.25 | **12.51** |
| open_options_mean | 1.09 | 1.26 | **1.18** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 56.50 | 60.16 | **58.33** |
| passes_completed_tracked | 122 | 120.3 | **121.2** |
| release_pass_completed_pct | 70.83 | 86.11 | **78.47** |
| releases_per_10min | 12.33 | 6 | **9.17** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 2 | 1.67 | **1.83** |
| ticks_with_le1_option_pct | 64.67 | 55.29 | **59.98** |
| width_m | 16.78 | 17.20 | **16.99** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.37 | 13.58 | **13.47** |
| accel_gt10_pct | 45.37 | 45.84 | **45.61** |
| accel_mean_mps2 | 13.33 | 13.54 | **13.43** |
| class_time_pct.0 | 12.04 | 12.52 | **12.28** |
| class_time_pct.1 | 7.51 | 7.17 | **7.34** |
| class_time_pct.2 | 62.69 | 61.68 | **62.18** |
| class_time_pct.3 | 17.76 | 18.62 | **18.19** |
| dspeed_max_mps_per_tick | 6.54 | 6.74 | **6.64** |
| heading_change_p95_deg_per_tick_gt3mps | 4.96 | 4.89 | **4.92** |
| heading_change_pct.0_10 | 97.56 | 97.51 | **97.53** |
| heading_change_pct.10_45 | 2.42 | 2.48 | **2.45** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 11.85 | 10.92 | **11.39** |
| lateral_accel_mean_mps2 | 8.88 | 8.78 | **8.83** |
| reversals_per_player_min | 0.02 | 0.02 | **0.02** |
| side_flips_by_class.0_per_player_min | 107.1 | 92.10 | **99.60** |
| side_flips_by_class.0_share_pct | 45.01 | 41.90 | **43.46** |
| side_flips_by_class.1_per_player_min | 24.38 | 25.49 | **24.93** |
| side_flips_by_class.1_share_pct | 6.38 | 6.66 | **6.52** |
| side_flips_by_class.2_per_player_min | 18.72 | 18.90 | **18.81** |
| side_flips_by_class.2_share_pct | 40.91 | 42.39 | **41.65** |
| side_flips_by_class.3_per_player_min | 12.45 | 13.33 | **12.89** |
| side_flips_by_class.3_share_pct | 7.69 | 9.05 | **8.37** |
| side_flips_cause.desired_per_player_min | 12.54 | 11.98 | **12.26** |
| side_flips_cause.filter_per_player_min | 13.11 | 12.42 | **12.76** |
| side_flips_cause.limiter_per_player_min | 1.32 | 1.59 | **1.46** |
| side_flips_cause.sampler_per_player_min | 1.69 | 1.49 | **1.59** |
| side_flips_per_player_min | 28.65 | 27.48 | **28.07** |
| side_flips_schmitt_per_player_min | 40.02 | 39.83 | **39.92** |
| side_flips_speed_ge3_per_player_min | 37.95 | 35.89 | **36.92** |
| side_flips_speed_lt3_per_player_min | 10.79 | 9.94 | **10.36** |
| speed_oscillation_pct | 5.41 | 5.65 | **5.53** |
| turn_rate_mean_deg_per_s | 113.2 | 112.1 | **112.6** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.15 | 0.15 | **0.15** |
| any.depth_mean_m | 0.15 | 0.15 | **0.15** |
| any.events_per_min | 0.07 | 0.07 | **0.07** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.07 | 0.07 | **0.07** |
| any.ticks_per_min | 0.07 | 0.07 | **0.07** |
| correction_vel_corrected_p50_mps | 0.34 | 0.35 | **0.35** |
| correction_vel_corrected_p99_mps | 12.10 | 10.78 | **11.44** |
| correction_vel_corrected_pct | 0.10 | 0.11 | **0.11** |
| correction_vel_max_mps | 12.59 | 12.11 | **12.35** |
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
| teammate.depth_mean_m | 0.07 | 0.07 | **0.07** |
| teammate.events_per_min | 0.03 | 0.03 | **0.03** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.03 | 0.03 | **0.03** |
| teammate.ticks_per_min | 0.03 | 0.03 | **0.03** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 14.67 | 14.67 | **14.67** |
| depth.mean_cm | 22.00 | 22.00 | **22.00** |
| depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.67 | 0.67 | **0.67** |
| depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 34.66 | 36.71 | **35.68** |
| dual_chaser_pct_of_loose | 18.08 | 20.66 | **19.37** |
| dual_chaser_ticks_per_min | 355.9 | 407.3 | **381.6** |
| engagers3_pct_of_carrier_ticks | 0.04 | 0 | **0.02** |
| engagers3_ticks_per_min | 0.33 | 0 | **0.17** |
| mark_steal_per_defender_min | 0.18 | 0.37 | **0.28** |
| max_simultaneous_chasers | 3.67 | 4 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 11.67 | 7 | **9.33** |
| headers_clear | 0 | 0.33 | **0.17** |
| headers_pass | 8.33 | 5.67 | **7** |
| headers_shot | 3.33 | 1 | **2.17** |
| jumps_gk | 5.33 | 11 | **8.17** |
| jumps_outfield | 24 | 21.67 | **22.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 22.17 | 17.12 | 31-46 |
| width_m | 17.49 | 17.00 | 35-48 |
| stretch_m | 10.51 | 8.92 | 7-16 |
| nearest_mate_mean_m | 11.43 | 10.25 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.09 | 4.50 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 amateur vs semi_pro (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `832a7e137efc310c` | |
| 2 | `365584ef1656991c` | |
| 3 | `0ad8f9f89b0b7e75` | |

Match meta (mean over seeds): goals_total = 7.33, open_play_minutes = 10, open_play_pct_of_ticks = 91.23, shots_total = 40.67, ticks_simulated = 39462.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 0.67 | **1** |
| goals | 0.67 | 6.67 | **3.67** |
| offsides | 0.67 | 1.33 | **1** |
| passes_completed_pct | 89.02 | 87.04 | **88.03** |
| possession_pct | 43.47 | 56.53 | **50** |
| shots | 13.67 | 27 | **20.33** |
| shots_on_target | 1.33 | 15 | **8.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 13.67 | 27 | **20.33** |
| goals_per_shot | 0.04 | 0.25 | **0.14** |
| mean_distance_m | 13.56 | 9.70 | **11.63** |
| outside_box_pct | 71.32 | 21.42 | **46.37** |
| penalties | 0 | 0 | **0** |
| per_10min | 13.67 | 27 | **20.33** |
| sot_pct | 8.04 | 55.80 | **31.92** |
| xg | 1.81 | 6.53 | **4.17** |
| xg_per_10min | 1.81 | 6.53 | **4.17** |
| xg_per_shot | 0.13 | 0.24 | **0.19** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 133 | 170 | **151.5** |
| clearances_per_10min | 4.33 | 1.67 | **3** |
| completion.ground_pct | 85.97 | 90.84 | **88.40** |
| completion.lofted_pct | 29.63 | 54.21 | **41.92** |
| completion.switch_pct | 66.67 | 55.56 | **61.11** |
| completion.through_pct | 89.92 | 89.87 | **89.89** |
| completion_pct | 83.20 | 86.60 | **84.90** |
| forward_share_pct | 59.72 | 53.74 | **56.73** |
| ground_share_pct | 71.04 | 54.11 | **62.58** |
| intercepted_pct | 13.57 | 10.50 | **12.04** |
| lofted_share_pct | 6.84 | 10.85 | **8.85** |
| mean_length_m | 11.61 | 12.52 | **12.07** |
| restart_passes_per_10min | 16.33 | 17.33 | **16.83** |
| switch_share_pct | 2.57 | 1.58 | **2.08** |
| through_share_pct | 22.13 | 35.03 | **28.58** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 16.33 | 13.33 | **14.83** |
| interceptions_per_10min | 17.67 | 18 | **17.83** |
| tackle_attempts_per_10min | 8.33 | 22.33 | **15.33** |
| tackle_success_pct | 73.57 | 41.86 | **57.72** |
| tackles_won_per_10min | 6 | 9.33 | **7.67** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.34 | 0.31 | **0.32** |
| closing_down_median_s | 0.21 | 0.08 | **0.14** |
| closing_down_unpressed_pct | 40.36 | 39.66 | **40.01** |
| pressure_share_pct | 46.02 | 37.80 | **41.91** |
| receptions_per_10min | 195.3 | 151 | **173.2** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 4.76 | 15.88 | **10.32** |
| goals_within_10s_per_10min | 0.33 | 2.33 | **1.33** |
| high_turnovers_won_per_10min | 4 | 14.67 | **9.33** |
| shot_pct_of_high_turnovers | 53.57 | 56.24 | **54.91** |
| shots_within_10s_per_10min | 3 | 9 | **6** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.67 | **0.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 0.67 | **1** |
| fouls.challenge_per_10min | 1 | 0.67 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0 | **0.17** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 0.67 | **1** |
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
| carrier_episodes_per_10min | 12.33 | 22 | **17.17** |
| controlled_player_episodes_per_10min | 81.67 | 95.33 | **88.50** |
| episodes_per_10min | 124 | 124 | **124** |
| initiated_per_10min | 61.33 | 62.67 | **62** |
| off_ball_episodes_per_10min | 89.67 | 89.67 | **89.67** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 38.05 | 66.67 | **52.36** |
| catches | 5.33 | 1.67 | **3.50** |
| claims_non_save | 2.67 | 0.67 | **1.67** |
| dive.count | 13.33 | 3.33 | **8.33** |
| dive.down_max_ticks | 42.67 | 28.67 | **35.67** |
| dive.down_mean_ticks | 16.10 | 12.24 | **14.17** |
| dive.duration_max_ticks | 61.67 | 45 | **53.33** |
| dive.duration_mean_ticks | 29.24 | 29.87 | **29.56** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 8.89 | 11.11 | **10** |
| dive.live_ball_down.airborne_ticks_per_10min | 157 | 44.67 | **100.8** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 197.3 | 53.33 | **125.3** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 35 | 8.67 | **21.83** |
| dive.live_ball_down_ticks | 232.3 | 62 | **147.2** |
| dive.live_ball_down_ticks_per_10min | 232.3 | 62 | **147.2** |
| dive.per_10min | 13.33 | 3.33 | **8.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 57.14 | 55.96 | **56.55** |
| excursion_mean_s | 0.12 | 0.13 | **0.13** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 8 | 2.33 | **5.17** |
| goals_conceded | 6.67 | 0.67 | **3.67** |
| goals_conceded_gk_gt3m_off_line | 2.33 | 0.67 | **1.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.14 | 1.73 | **1.93** |
| hands.hold_mean_s | 1.23 | 1.35 | **1.29** |
| hands.holds | 6.33 | 2.33 | **4.33** |
| line_dist_at_conceded_shot_mean_m | 2.39 | 1.28 | **1.83** |
| line_dist_max_m | 5.43 | 5.58 | **5.51** |
| line_dist_mean_m | 2.99 | 3.11 | **3.05** |
| parries | 6.33 | 1 | **3.67** |
| parry_central_rest_pct | 8.93 | 0 | **4.46** |
| pct_outside_6yd | 0.02 | 0.04 | **0.03** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 1 | 0 | **0.50** |
| rush_count | 0 | 0.33 | **0.17** |
| rush_per_10min | 0 | 0.33 | **0.17** |
| saves | 13.67 | 3 | **8.33** |
| tips_over | 2 | 0.33 | **1.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 6.35 | 7.05 | **6.70** |
| attacking.anchor_dist_m.forward | 14.16 | 11.26 | **12.71** |
| attacking.anchor_dist_m.goalkeeper | 1.20 | 1.12 | **1.16** |
| attacking.anchor_dist_m.midfielder | 15.29 | 15.25 | **15.27** |
| attacking.anchor_dist_shape_m.defender | 5.86 | 6.76 | **6.31** |
| attacking.anchor_dist_shape_m.forward | 9.17 | 8.87 | **9.02** |
| attacking.anchor_dist_shape_m.midfielder | 10.42 | 9.16 | **9.79** |
| attacking.bbox_area_m2 | 342.2 | 420.1 | **381.1** |
| attacking.bbox_depth_m | 20.45 | 23.95 | **22.20** |
| attacking.bbox_width_m | 16.59 | 17.47 | **17.03** |
| attacking.length_m | 20.45 | 23.95 | **22.20** |
| attacking.nearest_mate_mean_m | 10.71 | 11.99 | **11.35** |
| attacking.nearest_mate_p10_m | 3.91 | 4.06 | **3.98** |
| attacking.pct_of_open_play | 47.59 | 52.41 | **50** |
| attacking.stretch_m | 9.77 | 11.01 | **10.39** |
| attacking.width_m | 16.59 | 17.47 | **17.03** |
| defending.anchor_dist_m.defender | 7.04 | 6.92 | **6.98** |
| defending.anchor_dist_m.forward | 18.03 | 13.39 | **15.71** |
| defending.anchor_dist_m.goalkeeper | 1.44 | 1.24 | **1.34** |
| defending.anchor_dist_m.midfielder | 14.69 | 12.56 | **13.63** |
| defending.anchor_dist_shape_m.defender | 8.75 | 7.77 | **8.26** |
| defending.anchor_dist_shape_m.forward | 9.92 | 8.50 | **9.21** |
| defending.anchor_dist_shape_m.midfielder | 8.62 | 7.52 | **8.07** |
| defending.bbox_area_m2 | 253.2 | 339.6 | **296.4** |
| defending.bbox_depth_m | 14.77 | 19.07 | **16.92** |
| defending.bbox_width_m | 16.43 | 17.36 | **16.90** |
| defending.length_m | 14.77 | 19.07 | **16.92** |
| defending.line_x_std_m | 4.40 | 5.75 | **5.08** |
| defending.line_x_variance_m2 | 33.70 | 51.98 | **42.84** |
| defending.nearest_mate_mean_m | 9.42 | 10.92 | **10.17** |
| defending.nearest_mate_p10_m | 3.79 | 4.57 | **4.18** |
| defending.pct_of_open_play | 52.41 | 47.59 | **50** |
| defending.pct_outfield_behind_ball | 63.49 | 73.27 | **68.38** |
| defending.stretch_m | 8.13 | 9.52 | **8.83** |
| defending.swarm2_pct | 2.08 | 0.79 | **1.44** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.43 | 17.36 | **16.90** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 28 | 24 | **26** |
| counterpress_pct | 36.09 | 40.04 | **38.06** |
| forward_recovery_speed_mps_0_5s | 6.30 | 6.57 | **6.43** |
| forward_sprint_share_0_5s | 57.63 | 61.06 | **59.34** |
| forward_sprint_share_0_5s_7mps | 45.51 | 50.08 | **47.80** |
| forwards_staying_high_mean | 0.80 | 0.63 | **0.71** |
| in_shape_at_turnover_pct | 34.22 | 63.49 | **48.85** |
| mid_recovery_speed_mps_0_5s | 6.24 | 6.56 | **6.40** |
| mid_sprint_share_0_5s | 57.07 | 63.27 | **60.17** |
| mid_sprint_share_0_5s_7mps | 46.84 | 54.48 | **50.66** |
| outfield_stamina_end_permille | 993.1 | 987.3 | **990.2** |
| pct_outfield_behind_ball_at_3s | 61.02 | 71.48 | **66.25** |
| pct_outfield_behind_ball_at_6s | 64.83 | 69.67 | **67.25** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 16.37 | 12.40 | **14.39** |
| time_to_shape_s | 1.31 | 0.60 | **0.95** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 36.78 | 22.07 | **29.43** |
| time_to_shape_static_s | 1.65 | 0.56 | **1.10** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.47 | 25.56 | **22.01** |
| cluster_pct | 2.45 | 2.07 | **2.26** |
| depth_m | 21.66 | 24.69 | **23.18** |
| forward_options_mean | 0.26 | 0.17 | **0.22** |
| nearest_option_dist_m | 12.30 | 12.81 | **12.55** |
| open_options_mean | 1.17 | 0.99 | **1.08** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 59.17 | 57.53 | **58.35** |
| passes_completed_tracked | 105.7 | 145.3 | **125.5** |
| release_pass_completed_pct | 50.48 | 58.50 | **54.49** |
| releases_per_10min | 4.33 | 14.33 | **9.33** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 2 | 4.33 | **3.17** |
| ticks_with_le1_option_pct | 60.69 | 67.72 | **64.20** |
| width_m | 16.13 | 16.99 | **16.56** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.60 | 13.26 | **13.43** |
| accel_gt10_pct | 46.47 | 44.59 | **45.53** |
| accel_mean_mps2 | 13.55 | 13.23 | **13.39** |
| class_time_pct.0 | 11.49 | 12.81 | **12.15** |
| class_time_pct.1 | 8.61 | 6.45 | **7.53** |
| class_time_pct.2 | 61.64 | 62.54 | **62.09** |
| class_time_pct.3 | 18.26 | 18.20 | **18.23** |
| dspeed_max_mps_per_tick | 6.51 | 6.95 | **6.73** |
| heading_change_p95_deg_per_tick_gt3mps | 4.90 | 4.97 | **4.94** |
| heading_change_pct.0_10 | 97.50 | 97.52 | **97.51** |
| heading_change_pct.10_45 | 2.49 | 2.47 | **2.48** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 11.05 | 12.12 | **11.59** |
| lateral_accel_mean_mps2 | 8.68 | 8.89 | **8.78** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 88.71 | 106.1 | **97.43** |
| side_flips_by_class.0_share_pct | 36.91 | 46.29 | **41.60** |
| side_flips_by_class.1_per_player_min | 29.04 | 23.98 | **26.51** |
| side_flips_by_class.1_share_pct | 9.04 | 5.26 | **7.15** |
| side_flips_by_class.2_per_player_min | 19.76 | 18.83 | **19.30** |
| side_flips_by_class.2_share_pct | 44.14 | 40.11 | **42.13** |
| side_flips_by_class.3_per_player_min | 14.93 | 13.46 | **14.19** |
| side_flips_by_class.3_share_pct | 9.91 | 8.34 | **9.13** |
| side_flips_cause.desired_per_player_min | 11.35 | 13.27 | **12.31** |
| side_flips_cause.filter_per_player_min | 13.20 | 12.91 | **13.06** |
| side_flips_cause.limiter_per_player_min | 1.43 | 1.49 | **1.46** |
| side_flips_cause.sampler_per_player_min | 1.61 | 1.67 | **1.64** |
| side_flips_per_player_min | 27.59 | 29.35 | **28.47** |
| side_flips_schmitt_per_player_min | 41.01 | 40.04 | **40.52** |
| side_flips_speed_ge3_per_player_min | 35.21 | 38.97 | **37.09** |
| side_flips_speed_lt3_per_player_min | 11.70 | 11.17 | **11.43** |
| speed_oscillation_pct | 5.61 | 5.46 | **5.54** |
| turn_rate_mean_deg_per_s | 113.1 | 112.5 | **112.8** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.00 | 0.00 | **0.00** |
| any.depth_mean_m | 0.00 | 0.00 | **0.00** |
| any.events_per_min | 0.07 | 0.07 | **0.07** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0 | 0 | **0** |
| any.ticks_per_min | 0.10 | 0.10 | **0.10** |
| correction_vel_corrected_p50_mps | 0.38 | 0.41 | **0.40** |
| correction_vel_corrected_p99_mps | 12.41 | 11.92 | **12.17** |
| correction_vel_corrected_pct | 0.10 | 0.11 | **0.11** |
| correction_vel_max_mps | 13.08 | 12.91 | **13.00** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.06 | 0.07 | **0.07** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.07 | 0.07 | **0.07** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.10 | 0.10 | **0.10** |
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
| depth.carrier_episode_mean_ticks | 1.50 | 1.50 | **1.50** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 0.22 | 0.22 | **0.22** |
| depth.mean_cm | 0.51 | 0.51 | **0.51** |
| depth.onset_closing_speed_mean_mps | 5.76 | 5.76 | **5.76** |
| depth.onset_closing_speed_shallow_mean_mps | 5.76 | 5.76 | **5.76** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 34.95 | 35.82 | **35.38** |
| dual_chaser_pct_of_loose | 22.74 | 17.76 | **20.25** |
| dual_chaser_ticks_per_min | 442.0 | 345.6 | **393.8** |
| engagers3_pct_of_carrier_ticks | 0.08 | 0 | **0.04** |
| engagers3_ticks_per_min | 0.80 | 0 | **0.40** |
| mark_steal_per_defender_min | 0.25 | 0.28 | **0.27** |
| max_simultaneous_chasers | 4.67 | 4 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 7 | 12.67 | **9.83** |
| headers_clear | 2 | 0 | **1** |
| headers_pass | 4.67 | 8.33 | **6.50** |
| headers_shot | 0.33 | 4.33 | **2.33** |
| jumps_gk | 13.33 | 4.67 | **9** |
| jumps_outfield | 21 | 21.33 | **21.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 22.20 | 16.92 | 31-46 |
| width_m | 17.03 | 16.90 | 35-48 |
| stretch_m | 10.39 | 8.83 | 7-16 |
| nearest_mate_mean_m | 11.35 | 10.17 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.98 | 4.18 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs semi_pro (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `0ef85d50cf6f5e33` | |
| 2 | `75d1870182bb686e` | |
| 3 | `1d4d9ee6024075e7` | |

Match meta (mean over seeds): goals_total = 5.33, open_play_minutes = 10.03, open_play_pct_of_ticks = 93.38, shots_total = 36, ticks_simulated = 38660.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 1 | **0.83** |
| goals | 3 | 2.33 | **2.67** |
| offsides | 1 | 0 | **0.50** |
| passes_completed_pct | 86.45 | 86.56 | **86.50** |
| possession_pct | 47.53 | 52.47 | **50** |
| shots | 18.67 | 17.33 | **18** |
| shots_on_target | 7 | 8.67 | **7.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 18.67 | 17.33 | **18** |
| goals_per_shot | 0.17 | 0.13 | **0.15** |
| mean_distance_m | 10.46 | 10.93 | **10.70** |
| outside_box_pct | 25.67 | 39.96 | **32.81** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 18.61 | 17.29 | **17.95** |
| sot_pct | 37.61 | 50.41 | **44.01** |
| xg | 3.86 | 3.37 | **3.61** |
| xg_per_10min | 3.85 | 3.36 | **3.60** |
| xg_per_shot | 0.21 | 0.19 | **0.20** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 178.5 | 184.2 | **181.3** |
| clearances_per_10min | 7.31 | 2.66 | **4.98** |
| completion.ground_pct | 91.85 | 90.34 | **91.10** |
| completion.lofted_pct | 43.98 | 30.18 | **37.08** |
| completion.switch_pct | 52.22 | 22.22 | **37.22** |
| completion.through_pct | 91.46 | 89.97 | **90.72** |
| completion_pct | 84.92 | 85.85 | **85.39** |
| forward_share_pct | 55.28 | 56.54 | **55.91** |
| ground_share_pct | 48.85 | 54.23 | **51.54** |
| intercepted_pct | 12.85 | 12.38 | **12.62** |
| lofted_share_pct | 14.02 | 7.02 | **10.52** |
| mean_length_m | 11.79 | 11.65 | **11.72** |
| restart_passes_per_10min | 13.96 | 11.64 | **12.80** |
| switch_share_pct | 2.23 | 0.89 | **1.56** |
| through_share_pct | 37.13 | 38.75 | **37.94** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 21.94 | 23.27 | **22.60** |
| interceptions_per_10min | 22.93 | 22.93 | **22.93** |
| tackle_attempts_per_10min | 28.92 | 25.92 | **27.42** |
| tackle_success_pct | 48 | 54.32 | **51.16** |
| tackles_won_per_10min | 13.96 | 13.96 | **13.96** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.26 | 0.34 | **0.30** |
| closing_down_median_s | 0.06 | 0.11 | **0.08** |
| closing_down_unpressed_pct | 41.14 | 39.00 | **40.07** |
| pressure_share_pct | 39.62 | 35.45 | **37.54** |
| receptions_per_10min | 211.4 | 208.4 | **209.9** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 9.17 | 11.87 | **10.52** |
| goals_within_10s_per_10min | 1.66 | 1.33 | **1.50** |
| high_turnovers_won_per_10min | 14.96 | 11.30 | **13.13** |
| shot_pct_of_high_turnovers | 48.47 | 61.87 | **55.17** |
| shots_within_10s_per_10min | 7.64 | 7.64 | **7.64** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.33 | **0.33** |
| blue_cards | 0 | 0.33 | **0.17** |
| fouls | 0.67 | 1 | **0.83** |
| fouls.challenge_per_10min | 0.67 | 0 | **0.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.33 | **0.17** |
| fouls.impeding_per_10min | 0 | 0.67 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 1.00 | **0.83** |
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
| carrier_episodes_per_10min | 18.28 | 19.95 | **19.11** |
| controlled_player_episodes_per_10min | 88.09 | 82.44 | **85.26** |
| episodes_per_10min | 121.7 | 121.7 | **121.7** |
| initiated_per_10min | 64.82 | 56.84 | **60.83** |
| off_ball_episodes_per_10min | 83.43 | 83.43 | **83.43** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 33.54 | 45.83 | **39.68** |
| catches | 3.33 | 3.33 | **3.33** |
| claims_non_save | 0.33 | 1 | **0.67** |
| dive.count | 10.33 | 10 | **10.17** |
| dive.down_max_ticks | 42.67 | 35 | **38.83** |
| dive.down_mean_ticks | 15.82 | 16.27 | **16.04** |
| dive.duration_max_ticks | 62.67 | 49.33 | **56** |
| dive.duration_mean_ticks | 27.57 | 26.74 | **27.15** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 6.36 | 12.50 | **9.43** |
| dive.live_ball_down.airborne_ticks_per_10min | 128.6 | 104.0 | **116.3** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 148.6 | 124.0 | **136.3** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 18.94 | 16.94 | **17.94** |
| dive.live_ball_down_ticks | 168 | 141.3 | **154.7** |
| dive.live_ball_down_ticks_per_10min | 167.5 | 140.9 | **154.2** |
| dive.per_10min | 10.30 | 9.97 | **10.14** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 55.79 | 53.64 | **54.72** |
| excursion_mean_s | 0 | 0.09 | **0.05** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 3.67 | 4.33 | **4** |
| goals_conceded | 2.33 | 3 | **2.67** |
| goals_conceded_gk_gt3m_off_line | 1 | 2.67 | **1.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.00 | 1.69 | **1.85** |
| hands.hold_mean_s | 1.45 | 1.46 | **1.45** |
| hands.holds | 3.67 | 4 | **3.83** |
| line_dist_at_conceded_shot_mean_m | 2.94 | 3.38 | **3.16** |
| line_dist_max_m | 5.38 | 5.46 | **5.42** |
| line_dist_mean_m | 3.07 | 3.07 | **3.07** |
| parries | 6.33 | 3.33 | **4.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0 | 0.02 | **0.01** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 0 | 0 | **0** |
| rush_per_10min | 0 | 0 | **0** |
| saves | 10 | 7.67 | **8.83** |
| tips_over | 0.33 | 1 | **0.67** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 6.50 | 6.20 | **6.35** |
| attacking.anchor_dist_m.forward | 13.22 | 13.16 | **13.19** |
| attacking.anchor_dist_m.goalkeeper | 1.17 | 1.15 | **1.16** |
| attacking.anchor_dist_m.midfielder | 14.84 | 15.02 | **14.93** |
| attacking.anchor_dist_shape_m.defender | 6.52 | 6.22 | **6.37** |
| attacking.anchor_dist_shape_m.forward | 9.33 | 9.44 | **9.39** |
| attacking.anchor_dist_shape_m.midfielder | 9.54 | 9.92 | **9.73** |
| attacking.bbox_area_m2 | 373.3 | 351.0 | **362.2** |
| attacking.bbox_depth_m | 21.67 | 21.54 | **21.61** |
| attacking.bbox_width_m | 16.92 | 16.20 | **16.56** |
| attacking.length_m | 21.67 | 21.54 | **21.61** |
| attacking.nearest_mate_mean_m | 11.17 | 11.03 | **11.10** |
| attacking.nearest_mate_p10_m | 3.80 | 3.89 | **3.85** |
| attacking.pct_of_open_play | 50.26 | 49.74 | **50** |
| attacking.stretch_m | 10.22 | 10.01 | **10.11** |
| attacking.width_m | 16.92 | 16.20 | **16.56** |
| defending.anchor_dist_m.defender | 6.75 | 6.83 | **6.79** |
| defending.anchor_dist_m.forward | 15.26 | 15.65 | **15.46** |
| defending.anchor_dist_m.goalkeeper | 1.32 | 1.35 | **1.34** |
| defending.anchor_dist_m.midfielder | 13.50 | 14.19 | **13.85** |
| defending.anchor_dist_shape_m.defender | 7.99 | 8.23 | **8.11** |
| defending.anchor_dist_shape_m.forward | 9.56 | 9.44 | **9.50** |
| defending.anchor_dist_shape_m.midfielder | 8.25 | 8.85 | **8.55** |
| defending.bbox_area_m2 | 294.0 | 291.1 | **292.6** |
| defending.bbox_depth_m | 17.15 | 17.15 | **17.15** |
| defending.bbox_width_m | 16.68 | 16.43 | **16.55** |
| defending.length_m | 17.15 | 17.15 | **17.15** |
| defending.line_x_std_m | 5.50 | 5.50 | **5.50** |
| defending.line_x_variance_m2 | 47.77 | 50.08 | **48.92** |
| defending.nearest_mate_mean_m | 10.02 | 10.10 | **10.06** |
| defending.nearest_mate_p10_m | 4.15 | 4.19 | **4.17** |
| defending.pct_of_open_play | 49.74 | 50.26 | **50** |
| defending.pct_outfield_behind_ball | 67.08 | 68.85 | **67.97** |
| defending.stretch_m | 8.87 | 8.85 | **8.86** |
| defending.swarm2_pct | 0.93 | 1.09 | **1.01** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.68 | 16.43 | **16.55** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 35.90 | 41.88 | **38.89** |
| counterpress_pct | 52.48 | 49.82 | **51.15** |
| forward_recovery_speed_mps_0_5s | 6.41 | 6.42 | **6.41** |
| forward_sprint_share_0_5s | 58.04 | 57.59 | **57.81** |
| forward_sprint_share_0_5s_7mps | 46.49 | 47.09 | **46.79** |
| forwards_staying_high_mean | 0.75 | 0.66 | **0.70** |
| in_shape_at_turnover_pct | 51.18 | 45.32 | **48.25** |
| mid_recovery_speed_mps_0_5s | 6.35 | 6.27 | **6.31** |
| mid_sprint_share_0_5s | 58.75 | 56.69 | **57.72** |
| mid_sprint_share_0_5s_7mps | 49.62 | 47.33 | **48.48** |
| outfield_stamina_end_permille | 945.1 | 978.8 | **962.0** |
| pct_outfield_behind_ball_at_3s | 68.23 | 67.82 | **68.03** |
| pct_outfield_behind_ball_at_6s | 69.09 | 73.69 | **71.39** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 12.83 | 15.05 | **13.94** |
| time_to_shape_s | 0.87 | 0.71 | **0.79** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 28.72 | 26.45 | **27.58** |
| time_to_shape_static_s | 0.78 | 0.56 | **0.67** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.29 | 23.52 | **22.40** |
| cluster_pct | 3.20 | 3.30 | **3.25** |
| depth_m | 22.74 | 22.73 | **22.73** |
| forward_options_mean | 0.25 | 0.16 | **0.21** |
| nearest_option_dist_m | 12.44 | 12.24 | **12.34** |
| open_options_mean | 1.17 | 1.11 | **1.14** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 60.18 | 61.48 | **60.83** |
| passes_completed_tracked | 148.7 | 153.7 | **151.2** |
| release_pass_completed_pct | 67.00 | 72.53 | **69.76** |
| releases_per_10min | 17.96 | 10.97 | **14.47** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 3.66 | 1.00 | **2.33** |
| ticks_with_le1_option_pct | 61.46 | 62.54 | **62.00** |
| width_m | 16.07 | 15.95 | **16.01** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.96 | 14.02 | **13.99** |
| accel_gt10_pct | 47.31 | 47.30 | **47.31** |
| accel_mean_mps2 | 13.88 | 13.95 | **13.91** |
| class_time_pct.0 | 12.34 | 12.61 | **12.48** |
| class_time_pct.1 | 7.50 | 7.43 | **7.46** |
| class_time_pct.2 | 63.37 | 62.37 | **62.87** |
| class_time_pct.3 | 16.78 | 17.59 | **17.19** |
| dspeed_max_mps_per_tick | 6.79 | 6.24 | **6.51** |
| heading_change_p95_deg_per_tick_gt3mps | 5.04 | 5.05 | **5.04** |
| heading_change_pct.0_10 | 97.30 | 97.45 | **97.37** |
| heading_change_pct.10_45 | 2.69 | 2.54 | **2.62** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 13.35 | 13.83 | **13.59** |
| lateral_accel_mean_mps2 | 9.19 | 9.40 | **9.30** |
| reversals_per_player_min | 0.02 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 108.5 | 104.7 | **106.6** |
| side_flips_by_class.0_share_pct | 41.64 | 40.97 | **41.31** |
| side_flips_by_class.1_per_player_min | 30.85 | 31.89 | **31.37** |
| side_flips_by_class.1_share_pct | 7.19 | 7.37 | **7.28** |
| side_flips_by_class.2_per_player_min | 21.86 | 22.23 | **22.04** |
| side_flips_by_class.2_share_pct | 43.06 | 42.98 | **43.02** |
| side_flips_by_class.3_per_player_min | 15.57 | 15.94 | **15.75** |
| side_flips_by_class.3_share_pct | 8.11 | 8.68 | **8.39** |
| side_flips_cause.desired_per_player_min | 14.47 | 14.17 | **14.32** |
| side_flips_cause.filter_per_player_min | 14.05 | 15.06 | **14.55** |
| side_flips_cause.limiter_per_player_min | 1.73 | 1.27 | **1.50** |
| side_flips_cause.sampler_per_player_min | 1.91 | 1.75 | **1.83** |
| side_flips_per_player_min | 32.16 | 32.24 | **32.20** |
| side_flips_schmitt_per_player_min | 43.89 | 44.00 | **43.94** |
| side_flips_speed_ge3_per_player_min | 41.34 | 42.28 | **41.81** |
| side_flips_speed_lt3_per_player_min | 13.17 | 11.76 | **12.47** |
| speed_oscillation_pct | 5.69 | 5.69 | **5.69** |
| turn_rate_mean_deg_per_s | 118.1 | 117.9 | **118.0** |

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
| correction_vel_corrected_p50_mps | 0.36 | 0.36 | **0.36** |
| correction_vel_corrected_p99_mps | 12.05 | 12.54 | **12.29** |
| correction_vel_corrected_pct | 0.12 | 0.12 | **0.12** |
| correction_vel_max_mps | 14.13 | 13.16 | **13.64** |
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
| cruise_over72_pct | 36.51 | 35.81 | **36.16** |
| dual_chaser_pct_of_loose | 21.58 | 19.90 | **20.74** |
| dual_chaser_ticks_per_min | 414.3 | 382.1 | **398.2** |
| engagers3_pct_of_carrier_ticks | 0.06 | 0.04 | **0.05** |
| engagers3_ticks_per_min | 0.50 | 0.30 | **0.40** |
| mark_steal_per_defender_min | 0.17 | 0.19 | **0.18** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 13.67 | 8.67 | **11.17** |
| headers_clear | 0.33 | 1.67 | **1** |
| headers_pass | 11 | 6.33 | **8.67** |
| headers_shot | 2.33 | 0.67 | **1.50** |
| jumps_gk | 11 | 9.33 | **10.17** |
| jumps_outfield | 25 | 23.33 | **24.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 21.61 | 17.15 | 31-46 |
| width_m | 16.56 | 16.55 | 35-48 |
| stretch_m | 10.11 | 8.86 | 7-16 |
| nearest_mate_mean_m | 11.10 | 10.06 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.85 | 4.17 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 semi_pro vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty semi_pro --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `c17c2d82895154f1` | |
| 2 | `faa6cf56ca792faf` | |
| 3 | `56792f5a5a1e24fb` | |

Match meta (mean over seeds): goals_total = 7, open_play_minutes = 10.02, open_play_pct_of_ticks = 91.97, shots_total = 40.33, ticks_simulated = 39232

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 2 | 0.33 | **1.17** |
| goals | 3.67 | 3.33 | **3.50** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 85.57 | 86.25 | **85.91** |
| possession_pct | 50.33 | 49.67 | **50** |
| shots | 16.67 | 23.67 | **20.17** |
| shots_on_target | 7 | 11.33 | **9.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 16.67 | 23.67 | **20.17** |
| goals_per_shot | 0.23 | 0.15 | **0.19** |
| mean_distance_m | 10.40 | 10.21 | **10.30** |
| outside_box_pct | 37.45 | 24.89 | **31.17** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 16.63 | 23.62 | **20.12** |
| sot_pct | 42.21 | 47.87 | **45.04** |
| xg | 3.76 | 5.13 | **4.45** |
| xg_per_10min | 3.75 | 5.12 | **4.44** |
| xg_per_shot | 0.23 | 0.22 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 151.4 | 191.3 | **171.3** |
| clearances_per_10min | 4.32 | 2.66 | **3.49** |
| completion.ground_pct | 88.01 | 94.85 | **91.43** |
| completion.lofted_pct | 50.56 | 47.28 | **48.92** |
| completion.switch_pct | 55.56 | 65.56 | **60.56** |
| completion.through_pct | 91.01 | 89.95 | **90.48** |
| completion_pct | 84.51 | 86.61 | **85.56** |
| forward_share_pct | 54.76 | 55.83 | **55.29** |
| ground_share_pct | 51.98 | 50.76 | **51.37** |
| intercepted_pct | 13.73 | 10.07 | **11.90** |
| lofted_share_pct | 12.16 | 13.01 | **12.59** |
| mean_length_m | 11.96 | 12.20 | **12.08** |
| restart_passes_per_10min | 12.64 | 15.63 | **14.14** |
| switch_share_pct | 1.78 | 2.67 | **2.23** |
| through_share_pct | 35.86 | 36.23 | **36.04** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 22.62 | 19.63 | **21.12** |
| interceptions_per_10min | 19.29 | 20.63 | **19.96** |
| tackle_attempts_per_10min | 26.28 | 27.61 | **26.95** |
| tackle_success_pct | 52.55 | 57.91 | **55.23** |
| tackles_won_per_10min | 13.64 | 15.63 | **14.64** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.30 | 0.36 | **0.33** |
| closing_down_median_s | 0.10 | 0.07 | **0.09** |
| closing_down_unpressed_pct | 40.88 | 36.10 | **38.49** |
| pressure_share_pct | 36.40 | 39.34 | **37.87** |
| receptions_per_10min | 217.5 | 177.6 | **197.6** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 17.50 | 11.11 | **14.30** |
| goals_within_10s_per_10min | 2.00 | 1.00 | **1.50** |
| high_turnovers_won_per_10min | 11.31 | 11.65 | **11.48** |
| shot_pct_of_high_turnovers | 54.46 | 58.39 | **56.42** |
| shots_within_10s_per_10min | 6.65 | 7.32 | **6.98** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 1.33 | **0.83** |
| blue_cards | 0 | 0 | **0** |
| fouls | 2 | 0.33 | **1.17** |
| fouls.challenge_per_10min | 1.66 | 0 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 2.00 | 0.33 | **1.16** |
| fouls_per_yellow | 3 | NaN | **3** |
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
| carrier_episodes_per_10min | 14.64 | 17.63 | **16.14** |
| controlled_player_episodes_per_10min | 87.82 | 91.48 | **89.65** |
| episodes_per_10min | 124.7 | 124.7 | **124.7** |
| initiated_per_10min | 59.55 | 65.19 | **62.37** |
| off_ball_episodes_per_10min | 92.47 | 92.47 | **92.47** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 36.21 | 63.43 | **49.82** |
| catches | 4.67 | 4.67 | **4.67** |
| claims_non_save | 1.67 | 0.33 | **1** |
| dive.count | 16.33 | 9.67 | **13** |
| dive.down_max_ticks | 32 | 39.33 | **35.67** |
| dive.down_mean_ticks | 11.21 | 20.33 | **15.77** |
| dive.duration_max_ticks | 42.67 | 50.33 | **46.50** |
| dive.duration_mean_ticks | 25.16 | 30.49 | **27.82** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 9.91 | 12.17 | **11.04** |
| dive.live_ball_down.airborne_ticks_per_10min | 188.0 | 107.1 | **147.5** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 247.2 | 123.7 | **185.5** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0.67 | **0.33** |
| dive.live_ball_down.scramble_ticks_per_10min | 39.93 | 8.98 | **24.46** |
| dive.live_ball_down_ticks | 287.7 | 133.7 | **210.7** |
| dive.live_ball_down_ticks_per_10min | 287.1 | 133.4 | **210.2** |
| dive.per_10min | 16.30 | 9.64 | **12.97** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 48.92 | 57.78 | **53.35** |
| excursion_mean_s | 0.36 | 0 | **0.18** |
| excursions_gt1s_per_10min | 0.33 | 0 | **0.17** |
| gathers | 6.33 | 5 | **5.67** |
| goals_conceded | 3.33 | 3.67 | **3.50** |
| goals_conceded_gk_gt3m_off_line | 1 | 2 | **1.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.76 | 2.07 | **1.91** |
| hands.hold_mean_s | 1.43 | 1.50 | **1.46** |
| hands.holds | 5.33 | 5 | **5.17** |
| line_dist_at_conceded_shot_mean_m | 2.28 | 2.54 | **2.41** |
| line_dist_max_m | 6.47 | 5.20 | **5.83** |
| line_dist_mean_m | 3.06 | 3.07 | **3.07** |
| parries | 6 | 1.67 | **3.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.06 | 0 | **0.03** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 1 | 0 | **0.50** |
| rush_count | 0.33 | 0 | **0.17** |
| rush_per_10min | 0.33 | 0 | **0.17** |
| saves | 12.67 | 7.33 | **10** |
| tips_over | 2 | 1 | **1.50** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 6.21 | 6.25 | **6.23** |
| attacking.anchor_dist_m.forward | 12.72 | 12.69 | **12.70** |
| attacking.anchor_dist_m.goalkeeper | 1.17 | 1.14 | **1.15** |
| attacking.anchor_dist_m.midfielder | 15.33 | 15.43 | **15.38** |
| attacking.anchor_dist_shape_m.defender | 6.34 | 6.25 | **6.29** |
| attacking.anchor_dist_shape_m.forward | 8.73 | 9.05 | **8.89** |
| attacking.anchor_dist_shape_m.midfielder | 9.94 | 10.17 | **10.05** |
| attacking.bbox_area_m2 | 365.4 | 391.5 | **378.5** |
| attacking.bbox_depth_m | 22.29 | 22.47 | **22.38** |
| attacking.bbox_width_m | 16.28 | 17.02 | **16.65** |
| attacking.length_m | 22.29 | 22.47 | **22.38** |
| attacking.nearest_mate_mean_m | 11.14 | 11.53 | **11.33** |
| attacking.nearest_mate_p10_m | 3.97 | 4.08 | **4.02** |
| attacking.pct_of_open_play | 49.21 | 50.79 | **50** |
| attacking.stretch_m | 10.24 | 10.46 | **10.35** |
| attacking.width_m | 16.28 | 17.02 | **16.65** |
| defending.anchor_dist_m.defender | 6.93 | 6.96 | **6.95** |
| defending.anchor_dist_m.forward | 15.92 | 15.58 | **15.75** |
| defending.anchor_dist_m.goalkeeper | 1.32 | 1.34 | **1.33** |
| defending.anchor_dist_m.midfielder | 13.95 | 14.75 | **14.35** |
| defending.anchor_dist_shape_m.defender | 8.36 | 7.98 | **8.17** |
| defending.anchor_dist_shape_m.forward | 9.61 | 9.29 | **9.45** |
| defending.anchor_dist_shape_m.midfielder | 8.15 | 9.24 | **8.70** |
| defending.bbox_area_m2 | 262.3 | 295.0 | **278.7** |
| defending.bbox_depth_m | 16.22 | 17.42 | **16.82** |
| defending.bbox_width_m | 15.87 | 16.40 | **16.14** |
| defending.length_m | 16.22 | 17.42 | **16.82** |
| defending.line_x_std_m | 5.02 | 5.50 | **5.26** |
| defending.line_x_variance_m2 | 44.33 | 48.43 | **46.38** |
| defending.nearest_mate_mean_m | 9.56 | 10.14 | **9.85** |
| defending.nearest_mate_p10_m | 3.93 | 4.11 | **4.02** |
| defending.pct_of_open_play | 50.79 | 49.21 | **50** |
| defending.pct_outfield_behind_ball | 67.52 | 67.01 | **67.27** |
| defending.stretch_m | 8.42 | 8.85 | **8.63** |
| defending.swarm2_pct | 0.96 | 1.13 | **1.04** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.87 | 16.40 | **16.14** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 34.26 | 33.60 | **33.93** |
| counterpress_pct | 44.62 | 46.52 | **45.57** |
| forward_recovery_speed_mps_0_5s | 6.24 | 6.50 | **6.37** |
| forward_sprint_share_0_5s | 56.07 | 60.49 | **58.28** |
| forward_sprint_share_0_5s_7mps | 43.58 | 49.34 | **46.46** |
| forwards_staying_high_mean | 0.78 | 0.79 | **0.78** |
| in_shape_at_turnover_pct | 52.69 | 48.53 | **50.61** |
| mid_recovery_speed_mps_0_5s | 6.28 | 6.44 | **6.36** |
| mid_sprint_share_0_5s | 57.72 | 59.73 | **58.73** |
| mid_sprint_share_0_5s_7mps | 47.23 | 50.41 | **48.82** |
| outfield_stamina_end_permille | 972 | 981.5 | **976.8** |
| pct_outfield_behind_ball_at_3s | 67.91 | 63.40 | **65.65** |
| pct_outfield_behind_ball_at_6s | 70.34 | 65.87 | **68.11** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 9.69 | 16.79 | **13.24** |
| time_to_shape_s | 0.65 | 0.93 | **0.79** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 33.89 | 29.48 | **31.69** |
| time_to_shape_static_s | 0.75 | 0.78 | **0.76** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.17 | 21.87 | **22.02** |
| cluster_pct | 3.74 | 2.75 | **3.25** |
| depth_m | 23.58 | 23.44 | **23.51** |
| forward_options_mean | 0.22 | 0.24 | **0.23** |
| nearest_option_dist_m | 12.50 | 12.64 | **12.57** |
| open_options_mean | 1.13 | 1.16 | **1.14** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 59.10 | 61.50 | **60.30** |
| passes_completed_tracked | 123 | 161.3 | **142.2** |
| release_pass_completed_pct | 67.59 | 79.33 | **73.46** |
| releases_per_10min | 8.32 | 20.96 | **14.64** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 2.66 | 7.32 | **4.99** |
| ticks_with_le1_option_pct | 62.36 | 61.39 | **61.88** |
| width_m | 15.65 | 16.23 | **15.94** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.75 | 13.92 | **13.83** |
| accel_gt10_pct | 46.68 | 46.84 | **46.76** |
| accel_mean_mps2 | 13.66 | 13.84 | **13.75** |
| class_time_pct.0 | 12.31 | 12.79 | **12.55** |
| class_time_pct.1 | 7.67 | 6.94 | **7.30** |
| class_time_pct.2 | 62.37 | 62.54 | **62.46** |
| class_time_pct.3 | 17.65 | 17.73 | **17.69** |
| dspeed_max_mps_per_tick | 6.15 | 6.48 | **6.31** |
| heading_change_p95_deg_per_tick_gt3mps | 5.00 | 5.08 | **5.04** |
| heading_change_pct.0_10 | 97.44 | 97.44 | **97.44** |
| heading_change_pct.10_45 | 2.55 | 2.55 | **2.55** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 12.75 | 14.33 | **13.54** |
| lateral_accel_mean_mps2 | 9.03 | 9.19 | **9.11** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 102.1 | 117.1 | **109.6** |
| side_flips_by_class.0_share_pct | 39.63 | 45.48 | **42.56** |
| side_flips_by_class.1_per_player_min | 32.25 | 29.02 | **30.63** |
| side_flips_by_class.1_share_pct | 7.81 | 6.19 | **7.00** |
| side_flips_by_class.2_per_player_min | 21.97 | 21.19 | **21.58** |
| side_flips_by_class.2_share_pct | 43.27 | 40.23 | **41.75** |
| side_flips_by_class.3_per_player_min | 16.65 | 15.06 | **15.85** |
| side_flips_by_class.3_share_pct | 9.28 | 8.10 | **8.69** |
| side_flips_cause.desired_per_player_min | 12.96 | 15.31 | **14.14** |
| side_flips_cause.filter_per_player_min | 15.04 | 13.78 | **14.41** |
| side_flips_cause.limiter_per_player_min | 1.64 | 1.66 | **1.65** |
| side_flips_cause.sampler_per_player_min | 2.03 | 2.18 | **2.10** |
| side_flips_per_player_min | 31.67 | 32.94 | **32.30** |
| side_flips_schmitt_per_player_min | 43.33 | 41.85 | **42.59** |
| side_flips_speed_ge3_per_player_min | 40.33 | 42.33 | **41.33** |
| side_flips_speed_lt3_per_player_min | 13.46 | 13.86 | **13.66** |
| speed_oscillation_pct | 5.58 | 5.64 | **5.61** |
| turn_rate_mean_deg_per_s | 115.3 | 116.3 | **115.8** |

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
| correction_vel_corrected_p99_mps | 12.54 | 11.59 | **12.07** |
| correction_vel_corrected_pct | 0.12 | 0.12 | **0.12** |
| correction_vel_max_mps | 14.16 | 12.80 | **13.48** |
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
| cruise_over72_pct | 35.86 | 35.84 | **35.85** |
| dual_chaser_pct_of_loose | 22.22 | 19.22 | **20.72** |
| dual_chaser_ticks_per_min | 427.5 | 369.8 | **398.7** |
| engagers3_pct_of_carrier_ticks | 0.04 | 0 | **0.02** |
| engagers3_ticks_per_min | 0.30 | 0 | **0.15** |
| mark_steal_per_defender_min | 0.22 | 0.18 | **0.20** |
| max_simultaneous_chasers | 4.33 | 4.33 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 12.33 | 15.33 | **13.83** |
| headers_clear | 1.67 | 1 | **1.33** |
| headers_pass | 9 | 11 | **10** |
| headers_shot | 1.67 | 3.33 | **2.50** |
| jumps_gk | 14.67 | 9.33 | **12** |
| jumps_outfield | 31.33 | 30.33 | **30.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 22.38 | 16.82 | 31-46 |
| width_m | 16.65 | 16.14 | 35-48 |
| stretch_m | 10.35 | 8.63 | 7-16 |
| nearest_mate_mean_m | 11.33 | 9.85 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.02 | 4.02 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 world_class vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `b5ba183905457343` | |
| 2 | `4f3d3533bc142b0e` | |
| 3 | `f7f22171543fa4a6` | |

Match meta (mean over seeds): goals_total = 5, open_play_minutes = 10, open_play_pct_of_ticks = 94.06, shots_total = 28, ticks_simulated = 38313.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 0.33 | **0.33** |
| goals | 3 | 2 | **2.50** |
| offsides | 0.33 | 0.67 | **0.50** |
| passes_completed_pct | 89.26 | 86.37 | **87.82** |
| possession_pct | 51.74 | 48.26 | **50** |
| shots | 14.67 | 13.33 | **14** |
| shots_on_target | 8.67 | 6 | **7.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 14.67 | 13.33 | **14** |
| goals_per_shot | 0.21 | 0.15 | **0.18** |
| mean_distance_m | 9.86 | 9.50 | **9.68** |
| outside_box_pct | 17.54 | 20.20 | **18.87** |
| penalties | 0 | 0 | **0** |
| per_10min | 14.67 | 13.33 | **14** |
| sot_pct | 59.25 | 44.19 | **51.72** |
| xg | 3.13 | 3.05 | **3.09** |
| xg_per_10min | 3.13 | 3.05 | **3.09** |
| xg_per_shot | 0.21 | 0.24 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 198 | 160.7 | **179.3** |
| clearances_per_10min | 5.67 | 3 | **4.33** |
| completion.ground_pct | 94.84 | 94.02 | **94.43** |
| completion.lofted_pct | 43.70 | 24.92 | **34.31** |
| completion.switch_pct | 41.67 | 56.67 | **49.17** |
| completion.through_pct | 89.50 | 89.65 | **89.57** |
| completion_pct | 87.63 | 85.20 | **86.41** |
| forward_share_pct | 53.50 | 53.90 | **53.70** |
| ground_share_pct | 56.91 | 49.52 | **53.22** |
| intercepted_pct | 9.26 | 11.99 | **10.62** |
| lofted_share_pct | 10.98 | 10.63 | **10.80** |
| mean_length_m | 11.71 | 11.70 | **11.71** |
| restart_passes_per_10min | 10.67 | 11.67 | **11.17** |
| switch_share_pct | 1.72 | 2.77 | **2.24** |
| through_share_pct | 32.11 | 39.85 | **35.98** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 19.33 | 16 | **17.67** |
| interceptions_per_10min | 19.33 | 18.67 | **19** |
| tackle_attempts_per_10min | 32 | 28.67 | **30.33** |
| tackle_success_pct | 61.83 | 59.88 | **60.85** |
| tackles_won_per_10min | 19.67 | 17.33 | **18.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.34 | 0.33 | **0.33** |
| closing_down_median_s | 0.10 | 0.09 | **0.09** |
| closing_down_unpressed_pct | 38.64 | 44.10 | **41.37** |
| pressure_share_pct | 36.05 | 34.35 | **35.20** |
| receptions_per_10min | 186 | 222.3 | **204.2** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 16.39 | 11.67 | **14.03** |
| goals_within_10s_per_10min | 1.67 | 1.33 | **1.50** |
| high_turnovers_won_per_10min | 9.67 | 13 | **11.33** |
| shot_pct_of_high_turnovers | 50.28 | 37.04 | **43.66** |
| shots_within_10s_per_10min | 5 | 6.33 | **5.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0 | **0** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.33 | 0.33 | **0.33** |
| fouls.challenge_per_10min | 0.33 | 0 | **0.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0.33 | **0.17** |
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
| carrier_episodes_per_10min | 18 | 23.67 | **20.83** |
| controlled_player_episodes_per_10min | 194 | 192.7 | **193.3** |
| episodes_per_10min | 231.7 | 231.7 | **231.7** |
| initiated_per_10min | 124.3 | 107.3 | **115.8** |
| off_ball_episodes_per_10min | 190 | 190 | **190** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 42.78 | 44.84 | **43.81** |
| catches | 2.67 | 3.67 | **3.17** |
| claims_non_save | 1.33 | 0.33 | **0.83** |
| dive.count | 6.33 | 10.67 | **8.50** |
| dive.down_max_ticks | 40.33 | 40 | **40.17** |
| dive.down_mean_ticks | 19.43 | 19.09 | **19.26** |
| dive.duration_max_ticks | 58.67 | 56.33 | **57.50** |
| dive.duration_mean_ticks | 29.59 | 27.34 | **28.46** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 11.11 | 11.33 | **11.22** |
| dive.live_ball_down.airborne_ticks_per_10min | 64 | 112.7 | **88.33** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 69.33 | 122.3 | **95.83** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 14.67 | 22.33 | **18.50** |
| dive.live_ball_down_ticks | 84 | 144.7 | **114.3** |
| dive.live_ball_down_ticks_per_10min | 84 | 144.7 | **114.3** |
| dive.per_10min | 6.33 | 10.67 | **8.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 62.05 | 57.76 | **59.90** |
| excursion_mean_s | 0 | 0.18 | **0.09** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 4 | 4 | **4** |
| goals_conceded | 2 | 3 | **2.50** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 2.33 | **1.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.57 | 1.78 | **1.67** |
| hands.hold_mean_s | 1.19 | 1.38 | **1.28** |
| hands.holds | 3.33 | 4 | **3.67** |
| line_dist_at_conceded_shot_mean_m | 1.05 | 3.50 | **2.28** |
| line_dist_max_m | 5.23 | 5.70 | **5.47** |
| line_dist_mean_m | 3.08 | 2.88 | **2.98** |
| parries | 3.67 | 4.33 | **4** |
| parry_central_rest_pct | 0 | 11.11 | **5.56** |
| pct_outside_6yd | 0 | 0.03 | **0.02** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0.33 | **0.33** |
| rush_count | 0 | 0.33 | **0.17** |
| rush_per_10min | 0 | 0.33 | **0.17** |
| saves | 7 | 8.33 | **7.67** |
| tips_over | 0.67 | 0.33 | **0.50** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 5.74 | 6.29 | **6.02** |
| attacking.anchor_dist_m.forward | 14.56 | 12.56 | **13.56** |
| attacking.anchor_dist_m.goalkeeper | 1.14 | 1.14 | **1.14** |
| attacking.anchor_dist_m.midfielder | 15.00 | 14.95 | **14.98** |
| attacking.anchor_dist_shape_m.defender | 7.33 | 6.36 | **6.84** |
| attacking.anchor_dist_shape_m.forward | 9.80 | 9.05 | **9.42** |
| attacking.anchor_dist_shape_m.midfielder | 8.45 | 9.55 | **9.00** |
| attacking.bbox_area_m2 | 451.2 | 352.2 | **401.7** |
| attacking.bbox_depth_m | 24.88 | 21.74 | **23.31** |
| attacking.bbox_width_m | 17.34 | 15.85 | **16.59** |
| attacking.length_m | 24.88 | 21.74 | **23.31** |
| attacking.nearest_mate_mean_m | 12.55 | 10.94 | **11.75** |
| attacking.nearest_mate_p10_m | 4.30 | 3.88 | **4.09** |
| attacking.pct_of_open_play | 57.47 | 42.53 | **50** |
| attacking.stretch_m | 11.23 | 9.94 | **10.58** |
| attacking.width_m | 17.34 | 15.85 | **16.59** |
| defending.anchor_dist_m.defender | 6.52 | 7.16 | **6.84** |
| defending.anchor_dist_m.forward | 16.30 | 17.31 | **16.80** |
| defending.anchor_dist_m.goalkeeper | 1.35 | 1.62 | **1.49** |
| defending.anchor_dist_m.midfielder | 12.58 | 16.00 | **14.29** |
| defending.anchor_dist_shape_m.defender | 8.23 | 8.49 | **8.36** |
| defending.anchor_dist_shape_m.forward | 10.10 | 9.32 | **9.71** |
| defending.anchor_dist_shape_m.midfielder | 7.20 | 9.91 | **8.56** |
| defending.bbox_area_m2 | 283.7 | 267.6 | **275.6** |
| defending.bbox_depth_m | 16.83 | 16.43 | **16.63** |
| defending.bbox_width_m | 16.13 | 15.96 | **16.05** |
| defending.length_m | 16.83 | 16.43 | **16.63** |
| defending.line_x_std_m | 5.49 | 4.68 | **5.08** |
| defending.line_x_variance_m2 | 50.88 | 38.43 | **44.66** |
| defending.nearest_mate_mean_m | 9.73 | 9.61 | **9.67** |
| defending.nearest_mate_p10_m | 3.58 | 4.33 | **3.96** |
| defending.pct_of_open_play | 42.53 | 57.47 | **50** |
| defending.pct_outfield_behind_ball | 63.61 | 62.87 | **63.24** |
| defending.stretch_m | 8.66 | 8.38 | **8.52** |
| defending.swarm2_pct | 1.91 | 1.25 | **1.58** |
| defending.swarm3_pct | 0.03 | 0 | **0.01** |
| defending.width_m | 16.13 | 15.96 | **16.05** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 33.67 | 36 | **34.83** |
| counterpress_pct | 56.63 | 45.97 | **51.30** |
| forward_recovery_speed_mps_0_5s | 6.53 | 6.39 | **6.46** |
| forward_sprint_share_0_5s | 61.12 | 58.18 | **59.65** |
| forward_sprint_share_0_5s_7mps | 50.25 | 46.44 | **48.34** |
| forwards_staying_high_mean | 0.76 | 0.64 | **0.70** |
| in_shape_at_turnover_pct | 46.09 | 49.30 | **47.69** |
| mid_recovery_speed_mps_0_5s | 6.41 | 6.29 | **6.35** |
| mid_sprint_share_0_5s | 60.38 | 57.12 | **58.75** |
| mid_sprint_share_0_5s_7mps | 50.19 | 46.79 | **48.49** |
| outfield_stamina_end_permille | 873.8 | 921.7 | **897.7** |
| pct_outfield_behind_ball_at_3s | 64.50 | 72.29 | **68.40** |
| pct_outfield_behind_ball_at_6s | 63.39 | 76.40 | **69.90** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 20.96 | 10.55 | **15.75** |
| time_to_shape_s | 0.80 | 0.70 | **0.75** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 30.54 | 20.63 | **25.58** |
| time_to_shape_static_s | 1.03 | 0.72 | **0.87** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.68 | 18.95 | **19.82** |
| cluster_pct | 4.52 | 2.85 | **3.68** |
| depth_m | 23.00 | 23.01 | **23.00** |
| forward_options_mean | 0.27 | 0.18 | **0.23** |
| nearest_option_dist_m | 12.17 | 12.49 | **12.33** |
| open_options_mean | 1.16 | 1.10 | **1.13** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 61.59 | 59.39 | **60.49** |
| passes_completed_tracked | 168.3 | 132.7 | **150.5** |
| release_pass_completed_pct | 65.70 | 72.42 | **69.06** |
| releases_per_10min | 18 | 15.67 | **16.83** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 3 | 2.67 | **2.83** |
| ticks_with_le1_option_pct | 62.01 | 63.96 | **62.99** |
| width_m | 16.17 | 15.85 | **16.01** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 14.16 | 13.89 | **14.02** |
| accel_gt10_pct | 48.04 | 47.12 | **47.58** |
| accel_mean_mps2 | 14.06 | 13.78 | **13.92** |
| class_time_pct.0 | 13.99 | 13.09 | **13.54** |
| class_time_pct.1 | 6.62 | 7.11 | **6.86** |
| class_time_pct.2 | 62.33 | 62.03 | **62.18** |
| class_time_pct.3 | 17.06 | 17.77 | **17.41** |
| dspeed_max_mps_per_tick | 6.09 | 6.32 | **6.20** |
| heading_change_p95_deg_per_tick_gt3mps | 5.24 | 5.16 | **5.20** |
| heading_change_pct.0_10 | 97.35 | 97.39 | **97.37** |
| heading_change_pct.10_45 | 2.63 | 2.60 | **2.62** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 16.50 | 14.91 | **15.71** |
| lateral_accel_mean_mps2 | 9.75 | 9.92 | **9.83** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 120.3 | 108.2 | **114.2** |
| side_flips_by_class.0_share_pct | 46.72 | 43.05 | **44.88** |
| side_flips_by_class.1_per_player_min | 35.16 | 33.77 | **34.46** |
| side_flips_by_class.1_share_pct | 6.49 | 7.27 | **6.88** |
| side_flips_by_class.2_per_player_min | 22.73 | 21.72 | **22.22** |
| side_flips_by_class.2_share_pct | 39.32 | 40.62 | **39.97** |
| side_flips_by_class.3_per_player_min | 15.95 | 16.84 | **16.40** |
| side_flips_by_class.3_share_pct | 7.47 | 9.06 | **8.26** |
| side_flips_cause.desired_per_player_min | 16.56 | 13.64 | **15.10** |
| side_flips_cause.filter_per_player_min | 14.06 | 14.44 | **14.25** |
| side_flips_cause.limiter_per_player_min | 3.26 | 2.83 | **3.05** |
| side_flips_cause.sampler_per_player_min | 2.14 | 2.05 | **2.10** |
| side_flips_per_player_min | 36.02 | 32.97 | **34.49** |
| side_flips_schmitt_per_player_min | 42.53 | 41.10 | **41.81** |
| side_flips_speed_ge3_per_player_min | 47.17 | 44.15 | **45.66** |
| side_flips_speed_lt3_per_player_min | 14.45 | 12.52 | **13.49** |
| speed_oscillation_pct | 5.66 | 5.71 | **5.68** |
| turn_rate_mean_deg_per_s | 122.8 | 124.8 | **123.8** |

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
| correction_vel_corrected_p50_mps | 0.40 | 0.38 | **0.39** |
| correction_vel_corrected_p99_mps | 11.95 | 12.41 | **12.18** |
| correction_vel_corrected_pct | 0.20 | 0.19 | **0.20** |
| correction_vel_max_mps | 14.48 | 13.32 | **13.90** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.13 | 0.12 | **0.13** |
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
| cruise_over72_pct | 34.89 | 31.78 | **33.34** |
| dual_chaser_pct_of_loose | 19.95 | 19.19 | **19.57** |
| dual_chaser_ticks_per_min | 414.4 | 400.3 | **407.4** |
| engagers3_pct_of_carrier_ticks | 0.58 | 0 | **0.29** |
| engagers3_ticks_per_min | 4.13 | 0 | **2.07** |
| mark_steal_per_defender_min | 0.08 | 0.20 | **0.14** |
| max_simultaneous_chasers | 4.33 | 4.33 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 13.67 | 9.33 | **11.50** |
| headers_clear | 1 | 2 | **1.50** |
| headers_pass | 8.67 | 6 | **7.33** |
| headers_shot | 4 | 1.33 | **2.67** |
| jumps_gk | 4.67 | 7.67 | **6.17** |
| jumps_outfield | 29.33 | 26.33 | **27.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 23.31 | 16.63 | 31-46 |
| width_m | 16.59 | 16.05 | 35-48 |
| stretch_m | 10.58 | 8.52 | 7-16 |
| nearest_mate_mean_m | 11.75 | 9.67 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.09 | 3.96 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `ec0fc171044a8793` | |
| 2 | `767695c2ca668d8f` | |
| 3 | `7e2df0df8a06bc38` | |

Match meta (mean over seeds): goals_total = 8, open_play_minutes = 10.01, open_play_pct_of_ticks = 91.29, shots_total = 33.67, ticks_simulated = 39498

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 2.33 | **1.83** |
| goals | 2.67 | 5.33 | **4** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 86.90 | 88.61 | **87.75** |
| possession_pct | 47.46 | 52.54 | **50** |
| shots | 10 | 23.67 | **16.83** |
| shots_on_target | 5.67 | 13.67 | **9.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 10 | 23.67 | **16.83** |
| goals_per_shot | 0.22 | 0.22 | **0.22** |
| mean_distance_m | 9.95 | 9.57 | **9.76** |
| outside_box_pct | 27.82 | 14.93 | **21.38** |
| penalties | 0.67 | 0.67 | **0.67** |
| per_10min | 9.98 | 23.64 | **16.81** |
| sot_pct | 45.51 | 57.86 | **51.68** |
| xg | 2.55 | 5.62 | **4.09** |
| xg_per_10min | 2.54 | 5.62 | **4.08** |
| xg_per_shot | 0.24 | 0.24 | **0.24** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 187.1 | 224.7 | **205.9** |
| clearances_per_10min | 5.99 | 2.66 | **4.33** |
| completion.ground_pct | 92.78 | 93.69 | **93.23** |
| completion.lofted_pct | 35.82 | 42.09 | **38.95** |
| completion.switch_pct | 47.22 | 66.67 | **56.94** |
| completion.through_pct | 87.47 | 91.57 | **89.52** |
| completion_pct | 84.63 | 88.25 | **86.44** |
| forward_share_pct | 54.95 | 51.98 | **53.46** |
| ground_share_pct | 44.45 | 57.34 | **50.89** |
| intercepted_pct | 12.87 | 8.38 | **10.62** |
| lofted_share_pct | 9.81 | 9.15 | **9.48** |
| mean_length_m | 11.65 | 10.83 | **11.24** |
| restart_passes_per_10min | 16.31 | 11.32 | **13.81** |
| switch_share_pct | 1.95 | 1.18 | **1.57** |
| through_share_pct | 45.74 | 33.51 | **39.63** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 18.30 | 22.97 | **20.64** |
| interceptions_per_10min | 18.63 | 23.96 | **21.30** |
| tackle_attempts_per_10min | 35.61 | 39.61 | **37.61** |
| tackle_success_pct | 47.83 | 74.76 | **61.30** |
| tackles_won_per_10min | 16.65 | 29.63 | **23.14** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.29 | 0.27 | **0.28** |
| closing_down_median_s | 0.05 | 0.06 | **0.05** |
| closing_down_unpressed_pct | 44.94 | 41.53 | **43.24** |
| pressure_share_pct | 36.37 | 32.88 | **34.62** |
| receptions_per_10min | 257.7 | 216.4 | **237.0** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 2.22 | 16.59 | **9.41** |
| goals_within_10s_per_10min | 0.33 | 2.99 | **1.66** |
| high_turnovers_won_per_10min | 14.97 | 17.98 | **16.47** |
| shot_pct_of_high_turnovers | 34.23 | 66.29 | **50.26** |
| shots_within_10s_per_10min | 5.33 | 12.99 | **9.16** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 2 | 0.67 | **1.33** |
| blue_cards | 0.33 | 0 | **0.17** |
| fouls | 1.33 | 2.33 | **1.83** |
| fouls.challenge_per_10min | 0.67 | 1.33 | **1.00** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.33 | **0.17** |
| fouls.impeding_per_10min | 0.67 | 0.67 | **0.67** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 2.33 | **1.83** |
| fouls_per_yellow | 2 | NaN | **2** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.67 | 0.67 | **0.67** |
| penalties_conceded | 0.67 | 0.67 | **0.67** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.67 | 0 | **0.33** |
| yellow_cards_per_10min | 0.67 | 0 | **0.33** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 21.96 | 16.65 | **19.31** |
| controlled_player_episodes_per_10min | 88.89 | 92.56 | **90.72** |
| episodes_per_10min | 132.2 | 132.2 | **132.2** |
| initiated_per_10min | 60.92 | 71.25 | **66.09** |
| off_ball_episodes_per_10min | 93.56 | 93.56 | **93.56** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 31.84 | 47.22 | **39.53** |
| catches | 4 | 2.33 | **3.17** |
| claims_non_save | 1 | 0.67 | **0.83** |
| dive.count | 16.67 | 6.67 | **11.67** |
| dive.down_max_ticks | 36.33 | 35.33 | **35.83** |
| dive.down_mean_ticks | 16.03 | 18.15 | **17.09** |
| dive.duration_max_ticks | 50 | 49.33 | **49.67** |
| dive.duration_mean_ticks | 26.33 | 35.78 | **31.05** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 12.01 | 14.81 | **13.41** |
| dive.live_ball_down.airborne_ticks_per_10min | 207.1 | 69.86 | **138.5** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 246.6 | 92.14 | **169.4** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 36.96 | 13.31 | **25.13** |
| dive.live_ball_down_ticks | 284 | 105.7 | **194.8** |
| dive.live_ball_down_ticks_per_10min | 283.6 | 105.4 | **194.5** |
| dive.per_10min | 16.64 | 6.65 | **11.65** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 51.52 | 71.63 | **61.57** |
| excursion_mean_s | 0.13 | 0 | **0.06** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 5 | 3 | **4** |
| goals_conceded | 5.33 | 2.67 | **4** |
| goals_conceded_gk_gt3m_off_line | 3.33 | 1.33 | **2.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.04 | 1.44 | **1.74** |
| hands.hold_mean_s | 1.50 | 1.16 | **1.33** |
| hands.holds | 4.33 | 3 | **3.67** |
| line_dist_at_conceded_shot_mean_m | 3.32 | 2.00 | **2.66** |
| line_dist_max_m | 5.58 | 5.33 | **5.46** |
| line_dist_mean_m | 3.03 | 3.10 | **3.07** |
| parries | 6.67 | 1.67 | **4.17** |
| parry_central_rest_pct | 4.17 | 0 | **2.08** |
| pct_outside_6yd | 0.02 | 0 | **0.01** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0.33 | **0.33** |
| rush_count | 0.33 | 0 | **0.17** |
| rush_per_10min | 0.33 | 0 | **0.17** |
| saves | 12.67 | 5 | **8.83** |
| tips_over | 2 | 1 | **1.50** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 6.62 | 6.23 | **6.43** |
| attacking.anchor_dist_m.forward | 13.37 | 12.97 | **13.17** |
| attacking.anchor_dist_m.goalkeeper | 1.18 | 1.09 | **1.13** |
| attacking.anchor_dist_m.midfielder | 16.29 | 16.18 | **16.23** |
| attacking.anchor_dist_shape_m.defender | 6.50 | 6.71 | **6.61** |
| attacking.anchor_dist_shape_m.forward | 9.57 | 9.18 | **9.37** |
| attacking.anchor_dist_shape_m.midfielder | 11.38 | 10.89 | **11.13** |
| attacking.bbox_area_m2 | 329.1 | 341.1 | **335.1** |
| attacking.bbox_depth_m | 20.71 | 22.06 | **21.39** |
| attacking.bbox_width_m | 15.65 | 15.11 | **15.38** |
| attacking.length_m | 20.71 | 22.06 | **21.39** |
| attacking.nearest_mate_mean_m | 10.64 | 10.70 | **10.67** |
| attacking.nearest_mate_p10_m | 3.82 | 3.46 | **3.64** |
| attacking.pct_of_open_play | 47.36 | 52.64 | **50** |
| attacking.stretch_m | 9.66 | 9.88 | **9.77** |
| attacking.width_m | 15.65 | 15.11 | **15.38** |
| defending.anchor_dist_m.defender | 7.17 | 6.74 | **6.96** |
| defending.anchor_dist_m.forward | 16.43 | 15.26 | **15.85** |
| defending.anchor_dist_m.goalkeeper | 1.37 | 1.30 | **1.33** |
| defending.anchor_dist_m.midfielder | 16.25 | 13.54 | **14.90** |
| defending.anchor_dist_shape_m.defender | 8.28 | 8.25 | **8.26** |
| defending.anchor_dist_shape_m.forward | 9.99 | 9.39 | **9.69** |
| defending.anchor_dist_shape_m.midfielder | 11.13 | 8.56 | **9.85** |
| defending.bbox_area_m2 | 250.4 | 292.6 | **271.5** |
| defending.bbox_depth_m | 15.61 | 17.43 | **16.52** |
| defending.bbox_width_m | 15.84 | 16.23 | **16.04** |
| defending.length_m | 15.61 | 17.43 | **16.52** |
| defending.line_x_std_m | 4.94 | 5.56 | **5.25** |
| defending.line_x_variance_m2 | 41.41 | 51.18 | **46.30** |
| defending.nearest_mate_mean_m | 9.41 | 10.06 | **9.73** |
| defending.nearest_mate_p10_m | 3.79 | 3.73 | **3.76** |
| defending.pct_of_open_play | 52.64 | 47.36 | **50** |
| defending.pct_outfield_behind_ball | 66.31 | 69.04 | **67.67** |
| defending.stretch_m | 8.27 | 8.84 | **8.55** |
| defending.swarm2_pct | 0.65 | 1.64 | **1.14** |
| defending.swarm3_pct | 0 | 0.02 | **0.01** |
| defending.width_m | 15.84 | 16.23 | **16.04** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 44.94 | 37.28 | **41.11** |
| counterpress_pct | 48.42 | 74.09 | **61.25** |
| forward_recovery_speed_mps_0_5s | 6.42 | 6.12 | **6.27** |
| forward_sprint_share_0_5s | 57.94 | 53.12 | **55.53** |
| forward_sprint_share_0_5s_7mps | 46.07 | 42.00 | **44.04** |
| forwards_staying_high_mean | 0.77 | 0.86 | **0.81** |
| in_shape_at_turnover_pct | 53.55 | 50.55 | **52.05** |
| mid_recovery_speed_mps_0_5s | 6.23 | 6.14 | **6.18** |
| mid_sprint_share_0_5s | 57.41 | 54.82 | **56.12** |
| mid_sprint_share_0_5s_7mps | 47.72 | 45.59 | **46.65** |
| outfield_stamina_end_permille | 983.4 | 968.2 | **975.8** |
| pct_outfield_behind_ball_at_3s | 64.48 | 65.69 | **65.08** |
| pct_outfield_behind_ball_at_6s | 65.71 | 58.33 | **62.02** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 12.75 | 17.75 | **15.25** |
| time_to_shape_s | 0.75 | 0.54 | **0.64** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 27.61 | 25.66 | **26.63** |
| time_to_shape_static_s | 0.99 | 0.58 | **0.78** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.29 | 23.16 | **21.72** |
| cluster_pct | 4.55 | 4.98 | **4.77** |
| depth_m | 21.97 | 23.10 | **22.53** |
| forward_options_mean | 0.22 | 0.18 | **0.20** |
| nearest_option_dist_m | 13.03 | 12.06 | **12.54** |
| open_options_mean | 1.14 | 1.09 | **1.12** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 58.68 | 65.07 | **61.88** |
| passes_completed_tracked | 155.3 | 193.3 | **174.3** |
| release_pass_completed_pct | 60.65 | 65.75 | **63.20** |
| releases_per_10min | 19.98 | 16.98 | **18.48** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 2.66 | 5.33 | **3.99** |
| ticks_with_le1_option_pct | 62.72 | 64.01 | **63.37** |
| width_m | 15.18 | 14.67 | **14.92** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 14.55 | 14.65 | **14.60** |
| accel_gt10_pct | 49.43 | 49.74 | **49.58** |
| accel_mean_mps2 | 14.41 | 14.55 | **14.48** |
| class_time_pct.0 | 12.40 | 13.22 | **12.81** |
| class_time_pct.1 | 7.95 | 7.31 | **7.63** |
| class_time_pct.2 | 63.12 | 61.50 | **62.31** |
| class_time_pct.3 | 16.52 | 17.98 | **17.25** |
| dspeed_max_mps_per_tick | 6.42 | 7.18 | **6.80** |
| heading_change_p95_deg_per_tick_gt3mps | 5.10 | 5.20 | **5.15** |
| heading_change_pct.0_10 | 97.20 | 97.19 | **97.20** |
| heading_change_pct.10_45 | 2.79 | 2.80 | **2.79** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 15.93 | 16.24 | **16.09** |
| lateral_accel_mean_mps2 | 9.51 | 9.79 | **9.65** |
| reversals_per_player_min | 0.03 | 0.03 | **0.03** |
| side_flips_by_class.0_per_player_min | 118.2 | 115.8 | **117.0** |
| side_flips_by_class.0_share_pct | 40.19 | 41.57 | **40.88** |
| side_flips_by_class.1_per_player_min | 35.26 | 36.29 | **35.78** |
| side_flips_by_class.1_share_pct | 7.69 | 7.19 | **7.44** |
| side_flips_by_class.2_per_player_min | 25.29 | 25.27 | **25.28** |
| side_flips_by_class.2_share_pct | 43.68 | 42.13 | **42.91** |
| side_flips_by_class.3_per_player_min | 18.64 | 18.70 | **18.67** |
| side_flips_by_class.3_share_pct | 8.44 | 9.11 | **8.78** |
| side_flips_cause.desired_per_player_min | 16.60 | 16.54 | **16.57** |
| side_flips_cause.filter_per_player_min | 16.23 | 16.07 | **16.15** |
| side_flips_cause.limiter_per_player_min | 1.40 | 1.79 | **1.60** |
| side_flips_cause.sampler_per_player_min | 2.28 | 2.47 | **2.37** |
| side_flips_per_player_min | 36.51 | 36.87 | **36.69** |
| side_flips_schmitt_per_player_min | 46.72 | 46.11 | **46.41** |
| side_flips_speed_ge3_per_player_min | 46.75 | 47.13 | **46.94** |
| side_flips_speed_lt3_per_player_min | 14.77 | 15.74 | **15.26** |
| speed_oscillation_pct | 5.87 | 5.92 | **5.90** |
| turn_rate_mean_deg_per_s | 122.0 | 123.6 | **122.8** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.05 | 0.05 | **0.05** |
| any.events_per_min | 0.13 | 0.13 | **0.13** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.07 | 0.07 | **0.07** |
| any.ticks_per_min | 0.13 | 0.13 | **0.13** |
| correction_vel_corrected_p50_mps | 0.38 | 0.35 | **0.36** |
| correction_vel_corrected_p99_mps | 12.74 | 12.29 | **12.51** |
| correction_vel_corrected_pct | 0.13 | 0.13 | **0.13** |
| correction_vel_max_mps | 13.26 | 13.23 | **13.24** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.08 | 0.07 | **0.08** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.07 | 0.07 | **0.07** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.07 | 0.07 | **0.07** |
| teammate.depth_max_m | 0 | 0.07 | **0.04** |
| teammate.depth_mean_m | 0 | 0.05 | **0.02** |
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
| depth.max_cm | 7.45 | 7.45 | **7.45** |
| depth.mean_cm | 7.10 | 7.10 | **7.10** |
| depth.onset_closing_speed_mean_mps | 2.85 | 2.85 | **2.85** |
| depth.onset_closing_speed_shallow_mean_mps | 2.85 | 2.85 | **2.85** |
| depth.restart_onset_episodes_per_10min | 0.33 | 0.33 | **0.33** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 37.30 | 36.26 | **36.78** |
| dual_chaser_pct_of_loose | 22.27 | 24.70 | **23.48** |
| dual_chaser_ticks_per_min | 439.4 | 486.9 | **463.1** |
| engagers3_pct_of_carrier_ticks | 0.03 | 0.33 | **0.18** |
| engagers3_ticks_per_min | 0.27 | 2.56 | **1.42** |
| mark_steal_per_defender_min | 0.14 | 0.20 | **0.17** |
| max_simultaneous_chasers | 4.67 | 4 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 10 | 14 | **12** |
| headers_clear | 0.67 | 3 | **1.83** |
| headers_pass | 7.33 | 6.67 | **7** |
| headers_shot | 2 | 4.33 | **3.17** |
| jumps_gk | 11.33 | 5 | **8.17** |
| jumps_outfield | 25.33 | 26.67 | **26** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 21.39 | 16.52 | 31-46 |
| width_m | 15.38 | 16.04 | 35-48 |
| stretch_m | 9.77 | 8.55 | 7-16 |
| nearest_mate_mean_m | 10.67 | 9.73 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.64 | 3.76 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 legendary vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `a0370c66bd7847e9` | |
| 2 | `037c89ab69bf8f43` | |
| 3 | `20a11fcddc80f474` | |

Match meta (mean over seeds): goals_total = 4.67, open_play_minutes = 10.00, open_play_pct_of_ticks = 93.93, shots_total = 27.33, ticks_simulated = 38333

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 2.33 | 1.33 | **1.83** |
| goals | 3 | 1.67 | **2.33** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 88.23 | 89.84 | **89.04** |
| possession_pct | 48.02 | 51.98 | **50** |
| shots | 12.33 | 15 | **13.67** |
| shots_on_target | 8 | 8.67 | **8.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 12.33 | 15 | **13.67** |
| goals_per_shot | 0.24 | 0.12 | **0.18** |
| mean_distance_m | 9.15 | 9.51 | **9.33** |
| outside_box_pct | 6.36 | 20.74 | **13.55** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 12.33 | 15.00 | **13.67** |
| sot_pct | 64.13 | 58.79 | **61.46** |
| xg | 2.98 | 3.54 | **3.26** |
| xg_per_10min | 2.98 | 3.54 | **3.26** |
| xg_per_shot | 0.24 | 0.24 | **0.24** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 204.7 | 194.3 | **199.5** |
| clearances_per_10min | 5.00 | 4.33 | **4.67** |
| completion.ground_pct | 95.97 | 95.93 | **95.95** |
| completion.lofted_pct | 41.04 | 36.20 | **38.62** |
| completion.switch_pct | 25.71 | 30.95 | **28.33** |
| completion.through_pct | 88.29 | 90.11 | **89.20** |
| completion_pct | 86.81 | 88.53 | **87.67** |
| forward_share_pct | 54.20 | 52.77 | **53.49** |
| ground_share_pct | 56.55 | 53.51 | **55.03** |
| intercepted_pct | 10.43 | 8.14 | **9.29** |
| lofted_share_pct | 12.20 | 8.79 | **10.50** |
| mean_length_m | 11.45 | 11.38 | **11.41** |
| restart_passes_per_10min | 12.00 | 13.00 | **12.50** |
| switch_share_pct | 2.46 | 2.32 | **2.39** |
| through_share_pct | 31.24 | 37.69 | **34.47** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 15.00 | 20.00 | **17.50** |
| interceptions_per_10min | 15.67 | 21.33 | **18.50** |
| tackle_attempts_per_10min | 48.00 | 38.67 | **43.33** |
| tackle_success_pct | 73.61 | 60.20 | **66.91** |
| tackles_won_per_10min | 35.33 | 23.00 | **29.17** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.34 | 0.28 | **0.31** |
| closing_down_median_s | 0.08 | 0.03 | **0.06** |
| closing_down_unpressed_pct | 45.77 | 47.04 | **46.40** |
| pressure_share_pct | 32.05 | 34.03 | **33.04** |
| receptions_per_10min | 232.3 | 234.3 | **233.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 4.99 | 8.02 | **6.51** |
| goals_within_10s_per_10min | 0.67 | 1.00 | **0.83** |
| high_turnovers_won_per_10min | 14.33 | 13.67 | **14.00** |
| shot_pct_of_high_turnovers | 28.41 | 45.02 | **36.71** |
| shots_within_10s_per_10min | 4.33 | 7.00 | **5.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 2 | **1.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 2.33 | 1.33 | **1.83** |
| fouls.challenge_per_10min | 2.33 | 1.00 | **1.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.33 | **0.17** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 2.33 | 1.33 | **1.83** |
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
| carrier_episodes_per_10min | 23.67 | 33.00 | **28.33** |
| controlled_player_episodes_per_10min | 113.3 | 119.0 | **116.2** |
| episodes_per_10min | 167.0 | 167.0 | **167.0** |
| initiated_per_10min | 93.33 | 73.67 | **83.50** |
| off_ball_episodes_per_10min | 110.3 | 110.3 | **110.3** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 35.11 | 40.83 | **37.97** |
| catches | 3 | 2 | **2.50** |
| claims_non_save | 0.67 | 0.33 | **0.50** |
| dive.count | 9.33 | 7.33 | **8.33** |
| dive.down_max_ticks | 37.67 | 33.33 | **35.50** |
| dive.down_mean_ticks | 17.08 | 21.18 | **19.13** |
| dive.duration_max_ticks | 51.33 | 44 | **47.67** |
| dive.duration_mean_ticks | 29.39 | 26.66 | **28.02** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 0 | 26.87 | **13.43** |
| dive.live_ball_down.airborne_ticks_per_10min | 128.3 | 70.00 | **99.17** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 147.3 | 74.33 | **110.8** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 22.67 | 12.67 | **17.67** |
| dive.live_ball_down_ticks | 170 | 87 | **128.5** |
| dive.live_ball_down_ticks_per_10min | 170.0 | 87.00 | **128.5** |
| dive.per_10min | 9.33 | 7.33 | **8.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 57.31 | 59.13 | **58.22** |
| excursion_mean_s | 0 | 0.16 | **0.08** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 3.67 | 2.33 | **3** |
| goals_conceded | 1.67 | 3 | **2.33** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 2.67 | **1.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.93 | 1.63 | **1.78** |
| hands.hold_mean_s | 1.55 | 1.51 | **1.53** |
| hands.holds | 3 | 2 | **2.50** |
| line_dist_at_conceded_shot_mean_m | 2.09 | 3.54 | **2.81** |
| line_dist_max_m | 5.24 | 5.31 | **5.28** |
| line_dist_mean_m | 3.05 | 3.06 | **3.06** |
| parries | 5.67 | 3.67 | **4.67** |
| parry_central_rest_pct | 0 | 4.76 | **2.38** |
| pct_outside_6yd | 0 | 0.03 | **0.01** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0 | 0.33 | **0.17** |
| rush_per_10min | 0 | 0.33 | **0.17** |
| saves | 9.33 | 5.67 | **7.50** |
| tips_over | 0.67 | 0 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 6.67 | 6.34 | **6.50** |
| attacking.anchor_dist_m.forward | 14.30 | 12.75 | **13.53** |
| attacking.anchor_dist_m.goalkeeper | 1.20 | 1.14 | **1.17** |
| attacking.anchor_dist_m.midfielder | 15.06 | 15.52 | **15.29** |
| attacking.anchor_dist_shape_m.defender | 7.04 | 6.31 | **6.68** |
| attacking.anchor_dist_shape_m.forward | 10.14 | 9.47 | **9.81** |
| attacking.anchor_dist_shape_m.midfielder | 9.83 | 10.67 | **10.25** |
| attacking.bbox_area_m2 | 328.8 | 345.2 | **337.0** |
| attacking.bbox_depth_m | 19.77 | 21.29 | **20.53** |
| attacking.bbox_width_m | 16.18 | 15.71 | **15.94** |
| attacking.length_m | 19.77 | 21.29 | **20.53** |
| attacking.nearest_mate_mean_m | 10.41 | 10.72 | **10.56** |
| attacking.nearest_mate_p10_m | 3.32 | 3.46 | **3.39** |
| attacking.pct_of_open_play | 51.23 | 48.77 | **50** |
| attacking.stretch_m | 9.48 | 9.82 | **9.65** |
| attacking.width_m | 16.18 | 15.71 | **15.94** |
| defending.anchor_dist_m.defender | 6.64 | 7.24 | **6.94** |
| defending.anchor_dist_m.forward | 15.64 | 15.22 | **15.43** |
| defending.anchor_dist_m.goalkeeper | 1.38 | 1.37 | **1.37** |
| defending.anchor_dist_m.midfielder | 13.34 | 14.23 | **13.79** |
| defending.anchor_dist_shape_m.defender | 8.37 | 8.45 | **8.41** |
| defending.anchor_dist_shape_m.forward | 9.93 | 9.94 | **9.94** |
| defending.anchor_dist_shape_m.midfielder | 8.43 | 9.31 | **8.87** |
| defending.bbox_area_m2 | 264.9 | 281.8 | **273.3** |
| defending.bbox_depth_m | 16.21 | 17.21 | **16.71** |
| defending.bbox_width_m | 15.73 | 16.10 | **15.92** |
| defending.length_m | 16.21 | 17.21 | **16.71** |
| defending.line_x_std_m | 5.04 | 5.53 | **5.28** |
| defending.line_x_variance_m2 | 42.76 | 50.28 | **46.52** |
| defending.nearest_mate_mean_m | 9.46 | 9.81 | **9.64** |
| defending.nearest_mate_p10_m | 3.12 | 3.79 | **3.45** |
| defending.pct_of_open_play | 48.77 | 51.23 | **50** |
| defending.pct_outfield_behind_ball | 65.43 | 68.02 | **66.73** |
| defending.stretch_m | 8.37 | 8.76 | **8.57** |
| defending.swarm2_pct | 4.02 | 2.75 | **3.38** |
| defending.swarm3_pct | 0.09 | 0.05 | **0.07** |
| defending.width_m | 15.73 | 16.10 | **15.92** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 39.33 | 43.00 | **41.17** |
| counterpress_pct | 51.62 | 65.19 | **58.40** |
| forward_recovery_speed_mps_0_5s | 6.42 | 6.44 | **6.43** |
| forward_sprint_share_0_5s | 58.62 | 58.21 | **58.41** |
| forward_sprint_share_0_5s_7mps | 47.97 | 46.84 | **47.40** |
| forwards_staying_high_mean | 0.81 | 0.77 | **0.79** |
| in_shape_at_turnover_pct | 50.37 | 52.65 | **51.51** |
| mid_recovery_speed_mps_0_5s | 6.28 | 6.33 | **6.31** |
| mid_sprint_share_0_5s | 57.59 | 58.51 | **58.05** |
| mid_sprint_share_0_5s_7mps | 49.23 | 49.15 | **49.19** |
| outfield_stamina_end_permille | 915.2 | 894.2 | **904.7** |
| pct_outfield_behind_ball_at_3s | 59.96 | 63.74 | **61.85** |
| pct_outfield_behind_ball_at_6s | 69.82 | 64.90 | **67.36** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 17.82 | 17.14 | **17.48** |
| time_to_shape_s | 0.79 | 0.53 | **0.66** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 28.85 | 23.33 | **26.09** |
| time_to_shape_static_s | 0.78 | 0.58 | **0.68** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.85 | 21.78 | **20.82** |
| cluster_pct | 5.88 | 6.06 | **5.97** |
| depth_m | 21.85 | 22.66 | **22.25** |
| forward_options_mean | 0.24 | 0.22 | **0.23** |
| nearest_option_dist_m | 12.25 | 12.36 | **12.30** |
| open_options_mean | 1.19 | 1.11 | **1.15** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 65.79 | 66.73 | **66.26** |
| passes_completed_tracked | 174.7 | 168.7 | **171.7** |
| release_pass_completed_pct | 69.91 | 63.89 | **66.90** |
| releases_per_10min | 20.67 | 15.67 | **18.17** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 6.33 | 2.33 | **4.33** |
| ticks_with_le1_option_pct | 60.73 | 64.60 | **62.66** |
| width_m | 15.88 | 15.16 | **15.52** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 14.79 | 14.68 | **14.74** |
| accel_gt10_pct | 50.61 | 49.58 | **50.10** |
| accel_mean_mps2 | 14.68 | 14.52 | **14.60** |
| class_time_pct.0 | 12.94 | 13.23 | **13.08** |
| class_time_pct.1 | 8.71 | 7.54 | **8.12** |
| class_time_pct.2 | 62.03 | 62.12 | **62.07** |
| class_time_pct.3 | 16.33 | 17.11 | **16.72** |
| dspeed_max_mps_per_tick | 6.73 | 6.47 | **6.60** |
| heading_change_p95_deg_per_tick_gt3mps | 5.17 | 5.09 | **5.13** |
| heading_change_pct.0_10 | 97.22 | 97.24 | **97.23** |
| heading_change_pct.10_45 | 2.77 | 2.75 | **2.76** |
| heading_change_pct.45_90 | 0.02 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 16.63 | 16.18 | **16.40** |
| lateral_accel_mean_mps2 | 9.76 | 9.66 | **9.71** |
| reversals_per_player_min | 0 | 0.03 | **0.01** |
| side_flips_by_class.0_per_player_min | 114.2 | 117.7 | **115.9** |
| side_flips_by_class.0_share_pct | 39.20 | 41.67 | **40.43** |
| side_flips_by_class.1_per_player_min | 41.57 | 39.41 | **40.49** |
| side_flips_by_class.1_share_pct | 9.61 | 7.96 | **8.79** |
| side_flips_by_class.2_per_player_min | 26.35 | 25.41 | **25.88** |
| side_flips_by_class.2_share_pct | 43.32 | 42.38 | **42.85** |
| side_flips_by_class.3_per_player_min | 18.14 | 17.40 | **17.77** |
| side_flips_by_class.3_share_pct | 7.87 | 7.99 | **7.93** |
| side_flips_cause.desired_per_player_min | 15.97 | 16.61 | **16.29** |
| side_flips_cause.filter_per_player_min | 16.62 | 16.11 | **16.37** |
| side_flips_cause.limiter_per_player_min | 2.15 | 1.89 | **2.02** |
| side_flips_cause.sampler_per_player_min | 2.96 | 2.63 | **2.79** |
| side_flips_per_player_min | 37.71 | 37.24 | **37.47** |
| side_flips_schmitt_per_player_min | 47.43 | 47.89 | **47.66** |
| side_flips_speed_ge3_per_player_min | 47.21 | 47.28 | **47.25** |
| side_flips_speed_lt3_per_player_min | 17.00 | 15.87 | **16.44** |
| speed_oscillation_pct | 6.02 | 6.00 | **6.01** |
| turn_rate_mean_deg_per_s | 123.4 | 122.0 | **122.7** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.15 | 0.15 | **0.15** |
| any.depth_mean_m | 0.10 | 0.10 | **0.10** |
| any.events_per_min | 0.17 | 0.17 | **0.17** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.07 | 0.07 | **0.07** |
| any.ticks_per_min | 0.17 | 0.17 | **0.17** |
| correction_vel_corrected_p50_mps | 0.32 | 0.32 | **0.32** |
| correction_vel_corrected_p99_mps | 11.88 | 12.33 | **12.11** |
| correction_vel_corrected_pct | 0.18 | 0.18 | **0.18** |
| correction_vel_max_mps | 14.09 | 13.62 | **13.85** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.10 | 0.10 | **0.10** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.10 | 0.10 | **0.10** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.10 | 0.10 | **0.10** |
| teammate.depth_max_m | 0.15 | 0 | **0.07** |
| teammate.depth_mean_m | 0.15 | 0 | **0.07** |
| teammate.events_per_min | 0.07 | 0 | **0.03** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.07 | 0 | **0.03** |
| teammate.ticks_per_min | 0.07 | 0 | **0.03** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 1.50 | 1.50 | **1.50** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 14.73 | 14.73 | **14.73** |
| depth.mean_cm | 9.90 | 9.90 | **9.90** |
| depth.onset_closing_speed_mean_mps | 4.44 | 4.44 | **4.44** |
| depth.onset_closing_speed_shallow_mean_mps | 4.44 | 4.44 | **4.44** |
| depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.67 | 0.67 | **0.67** |
| depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 37.31 | 36.45 | **36.88** |
| dual_chaser_pct_of_loose | 21.19 | 23.27 | **22.23** |
| dual_chaser_ticks_per_min | 435.3 | 477.3 | **456.3** |
| engagers3_pct_of_carrier_ticks | 1.48 | 1.09 | **1.28** |
| engagers3_ticks_per_min | 11.87 | 8.13 | **10.00** |
| mark_steal_per_defender_min | 0.38 | 0.12 | **0.25** |
| max_simultaneous_chasers | 4.67 | 5 | **4.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 13.33 | 13.33 | **13.33** |
| headers_clear | 2 | 3 | **2.50** |
| headers_pass | 8.67 | 6.67 | **7.67** |
| headers_shot | 2.67 | 3.67 | **3.17** |
| jumps_gk | 9 | 4.67 | **6.83** |
| jumps_outfield | 29 | 25.67 | **27.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.53 | 16.71 | 31-46 |
| width_m | 15.94 | 15.92 | 35-48 |
| stretch_m | 9.65 | 8.57 | 7-16 |
| nearest_mate_mean_m | 10.56 | 9.64 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.39 | 3.45 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 world_class vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `9462c06a8f4d0fdb` | |
| 2 | `ed247bd45f2925fe` | |
| 3 | `e65e16f151fec119` | |

Match meta (mean over seeds): goals_total = 7.33, open_play_minutes = 10.00, open_play_pct_of_ticks = 92.16, shots_total = 20.67, ticks_simulated = 39068.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 0.67 | **0.83** |
| goals | 3 | 4.33 | **3.67** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 87.22 | 86.48 | **86.85** |
| possession_pct | 47.23 | 52.77 | **50** |
| shots | 8.67 | 12 | **10.33** |
| shots_on_target | 5.33 | 8.33 | **6.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 8.67 | 12 | **10.33** |
| goals_per_shot | 0.36 | 0.36 | **0.36** |
| mean_distance_m | 9.61 | 9.81 | **9.71** |
| outside_box_pct | 26.13 | 19.99 | **23.06** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 8.67 | 12.00 | **10.33** |
| sot_pct | 61.78 | 69.54 | **65.66** |
| xg | 2.20 | 2.66 | **2.43** |
| xg_per_10min | 2.20 | 2.66 | **2.43** |
| xg_per_shot | 0.26 | 0.22 | **0.24** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 201.0 | 221.0 | **211.0** |
| clearances_per_10min | 6.00 | 3.67 | **4.83** |
| completion.ground_pct | 92.16 | 93.63 | **92.89** |
| completion.lofted_pct | 36.50 | 33.57 | **35.03** |
| completion.switch_pct | 50 | 33.33 | **41.67** |
| completion.through_pct | 88.69 | 87.85 | **88.27** |
| completion_pct | 85.75 | 85.55 | **85.65** |
| forward_share_pct | 55.06 | 50.90 | **52.98** |
| ground_share_pct | 53.50 | 57.54 | **55.52** |
| intercepted_pct | 10.56 | 10.65 | **10.61** |
| lofted_share_pct | 9.02 | 10.56 | **9.79** |
| mean_length_m | 11.23 | 11.26 | **11.25** |
| restart_passes_per_10min | 13.33 | 11.33 | **12.33** |
| switch_share_pct | 1.00 | 1.67 | **1.33** |
| through_share_pct | 37.48 | 31.90 | **34.69** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 22.00 | 17.67 | **19.83** |
| interceptions_per_10min | 23.67 | 21.33 | **22.50** |
| tackle_attempts_per_10min | 43.66 | 50.00 | **46.83** |
| tackle_success_pct | 54.12 | 60.21 | **57.17** |
| tackles_won_per_10min | 23.33 | 30.00 | **26.66** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.29 | 0.28 | **0.29** |
| closing_down_median_s | 0.06 | 0.07 | **0.06** |
| closing_down_unpressed_pct | 43.05 | 42.47 | **42.76** |
| pressure_share_pct | 32.86 | 34.49 | **33.67** |
| receptions_per_10min | 249.3 | 233.3 | **241.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 3.51 | 5.41 | **4.46** |
| goals_within_10s_per_10min | 0.67 | 0.67 | **0.67** |
| high_turnovers_won_per_10min | 13.00 | 12.00 | **12.50** |
| shot_pct_of_high_turnovers | 15.29 | 35.50 | **25.39** |
| shots_within_10s_per_10min | 2.33 | 4.67 | **3.50** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.67 | **0.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 0.67 | **0.83** |
| fouls.challenge_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0 | **0.17** |
| fouls.impeding_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.00 | 0.67 | **0.83** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.33 | 0 | **0.17** |
| penalties_conceded | 0 | 0.33 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 29.33 | 26.66 | **28.00** |
| controlled_player_episodes_per_10min | 111.0 | 106.7 | **108.8** |
| episodes_per_10min | 165.7 | 165.7 | **165.7** |
| initiated_per_10min | 80.66 | 84.99 | **82.83** |
| off_ball_episodes_per_10min | 109.7 | 109.7 | **109.7** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 56.67 | 82.22 | **69.44** |
| catches | 2.67 | 2.33 | **2.50** |
| claims_non_save | 0.33 | 0.67 | **0.50** |
| dive.count | 8.67 | 5 | **6.83** |
| dive.down_max_ticks | 42.67 | 31.33 | **37** |
| dive.down_mean_ticks | 25.88 | 21.04 | **23.46** |
| dive.duration_max_ticks | 61.67 | 43 | **52.33** |
| dive.duration_mean_ticks | 33.98 | 31.54 | **32.76** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 30.83 | 21.43 | **26.13** |
| dive.live_ball_down.airborne_ticks_per_10min | 88.99 | 41.00 | **64.99** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 97.32 | 42.00 | **69.66** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 19.00 | 9.33 | **14.17** |
| dive.live_ball_down_ticks | 116.3 | 51.33 | **83.83** |
| dive.live_ball_down_ticks_per_10min | 116.3 | 51.33 | **83.83** |
| dive.per_10min | 8.67 | 5.00 | **6.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 69.76 | 63.39 | **66.58** |
| excursion_mean_s | 0.07 | 0 | **0.04** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 3 | 3 | **3** |
| goals_conceded | 4.33 | 3 | **3.67** |
| goals_conceded_gk_gt3m_off_line | 2.67 | 2 | **2.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.24 | 1.82 | **2.03** |
| hands.hold_mean_s | 1.68 | 1.67 | **1.68** |
| hands.holds | 2.67 | 2.33 | **2.50** |
| line_dist_at_conceded_shot_mean_m | 3.14 | 3.30 | **3.22** |
| line_dist_max_m | 5.48 | 5.32 | **5.40** |
| line_dist_mean_m | 3.07 | 3.09 | **3.08** |
| parries | 1.67 | 0.67 | **1.17** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.01 | 0 | **0.01** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 0.33 | 0 | **0.17** |
| rush_per_10min | 0.33 | 0 | **0.17** |
| saves | 4.67 | 3 | **3.83** |
| tips_over | 0.33 | 0 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 6.71 | 5.81 | **6.26** |
| attacking.anchor_dist_m.forward | 13.55 | 13.01 | **13.28** |
| attacking.anchor_dist_m.goalkeeper | 1.12 | 1.13 | **1.12** |
| attacking.anchor_dist_m.midfielder | 14.64 | 16.14 | **15.39** |
| attacking.anchor_dist_shape_m.defender | 6.54 | 6.25 | **6.40** |
| attacking.anchor_dist_shape_m.forward | 10.14 | 9.50 | **9.82** |
| attacking.anchor_dist_shape_m.midfielder | 9.95 | 11.66 | **10.80** |
| attacking.bbox_area_m2 | 312.3 | 345.8 | **329.0** |
| attacking.bbox_depth_m | 19.68 | 21.55 | **20.62** |
| attacking.bbox_width_m | 15.46 | 15.67 | **15.57** |
| attacking.length_m | 19.68 | 21.55 | **20.62** |
| attacking.nearest_mate_mean_m | 10.16 | 10.70 | **10.43** |
| attacking.nearest_mate_p10_m | 3.32 | 3.37 | **3.34** |
| attacking.pct_of_open_play | 48.07 | 51.93 | **50** |
| attacking.stretch_m | 9.29 | 9.87 | **9.58** |
| attacking.width_m | 15.46 | 15.67 | **15.57** |
| defending.anchor_dist_m.defender | 7.02 | 6.61 | **6.82** |
| defending.anchor_dist_m.forward | 15.09 | 14.93 | **15.01** |
| defending.anchor_dist_m.goalkeeper | 1.31 | 1.34 | **1.32** |
| defending.anchor_dist_m.midfielder | 13.59 | 14.26 | **13.93** |
| defending.anchor_dist_shape_m.defender | 7.99 | 8.25 | **8.12** |
| defending.anchor_dist_shape_m.forward | 10.02 | 9.99 | **10.00** |
| defending.anchor_dist_shape_m.midfielder | 8.45 | 10.07 | **9.26** |
| defending.bbox_area_m2 | 252.6 | 273.4 | **263.0** |
| defending.bbox_depth_m | 15.97 | 16.88 | **16.43** |
| defending.bbox_width_m | 15.53 | 15.89 | **15.71** |
| defending.length_m | 15.97 | 16.88 | **16.43** |
| defending.line_x_std_m | 5.07 | 5.43 | **5.25** |
| defending.line_x_variance_m2 | 42.71 | 49.11 | **45.91** |
| defending.nearest_mate_mean_m | 9.36 | 9.65 | **9.51** |
| defending.nearest_mate_p10_m | 3.62 | 3.20 | **3.41** |
| defending.pct_of_open_play | 51.93 | 48.07 | **50** |
| defending.pct_outfield_behind_ball | 68.62 | 66.78 | **67.70** |
| defending.stretch_m | 8.26 | 8.59 | **8.43** |
| defending.swarm2_pct | 2.05 | 3.85 | **2.95** |
| defending.swarm3_pct | 0.09 | 0.21 | **0.15** |
| defending.width_m | 15.53 | 15.89 | **15.71** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 44.33 | 43.33 | **43.83** |
| counterpress_pct | 46.96 | 61.62 | **54.29** |
| forward_recovery_speed_mps_0_5s | 6.19 | 6.57 | **6.38** |
| forward_sprint_share_0_5s | 55.45 | 61.51 | **58.48** |
| forward_sprint_share_0_5s_7mps | 45.55 | 50.49 | **48.02** |
| forwards_staying_high_mean | 0.81 | 0.63 | **0.72** |
| in_shape_at_turnover_pct | 52.11 | 43.97 | **48.04** |
| mid_recovery_speed_mps_0_5s | 6.19 | 6.35 | **6.27** |
| mid_sprint_share_0_5s | 56.56 | 59.57 | **58.06** |
| mid_sprint_share_0_5s_7mps | 47.48 | 50.83 | **49.15** |
| outfield_stamina_end_permille | 959.6 | 940.8 | **950.2** |
| pct_outfield_behind_ball_at_3s | 68.10 | 63.06 | **65.58** |
| pct_outfield_behind_ball_at_6s | 64.54 | 69.95 | **67.24** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 11.72 | 23.10 | **17.41** |
| time_to_shape_s | 0.64 | 0.67 | **0.65** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 17.71 | 31.93 | **24.82** |
| time_to_shape_static_s | 0.82 | 0.56 | **0.69** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.91 | 22.42 | **21.17** |
| cluster_pct | 8.76 | 6.92 | **7.84** |
| depth_m | 20.82 | 22.59 | **21.70** |
| forward_options_mean | 0.21 | 0.23 | **0.22** |
| nearest_option_dist_m | 12.15 | 12.46 | **12.30** |
| open_options_mean | 1.07 | 1.10 | **1.09** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 60.22 | 61.18 | **60.70** |
| passes_completed_tracked | 171 | 187 | **179** |
| release_pass_completed_pct | 59.67 | 63.24 | **61.45** |
| releases_per_10min | 21.00 | 22.00 | **21.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 4.00 | 5.33 | **4.67** |
| ticks_with_le1_option_pct | 67.14 | 64.48 | **65.81** |
| width_m | 14.44 | 15.12 | **14.78** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 14.69 | 14.74 | **14.72** |
| accel_gt10_pct | 50.28 | 49.86 | **50.07** |
| accel_mean_mps2 | 14.56 | 14.62 | **14.59** |
| class_time_pct.0 | 12.45 | 13.38 | **12.92** |
| class_time_pct.1 | 8.45 | 7.94 | **8.20** |
| class_time_pct.2 | 62.52 | 61.37 | **61.94** |
| class_time_pct.3 | 16.58 | 17.31 | **16.94** |
| dspeed_max_mps_per_tick | 6.52 | 6.78 | **6.65** |
| heading_change_p95_deg_per_tick_gt3mps | 5.15 | 5.15 | **5.15** |
| heading_change_pct.0_10 | 97.15 | 97.15 | **97.15** |
| heading_change_pct.10_45 | 2.84 | 2.84 | **2.84** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 17.05 | 16.48 | **16.76** |
| lateral_accel_mean_mps2 | 9.69 | 9.78 | **9.73** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 118.3 | 113.1 | **115.7** |
| side_flips_by_class.0_share_pct | 38.90 | 39.95 | **39.43** |
| side_flips_by_class.1_per_player_min | 37.25 | 40.56 | **38.91** |
| side_flips_by_class.1_share_pct | 8.32 | 8.47 | **8.40** |
| side_flips_by_class.2_per_player_min | 26.74 | 26.05 | **26.39** |
| side_flips_by_class.2_share_pct | 44.20 | 42.19 | **43.19** |
| side_flips_by_class.3_per_player_min | 19.56 | 20.69 | **20.12** |
| side_flips_by_class.3_share_pct | 8.58 | 9.40 | **8.99** |
| side_flips_cause.desired_per_player_min | 16.60 | 16.56 | **16.58** |
| side_flips_cause.filter_per_player_min | 16.63 | 16.66 | **16.64** |
| side_flips_cause.limiter_per_player_min | 1.93 | 1.79 | **1.86** |
| side_flips_cause.sampler_per_player_min | 2.63 | 2.94 | **2.79** |
| side_flips_per_player_min | 37.80 | 37.94 | **37.87** |
| side_flips_schmitt_per_player_min | 47.15 | 47.59 | **47.37** |
| side_flips_speed_ge3_per_player_min | 47.19 | 48.91 | **48.05** |
| side_flips_speed_lt3_per_player_min | 17.73 | 14.63 | **16.18** |
| speed_oscillation_pct | 6.02 | 6.02 | **6.02** |
| turn_rate_mean_deg_per_s | 123.9 | 123.2 | **123.5** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.05 | 0.05 | **0.05** |
| any.events_per_min | 0.10 | 0.10 | **0.10** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.07 | 0.07 | **0.07** |
| any.ticks_per_min | 0.10 | 0.10 | **0.10** |
| correction_vel_corrected_p50_mps | 0.37 | 0.38 | **0.38** |
| correction_vel_corrected_p99_mps | 12.46 | 12.39 | **12.43** |
| correction_vel_corrected_pct | 0.17 | 0.17 | **0.17** |
| correction_vel_max_mps | 14.33 | 13.35 | **13.84** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.10 | 0.10 | **0.10** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.03 | 0.03 | **0.03** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.03 | 0.03 | **0.03** |
| teammate.depth_max_m | 0.07 | 0.07 | **0.07** |
| teammate.depth_mean_m | 0.07 | 0.07 | **0.07** |
| teammate.events_per_min | 0.03 | 0.03 | **0.03** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.03 | 0.03 | **0.03** |
| teammate.ticks_per_min | 0.03 | 0.03 | **0.03** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.33 | 7.33 | **7.33** |
| depth.mean_cm | 14.79 | 14.79 | **14.79** |
| depth.onset_closing_speed_mean_mps | -0.02 | -0.02 | **-0.02** |
| depth.onset_closing_speed_shallow_mean_mps | -0.02 | -0.02 | **-0.02** |
| depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.67 | 0.67 | **0.67** |
| depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 36.97 | 36.02 | **36.50** |
| dual_chaser_pct_of_loose | 22.31 | 20.89 | **21.60** |
| dual_chaser_ticks_per_min | 451.4 | 422.0 | **436.7** |
| engagers3_pct_of_carrier_ticks | 0.60 | 1.74 | **1.17** |
| engagers3_ticks_per_min | 5.03 | 12.93 | **8.98** |
| mark_steal_per_defender_min | 0.21 | 0.24 | **0.23** |
| max_simultaneous_chasers | 5 | 5 | **5** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 12 | 12 | **12** |
| headers_clear | 2 | 0 | **1** |
| headers_pass | 9 | 9.33 | **9.17** |
| headers_shot | 1 | 2.67 | **1.83** |
| jumps_gk | 4.33 | 4.33 | **4.33** |
| jumps_outfield | 26.67 | 25.33 | **26** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.62 | 16.43 | 31-46 |
| width_m | 15.57 | 15.71 | 35-48 |
| stretch_m | 9.58 | 8.43 | 7-16 |
| nearest_mate_mean_m | 10.43 | 9.51 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.34 | 3.41 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 legendary vs amateur (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `54ab3909b04ba4b1` | |
| 2 | `6e5a43bc7df311fd` | |
| 3 | `6372a421af2f6e33` | |

Match meta (mean over seeds): goals_total = 11.33, open_play_minutes = 10.01, open_play_pct_of_ticks = 88.52, shots_total = 39.67, ticks_simulated = 40735.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 1 | **1** |
| goals | 9.33 | 2 | **5.67** |
| offsides | 0.67 | 1 | **0.83** |
| passes_completed_pct | 87.44 | 90.78 | **89.11** |
| possession_pct | 54.88 | 45.12 | **50** |
| shots | 24.33 | 15.33 | **19.83** |
| shots_on_target | 14.33 | 7 | **10.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 24.33 | 15.33 | **19.83** |
| goals_per_shot | 0.39 | 0.13 | **0.26** |
| mean_distance_m | 9.34 | 12.21 | **10.78** |
| outside_box_pct | 9.70 | 63.42 | **36.56** |
| penalties | 0.67 | 0 | **0.33** |
| per_10min | 24.30 | 15.31 | **19.80** |
| sot_pct | 60 | 45.11 | **52.55** |
| xg | 6.04 | 2.71 | **4.37** |
| xg_per_10min | 6.03 | 2.70 | **4.37** |
| xg_per_shot | 0.24 | 0.18 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 226.0 | 114.5 | **170.3** |
| clearances_per_10min | 8.99 | 1.66 | **5.33** |
| completion.ground_pct | 94.85 | 87.97 | **91.41** |
| completion.lofted_pct | 37.55 | 27.78 | **32.66** |
| completion.switch_pct | 50 | 0 | **25** |
| completion.through_pct | 89.79 | 91.70 | **90.74** |
| completion_pct | 87.16 | 86.55 | **86.86** |
| forward_share_pct | 48.66 | 59.61 | **54.13** |
| ground_share_pct | 57.21 | 69.65 | **63.43** |
| intercepted_pct | 9.56 | 12.22 | **10.89** |
| lofted_share_pct | 10.62 | 4.47 | **7.54** |
| mean_length_m | 11.37 | 10.92 | **11.14** |
| restart_passes_per_10min | 15.98 | 19.31 | **17.64** |
| switch_share_pct | 1.48 | 1.02 | **1.25** |
| through_share_pct | 32.17 | 25.88 | **29.03** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 10.65 | 20.64 | **15.64** |
| interceptions_per_10min | 13.98 | 21.63 | **17.81** |
| tackle_attempts_per_10min | 35.28 | 8.98 | **22.13** |
| tackle_success_pct | 72.64 | 74.10 | **73.37** |
| tackles_won_per_10min | 25.63 | 7.32 | **16.47** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.39 | 0.32 | **0.36** |
| closing_down_median_s | 0.17 | 0.05 | **0.11** |
| closing_down_unpressed_pct | 34.86 | 51.49 | **43.17** |
| pressure_share_pct | 28.45 | 34.95 | **31.70** |
| receptions_per_10min | 149.4 | 254.0 | **201.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 29.32 | 9.72 | **19.52** |
| goals_within_10s_per_10min | 3.33 | 1.00 | **2.16** |
| high_turnovers_won_per_10min | 12.31 | 7.98 | **10.15** |
| shot_pct_of_high_turnovers | 51.21 | 34.72 | **42.97** |
| shots_within_10s_per_10min | 6.65 | 2.99 | **4.82** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 1 | **0.83** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 1 | **1** |
| fouls.challenge_per_10min | 1.00 | 0.33 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.33 | **0.17** |
| fouls.impeding_per_10min | 0 | 0.33 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.00 | 1.00 | **1.00** |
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
| carrier_episodes_per_10min | 18.97 | 14.98 | **16.97** |
| controlled_player_episodes_per_10min | 87.19 | 86.86 | **87.03** |
| episodes_per_10min | 123.8 | 123.8 | **123.8** |
| initiated_per_10min | 59.23 | 64.58 | **61.90** |
| off_ball_episodes_per_10min | 89.86 | 89.86 | **89.86** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 21.65 | 34.44 | **28.04** |
| catches | 2 | 2 | **2** |
| claims_non_save | 0.67 | 0.67 | **0.67** |
| dive.count | 7.33 | 12.67 | **10** |
| dive.down_max_ticks | 44.33 | 38.67 | **41.50** |
| dive.down_mean_ticks | 19.08 | 20.16 | **19.62** |
| dive.duration_max_ticks | 63.67 | 55 | **59.33** |
| dive.duration_mean_ticks | 35.49 | 29.65 | **32.57** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 4.76 | 38.59 | **21.68** |
| dive.live_ball_down.airborne_ticks_per_10min | 105.5 | 125.4 | **115.5** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 133.2 | 153.0 | **143.1** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 23.28 | 12.64 | **17.96** |
| dive.live_ball_down_ticks | 156.7 | 166 | **161.3** |
| dive.live_ball_down_ticks_per_10min | 156.4 | 165.7 | **161.0** |
| dive.per_10min | 7.32 | 12.64 | **9.98** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 60.57 | 62.37 | **61.47** |
| excursion_mean_s | 0.37 | 0.11 | **0.24** |
| excursions_gt1s_per_10min | 0.33 | 0 | **0.17** |
| gathers | 2.67 | 2.67 | **2.67** |
| goals_conceded | 2 | 9.33 | **5.67** |
| goals_conceded_gk_gt3m_off_line | 1 | 5.33 | **3.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.39 | 1.95 | **2.17** |
| hands.hold_mean_s | 1.66 | 1.43 | **1.54** |
| hands.holds | 2.33 | 2.67 | **2.50** |
| line_dist_at_conceded_shot_mean_m | 2.61 | 3.23 | **2.92** |
| line_dist_max_m | 6.33 | 5.54 | **5.94** |
| line_dist_mean_m | 3.09 | 3.03 | **3.06** |
| parries | 4.67 | 4 | **4.33** |
| parry_central_rest_pct | 0 | 11.11 | **5.56** |
| pct_outside_6yd | 0.06 | 0.02 | **0.04** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.33 | 1 | **0.67** |
| rush_per_10min | 0.33 | 1.00 | **0.67** |
| saves | 8.33 | 6.67 | **7.50** |
| tips_over | 1.67 | 0.67 | **1.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 6.30 | 6.79 | **6.55** |
| attacking.anchor_dist_m.forward | 12.20 | 14.01 | **13.10** |
| attacking.anchor_dist_m.goalkeeper | 1.13 | 1.19 | **1.16** |
| attacking.anchor_dist_m.midfielder | 15.30 | 14.89 | **15.09** |
| attacking.anchor_dist_shape_m.defender | 6.59 | 6.57 | **6.58** |
| attacking.anchor_dist_shape_m.forward | 9.10 | 9.62 | **9.36** |
| attacking.anchor_dist_shape_m.midfielder | 10.17 | 9.72 | **9.95** |
| attacking.bbox_area_m2 | 376.2 | 323.0 | **349.6** |
| attacking.bbox_depth_m | 22.30 | 19.71 | **21.01** |
| attacking.bbox_width_m | 16.55 | 16.17 | **16.36** |
| attacking.length_m | 22.30 | 19.71 | **21.01** |
| attacking.nearest_mate_mean_m | 11.24 | 10.41 | **10.82** |
| attacking.nearest_mate_p10_m | 3.73 | 3.87 | **3.80** |
| attacking.pct_of_open_play | 56.13 | 43.87 | **50** |
| attacking.stretch_m | 10.33 | 9.50 | **9.92** |
| attacking.width_m | 16.55 | 16.17 | **16.36** |
| defending.anchor_dist_m.defender | 6.67 | 7.01 | **6.84** |
| defending.anchor_dist_m.forward | 14.43 | 16.58 | **15.51** |
| defending.anchor_dist_m.goalkeeper | 1.27 | 1.38 | **1.33** |
| defending.anchor_dist_m.midfielder | 13.73 | 13.97 | **13.85** |
| defending.anchor_dist_shape_m.defender | 8.14 | 8.52 | **8.33** |
| defending.anchor_dist_shape_m.forward | 9.22 | 9.82 | **9.52** |
| defending.anchor_dist_shape_m.midfielder | 8.47 | 8.33 | **8.40** |
| defending.bbox_area_m2 | 340.0 | 252.8 | **296.4** |
| defending.bbox_depth_m | 18.35 | 15.37 | **16.86** |
| defending.bbox_width_m | 17.62 | 16.09 | **16.86** |
| defending.length_m | 18.35 | 15.37 | **16.86** |
| defending.line_x_std_m | 6.02 | 4.63 | **5.32** |
| defending.line_x_variance_m2 | 57.66 | 36.02 | **46.84** |
| defending.nearest_mate_mean_m | 10.71 | 9.43 | **10.07** |
| defending.nearest_mate_p10_m | 3.89 | 4.11 | **4.00** |
| defending.pct_of_open_play | 43.87 | 56.13 | **50** |
| defending.pct_outfield_behind_ball | 65.30 | 68.57 | **66.93** |
| defending.stretch_m | 9.44 | 8.20 | **8.82** |
| defending.swarm2_pct | 1.37 | 1.12 | **1.24** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 17.62 | 16.09 | **16.86** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 22.96 | 35.61 | **29.28** |
| counterpress_pct | 58.41 | 37.61 | **48.01** |
| forward_recovery_speed_mps_0_5s | 6.91 | 6.30 | **6.60** |
| forward_sprint_share_0_5s | 66.51 | 56.54 | **61.53** |
| forward_sprint_share_0_5s_7mps | 56.43 | 45.58 | **51.01** |
| forwards_staying_high_mean | 0.87 | 0.81 | **0.84** |
| in_shape_at_turnover_pct | 54.42 | 29.63 | **42.03** |
| mid_recovery_speed_mps_0_5s | 6.63 | 6.27 | **6.45** |
| mid_sprint_share_0_5s | 63.61 | 56.09 | **59.85** |
| mid_sprint_share_0_5s_7mps | 55.28 | 46.94 | **51.11** |
| outfield_stamina_end_permille | 868.9 | 976.8 | **922.8** |
| pct_outfield_behind_ball_at_3s | 56.30 | 67.39 | **61.84** |
| pct_outfield_behind_ball_at_6s | 65.83 | 68.68 | **67.25** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 18.53 | 20.54 | **19.53** |
| time_to_shape_s | 0.88 | 0.91 | **0.90** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 31.35 | 33.69 | **32.52** |
| time_to_shape_static_s | 0.73 | 0.80 | **0.76** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 23.87 | 19.46 | **21.66** |
| cluster_pct | 4.02 | 2.83 | **3.42** |
| depth_m | 23.34 | 21.26 | **22.30** |
| forward_options_mean | 0.23 | 0.16 | **0.20** |
| nearest_option_dist_m | 12.39 | 12.67 | **12.53** |
| open_options_mean | 1.14 | 1.25 | **1.20** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 70.85 | 60.73 | **65.79** |
| passes_completed_tracked | 196 | 97 | **146.5** |
| release_pass_completed_pct | 59.40 | 54.07 | **56.74** |
| releases_per_10min | 23.63 | 5.66 | **14.65** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 3.66 | 4.66 | **4.16** |
| ticks_with_le1_option_pct | 62.28 | 57.16 | **59.72** |
| width_m | 15.76 | 16.22 | **15.99** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.67 | 13.99 | **13.83** |
| accel_gt10_pct | 46.44 | 47.51 | **46.98** |
| accel_mean_mps2 | 13.63 | 13.87 | **13.75** |
| class_time_pct.0 | 13.36 | 11.42 | **12.39** |
| class_time_pct.1 | 6.79 | 8.75 | **7.77** |
| class_time_pct.2 | 62.65 | 62.11 | **62.38** |
| class_time_pct.3 | 17.20 | 17.72 | **17.46** |
| dspeed_max_mps_per_tick | 6.36 | 6.22 | **6.29** |
| heading_change_p95_deg_per_tick_gt3mps | 5.04 | 4.95 | **5.00** |
| heading_change_pct.0_10 | 97.40 | 97.42 | **97.41** |
| heading_change_pct.10_45 | 2.59 | 2.57 | **2.58** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 14.99 | 12.25 | **13.62** |
| lateral_accel_mean_mps2 | 9.13 | 8.91 | **9.02** |
| reversals_per_player_min | 0.03 | 0.01 | **0.02** |
| side_flips_by_class.0_per_player_min | 120.0 | 92.22 | **106.1** |
| side_flips_by_class.0_share_pct | 45.68 | 34.88 | **40.28** |
| side_flips_by_class.1_per_player_min | 30.12 | 36.38 | **33.25** |
| side_flips_by_class.1_share_pct | 5.83 | 10.53 | **8.18** |
| side_flips_by_class.2_per_player_min | 22.68 | 21.52 | **22.10** |
| side_flips_by_class.2_share_pct | 40.51 | 44.29 | **42.40** |
| side_flips_by_class.3_per_player_min | 16.39 | 17.55 | **16.97** |
| side_flips_by_class.3_share_pct | 7.98 | 10.30 | **9.14** |
| side_flips_cause.desired_per_player_min | 16.44 | 11.51 | **13.98** |
| side_flips_cause.filter_per_player_min | 14.69 | 15.12 | **14.90** |
| side_flips_cause.limiter_per_player_min | 1.62 | 1.61 | **1.61** |
| side_flips_cause.sampler_per_player_min | 2.35 | 1.92 | **2.14** |
| side_flips_per_player_min | 35.10 | 30.16 | **32.63** |
| side_flips_schmitt_per_player_min | 43.66 | 42.55 | **43.11** |
| side_flips_speed_ge3_per_player_min | 45.88 | 38.45 | **42.16** |
| side_flips_speed_lt3_per_player_min | 13.27 | 12.74 | **13.00** |
| speed_oscillation_pct | 5.60 | 5.88 | **5.74** |
| turn_rate_mean_deg_per_s | 115.7 | 115.2 | **115.4** |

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
| correction_vel_corrected_p50_mps | 0.31 | 0.32 | **0.31** |
| correction_vel_corrected_p99_mps | 10.49 | 12.67 | **11.58** |
| correction_vel_corrected_pct | 0.13 | 0.14 | **0.13** |
| correction_vel_max_mps | 12.91 | 14.19 | **13.55** |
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
| cruise_over72_pct | 37.01 | 34.86 | **35.94** |
| dual_chaser_pct_of_loose | 19.09 | 21.74 | **20.42** |
| dual_chaser_ticks_per_min | 380.9 | 433.0 | **407.0** |
| engagers3_pct_of_carrier_ticks | 0.81 | 0.03 | **0.42** |
| engagers3_ticks_per_min | 6.10 | 0.23 | **3.17** |
| mark_steal_per_defender_min | 0 | 0.37 | **0.19** |
| max_simultaneous_chasers | 4.67 | 4.67 | **4.67** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 13.67 | 9.67 | **11.67** |
| headers_clear | 0.67 | 2.67 | **1.67** |
| headers_pass | 9 | 4.67 | **6.83** |
| headers_shot | 4 | 2.33 | **3.17** |
| jumps_gk | 9.33 | 9 | **9.17** |
| jumps_outfield | 27.67 | 22.67 | **25.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 21.01 | 16.86 | 31-46 |
| width_m | 16.36 | 16.86 | 35-48 |
| stretch_m | 9.92 | 8.82 | 7-16 |
| nearest_mate_mean_m | 10.82 | 10.07 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.80 | 4.00 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 amateur vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `04c2533333587b58` | |
| 2 | `c7265823f3c45066` | |
| 3 | `e5d404ce6d6de073` | |

Match meta (mean over seeds): goals_total = 9.33, open_play_minutes = 10, open_play_pct_of_ticks = 90.36, shots_total = 33.33, ticks_simulated = 39849.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.67 | 2 | **1.83** |
| goals | 0.33 | 9 | **4.67** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 88.25 | 88.10 | **88.18** |
| possession_pct | 46.29 | 53.71 | **50** |
| shots | 8.33 | 25 | **16.67** |
| shots_on_target | 4 | 16.33 | **10.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 8.33 | 25 | **16.67** |
| goals_per_shot | 0.04 | 0.36 | **0.20** |
| mean_distance_m | 13.78 | 9.28 | **11.53** |
| outside_box_pct | 72.22 | 6.82 | **39.52** |
| penalties | 0 | 0 | **0** |
| per_10min | 8.33 | 25 | **16.67** |
| sot_pct | 48.15 | 65.61 | **56.88** |
| xg | 1.06 | 5.88 | **3.47** |
| xg_per_10min | 1.06 | 5.88 | **3.47** |
| xg_per_shot | 0.13 | 0.23 | **0.18** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 118.3 | 215.7 | **167** |
| clearances_per_10min | 1.67 | 2.67 | **2.17** |
| completion.ground_pct | 85.66 | 94.94 | **90.30** |
| completion.lofted_pct | 43.59 | 45.16 | **44.38** |
| completion.switch_pct | 75 | 67.68 | **71.34** |
| completion.through_pct | 88.35 | 92.82 | **90.59** |
| completion_pct | 82.54 | 87.31 | **84.93** |
| forward_share_pct | 58.54 | 47.35 | **52.94** |
| ground_share_pct | 74.76 | 58.06 | **66.41** |
| intercepted_pct | 14.86 | 9.12 | **11.99** |
| lofted_share_pct | 8.56 | 14.31 | **11.43** |
| mean_length_m | 12.00 | 11.70 | **11.85** |
| restart_passes_per_10min | 18.33 | 11.67 | **15** |
| switch_share_pct | 1.38 | 2.91 | **2.14** |
| through_share_pct | 16.68 | 27.63 | **22.15** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 20.33 | 13.33 | **16.83** |
| interceptions_per_10min | 19.67 | 17.33 | **18.50** |
| tackle_attempts_per_10min | 9 | 43.67 | **26.33** |
| tackle_success_pct | 95.83 | 60.72 | **78.27** |
| tackles_won_per_10min | 8.67 | 26.67 | **17.67** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.36 | **0.34** |
| closing_down_median_s | 0.04 | 0.08 | **0.06** |
| closing_down_unpressed_pct | 48.34 | 37.23 | **42.79** |
| pressure_share_pct | 33.49 | 32.03 | **32.76** |
| receptions_per_10min | 242.7 | 143 | **192.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 2.78 | 39.44 | **21.11** |
| goals_within_10s_per_10min | 0.33 | 5 | **2.67** |
| high_turnovers_won_per_10min | 10 | 13 | **11.50** |
| shot_pct_of_high_turnovers | 27.20 | 75 | **51.10** |
| shots_within_10s_per_10min | 2.67 | 10 | **6.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 0 | **0.50** |
| blue_cards | 0 | 0.33 | **0.17** |
| fouls | 1.67 | 2 | **1.83** |
| fouls.challenge_per_10min | 1 | 2 | **1.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.67 | 0 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.67 | 2 | **1.83** |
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
| carrier_episodes_per_10min | 22.67 | 21 | **21.83** |
| controlled_player_episodes_per_10min | 103.3 | 105.7 | **104.5** |
| episodes_per_10min | 146.7 | 146.7 | **146.7** |
| initiated_per_10min | 67.33 | 79.33 | **73.33** |
| off_ball_episodes_per_10min | 103 | 103 | **103** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 46.97 | 36.11 | **41.54** |
| catches | 4.33 | 1.33 | **2.83** |
| claims_non_save | 2.67 | 0.33 | **1.50** |
| dive.count | 17.33 | 3.33 | **10.33** |
| dive.down_max_ticks | 43.33 | 34 | **38.67** |
| dive.down_mean_ticks | 20.50 | 25.58 | **23.04** |
| dive.duration_max_ticks | 66.67 | 50.33 | **58.50** |
| dive.duration_mean_ticks | 29.21 | 36.42 | **32.82** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 25.16 | 8.33 | **16.75** |
| dive.live_ball_down.airborne_ticks_per_10min | 175 | 52.67 | **113.8** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 185.7 | 54.67 | **120.2** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 14.33 | 8.67 | **11.50** |
| dive.live_ball_down_ticks | 200 | 63.33 | **131.7** |
| dive.live_ball_down_ticks_per_10min | 200 | 63.33 | **131.7** |
| dive.per_10min | 17.33 | 3.33 | **10.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 60.71 | 69.08 | **64.90** |
| excursion_mean_s | 0.07 | 0 | **0.04** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 7 | 1.67 | **4.33** |
| goals_conceded | 9 | 0.33 | **4.67** |
| goals_conceded_gk_gt3m_off_line | 4.67 | 0.33 | **2.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.05 | 1.31 | **1.68** |
| hands.hold_mean_s | 1.60 | 1.13 | **1.37** |
| hands.holds | 5.67 | 1.67 | **3.67** |
| line_dist_at_conceded_shot_mean_m | 3.27 | 1.01 | **2.14** |
| line_dist_max_m | 5.53 | 4.84 | **5.18** |
| line_dist_mean_m | 3.01 | 3.10 | **3.06** |
| parries | 4.33 | 2.67 | **3.50** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.01 | 0 | **0.01** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 0.67 | 0 | **0.33** |
| rush_per_10min | 0.67 | 0 | **0.33** |
| saves | 9.33 | 4 | **6.67** |
| tips_over | 0.67 | 0 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 6.38 | 6.30 | **6.34** |
| attacking.anchor_dist_m.forward | 12.97 | 12.20 | **12.58** |
| attacking.anchor_dist_m.goalkeeper | 1.21 | 1.11 | **1.16** |
| attacking.anchor_dist_m.midfielder | 13.30 | 15.24 | **14.27** |
| attacking.anchor_dist_shape_m.defender | 5.99 | 6.79 | **6.39** |
| attacking.anchor_dist_shape_m.forward | 8.90 | 8.92 | **8.91** |
| attacking.anchor_dist_shape_m.midfielder | 8.36 | 9.42 | **8.89** |
| attacking.bbox_area_m2 | 357.8 | 379.7 | **368.8** |
| attacking.bbox_depth_m | 20.82 | 22.72 | **21.77** |
| attacking.bbox_width_m | 16.96 | 16.49 | **16.73** |
| attacking.length_m | 20.82 | 22.72 | **21.77** |
| attacking.nearest_mate_mean_m | 10.94 | 11.40 | **11.17** |
| attacking.nearest_mate_p10_m | 4.06 | 3.49 | **3.77** |
| attacking.pct_of_open_play | 45.91 | 54.09 | **50** |
| attacking.stretch_m | 10.00 | 10.50 | **10.25** |
| attacking.width_m | 16.96 | 16.49 | **16.73** |
| defending.anchor_dist_m.defender | 7.18 | 6.31 | **6.74** |
| defending.anchor_dist_m.forward | 16.90 | 14.48 | **15.69** |
| defending.anchor_dist_m.goalkeeper | 1.40 | 1.25 | **1.33** |
| defending.anchor_dist_m.midfielder | 12.97 | 12.24 | **12.60** |
| defending.anchor_dist_shape_m.defender | 8.60 | 7.95 | **8.27** |
| defending.anchor_dist_shape_m.forward | 9.73 | 9.08 | **9.41** |
| defending.anchor_dist_shape_m.midfielder | 7.00 | 7.41 | **7.21** |
| defending.bbox_area_m2 | 249.3 | 328.5 | **288.9** |
| defending.bbox_depth_m | 14.97 | 18.21 | **16.59** |
| defending.bbox_width_m | 16.14 | 17.28 | **16.71** |
| defending.length_m | 14.97 | 18.21 | **16.59** |
| defending.line_x_std_m | 4.36 | 5.40 | **4.88** |
| defending.line_x_variance_m2 | 32.78 | 46.89 | **39.84** |
| defending.nearest_mate_mean_m | 9.35 | 10.79 | **10.07** |
| defending.nearest_mate_p10_m | 4.08 | 4.17 | **4.13** |
| defending.pct_of_open_play | 54.09 | 45.91 | **50** |
| defending.pct_outfield_behind_ball | 67.23 | 70.61 | **68.92** |
| defending.stretch_m | 8.11 | 9.34 | **8.73** |
| defending.swarm2_pct | 0.73 | 2.24 | **1.49** |
| defending.swarm3_pct | 0 | 0.18 | **0.09** |
| defending.width_m | 16.14 | 17.28 | **16.71** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 40 | 23.67 | **31.83** |
| counterpress_pct | 37.35 | 63.83 | **50.59** |
| forward_recovery_speed_mps_0_5s | 6.24 | 6.35 | **6.30** |
| forward_sprint_share_0_5s | 54.71 | 56.81 | **55.76** |
| forward_sprint_share_0_5s_7mps | 44.60 | 47.32 | **45.96** |
| forwards_staying_high_mean | 0.80 | 0.44 | **0.62** |
| in_shape_at_turnover_pct | 48.27 | 70.08 | **59.18** |
| mid_recovery_speed_mps_0_5s | 6.17 | 6.33 | **6.25** |
| mid_sprint_share_0_5s | 55.91 | 58.55 | **57.23** |
| mid_sprint_share_0_5s_7mps | 46.17 | 50.11 | **48.14** |
| outfield_stamina_end_permille | 982.1 | 959.3 | **970.7** |
| pct_outfield_behind_ball_at_3s | 67.15 | 67.63 | **67.39** |
| pct_outfield_behind_ball_at_6s | 67.38 | 81.25 | **74.32** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 22.52 | 20.81 | **21.67** |
| time_to_shape_s | 0.57 | 0.55 | **0.56** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 31.01 | 33.62 | **32.31** |
| time_to_shape_static_s | 0.77 | 0.75 | **0.76** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.50 | 23.01 | **20.75** |
| cluster_pct | 3.43 | 4.78 | **4.10** |
| depth_m | 22.37 | 23.99 | **23.18** |
| forward_options_mean | 0.22 | 0.20 | **0.21** |
| nearest_option_dist_m | 12.81 | 12.22 | **12.51** |
| open_options_mean | 1.22 | 1.11 | **1.17** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 60.74 | 69.51 | **65.13** |
| passes_completed_tracked | 91 | 185 | **138** |
| release_pass_completed_pct | 83.02 | 79.71 | **81.37** |
| releases_per_10min | 6 | 19 | **12.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 2 | 7.33 | **4.67** |
| ticks_with_le1_option_pct | 57.96 | 63.22 | **60.59** |
| width_m | 16.79 | 15.55 | **16.17** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.93 | 13.94 | **13.93** |
| accel_gt10_pct | 47.36 | 46.82 | **47.09** |
| accel_mean_mps2 | 13.81 | 13.88 | **13.85** |
| class_time_pct.0 | 12.03 | 13.18 | **12.61** |
| class_time_pct.1 | 8.19 | 7.18 | **7.68** |
| class_time_pct.2 | 61.09 | 61.72 | **61.40** |
| class_time_pct.3 | 18.69 | 17.92 | **18.31** |
| dspeed_max_mps_per_tick | 6.22 | 6.72 | **6.47** |
| heading_change_p95_deg_per_tick_gt3mps | 4.90 | 5.17 | **5.04** |
| heading_change_pct.0_10 | 97.33 | 97.28 | **97.30** |
| heading_change_pct.10_45 | 2.65 | 2.71 | **2.68** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 11.86 | 14.87 | **13.36** |
| lateral_accel_mean_mps2 | 8.79 | 9.29 | **9.04** |
| reversals_per_player_min | 0.01 | 0.03 | **0.02** |
| side_flips_by_class.0_per_player_min | 87.58 | 120.2 | **103.9** |
| side_flips_by_class.0_share_pct | 36.53 | 46.38 | **41.46** |
| side_flips_by_class.1_per_player_min | 33.50 | 31.75 | **32.63** |
| side_flips_by_class.1_share_pct | 9.50 | 6.70 | **8.10** |
| side_flips_by_class.2_per_player_min | 21.02 | 21.54 | **21.28** |
| side_flips_by_class.2_share_pct | 44.40 | 38.95 | **41.67** |
| side_flips_by_class.3_per_player_min | 14.79 | 15.20 | **15.00** |
| side_flips_by_class.3_share_pct | 9.57 | 7.97 | **8.77** |
| side_flips_cause.desired_per_player_min | 11.25 | 15.55 | **13.40** |
| side_flips_cause.filter_per_player_min | 14.09 | 14.32 | **14.20** |
| side_flips_cause.limiter_per_player_min | 1.73 | 1.95 | **1.84** |
| side_flips_cause.sampler_per_player_min | 1.81 | 2.32 | **2.07** |
| side_flips_per_player_min | 28.88 | 34.14 | **31.51** |
| side_flips_schmitt_per_player_min | 40.68 | 42.66 | **41.67** |
| side_flips_speed_ge3_per_player_min | 36.69 | 45.05 | **40.87** |
| side_flips_speed_lt3_per_player_min | 13.03 | 12.78 | **12.91** |
| speed_oscillation_pct | 5.75 | 5.73 | **5.74** |
| turn_rate_mean_deg_per_s | 115.9 | 117.8 | **116.8** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.15 | 0.15 | **0.15** |
| any.depth_mean_m | 0.15 | 0.15 | **0.15** |
| any.events_per_min | 0.07 | 0.07 | **0.07** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.07 | 0.07 | **0.07** |
| any.ticks_per_min | 0.07 | 0.07 | **0.07** |
| correction_vel_corrected_p50_mps | 0.34 | 0.36 | **0.35** |
| correction_vel_corrected_p99_mps | 12.73 | 12.34 | **12.53** |
| correction_vel_corrected_pct | 0.13 | 0.13 | **0.13** |
| correction_vel_max_mps | 14.43 | 13.32 | **13.87** |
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
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 14.67 | 14.67 | **14.67** |
| depth.mean_cm | 22.00 | 22.00 | **22.00** |
| depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.67 | 0.67 | **0.67** |
| depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 34.67 | 35.39 | **35.03** |
| dual_chaser_pct_of_loose | 21.61 | 18.08 | **19.85** |
| dual_chaser_ticks_per_min | 440.5 | 368.4 | **404.5** |
| engagers3_pct_of_carrier_ticks | 0.09 | 0.74 | **0.41** |
| engagers3_ticks_per_min | 0.73 | 5.33 | **3.03** |
| mark_steal_per_defender_min | 0.32 | 0.08 | **0.20** |
| max_simultaneous_chasers | 4.33 | 4.33 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 10.33 | 13.67 | **12** |
| headers_clear | 2 | 0.33 | **1.17** |
| headers_pass | 7.33 | 9.33 | **8.33** |
| headers_shot | 1 | 4 | **2.50** |
| jumps_gk | 12 | 3 | **7.50** |
| jumps_outfield | 28 | 28.33 | **28.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 21.77 | 16.59 | 31-46 |
| width_m | 16.73 | 16.71 | 35-48 |
| stretch_m | 10.25 | 8.73 | 7-16 |
| nearest_mate_mean_m | 11.17 | 10.07 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.77 | 4.13 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 11v11 semi_pro vs amateur (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty semi_pro --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `d732c7c1171ff019` | |
| 2 | `4b28f83fd50f0306` | |
| 3 | `53e8cb4bb8cd1233` | |

Match meta (mean over seeds): goals_total = 2, open_play_minutes = 10, open_play_pct_of_ticks = 97.03, shots_total = 14.33, ticks_simulated = 37102

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 0.67 | **0.67** |
| goals | 1.33 | 0.67 | **1** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 79.19 | 86.59 | **82.89** |
| possession_pct | 46.49 | 53.51 | **50** |
| shots | 5.33 | 9 | **7.17** |
| shots_on_target | 2.67 | 2.67 | **2.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5.33 | 9 | **7.17** |
| goals_per_shot | 0.29 | 0.08 | **0.18** |
| mean_distance_m | 10.18 | 14.04 | **12.11** |
| outside_box_pct | 0 | 6.73 | **3.37** |
| penalties | 0 | 0 | **0** |
| per_10min | 5.33 | 9 | **7.17** |
| sot_pct | 47.78 | 29.73 | **38.75** |
| xg | 1.18 | 1.29 | **1.23** |
| xg_per_10min | 1.18 | 1.29 | **1.23** |
| xg_per_shot | 0.23 | 0.14 | **0.19** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 137.7 | 123.3 | **130.5** |
| clearances_per_10min | 8.33 | 3.67 | **6** |
| completion.ground_pct | 87.08 | 90.06 | **88.57** |
| completion.lofted_pct | 41.13 | 37.17 | **39.15** |
| completion.switch_pct | NaN | 0 | **0** |
| completion.through_pct | 93.84 | 83.36 | **88.60** |
| completion_pct | 76.02 | 77.62 | **76.82** |
| forward_share_pct | 69.56 | 64.38 | **66.97** |
| ground_share_pct | 39.98 | 56.55 | **48.26** |
| intercepted_pct | 20.03 | 19.45 | **19.74** |
| lofted_share_pct | 28.93 | 19.96 | **24.44** |
| mean_length_m | 15.86 | 15.67 | **15.76** |
| restart_passes_per_10min | 7.33 | 5 | **6.17** |
| switch_share_pct | 0 | 0.27 | **0.14** |
| through_share_pct | 31.10 | 23.49 | **27.29** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 14 | 26.67 | **20.33** |
| interceptions_per_10min | 24 | 27.33 | **25.67** |
| tackle_attempts_per_10min | 11.33 | 4.33 | **7.83** |
| tackle_success_pct | 61.41 | 63.10 | **62.25** |
| tackles_won_per_10min | 6.33 | 2.67 | **4.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.45 | 0.34 | **0.40** |
| closing_down_median_s | 0.09 | 0.03 | **0.06** |
| closing_down_unpressed_pct | 53.38 | 54.84 | **54.11** |
| pressure_share_pct | 28.16 | 33.93 | **31.05** |
| receptions_per_10min | 136.7 | 149.3 | **143** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 3.03 | 0 | **1.52** |
| goals_within_10s_per_10min | 0.33 | 0 | **0.17** |
| high_turnovers_won_per_10min | 7 | 5.67 | **6.33** |
| shot_pct_of_high_turnovers | 17.68 | 34.44 | **26.06** |
| shots_within_10s_per_10min | 1.67 | 2 | **1.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.33 | **0.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 0.67 | **0.67** |
| fouls.challenge_per_10min | 0.67 | 0 | **0.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0.67 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 0.67 | **0.67** |
| fouls_per_yellow | 1 | NaN | **1** |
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
| carrier_episodes_per_10min | 9.33 | 10.33 | **9.83** |
| controlled_player_episodes_per_10min | 89.67 | 91.67 | **90.67** |
| episodes_per_10min | 124 | 124 | **124** |
| initiated_per_10min | 58 | 66 | **62** |
| off_ball_episodes_per_10min | 104.3 | 104.3 | **104.3** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 0 | 58.33 | **29.17** |
| catches | 0 | 1 | **0.50** |
| claims_non_save | 0.33 | 1 | **0.67** |
| dive.count | 3 | 2.67 | **2.83** |
| dive.down_max_ticks | 27.67 | 43.67 | **35.67** |
| dive.down_mean_ticks | 16.24 | 32.81 | **24.52** |
| dive.duration_max_ticks | 37 | 62.67 | **49.83** |
| dive.duration_mean_ticks | 27.04 | 47.69 | **37.37** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 11.11 | 0 | **5.56** |
| dive.live_ball_down.airborne_ticks_per_10min | 46 | 32 | **39** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 49.67 | 32.67 | **41.17** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 7.67 | 7.33 | **7.50** |
| dive.live_ball_down_ticks | 57.33 | 40 | **48.67** |
| dive.live_ball_down_ticks_per_10min | 57.33 | 40 | **48.67** |
| dive.per_10min | 3 | 2.67 | **2.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 53.93 | 85.69 | **69.81** |
| excursion_mean_s | 0.87 | 0.53 | **0.70** |
| excursions_gt1s_per_10min | 1.67 | 0.67 | **1.17** |
| gathers | 0.33 | 2 | **1.17** |
| goals_conceded | 0.67 | 1.33 | **1** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 0.33 | **0.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0 | 1.68 | **0.84** |
| hands.hold_mean_s | NaN | 1.57 | **1.57** |
| hands.holds | 0 | 1.33 | **0.67** |
| line_dist_at_conceded_shot_mean_m | 3.65 | 2.63 | **3.14** |
| line_dist_max_m | 7.60 | 7.08 | **7.34** |
| line_dist_mean_m | 4.51 | 4.51 | **4.51** |
| parries | 2.33 | 1.33 | **1.83** |
| parry_central_rest_pct | 0 | 50 | **25** |
| pct_outside_6yd | 0.67 | 0.50 | **0.59** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 4.67 | 3.33 | **4** |
| rush_per_10min | 4.67 | 3.33 | **4** |
| saves | 2.33 | 2.33 | **2.33** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.40 | 20.84 | **20.12** |
| attacking.anchor_dist_m.forward | 22.17 | 23.13 | **22.65** |
| attacking.anchor_dist_m.goalkeeper | 2.23 | 2.25 | **2.24** |
| attacking.anchor_dist_m.midfielder | 16.52 | 17.32 | **16.92** |
| attacking.anchor_dist_shape_m.defender | 15.51 | 15.97 | **15.74** |
| attacking.anchor_dist_shape_m.forward | 15.58 | 17.60 | **16.59** |
| attacking.anchor_dist_shape_m.midfielder | 9.40 | 10.41 | **9.91** |
| attacking.bbox_area_m2 | 1945.4 | 1875.0 | **1910.2** |
| attacking.bbox_depth_m | 42.44 | 40.22 | **41.33** |
| attacking.bbox_width_m | 44.73 | 44.84 | **44.79** |
| attacking.length_m | 42.44 | 40.22 | **41.33** |
| attacking.nearest_mate_mean_m | 12.26 | 11.95 | **12.10** |
| attacking.nearest_mate_p10_m | 6.09 | 5.97 | **6.03** |
| attacking.pct_of_open_play | 48.60 | 51.40 | **50** |
| attacking.stretch_m | 19.57 | 19.01 | **19.29** |
| attacking.width_m | 44.73 | 44.84 | **44.79** |
| defending.anchor_dist_m.defender | 17.33 | 19.46 | **18.40** |
| defending.anchor_dist_m.forward | 24.83 | 26.42 | **25.62** |
| defending.anchor_dist_m.goalkeeper | 2.51 | 2.52 | **2.51** |
| defending.anchor_dist_m.midfielder | 16.49 | 17.60 | **17.05** |
| defending.anchor_dist_shape_m.defender | 15.57 | 16.74 | **16.15** |
| defending.anchor_dist_shape_m.forward | 16.18 | 18.75 | **17.46** |
| defending.anchor_dist_shape_m.midfielder | 8.65 | 9.64 | **9.14** |
| defending.bbox_area_m2 | 1560.8 | 1399.9 | **1480.4** |
| defending.bbox_depth_m | 38.38 | 35.35 | **36.86** |
| defending.bbox_width_m | 38.85 | 37.49 | **38.17** |
| defending.length_m | 38.38 | 35.35 | **36.86** |
| defending.line_x_std_m | 5.46 | 5.00 | **5.23** |
| defending.line_x_variance_m2 | 54.57 | 48.28 | **51.43** |
| defending.nearest_mate_mean_m | 11.27 | 10.43 | **10.85** |
| defending.nearest_mate_p10_m | 6.14 | 5.55 | **5.84** |
| defending.pct_of_open_play | 51.40 | 48.60 | **50** |
| defending.pct_outfield_behind_ball | 70.28 | 73.54 | **71.91** |
| defending.stretch_m | 17.27 | 16.29 | **16.78** |
| defending.swarm2_pct | 0.11 | 0.42 | **0.27** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 38.85 | 37.49 | **38.17** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 16 | 18.33 | **17.17** |
| counterpress_pct | 47.63 | 48.45 | **48.04** |
| forward_recovery_speed_mps_0_5s | 7.18 | 7.07 | **7.12** |
| forward_sprint_share_0_5s | 67.98 | 65.32 | **66.65** |
| forward_sprint_share_0_5s_7mps | 60.66 | 59.47 | **60.06** |
| forwards_staying_high_mean | 1.24 | 1.51 | **1.38** |
| in_shape_at_turnover_pct | 46.41 | 56.75 | **51.58** |
| mid_recovery_speed_mps_0_5s | 6.40 | 6.50 | **6.45** |
| mid_sprint_share_0_5s | 58.71 | 59.44 | **59.08** |
| mid_sprint_share_0_5s_7mps | 49.99 | 49.66 | **49.83** |
| outfield_stamina_end_permille | 927 | 928.3 | **927.7** |
| pct_outfield_behind_ball_at_3s | 74.28 | 74.73 | **74.50** |
| pct_outfield_behind_ball_at_6s | 77.40 | 78.75 | **78.08** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 4.42 | 9.33 | **6.87** |
| time_to_shape_s | 1.27 | 1.14 | **1.20** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 17.88 | 19.43 | **18.65** |
| time_to_shape_static_s | 0.92 | 0.86 | **0.89** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 16.40 | 18.53 | **17.47** |
| cluster_pct | 2.98 | 2.90 | **2.94** |
| depth_m | 41.84 | 40.32 | **41.08** |
| forward_options_mean | 0.66 | 0.59 | **0.62** |
| nearest_option_dist_m | 13.26 | 12.90 | **13.08** |
| open_options_mean | 2.88 | 3.22 | **3.05** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 62.98 | 65.04 | **64.01** |
| passes_completed_tracked | 107.3 | 95.33 | **101.3** |
| release_pass_completed_pct | 66.67 | 25 | **45.83** |
| releases_per_10min | 1 | 1 | **1** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1 | 0.33 | **0.67** |
| ticks_with_le1_option_pct | 33.17 | 27.26 | **30.22** |
| width_m | 44.20 | 45.50 | **44.85** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.98 | 10.85 | **10.92** |
| accel_gt10_pct | 40.62 | 40.19 | **40.40** |
| accel_mean_mps2 | 10.97 | 10.84 | **10.90** |
| class_time_pct.0 | 5.84 | 6.11 | **5.97** |
| class_time_pct.1 | 2.98 | 2.88 | **2.93** |
| class_time_pct.2 | 67.12 | 68.65 | **67.89** |
| class_time_pct.3 | 24.07 | 22.36 | **23.21** |
| dspeed_max_mps_per_tick | 6.69 | 6.38 | **6.53** |
| heading_change_p95_deg_per_tick_gt3mps | 4.02 | 4.02 | **4.02** |
| heading_change_pct.0_10 | 98.58 | 98.59 | **98.59** |
| heading_change_pct.10_45 | 1.41 | 1.40 | **1.40** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.11 | 5.37 | **5.74** |
| lateral_accel_mean_mps2 | 6.78 | 6.77 | **6.78** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 92.83 | 82.89 | **87.86** |
| side_flips_by_class.0_share_pct | 35.63 | 35.12 | **35.37** |
| side_flips_by_class.1_per_player_min | 24.42 | 25.85 | **25.14** |
| side_flips_by_class.1_share_pct | 4.79 | 5.13 | **4.96** |
| side_flips_by_class.2_per_player_min | 10.23 | 9.77 | **10.00** |
| side_flips_by_class.2_share_pct | 45.15 | 46.42 | **45.79** |
| side_flips_by_class.3_per_player_min | 9.11 | 8.62 | **8.87** |
| side_flips_by_class.3_share_pct | 14.43 | 13.33 | **13.88** |
| side_flips_cause.desired_per_player_min | 5.33 | 5.00 | **5.16** |
| side_flips_cause.filter_per_player_min | 8.56 | 7.97 | **8.26** |
| side_flips_cause.limiter_per_player_min | 0.61 | 0.85 | **0.73** |
| side_flips_cause.sampler_per_player_min | 0.71 | 0.62 | **0.67** |
| side_flips_per_player_min | 15.20 | 14.44 | **14.82** |
| side_flips_schmitt_per_player_min | 33.53 | 32.91 | **33.22** |
| side_flips_speed_ge3_per_player_min | 17.23 | 16.19 | **16.71** |
| side_flips_speed_lt3_per_player_min | 8.98 | 8.76 | **8.87** |
| speed_oscillation_pct | 3.65 | 3.62 | **3.63** |
| turn_rate_mean_deg_per_s | 87.02 | 86.08 | **86.55** |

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
| correction_vel_corrected_p50_mps | 0.36 | 0.36 | **0.36** |
| correction_vel_corrected_p99_mps | 8.91 | 11.67 | **10.29** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 10.02 | 13.24 | **11.63** |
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
| cruise_over72_pct | 39.07 | 40.17 | **39.62** |
| dual_chaser_pct_of_loose | 14.87 | 15.97 | **15.42** |
| dual_chaser_ticks_per_min | 346.6 | 371.3 | **358.9** |
| engagers3_pct_of_carrier_ticks | 0 | 0.13 | **0.06** |
| engagers3_ticks_per_min | 0 | 0.70 | **0.35** |
| mark_steal_per_defender_min | 0.11 | 0.20 | **0.16** |
| max_simultaneous_chasers | 3.67 | 4.33 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 21.33 | 21.67 | **21.50** |
| headers_clear | 1 | 1 | **1** |
| headers_pass | 18.67 | 19 | **18.83** |
| headers_shot | 1.67 | 1.67 | **1.67** |
| jumps_gk | 2 | 2.67 | **2.33** |
| jumps_outfield | 43.67 | 43.67 | **43.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.33 | 36.86 | 31-46 |
| width_m | 44.79 | 38.17 | 35-48 |
| stretch_m | 19.29 (outside) | 16.78 (outside) | 7-16 |
| nearest_mate_mean_m | 12.10 | 10.85 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.03 | 5.84 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 amateur vs semi_pro (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `29be2e85d54575ba` | |
| 2 | `c144318f202fb474` | |
| 3 | `80ac1a9b420dfe83` | |

Match meta (mean over seeds): goals_total = 2, open_play_minutes = 10, open_play_pct_of_ticks = 96.41, shots_total = 17.33, ticks_simulated = 37348.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 0.67 | **0.67** |
| goals | 0.33 | 1.67 | **1** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 81.50 | 79.15 | **80.32** |
| possession_pct | 49.48 | 50.52 | **50** |
| shots | 4 | 13.33 | **8.67** |
| shots_on_target | 0.67 | 5.67 | **3.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 4 | 13.33 | **8.67** |
| goals_per_shot | 0.07 | 0.09 | **0.08** |
| mean_distance_m | 13.69 | 12.30 | **13.00** |
| outside_box_pct | 11.11 | 3.81 | **7.46** |
| penalties | 0 | 0 | **0** |
| per_10min | 4 | 13.33 | **8.67** |
| sot_pct | 17.78 | 37.06 | **27.42** |
| xg | 0.52 | 2.67 | **1.59** |
| xg_per_10min | 0.52 | 2.67 | **1.59** |
| xg_per_shot | 0.13 | 0.18 | **0.15** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 134.7 | 133.7 | **134.2** |
| clearances_per_10min | 6.33 | 3.33 | **4.83** |
| completion.ground_pct | 84.91 | 91.44 | **88.17** |
| completion.lofted_pct | 39.74 | 43.76 | **41.75** |
| completion.switch_pct | NaN | 50 | **50** |
| completion.through_pct | 81.61 | 86.69 | **84.15** |
| completion_pct | 77.20 | 76.83 | **77.01** |
| forward_share_pct | 71.86 | 62.00 | **66.93** |
| ground_share_pct | 64.77 | 39.58 | **52.17** |
| intercepted_pct | 20.00 | 16.69 | **18.35** |
| lofted_share_pct | 15.69 | 27.03 | **21.36** |
| mean_length_m | 15.42 | 16.00 | **15.71** |
| restart_passes_per_10min | 9.33 | 9 | **9.17** |
| switch_share_pct | 0 | 0.72 | **0.36** |
| through_share_pct | 19.54 | 33.39 | **26.46** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 24.67 | 22 | **23.33** |
| interceptions_per_10min | 22.33 | 26.67 | **24.50** |
| tackle_attempts_per_10min | 4.33 | 10.33 | **7.33** |
| tackle_success_pct | 73.02 | 32.48 | **52.75** |
| tackles_won_per_10min | 3.33 | 3.33 | **3.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.41 | 0.43 | **0.42** |
| closing_down_median_s | 0.06 | 0.09 | **0.08** |
| closing_down_unpressed_pct | 51.16 | 55.26 | **53.21** |
| pressure_share_pct | 31.30 | 31.84 | **31.57** |
| receptions_per_10min | 140.3 | 145 | **142.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 9.70 | **4.85** |
| goals_within_10s_per_10min | 0 | 1 | **0.50** |
| high_turnovers_won_per_10min | 3 | 10 | **6.50** |
| shot_pct_of_high_turnovers | 23.33 | 39.16 | **31.25** |
| shots_within_10s_per_10min | 0.67 | 4.67 | **2.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.33 | **0.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 0.67 | **0.67** |
| fouls.challenge_per_10min | 0.33 | 0.67 | **0.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 0.67 | **0.67** |
| fouls_per_yellow | 1 | NaN | **1** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.67 | 0 | **0.33** |
| yellow_cards_per_10min | 0.67 | 0 | **0.33** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 8.67 | 9 | **8.83** |
| controlled_player_episodes_per_10min | 90 | 93.33 | **91.67** |
| episodes_per_10min | 131.7 | 131.7 | **131.7** |
| initiated_per_10min | 66.33 | 65.33 | **65.83** |
| off_ball_episodes_per_10min | 114 | 114 | **114** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 45.24 | 75 | **60.12** |
| catches | 2.33 | 0.67 | **1.50** |
| claims_non_save | 0.67 | 0.67 | **0.67** |
| dive.count | 5.33 | 1.33 | **3.33** |
| dive.down_max_ticks | 47 | 27.33 | **37.17** |
| dive.down_mean_ticks | 28.79 | 23 | **25.89** |
| dive.duration_max_ticks | 72.33 | 30 | **51.17** |
| dive.duration_mean_ticks | 42.81 | 30 | **36.40** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 0 | 16.67 | **8.33** |
| dive.live_ball_down.airborne_ticks_per_10min | 82.33 | 7.33 | **44.83** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 89.33 | 8.67 | **49** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 11 | 0 | **5.50** |
| dive.live_ball_down_ticks | 100.3 | 8.67 | **54.50** |
| dive.live_ball_down_ticks_per_10min | 100.3 | 8.67 | **54.50** |
| dive.per_10min | 5.33 | 1.33 | **3.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 83.53 | 66 | **74.77** |
| excursion_mean_s | 0.73 | 1.04 | **0.88** |
| excursions_gt1s_per_10min | 1.67 | 1.33 | **1.50** |
| gathers | 3 | 1.33 | **2.17** |
| goals_conceded | 1.67 | 0.33 | **1** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 0.33 | **0.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.31 | 0.66 | **1.48** |
| hands.hold_mean_s | 2.03 | 0.98 | **1.51** |
| hands.holds | 2.33 | 0.67 | **1.50** |
| line_dist_at_conceded_shot_mean_m | 1.24 | 2.39 | **1.81** |
| line_dist_max_m | 7.77 | 7.43 | **7.60** |
| line_dist_mean_m | 4.25 | 4.64 | **4.44** |
| parries | 2.33 | 0.33 | **1.33** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.80 | 0.61 | **0.70** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 6.33 | 3.67 | **5** |
| rush_per_10min | 6.33 | 3.67 | **5** |
| saves | 5.33 | 1 | **3.17** |
| tips_over | 0.67 | 0 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.39 | 22.38 | **19.88** |
| attacking.anchor_dist_m.forward | 26.60 | 22.97 | **24.78** |
| attacking.anchor_dist_m.goalkeeper | 2.16 | 2.26 | **2.21** |
| attacking.anchor_dist_m.midfielder | 19.39 | 18.81 | **19.10** |
| attacking.anchor_dist_shape_m.defender | 15.19 | 14.89 | **15.04** |
| attacking.anchor_dist_shape_m.forward | 19.44 | 17.54 | **18.49** |
| attacking.anchor_dist_shape_m.midfielder | 12.92 | 11.31 | **12.12** |
| attacking.bbox_area_m2 | 1860.4 | 1945.2 | **1902.8** |
| attacking.bbox_depth_m | 41.34 | 41.35 | **41.35** |
| attacking.bbox_width_m | 43.66 | 45.81 | **44.73** |
| attacking.length_m | 41.34 | 41.35 | **41.35** |
| attacking.nearest_mate_mean_m | 11.89 | 12.12 | **12.01** |
| attacking.nearest_mate_p10_m | 5.69 | 5.92 | **5.80** |
| attacking.pct_of_open_play | 51.61 | 48.39 | **50** |
| attacking.stretch_m | 19.02 | 19.68 | **19.35** |
| attacking.width_m | 43.66 | 45.81 | **44.73** |
| defending.anchor_dist_m.defender | 16.97 | 20.73 | **18.85** |
| defending.anchor_dist_m.forward | 31.45 | 23.50 | **27.48** |
| defending.anchor_dist_m.goalkeeper | 2.57 | 2.49 | **2.53** |
| defending.anchor_dist_m.midfielder | 20.51 | 17.84 | **19.17** |
| defending.anchor_dist_shape_m.defender | 16.49 | 15.78 | **16.13** |
| defending.anchor_dist_shape_m.forward | 21.49 | 18.23 | **19.86** |
| defending.anchor_dist_shape_m.midfielder | 12.12 | 10.92 | **11.52** |
| defending.bbox_area_m2 | 1364.3 | 1524.7 | **1444.5** |
| defending.bbox_depth_m | 35.30 | 37.60 | **36.45** |
| defending.bbox_width_m | 37.06 | 38.44 | **37.75** |
| defending.length_m | 35.30 | 37.60 | **36.45** |
| defending.line_x_std_m | 5.04 | 5.38 | **5.21** |
| defending.line_x_variance_m2 | 47.72 | 56.74 | **52.23** |
| defending.nearest_mate_mean_m | 10.22 | 11.05 | **10.64** |
| defending.nearest_mate_p10_m | 5.44 | 6.01 | **5.73** |
| defending.pct_of_open_play | 48.39 | 51.61 | **50** |
| defending.pct_outfield_behind_ball | 67.01 | 77.56 | **72.28** |
| defending.stretch_m | 16.09 | 16.98 | **16.53** |
| defending.swarm2_pct | 0.37 | 0.47 | **0.42** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.06 | 38.44 | **37.75** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 23 | 13.33 | **18.17** |
| counterpress_pct | 31.80 | 37.74 | **34.77** |
| forward_recovery_speed_mps_0_5s | 7.16 | 7.30 | **7.23** |
| forward_sprint_share_0_5s | 67.65 | 70.79 | **69.22** |
| forward_sprint_share_0_5s_7mps | 59.92 | 64.26 | **62.09** |
| forwards_staying_high_mean | 1.77 | 0.79 | **1.28** |
| in_shape_at_turnover_pct | 41.76 | 57.94 | **49.85** |
| mid_recovery_speed_mps_0_5s | 6.48 | 6.33 | **6.41** |
| mid_sprint_share_0_5s | 59.71 | 55.95 | **57.83** |
| mid_sprint_share_0_5s_7mps | 49.78 | 47.46 | **48.62** |
| outfield_stamina_end_permille | 933.9 | 934.9 | **934.4** |
| pct_outfield_behind_ball_at_3s | 70.56 | 78.73 | **74.65** |
| pct_outfield_behind_ball_at_6s | 72.37 | 88.85 | **80.61** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 7.43 | 7.50 | **7.46** |
| time_to_shape_s | 1.18 | 1.16 | **1.17** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 22.39 | 14.05 | **18.22** |
| time_to_shape_static_s | 0.72 | 0.84 | **0.78** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 17.35 | 18.36 | **17.86** |
| cluster_pct | 4.05 | 4.60 | **4.32** |
| depth_m | 42.06 | 40.31 | **41.18** |
| forward_options_mean | 0.82 | 0.45 | **0.63** |
| nearest_option_dist_m | 12.72 | 13.68 | **13.20** |
| open_options_mean | 3.12 | 2.96 | **3.04** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 68.50 | 64.87 | **66.68** |
| passes_completed_tracked | 104.7 | 100.3 | **102.5** |
| release_pass_completed_pct | 0 | 22.22 | **11.11** |
| releases_per_10min | 2.33 | 2.33 | **2.33** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.67 | 0.67 | **0.67** |
| ticks_with_le1_option_pct | 30.60 | 32.20 | **31.40** |
| width_m | 44.32 | 45.54 | **44.93** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.07 | 10.75 | **10.91** |
| accel_gt10_pct | 41.15 | 39.73 | **40.44** |
| accel_mean_mps2 | 11.07 | 10.75 | **10.91** |
| class_time_pct.0 | 6.17 | 5.63 | **5.90** |
| class_time_pct.1 | 2.88 | 3.17 | **3.02** |
| class_time_pct.2 | 68.51 | 66.67 | **67.59** |
| class_time_pct.3 | 22.44 | 24.53 | **23.49** |
| dspeed_max_mps_per_tick | 6.65 | 6.74 | **6.69** |
| heading_change_p95_deg_per_tick_gt3mps | 4.09 | 4.10 | **4.10** |
| heading_change_pct.0_10 | 98.57 | 98.56 | **98.56** |
| heading_change_pct.10_45 | 1.43 | 1.43 | **1.43** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0 | **0.00** |
| heading_sign_flips_per_player_min | 5.73 | 5.79 | **5.76** |
| lateral_accel_mean_mps2 | 6.85 | 6.79 | **6.82** |
| reversals_per_player_min | 0.01 | 0 | **0.00** |
| side_flips_by_class.0_per_player_min | 79.47 | 100.6 | **90.05** |
| side_flips_by_class.0_share_pct | 32.54 | 37.65 | **35.10** |
| side_flips_by_class.1_per_player_min | 26.51 | 26.43 | **26.47** |
| side_flips_by_class.1_share_pct | 5.07 | 5.59 | **5.33** |
| side_flips_by_class.2_per_player_min | 10.63 | 9.63 | **10.13** |
| side_flips_by_class.2_share_pct | 48.37 | 42.69 | **45.53** |
| side_flips_by_class.3_per_player_min | 9.41 | 8.63 | **9.02** |
| side_flips_by_class.3_share_pct | 14.02 | 14.07 | **14.04** |
| side_flips_cause.desired_per_player_min | 5.19 | 5.49 | **5.34** |
| side_flips_cause.filter_per_player_min | 8.45 | 8.06 | **8.26** |
| side_flips_cause.limiter_per_player_min | 0.74 | 0.80 | **0.77** |
| side_flips_cause.sampler_per_player_min | 0.68 | 0.69 | **0.68** |
| side_flips_per_player_min | 15.06 | 15.04 | **15.05** |
| side_flips_schmitt_per_player_min | 34.04 | 33.37 | **33.71** |
| side_flips_speed_ge3_per_player_min | 17.05 | 17.28 | **17.17** |
| side_flips_speed_lt3_per_player_min | 8.77 | 8.38 | **8.58** |
| speed_oscillation_pct | 3.62 | 3.53 | **3.58** |
| turn_rate_mean_deg_per_s | 87.94 | 87.55 | **87.74** |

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
| correction_vel_corrected_p50_mps | 0.34 | 0.38 | **0.36** |
| correction_vel_corrected_p99_mps | 12.08 | 7.74 | **9.91** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 12.95 | 9.84 | **11.40** |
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
| cruise_over72_pct | 38.91 | 39.31 | **39.11** |
| dual_chaser_pct_of_loose | 19.61 | 11.69 | **15.65** |
| dual_chaser_ticks_per_min | 447.3 | 266.8 | **357.0** |
| engagers3_pct_of_carrier_ticks | 0.13 | 0 | **0.07** |
| engagers3_ticks_per_min | 0.90 | 0 | **0.45** |
| mark_steal_per_defender_min | 0.27 | 0.13 | **0.20** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 15.33 | 23.33 | **19.33** |
| headers_clear | 2.33 | 0 | **1.17** |
| headers_pass | 12.33 | 17.67 | **15** |
| headers_shot | 0.67 | 5.67 | **3.17** |
| jumps_gk | 5 | 1 | **3** |
| jumps_outfield | 37.33 | 41.67 | **39.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.35 | 36.45 | 31-46 |
| width_m | 44.73 | 37.75 | 35-48 |
| stretch_m | 19.35 (outside) | 16.53 (outside) | 7-16 |
| nearest_mate_mean_m | 12.01 | 10.64 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.80 | 5.73 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 professional vs semi_pro (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `2c2519f065819ff4` | |
| 2 | `e36549993524fe19` | |
| 3 | `6bb05d04da951530` | |

Match meta (mean over seeds): goals_total = 3.33, open_play_minutes = 10.01, open_play_pct_of_ticks = 96.02, shots_total = 16.33, ticks_simulated = 37521.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.67 | 0.33 | **1** |
| goals | 2 | 1.33 | **1.67** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 82.73 | 81.35 | **82.04** |
| possession_pct | 47.01 | 52.99 | **50** |
| shots | 5.33 | 11 | **8.17** |
| shots_on_target | 3.67 | 4.67 | **4.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5.33 | 11 | **8.17** |
| goals_per_shot | 0.38 | 0.11 | **0.25** |
| mean_distance_m | 10.55 | 11.97 | **11.26** |
| outside_box_pct | 4.76 | 3.70 | **4.23** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 5.33 | 10.99 | **8.16** |
| sot_pct | 66.90 | 43.02 | **54.96** |
| xg | 1.06 | 2.18 | **1.62** |
| xg_per_10min | 1.06 | 2.18 | **1.62** |
| xg_per_shot | 0.21 | 0.19 | **0.20** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 162.6 | 153.9 | **158.2** |
| clearances_per_10min | 8.66 | 4.66 | **6.66** |
| completion.ground_pct | 94.14 | 91.38 | **92.76** |
| completion.lofted_pct | 36.35 | 33.33 | **34.84** |
| completion.switch_pct | NaN | 0 | **0** |
| completion.through_pct | 91.48 | 86.87 | **89.18** |
| completion_pct | 79.75 | 77.60 | **78.68** |
| forward_share_pct | 67.50 | 64.32 | **65.91** |
| ground_share_pct | 41.21 | 37.96 | **39.59** |
| intercepted_pct | 18.02 | 19.58 | **18.80** |
| lofted_share_pct | 22.94 | 20.43 | **21.69** |
| mean_length_m | 15.83 | 15.61 | **15.72** |
| restart_passes_per_10min | 5.66 | 6.66 | **6.16** |
| switch_share_pct | 0 | 0.62 | **0.31** |
| through_share_pct | 35.85 | 41.61 | **38.73** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 24.32 | 23.65 | **23.99** |
| interceptions_per_10min | 29.98 | 29.32 | **29.65** |
| tackle_attempts_per_10min | 16.33 | 16.65 | **16.49** |
| tackle_success_pct | 46.78 | 52.38 | **49.58** |
| tackles_won_per_10min | 7.33 | 8.66 | **8.00** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.37 | 0.34 | **0.35** |
| closing_down_median_s | 0.07 | 0.01 | **0.04** |
| closing_down_unpressed_pct | 51.33 | 53.33 | **52.33** |
| pressure_share_pct | 28.47 | 29.26 | **28.87** |
| receptions_per_10min | 168.5 | 178.9 | **173.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 7.33 | 3.70 | **5.51** |
| goals_within_10s_per_10min | 0.67 | 0.33 | **0.50** |
| high_turnovers_won_per_10min | 8.00 | 10.33 | **9.16** |
| shot_pct_of_high_turnovers | 22.99 | 26.21 | **24.60** |
| shots_within_10s_per_10min | 1.67 | 2.67 | **2.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 1 | **0.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.67 | 0.33 | **1** |
| fouls.challenge_per_10min | 1 | 0.33 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.67 | 0 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.67 | 0.33 | **1.00** |
| fouls_per_yellow | 1.50 | NaN | **1.50** |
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
| carrier_episodes_per_10min | 14.32 | 11.99 | **13.16** |
| controlled_player_episodes_per_10min | 88.62 | 90.28 | **89.45** |
| episodes_per_10min | 125.3 | 125.3 | **125.3** |
| initiated_per_10min | 65.62 | 59.64 | **62.63** |
| off_ball_episodes_per_10min | 98.94 | 98.94 | **98.94** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 52.22 | 66.67 | **59.44** |
| catches | 2 | 1.67 | **1.83** |
| claims_non_save | 1.33 | 0 | **0.67** |
| dive.count | 4.33 | 2.67 | **3.50** |
| dive.down_max_ticks | 39.67 | 27 | **33.33** |
| dive.down_mean_ticks | 20.61 | 23.11 | **21.86** |
| dive.duration_max_ticks | 56.67 | 36 | **46.33** |
| dive.duration_mean_ticks | 28.80 | 27.44 | **28.12** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 11.11 | 50 | **30.56** |
| dive.live_ball_down.airborne_ticks_per_10min | 41.96 | 24.98 | **33.47** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 48.29 | 28.97 | **38.63** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 9.00 | 1.33 | **5.16** |
| dive.live_ball_down_ticks | 57.33 | 30.33 | **43.83** |
| dive.live_ball_down_ticks_per_10min | 57.29 | 30.30 | **43.79** |
| dive.per_10min | 4.33 | 2.66 | **3.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 57.49 | 61.39 | **59.44** |
| excursion_mean_s | 0.81 | 0.77 | **0.79** |
| excursions_gt1s_per_10min | 2.00 | 1.33 | **1.67** |
| gathers | 3.33 | 1.67 | **2.50** |
| goals_conceded | 1.33 | 2 | **1.67** |
| goals_conceded_gk_gt3m_off_line | 1 | 1 | **1** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.96 | 0.78 | **1.37** |
| hands.hold_mean_s | 1.08 | 0.93 | **1.00** |
| hands.holds | 3.33 | 1.67 | **2.50** |
| line_dist_at_conceded_shot_mean_m | 3.17 | 3.16 | **3.16** |
| line_dist_max_m | 8.00 | 7.79 | **7.89** |
| line_dist_mean_m | 4.48 | 4.62 | **4.55** |
| parries | 1.67 | 0.33 | **1** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.89 | 0.63 | **0.76** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 6.67 | 4.33 | **5.50** |
| rush_per_10min | 6.66 | 4.33 | **5.50** |
| saves | 4 | 2 | **3** |
| tips_over | 0.33 | 0 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.77 | 19.12 | **18.45** |
| attacking.anchor_dist_m.forward | 22.45 | 23.41 | **22.93** |
| attacking.anchor_dist_m.goalkeeper | 2.22 | 2.23 | **2.23** |
| attacking.anchor_dist_m.midfielder | 16.52 | 17.52 | **17.02** |
| attacking.anchor_dist_shape_m.defender | 14.60 | 12.80 | **13.70** |
| attacking.anchor_dist_shape_m.forward | 15.97 | 18.82 | **17.40** |
| attacking.anchor_dist_shape_m.midfielder | 9.57 | 10.61 | **10.09** |
| attacking.bbox_area_m2 | 1831.7 | 1852.8 | **1842.2** |
| attacking.bbox_depth_m | 40.56 | 39.82 | **40.19** |
| attacking.bbox_width_m | 44.02 | 45.10 | **44.56** |
| attacking.length_m | 40.56 | 39.82 | **40.19** |
| attacking.nearest_mate_mean_m | 12.00 | 11.78 | **11.89** |
| attacking.nearest_mate_p10_m | 6.07 | 5.74 | **5.91** |
| attacking.pct_of_open_play | 49.23 | 50.77 | **50** |
| attacking.stretch_m | 18.91 | 18.90 | **18.91** |
| attacking.width_m | 44.02 | 45.10 | **44.56** |
| defending.anchor_dist_m.defender | 15.77 | 17.45 | **16.61** |
| defending.anchor_dist_m.forward | 26.76 | 26.01 | **26.38** |
| defending.anchor_dist_m.goalkeeper | 2.48 | 2.45 | **2.46** |
| defending.anchor_dist_m.midfielder | 17.90 | 17.27 | **17.59** |
| defending.anchor_dist_shape_m.defender | 15.14 | 14.06 | **14.60** |
| defending.anchor_dist_shape_m.forward | 17.18 | 19.63 | **18.40** |
| defending.anchor_dist_shape_m.midfielder | 9.56 | 9.93 | **9.74** |
| defending.bbox_area_m2 | 1435.5 | 1414.9 | **1425.2** |
| defending.bbox_depth_m | 36.53 | 35.62 | **36.08** |
| defending.bbox_width_m | 37.72 | 37.82 | **37.77** |
| defending.length_m | 36.53 | 35.62 | **36.08** |
| defending.line_x_std_m | 5.14 | 4.93 | **5.04** |
| defending.line_x_variance_m2 | 48.58 | 45.78 | **47.18** |
| defending.nearest_mate_mean_m | 10.61 | 10.34 | **10.48** |
| defending.nearest_mate_p10_m | 5.83 | 5.53 | **5.68** |
| defending.pct_of_open_play | 50.77 | 49.23 | **50** |
| defending.pct_outfield_behind_ball | 68.05 | 73.61 | **70.83** |
| defending.stretch_m | 16.53 | 16.27 | **16.40** |
| defending.swarm2_pct | 0.14 | 0.05 | **0.10** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.72 | 37.82 | **37.77** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 24.99 | 25.99 | **25.49** |
| counterpress_pct | 49.90 | 50.89 | **50.40** |
| forward_recovery_speed_mps_0_5s | 7.08 | 7.18 | **7.13** |
| forward_sprint_share_0_5s | 66.29 | 68.86 | **67.57** |
| forward_sprint_share_0_5s_7mps | 58.68 | 61.97 | **60.32** |
| forwards_staying_high_mean | 1.68 | 1.45 | **1.57** |
| in_shape_at_turnover_pct | 60.41 | 66.78 | **63.60** |
| mid_recovery_speed_mps_0_5s | 6.52 | 6.77 | **6.65** |
| mid_sprint_share_0_5s | 60.49 | 64.36 | **62.42** |
| mid_sprint_share_0_5s_7mps | 51.19 | 55.29 | **53.24** |
| outfield_stamina_end_permille | 913.1 | 907.6 | **910.4** |
| pct_outfield_behind_ball_at_3s | 73.16 | 74.76 | **73.96** |
| pct_outfield_behind_ball_at_6s | 75 | 76.89 | **75.95** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 7.73 | 9.98 | **8.85** |
| time_to_shape_s | 0.89 | 0.77 | **0.83** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 11.92 | 17.91 | **14.92** |
| time_to_shape_static_s | 0.85 | 0.65 | **0.75** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 17.83 | 20.48 | **19.16** |
| cluster_pct | 3.56 | 4.28 | **3.92** |
| depth_m | 39.09 | 38.98 | **39.04** |
| forward_options_mean | 0.56 | 0.44 | **0.50** |
| nearest_option_dist_m | 12.74 | 13.64 | **13.19** |
| open_options_mean | 3.40 | 3.17 | **3.29** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 65.60 | 63.67 | **64.63** |
| passes_completed_tracked | 131 | 118.7 | **124.8** |
| release_pass_completed_pct | 50 | 17.78 | **33.89** |
| releases_per_10min | 3.00 | 3.33 | **3.16** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1 | 1 | **1** |
| ticks_with_le1_option_pct | 26.31 | 26.93 | **26.62** |
| width_m | 43.89 | 44.87 | **44.38** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.25 | 10.95 | **11.10** |
| accel_gt10_pct | 41.97 | 40.77 | **41.37** |
| accel_mean_mps2 | 11.22 | 10.93 | **11.08** |
| class_time_pct.0 | 5.99 | 6.04 | **6.01** |
| class_time_pct.1 | 3.06 | 3.12 | **3.09** |
| class_time_pct.2 | 69.22 | 69.10 | **69.16** |
| class_time_pct.3 | 21.73 | 21.75 | **21.74** |
| dspeed_max_mps_per_tick | 6.48 | 6.37 | **6.43** |
| heading_change_p95_deg_per_tick_gt3mps | 4.06 | 4.06 | **4.06** |
| heading_change_pct.0_10 | 98.58 | 98.65 | **98.61** |
| heading_change_pct.10_45 | 1.41 | 1.35 | **1.38** |
| heading_change_pct.45_90 | 0.01 | 0.00 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0 | **0.00** |
| heading_sign_flips_per_player_min | 6.80 | 6.46 | **6.63** |
| lateral_accel_mean_mps2 | 7.00 | 7.06 | **7.03** |
| reversals_per_player_min | 0.00 | 0 | **0.00** |
| side_flips_by_class.0_per_player_min | 103.1 | 96.42 | **99.75** |
| side_flips_by_class.0_share_pct | 35.29 | 34.95 | **35.12** |
| side_flips_by_class.1_per_player_min | 34.58 | 35.35 | **34.97** |
| side_flips_by_class.1_share_pct | 6.04 | 6.62 | **6.33** |
| side_flips_by_class.2_per_player_min | 11.56 | 11.00 | **11.28** |
| side_flips_by_class.2_share_pct | 45.75 | 45.64 | **45.70** |
| side_flips_by_class.3_per_player_min | 10.41 | 9.79 | **10.10** |
| side_flips_by_class.3_share_pct | 12.91 | 12.79 | **12.85** |
| side_flips_cause.desired_per_player_min | 6.70 | 6.12 | **6.41** |
| side_flips_cause.filter_per_player_min | 9.29 | 9.00 | **9.14** |
| side_flips_cause.limiter_per_player_min | 0.71 | 0.77 | **0.74** |
| side_flips_cause.sampler_per_player_min | 0.79 | 0.78 | **0.78** |
| side_flips_per_player_min | 17.49 | 16.66 | **17.07** |
| side_flips_schmitt_per_player_min | 35.91 | 36.22 | **36.06** |
| side_flips_speed_ge3_per_player_min | 19.65 | 18.63 | **19.14** |
| side_flips_speed_lt3_per_player_min | 9.92 | 9.57 | **9.74** |
| speed_oscillation_pct | 3.60 | 3.59 | **3.60** |
| turn_rate_mean_deg_per_s | 87.58 | 86.79 | **87.18** |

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
| correction_vel_corrected_p50_mps | 0.36 | 0.34 | **0.35** |
| correction_vel_corrected_p99_mps | 11.11 | 11.31 | **11.21** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 12.97 | 12.04 | **12.51** |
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
| cruise_over72_pct | 42.27 | 43.21 | **42.74** |
| dual_chaser_pct_of_loose | 17.25 | 17.51 | **17.38** |
| dual_chaser_ticks_per_min | 377.8 | 383.5 | **380.6** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.22 | 0.13 | **0.17** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 20 | 18.67 | **19.33** |
| headers_clear | 2.33 | 1 | **1.67** |
| headers_pass | 17 | 14.67 | **15.83** |
| headers_shot | 0.67 | 3 | **1.83** |
| jumps_gk | 3.67 | 0.67 | **2.17** |
| jumps_outfield | 44 | 44.33 | **44.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.19 | 36.08 | 31-46 |
| width_m | 44.56 | 37.77 | 35-48 |
| stretch_m | 18.91 (outside) | 16.40 (outside) | 7-16 |
| nearest_mate_mean_m | 11.89 | 10.48 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.91 | 5.68 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 semi_pro vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty semi_pro --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `327ce6b81608dd5f` | |
| 2 | `d07a567884a4567b` | |
| 3 | `a77a320a75734812` | |

Match meta (mean over seeds): goals_total = 2.33, open_play_minutes = 10.01, open_play_pct_of_ticks = 96.96, shots_total = 12, ticks_simulated = 37164.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 0.67 | **0.67** |
| goals | 1 | 1.33 | **1.17** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 81.39 | 79.80 | **80.59** |
| possession_pct | 56.01 | 43.99 | **50.00** |
| shots | 6.67 | 5.33 | **6** |
| shots_on_target | 2.67 | 2.33 | **2.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 6.67 | 5.33 | **6** |
| goals_per_shot | 0.26 | 0.25 | **0.25** |
| mean_distance_m | 11.69 | 12.59 | **12.14** |
| outside_box_pct | 16.67 | 8.33 | **12.50** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 6.66 | 5.33 | **5.99** |
| sot_pct | 46.92 | 44.44 | **45.68** |
| xg | 1.69 | 1.04 | **1.36** |
| xg_per_10min | 1.68 | 1.04 | **1.36** |
| xg_per_shot | 0.22 | 0.20 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 148.6 | 157.5 | **153.0** |
| clearances_per_10min | 3.66 | 7.99 | **5.83** |
| completion.ground_pct | 91.73 | 94.34 | **93.04** |
| completion.lofted_pct | 33.09 | 39.93 | **36.51** |
| completion.switch_pct | 0 | 0 | **0** |
| completion.through_pct | 87.13 | 87.22 | **87.17** |
| completion_pct | 77.21 | 76.72 | **76.97** |
| forward_share_pct | 66.10 | 66.36 | **66.23** |
| ground_share_pct | 40.24 | 34.28 | **37.26** |
| intercepted_pct | 21.42 | 20.29 | **20.85** |
| lofted_share_pct | 21.85 | 27.53 | **24.69** |
| mean_length_m | 15.36 | 15.85 | **15.60** |
| restart_passes_per_10min | 5.66 | 4.66 | **5.16** |
| switch_share_pct | 0.49 | 0.42 | **0.46** |
| through_share_pct | 37.91 | 38.18 | **38.05** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 27.31 | 24.31 | **25.81** |
| interceptions_per_10min | 31.97 | 31.31 | **31.64** |
| tackle_attempts_per_10min | 17.65 | 21.98 | **19.81** |
| tackle_success_pct | 63.69 | 52.92 | **58.31** |
| tackles_won_per_10min | 10.99 | 11.32 | **11.16** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.38 | 0.36 | **0.37** |
| closing_down_median_s | 0.01 | 0.04 | **0.03** |
| closing_down_unpressed_pct | 51.91 | 52.44 | **52.17** |
| pressure_share_pct | 23.92 | 33.94 | **28.93** |
| receptions_per_10min | 173.8 | 167.9 | **170.9** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 2.38 | **1.19** |
| goals_within_10s_per_10min | 0 | 0.33 | **0.17** |
| high_turnovers_won_per_10min | 8.99 | 9.66 | **9.32** |
| shot_pct_of_high_turnovers | 27.78 | 19.16 | **23.47** |
| shots_within_10s_per_10min | 2.33 | 1.67 | **2.00** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0.33 | **0.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 0.67 | **0.67** |
| fouls.challenge_per_10min | 0 | 0.67 | **0.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.66 | 0 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.66 | 0.67 | **0.67** |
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
| carrier_episodes_per_10min | 13.32 | 12.66 | **12.99** |
| controlled_player_episodes_per_10min | 90.60 | 92.93 | **91.76** |
| episodes_per_10min | 130.9 | 130.9 | **130.9** |
| initiated_per_10min | 73.60 | 57.29 | **65.45** |
| off_ball_episodes_per_10min | 104.9 | 104.9 | **104.9** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 83.33 | 20 | **51.67** |
| catches | 1 | 0.67 | **0.83** |
| claims_non_save | 0.67 | 1 | **0.83** |
| dive.count | 2.67 | 1.67 | **2.17** |
| dive.down_max_ticks | 40.33 | 18 | **29.17** |
| dive.down_mean_ticks | 31.86 | 18.08 | **24.97** |
| dive.duration_max_ticks | 57.33 | 19.33 | **38.33** |
| dive.duration_mean_ticks | 43.53 | 22.25 | **32.89** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 16.67 | 11.11 | **13.89** |
| dive.live_ball_down.airborne_ticks_per_10min | 22.66 | 14.32 | **18.49** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 25.33 | 18.99 | **22.16** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 0 | 0.67 | **0.33** |
| dive.live_ball_down_ticks | 25.33 | 19.67 | **22.50** |
| dive.live_ball_down_ticks_per_10min | 25.33 | 19.65 | **22.49** |
| dive.per_10min | 2.67 | 1.66 | **2.17** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 86.53 | 51.58 | **69.06** |
| excursion_mean_s | 1.12 | 1.19 | **1.16** |
| excursions_gt1s_per_10min | 1.67 | 3.33 | **2.50** |
| gathers | 1.67 | 1.67 | **1.67** |
| goals_conceded | 1.33 | 1 | **1.17** |
| goals_conceded_gk_gt3m_off_line | 1.33 | 0.67 | **1** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.96 | 0.50 | **1.23** |
| hands.hold_mean_s | 1.73 | 0.72 | **1.22** |
| hands.holds | 1.33 | 1 | **1.17** |
| line_dist_at_conceded_shot_mean_m | 4.23 | 4.40 | **4.31** |
| line_dist_max_m | 7.51 | 8.92 | **8.22** |
| line_dist_mean_m | 4.60 | 4.59 | **4.59** |
| parries | 0 | 1.67 | **0.83** |
| parry_central_rest_pct | NaN | 0 | **0** |
| pct_outside_6yd | 0.48 | 1.20 | **0.84** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 2.33 | 6.33 | **4.33** |
| rush_per_10min | 2.33 | 6.32 | **4.33** |
| saves | 1.33 | 2.33 | **1.83** |
| tips_over | 0.33 | 0 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.85 | 18.36 | **18.61** |
| attacking.anchor_dist_m.forward | 23.48 | 22.45 | **22.97** |
| attacking.anchor_dist_m.goalkeeper | 2.23 | 2.25 | **2.24** |
| attacking.anchor_dist_m.midfielder | 16.42 | 15.44 | **15.93** |
| attacking.anchor_dist_shape_m.defender | 15.27 | 14.16 | **14.71** |
| attacking.anchor_dist_shape_m.forward | 18.08 | 17.56 | **17.82** |
| attacking.anchor_dist_shape_m.midfielder | 10.43 | 9.11 | **9.77** |
| attacking.bbox_area_m2 | 1817.8 | 1844.1 | **1830.9** |
| attacking.bbox_depth_m | 40.67 | 39.77 | **40.22** |
| attacking.bbox_width_m | 43.61 | 44.98 | **44.30** |
| attacking.length_m | 40.67 | 39.77 | **40.22** |
| attacking.nearest_mate_mean_m | 11.77 | 11.96 | **11.87** |
| attacking.nearest_mate_p10_m | 6.01 | 5.82 | **5.91** |
| attacking.pct_of_open_play | 52.00 | 48.00 | **50** |
| attacking.stretch_m | 18.84 | 18.84 | **18.84** |
| attacking.width_m | 43.61 | 44.98 | **44.30** |
| defending.anchor_dist_m.defender | 16.67 | 17.55 | **17.11** |
| defending.anchor_dist_m.forward | 25.60 | 25.00 | **25.30** |
| defending.anchor_dist_m.goalkeeper | 2.46 | 2.49 | **2.47** |
| defending.anchor_dist_m.midfielder | 16.81 | 16.44 | **16.63** |
| defending.anchor_dist_shape_m.defender | 15.29 | 15.12 | **15.20** |
| defending.anchor_dist_shape_m.forward | 18.57 | 18.06 | **18.32** |
| defending.anchor_dist_shape_m.midfielder | 10.06 | 9.41 | **9.74** |
| defending.bbox_area_m2 | 1423.6 | 1457.3 | **1440.4** |
| defending.bbox_depth_m | 36.83 | 36.37 | **36.60** |
| defending.bbox_width_m | 37.19 | 38.12 | **37.65** |
| defending.length_m | 36.83 | 36.37 | **36.60** |
| defending.line_x_std_m | 4.83 | 5.21 | **5.02** |
| defending.line_x_variance_m2 | 44.62 | 48.65 | **46.64** |
| defending.nearest_mate_mean_m | 10.58 | 10.67 | **10.62** |
| defending.nearest_mate_p10_m | 6.34 | 5.69 | **6.02** |
| defending.pct_of_open_play | 48.00 | 52.00 | **50** |
| defending.pct_outfield_behind_ball | 75.20 | 69.45 | **72.33** |
| defending.stretch_m | 16.63 | 16.56 | **16.59** |
| defending.swarm2_pct | 0.18 | 0.45 | **0.31** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.19 | 38.12 | **37.65** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 29.97 | 26.64 | **28.31** |
| counterpress_pct | 54.90 | 66.17 | **60.53** |
| forward_recovery_speed_mps_0_5s | 7.15 | 7.06 | **7.10** |
| forward_sprint_share_0_5s | 67.32 | 66.44 | **66.88** |
| forward_sprint_share_0_5s_7mps | 59.43 | 58.35 | **58.89** |
| forwards_staying_high_mean | 1.36 | 1.50 | **1.43** |
| in_shape_at_turnover_pct | 62.59 | 57.11 | **59.85** |
| mid_recovery_speed_mps_0_5s | 6.68 | 6.35 | **6.52** |
| mid_sprint_share_0_5s | 63.29 | 56.69 | **59.99** |
| mid_sprint_share_0_5s_7mps | 54.83 | 46.16 | **50.49** |
| outfield_stamina_end_permille | 906.7 | 898.5 | **902.6** |
| pct_outfield_behind_ball_at_3s | 79.00 | 73.78 | **76.39** |
| pct_outfield_behind_ball_at_6s | 79.67 | 72.74 | **76.20** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 3.82 | 20.36 | **12.09** |
| time_to_shape_s | 0.68 | 1.03 | **0.85** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 11.81 | 25.22 | **18.51** |
| time_to_shape_static_s | 0.50 | 0.85 | **0.67** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.56 | 17.03 | **19.30** |
| cluster_pct | 2.97 | 7.66 | **5.32** |
| depth_m | 40.35 | 37.65 | **39.00** |
| forward_options_mean | 0.47 | 0.61 | **0.54** |
| nearest_option_dist_m | 13.80 | 13.05 | **13.43** |
| open_options_mean | 3.00 | 3.71 | **3.36** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 66.82 | 60.14 | **63.48** |
| passes_completed_tracked | 115.7 | 123 | **119.3** |
| release_pass_completed_pct | 33.33 | 16.67 | **25** |
| releases_per_10min | 3.33 | 2.33 | **2.83** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.33 | 0.67 | **0.50** |
| ticks_with_le1_option_pct | 32.29 | 20.59 | **26.44** |
| width_m | 43.46 | 44.55 | **44.01** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.88 | 11.04 | **10.96** |
| accel_gt10_pct | 40.29 | 41.04 | **40.66** |
| accel_mean_mps2 | 10.85 | 11.02 | **10.93** |
| class_time_pct.0 | 6.29 | 5.83 | **6.06** |
| class_time_pct.1 | 2.85 | 3.20 | **3.03** |
| class_time_pct.2 | 68.75 | 70.00 | **69.38** |
| class_time_pct.3 | 22.11 | 20.97 | **21.54** |
| dspeed_max_mps_per_tick | 6.86 | 6.59 | **6.72** |
| heading_change_p95_deg_per_tick_gt3mps | 4.01 | 4.06 | **4.04** |
| heading_change_pct.0_10 | 98.67 | 98.59 | **98.63** |
| heading_change_pct.10_45 | 1.32 | 1.40 | **1.36** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.48 | 6.51 | **6.49** |
| lateral_accel_mean_mps2 | 6.94 | 6.92 | **6.93** |
| reversals_per_player_min | 0.00 | 0.01 | **0.00** |
| side_flips_by_class.0_per_player_min | 89.62 | 107.6 | **98.62** |
| side_flips_by_class.0_share_pct | 35.10 | 37.19 | **36.14** |
| side_flips_by_class.1_per_player_min | 31.61 | 31.72 | **31.67** |
| side_flips_by_class.1_share_pct | 5.64 | 6.05 | **5.85** |
| side_flips_by_class.2_per_player_min | 10.50 | 10.64 | **10.57** |
| side_flips_by_class.2_share_pct | 45.20 | 44.17 | **44.69** |
| side_flips_by_class.3_per_player_min | 10.12 | 10.13 | **10.13** |
| side_flips_by_class.3_share_pct | 14.06 | 12.59 | **13.33** |
| side_flips_cause.desired_per_player_min | 5.72 | 6.50 | **6.11** |
| side_flips_cause.filter_per_player_min | 8.63 | 8.75 | **8.69** |
| side_flips_cause.limiter_per_player_min | 0.85 | 0.71 | **0.78** |
| side_flips_cause.sampler_per_player_min | 0.78 | 0.87 | **0.83** |
| side_flips_per_player_min | 15.97 | 16.84 | **16.40** |
| side_flips_schmitt_per_player_min | 35.63 | 35.56 | **35.60** |
| side_flips_speed_ge3_per_player_min | 17.48 | 18.44 | **17.96** |
| side_flips_speed_lt3_per_player_min | 10.47 | 10.68 | **10.57** |
| speed_oscillation_pct | 3.41 | 3.64 | **3.52** |
| turn_rate_mean_deg_per_s | 85.34 | 85.89 | **85.62** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.00 | 0.00 | **0.00** |
| any.depth_mean_m | 0.00 | 0.00 | **0.00** |
| any.events_per_min | 0.03 | 0.03 | **0.03** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0 | 0 | **0** |
| any.ticks_per_min | 0.10 | 0.10 | **0.10** |
| correction_vel_corrected_p50_mps | 0.35 | 0.36 | **0.35** |
| correction_vel_corrected_p99_mps | 12.38 | 12.34 | **12.36** |
| correction_vel_corrected_pct | 0.05 | 0.06 | **0.05** |
| correction_vel_max_mps | 12.87 | 13.12 | **12.99** |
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
| opponent.ticks_per_min | 0.10 | 0.10 | **0.10** |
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
| depth.max_cm | 0.33 | 0.33 | **0.33** |
| depth.mean_cm | 0.86 | 0.86 | **0.86** |
| depth.onset_closing_speed_mean_mps | 5.82 | 5.82 | **5.82** |
| depth.onset_closing_speed_shallow_mean_mps | 5.82 | 5.82 | **5.82** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 42.73 | 43.37 | **43.05** |
| dual_chaser_pct_of_loose | 16.11 | 17.19 | **16.65** |
| dual_chaser_ticks_per_min | 353.4 | 376.3 | **364.9** |
| engagers3_pct_of_carrier_ticks | 0.04 | 0.04 | **0.04** |
| engagers3_ticks_per_min | 0.20 | 0.33 | **0.27** |
| mark_steal_per_defender_min | 0.05 | 0.09 | **0.07** |
| max_simultaneous_chasers | 3.33 | 3.67 | **3.50** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 20.33 | 25.33 | **22.83** |
| headers_clear | 1 | 0.67 | **0.83** |
| headers_pass | 18.67 | 23 | **20.83** |
| headers_shot | 0.67 | 1.67 | **1.17** |
| jumps_gk | 2 | 3 | **2.50** |
| jumps_outfield | 51.33 | 52.67 | **52** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.22 | 36.60 | 31-46 |
| width_m | 44.30 | 37.65 | 35-48 |
| stretch_m | 18.84 (outside) | 16.59 (outside) | 7-16 |
| nearest_mate_mean_m | 11.87 | 10.62 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.91 | 6.02 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 world_class vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `ff036d28e43fbfac` | |
| 2 | `a207e36d50480fee` | |
| 3 | `f9fd6a7a84001fb2` | |

Match meta (mean over seeds): goals_total = 3, open_play_minutes = 10.01, open_play_pct_of_ticks = 95.84, shots_total = 11, ticks_simulated = 37603.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 1.33 | **1.17** |
| goals | 2.33 | 0.67 | **1.50** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 78.89 | 81.00 | **79.94** |
| possession_pct | 52.85 | 47.15 | **50** |
| shots | 7 | 4 | **5.50** |
| shots_on_target | 3.33 | 2 | **2.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 7 | 4 | **5.50** |
| goals_per_shot | 0.37 | 0.13 | **0.25** |
| mean_distance_m | 13.26 | 14.62 | **13.94** |
| outside_box_pct | 3.03 | 6.67 | **4.85** |
| penalties | 0 | 0 | **0** |
| per_10min | 6.99 | 4.00 | **5.49** |
| sot_pct | 48.74 | 40 | **44.37** |
| xg | 1.07 | 0.52 | **0.79** |
| xg_per_10min | 1.07 | 0.51 | **0.79** |
| xg_per_shot | 0.15 | 0.13 | **0.14** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 171.8 | 166.2 | **169.0** |
| clearances_per_10min | 4.66 | 6.33 | **5.49** |
| completion.ground_pct | 89.34 | 91.62 | **90.48** |
| completion.lofted_pct | 38.27 | 37.86 | **38.07** |
| completion.switch_pct | 100 | NaN | **100** |
| completion.through_pct | 92.07 | 93.45 | **92.76** |
| completion_pct | 76.59 | 77.18 | **76.88** |
| forward_share_pct | 58.59 | 61.95 | **60.27** |
| ground_share_pct | 43.08 | 35.47 | **39.27** |
| intercepted_pct | 19.23 | 18.82 | **19.02** |
| lofted_share_pct | 26.47 | 28.06 | **27.27** |
| mean_length_m | 15.78 | 15.74 | **15.76** |
| restart_passes_per_10min | 7.99 | 9.32 | **8.66** |
| switch_share_pct | 0.19 | 0 | **0.10** |
| through_share_pct | 30.45 | 36.47 | **33.46** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 27.31 | 27.98 | **27.64** |
| interceptions_per_10min | 31.31 | 32.97 | **32.14** |
| tackle_attempts_per_10min | 20.31 | 16.99 | **18.65** |
| tackle_success_pct | 70.04 | 53.33 | **61.69** |
| tackles_won_per_10min | 13.65 | 8.99 | **11.32** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.29 | 0.32 | **0.31** |
| closing_down_median_s | 0.01 | 0 | **0.00** |
| closing_down_unpressed_pct | 49.88 | 55.09 | **52.48** |
| pressure_share_pct | 25.81 | 30.08 | **27.95** |
| receptions_per_10min | 183.8 | 186.2 | **185.0** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 10.68 | 0 | **5.34** |
| goals_within_10s_per_10min | 1 | 0 | **0.50** |
| high_turnovers_won_per_10min | 10.32 | 8.99 | **9.66** |
| shot_pct_of_high_turnovers | 21.58 | 12.50 | **17.04** |
| shots_within_10s_per_10min | 2.33 | 1.00 | **1.66** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 1 | **1** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 1.33 | **1.17** |
| fouls.challenge_per_10min | 0.67 | 0.33 | **0.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 1.00 | **0.67** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.00 | 1.33 | **1.16** |
| fouls_per_yellow | 1.50 | 1.50 | **1.50** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.67 | 0.67 | **0.67** |
| yellow_cards_per_10min | 0.67 | 0.66 | **0.67** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 9.33 | 16.64 | **12.99** |
| controlled_player_episodes_per_10min | 98.89 | 98.89 | **98.89** |
| episodes_per_10min | 141.8 | 141.8 | **141.8** |
| initiated_per_10min | 73.59 | 68.25 | **70.92** |
| off_ball_episodes_per_10min | 115.9 | 115.9 | **115.9** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 50 | 58.33 | **54.17** |
| catches | 1 | 1.33 | **1.17** |
| claims_non_save | 0.67 | 0 | **0.33** |
| dive.count | 2 | 5 | **3.50** |
| dive.down_max_ticks | 39 | 50.67 | **44.83** |
| dive.down_mean_ticks | 31.28 | 30.25 | **30.76** |
| dive.duration_max_ticks | 68 | 85.67 | **76.83** |
| dive.duration_mean_ticks | 53.39 | 46.65 | **50.02** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 1 | 0.67 | **0.83** |
| dive.in_goal_scored_pct | 27.78 | 32.41 | **30.09** |
| dive.live_ball_down.airborne_ticks_per_10min | 18.97 | 63.90 | **41.43** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 20.64 | 76.53 | **48.59** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 0 | 9 | **4.50** |
| dive.live_ball_down_ticks | 20.67 | 85.67 | **53.17** |
| dive.live_ball_down_ticks_per_10min | 20.64 | 85.53 | **53.09** |
| dive.per_10min | 2.00 | 4.99 | **3.49** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 101.4 | 86.69 | **94.04** |
| excursion_mean_s | 0.58 | 1.04 | **0.81** |
| excursions_gt1s_per_10min | 0.33 | 0.67 | **0.50** |
| gathers | 1.67 | 1.33 | **1.50** |
| goals_conceded | 0.67 | 2.33 | **1.50** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 1 | **0.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.89 | 1.87 | **1.88** |
| hands.hold_mean_s | 1.95 | 2.48 | **2.21** |
| hands.holds | 1.33 | 1.33 | **1.33** |
| line_dist_at_conceded_shot_mean_m | 2.93 | 2.86 | **2.90** |
| line_dist_max_m | 6.96 | 7.43 | **7.19** |
| line_dist_mean_m | 4.58 | 4.49 | **4.53** |
| parries | 0.33 | 0.33 | **0.33** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.35 | 0.44 | **0.40** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 3.33 | 2.67 | **3** |
| rush_per_10min | 3.33 | 2.66 | **3.00** |
| saves | 1.67 | 2.33 | **2** |
| tips_over | 0.33 | 0.67 | **0.50** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 20.12 | 18.41 | **19.27** |
| attacking.anchor_dist_m.forward | 22.65 | 25.45 | **24.05** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.23 | **2.23** |
| attacking.anchor_dist_m.midfielder | 17.19 | 17.52 | **17.36** |
| attacking.anchor_dist_shape_m.defender | 15.88 | 14.66 | **15.27** |
| attacking.anchor_dist_shape_m.forward | 17.74 | 21.05 | **19.39** |
| attacking.anchor_dist_shape_m.midfielder | 11.15 | 12.08 | **11.62** |
| attacking.bbox_area_m2 | 1845.2 | 1820.0 | **1832.6** |
| attacking.bbox_depth_m | 40.86 | 39.10 | **39.98** |
| attacking.bbox_width_m | 44.20 | 45.16 | **44.68** |
| attacking.length_m | 40.86 | 39.10 | **39.98** |
| attacking.nearest_mate_mean_m | 11.86 | 11.76 | **11.81** |
| attacking.nearest_mate_p10_m | 5.98 | 5.53 | **5.75** |
| attacking.pct_of_open_play | 52.10 | 47.90 | **50** |
| attacking.stretch_m | 19.08 | 18.91 | **18.99** |
| attacking.width_m | 44.20 | 45.16 | **44.68** |
| defending.anchor_dist_m.defender | 17.91 | 17.61 | **17.76** |
| defending.anchor_dist_m.forward | 25.07 | 28.25 | **26.66** |
| defending.anchor_dist_m.goalkeeper | 2.49 | 2.48 | **2.49** |
| defending.anchor_dist_m.midfielder | 16.90 | 18.36 | **17.63** |
| defending.anchor_dist_shape_m.defender | 16.61 | 15.80 | **16.21** |
| defending.anchor_dist_shape_m.forward | 18.65 | 21.69 | **20.17** |
| defending.anchor_dist_shape_m.midfielder | 10.98 | 11.73 | **11.35** |
| defending.bbox_area_m2 | 1425.9 | 1382.3 | **1404.1** |
| defending.bbox_depth_m | 36.66 | 35.16 | **35.91** |
| defending.bbox_width_m | 37.44 | 37.68 | **37.56** |
| defending.length_m | 36.66 | 35.16 | **35.91** |
| defending.line_x_std_m | 5.31 | 4.96 | **5.13** |
| defending.line_x_variance_m2 | 53.20 | 43.68 | **48.44** |
| defending.nearest_mate_mean_m | 10.40 | 10.19 | **10.30** |
| defending.nearest_mate_p10_m | 5.69 | 5.43 | **5.56** |
| defending.pct_of_open_play | 47.90 | 52.10 | **50** |
| defending.pct_outfield_behind_ball | 73.68 | 68.43 | **71.05** |
| defending.stretch_m | 16.55 | 16.14 | **16.34** |
| defending.swarm2_pct | 1.93 | 0.32 | **1.12** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.44 | 37.68 | **37.56** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 28.97 | 28.97 | **28.97** |
| counterpress_pct | 59.93 | 55.72 | **57.83** |
| forward_recovery_speed_mps_0_5s | 7.21 | 7.24 | **7.22** |
| forward_sprint_share_0_5s | 68.49 | 68.64 | **68.56** |
| forward_sprint_share_0_5s_7mps | 60.78 | 62.00 | **61.39** |
| forwards_staying_high_mean | 1.69 | 1.61 | **1.65** |
| in_shape_at_turnover_pct | 62.29 | 61.04 | **61.67** |
| mid_recovery_speed_mps_0_5s | 6.53 | 6.68 | **6.61** |
| mid_sprint_share_0_5s | 60.58 | 62.76 | **61.67** |
| mid_sprint_share_0_5s_7mps | 51.68 | 53.38 | **52.53** |
| outfield_stamina_end_permille | 906.2 | 896 | **901.1** |
| pct_outfield_behind_ball_at_3s | 77.98 | 72.89 | **75.44** |
| pct_outfield_behind_ball_at_6s | 76.39 | 72.67 | **74.53** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 15.60 | 14.76 | **15.18** |
| time_to_shape_s | 0.74 | 0.82 | **0.78** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 26.04 | 27.13 | **26.59** |
| time_to_shape_static_s | 0.78 | 0.59 | **0.68** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 17.56 | 15.54 | **16.55** |
| cluster_pct | 6.25 | 5.08 | **5.67** |
| depth_m | 39.33 | 37.61 | **38.47** |
| forward_options_mean | 0.48 | 0.64 | **0.56** |
| nearest_option_dist_m | 12.76 | 12.85 | **12.81** |
| open_options_mean | 3.19 | 3.56 | **3.38** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 67.47 | 59.86 | **63.67** |
| passes_completed_tracked | 132.7 | 129.3 | **131** |
| release_pass_completed_pct | 47.22 | 72.22 | **59.72** |
| releases_per_10min | 3.00 | 2.66 | **2.83** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1.00 | 1.33 | **1.17** |
| ticks_with_le1_option_pct | 27.46 | 22.71 | **25.09** |
| width_m | 43.37 | 44.99 | **44.18** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.24 | 11.28 | **11.26** |
| accel_gt10_pct | 42.21 | 42.15 | **42.18** |
| accel_mean_mps2 | 11.21 | 11.24 | **11.23** |
| class_time_pct.0 | 6.46 | 6.27 | **6.36** |
| class_time_pct.1 | 3.02 | 2.96 | **2.99** |
| class_time_pct.2 | 68.07 | 70.80 | **69.43** |
| class_time_pct.3 | 22.46 | 19.97 | **21.21** |
| dspeed_max_mps_per_tick | 6.39 | 6.68 | **6.54** |
| heading_change_p95_deg_per_tick_gt3mps | 4.08 | 4.05 | **4.06** |
| heading_change_pct.0_10 | 98.59 | 98.62 | **98.61** |
| heading_change_pct.10_45 | 1.40 | 1.37 | **1.39** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.97 | 6.99 | **6.98** |
| lateral_accel_mean_mps2 | 7.13 | 7.08 | **7.10** |
| reversals_per_player_min | 0.00 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 98.04 | 100.3 | **99.18** |
| side_flips_by_class.0_share_pct | 35.23 | 35.25 | **35.24** |
| side_flips_by_class.1_per_player_min | 33.54 | 37.59 | **35.57** |
| side_flips_by_class.1_share_pct | 5.65 | 6.23 | **5.94** |
| side_flips_by_class.2_per_player_min | 12.15 | 11.68 | **11.92** |
| side_flips_by_class.2_share_pct | 46.00 | 46.36 | **46.18** |
| side_flips_by_class.3_per_player_min | 10.50 | 10.86 | **10.68** |
| side_flips_by_class.3_share_pct | 13.12 | 12.16 | **12.64** |
| side_flips_cause.desired_per_player_min | 6.63 | 6.62 | **6.62** |
| side_flips_cause.filter_per_player_min | 9.75 | 9.50 | **9.63** |
| side_flips_cause.limiter_per_player_min | 0.79 | 0.88 | **0.84** |
| side_flips_cause.sampler_per_player_min | 0.81 | 0.84 | **0.82** |
| side_flips_per_player_min | 17.98 | 17.84 | **17.91** |
| side_flips_schmitt_per_player_min | 37.46 | 37.31 | **37.38** |
| side_flips_speed_ge3_per_player_min | 19.73 | 19.26 | **19.49** |
| side_flips_speed_lt3_per_player_min | 11.29 | 12.25 | **11.77** |
| speed_oscillation_pct | 3.60 | 3.73 | **3.67** |
| turn_rate_mean_deg_per_s | 87.55 | 86.10 | **86.83** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.15 | 0.15 | **0.15** |
| any.depth_mean_m | 0.07 | 0.07 | **0.07** |
| any.events_per_min | 0.23 | 0.23 | **0.23** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.20 | 0.20 | **0.20** |
| any.ticks_per_min | 0.37 | 0.37 | **0.37** |
| correction_vel_corrected_p50_mps | 0.31 | 0.32 | **0.31** |
| correction_vel_corrected_p99_mps | 12.11 | 12.38 | **12.24** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 12.57 | 13.28 | **12.93** |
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
| opponent.ticks_per_min | 0.13 | 0.13 | **0.13** |
| teammate.depth_max_m | 0 | 0.15 | **0.07** |
| teammate.depth_mean_m | 0 | 0.08 | **0.04** |
| teammate.events_per_min | 0 | 0.20 | **0.10** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.20 | **0.10** |
| teammate.ticks_per_min | 0 | 0.23 | **0.12** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 4 | 4 | **4** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 14.67 | 14.67 | **14.67** |
| depth.mean_cm | 9.96 | 9.96 | **9.96** |
| depth.onset_closing_speed_mean_mps | 6.32 | 6.32 | **6.32** |
| depth.onset_closing_speed_shallow_mean_mps | 6.32 | 6.32 | **6.32** |
| depth.restart_onset_episodes_per_10min | 2.00 | 2.00 | **2.00** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1.00 | 1.00 | **1.00** |
| depth.ticks_gt5cm_per_10min | 2.00 | 2.00 | **2.00** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 43.52 | 44.99 | **44.26** |
| dual_chaser_pct_of_loose | 16.06 | 17.60 | **16.83** |
| dual_chaser_ticks_per_min | 381.3 | 417.9 | **399.6** |
| engagers3_pct_of_carrier_ticks | 0.21 | 0.02 | **0.11** |
| engagers3_ticks_per_min | 1.16 | 0.10 | **0.63** |
| mark_steal_per_defender_min | 0.10 | 0.17 | **0.13** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 25 | 26 | **25.50** |
| headers_clear | 0.67 | 0.67 | **0.67** |
| headers_pass | 21.33 | 23.33 | **22.33** |
| headers_shot | 3 | 2 | **2.50** |
| jumps_gk | 1.67 | 3.33 | **2.50** |
| jumps_outfield | 58.67 | 63 | **60.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.98 | 35.91 | 31-46 |
| width_m | 44.68 | 37.56 | 35-48 |
| stretch_m | 18.99 (outside) | 16.34 (outside) | 7-16 |
| nearest_mate_mean_m | 11.81 | 10.30 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.75 | 5.56 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 professional vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `bd06108a1e676633` | |
| 2 | `f6bc9aee3b0fa0d8` | |
| 3 | `ece3f15b45f00115` | |

Match meta (mean over seeds): goals_total = 2, open_play_minutes = 10, open_play_pct_of_ticks = 97.33, shots_total = 10.67, ticks_simulated = 36996.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 0.67 | **0.67** |
| goals | 0.67 | 1.33 | **1** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 80.56 | 80.25 | **80.40** |
| possession_pct | 50.92 | 49.08 | **50** |
| shots | 3.67 | 7 | **5.33** |
| shots_on_target | 1.33 | 3.67 | **2.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 3.67 | 7 | **5.33** |
| goals_per_shot | 0.17 | 0.16 | **0.16** |
| mean_distance_m | 14.63 | 15.16 | **14.89** |
| outside_box_pct | 11.11 | 14.14 | **12.63** |
| penalties | 0 | 0 | **0** |
| per_10min | 3.67 | 7 | **5.33** |
| sot_pct | 36.11 | 40.26 | **38.19** |
| xg | 0.47 | 1.07 | **0.77** |
| xg_per_10min | 0.47 | 1.07 | **0.77** |
| xg_per_shot | 0.13 | 0.14 | **0.13** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 152.7 | 181.3 | **167** |
| clearances_per_10min | 5.33 | 5.67 | **5.50** |
| completion.ground_pct | 91.94 | 88.83 | **90.38** |
| completion.lofted_pct | 24.11 | 39.59 | **31.85** |
| completion.switch_pct | 100 | 44.44 | **72.22** |
| completion.through_pct | 90.60 | 94.36 | **92.48** |
| completion_pct | 74.80 | 77.67 | **76.23** |
| forward_share_pct | 62.10 | 55.79 | **58.94** |
| ground_share_pct | 35.11 | 42.20 | **38.65** |
| intercepted_pct | 22.37 | 19.39 | **20.88** |
| lofted_share_pct | 24.58 | 26.27 | **25.42** |
| mean_length_m | 16.01 | 15.78 | **15.89** |
| restart_passes_per_10min | 6.33 | 3.67 | **5** |
| switch_share_pct | 0.20 | 0.94 | **0.57** |
| through_share_pct | 40.31 | 31.53 | **35.92** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 28 | 24.33 | **26.17** |
| interceptions_per_10min | 35 | 34 | **34.50** |
| tackle_attempts_per_10min | 18 | 25.33 | **21.67** |
| tackle_success_pct | 54.56 | 65.01 | **59.78** |
| tackles_won_per_10min | 9.67 | 16.33 | **13** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.40 | 0.36 | **0.38** |
| closing_down_median_s | 0.02 | 0.07 | **0.05** |
| closing_down_unpressed_pct | 52.52 | 46.00 | **49.26** |
| pressure_share_pct | 24.52 | 30.05 | **27.28** |
| receptions_per_10min | 196.3 | 170 | **183.2** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 4.17 | 2.22 | **3.19** |
| goals_within_10s_per_10min | 0.67 | 0.33 | **0.50** |
| high_turnovers_won_per_10min | 11 | 12 | **11.50** |
| shot_pct_of_high_turnovers | 15.60 | 22.73 | **19.16** |
| shots_within_10s_per_10min | 1.67 | 3 | **2.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0.33 | **0.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 0.67 | **0.67** |
| fouls.challenge_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 0.67 | **0.67** |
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
| carrier_episodes_per_10min | 21.67 | 13 | **17.33** |
| controlled_player_episodes_per_10min | 105 | 98 | **101.5** |
| episodes_per_10min | 149.3 | 149.3 | **149.3** |
| initiated_per_10min | 66.67 | 82.67 | **74.67** |
| off_ball_episodes_per_10min | 114.7 | 114.7 | **114.7** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 50 | 50 | **50** |
| catches | 1 | 0.67 | **0.83** |
| claims_non_save | 0.33 | 0 | **0.17** |
| dive.count | 4.33 | 2 | **3.17** |
| dive.down_max_ticks | 40.67 | 36.33 | **38.50** |
| dive.down_mean_ticks | 33.46 | 20.78 | **27.12** |
| dive.duration_max_ticks | 64 | 56 | **60** |
| dive.duration_mean_ticks | 45.11 | 37.33 | **41.22** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.67 | 0.33 | **0.50** |
| dive.in_goal_scored_pct | 10.83 | 11.11 | **10.97** |
| dive.live_ball_down.airborne_ticks_per_10min | 38.33 | 27.33 | **32.83** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 39.67 | 33.33 | **36.50** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 2.33 | 1 | **1.67** |
| dive.live_ball_down_ticks | 42 | 34.33 | **38.17** |
| dive.live_ball_down_ticks_per_10min | 42 | 34.33 | **38.17** |
| dive.per_10min | 4.33 | 2 | **3.17** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 90.99 | 69.56 | **80.27** |
| excursion_mean_s | 0.56 | 1.01 | **0.78** |
| excursions_gt1s_per_10min | 0.33 | 1 | **0.67** |
| gathers | 1.33 | 0.67 | **1** |
| goals_conceded | 1.33 | 0.67 | **1** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 0.33 | **0.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.72 | 1.46 | **1.59** |
| hands.hold_mean_s | 2.36 | 2.19 | **2.27** |
| hands.holds | 1.33 | 0.67 | **1** |
| line_dist_at_conceded_shot_mean_m | 2.40 | 1.53 | **1.97** |
| line_dist_max_m | 7.08 | 7.65 | **7.37** |
| line_dist_mean_m | 4.53 | 4.61 | **4.57** |
| parries | 1 | 0.67 | **0.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.32 | 0.54 | **0.43** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 3.33 | 3.33 | **3.33** |
| rush_per_10min | 3.33 | 3.33 | **3.33** |
| saves | 2 | 1.67 | **1.83** |
| tips_over | 0 | 0.33 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.44 | 19.50 | **18.47** |
| attacking.anchor_dist_m.forward | 24.60 | 23.71 | **24.15** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.25 | **2.25** |
| attacking.anchor_dist_m.midfielder | 17.07 | 15.85 | **16.46** |
| attacking.anchor_dist_shape_m.defender | 14.02 | 14.13 | **14.08** |
| attacking.anchor_dist_shape_m.forward | 19.29 | 18.59 | **18.94** |
| attacking.anchor_dist_shape_m.midfielder | 11.05 | 9.06 | **10.06** |
| attacking.bbox_area_m2 | 1752.3 | 1892.8 | **1822.6** |
| attacking.bbox_depth_m | 39.37 | 40.06 | **39.71** |
| attacking.bbox_width_m | 43.42 | 45.88 | **44.65** |
| attacking.length_m | 39.37 | 40.06 | **39.71** |
| attacking.nearest_mate_mean_m | 11.66 | 12.08 | **11.87** |
| attacking.nearest_mate_p10_m | 5.98 | 5.97 | **5.97** |
| attacking.pct_of_open_play | 48.20 | 51.80 | **50** |
| attacking.stretch_m | 18.57 | 19.18 | **18.87** |
| attacking.width_m | 43.42 | 45.88 | **44.65** |
| defending.anchor_dist_m.defender | 16.38 | 17.50 | **16.94** |
| defending.anchor_dist_m.forward | 28.73 | 26.00 | **27.36** |
| defending.anchor_dist_m.goalkeeper | 2.47 | 2.47 | **2.47** |
| defending.anchor_dist_m.midfielder | 18.02 | 16.05 | **17.04** |
| defending.anchor_dist_shape_m.defender | 15.35 | 15.07 | **15.21** |
| defending.anchor_dist_shape_m.forward | 20.88 | 19.16 | **20.02** |
| defending.anchor_dist_shape_m.midfielder | 10.84 | 9.12 | **9.98** |
| defending.bbox_area_m2 | 1367.3 | 1465.3 | **1416.3** |
| defending.bbox_depth_m | 35.61 | 36.20 | **35.90** |
| defending.bbox_width_m | 37.04 | 38.52 | **37.78** |
| defending.length_m | 35.61 | 36.20 | **35.90** |
| defending.line_x_std_m | 4.78 | 5.41 | **5.09** |
| defending.line_x_variance_m2 | 43.70 | 50.78 | **47.24** |
| defending.nearest_mate_mean_m | 10.29 | 10.58 | **10.43** |
| defending.nearest_mate_p10_m | 5.72 | 5.37 | **5.54** |
| defending.pct_of_open_play | 51.80 | 48.20 | **50** |
| defending.pct_outfield_behind_ball | 72.63 | 69.42 | **71.02** |
| defending.stretch_m | 16.16 | 16.59 | **16.37** |
| defending.swarm2_pct | 0.13 | 2.41 | **1.27** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.04 | 38.52 | **37.78** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 30.67 | 27 | **28.83** |
| counterpress_pct | 55.64 | 70.24 | **62.94** |
| forward_recovery_speed_mps_0_5s | 7.05 | 7.23 | **7.14** |
| forward_sprint_share_0_5s | 65.96 | 68.73 | **67.35** |
| forward_sprint_share_0_5s_7mps | 58.05 | 62.29 | **60.17** |
| forwards_staying_high_mean | 1.26 | 1.41 | **1.34** |
| in_shape_at_turnover_pct | 59.97 | 50.27 | **55.12** |
| mid_recovery_speed_mps_0_5s | 6.61 | 6.51 | **6.56** |
| mid_sprint_share_0_5s | 61.84 | 59.42 | **60.63** |
| mid_sprint_share_0_5s_7mps | 52.74 | 49.08 | **50.91** |
| outfield_stamina_end_permille | 903.6 | 896.2 | **899.9** |
| pct_outfield_behind_ball_at_3s | 75.69 | 74.78 | **75.24** |
| pct_outfield_behind_ball_at_6s | 81.15 | 77.62 | **79.38** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 4.52 | 19.08 | **11.80** |
| time_to_shape_s | 0.91 | 1.11 | **1.01** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 14.16 | 23.90 | **19.03** |
| time_to_shape_static_s | 0.74 | 1.05 | **0.90** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 17.35 | 17.11 | **17.23** |
| cluster_pct | 4.15 | 6.16 | **5.16** |
| depth_m | 38.60 | 37.91 | **38.26** |
| forward_options_mean | 0.52 | 0.57 | **0.55** |
| nearest_option_dist_m | 13.05 | 13.19 | **13.12** |
| open_options_mean | 3.40 | 3.54 | **3.47** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 64.11 | 67.95 | **66.03** |
| passes_completed_tracked | 115.3 | 142 | **128.7** |
| release_pass_completed_pct | 44.44 | 33.33 | **38.89** |
| releases_per_10min | 3.67 | 4 | **3.83** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.67 | 0.33 | **0.50** |
| ticks_with_le1_option_pct | 26.77 | 22.55 | **24.66** |
| width_m | 42.90 | 45.42 | **44.16** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.32 | 11.23 | **11.27** |
| accel_gt10_pct | 42.44 | 41.93 | **42.18** |
| accel_mean_mps2 | 11.28 | 11.20 | **11.24** |
| class_time_pct.0 | 6.25 | 6.43 | **6.34** |
| class_time_pct.1 | 2.99 | 3.04 | **3.01** |
| class_time_pct.2 | 70.26 | 69.17 | **69.71** |
| class_time_pct.3 | 20.50 | 21.37 | **20.93** |
| dspeed_max_mps_per_tick | 6.50 | 6.83 | **6.66** |
| heading_change_p95_deg_per_tick_gt3mps | 4.07 | 4.08 | **4.08** |
| heading_change_pct.0_10 | 98.58 | 98.59 | **98.58** |
| heading_change_pct.10_45 | 1.41 | 1.40 | **1.41** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.91 | 6.84 | **6.87** |
| lateral_accel_mean_mps2 | 7.20 | 7.06 | **7.13** |
| reversals_per_player_min | 0.01 | 0.00 | **0.01** |
| side_flips_by_class.0_per_player_min | 104.2 | 101.9 | **103.0** |
| side_flips_by_class.0_share_pct | 35.97 | 36.99 | **36.48** |
| side_flips_by_class.1_per_player_min | 37.57 | 34.91 | **36.24** |
| side_flips_by_class.1_share_pct | 6.23 | 5.99 | **6.11** |
| side_flips_by_class.2_per_player_min | 11.84 | 11.29 | **11.57** |
| side_flips_by_class.2_share_pct | 46.03 | 44.04 | **45.03** |
| side_flips_by_class.3_per_player_min | 10.38 | 10.79 | **10.58** |
| side_flips_by_class.3_share_pct | 11.77 | 12.98 | **12.38** |
| side_flips_cause.desired_per_player_min | 6.62 | 6.81 | **6.72** |
| side_flips_cause.filter_per_player_min | 9.83 | 9.18 | **9.51** |
| side_flips_cause.limiter_per_player_min | 0.85 | 0.85 | **0.85** |
| side_flips_cause.sampler_per_player_min | 0.79 | 0.89 | **0.84** |
| side_flips_per_player_min | 18.08 | 17.73 | **17.91** |
| side_flips_schmitt_per_player_min | 38.03 | 36.23 | **37.13** |
| side_flips_speed_ge3_per_player_min | 19.83 | 19.39 | **19.61** |
| side_flips_speed_lt3_per_player_min | 11.41 | 11.45 | **11.43** |
| speed_oscillation_pct | 3.59 | 3.75 | **3.67** |
| turn_rate_mean_deg_per_s | 88.13 | 86.49 | **87.31** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.00 | 0.00 | **0.00** |
| any.depth_mean_m | 0.00 | 0.00 | **0.00** |
| any.events_per_min | 0.03 | 0.03 | **0.03** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0 | 0 | **0** |
| any.ticks_per_min | 0.07 | 0.07 | **0.07** |
| correction_vel_corrected_p50_mps | 0.36 | 0.35 | **0.36** |
| correction_vel_corrected_p99_mps | 12.42 | 12.43 | **12.43** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 14.06 | 14.05 | **14.05** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.04 | 0.04 | **0.04** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.03 | 0.03 | **0.03** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.07 | 0.07 | **0.07** |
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
| depth.carrier_episode_mean_ticks | 2 | 2 | **2** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 0.08 | 0.08 | **0.08** |
| depth.mean_cm | 0.23 | 0.23 | **0.23** |
| depth.onset_closing_speed_mean_mps | 5.73 | 5.73 | **5.73** |
| depth.onset_closing_speed_shallow_mean_mps | 5.73 | 5.73 | **5.73** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 43.61 | 44.72 | **44.16** |
| dual_chaser_pct_of_loose | 16.15 | 16.92 | **16.53** |
| dual_chaser_ticks_per_min | 375.9 | 395.5 | **385.7** |
| engagers3_pct_of_carrier_ticks | 0.11 | 0.48 | **0.30** |
| engagers3_ticks_per_min | 0.73 | 3.20 | **1.97** |
| mark_steal_per_defender_min | 0.12 | 0.13 | **0.13** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 26 | 25.33 | **25.67** |
| headers_clear | 1.67 | 1 | **1.33** |
| headers_pass | 22.67 | 21 | **21.83** |
| headers_shot | 1.67 | 3.33 | **2.50** |
| jumps_gk | 2.67 | 2 | **2.33** |
| jumps_outfield | 54.33 | 57 | **55.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.71 | 35.90 | 31-46 |
| width_m | 44.65 | 37.78 | 35-48 |
| stretch_m | 18.87 (outside) | 16.37 (outside) | 7-16 |
| nearest_mate_mean_m | 11.87 | 10.43 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.97 | 5.54 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 legendary vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `43fe9791d3958ca0` | |
| 2 | `d376664e05736b8a` | |
| 3 | `5bea1668f31da515` | |

Match meta (mean over seeds): goals_total = 2, open_play_minutes = 10.00, open_play_pct_of_ticks = 96.97, shots_total = 7.67, ticks_simulated = 37134

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 1.33 | **1.17** |
| goals | 1 | 1 | **1** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 79.60 | 81.35 | **80.48** |
| possession_pct | 51.18 | 48.82 | **50** |
| shots | 4 | 3.67 | **3.83** |
| shots_on_target | 2.33 | 2 | **2.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 4 | 3.67 | **3.83** |
| goals_per_shot | 0.24 | 0.28 | **0.26** |
| mean_distance_m | 9.44 | 14.65 | **12.05** |
| outside_box_pct | 0 | 8.33 | **4.17** |
| penalties | 0 | 0 | **0** |
| per_10min | 4.00 | 3.67 | **3.83** |
| sot_pct | 52.78 | 58.33 | **55.56** |
| xg | 0.99 | 0.45 | **0.72** |
| xg_per_10min | 0.99 | 0.45 | **0.72** |
| xg_per_shot | 0.24 | 0.12 | **0.18** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 184.9 | 179.0 | **181.9** |
| clearances_per_10min | 6.00 | 2.33 | **4.16** |
| completion.ground_pct | 90.94 | 91.44 | **91.19** |
| completion.lofted_pct | 29.66 | 40.36 | **35.01** |
| completion.switch_pct | 66.67 | 22.22 | **44.44** |
| completion.through_pct | 90.93 | 92.70 | **91.81** |
| completion_pct | 76.17 | 78.96 | **77.57** |
| forward_share_pct | 59.67 | 60.52 | **60.09** |
| ground_share_pct | 43.91 | 39.11 | **41.51** |
| intercepted_pct | 20.37 | 17.51 | **18.94** |
| lofted_share_pct | 24.15 | 25.31 | **24.73** |
| mean_length_m | 15.77 | 15.63 | **15.70** |
| restart_passes_per_10min | 7.00 | 6.33 | **6.66** |
| switch_share_pct | 0.54 | 1.12 | **0.83** |
| through_share_pct | 31.94 | 35.57 | **33.76** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 23.66 | 29.33 | **26.49** |
| interceptions_per_10min | 31.33 | 37.66 | **34.49** |
| tackle_attempts_per_10min | 26.66 | 21.33 | **23.99** |
| tackle_success_pct | 76.43 | 50.53 | **63.48** |
| tackles_won_per_10min | 20.33 | 11.00 | **15.66** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.25 | 0.34 | **0.29** |
| closing_down_median_s | 0.03 | 0.02 | **0.03** |
| closing_down_unpressed_pct | 54.82 | 57.14 | **55.98** |
| pressure_share_pct | 28.59 | 22.72 | **25.65** |
| receptions_per_10min | 196.3 | 201.6 | **198.9** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 11.11 | 12.22 | **11.67** |
| goals_within_10s_per_10min | 0.33 | 1 | **0.67** |
| high_turnovers_won_per_10min | 11.00 | 10.33 | **10.66** |
| shot_pct_of_high_turnovers | 17.65 | 27.78 | **22.71** |
| shots_within_10s_per_10min | 1.67 | 2.33 | **2.00** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.33 | 0.33 | **0.83** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 1.33 | **1.17** |
| fouls.challenge_per_10min | 1 | 0.67 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0.67 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1 | 1.33 | **1.17** |
| fouls_per_yellow | 2 | 3 | **2.50** |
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
| carrier_episodes_per_10min | 15.66 | 20.66 | **18.16** |
| controlled_player_episodes_per_10min | 102.3 | 110.0 | **106.1** |
| episodes_per_10min | 149.0 | 149.0 | **149.0** |
| initiated_per_10min | 74.64 | 74.32 | **74.48** |
| off_ball_episodes_per_10min | 112.6 | 112.6 | **112.6** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 100 | 44.44 | **72.22** |
| catches | 1.33 | 0.67 | **1** |
| claims_non_save | 0 | 0.33 | **0.17** |
| dive.count | 2.67 | 2 | **2.33** |
| dive.down_max_ticks | 54 | 26.67 | **40.33** |
| dive.down_mean_ticks | 41.11 | 17.50 | **29.31** |
| dive.duration_max_ticks | 82.33 | 32 | **57.17** |
| dive.duration_mean_ticks | 63.33 | 22.33 | **42.83** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 33.33 | 16.67 | **25** |
| dive.live_ball_down.airborne_ticks_per_10min | 31.33 | 23.99 | **27.66** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 31.33 | 24.66 | **27.99** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 0 | 4.33 | **2.17** |
| dive.live_ball_down_ticks | 31.33 | 29 | **30.17** |
| dive.live_ball_down_ticks_per_10min | 31.33 | 28.99 | **30.16** |
| dive.per_10min | 2.67 | 2.00 | **2.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 126.3 | 47 | **86.67** |
| excursion_mean_s | 0.81 | 0.87 | **0.84** |
| excursions_gt1s_per_10min | 0.33 | 1 | **0.67** |
| gathers | 1.33 | 1 | **1.17** |
| goals_conceded | 1 | 1 | **1** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 0.33 | **0.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.34 | 0.76 | **1.55** |
| hands.hold_mean_s | 2.34 | 0.76 | **1.55** |
| hands.holds | 1.33 | 1 | **1.17** |
| line_dist_at_conceded_shot_mean_m | 2.82 | 2.59 | **2.71** |
| line_dist_max_m | 7.36 | 7.22 | **7.29** |
| line_dist_mean_m | 4.55 | 4.65 | **4.60** |
| parries | 0 | 1 | **0.50** |
| parry_central_rest_pct | NaN | 0 | **0** |
| pct_outside_6yd | 0.39 | 0.40 | **0.40** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 3.67 | 2.33 | **3** |
| rush_per_10min | 3.66 | 2.33 | **3.00** |
| saves | 1.33 | 1.67 | **1.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.28 | 20.37 | **18.82** |
| attacking.anchor_dist_m.forward | 22.41 | 20.84 | **21.63** |
| attacking.anchor_dist_m.goalkeeper | 2.22 | 2.25 | **2.24** |
| attacking.anchor_dist_m.midfielder | 15.21 | 15.20 | **15.21** |
| attacking.anchor_dist_shape_m.defender | 14.95 | 16.31 | **15.63** |
| attacking.anchor_dist_shape_m.forward | 17.51 | 16.57 | **17.04** |
| attacking.anchor_dist_shape_m.midfielder | 9.84 | 9.85 | **9.84** |
| attacking.bbox_area_m2 | 1812.6 | 1788.9 | **1800.8** |
| attacking.bbox_depth_m | 40.17 | 38.73 | **39.45** |
| attacking.bbox_width_m | 44.06 | 44.87 | **44.47** |
| attacking.length_m | 40.17 | 38.73 | **39.45** |
| attacking.nearest_mate_mean_m | 11.87 | 11.69 | **11.78** |
| attacking.nearest_mate_p10_m | 5.78 | 5.74 | **5.76** |
| attacking.pct_of_open_play | 51.18 | 48.82 | **50** |
| attacking.stretch_m | 18.79 | 18.68 | **18.73** |
| attacking.width_m | 44.06 | 44.87 | **44.47** |
| defending.anchor_dist_m.defender | 16.27 | 19.08 | **17.68** |
| defending.anchor_dist_m.forward | 25.16 | 22.41 | **23.78** |
| defending.anchor_dist_m.goalkeeper | 2.56 | 2.48 | **2.52** |
| defending.anchor_dist_m.midfielder | 15.33 | 15.72 | **15.53** |
| defending.anchor_dist_shape_m.defender | 15.66 | 16.80 | **16.23** |
| defending.anchor_dist_shape_m.forward | 18.38 | 17.50 | **17.94** |
| defending.anchor_dist_shape_m.midfielder | 9.50 | 10.00 | **9.75** |
| defending.bbox_area_m2 | 1399.5 | 1389.7 | **1394.6** |
| defending.bbox_depth_m | 35.87 | 35.32 | **35.59** |
| defending.bbox_width_m | 37.52 | 37.69 | **37.61** |
| defending.length_m | 35.87 | 35.32 | **35.59** |
| defending.line_x_std_m | 5.17 | 5.24 | **5.20** |
| defending.line_x_variance_m2 | 48.23 | 49.65 | **48.94** |
| defending.nearest_mate_mean_m | 10.36 | 10.25 | **10.31** |
| defending.nearest_mate_p10_m | 5.43 | 5.71 | **5.57** |
| defending.pct_of_open_play | 48.82 | 51.18 | **50** |
| defending.pct_outfield_behind_ball | 70.88 | 74.14 | **72.51** |
| defending.stretch_m | 16.38 | 16.22 | **16.30** |
| defending.swarm2_pct | 3.70 | 1.26 | **2.48** |
| defending.swarm3_pct | 0 | 0.28 | **0.14** |
| defending.width_m | 37.52 | 37.69 | **37.61** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 28.99 | 32.32 | **30.66** |
| counterpress_pct | 55.32 | 60.16 | **57.74** |
| forward_recovery_speed_mps_0_5s | 7.20 | 6.98 | **7.09** |
| forward_sprint_share_0_5s | 68.72 | 64.77 | **66.74** |
| forward_sprint_share_0_5s_7mps | 61.35 | 57.01 | **59.18** |
| forwards_staying_high_mean | 1.42 | 1.53 | **1.47** |
| in_shape_at_turnover_pct | 57.67 | 66.58 | **62.13** |
| mid_recovery_speed_mps_0_5s | 6.51 | 6.56 | **6.53** |
| mid_sprint_share_0_5s | 60.87 | 60.25 | **60.56** |
| mid_sprint_share_0_5s_7mps | 51.27 | 51.27 | **51.27** |
| outfield_stamina_end_permille | 889.3 | 891.2 | **890.3** |
| pct_outfield_behind_ball_at_3s | 74.27 | 77.60 | **75.93** |
| pct_outfield_behind_ball_at_6s | 78.03 | 77.85 | **77.94** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 17.90 | 9.34 | **13.62** |
| time_to_shape_s | 0.81 | 0.69 | **0.75** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 22.86 | 13.60 | **18.23** |
| time_to_shape_static_s | 0.45 | 0.60 | **0.53** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 15.42 | 15.16 | **15.29** |
| cluster_pct | 5.80 | 4.83 | **5.31** |
| depth_m | 39.44 | 37.18 | **38.31** |
| forward_options_mean | 0.62 | 0.48 | **0.55** |
| nearest_option_dist_m | 12.73 | 12.80 | **12.76** |
| open_options_mean | 3.52 | 3.24 | **3.38** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 70.53 | 69.96 | **70.24** |
| passes_completed_tracked | 143.3 | 139.7 | **141.5** |
| release_pass_completed_pct | 40.08 | 25.40 | **32.74** |
| releases_per_10min | 5.33 | 5.00 | **5.17** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1.00 | 0.67 | **0.83** |
| ticks_with_le1_option_pct | 21.81 | 29.51 | **25.66** |
| width_m | 43.31 | 43.51 | **43.41** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.76 | 11.59 | **11.67** |
| accel_gt10_pct | 44.40 | 43.50 | **43.95** |
| accel_mean_mps2 | 11.73 | 11.55 | **11.64** |
| class_time_pct.0 | 6.60 | 6.27 | **6.43** |
| class_time_pct.1 | 3.28 | 3.19 | **3.24** |
| class_time_pct.2 | 68.97 | 69.85 | **69.41** |
| class_time_pct.3 | 21.15 | 20.69 | **20.92** |
| dspeed_max_mps_per_tick | 6.43 | 6.60 | **6.51** |
| heading_change_p95_deg_per_tick_gt3mps | 4.18 | 4.18 | **4.18** |
| heading_change_pct.0_10 | 98.55 | 98.53 | **98.54** |
| heading_change_pct.10_45 | 1.45 | 1.47 | **1.46** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 7.40 | 7.37 | **7.39** |
| lateral_accel_mean_mps2 | 7.45 | 7.37 | **7.41** |
| reversals_per_player_min | 0.00 | 0.02 | **0.01** |
| side_flips_by_class.0_per_player_min | 98.32 | 105.1 | **101.7** |
| side_flips_by_class.0_share_pct | 33.46 | 34.93 | **34.20** |
| side_flips_by_class.1_per_player_min | 42.18 | 40.68 | **41.43** |
| side_flips_by_class.1_share_pct | 7.09 | 6.88 | **6.98** |
| side_flips_by_class.2_per_player_min | 12.54 | 12.11 | **12.32** |
| side_flips_by_class.2_share_pct | 44.53 | 44.80 | **44.66** |
| side_flips_by_class.3_per_player_min | 13.71 | 12.21 | **12.96** |
| side_flips_by_class.3_share_pct | 14.92 | 13.39 | **14.16** |
| side_flips_cause.desired_per_player_min | 6.97 | 6.85 | **6.91** |
| side_flips_cause.filter_per_player_min | 10.67 | 10.19 | **10.43** |
| side_flips_cause.limiter_per_player_min | 0.85 | 0.86 | **0.86** |
| side_flips_cause.sampler_per_player_min | 0.90 | 0.96 | **0.93** |
| side_flips_per_player_min | 19.40 | 18.87 | **19.13** |
| side_flips_schmitt_per_player_min | 39.97 | 38.72 | **39.34** |
| side_flips_speed_ge3_per_player_min | 21.17 | 20.49 | **20.83** |
| side_flips_speed_lt3_per_player_min | 12.18 | 12.40 | **12.29** |
| speed_oscillation_pct | 3.62 | 3.70 | **3.66** |
| turn_rate_mean_deg_per_s | 90.75 | 89.69 | **90.22** |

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
| correction_vel_corrected_p99_mps | 12.41 | 13.12 | **12.76** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 13.00 | 14.02 | **13.51** |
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
| cruise_over72_pct | 44.55 | 44.78 | **44.67** |
| dual_chaser_pct_of_loose | 18.25 | 14.27 | **16.26** |
| dual_chaser_ticks_per_min | 450.6 | 354.7 | **402.7** |
| engagers3_pct_of_carrier_ticks | 0.08 | 0.50 | **0.29** |
| engagers3_ticks_per_min | 0.50 | 2.87 | **1.68** |
| mark_steal_per_defender_min | 0.19 | 0.10 | **0.15** |
| max_simultaneous_chasers | 4.33 | 4.33 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 20.67 | 27.67 | **24.17** |
| headers_clear | 0.33 | 0.67 | **0.50** |
| headers_pass | 20 | 25 | **22.50** |
| headers_shot | 0.33 | 2 | **1.17** |
| jumps_gk | 2.33 | 1.67 | **2** |
| jumps_outfield | 62 | 56 | **59** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.45 | 35.59 | 31-46 |
| width_m | 44.47 | 37.61 | 35-48 |
| stretch_m | 18.73 (outside) | 16.30 (outside) | 7-16 |
| nearest_mate_mean_m | 11.78 | 10.31 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.76 | 5.57 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 world_class vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `ec28120c69dc43a1` | |
| 2 | `c3aa8c63198b7232` | |
| 3 | `d767431dae178f7f` | |

Match meta (mean over seeds): goals_total = 1.33, open_play_minutes = 10, open_play_pct_of_ticks = 97.52, shots_total = 5, ticks_simulated = 36916.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 1.33 | **1.33** |
| goals | 0 | 1.33 | **0.67** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 80.31 | 83.08 | **81.69** |
| possession_pct | 47.47 | 52.53 | **50** |
| shots | 1.33 | 3.67 | **2.50** |
| shots_on_target | 0.67 | 2 | **1.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 1.33 | 3.67 | **2.50** |
| goals_per_shot | 0 | 0.40 | **0.20** |
| mean_distance_m | 11.30 | 14.10 | **12.70** |
| outside_box_pct | 0 | 15 | **7.50** |
| penalties | 0 | 0 | **0** |
| per_10min | 1.33 | 3.67 | **2.50** |
| sot_pct | 66.67 | 65 | **65.83** |
| xg | 0.30 | 0.53 | **0.41** |
| xg_per_10min | 0.30 | 0.53 | **0.41** |
| xg_per_shot | 0.19 | 0.14 | **0.17** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 156.7 | 169.3 | **163** |
| clearances_per_10min | 2 | 2 | **2** |
| completion.ground_pct | 87.87 | 94.56 | **91.21** |
| completion.lofted_pct | 27.90 | 29.67 | **28.78** |
| completion.switch_pct | 0 | 33.33 | **16.67** |
| completion.through_pct | 93.49 | 95.72 | **94.61** |
| completion_pct | 77.60 | 79.00 | **78.30** |
| forward_share_pct | 62.67 | 59.02 | **60.84** |
| ground_share_pct | 39.74 | 42.92 | **41.33** |
| intercepted_pct | 16.54 | 16.66 | **16.60** |
| lofted_share_pct | 20.91 | 24.50 | **22.71** |
| mean_length_m | 15.92 | 15.54 | **15.73** |
| restart_passes_per_10min | 7.33 | 5.67 | **6.50** |
| switch_share_pct | 0.37 | 0.62 | **0.50** |
| through_share_pct | 39.34 | 32.58 | **35.96** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 19 | 20.33 | **19.67** |
| interceptions_per_10min | 28.33 | 25.33 | **26.83** |
| tackle_attempts_per_10min | 23.67 | 28 | **25.83** |
| tackle_success_pct | 60.36 | 74.76 | **67.56** |
| tackles_won_per_10min | 14.33 | 21 | **17.67** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.31 | 0.21 | **0.26** |
| closing_down_median_s | 0.01 | 0.02 | **0.01** |
| closing_down_unpressed_pct | 56.92 | 52.61 | **54.76** |
| pressure_share_pct | 26.82 | 29.24 | **28.03** |
| receptions_per_10min | 183.3 | 174.3 | **178.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 10.09 | **5.04** |
| goals_within_10s_per_10min | 0 | 0.67 | **0.33** |
| high_turnovers_won_per_10min | 10.67 | 9.67 | **10.17** |
| shot_pct_of_high_turnovers | 2.78 | 21.20 | **11.99** |
| shots_within_10s_per_10min | 0.33 | 1.33 | **0.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 1.33 | **1.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 1.33 | **1.33** |
| fouls.challenge_per_10min | 0.33 | 1 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 1 | 0.33 | **0.67** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 1.33 | **1.33** |
| fouls_per_yellow | 1.33 | 1.50 | **1.42** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 1 | 0.67 | **0.83** |
| yellow_cards_per_10min | 1 | 0.67 | **0.83** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 19 | 18 | **18.50** |
| controlled_player_episodes_per_10min | 98.67 | 98.67 | **98.67** |
| episodes_per_10min | 141.7 | 141.7 | **141.7** |
| initiated_per_10min | 70.67 | 71 | **70.83** |
| off_ball_episodes_per_10min | 104.7 | 104.7 | **104.7** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 66.67 | 50 | **58.33** |
| catches | 0.67 | 0.33 | **0.50** |
| claims_non_save | 0 | 0 | **0** |
| dive.count | 2 | 1 | **1.50** |
| dive.down_max_ticks | 36.67 | 25.67 | **31.17** |
| dive.down_mean_ticks | 27.33 | 31.25 | **29.29** |
| dive.duration_max_ticks | 65.33 | 42.33 | **53.83** |
| dive.duration_mean_ticks | 46.17 | 51 | **48.58** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 33.33 | 0 | **16.67** |
| dive.live_ball_down.airborne_ticks_per_10min | 24.33 | 16.33 | **20.33** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 24.33 | 16.67 | **20.50** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 0 | 0.33 | **0.17** |
| dive.live_ball_down_ticks | 24.33 | 17 | **20.67** |
| dive.live_ball_down_ticks_per_10min | 24.33 | 17 | **20.67** |
| dive.per_10min | 2 | 1 | **1.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 97.17 | 92 | **94.58** |
| excursion_mean_s | 0.83 | 0.71 | **0.77** |
| excursions_gt1s_per_10min | 1 | 0.33 | **0.67** |
| gathers | 0.67 | 0.33 | **0.50** |
| goals_conceded | 1.33 | 0 | **0.67** |
| goals_conceded_gk_gt3m_off_line | 1 | 0 | **0.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.34 | 0.86 | **1.10** |
| hands.hold_mean_s | 2.01 | 2.57 | **2.29** |
| hands.holds | 0.67 | 0.33 | **0.50** |
| line_dist_at_conceded_shot_mean_m | 4.70 | 0 | **2.35** |
| line_dist_max_m | 7.14 | 6.41 | **6.78** |
| line_dist_mean_m | 4.59 | 4.61 | **4.60** |
| parries | 0.33 | 0.33 | **0.33** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.55 | 0.15 | **0.35** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 3.33 | 1 | **2.17** |
| rush_per_10min | 3.33 | 1 | **2.17** |
| saves | 1 | 0.67 | **0.83** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.40 | 19.91 | **19.16** |
| attacking.anchor_dist_m.forward | 22.97 | 21.35 | **22.16** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.25 | **2.24** |
| attacking.anchor_dist_m.midfielder | 17.15 | 16.12 | **16.63** |
| attacking.anchor_dist_shape_m.defender | 13.02 | 15.26 | **14.14** |
| attacking.anchor_dist_shape_m.forward | 17.66 | 17.31 | **17.48** |
| attacking.anchor_dist_shape_m.midfielder | 12.00 | 11.04 | **11.52** |
| attacking.bbox_area_m2 | 1823.3 | 1867.4 | **1845.4** |
| attacking.bbox_depth_m | 40.91 | 39.73 | **40.32** |
| attacking.bbox_width_m | 43.71 | 45.71 | **44.71** |
| attacking.length_m | 40.91 | 39.73 | **40.32** |
| attacking.nearest_mate_mean_m | 12.04 | 11.97 | **12.00** |
| attacking.nearest_mate_p10_m | 6.30 | 5.86 | **6.08** |
| attacking.pct_of_open_play | 55.03 | 44.97 | **50** |
| attacking.stretch_m | 19.31 | 19.15 | **19.23** |
| attacking.width_m | 43.71 | 45.71 | **44.71** |
| defending.anchor_dist_m.defender | 16.00 | 17.74 | **16.87** |
| defending.anchor_dist_m.forward | 25.25 | 29.40 | **27.33** |
| defending.anchor_dist_m.goalkeeper | 2.53 | 2.61 | **2.57** |
| defending.anchor_dist_m.midfielder | 15.96 | 17.87 | **16.92** |
| defending.anchor_dist_shape_m.defender | 15.39 | 16.58 | **15.99** |
| defending.anchor_dist_shape_m.forward | 18.18 | 21.94 | **20.06** |
| defending.anchor_dist_shape_m.midfielder | 9.68 | 11.16 | **10.42** |
| defending.bbox_area_m2 | 1360.9 | 1293.5 | **1327.2** |
| defending.bbox_depth_m | 35.45 | 33.75 | **34.60** |
| defending.bbox_width_m | 37.10 | 36.48 | **36.79** |
| defending.length_m | 35.45 | 33.75 | **34.60** |
| defending.line_x_std_m | 4.90 | 4.40 | **4.65** |
| defending.line_x_variance_m2 | 43.59 | 40.85 | **42.22** |
| defending.nearest_mate_mean_m | 10.27 | 9.93 | **10.10** |
| defending.nearest_mate_p10_m | 5.57 | 5.64 | **5.60** |
| defending.pct_of_open_play | 44.97 | 55.03 | **50** |
| defending.pct_outfield_behind_ball | 71.50 | 75.52 | **73.51** |
| defending.stretch_m | 16.12 | 15.57 | **15.85** |
| defending.swarm2_pct | 2.01 | 3.16 | **2.58** |
| defending.swarm3_pct | 0.18 | 0.11 | **0.15** |
| defending.width_m | 37.10 | 36.48 | **36.79** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 27.67 | 25.67 | **26.67** |
| counterpress_pct | 61.54 | 61.17 | **61.35** |
| forward_recovery_speed_mps_0_5s | 6.95 | 7.18 | **7.06** |
| forward_sprint_share_0_5s | 64.61 | 67.72 | **66.17** |
| forward_sprint_share_0_5s_7mps | 55.43 | 60.11 | **57.77** |
| forwards_staying_high_mean | 1.57 | 1.50 | **1.53** |
| in_shape_at_turnover_pct | 67.94 | 48.33 | **58.13** |
| mid_recovery_speed_mps_0_5s | 6.51 | 6.59 | **6.55** |
| mid_sprint_share_0_5s | 60.14 | 60.96 | **60.55** |
| mid_sprint_share_0_5s_7mps | 50.36 | 50.67 | **50.52** |
| outfield_stamina_end_permille | 919.3 | 922.5 | **920.9** |
| pct_outfield_behind_ball_at_3s | 74.45 | 75.63 | **75.04** |
| pct_outfield_behind_ball_at_6s | 72.36 | 78.82 | **75.59** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 9.53 | 26.57 | **18.05** |
| time_to_shape_s | 0.73 | 1.06 | **0.89** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 17.08 | 27.79 | **22.44** |
| time_to_shape_static_s | 0.49 | 0.97 | **0.73** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 12.95 | 14.65 | **13.80** |
| cluster_pct | 10.19 | 8.15 | **9.17** |
| depth_m | 37.23 | 38.12 | **37.68** |
| forward_options_mean | 0.50 | 0.54 | **0.52** |
| nearest_option_dist_m | 12.44 | 12.69 | **12.56** |
| open_options_mean | 3.39 | 3.31 | **3.35** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 67.42 | 71.01 | **69.21** |
| passes_completed_tracked | 123.7 | 133.3 | **128.5** |
| release_pass_completed_pct | 40 | 38.89 | **39.44** |
| releases_per_10min | 3.33 | 4.67 | **4** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1 | 0.67 | **0.83** |
| ticks_with_le1_option_pct | 28.11 | 27.34 | **27.73** |
| width_m | 42.25 | 44.60 | **43.42** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.94 | 10.56 | **10.75** |
| accel_gt10_pct | 41.21 | 39.36 | **40.29** |
| accel_mean_mps2 | 10.89 | 10.52 | **10.71** |
| class_time_pct.0 | 6.64 | 6.84 | **6.74** |
| class_time_pct.1 | 2.98 | 2.87 | **2.93** |
| class_time_pct.2 | 63.13 | 66.91 | **65.02** |
| class_time_pct.3 | 27.25 | 23.38 | **25.32** |
| dspeed_max_mps_per_tick | 7.28 | 6.55 | **6.92** |
| heading_change_p95_deg_per_tick_gt3mps | 4.19 | 4.20 | **4.19** |
| heading_change_pct.0_10 | 98.59 | 98.61 | **98.60** |
| heading_change_pct.10_45 | 1.40 | 1.38 | **1.39** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.74 | 6.56 | **6.65** |
| lateral_accel_mean_mps2 | 7.42 | 7.71 | **7.57** |
| reversals_per_player_min | 0.03 | 0.01 | **0.02** |
| side_flips_by_class.0_per_player_min | 85.64 | 86.31 | **85.98** |
| side_flips_by_class.0_share_pct | 32.80 | 34.88 | **33.84** |
| side_flips_by_class.1_per_player_min | 41.70 | 43.79 | **42.75** |
| side_flips_by_class.1_share_pct | 7.31 | 7.56 | **7.44** |
| side_flips_by_class.2_per_player_min | 12.25 | 10.75 | **11.50** |
| side_flips_by_class.2_share_pct | 46.13 | 43.59 | **44.86** |
| side_flips_by_class.3_per_player_min | 9.76 | 10.10 | **9.93** |
| side_flips_by_class.3_share_pct | 13.76 | 13.97 | **13.86** |
| side_flips_cause.desired_per_player_min | 6.17 | 5.98 | **6.08** |
| side_flips_cause.filter_per_player_min | 9.29 | 9.03 | **9.16** |
| side_flips_cause.limiter_per_player_min | 0.71 | 0.75 | **0.73** |
| side_flips_cause.sampler_per_player_min | 0.80 | 0.82 | **0.81** |
| side_flips_per_player_min | 16.96 | 16.59 | **16.77** |
| side_flips_schmitt_per_player_min | 34.64 | 34.21 | **34.42** |
| side_flips_speed_ge3_per_player_min | 20.67 | 20.27 | **20.47** |
| side_flips_speed_lt3_per_player_min | 9.79 | 9.15 | **9.47** |
| speed_oscillation_pct | 4.44 | 3.77 | **4.11** |
| turn_rate_mean_deg_per_s | 89.94 | 91.93 | **90.93** |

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
| correction_vel_corrected_p50_mps | 0.31 | 0.32 | **0.32** |
| correction_vel_corrected_p99_mps | 12.20 | 12.24 | **12.22** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 14.22 | 13.11 | **13.66** |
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
| cruise_over72_pct | 38.70 | 39.07 | **38.89** |
| dual_chaser_pct_of_loose | 14.73 | 13.73 | **14.23** |
| dual_chaser_ticks_per_min | 373.4 | 346.8 | **360.1** |
| engagers3_pct_of_carrier_ticks | 0.73 | 1.05 | **0.89** |
| engagers3_ticks_per_min | 4.20 | 5.23 | **4.72** |
| mark_steal_per_defender_min | 0.13 | 0.14 | **0.14** |
| max_simultaneous_chasers | 4 | 3.67 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 17.33 | 24.33 | **20.83** |
| headers_clear | 0.67 | 0.33 | **0.50** |
| headers_pass | 16 | 22.33 | **19.17** |
| headers_shot | 0.67 | 1.67 | **1.17** |
| jumps_gk | 1.67 | 1 | **1.33** |
| jumps_outfield | 44.67 | 51 | **47.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.32 | 34.60 | 31-46 |
| width_m | 44.71 | 36.79 | 35-48 |
| stretch_m | 19.23 (outside) | 15.85 | 7-16 |
| nearest_mate_mean_m | 12.00 | 10.10 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.08 | 5.60 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 legendary vs amateur (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `864fab621e1e7167` | |
| 2 | `0d57d834e3a89175` | |
| 3 | `821126a072e14d69` | |

Match meta (mean over seeds): goals_total = 2.33, open_play_minutes = 10, open_play_pct_of_ticks = 96.38, shots_total = 13.67, ticks_simulated = 37353.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 2.33 | 1.33 | **1.83** |
| goals | 1.67 | 0.67 | **1.17** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 76.82 | 84.50 | **80.66** |
| possession_pct | 50.20 | 49.80 | **50** |
| shots | 11.33 | 2.33 | **6.83** |
| shots_on_target | 5.33 | 1.33 | **3.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 11.33 | 2.33 | **6.83** |
| goals_per_shot | 0.15 | 0.28 | **0.21** |
| mean_distance_m | 11.57 | 10.44 | **11.00** |
| outside_box_pct | 2.78 | 0 | **1.39** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 11.33 | 2.33 | **6.83** |
| sot_pct | 45.73 | 61.11 | **53.42** |
| xg | 2.31 | 0.59 | **1.45** |
| xg_per_10min | 2.31 | 0.59 | **1.45** |
| xg_per_shot | 0.20 | 0.24 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 152 | 139.7 | **145.8** |
| clearances_per_10min | 6 | 6.33 | **6.17** |
| completion.ground_pct | 90.63 | 83.23 | **86.93** |
| completion.lofted_pct | 32.48 | 37.56 | **35.02** |
| completion.switch_pct | 50 | 0 | **25** |
| completion.through_pct | 93.38 | 85.96 | **89.67** |
| completion_pct | 73.90 | 76.92 | **75.41** |
| forward_share_pct | 54.72 | 72.59 | **63.66** |
| ground_share_pct | 49.38 | 60.88 | **55.13** |
| intercepted_pct | 19.11 | 19.74 | **19.43** |
| lofted_share_pct | 30.15 | 15.54 | **22.85** |
| mean_length_m | 15.60 | 15.48 | **15.54** |
| restart_passes_per_10min | 6.67 | 9.67 | **8.17** |
| switch_share_pct | 0.45 | 0.25 | **0.35** |
| through_share_pct | 20.47 | 23.58 | **22.02** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 17.67 | 26.67 | **22.17** |
| interceptions_per_10min | 27.67 | 29.33 | **28.50** |
| tackle_attempts_per_10min | 30.33 | 6.33 | **18.33** |
| tackle_success_pct | 65.40 | 92.59 | **79.00** |
| tackles_won_per_10min | 19.67 | 5.67 | **12.67** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.38 | **0.35** |
| closing_down_median_s | 0.08 | 0 | **0.04** |
| closing_down_unpressed_pct | 49.94 | 48.05 | **48.99** |
| pressure_share_pct | 29.64 | 31.80 | **30.72** |
| receptions_per_10min | 157.7 | 165.3 | **161.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 3.33 | 0 | **1.67** |
| goals_within_10s_per_10min | 0.67 | 0 | **0.33** |
| high_turnovers_won_per_10min | 15 | 6 | **10.50** |
| shot_pct_of_high_turnovers | 34.70 | 6.67 | **20.68** |
| shots_within_10s_per_10min | 5.67 | 0.33 | **3** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 2 | **1.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 2.33 | 1.33 | **1.83** |
| fouls.challenge_per_10min | 2 | 0 | **1** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 1.33 | **0.83** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 2.33 | 1.33 | **1.83** |
| fouls_per_yellow | 1.75 | 1 | **1.38** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.33 | 0 | **0.17** |
| penalties_conceded | 0 | 0.33 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 1 | 1 | **1** |
| yellow_cards_per_10min | 1 | 1 | **1** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 18.67 | 24 | **21.33** |
| controlled_player_episodes_per_10min | 109.7 | 110 | **109.8** |
| episodes_per_10min | 151.7 | 151.7 | **151.7** |
| initiated_per_10min | 83 | 68.67 | **75.83** |
| off_ball_episodes_per_10min | 109 | 109 | **109** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 33.33 | 47.22 | **40.28** |
| catches | 0.33 | 2.33 | **1.33** |
| claims_non_save | 0.33 | 3.33 | **1.83** |
| dive.count | 1 | 4.67 | **2.83** |
| dive.down_max_ticks | 22.33 | 49.67 | **36** |
| dive.down_mean_ticks | 22.33 | 28.37 | **25.35** |
| dive.duration_max_ticks | 27.67 | 77 | **52.33** |
| dive.duration_mean_ticks | 27.67 | 44.78 | **36.22** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 1.33 | **0.67** |
| dive.in_goal_scored_pct | 0 | 30 | **15** |
| dive.live_ball_down.airborne_ticks_per_10min | 13 | 54 | **33.50** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 13.67 | 60.67 | **37.17** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 7 | 1.67 | **4.33** |
| dive.live_ball_down_ticks | 20.67 | 62.33 | **41.50** |
| dive.live_ball_down_ticks_per_10min | 20.67 | 62.33 | **41.50** |
| dive.per_10min | 1 | 4.67 | **2.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 64.33 | 92.15 | **78.24** |
| excursion_mean_s | 0.86 | 0.98 | **0.92** |
| excursions_gt1s_per_10min | 0.33 | 3 | **1.67** |
| gathers | 0.67 | 5.67 | **3.17** |
| goals_conceded | 0.67 | 1.67 | **1.17** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 1 | **0.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.61 | 2.06 | **1.33** |
| hands.hold_mean_s | 1.82 | 1.19 | **1.50** |
| hands.holds | 0.33 | 4 | **2.17** |
| line_dist_at_conceded_shot_mean_m | 1.68 | 2.69 | **2.19** |
| line_dist_max_m | 7.03 | 8.06 | **7.54** |
| line_dist_mean_m | 4.63 | 4.36 | **4.50** |
| parries | 0.67 | 1.67 | **1.17** |
| parry_central_rest_pct | 50 | 0 | **25** |
| pct_outside_6yd | 0.29 | 1.22 | **0.75** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 2 | 7 | **4.50** |
| rush_per_10min | 2 | 7 | **4.50** |
| saves | 1 | 4 | **2.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.74 | 19.04 | **19.39** |
| attacking.anchor_dist_m.forward | 23.83 | 24.55 | **24.19** |
| attacking.anchor_dist_m.goalkeeper | 2.25 | 2.28 | **2.26** |
| attacking.anchor_dist_m.midfielder | 17.70 | 18.10 | **17.90** |
| attacking.anchor_dist_shape_m.defender | 13.88 | 16.77 | **15.32** |
| attacking.anchor_dist_shape_m.forward | 19.59 | 18.04 | **18.82** |
| attacking.anchor_dist_shape_m.midfielder | 11.92 | 11.44 | **11.68** |
| attacking.bbox_area_m2 | 1893.6 | 1806.0 | **1849.8** |
| attacking.bbox_depth_m | 41.54 | 39.49 | **40.51** |
| attacking.bbox_width_m | 44.69 | 44.02 | **44.36** |
| attacking.length_m | 41.54 | 39.49 | **40.51** |
| attacking.nearest_mate_mean_m | 12.20 | 11.50 | **11.85** |
| attacking.nearest_mate_p10_m | 6.30 | 5.39 | **5.84** |
| attacking.pct_of_open_play | 48.42 | 51.58 | **50** |
| attacking.stretch_m | 19.42 | 18.68 | **19.05** |
| attacking.width_m | 44.69 | 44.02 | **44.36** |
| defending.anchor_dist_m.defender | 18.23 | 17.98 | **18.11** |
| defending.anchor_dist_m.forward | 25.68 | 27.68 | **26.68** |
| defending.anchor_dist_m.goalkeeper | 2.49 | 2.54 | **2.51** |
| defending.anchor_dist_m.midfielder | 17.17 | 18.35 | **17.76** |
| defending.anchor_dist_shape_m.defender | 14.68 | 17.43 | **16.05** |
| defending.anchor_dist_shape_m.forward | 20.09 | 19.57 | **19.83** |
| defending.anchor_dist_shape_m.midfielder | 11.88 | 10.64 | **11.26** |
| defending.bbox_area_m2 | 1638.3 | 1295.2 | **1466.8** |
| defending.bbox_depth_m | 40.20 | 33.73 | **36.96** |
| defending.bbox_width_m | 39.20 | 36.85 | **38.02** |
| defending.length_m | 40.20 | 33.73 | **36.96** |
| defending.line_x_std_m | 6.30 | 4.52 | **5.41** |
| defending.line_x_variance_m2 | 67.50 | 39.12 | **53.31** |
| defending.nearest_mate_mean_m | 11.27 | 9.78 | **10.53** |
| defending.nearest_mate_p10_m | 6.05 | 5.30 | **5.67** |
| defending.pct_of_open_play | 51.58 | 48.42 | **50** |
| defending.pct_outfield_behind_ball | 74.10 | 67.81 | **70.96** |
| defending.stretch_m | 17.90 | 15.62 | **16.76** |
| defending.swarm2_pct | 3.71 | 0.22 | **1.96** |
| defending.swarm3_pct | 0.10 | 0 | **0.05** |
| defending.width_m | 39.20 | 36.85 | **38.02** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 17 | 38 | **27.50** |
| counterpress_pct | 63.71 | 46.92 | **55.31** |
| forward_recovery_speed_mps_0_5s | 7.21 | 6.94 | **7.07** |
| forward_sprint_share_0_5s | 69.48 | 63.96 | **66.72** |
| forward_sprint_share_0_5s_7mps | 62.05 | 56.50 | **59.27** |
| forwards_staying_high_mean | 0.54 | 1.70 | **1.12** |
| in_shape_at_turnover_pct | 65.67 | 49.52 | **57.60** |
| mid_recovery_speed_mps_0_5s | 6.38 | 6.61 | **6.49** |
| mid_sprint_share_0_5s | 58.65 | 61.09 | **59.87** |
| mid_sprint_share_0_5s_7mps | 49.12 | 51.88 | **50.50** |
| outfield_stamina_end_permille | 919.7 | 919.2 | **919.4** |
| pct_outfield_behind_ball_at_3s | 76.15 | 72.26 | **74.20** |
| pct_outfield_behind_ball_at_6s | 91.53 | 70.48 | **81.00** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 15.52 | 4.72 | **10.12** |
| time_to_shape_s | 0.71 | 1.17 | **0.94** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 27.96 | 19.76 | **23.86** |
| time_to_shape_static_s | 0.59 | 0.79 | **0.69** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 17.26 | 16.14 | **16.70** |
| cluster_pct | 4.78 | 5.47 | **5.12** |
| depth_m | 39.81 | 39.41 | **39.61** |
| forward_options_mean | 0.41 | 0.70 | **0.55** |
| nearest_option_dist_m | 13.24 | 12.73 | **12.98** |
| open_options_mean | 3.02 | 3.20 | **3.11** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 63.38 | 69.42 | **66.40** |
| passes_completed_tracked | 111.7 | 104.7 | **108.2** |
| release_pass_completed_pct | 55.56 | 11.11 | **33.33** |
| releases_per_10min | 2.67 | 2 | **2.33** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1.67 | 1 | **1.33** |
| ticks_with_le1_option_pct | 31.85 | 28.79 | **30.32** |
| width_m | 43.77 | 44.70 | **44.24** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.09 | 11.31 | **11.20** |
| accel_gt10_pct | 41.17 | 42.14 | **41.65** |
| accel_mean_mps2 | 11.08 | 11.27 | **11.17** |
| class_time_pct.0 | 5.95 | 6.37 | **6.16** |
| class_time_pct.1 | 3.52 | 2.96 | **3.24** |
| class_time_pct.2 | 67.38 | 70.78 | **69.08** |
| class_time_pct.3 | 23.15 | 19.89 | **21.52** |
| dspeed_max_mps_per_tick | 6.50 | 6.46 | **6.48** |
| heading_change_p95_deg_per_tick_gt3mps | 4.02 | 4.05 | **4.03** |
| heading_change_pct.0_10 | 98.54 | 98.53 | **98.54** |
| heading_change_pct.10_45 | 1.45 | 1.46 | **1.46** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.42 | 6.29 | **6.36** |
| lateral_accel_mean_mps2 | 6.88 | 6.91 | **6.90** |
| reversals_per_player_min | 0.01 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 95.93 | 90.26 | **93.09** |
| side_flips_by_class.0_share_pct | 34.53 | 34.62 | **34.58** |
| side_flips_by_class.1_per_player_min | 31.91 | 38.30 | **35.10** |
| side_flips_by_class.1_share_pct | 6.79 | 6.88 | **6.84** |
| side_flips_by_class.2_per_player_min | 11.08 | 10.81 | **10.94** |
| side_flips_by_class.2_share_pct | 45.24 | 46.00 | **45.62** |
| side_flips_by_class.3_per_player_min | 9.60 | 10.53 | **10.07** |
| side_flips_by_class.3_share_pct | 13.44 | 12.49 | **12.96** |
| side_flips_cause.desired_per_player_min | 5.75 | 6.00 | **5.87** |
| side_flips_cause.filter_per_player_min | 9.02 | 8.89 | **8.96** |
| side_flips_cause.limiter_per_player_min | 0.87 | 0.85 | **0.86** |
| side_flips_cause.sampler_per_player_min | 0.88 | 0.89 | **0.88** |
| side_flips_per_player_min | 16.52 | 16.63 | **16.57** |
| side_flips_schmitt_per_player_min | 35.17 | 34.36 | **34.76** |
| side_flips_speed_ge3_per_player_min | 18.83 | 18.19 | **18.51** |
| side_flips_speed_lt3_per_player_min | 9.11 | 11.01 | **10.06** |
| speed_oscillation_pct | 3.57 | 3.73 | **3.65** |
| turn_rate_mean_deg_per_s | 86.02 | 86.66 | **86.34** |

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
| correction_vel_corrected_p50_mps | 0.37 | 0.36 | **0.36** |
| correction_vel_corrected_p99_mps | 12.64 | 12.64 | **12.64** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 13.83 | 13.51 | **13.67** |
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
| depth.mean_cm | 9.91 | 9.91 | **9.91** |
| depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 42.90 | 42.80 | **42.85** |
| dual_chaser_pct_of_loose | 13.51 | 21.34 | **17.42** |
| dual_chaser_ticks_per_min | 316.6 | 502.0 | **409.3** |
| engagers3_pct_of_carrier_ticks | 0.62 | 0.13 | **0.38** |
| engagers3_ticks_per_min | 3.80 | 0.90 | **2.35** |
| mark_steal_per_defender_min | 0.11 | 0.30 | **0.21** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 23 | 17.67 | **20.33** |
| headers_clear | 0.67 | 2.33 | **1.50** |
| headers_pass | 19 | 14.67 | **16.83** |
| headers_shot | 3.33 | 0.67 | **2** |
| jumps_gk | 0.33 | 4.33 | **2.33** |
| jumps_outfield | 44 | 44.67 | **44.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.51 | 36.96 | 31-46 |
| width_m | 44.36 | 38.02 | 35-48 |
| stretch_m | 19.05 (outside) | 16.76 (outside) | 7-16 |
| nearest_mate_mean_m | 11.85 | 10.53 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.84 | 5.67 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 amateur vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `022c13b5d07a2f54` | |
| 2 | `3e97a3c2b2bf36c7` | |
| 3 | `cb67a187b773f9e9` | |

Match meta (mean over seeds): goals_total = 2, open_play_minutes = 10, open_play_pct_of_ticks = 96.61, shots_total = 11, ticks_simulated = 37271.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 2 | **1.50** |
| goals | 0 | 2 | **1** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 86.66 | 76.40 | **81.53** |
| possession_pct | 59.00 | 41.00 | **50** |
| shots | 3.67 | 7.33 | **5.50** |
| shots_on_target | 1.33 | 4 | **2.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 3.67 | 7.33 | **5.50** |
| goals_per_shot | 0 | 0.24 | **0.12** |
| mean_distance_m | 16.44 | 12.34 | **14.39** |
| outside_box_pct | 4.17 | 11.11 | **7.64** |
| penalties | 0.67 | 0 | **0.33** |
| per_10min | 3.67 | 7.33 | **5.50** |
| sot_pct | 16.67 | 50.10 | **33.38** |
| xg | 0.87 | 1.39 | **1.13** |
| xg_per_10min | 0.87 | 1.39 | **1.13** |
| xg_per_shot | 0.23 | 0.19 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 138.7 | 151.7 | **145.2** |
| clearances_per_10min | 3.33 | 7.67 | **5.50** |
| completion.ground_pct | 84.75 | 87.65 | **86.20** |
| completion.lofted_pct | 33.23 | 39.22 | **36.22** |
| completion.switch_pct | 100 | 50 | **75** |
| completion.through_pct | 89.75 | 90.58 | **90.16** |
| completion_pct | 78.37 | 74.53 | **76.45** |
| forward_share_pct | 67.58 | 61.18 | **64.38** |
| ground_share_pct | 60.75 | 43.18 | **51.97** |
| intercepted_pct | 18.28 | 19.46 | **18.87** |
| lofted_share_pct | 14.51 | 29.04 | **21.78** |
| mean_length_m | 14.96 | 16.08 | **15.52** |
| restart_passes_per_10min | 8.67 | 7.33 | **8** |
| switch_share_pct | 0.22 | 0.92 | **0.57** |
| through_share_pct | 24.74 | 27.78 | **26.26** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 27 | 16 | **21.50** |
| interceptions_per_10min | 29.67 | 25.33 | **27.50** |
| tackle_attempts_per_10min | 9.33 | 34.33 | **21.83** |
| tackle_success_pct | 95.24 | 69.22 | **82.23** |
| tackles_won_per_10min | 9 | 24 | **16.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.24 | 0.42 | **0.33** |
| closing_down_median_s | 0 | 0.19 | **0.10** |
| closing_down_unpressed_pct | 53.18 | 48.83 | **51.00** |
| pressure_share_pct | 33.81 | 31.85 | **32.83** |
| receptions_per_10min | 168.7 | 160.3 | **164.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 10.42 | **5.21** |
| goals_within_10s_per_10min | 0 | 1.33 | **0.67** |
| high_turnovers_won_per_10min | 7 | 13.33 | **10.17** |
| shot_pct_of_high_turnovers | 15 | 15.28 | **15.14** |
| shots_within_10s_per_10min | 1 | 2.33 | **1.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.67 | 0 | **0.83** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 2 | **1.50** |
| fouls.challenge_per_10min | 0.67 | 1.67 | **1.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0 | **0.17** |
| fouls.impeding_per_10min | 0 | 0.33 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1 | 2 | **1.50** |
| fouls_per_yellow | 1 | NaN | **1** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.67 | 0 | **0.33** |
| penalties_conceded | 0 | 0.67 | **0.33** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.33 | 0 | **0.17** |
| yellow_cards_per_10min | 0.33 | 0 | **0.17** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 23.67 | 12.33 | **18** |
| controlled_player_episodes_per_10min | 108 | 106.7 | **107.3** |
| episodes_per_10min | 149 | 149 | **149** |
| initiated_per_10min | 70.67 | 78.33 | **74.50** |
| off_ball_episodes_per_10min | 113 | 113 | **113** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 66.67 | 25 | **45.83** |
| catches | 1.33 | 0.33 | **0.83** |
| claims_non_save | 0.33 | 0 | **0.17** |
| dive.count | 2.67 | 1.33 | **2** |
| dive.down_max_ticks | 37.33 | 22 | **29.67** |
| dive.down_mean_ticks | 26.17 | 25.67 | **25.92** |
| dive.duration_max_ticks | 64 | 30 | **47** |
| dive.duration_mean_ticks | 44.31 | 36.33 | **40.32** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.67 | 0 | **0.33** |
| dive.in_goal_scored_pct | 0 | 0 | **0** |
| dive.live_ball_down.airborne_ticks_per_10min | 45.67 | 28 | **36.83** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 51 | 28.67 | **39.83** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 6.33 | 1.67 | **4** |
| dive.live_ball_down_ticks | 57.33 | 30.33 | **43.83** |
| dive.live_ball_down_ticks_per_10min | 57.33 | 30.33 | **43.83** |
| dive.per_10min | 2.67 | 1.33 | **2** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 73.53 | 53.50 | **63.51** |
| excursion_mean_s | 0.79 | 0.50 | **0.64** |
| excursions_gt1s_per_10min | 1.33 | 1 | **1.17** |
| gathers | 1.67 | 0.33 | **1** |
| goals_conceded | 2 | 0 | **1** |
| goals_conceded_gk_gt3m_off_line | 1 | 0 | **0.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.72 | 0.59 | **1.16** |
| hands.hold_mean_s | 1.73 | 1.78 | **1.76** |
| hands.holds | 1.67 | 0.33 | **1** |
| line_dist_at_conceded_shot_mean_m | 2.47 | 0 | **1.23** |
| line_dist_max_m | 8.00 | 7.04 | **7.52** |
| line_dist_mean_m | 4.46 | 4.59 | **4.53** |
| parries | 0.67 | 1 | **0.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.44 | 0.51 | **0.48** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 3.33 | 4.33 | **3.83** |
| rush_per_10min | 3.33 | 4.33 | **3.83** |
| saves | 2 | 1.33 | **1.67** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.26 | 21.35 | **19.31** |
| attacking.anchor_dist_m.forward | 23.92 | 20.81 | **22.37** |
| attacking.anchor_dist_m.goalkeeper | 2.27 | 2.25 | **2.26** |
| attacking.anchor_dist_m.midfielder | 16.40 | 16.91 | **16.66** |
| attacking.anchor_dist_shape_m.defender | 14.38 | 16.95 | **15.66** |
| attacking.anchor_dist_shape_m.forward | 17.99 | 16.20 | **17.10** |
| attacking.anchor_dist_shape_m.midfielder | 9.97 | 10.96 | **10.46** |
| attacking.bbox_area_m2 | 1776.2 | 1908.6 | **1842.4** |
| attacking.bbox_depth_m | 40.16 | 40.76 | **40.46** |
| attacking.bbox_width_m | 43.02 | 45.59 | **44.31** |
| attacking.length_m | 40.16 | 40.76 | **40.46** |
| attacking.nearest_mate_mean_m | 11.56 | 12.11 | **11.84** |
| attacking.nearest_mate_p10_m | 6.02 | 5.70 | **5.86** |
| attacking.pct_of_open_play | 53.80 | 46.20 | **50** |
| attacking.stretch_m | 18.89 | 19.31 | **19.10** |
| attacking.width_m | 43.02 | 45.59 | **44.31** |
| defending.anchor_dist_m.defender | 15.76 | 20.86 | **18.31** |
| defending.anchor_dist_m.forward | 26.16 | 22.80 | **24.48** |
| defending.anchor_dist_m.goalkeeper | 2.51 | 2.55 | **2.53** |
| defending.anchor_dist_m.midfielder | 16.89 | 17.36 | **17.13** |
| defending.anchor_dist_shape_m.defender | 14.56 | 18.11 | **16.33** |
| defending.anchor_dist_shape_m.forward | 18.97 | 16.99 | **17.98** |
| defending.anchor_dist_shape_m.midfielder | 9.47 | 11.13 | **10.30** |
| defending.bbox_area_m2 | 1423.2 | 1572.8 | **1498.0** |
| defending.bbox_depth_m | 36.62 | 37.65 | **37.13** |
| defending.bbox_width_m | 37.55 | 39.77 | **38.66** |
| defending.length_m | 36.62 | 37.65 | **37.13** |
| defending.line_x_std_m | 5.14 | 6.23 | **5.69** |
| defending.line_x_variance_m2 | 48.39 | 64.99 | **56.69** |
| defending.nearest_mate_mean_m | 10.39 | 10.95 | **10.67** |
| defending.nearest_mate_p10_m | 5.83 | 5.17 | **5.50** |
| defending.pct_of_open_play | 46.20 | 53.80 | **50** |
| defending.pct_outfield_behind_ball | 72.61 | 69.27 | **70.94** |
| defending.stretch_m | 16.60 | 17.26 | **16.93** |
| defending.swarm2_pct | 0.32 | 4.82 | **2.57** |
| defending.swarm3_pct | 0 | 0.27 | **0.14** |
| defending.width_m | 37.55 | 39.77 | **38.66** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 37 | 19 | **28** |
| counterpress_pct | 50.68 | 63.95 | **57.32** |
| forward_recovery_speed_mps_0_5s | 7.18 | 7.13 | **7.16** |
| forward_sprint_share_0_5s | 67.94 | 67.26 | **67.60** |
| forward_sprint_share_0_5s_7mps | 61.10 | 61.30 | **61.20** |
| forwards_staying_high_mean | 1.42 | 1.63 | **1.52** |
| in_shape_at_turnover_pct | 59.80 | 44.25 | **52.03** |
| mid_recovery_speed_mps_0_5s | 6.69 | 6.50 | **6.59** |
| mid_sprint_share_0_5s | 63.45 | 59.05 | **61.25** |
| mid_sprint_share_0_5s_7mps | 55.00 | 50.45 | **52.72** |
| outfield_stamina_end_permille | 911.2 | 909.3 | **910.2** |
| pct_outfield_behind_ball_at_3s | 76.43 | 67.91 | **72.17** |
| pct_outfield_behind_ball_at_6s | 77.20 | 80.37 | **78.78** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 13.37 | 12.59 | **12.98** |
| time_to_shape_s | 0.75 | 1.42 | **1.08** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 17.87 | 26.17 | **22.02** |
| time_to_shape_static_s | 0.62 | 1.20 | **0.91** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.60 | 13.87 | **16.73** |
| cluster_pct | 3.01 | 7.96 | **5.49** |
| depth_m | 40.39 | 38.76 | **39.58** |
| forward_options_mean | 0.51 | 0.59 | **0.55** |
| nearest_option_dist_m | 12.70 | 13.23 | **12.96** |
| open_options_mean | 2.95 | 3.26 | **3.10** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 69.18 | 64.55 | **66.86** |
| passes_completed_tracked | 107.7 | 114.3 | **111** |
| release_pass_completed_pct | 44.44 | 47.62 | **46.03** |
| releases_per_10min | 1.67 | 4.33 | **3** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 0 | 0.67 | **0.33** |
| ticks_with_le1_option_pct | 30.65 | 30.89 | **30.77** |
| width_m | 43.12 | 44.73 | **43.92** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.15 | 11.24 | **11.20** |
| accel_gt10_pct | 41.38 | 41.91 | **41.64** |
| accel_mean_mps2 | 11.11 | 11.21 | **11.16** |
| class_time_pct.0 | 6.50 | 5.71 | **6.11** |
| class_time_pct.1 | 2.69 | 4.06 | **3.37** |
| class_time_pct.2 | 69.06 | 68.86 | **68.96** |
| class_time_pct.3 | 21.75 | 21.37 | **21.56** |
| dspeed_max_mps_per_tick | 6.50 | 6.55 | **6.53** |
| heading_change_p95_deg_per_tick_gt3mps | 4.00 | 4.04 | **4.02** |
| heading_change_pct.0_10 | 98.62 | 98.49 | **98.56** |
| heading_change_pct.10_45 | 1.37 | 1.50 | **1.44** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 5.84 | 6.43 | **6.13** |
| lateral_accel_mean_mps2 | 6.97 | 6.91 | **6.94** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 84.06 | 99.93 | **92.00** |
| side_flips_by_class.0_share_pct | 34.13 | 34.22 | **34.18** |
| side_flips_by_class.1_per_player_min | 35.92 | 32.03 | **33.98** |
| side_flips_by_class.1_share_pct | 6.02 | 7.79 | **6.90** |
| side_flips_by_class.2_per_player_min | 10.77 | 11.01 | **10.89** |
| side_flips_by_class.2_share_pct | 46.47 | 45.45 | **45.96** |
| side_flips_by_class.3_per_player_min | 9.85 | 9.82 | **9.83** |
| side_flips_by_class.3_share_pct | 13.38 | 12.54 | **12.96** |
| side_flips_cause.desired_per_player_min | 5.65 | 5.65 | **5.65** |
| side_flips_cause.filter_per_player_min | 8.93 | 9.13 | **9.03** |
| side_flips_cause.limiter_per_player_min | 0.75 | 0.89 | **0.82** |
| side_flips_cause.sampler_per_player_min | 0.69 | 1.01 | **0.85** |
| side_flips_per_player_min | 16.02 | 16.68 | **16.35** |
| side_flips_schmitt_per_player_min | 35.34 | 35.59 | **35.46** |
| side_flips_speed_ge3_per_player_min | 17.69 | 18.37 | **18.03** |
| side_flips_speed_lt3_per_player_min | 10.10 | 10.66 | **10.38** |
| speed_oscillation_pct | 3.47 | 3.73 | **3.60** |
| turn_rate_mean_deg_per_s | 86.19 | 86.92 | **86.55** |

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
| correction_vel_corrected_p99_mps | 12.72 | 11.55 | **12.14** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 14.55 | 13.76 | **14.15** |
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
| cruise_over72_pct | 42.77 | 44.53 | **43.65** |
| dual_chaser_pct_of_loose | 18.19 | 15.36 | **16.78** |
| dual_chaser_ticks_per_min | 432.0 | 364.9 | **398.5** |
| engagers3_pct_of_carrier_ticks | 0 | 1.54 | **0.77** |
| engagers3_ticks_per_min | 0 | 10.93 | **5.47** |
| mark_steal_per_defender_min | 0.19 | 0.11 | **0.15** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 19 | 23.67 | **21.33** |
| headers_clear | 1 | 1.67 | **1.33** |
| headers_pass | 16.67 | 18.67 | **17.67** |
| headers_shot | 1.33 | 3.33 | **2.33** |
| jumps_gk | 2.33 | 1.33 | **1.83** |
| jumps_outfield | 42.67 | 47.67 | **45.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.46 | 37.13 | 31-46 |
| width_m | 44.31 | 38.66 | 35-48 |
| stretch_m | 19.10 (outside) | 16.93 (outside) | 7-16 |
| nearest_mate_mean_m | 11.84 | 10.67 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.86 | 5.50 | none published (in-possession mean near 9-10 m, estimate) |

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

## 5v5 semi_pro vs amateur (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 9.33 | 9.33 | +0.00 |
| aerial.headers_clear | 0.17 | 0.17 | +0.00 |
| aerial.headers_pass | 7 | 7 | +0.00 |
| aerial.headers_shot | 2.17 | 2.17 | +0.00 |
| aerial.jumps_gk | 8.17 | 8.17 | +0.00 |
| aerial.jumps_outfield | 22.83 | 22.83 | +0.00 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.15 | 0.15 | +0.00 |
| collision.any.depth_mean_m | 0.15 | 0.15 | +0.00 |
| collision.any.events_per_min | 0.07 | 0.07 | +0.00 |
| collision.any.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.any.stuck_pairs | 0 | 0 | +0.00 |
| collision.any.ticks_gt1cm_per_min | 0.07 | 0.07 | +0.00 |
| collision.any.ticks_per_min | 0.07 | 0.07 | +0.00 |
| collision.correction_vel_corrected_p50_mps | 0.35 | 0.35 | +0.00 |
| collision.correction_vel_corrected_p99_mps | 11.44 | 11.44 | +0.00 |
| collision.correction_vel_corrected_pct | 0.11 | 0.11 | +0.00 |
| collision.correction_vel_max_mps | 12.35 | 12.35 | +0.00 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.06 | 0.06 | +0.00 |
| collision.opponent.depth_max_m | 0 | 0 | +0.00 |
| collision.opponent.depth_mean_m | 0 | 0 | +0.00 |
| collision.opponent.events_per_min | 0 | 0 | +0.00 |
| collision.opponent.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.opponent.stuck_pairs | 0 | 0 | +0.00 |
| collision.opponent.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.opponent.ticks_per_min | 0 | 0 | +0.00 |
| collision.teammate.depth_max_m | 0.07 | 0.07 | +0.00 |
| collision.teammate.depth_mean_m | 0.07 | 0.07 | +0.00 |
| collision.teammate.events_per_min | 0.03 | 0.03 | +0.00 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0.03 | 0.03 | +0.00 |
| collision.teammate.ticks_per_min | 0.03 | 0.03 | +0.00 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 0 | 0 | +0.00 |
| collisions.depth.max_cm | 14.67 | 14.67 | +0.00 |
| collisions.depth.mean_cm | 22.00 | 22.00 | +0.00 |
| collisions.depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | +0.00 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0.67 | 0.67 | +0.00 |
| collisions.depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | +0.00 |
| contact.carrier_episodes_per_10min | 16.83 | 16.83 | +0.00 |
| contact.controlled_player_episodes_per_10min | 90.33 | 90.33 | +0.00 |
| contact.episodes_per_10min | 120 | 120 | +0.00 |
| contact.initiated_per_10min | 60 | 60 | +0.00 |
| contact.off_ball_episodes_per_10min | 86.33 | 86.33 | +0.00 |
| coord.cruise_over72_pct | 35.68 | 35.68 | +0.00 |
| coord.dual_chaser_pct_of_loose | 19.37 | 19.37 | +0.00 |
| coord.dual_chaser_ticks_per_min | 381.6 | 381.6 | +0.00 |
| coord.engagers3_pct_of_carrier_ticks | 0.02 | 0.02 | +0.00 |
| coord.engagers3_ticks_per_min | 0.17 | 0.17 | +0.00 |
| coord.mark_steal_per_defender_min | 0.28 | 0.28 | +0.00 |
| coord.max_simultaneous_chasers | 3.83 | 3.83 | +0.00 |
| def.interception_events_per_10min | 18.67 | 18.67 | +0.00 |
| def.interceptions_per_10min | 22.50 | 22.50 | +0.00 |
| def.tackle_attempts_per_10min | 15 | 15 | +0.00 |
| def.tackle_success_pct | 56.28 | 56.28 | +0.00 |
| def.tackles_won_per_10min | 7 | 7 | +0.00 |
| gk.catch_share_pct | 47.04 | 47.04 | +0.00 |
| gk.catches | 3.33 | 3.33 | +0.00 |
| gk.claims_non_save | 1 | 1 | +0.00 |
| gk.dive.count | 7.17 | 7.17 | +0.00 |
| gk.dive.down_max_ticks | 38 | 38 | +0.00 |
| gk.dive.down_mean_ticks | 18.97 | 18.97 | +0.00 |
| gk.dive.duration_max_ticks | 58.67 | 58.67 | +0.00 |
| gk.dive.duration_mean_ticks | 35.11 | 35.11 | +0.00 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0 | 0 | +0.00 |
| gk.dive.in_goal_scored_pct | 3.52 | 3.52 | +0.00 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 80.33 | 80.33 | +0.00 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 90.50 | 90.50 | +0.00 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 10 | 10 | +0.00 |
| gk.dive.live_ball_down_ticks | 100.5 | 100.5 | +0.00 |
| gk.dive.live_ball_down_ticks_per_10min | 100.5 | 100.5 | +0.00 |
| gk.dive.per_10min | 7.17 | 7.17 | +0.00 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 66.20 | 66.20 | +0.00 |
| gk.excursion_mean_s | 0.01 | 0.01 | +0.00 |
| gk.excursions_gt1s_per_10min | 0 | 0 | +0.00 |
| gk.gathers | 4.33 | 4.33 | +0.00 |
| gk.goals_conceded | 2 | 2 | +0.00 |
| gk.goals_conceded_gk_gt3m_off_line | 1.33 | 1.33 | +0.00 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.60 | 1.60 | +0.00 |
| gk.hands.hold_mean_s | 1.35 | 1.35 | +0.00 |
| gk.hands.holds | 3.50 | 3.50 | +0.00 |
| gk.line_dist_at_conceded_shot_mean_m | 2.56 | 2.56 | +0.00 |
| gk.line_dist_max_m | 4.96 | 4.96 | +0.00 |
| gk.line_dist_mean_m | 3.04 | 3.04 | +0.00 |
| gk.parries | 3 | 3 | +0.00 |
| gk.parry_central_rest_pct | 0 | 0 | +0.00 |
| gk.pct_outside_6yd | 0.00 | 0.00 | +0.00 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0.17 | 0.17 | +0.00 |
| gk.rush_count | 0.17 | 0.17 | +0.00 |
| gk.rush_per_10min | 0.17 | 0.17 | +0.00 |
| gk.saves | 6.67 | 6.67 | +0.00 |
| gk.tips_over | 0.33 | 0.33 | +0.00 |
| match.fouls | 1.50 | 1.50 | +0.00 |
| match.goals | 2 | 2 | +0.00 |
| match.offsides | 0.17 | 0.17 | +0.00 |
| match.passes_completed_pct | 86.19 | 86.19 | +0.00 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 17.50 | 17.50 | +0.00 |
| match.shots_on_target | 6.50 | 6.50 | +0.00 |
| move.accel_from_pos_mean_mps2 | 13.47 | 13.47 | +0.00 |
| move.accel_gt10_pct | 45.61 | 45.61 | +0.00 |
| move.accel_mean_mps2 | 13.43 | 13.43 | +0.00 |
| move.class_time_pct.0 | 12.28 | 12.28 | +0.00 |
| move.class_time_pct.1 | 7.34 | 7.34 | +0.00 |
| move.class_time_pct.2 | 62.18 | 62.18 | +0.00 |
| move.class_time_pct.3 | 18.19 | 18.19 | +0.00 |
| move.dspeed_max_mps_per_tick | 6.64 | 6.64 | +0.00 |
| move.heading_change_p95_deg_per_tick_gt3mps | 4.92 | 4.92 | +0.00 |
| move.heading_change_pct.0_10 | 97.53 | 97.53 | +0.00 |
| move.heading_change_pct.10_45 | 2.45 | 2.45 | +0.00 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | +0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 11.39 | 11.39 | +0.00 |
| move.lateral_accel_mean_mps2 | 8.83 | 8.83 | +0.00 |
| move.reversals_per_player_min | 0.02 | 0.02 | +0.00 |
| move.side_flips_by_class.0_per_player_min | 99.60 | 99.60 | +0.00 |
| move.side_flips_by_class.0_share_pct | 43.46 | 43.46 | +0.00 |
| move.side_flips_by_class.1_per_player_min | 24.93 | 24.93 | +0.00 |
| move.side_flips_by_class.1_share_pct | 6.52 | 6.52 | +0.00 |
| move.side_flips_by_class.2_per_player_min | 18.81 | 18.81 | +0.00 |
| move.side_flips_by_class.2_share_pct | 41.65 | 41.65 | +0.00 |
| move.side_flips_by_class.3_per_player_min | 12.89 | 12.89 | +0.00 |
| move.side_flips_by_class.3_share_pct | 8.37 | 8.37 | +0.00 |
| move.side_flips_cause.desired_per_player_min | 12.26 | 12.26 | +0.00 |
| move.side_flips_cause.filter_per_player_min | 12.76 | 12.76 | +0.00 |
| move.side_flips_cause.limiter_per_player_min | 1.46 | 1.46 | +0.00 |
| move.side_flips_cause.sampler_per_player_min | 1.59 | 1.59 | +0.00 |
| move.side_flips_per_player_min | 28.07 | 28.07 | +0.00 |
| move.side_flips_schmitt_per_player_min | 39.92 | 39.92 | +0.00 |
| move.side_flips_speed_ge3_per_player_min | 36.92 | 36.92 | +0.00 |
| move.side_flips_speed_lt3_per_player_min | 10.36 | 10.36 | +0.00 |
| move.speed_oscillation_pct | 5.53 | 5.53 | +0.00 |
| move.turn_rate_mean_deg_per_s | 112.6 | 112.6 | +0.00 |
| pass.attempts_per_10min | 153.8 | 153.8 | +0.00 |
| pass.clearances_per_10min | 4.17 | 4.17 | +0.00 |
| pass.completion.ground_pct | 87.13 | 87.13 | +0.00 |
| pass.completion.lofted_pct | 35.19 | 35.19 | +0.00 |
| pass.completion.switch_pct | 8.33 | 8.33 | +0.00 |
| pass.completion.through_pct | 86.70 | 86.70 | +0.00 |
| pass.completion_pct | 81.66 | 81.66 | +0.00 |
| pass.forward_share_pct | 55.66 | 55.66 | +0.00 |
| pass.ground_share_pct | 64.21 | 64.21 | +0.00 |
| pass.intercepted_pct | 14.77 | 14.77 | +0.00 |
| pass.lofted_share_pct | 10.84 | 10.84 | +0.00 |
| pass.mean_length_m | 12.02 | 12.02 | +0.00 |
| pass.restart_passes_per_10min | 13 | 13 | +0.00 |
| pass.switch_share_pct | 2.11 | 2.11 | +0.00 |
| pass.through_share_pct | 24.95 | 24.95 | +0.00 |
| press.closing_down_mean_s | 0.38 | 0.38 | +0.00 |
| press.closing_down_median_s | 0.17 | 0.17 | +0.00 |
| press.closing_down_unpressed_pct | 38.01 | 38.01 | +0.00 |
| press.pressure_share_pct | 36.26 | 36.26 | +0.00 |
| press.receptions_per_10min | 171.8 | 171.8 | +0.00 |
| punish.goal_pct_of_high_turnovers | 5.79 | 5.79 | +0.00 |
| punish.goals_within_10s_per_10min | 0.50 | 0.50 | +0.00 |
| punish.high_turnovers_won_per_10min | 9.67 | 9.67 | +0.00 |
| punish.shot_pct_of_high_turnovers | 57.20 | 57.20 | +0.00 |
| punish.shots_within_10s_per_10min | 5.83 | 5.83 | +0.00 |
| ref.advantages_played | 0.67 | 0.67 | +0.00 |
| ref.blue_cards | 0 | 0 | +0.00 |
| ref.fouls | 1.50 | 1.50 | +0.00 |
| ref.fouls.challenge_per_10min | 1 | 1 | +0.00 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.holding_pushing_per_10min | 0.17 | 0.17 | +0.00 |
| ref.fouls.impeding_per_10min | 0.33 | 0.33 | +0.00 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 1.50 | 1.50 | +0.00 |
| ref.fouls_per_yellow | 2.25 | 2.25 | +0.00 |
| ref.keeper_8s | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0.17 | 0.17 | +0.00 |
| ref.penalties_conceded | 0.17 | 0.17 | +0.00 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0.50 | 0.50 | +0.00 |
| ref.yellow_cards_per_10min | 0.50 | 0.50 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 6.57 | 6.57 | +0.00 |
| shape.attacking.anchor_dist_m.forward | 12.82 | 12.82 | +0.00 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.16 | 1.16 | +0.00 |
| shape.attacking.anchor_dist_m.midfielder | 15.01 | 15.01 | +0.00 |
| shape.attacking.anchor_dist_shape_m.defender | 6.48 | 6.48 | +0.00 |
| shape.attacking.anchor_dist_shape_m.forward | 9.17 | 9.17 | +0.00 |
| shape.attacking.anchor_dist_shape_m.midfielder | 9.66 | 9.66 | +0.00 |
| shape.attacking.bbox_area_m2 | 385.6 | 385.6 | +0.00 |
| shape.attacking.bbox_depth_m | 22.17 | 22.17 | +0.00 |
| shape.attacking.bbox_width_m | 17.49 | 17.49 | +0.00 |
| shape.attacking.length_m | 22.17 | 22.17 | +0.00 |
| shape.attacking.nearest_mate_mean_m | 11.43 | 11.43 | +0.00 |
| shape.attacking.nearest_mate_p10_m | 4.09 | 4.09 | +0.00 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 10.51 | 10.51 | +0.00 |
| shape.attacking.width_m | 17.49 | 17.49 | +0.00 |
| shape.defending.anchor_dist_m.defender | 6.93 | 6.93 | +0.00 |
| shape.defending.anchor_dist_m.forward | 15.51 | 15.51 | +0.00 |
| shape.defending.anchor_dist_m.goalkeeper | 1.36 | 1.36 | +0.00 |
| shape.defending.anchor_dist_m.midfielder | 13.23 | 13.23 | +0.00 |
| shape.defending.anchor_dist_shape_m.defender | 8.26 | 8.26 | +0.00 |
| shape.defending.anchor_dist_shape_m.forward | 9.11 | 9.11 | +0.00 |
| shape.defending.anchor_dist_shape_m.midfielder | 7.56 | 7.56 | +0.00 |
| shape.defending.bbox_area_m2 | 301.5 | 301.5 | +0.00 |
| shape.defending.bbox_depth_m | 17.12 | 17.12 | +0.00 |
| shape.defending.bbox_width_m | 17.00 | 17.00 | +0.00 |
| shape.defending.length_m | 17.12 | 17.12 | +0.00 |
| shape.defending.line_x_std_m | 5.14 | 5.14 | +0.00 |
| shape.defending.line_x_variance_m2 | 43.84 | 43.84 | +0.00 |
| shape.defending.nearest_mate_mean_m | 10.25 | 10.25 | +0.00 |
| shape.defending.nearest_mate_p10_m | 4.50 | 4.50 | +0.00 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 68.62 | 68.62 | +0.00 |
| shape.defending.stretch_m | 8.92 | 8.92 | +0.00 |
| shape.defending.swarm2_pct | 0.50 | 0.50 | +0.00 |
| shape.defending.swarm3_pct | 0 | 0 | +0.00 |
| shape.defending.width_m | 17.00 | 17.00 | +0.00 |
| shot.count | 17.50 | 17.50 | +0.00 |
| shot.goals_per_shot | 0.11 | 0.11 | +0.00 |
| shot.mean_distance_m | 11.10 | 11.10 | +0.00 |
| shot.outside_box_pct | 42.89 | 42.89 | +0.00 |
| shot.penalties | 0.17 | 0.17 | +0.00 |
| shot.per_10min | 17.50 | 17.50 | +0.00 |
| shot.sot_pct | 36.34 | 36.34 | +0.00 |
| shot.xg | 3.41 | 3.41 | +0.00 |
| shot.xg_per_10min | 3.41 | 3.41 | +0.00 |
| shot.xg_per_shot | 0.19 | 0.19 | +0.00 |
| support.carrier_pct_of_open_play | 21.71 | 21.71 | +0.00 |
| support.cluster_pct | 2.29 | 2.29 | +0.00 |
| support.depth_m | 22.84 | 22.84 | +0.00 |
| support.forward_options_mean | 0.23 | 0.23 | +0.00 |
| support.nearest_option_dist_m | 12.51 | 12.51 | +0.00 |
| support.open_options_mean | 1.18 | 1.18 | +0.00 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 58.33 | 58.33 | +0.00 |
| support.passes_completed_tracked | 121.2 | 121.2 | +0.00 |
| support.release_pass_completed_pct | 78.47 | 78.47 | +0.00 |
| support.releases_per_10min | 9.17 | 9.17 | +0.00 |
| support.run_abandon_per_10min | 0.17 | 0.17 | +0.00 |
| support.runs_in_behind_per_10min | 1.83 | 1.83 | +0.00 |
| support.ticks_with_le1_option_pct | 59.98 | 59.98 | +0.00 |
| support.width_m | 16.99 | 16.99 | +0.00 |
| trans.count_per_10min | 28.17 | 28.17 | +0.00 |
| trans.counterpress_pct | 46.89 | 46.89 | +0.00 |
| trans.forward_recovery_speed_mps_0_5s | 6.40 | 6.40 | +0.00 |
| trans.forward_sprint_share_0_5s | 57.58 | 57.58 | +0.00 |
| trans.forward_sprint_share_0_5s_7mps | 47.64 | 47.64 | +0.00 |
| trans.forwards_staying_high_mean | 0.69 | 0.69 | +0.00 |
| trans.in_shape_at_turnover_pct | 52.15 | 52.15 | +0.00 |
| trans.mid_recovery_speed_mps_0_5s | 6.31 | 6.31 | +0.00 |
| trans.mid_sprint_share_0_5s | 56.88 | 56.88 | +0.00 |
| trans.mid_sprint_share_0_5s_7mps | 48.28 | 48.28 | +0.00 |
| trans.outfield_stamina_end_permille | 979.6 | 979.6 | +0.00 |
| trans.pct_outfield_behind_ball_at_3s | 69.95 | 69.95 | +0.00 |
| trans.pct_outfield_behind_ball_at_6s | 71.70 | 71.70 | +0.00 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 16.31 | 16.31 | +0.00 |
| trans.time_to_shape_s | 0.88 | 0.88 | +0.00 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 23.44 | 23.44 | +0.00 |
| trans.time_to_shape_static_s | 1.20 | 1.20 | +0.00 |

Final hashes identical to baseline: true

## 5v5 amateur vs semi_pro (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 9.83 | 9.83 | +0.00 |
| aerial.headers_clear | 1 | 1 | +0.00 |
| aerial.headers_pass | 6.50 | 6.50 | +0.00 |
| aerial.headers_shot | 2.33 | 2.33 | +0.00 |
| aerial.jumps_gk | 9 | 9 | +0.00 |
| aerial.jumps_outfield | 21.17 | 21.17 | +0.00 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.00 | 0.00 | +0.00 |
| collision.any.depth_mean_m | 0.00 | 0.00 | +0.00 |
| collision.any.events_per_min | 0.07 | 0.07 | +0.00 |
| collision.any.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.any.stuck_pairs | 0 | 0 | +0.00 |
| collision.any.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.any.ticks_per_min | 0.10 | 0.10 | +0.00 |
| collision.correction_vel_corrected_p50_mps | 0.40 | 0.40 | +0.00 |
| collision.correction_vel_corrected_p99_mps | 12.17 | 12.17 | +0.00 |
| collision.correction_vel_corrected_pct | 0.11 | 0.11 | +0.00 |
| collision.correction_vel_max_mps | 13.00 | 13.00 | +0.00 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.07 | 0.07 | +0.00 |
| collision.opponent.depth_max_m | 0.00 | 0.00 | +0.00 |
| collision.opponent.depth_mean_m | 0.00 | 0.00 | +0.00 |
| collision.opponent.events_per_min | 0.07 | 0.07 | +0.00 |
| collision.opponent.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.opponent.stuck_pairs | 0 | 0 | +0.00 |
| collision.opponent.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.opponent.ticks_per_min | 0.10 | 0.10 | +0.00 |
| collision.teammate.depth_max_m | 0 | 0 | +0.00 |
| collision.teammate.depth_mean_m | 0 | 0 | +0.00 |
| collision.teammate.events_per_min | 0 | 0 | +0.00 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.teammate.ticks_per_min | 0 | 0 | +0.00 |
| collisions.depth.carrier_episode_mean_ticks | 1.50 | 1.50 | +0.00 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 0 | 0 | +0.00 |
| collisions.depth.max_cm | 0.22 | 0.22 | +0.00 |
| collisions.depth.mean_cm | 0.51 | 0.51 | +0.00 |
| collisions.depth.onset_closing_speed_mean_mps | 5.76 | 5.76 | +0.00 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 5.76 | 5.76 | +0.00 |
| collisions.depth.restart_onset_episodes_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| contact.carrier_episodes_per_10min | 17.17 | 17.17 | +0.00 |
| contact.controlled_player_episodes_per_10min | 88.50 | 88.50 | +0.00 |
| contact.episodes_per_10min | 124 | 124 | +0.00 |
| contact.initiated_per_10min | 62 | 62 | +0.00 |
| contact.off_ball_episodes_per_10min | 89.67 | 89.67 | +0.00 |
| coord.cruise_over72_pct | 35.38 | 35.38 | +0.00 |
| coord.dual_chaser_pct_of_loose | 20.25 | 20.25 | +0.00 |
| coord.dual_chaser_ticks_per_min | 393.8 | 393.8 | +0.00 |
| coord.engagers3_pct_of_carrier_ticks | 0.04 | 0.04 | +0.00 |
| coord.engagers3_ticks_per_min | 0.40 | 0.40 | +0.00 |
| coord.mark_steal_per_defender_min | 0.27 | 0.27 | +0.00 |
| coord.max_simultaneous_chasers | 4.33 | 4.33 | +0.00 |
| def.interception_events_per_10min | 14.83 | 14.83 | +0.00 |
| def.interceptions_per_10min | 17.83 | 17.83 | +0.00 |
| def.tackle_attempts_per_10min | 15.33 | 15.33 | +0.00 |
| def.tackle_success_pct | 57.72 | 57.72 | +0.00 |
| def.tackles_won_per_10min | 7.67 | 7.67 | +0.00 |
| gk.catch_share_pct | 52.36 | 52.36 | +0.00 |
| gk.catches | 3.50 | 3.50 | +0.00 |
| gk.claims_non_save | 1.67 | 1.67 | +0.00 |
| gk.dive.count | 8.33 | 8.33 | +0.00 |
| gk.dive.down_max_ticks | 35.67 | 35.67 | +0.00 |
| gk.dive.down_mean_ticks | 14.17 | 14.17 | +0.00 |
| gk.dive.duration_max_ticks | 53.33 | 53.33 | +0.00 |
| gk.dive.duration_mean_ticks | 29.56 | 29.56 | +0.00 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0 | 0 | +0.00 |
| gk.dive.in_goal_scored_pct | 10 | 10 | +0.00 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 100.8 | 100.8 | +0.00 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 125.3 | 125.3 | +0.00 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 21.83 | 21.83 | +0.00 |
| gk.dive.live_ball_down_ticks | 147.2 | 147.2 | +0.00 |
| gk.dive.live_ball_down_ticks_per_10min | 147.2 | 147.2 | +0.00 |
| gk.dive.per_10min | 8.33 | 8.33 | +0.00 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 56.55 | 56.55 | +0.00 |
| gk.excursion_mean_s | 0.13 | 0.13 | +0.00 |
| gk.excursions_gt1s_per_10min | 0 | 0 | +0.00 |
| gk.gathers | 5.17 | 5.17 | +0.00 |
| gk.goals_conceded | 3.67 | 3.67 | +0.00 |
| gk.goals_conceded_gk_gt3m_off_line | 1.50 | 1.50 | +0.00 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.93 | 1.93 | +0.00 |
| gk.hands.hold_mean_s | 1.29 | 1.29 | +0.00 |
| gk.hands.holds | 4.33 | 4.33 | +0.00 |
| gk.line_dist_at_conceded_shot_mean_m | 1.83 | 1.83 | +0.00 |
| gk.line_dist_max_m | 5.51 | 5.51 | +0.00 |
| gk.line_dist_mean_m | 3.05 | 3.05 | +0.00 |
| gk.parries | 3.67 | 3.67 | +0.00 |
| gk.parry_central_rest_pct | 4.46 | 4.46 | +0.00 |
| gk.pct_outside_6yd | 0.03 | 0.03 | +0.00 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0.50 | 0.50 | +0.00 |
| gk.rush_count | 0.17 | 0.17 | +0.00 |
| gk.rush_per_10min | 0.17 | 0.17 | +0.00 |
| gk.saves | 8.33 | 8.33 | +0.00 |
| gk.tips_over | 1.17 | 1.17 | +0.00 |
| match.fouls | 1 | 1 | +0.00 |
| match.goals | 3.67 | 3.67 | +0.00 |
| match.offsides | 1 | 1 | +0.00 |
| match.passes_completed_pct | 88.03 | 88.03 | +0.00 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 20.33 | 20.33 | +0.00 |
| match.shots_on_target | 8.17 | 8.17 | +0.00 |
| move.accel_from_pos_mean_mps2 | 13.43 | 13.43 | +0.00 |
| move.accel_gt10_pct | 45.53 | 45.53 | +0.00 |
| move.accel_mean_mps2 | 13.39 | 13.39 | +0.00 |
| move.class_time_pct.0 | 12.15 | 12.15 | +0.00 |
| move.class_time_pct.1 | 7.53 | 7.53 | +0.00 |
| move.class_time_pct.2 | 62.09 | 62.09 | +0.00 |
| move.class_time_pct.3 | 18.23 | 18.23 | +0.00 |
| move.dspeed_max_mps_per_tick | 6.73 | 6.73 | +0.00 |
| move.heading_change_p95_deg_per_tick_gt3mps | 4.94 | 4.94 | +0.00 |
| move.heading_change_pct.0_10 | 97.51 | 97.51 | +0.00 |
| move.heading_change_pct.10_45 | 2.48 | 2.48 | +0.00 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | +0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 11.59 | 11.59 | +0.00 |
| move.lateral_accel_mean_mps2 | 8.78 | 8.78 | +0.00 |
| move.reversals_per_player_min | 0.01 | 0.01 | +0.00 |
| move.side_flips_by_class.0_per_player_min | 97.43 | 97.43 | +0.00 |
| move.side_flips_by_class.0_share_pct | 41.60 | 41.60 | +0.00 |
| move.side_flips_by_class.1_per_player_min | 26.51 | 26.51 | +0.00 |
| move.side_flips_by_class.1_share_pct | 7.15 | 7.15 | +0.00 |
| move.side_flips_by_class.2_per_player_min | 19.30 | 19.30 | +0.00 |
| move.side_flips_by_class.2_share_pct | 42.13 | 42.13 | +0.00 |
| move.side_flips_by_class.3_per_player_min | 14.19 | 14.19 | +0.00 |
| move.side_flips_by_class.3_share_pct | 9.13 | 9.13 | +0.00 |
| move.side_flips_cause.desired_per_player_min | 12.31 | 12.31 | +0.00 |
| move.side_flips_cause.filter_per_player_min | 13.06 | 13.06 | +0.00 |
| move.side_flips_cause.limiter_per_player_min | 1.46 | 1.46 | +0.00 |
| move.side_flips_cause.sampler_per_player_min | 1.64 | 1.64 | +0.00 |
| move.side_flips_per_player_min | 28.47 | 28.47 | +0.00 |
| move.side_flips_schmitt_per_player_min | 40.52 | 40.52 | +0.00 |
| move.side_flips_speed_ge3_per_player_min | 37.09 | 37.09 | +0.00 |
| move.side_flips_speed_lt3_per_player_min | 11.43 | 11.43 | +0.00 |
| move.speed_oscillation_pct | 5.54 | 5.54 | +0.00 |
| move.turn_rate_mean_deg_per_s | 112.8 | 112.8 | +0.00 |
| pass.attempts_per_10min | 151.5 | 151.5 | +0.00 |
| pass.clearances_per_10min | 3 | 3 | +0.00 |
| pass.completion.ground_pct | 88.40 | 88.40 | +0.00 |
| pass.completion.lofted_pct | 41.92 | 41.92 | +0.00 |
| pass.completion.switch_pct | 61.11 | 61.11 | +0.00 |
| pass.completion.through_pct | 89.89 | 89.89 | +0.00 |
| pass.completion_pct | 84.90 | 84.90 | +0.00 |
| pass.forward_share_pct | 56.73 | 56.73 | +0.00 |
| pass.ground_share_pct | 62.58 | 62.58 | +0.00 |
| pass.intercepted_pct | 12.04 | 12.04 | +0.00 |
| pass.lofted_share_pct | 8.85 | 8.85 | +0.00 |
| pass.mean_length_m | 12.07 | 12.07 | +0.00 |
| pass.restart_passes_per_10min | 16.83 | 16.83 | +0.00 |
| pass.switch_share_pct | 2.08 | 2.08 | +0.00 |
| pass.through_share_pct | 28.58 | 28.58 | +0.00 |
| press.closing_down_mean_s | 0.32 | 0.32 | +0.00 |
| press.closing_down_median_s | 0.14 | 0.14 | +0.00 |
| press.closing_down_unpressed_pct | 40.01 | 40.01 | +0.00 |
| press.pressure_share_pct | 41.91 | 41.91 | +0.00 |
| press.receptions_per_10min | 173.2 | 173.2 | +0.00 |
| punish.goal_pct_of_high_turnovers | 10.32 | 10.32 | +0.00 |
| punish.goals_within_10s_per_10min | 1.33 | 1.33 | +0.00 |
| punish.high_turnovers_won_per_10min | 9.33 | 9.33 | +0.00 |
| punish.shot_pct_of_high_turnovers | 54.91 | 54.91 | +0.00 |
| punish.shots_within_10s_per_10min | 6 | 6 | +0.00 |
| ref.advantages_played | 0.50 | 0.50 | +0.00 |
| ref.blue_cards | 0 | 0 | +0.00 |
| ref.fouls | 1 | 1 | +0.00 |
| ref.fouls.challenge_per_10min | 0.83 | 0.83 | +0.00 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.holding_pushing_per_10min | 0.17 | 0.17 | +0.00 |
| ref.fouls.impeding_per_10min | 0 | 0 | +0.00 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 1 | 1 | +0.00 |
| ref.fouls_per_yellow | 2 | 2 | +0.00 |
| ref.keeper_8s | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0 | 0 | +0.00 |
| ref.penalties_conceded | 0 | 0 | +0.00 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0.17 | 0.17 | +0.00 |
| ref.yellow_cards_per_10min | 0.17 | 0.17 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 6.70 | 6.70 | +0.00 |
| shape.attacking.anchor_dist_m.forward | 12.71 | 12.71 | +0.00 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.16 | 1.16 | +0.00 |
| shape.attacking.anchor_dist_m.midfielder | 15.27 | 15.27 | +0.00 |
| shape.attacking.anchor_dist_shape_m.defender | 6.31 | 6.31 | +0.00 |
| shape.attacking.anchor_dist_shape_m.forward | 9.02 | 9.02 | +0.00 |
| shape.attacking.anchor_dist_shape_m.midfielder | 9.79 | 9.79 | +0.00 |
| shape.attacking.bbox_area_m2 | 381.1 | 381.1 | +0.00 |
| shape.attacking.bbox_depth_m | 22.20 | 22.20 | +0.00 |
| shape.attacking.bbox_width_m | 17.03 | 17.03 | +0.00 |
| shape.attacking.length_m | 22.20 | 22.20 | +0.00 |
| shape.attacking.nearest_mate_mean_m | 11.35 | 11.35 | +0.00 |
| shape.attacking.nearest_mate_p10_m | 3.98 | 3.98 | +0.00 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 10.39 | 10.39 | +0.00 |
| shape.attacking.width_m | 17.03 | 17.03 | +0.00 |
| shape.defending.anchor_dist_m.defender | 6.98 | 6.98 | +0.00 |
| shape.defending.anchor_dist_m.forward | 15.71 | 15.71 | +0.00 |
| shape.defending.anchor_dist_m.goalkeeper | 1.34 | 1.34 | +0.00 |
| shape.defending.anchor_dist_m.midfielder | 13.63 | 13.63 | +0.00 |
| shape.defending.anchor_dist_shape_m.defender | 8.26 | 8.26 | +0.00 |
| shape.defending.anchor_dist_shape_m.forward | 9.21 | 9.21 | +0.00 |
| shape.defending.anchor_dist_shape_m.midfielder | 8.07 | 8.07 | +0.00 |
| shape.defending.bbox_area_m2 | 296.4 | 296.4 | +0.00 |
| shape.defending.bbox_depth_m | 16.92 | 16.92 | +0.00 |
| shape.defending.bbox_width_m | 16.90 | 16.90 | +0.00 |
| shape.defending.length_m | 16.92 | 16.92 | +0.00 |
| shape.defending.line_x_std_m | 5.08 | 5.08 | +0.00 |
| shape.defending.line_x_variance_m2 | 42.84 | 42.84 | +0.00 |
| shape.defending.nearest_mate_mean_m | 10.17 | 10.17 | +0.00 |
| shape.defending.nearest_mate_p10_m | 4.18 | 4.18 | +0.00 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 68.38 | 68.38 | +0.00 |
| shape.defending.stretch_m | 8.83 | 8.83 | +0.00 |
| shape.defending.swarm2_pct | 1.44 | 1.44 | +0.00 |
| shape.defending.swarm3_pct | 0 | 0 | +0.00 |
| shape.defending.width_m | 16.90 | 16.90 | +0.00 |
| shot.count | 20.33 | 20.33 | +0.00 |
| shot.goals_per_shot | 0.14 | 0.14 | +0.00 |
| shot.mean_distance_m | 11.63 | 11.63 | +0.00 |
| shot.outside_box_pct | 46.37 | 46.37 | +0.00 |
| shot.penalties | 0 | 0 | +0.00 |
| shot.per_10min | 20.33 | 20.33 | +0.00 |
| shot.sot_pct | 31.92 | 31.92 | +0.00 |
| shot.xg | 4.17 | 4.17 | +0.00 |
| shot.xg_per_10min | 4.17 | 4.17 | +0.00 |
| shot.xg_per_shot | 0.19 | 0.19 | +0.00 |
| support.carrier_pct_of_open_play | 22.01 | 22.01 | +0.00 |
| support.cluster_pct | 2.26 | 2.26 | +0.00 |
| support.depth_m | 23.18 | 23.18 | +0.00 |
| support.forward_options_mean | 0.22 | 0.22 | +0.00 |
| support.nearest_option_dist_m | 12.55 | 12.55 | +0.00 |
| support.open_options_mean | 1.08 | 1.08 | +0.00 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 58.35 | 58.35 | +0.00 |
| support.passes_completed_tracked | 125.5 | 125.5 | +0.00 |
| support.release_pass_completed_pct | 54.49 | 54.49 | +0.00 |
| support.releases_per_10min | 9.33 | 9.33 | +0.00 |
| support.run_abandon_per_10min | 0 | 0 | +0.00 |
| support.runs_in_behind_per_10min | 3.17 | 3.17 | +0.00 |
| support.ticks_with_le1_option_pct | 64.20 | 64.20 | +0.00 |
| support.width_m | 16.56 | 16.56 | +0.00 |
| trans.count_per_10min | 26 | 26 | +0.00 |
| trans.counterpress_pct | 38.06 | 38.06 | +0.00 |
| trans.forward_recovery_speed_mps_0_5s | 6.43 | 6.43 | +0.00 |
| trans.forward_sprint_share_0_5s | 59.34 | 59.34 | +0.00 |
| trans.forward_sprint_share_0_5s_7mps | 47.80 | 47.80 | +0.00 |
| trans.forwards_staying_high_mean | 0.71 | 0.71 | +0.00 |
| trans.in_shape_at_turnover_pct | 48.85 | 48.85 | +0.00 |
| trans.mid_recovery_speed_mps_0_5s | 6.40 | 6.40 | +0.00 |
| trans.mid_sprint_share_0_5s | 60.17 | 60.17 | +0.00 |
| trans.mid_sprint_share_0_5s_7mps | 50.66 | 50.66 | +0.00 |
| trans.outfield_stamina_end_permille | 990.2 | 990.2 | +0.00 |
| trans.pct_outfield_behind_ball_at_3s | 66.25 | 66.25 | +0.00 |
| trans.pct_outfield_behind_ball_at_6s | 67.25 | 67.25 | +0.00 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 14.39 | 14.39 | +0.00 |
| trans.time_to_shape_s | 0.95 | 0.95 | +0.00 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 29.43 | 29.43 | +0.00 |
| trans.time_to_shape_static_s | 1.10 | 1.10 | +0.00 |

Final hashes identical to baseline: true

## 5v5 professional vs semi_pro (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 11.17 | 11.17 | +0.00 |
| aerial.headers_clear | 1 | 1 | +0.00 |
| aerial.headers_pass | 8.67 | 8.67 | +0.00 |
| aerial.headers_shot | 1.50 | 1.50 | +0.00 |
| aerial.jumps_gk | 10.17 | 10.17 | +0.00 |
| aerial.jumps_outfield | 24.17 | 24.17 | +0.00 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0 | 0 | +0.00 |
| collision.any.depth_mean_m | 0 | 0 | +0.00 |
| collision.any.events_per_min | 0 | 0 | +0.00 |
| collision.any.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.any.stuck_pairs | 0 | 0 | +0.00 |
| collision.any.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.any.ticks_per_min | 0 | 0 | +0.00 |
| collision.correction_vel_corrected_p50_mps | 0.36 | 0.36 | +0.00 |
| collision.correction_vel_corrected_p99_mps | 12.29 | 12.29 | +0.00 |
| collision.correction_vel_corrected_pct | 0.12 | 0.12 | +0.00 |
| collision.correction_vel_max_mps | 13.64 | 13.64 | +0.00 |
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
| contact.carrier_episodes_per_10min | 19.11 | 19.11 | +0.00 |
| contact.controlled_player_episodes_per_10min | 85.26 | 85.26 | +0.00 |
| contact.episodes_per_10min | 121.7 | 121.7 | +0.00 |
| contact.initiated_per_10min | 60.83 | 60.83 | +0.00 |
| contact.off_ball_episodes_per_10min | 83.43 | 83.43 | +0.00 |
| coord.cruise_over72_pct | 36.16 | 36.16 | +0.00 |
| coord.dual_chaser_pct_of_loose | 20.74 | 20.74 | +0.00 |
| coord.dual_chaser_ticks_per_min | 398.2 | 398.2 | +0.00 |
| coord.engagers3_pct_of_carrier_ticks | 0.05 | 0.05 | +0.00 |
| coord.engagers3_ticks_per_min | 0.40 | 0.40 | +0.00 |
| coord.mark_steal_per_defender_min | 0.18 | 0.18 | +0.00 |
| coord.max_simultaneous_chasers | 4.17 | 4.17 | +0.00 |
| def.interception_events_per_10min | 22.60 | 22.60 | +0.00 |
| def.interceptions_per_10min | 22.93 | 22.93 | +0.00 |
| def.tackle_attempts_per_10min | 27.42 | 27.42 | +0.00 |
| def.tackle_success_pct | 51.16 | 51.16 | +0.00 |
| def.tackles_won_per_10min | 13.96 | 13.96 | +0.00 |
| gk.catch_share_pct | 39.68 | 39.68 | +0.00 |
| gk.catches | 3.33 | 3.33 | +0.00 |
| gk.claims_non_save | 0.67 | 0.67 | +0.00 |
| gk.dive.count | 10.17 | 10.17 | +0.00 |
| gk.dive.down_max_ticks | 38.83 | 38.83 | +0.00 |
| gk.dive.down_mean_ticks | 16.04 | 16.04 | +0.00 |
| gk.dive.duration_max_ticks | 56 | 56 | +0.00 |
| gk.dive.duration_mean_ticks | 27.15 | 27.15 | +0.00 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0 | 0 | +0.00 |
| gk.dive.in_goal_scored_pct | 9.43 | 9.43 | +0.00 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 116.3 | 116.3 | +0.00 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 136.3 | 136.3 | +0.00 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 17.94 | 17.94 | +0.00 |
| gk.dive.live_ball_down_ticks | 154.7 | 154.7 | +0.00 |
| gk.dive.live_ball_down_ticks_per_10min | 154.2 | 154.2 | +0.00 |
| gk.dive.per_10min | 10.14 | 10.14 | +0.00 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 54.72 | 54.72 | +0.00 |
| gk.excursion_mean_s | 0.05 | 0.05 | +0.00 |
| gk.excursions_gt1s_per_10min | 0 | 0 | +0.00 |
| gk.gathers | 4 | 4 | +0.00 |
| gk.goals_conceded | 2.67 | 2.67 | +0.00 |
| gk.goals_conceded_gk_gt3m_off_line | 1.83 | 1.83 | +0.00 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.85 | 1.85 | +0.00 |
| gk.hands.hold_mean_s | 1.45 | 1.45 | +0.00 |
| gk.hands.holds | 3.83 | 3.83 | +0.00 |
| gk.line_dist_at_conceded_shot_mean_m | 3.16 | 3.16 | +0.00 |
| gk.line_dist_max_m | 5.42 | 5.42 | +0.00 |
| gk.line_dist_mean_m | 3.07 | 3.07 | +0.00 |
| gk.parries | 4.83 | 4.83 | +0.00 |
| gk.parry_central_rest_pct | 0 | 0 | +0.00 |
| gk.pct_outside_6yd | 0.01 | 0.01 | +0.00 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0.17 | 0.17 | +0.00 |
| gk.rush_count | 0 | 0 | +0.00 |
| gk.rush_per_10min | 0 | 0 | +0.00 |
| gk.saves | 8.83 | 8.83 | +0.00 |
| gk.tips_over | 0.67 | 0.67 | +0.00 |
| match.fouls | 0.83 | 0.83 | +0.00 |
| match.goals | 2.67 | 2.67 | +0.00 |
| match.offsides | 0.50 | 0.50 | +0.00 |
| match.passes_completed_pct | 86.50 | 86.50 | +0.00 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 18 | 18 | +0.00 |
| match.shots_on_target | 7.83 | 7.83 | +0.00 |
| move.accel_from_pos_mean_mps2 | 13.99 | 13.99 | +0.00 |
| move.accel_gt10_pct | 47.31 | 47.31 | +0.00 |
| move.accel_mean_mps2 | 13.91 | 13.91 | +0.00 |
| move.class_time_pct.0 | 12.48 | 12.48 | +0.00 |
| move.class_time_pct.1 | 7.46 | 7.46 | +0.00 |
| move.class_time_pct.2 | 62.87 | 62.87 | +0.00 |
| move.class_time_pct.3 | 17.19 | 17.19 | +0.00 |
| move.dspeed_max_mps_per_tick | 6.51 | 6.51 | +0.00 |
| move.heading_change_p95_deg_per_tick_gt3mps | 5.04 | 5.04 | +0.00 |
| move.heading_change_pct.0_10 | 97.37 | 97.37 | +0.00 |
| move.heading_change_pct.10_45 | 2.62 | 2.62 | +0.00 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | +0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 13.59 | 13.59 | +0.00 |
| move.lateral_accel_mean_mps2 | 9.30 | 9.30 | +0.00 |
| move.reversals_per_player_min | 0.01 | 0.01 | +0.00 |
| move.side_flips_by_class.0_per_player_min | 106.6 | 106.6 | +0.00 |
| move.side_flips_by_class.0_share_pct | 41.31 | 41.31 | +0.00 |
| move.side_flips_by_class.1_per_player_min | 31.37 | 31.37 | +0.00 |
| move.side_flips_by_class.1_share_pct | 7.28 | 7.28 | +0.00 |
| move.side_flips_by_class.2_per_player_min | 22.04 | 22.04 | +0.00 |
| move.side_flips_by_class.2_share_pct | 43.02 | 43.02 | +0.00 |
| move.side_flips_by_class.3_per_player_min | 15.75 | 15.75 | +0.00 |
| move.side_flips_by_class.3_share_pct | 8.39 | 8.39 | +0.00 |
| move.side_flips_cause.desired_per_player_min | 14.32 | 14.32 | +0.00 |
| move.side_flips_cause.filter_per_player_min | 14.55 | 14.55 | +0.00 |
| move.side_flips_cause.limiter_per_player_min | 1.50 | 1.50 | +0.00 |
| move.side_flips_cause.sampler_per_player_min | 1.83 | 1.83 | +0.00 |
| move.side_flips_per_player_min | 32.20 | 32.20 | +0.00 |
| move.side_flips_schmitt_per_player_min | 43.94 | 43.94 | +0.00 |
| move.side_flips_speed_ge3_per_player_min | 41.81 | 41.81 | +0.00 |
| move.side_flips_speed_lt3_per_player_min | 12.47 | 12.47 | +0.00 |
| move.speed_oscillation_pct | 5.69 | 5.69 | +0.00 |
| move.turn_rate_mean_deg_per_s | 118.0 | 118.0 | +0.00 |
| pass.attempts_per_10min | 181.3 | 181.3 | +0.00 |
| pass.clearances_per_10min | 4.98 | 4.98 | +0.00 |
| pass.completion.ground_pct | 91.10 | 91.10 | +0.00 |
| pass.completion.lofted_pct | 37.08 | 37.08 | +0.00 |
| pass.completion.switch_pct | 37.22 | 37.22 | +0.00 |
| pass.completion.through_pct | 90.72 | 90.72 | +0.00 |
| pass.completion_pct | 85.39 | 85.39 | +0.00 |
| pass.forward_share_pct | 55.91 | 55.91 | +0.00 |
| pass.ground_share_pct | 51.54 | 51.54 | +0.00 |
| pass.intercepted_pct | 12.62 | 12.62 | +0.00 |
| pass.lofted_share_pct | 10.52 | 10.52 | +0.00 |
| pass.mean_length_m | 11.72 | 11.72 | +0.00 |
| pass.restart_passes_per_10min | 12.80 | 12.80 | +0.00 |
| pass.switch_share_pct | 1.56 | 1.56 | +0.00 |
| pass.through_share_pct | 37.94 | 37.94 | +0.00 |
| press.closing_down_mean_s | 0.30 | 0.30 | +0.00 |
| press.closing_down_median_s | 0.08 | 0.08 | +0.00 |
| press.closing_down_unpressed_pct | 40.07 | 40.07 | +0.00 |
| press.pressure_share_pct | 37.54 | 37.54 | +0.00 |
| press.receptions_per_10min | 209.9 | 209.9 | +0.00 |
| punish.goal_pct_of_high_turnovers | 10.52 | 10.52 | +0.00 |
| punish.goals_within_10s_per_10min | 1.50 | 1.50 | +0.00 |
| punish.high_turnovers_won_per_10min | 13.13 | 13.13 | +0.00 |
| punish.shot_pct_of_high_turnovers | 55.17 | 55.17 | +0.00 |
| punish.shots_within_10s_per_10min | 7.64 | 7.64 | +0.00 |
| ref.advantages_played | 0.33 | 0.33 | +0.00 |
| ref.blue_cards | 0.17 | 0.17 | +0.00 |
| ref.fouls | 0.83 | 0.83 | +0.00 |
| ref.fouls.challenge_per_10min | 0.33 | 0.33 | +0.00 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.holding_pushing_per_10min | 0.17 | 0.17 | +0.00 |
| ref.fouls.impeding_per_10min | 0.33 | 0.33 | +0.00 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 0.83 | 0.83 | +0.00 |
| ref.fouls_per_yellow | 1 | 1 | +0.00 |
| ref.keeper_8s | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0.17 | 0.17 | +0.00 |
| ref.penalties_conceded | 0.17 | 0.17 | +0.00 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0.17 | 0.17 | +0.00 |
| ref.yellow_cards_per_10min | 0.17 | 0.17 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 6.35 | 6.35 | +0.00 |
| shape.attacking.anchor_dist_m.forward | 13.19 | 13.19 | +0.00 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.16 | 1.16 | +0.00 |
| shape.attacking.anchor_dist_m.midfielder | 14.93 | 14.93 | +0.00 |
| shape.attacking.anchor_dist_shape_m.defender | 6.37 | 6.37 | +0.00 |
| shape.attacking.anchor_dist_shape_m.forward | 9.39 | 9.39 | +0.00 |
| shape.attacking.anchor_dist_shape_m.midfielder | 9.73 | 9.73 | +0.00 |
| shape.attacking.bbox_area_m2 | 362.2 | 362.2 | +0.00 |
| shape.attacking.bbox_depth_m | 21.61 | 21.61 | +0.00 |
| shape.attacking.bbox_width_m | 16.56 | 16.56 | +0.00 |
| shape.attacking.length_m | 21.61 | 21.61 | +0.00 |
| shape.attacking.nearest_mate_mean_m | 11.10 | 11.10 | +0.00 |
| shape.attacking.nearest_mate_p10_m | 3.85 | 3.85 | +0.00 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 10.11 | 10.11 | +0.00 |
| shape.attacking.width_m | 16.56 | 16.56 | +0.00 |
| shape.defending.anchor_dist_m.defender | 6.79 | 6.79 | +0.00 |
| shape.defending.anchor_dist_m.forward | 15.46 | 15.46 | +0.00 |
| shape.defending.anchor_dist_m.goalkeeper | 1.34 | 1.34 | +0.00 |
| shape.defending.anchor_dist_m.midfielder | 13.85 | 13.85 | +0.00 |
| shape.defending.anchor_dist_shape_m.defender | 8.11 | 8.11 | +0.00 |
| shape.defending.anchor_dist_shape_m.forward | 9.50 | 9.50 | +0.00 |
| shape.defending.anchor_dist_shape_m.midfielder | 8.55 | 8.55 | +0.00 |
| shape.defending.bbox_area_m2 | 292.6 | 292.6 | +0.00 |
| shape.defending.bbox_depth_m | 17.15 | 17.15 | +0.00 |
| shape.defending.bbox_width_m | 16.55 | 16.55 | +0.00 |
| shape.defending.length_m | 17.15 | 17.15 | +0.00 |
| shape.defending.line_x_std_m | 5.50 | 5.50 | +0.00 |
| shape.defending.line_x_variance_m2 | 48.92 | 48.92 | +0.00 |
| shape.defending.nearest_mate_mean_m | 10.06 | 10.06 | +0.00 |
| shape.defending.nearest_mate_p10_m | 4.17 | 4.17 | +0.00 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 67.97 | 67.97 | +0.00 |
| shape.defending.stretch_m | 8.86 | 8.86 | +0.00 |
| shape.defending.swarm2_pct | 1.01 | 1.01 | +0.00 |
| shape.defending.swarm3_pct | 0 | 0 | +0.00 |
| shape.defending.width_m | 16.55 | 16.55 | +0.00 |
| shot.count | 18 | 18 | +0.00 |
| shot.goals_per_shot | 0.15 | 0.15 | +0.00 |
| shot.mean_distance_m | 10.70 | 10.70 | +0.00 |
| shot.outside_box_pct | 32.81 | 32.81 | +0.00 |
| shot.penalties | 0.17 | 0.17 | +0.00 |
| shot.per_10min | 17.95 | 17.95 | +0.00 |
| shot.sot_pct | 44.01 | 44.01 | +0.00 |
| shot.xg | 3.61 | 3.61 | +0.00 |
| shot.xg_per_10min | 3.60 | 3.60 | +0.00 |
| shot.xg_per_shot | 0.20 | 0.20 | +0.00 |
| support.carrier_pct_of_open_play | 22.40 | 22.40 | +0.00 |
| support.cluster_pct | 3.25 | 3.25 | +0.00 |
| support.depth_m | 22.73 | 22.73 | +0.00 |
| support.forward_options_mean | 0.21 | 0.21 | +0.00 |
| support.nearest_option_dist_m | 12.34 | 12.34 | +0.00 |
| support.open_options_mean | 1.14 | 1.14 | +0.00 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 60.83 | 60.83 | +0.00 |
| support.passes_completed_tracked | 151.2 | 151.2 | +0.00 |
| support.release_pass_completed_pct | 69.76 | 69.76 | +0.00 |
| support.releases_per_10min | 14.47 | 14.47 | +0.00 |
| support.run_abandon_per_10min | 0 | 0 | +0.00 |
| support.runs_in_behind_per_10min | 2.33 | 2.33 | +0.00 |
| support.ticks_with_le1_option_pct | 62.00 | 62.00 | +0.00 |
| support.width_m | 16.01 | 16.01 | +0.00 |
| trans.count_per_10min | 38.89 | 38.89 | +0.00 |
| trans.counterpress_pct | 51.15 | 51.15 | +0.00 |
| trans.forward_recovery_speed_mps_0_5s | 6.41 | 6.41 | +0.00 |
| trans.forward_sprint_share_0_5s | 57.81 | 57.81 | +0.00 |
| trans.forward_sprint_share_0_5s_7mps | 46.79 | 46.79 | +0.00 |
| trans.forwards_staying_high_mean | 0.70 | 0.70 | +0.00 |
| trans.in_shape_at_turnover_pct | 48.25 | 48.25 | +0.00 |
| trans.mid_recovery_speed_mps_0_5s | 6.31 | 6.31 | +0.00 |
| trans.mid_sprint_share_0_5s | 57.72 | 57.72 | +0.00 |
| trans.mid_sprint_share_0_5s_7mps | 48.48 | 48.48 | +0.00 |
| trans.outfield_stamina_end_permille | 962.0 | 962.0 | +0.00 |
| trans.pct_outfield_behind_ball_at_3s | 68.03 | 68.03 | +0.00 |
| trans.pct_outfield_behind_ball_at_6s | 71.39 | 71.39 | +0.00 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 13.94 | 13.94 | +0.00 |
| trans.time_to_shape_s | 0.79 | 0.79 | +0.00 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 27.58 | 27.58 | +0.00 |
| trans.time_to_shape_static_s | 0.67 | 0.67 | +0.00 |

Final hashes identical to baseline: true

## 5v5 semi_pro vs professional (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 13.83 | 13.83 | +0.00 |
| aerial.headers_clear | 1.33 | 1.33 | +0.00 |
| aerial.headers_pass | 10 | 10 | +0.00 |
| aerial.headers_shot | 2.50 | 2.50 | +0.00 |
| aerial.jumps_gk | 12 | 12 | +0.00 |
| aerial.jumps_outfield | 30.83 | 30.83 | +0.00 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0 | 0 | +0.00 |
| collision.any.depth_mean_m | 0 | 0 | +0.00 |
| collision.any.events_per_min | 0 | 0 | +0.00 |
| collision.any.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.any.stuck_pairs | 0 | 0 | +0.00 |
| collision.any.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.any.ticks_per_min | 0 | 0 | +0.00 |
| collision.correction_vel_corrected_p50_mps | 0.35 | 0.35 | +0.00 |
| collision.correction_vel_corrected_p99_mps | 12.07 | 12.07 | +0.00 |
| collision.correction_vel_corrected_pct | 0.12 | 0.12 | +0.00 |
| collision.correction_vel_max_mps | 13.48 | 13.48 | +0.00 |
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
| contact.carrier_episodes_per_10min | 16.14 | 16.14 | +0.00 |
| contact.controlled_player_episodes_per_10min | 89.65 | 89.65 | +0.00 |
| contact.episodes_per_10min | 124.7 | 124.7 | +0.00 |
| contact.initiated_per_10min | 62.37 | 62.37 | +0.00 |
| contact.off_ball_episodes_per_10min | 92.47 | 92.47 | +0.00 |
| coord.cruise_over72_pct | 35.85 | 35.85 | +0.00 |
| coord.dual_chaser_pct_of_loose | 20.72 | 20.72 | +0.00 |
| coord.dual_chaser_ticks_per_min | 398.7 | 398.7 | +0.00 |
| coord.engagers3_pct_of_carrier_ticks | 0.02 | 0.02 | +0.00 |
| coord.engagers3_ticks_per_min | 0.15 | 0.15 | +0.00 |
| coord.mark_steal_per_defender_min | 0.20 | 0.20 | +0.00 |
| coord.max_simultaneous_chasers | 4.33 | 4.33 | +0.00 |
| def.interception_events_per_10min | 21.12 | 21.12 | +0.00 |
| def.interceptions_per_10min | 19.96 | 19.96 | +0.00 |
| def.tackle_attempts_per_10min | 26.95 | 26.95 | +0.00 |
| def.tackle_success_pct | 55.23 | 55.23 | +0.00 |
| def.tackles_won_per_10min | 14.64 | 14.64 | +0.00 |
| gk.catch_share_pct | 49.82 | 49.82 | +0.00 |
| gk.catches | 4.67 | 4.67 | +0.00 |
| gk.claims_non_save | 1 | 1 | +0.00 |
| gk.dive.count | 13 | 13 | +0.00 |
| gk.dive.down_max_ticks | 35.67 | 35.67 | +0.00 |
| gk.dive.down_mean_ticks | 15.77 | 15.77 | +0.00 |
| gk.dive.duration_max_ticks | 46.50 | 46.50 | +0.00 |
| gk.dive.duration_mean_ticks | 27.82 | 27.82 | +0.00 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0 | 0 | +0.00 |
| gk.dive.in_goal_scored_pct | 11.04 | 11.04 | +0.00 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 147.5 | 147.5 | +0.00 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 185.5 | 185.5 | +0.00 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0.33 | 0.33 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 24.46 | 24.46 | +0.00 |
| gk.dive.live_ball_down_ticks | 210.7 | 210.7 | +0.00 |
| gk.dive.live_ball_down_ticks_per_10min | 210.2 | 210.2 | +0.00 |
| gk.dive.per_10min | 12.97 | 12.97 | +0.00 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 53.35 | 53.35 | +0.00 |
| gk.excursion_mean_s | 0.18 | 0.18 | +0.00 |
| gk.excursions_gt1s_per_10min | 0.17 | 0.17 | +0.00 |
| gk.gathers | 5.67 | 5.67 | +0.00 |
| gk.goals_conceded | 3.50 | 3.50 | +0.00 |
| gk.goals_conceded_gk_gt3m_off_line | 1.50 | 1.50 | +0.00 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.91 | 1.91 | +0.00 |
| gk.hands.hold_mean_s | 1.46 | 1.46 | +0.00 |
| gk.hands.holds | 5.17 | 5.17 | +0.00 |
| gk.line_dist_at_conceded_shot_mean_m | 2.41 | 2.41 | +0.00 |
| gk.line_dist_max_m | 5.83 | 5.83 | +0.00 |
| gk.line_dist_mean_m | 3.07 | 3.07 | +0.00 |
| gk.parries | 3.83 | 3.83 | +0.00 |
| gk.parry_central_rest_pct | 0 | 0 | +0.00 |
| gk.pct_outside_6yd | 0.03 | 0.03 | +0.00 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0.50 | 0.50 | +0.00 |
| gk.rush_count | 0.17 | 0.17 | +0.00 |
| gk.rush_per_10min | 0.17 | 0.17 | +0.00 |
| gk.saves | 10 | 10 | +0.00 |
| gk.tips_over | 1.50 | 1.50 | +0.00 |
| match.fouls | 1.17 | 1.17 | +0.00 |
| match.goals | 3.50 | 3.50 | +0.00 |
| match.offsides | 0.33 | 0.33 | +0.00 |
| match.passes_completed_pct | 85.91 | 85.91 | +0.00 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 20.17 | 20.17 | +0.00 |
| match.shots_on_target | 9.17 | 9.17 | +0.00 |
| move.accel_from_pos_mean_mps2 | 13.83 | 13.83 | +0.00 |
| move.accel_gt10_pct | 46.76 | 46.76 | +0.00 |
| move.accel_mean_mps2 | 13.75 | 13.75 | +0.00 |
| move.class_time_pct.0 | 12.55 | 12.55 | +0.00 |
| move.class_time_pct.1 | 7.30 | 7.30 | +0.00 |
| move.class_time_pct.2 | 62.46 | 62.46 | +0.00 |
| move.class_time_pct.3 | 17.69 | 17.69 | +0.00 |
| move.dspeed_max_mps_per_tick | 6.31 | 6.31 | +0.00 |
| move.heading_change_p95_deg_per_tick_gt3mps | 5.04 | 5.04 | +0.00 |
| move.heading_change_pct.0_10 | 97.44 | 97.44 | +0.00 |
| move.heading_change_pct.10_45 | 2.55 | 2.55 | +0.00 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | +0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 13.54 | 13.54 | +0.00 |
| move.lateral_accel_mean_mps2 | 9.11 | 9.11 | +0.00 |
| move.reversals_per_player_min | 0.01 | 0.01 | +0.00 |
| move.side_flips_by_class.0_per_player_min | 109.6 | 109.6 | +0.00 |
| move.side_flips_by_class.0_share_pct | 42.56 | 42.56 | +0.00 |
| move.side_flips_by_class.1_per_player_min | 30.63 | 30.63 | +0.00 |
| move.side_flips_by_class.1_share_pct | 7.00 | 7.00 | +0.00 |
| move.side_flips_by_class.2_per_player_min | 21.58 | 21.58 | +0.00 |
| move.side_flips_by_class.2_share_pct | 41.75 | 41.75 | +0.00 |
| move.side_flips_by_class.3_per_player_min | 15.85 | 15.85 | +0.00 |
| move.side_flips_by_class.3_share_pct | 8.69 | 8.69 | +0.00 |
| move.side_flips_cause.desired_per_player_min | 14.14 | 14.14 | +0.00 |
| move.side_flips_cause.filter_per_player_min | 14.41 | 14.41 | +0.00 |
| move.side_flips_cause.limiter_per_player_min | 1.65 | 1.65 | +0.00 |
| move.side_flips_cause.sampler_per_player_min | 2.10 | 2.10 | +0.00 |
| move.side_flips_per_player_min | 32.30 | 32.30 | +0.00 |
| move.side_flips_schmitt_per_player_min | 42.59 | 42.59 | +0.00 |
| move.side_flips_speed_ge3_per_player_min | 41.33 | 41.33 | +0.00 |
| move.side_flips_speed_lt3_per_player_min | 13.66 | 13.66 | +0.00 |
| move.speed_oscillation_pct | 5.61 | 5.61 | +0.00 |
| move.turn_rate_mean_deg_per_s | 115.8 | 115.8 | +0.00 |
| pass.attempts_per_10min | 171.3 | 171.3 | +0.00 |
| pass.clearances_per_10min | 3.49 | 3.49 | +0.00 |
| pass.completion.ground_pct | 91.43 | 91.43 | +0.00 |
| pass.completion.lofted_pct | 48.92 | 48.92 | +0.00 |
| pass.completion.switch_pct | 60.56 | 60.56 | +0.00 |
| pass.completion.through_pct | 90.48 | 90.48 | +0.00 |
| pass.completion_pct | 85.56 | 85.56 | +0.00 |
| pass.forward_share_pct | 55.29 | 55.29 | +0.00 |
| pass.ground_share_pct | 51.37 | 51.37 | +0.00 |
| pass.intercepted_pct | 11.90 | 11.90 | +0.00 |
| pass.lofted_share_pct | 12.59 | 12.59 | +0.00 |
| pass.mean_length_m | 12.08 | 12.08 | +0.00 |
| pass.restart_passes_per_10min | 14.14 | 14.14 | +0.00 |
| pass.switch_share_pct | 2.23 | 2.23 | +0.00 |
| pass.through_share_pct | 36.04 | 36.04 | +0.00 |
| press.closing_down_mean_s | 0.33 | 0.33 | +0.00 |
| press.closing_down_median_s | 0.09 | 0.09 | +0.00 |
| press.closing_down_unpressed_pct | 38.49 | 38.49 | +0.00 |
| press.pressure_share_pct | 37.87 | 37.87 | +0.00 |
| press.receptions_per_10min | 197.6 | 197.6 | +0.00 |
| punish.goal_pct_of_high_turnovers | 14.30 | 14.30 | +0.00 |
| punish.goals_within_10s_per_10min | 1.50 | 1.50 | +0.00 |
| punish.high_turnovers_won_per_10min | 11.48 | 11.48 | +0.00 |
| punish.shot_pct_of_high_turnovers | 56.42 | 56.42 | +0.00 |
| punish.shots_within_10s_per_10min | 6.98 | 6.98 | +0.00 |
| ref.advantages_played | 0.83 | 0.83 | +0.00 |
| ref.blue_cards | 0 | 0 | +0.00 |
| ref.fouls | 1.17 | 1.17 | +0.00 |
| ref.fouls.challenge_per_10min | 0.83 | 0.83 | +0.00 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.holding_pushing_per_10min | 0 | 0 | +0.00 |
| ref.fouls.impeding_per_10min | 0.33 | 0.33 | +0.00 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 1.16 | 1.16 | +0.00 |
| ref.fouls_per_yellow | 3 | 3 | +0.00 |
| ref.keeper_8s | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0.17 | 0.17 | +0.00 |
| ref.penalties_conceded | 0.17 | 0.17 | +0.00 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0.17 | 0.17 | +0.00 |
| ref.yellow_cards_per_10min | 0.17 | 0.17 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 6.23 | 6.23 | +0.00 |
| shape.attacking.anchor_dist_m.forward | 12.70 | 12.70 | +0.00 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.15 | 1.15 | +0.00 |
| shape.attacking.anchor_dist_m.midfielder | 15.38 | 15.38 | +0.00 |
| shape.attacking.anchor_dist_shape_m.defender | 6.29 | 6.29 | +0.00 |
| shape.attacking.anchor_dist_shape_m.forward | 8.89 | 8.89 | +0.00 |
| shape.attacking.anchor_dist_shape_m.midfielder | 10.05 | 10.05 | +0.00 |
| shape.attacking.bbox_area_m2 | 378.5 | 378.5 | +0.00 |
| shape.attacking.bbox_depth_m | 22.38 | 22.38 | +0.00 |
| shape.attacking.bbox_width_m | 16.65 | 16.65 | +0.00 |
| shape.attacking.length_m | 22.38 | 22.38 | +0.00 |
| shape.attacking.nearest_mate_mean_m | 11.33 | 11.33 | +0.00 |
| shape.attacking.nearest_mate_p10_m | 4.02 | 4.02 | +0.00 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 10.35 | 10.35 | +0.00 |
| shape.attacking.width_m | 16.65 | 16.65 | +0.00 |
| shape.defending.anchor_dist_m.defender | 6.95 | 6.95 | +0.00 |
| shape.defending.anchor_dist_m.forward | 15.75 | 15.75 | +0.00 |
| shape.defending.anchor_dist_m.goalkeeper | 1.33 | 1.33 | +0.00 |
| shape.defending.anchor_dist_m.midfielder | 14.35 | 14.35 | +0.00 |
| shape.defending.anchor_dist_shape_m.defender | 8.17 | 8.17 | +0.00 |
| shape.defending.anchor_dist_shape_m.forward | 9.45 | 9.45 | +0.00 |
| shape.defending.anchor_dist_shape_m.midfielder | 8.70 | 8.70 | +0.00 |
| shape.defending.bbox_area_m2 | 278.7 | 278.7 | +0.00 |
| shape.defending.bbox_depth_m | 16.82 | 16.82 | +0.00 |
| shape.defending.bbox_width_m | 16.14 | 16.14 | +0.00 |
| shape.defending.length_m | 16.82 | 16.82 | +0.00 |
| shape.defending.line_x_std_m | 5.26 | 5.26 | +0.00 |
| shape.defending.line_x_variance_m2 | 46.38 | 46.38 | +0.00 |
| shape.defending.nearest_mate_mean_m | 9.85 | 9.85 | +0.00 |
| shape.defending.nearest_mate_p10_m | 4.02 | 4.02 | +0.00 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 67.27 | 67.27 | +0.00 |
| shape.defending.stretch_m | 8.63 | 8.63 | +0.00 |
| shape.defending.swarm2_pct | 1.04 | 1.04 | +0.00 |
| shape.defending.swarm3_pct | 0 | 0 | +0.00 |
| shape.defending.width_m | 16.14 | 16.14 | +0.00 |
| shot.count | 20.17 | 20.17 | +0.00 |
| shot.goals_per_shot | 0.19 | 0.19 | +0.00 |
| shot.mean_distance_m | 10.30 | 10.30 | +0.00 |
| shot.outside_box_pct | 31.17 | 31.17 | +0.00 |
| shot.penalties | 0.17 | 0.17 | +0.00 |
| shot.per_10min | 20.12 | 20.12 | +0.00 |
| shot.sot_pct | 45.04 | 45.04 | +0.00 |
| shot.xg | 4.45 | 4.45 | +0.00 |
| shot.xg_per_10min | 4.44 | 4.44 | +0.00 |
| shot.xg_per_shot | 0.22 | 0.22 | +0.00 |
| support.carrier_pct_of_open_play | 22.02 | 22.02 | +0.00 |
| support.cluster_pct | 3.25 | 3.25 | +0.00 |
| support.depth_m | 23.51 | 23.51 | +0.00 |
| support.forward_options_mean | 0.23 | 0.23 | +0.00 |
| support.nearest_option_dist_m | 12.57 | 12.57 | +0.00 |
| support.open_options_mean | 1.14 | 1.14 | +0.00 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 60.30 | 60.30 | +0.00 |
| support.passes_completed_tracked | 142.2 | 142.2 | +0.00 |
| support.release_pass_completed_pct | 73.46 | 73.46 | +0.00 |
| support.releases_per_10min | 14.64 | 14.64 | +0.00 |
| support.run_abandon_per_10min | 0 | 0 | +0.00 |
| support.runs_in_behind_per_10min | 4.99 | 4.99 | +0.00 |
| support.ticks_with_le1_option_pct | 61.88 | 61.88 | +0.00 |
| support.width_m | 15.94 | 15.94 | +0.00 |
| trans.count_per_10min | 33.93 | 33.93 | +0.00 |
| trans.counterpress_pct | 45.57 | 45.57 | +0.00 |
| trans.forward_recovery_speed_mps_0_5s | 6.37 | 6.37 | +0.00 |
| trans.forward_sprint_share_0_5s | 58.28 | 58.28 | +0.00 |
| trans.forward_sprint_share_0_5s_7mps | 46.46 | 46.46 | +0.00 |
| trans.forwards_staying_high_mean | 0.78 | 0.78 | +0.00 |
| trans.in_shape_at_turnover_pct | 50.61 | 50.61 | +0.00 |
| trans.mid_recovery_speed_mps_0_5s | 6.36 | 6.36 | +0.00 |
| trans.mid_sprint_share_0_5s | 58.73 | 58.73 | +0.00 |
| trans.mid_sprint_share_0_5s_7mps | 48.82 | 48.82 | +0.00 |
| trans.outfield_stamina_end_permille | 976.8 | 976.8 | +0.00 |
| trans.pct_outfield_behind_ball_at_3s | 65.65 | 65.65 | +0.00 |
| trans.pct_outfield_behind_ball_at_6s | 68.11 | 68.11 | +0.00 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 13.24 | 13.24 | +0.00 |
| trans.time_to_shape_s | 0.79 | 0.79 | +0.00 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 31.69 | 31.69 | +0.00 |
| trans.time_to_shape_static_s | 0.76 | 0.76 | +0.00 |

Final hashes identical to baseline: true

## 5v5 world_class vs professional (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 9.33 | 11.50 | +2.17 |
| aerial.headers_clear | 0.83 | 1.50 | +0.67 |
| aerial.headers_pass | 7.17 | 7.33 | +0.17 |
| aerial.headers_shot | 1.33 | 2.67 | +1.33 |
| aerial.jumps_gk | 6.50 | 6.17 | -0.33 |
| aerial.jumps_outfield | 21.17 | 27.83 | +6.67 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.15 | 0 | -0.15 |
| collision.any.depth_mean_m | 0.13 | 0 | -0.13 |
| collision.any.events_per_min | 0.13 | 0 | -0.13 |
| collision.any.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.any.stuck_pairs | 0 | 0 | +0.00 |
| collision.any.ticks_gt1cm_per_min | 0.17 | 0 | -0.17 |
| collision.any.ticks_per_min | 0.17 | 0 | -0.17 |
| collision.correction_vel_corrected_p50_mps | 0.38 | 0.39 | +0.01 |
| collision.correction_vel_corrected_p99_mps | 12.46 | 12.18 | -0.28 |
| collision.correction_vel_corrected_pct | 0.12 | 0.20 | +0.08 |
| collision.correction_vel_max_mps | 14.47 | 13.90 | -0.56 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.07 | 0.13 | +0.05 |
| collision.opponent.depth_max_m | 0 | 0 | +0.00 |
| collision.opponent.depth_mean_m | 0 | 0 | +0.00 |
| collision.opponent.events_per_min | 0 | 0 | +0.00 |
| collision.opponent.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.opponent.stuck_pairs | 0 | 0 | +0.00 |
| collision.opponent.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.opponent.ticks_per_min | 0 | 0 | +0.00 |
| collision.teammate.depth_max_m | 0.07 | 0 | -0.07 |
| collision.teammate.depth_mean_m | 0.06 | 0 | -0.06 |
| collision.teammate.events_per_min | 0.07 | 0 | -0.07 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0.08 | 0 | -0.08 |
| collision.teammate.ticks_per_min | 0.08 | 0 | -0.08 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 0 | 0 | +0.00 |
| collisions.depth.max_cm | 14.67 | 0 | -14.67 |
| collisions.depth.mean_cm | 19.38 | n/a | n/a |
| collisions.depth.restart_onset_episodes_per_10min | 1.33 | 0 | -1.33 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 1.33 | 0 | -1.33 |
| collisions.depth.ticks_gt5cm_per_10min | 1.67 | 0 | -1.67 |
| contact.carrier_episodes_per_10min | 19.65 | 20.83 | +1.18 |
| contact.controlled_player_episodes_per_10min | 87.45 | 193.3 | +105.89 |
| contact.episodes_per_10min | 126.9 | 231.7 | +104.75 |
| contact.initiated_per_10min | 63.46 | 115.8 | +52.37 |
| contact.off_ball_episodes_per_10min | 87.61 | 190 | +102.39 |
| coord.cruise_over72_pct | 37.04 | 33.34 | -3.70 |
| coord.dual_chaser_pct_of_loose | 22.06 | 19.57 | -2.49 |
| coord.dual_chaser_ticks_per_min | 424.3 | 407.4 | -16.96 |
| coord.engagers3_pct_of_carrier_ticks | 0.08 | 0.29 | +0.21 |
| coord.engagers3_ticks_per_min | 0.68 | 2.07 | +1.38 |
| coord.mark_steal_per_defender_min | 0.27 | 0.14 | -0.13 |
| coord.max_simultaneous_chasers | 4.67 | 4.33 | -0.33 |
| def.interception_events_per_10min | 21.65 | 17.67 | -3.99 |
| def.interceptions_per_10min | 22.65 | 19 | -3.65 |
| def.tackle_attempts_per_10min | 35.48 | 30.33 | -5.14 |
| def.tackle_success_pct | 65.59 | 60.85 | -4.74 |
| def.tackles_won_per_10min | 23.48 | 18.50 | -4.98 |
| gk.catch_share_pct | 45.40 | 43.81 | -1.59 |
| gk.catches | 3.17 | 3.17 | +0.00 |
| gk.claims_non_save | 1 | 0.83 | -0.17 |
| gk.dive.count | 9.33 | 8.50 | -0.83 |
| gk.dive.down_max_ticks | 43 | 40.17 | -2.83 |
| gk.dive.down_mean_ticks | 20.84 | 19.26 | -1.58 |
| gk.dive.duration_max_ticks | 63.17 | 57.50 | -5.67 |
| gk.dive.duration_mean_ticks | 29.43 | 28.46 | -0.97 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0 | 0 | +0.00 |
| gk.dive.in_goal_scored_pct | 17.26 | 11.22 | -6.04 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 87.28 | 88.33 | +1.06 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 98.94 | 95.83 | -3.10 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 23.82 | 18.50 | -5.32 |
| gk.dive.live_ball_down_ticks | 122.8 | 114.3 | -8.50 |
| gk.dive.live_ball_down_ticks_per_10min | 122.8 | 114.3 | -8.42 |
| gk.dive.per_10min | 9.33 | 8.50 | -0.83 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 57.65 | 59.90 | +2.25 |
| gk.excursion_mean_s | 0.28 | 0.09 | -0.19 |
| gk.excursions_gt1s_per_10min | 0.17 | 0 | -0.17 |
| gk.gathers | 4.17 | 4 | -0.17 |
| gk.goals_conceded | 2.67 | 2.50 | -0.17 |
| gk.goals_conceded_gk_gt3m_off_line | 1.67 | 1.33 | -0.33 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.69 | 1.67 | -0.02 |
| gk.hands.hold_mean_s | 1.59 | 1.28 | -0.31 |
| gk.hands.holds | 3.50 | 3.67 | +0.17 |
| gk.line_dist_at_conceded_shot_mean_m | 3.22 | 2.28 | -0.94 |
| gk.line_dist_max_m | 5.57 | 5.47 | -0.11 |
| gk.line_dist_mean_m | 3.09 | 2.98 | -0.11 |
| gk.parries | 2.67 | 4 | +1.33 |
| gk.parry_central_rest_pct | 4.17 | 5.56 | +1.39 |
| gk.pct_outside_6yd | 0.06 | 0.02 | -0.04 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0.17 | 0.33 | +0.17 |
| gk.rush_count | 0.83 | 0.17 | -0.67 |
| gk.rush_per_10min | 0.83 | 0.17 | -0.67 |
| gk.saves | 6.17 | 7.67 | +1.50 |
| gk.tips_over | 0.33 | 0.50 | +0.17 |
| match.fouls | 1.83 | 0.33 | -1.50 |
| match.goals | 2.67 | 2.50 | -0.17 |
| match.offsides | 0 | 0.50 | +0.50 |
| match.passes_completed_pct | 88.01 | 87.82 | -0.20 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 14.17 | 14 | -0.17 |
| match.shots_on_target | 7.50 | 7.33 | -0.17 |
| move.accel_from_pos_mean_mps2 | 14.37 | 14.02 | -0.34 |
| move.accel_gt10_pct | 48.77 | 47.58 | -1.19 |
| move.accel_mean_mps2 | 14.24 | 13.92 | -0.32 |
| move.class_time_pct.0 | 12.63 | 13.54 | +0.91 |
| move.class_time_pct.1 | 7.43 | 6.86 | -0.57 |
| move.class_time_pct.2 | 62.64 | 62.18 | -0.45 |
| move.class_time_pct.3 | 17.30 | 17.41 | +0.11 |
| move.dspeed_max_mps_per_tick | 6.59 | 6.20 | -0.39 |
| move.heading_change_p95_deg_per_tick_gt3mps | 5.14 | 5.20 | +0.06 |
| move.heading_change_pct.0_10 | 97.29 | 97.37 | +0.08 |
| move.heading_change_pct.10_45 | 2.69 | 2.62 | -0.08 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | -0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | -0.00 |
| move.heading_sign_flips_per_player_min | 15.69 | 15.71 | +0.02 |
| move.lateral_accel_mean_mps2 | 9.58 | 9.83 | +0.25 |
| move.reversals_per_player_min | 0.02 | 0.01 | -0.01 |
| move.side_flips_by_class.0_per_player_min | 116.8 | 114.2 | -2.56 |
| move.side_flips_by_class.0_share_pct | 41.96 | 44.88 | +2.92 |
| move.side_flips_by_class.1_per_player_min | 34.04 | 34.46 | +0.43 |
| move.side_flips_by_class.1_share_pct | 7.27 | 6.88 | -0.39 |
| move.side_flips_by_class.2_per_player_min | 23.31 | 22.22 | -1.08 |
| move.side_flips_by_class.2_share_pct | 41.58 | 39.97 | -1.60 |
| move.side_flips_by_class.3_per_player_min | 18.69 | 16.40 | -2.29 |
| move.side_flips_by_class.3_share_pct | 9.19 | 8.26 | -0.93 |
| move.side_flips_cause.desired_per_player_min | 16.02 | 15.10 | -0.92 |
| move.side_flips_cause.filter_per_player_min | 15.52 | 14.25 | -1.27 |
| move.side_flips_cause.limiter_per_player_min | 1.49 | 3.05 | +1.55 |
| move.side_flips_cause.sampler_per_player_min | 2.09 | 2.10 | +0.00 |
| move.side_flips_per_player_min | 35.13 | 34.49 | -0.64 |
| move.side_flips_schmitt_per_player_min | 45.88 | 41.81 | -4.06 |
| move.side_flips_speed_ge3_per_player_min | 45.25 | 45.66 | +0.41 |
| move.side_flips_speed_lt3_per_player_min | 14.03 | 13.49 | -0.55 |
| move.speed_oscillation_pct | 5.80 | 5.68 | -0.12 |
| move.turn_rate_mean_deg_per_s | 121.5 | 123.8 | +2.33 |
| pass.attempts_per_10min | 202.4 | 179.3 | -23.04 |
| pass.clearances_per_10min | 4.66 | 4.33 | -0.33 |
| pass.completion.ground_pct | 94.74 | 94.43 | -0.31 |
| pass.completion.lofted_pct | 33.92 | 34.31 | +0.38 |
| pass.completion.switch_pct | 40.56 | 49.17 | +8.61 |
| pass.completion.through_pct | 85.56 | 89.57 | +4.01 |
| pass.completion_pct | 86.43 | 86.41 | -0.02 |
| pass.forward_share_pct | 55.38 | 53.70 | -1.68 |
| pass.ground_share_pct | 53.08 | 53.22 | +0.13 |
| pass.intercepted_pct | 11.46 | 10.62 | -0.84 |
| pass.lofted_share_pct | 7.98 | 10.80 | +2.82 |
| pass.mean_length_m | 11.54 | 11.71 | +0.17 |
| pass.restart_passes_per_10min | 12.32 | 11.17 | -1.16 |
| pass.switch_share_pct | 1.85 | 2.24 | +0.39 |
| pass.through_share_pct | 38.94 | 35.98 | -2.96 |
| press.closing_down_mean_s | 0.28 | 0.33 | +0.05 |
| press.closing_down_median_s | 0.07 | 0.09 | +0.03 |
| press.closing_down_unpressed_pct | 42.34 | 41.37 | -0.96 |
| press.pressure_share_pct | 34.68 | 35.20 | +0.51 |
| press.receptions_per_10min | 235.7 | 204.2 | -31.52 |
| punish.goal_pct_of_high_turnovers | 10.83 | 14.03 | +3.19 |
| punish.goals_within_10s_per_10min | 1.50 | 1.50 | +0.00 |
| punish.high_turnovers_won_per_10min | 13.82 | 11.33 | -2.49 |
| punish.shot_pct_of_high_turnovers | 39.53 | 43.66 | +4.13 |
| punish.shots_within_10s_per_10min | 5.33 | 5.67 | +0.34 |
| ref.advantages_played | 0.83 | 0 | -0.83 |
| ref.blue_cards | 0 | 0 | +0.00 |
| ref.fouls | 1.83 | 0.33 | -1.50 |
| ref.fouls.challenge_per_10min | 1.83 | 0.17 | -1.67 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.holding_pushing_per_10min | 0 | 0 | +0.00 |
| ref.fouls.impeding_per_10min | 0 | 0.17 | +0.17 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 1.83 | 0.33 | -1.50 |
| ref.fouls_per_yellow | 2 | n/a | n/a |
| ref.keeper_8s | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0 | 0 | +0.00 |
| ref.penalties_conceded | 0 | 0 | +0.00 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0.17 | 0 | -0.17 |
| ref.yellow_cards_per_10min | 0.17 | 0 | -0.17 |
| shape.attacking.anchor_dist_m.defender | 6.02 | 6.02 | +0.00 |
| shape.attacking.anchor_dist_m.forward | 12.86 | 13.56 | +0.70 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.14 | 1.14 | -0.00 |
| shape.attacking.anchor_dist_m.midfielder | 14.99 | 14.98 | -0.01 |
| shape.attacking.anchor_dist_shape_m.defender | 6.31 | 6.84 | +0.53 |
| shape.attacking.anchor_dist_shape_m.forward | 9.48 | 9.42 | -0.06 |
| shape.attacking.anchor_dist_shape_m.midfielder | 9.92 | 9.00 | -0.92 |
| shape.attacking.bbox_area_m2 | 344.1 | 401.7 | +57.61 |
| shape.attacking.bbox_depth_m | 21.48 | 23.31 | +1.83 |
| shape.attacking.bbox_width_m | 15.79 | 16.59 | +0.80 |
| shape.attacking.length_m | 21.48 | 23.31 | +1.83 |
| shape.attacking.nearest_mate_mean_m | 10.79 | 11.75 | +0.96 |
| shape.attacking.nearest_mate_p10_m | 3.67 | 4.09 | +0.42 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 9.86 | 10.58 | +0.72 |
| shape.attacking.width_m | 15.79 | 16.59 | +0.80 |
| shape.defending.anchor_dist_m.defender | 6.64 | 6.84 | +0.20 |
| shape.defending.anchor_dist_m.forward | 15.63 | 16.80 | +1.18 |
| shape.defending.anchor_dist_m.goalkeeper | 1.31 | 1.49 | +0.18 |
| shape.defending.anchor_dist_m.midfielder | 13.76 | 14.29 | +0.52 |
| shape.defending.anchor_dist_shape_m.defender | 8.04 | 8.36 | +0.32 |
| shape.defending.anchor_dist_shape_m.forward | 9.87 | 9.71 | -0.16 |
| shape.defending.anchor_dist_shape_m.midfielder | 8.77 | 8.56 | -0.21 |
| shape.defending.bbox_area_m2 | 269.6 | 275.6 | +6.03 |
| shape.defending.bbox_depth_m | 16.59 | 16.63 | +0.04 |
| shape.defending.bbox_width_m | 16.03 | 16.05 | +0.01 |
| shape.defending.length_m | 16.59 | 16.63 | +0.04 |
| shape.defending.line_x_std_m | 5.15 | 5.08 | -0.07 |
| shape.defending.line_x_variance_m2 | 43.17 | 44.66 | +1.49 |
| shape.defending.nearest_mate_mean_m | 9.68 | 9.67 | -0.01 |
| shape.defending.nearest_mate_p10_m | 4.01 | 3.96 | -0.05 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 68.37 | 63.24 | -5.13 |
| shape.defending.stretch_m | 8.53 | 8.52 | -0.01 |
| shape.defending.swarm2_pct | 0.60 | 1.58 | +0.98 |
| shape.defending.swarm3_pct | 0 | 0.01 | +0.01 |
| shape.defending.width_m | 16.03 | 16.05 | +0.01 |
| shot.count | 14.17 | 14 | -0.17 |
| shot.goals_per_shot | 0.20 | 0.18 | -0.02 |
| shot.mean_distance_m | 9.98 | 9.68 | -0.30 |
| shot.outside_box_pct | 16.92 | 18.87 | +1.95 |
| shot.penalties | 0 | 0 | +0.00 |
| shot.per_10min | 14.16 | 14 | -0.16 |
| shot.sot_pct | 52.83 | 51.72 | -1.11 |
| shot.xg | 2.98 | 3.09 | +0.10 |
| shot.xg_per_10min | 2.98 | 3.09 | +0.11 |
| shot.xg_per_shot | 0.21 | 0.22 | +0.01 |
| support.carrier_pct_of_open_play | 22.25 | 19.82 | -2.43 |
| support.cluster_pct | 4.59 | 3.68 | -0.90 |
| support.depth_m | 22.42 | 23.00 | +0.58 |
| support.forward_options_mean | 0.22 | 0.23 | +0.01 |
| support.nearest_option_dist_m | 12.14 | 12.33 | +0.19 |
| support.open_options_mean | 1.16 | 1.13 | -0.03 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 62.01 | 60.49 | -1.52 |
| support.passes_completed_tracked | 172 | 150.5 | -21.50 |
| support.release_pass_completed_pct | 61.15 | 69.06 | +7.90 |
| support.releases_per_10min | 24.65 | 16.83 | -7.82 |
| support.run_abandon_per_10min | 0 | 0.17 | +0.17 |
| support.runs_in_behind_per_10min | 4.66 | 2.83 | -1.83 |
| support.ticks_with_le1_option_pct | 60.56 | 62.99 | +2.42 |
| support.width_m | 15.31 | 16.01 | +0.71 |
| trans.count_per_10min | 44.80 | 34.83 | -9.97 |
| trans.counterpress_pct | 56.35 | 51.30 | -5.04 |
| trans.forward_recovery_speed_mps_0_5s | 6.37 | 6.46 | +0.09 |
| trans.forward_sprint_share_0_5s | 58.34 | 59.65 | +1.30 |
| trans.forward_sprint_share_0_5s_7mps | 46.64 | 48.34 | +1.70 |
| trans.forwards_staying_high_mean | 0.83 | 0.70 | -0.13 |
| trans.in_shape_at_turnover_pct | 51.88 | 47.69 | -4.18 |
| trans.mid_recovery_speed_mps_0_5s | 6.37 | 6.35 | -0.02 |
| trans.mid_sprint_share_0_5s | 58.59 | 58.75 | +0.16 |
| trans.mid_sprint_share_0_5s_7mps | 49.47 | 48.49 | -0.98 |
| trans.outfield_stamina_end_permille | 967.7 | 897.7 | -69.96 |
| trans.pct_outfield_behind_ball_at_3s | 65.71 | 68.40 | +2.68 |
| trans.pct_outfield_behind_ball_at_6s | 65.59 | 69.90 | +4.31 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 17.23 | 15.75 | -1.48 |
| trans.time_to_shape_s | 0.55 | 0.75 | +0.20 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 26.87 | 25.58 | -1.29 |
| trans.time_to_shape_static_s | 0.62 | 0.87 | +0.25 |

Final hashes identical to baseline: false

## 5v5 professional vs world_class (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 10.83 | 12 | +1.17 |
| aerial.headers_clear | 0.83 | 1.83 | +1.00 |
| aerial.headers_pass | 7.67 | 7 | -0.67 |
| aerial.headers_shot | 2.33 | 3.17 | +0.83 |
| aerial.jumps_gk | 9.50 | 8.17 | -1.33 |
| aerial.jumps_outfield | 28.83 | 26 | -2.83 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.07 | 0.07 | +0.00 |
| collision.any.depth_mean_m | 0.07 | 0.05 | -0.03 |
| collision.any.events_per_min | 0.03 | 0.13 | +0.10 |
| collision.any.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.any.stuck_pairs | 0 | 0 | +0.00 |
| collision.any.ticks_gt1cm_per_min | 0.03 | 0.07 | +0.03 |
| collision.any.ticks_per_min | 0.03 | 0.13 | +0.10 |
| collision.correction_vel_corrected_p50_mps | 0.38 | 0.36 | -0.02 |
| collision.correction_vel_corrected_p99_mps | 12.68 | 12.51 | -0.17 |
| collision.correction_vel_corrected_pct | 0.13 | 0.13 | -0.00 |
| collision.correction_vel_max_mps | 13.16 | 13.24 | +0.09 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.08 | 0.08 | -0.00 |
| collision.opponent.depth_max_m | 0 | 0.00 | +0.00 |
| collision.opponent.depth_mean_m | 0 | 0.00 | +0.00 |
| collision.opponent.events_per_min | 0 | 0.07 | +0.07 |
| collision.opponent.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.opponent.stuck_pairs | 0 | 0 | +0.00 |
| collision.opponent.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.opponent.ticks_per_min | 0 | 0.07 | +0.07 |
| collision.teammate.depth_max_m | 0.04 | 0.04 | +0.00 |
| collision.teammate.depth_mean_m | 0.04 | 0.02 | -0.01 |
| collision.teammate.events_per_min | 0.02 | 0.03 | +0.02 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0.02 | 0.03 | +0.02 |
| collision.teammate.ticks_per_min | 0.02 | 0.05 | +0.03 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 0 | 0 | +0.00 |
| collisions.depth.max_cm | 7.33 | 7.45 | +0.12 |
| collisions.depth.mean_cm | 22.00 | 7.10 | -14.90 |
| collisions.depth.onset_closing_speed_mean_mps | n/a | 2.85 | n/a |
| collisions.depth.onset_closing_speed_shallow_mean_mps | n/a | 2.85 | n/a |
| collisions.depth.restart_onset_episodes_per_10min | 0.33 | 0.33 | +0.00 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | +0.00 |
| collisions.depth.ticks_gt5cm_per_10min | 0.33 | 0.67 | +0.33 |
| contact.carrier_episodes_per_10min | 18.50 | 19.31 | +0.81 |
| contact.controlled_player_episodes_per_10min | 87.17 | 90.72 | +3.56 |
| contact.episodes_per_10min | 126.7 | 132.2 | +5.51 |
| contact.initiated_per_10min | 63.33 | 66.09 | +2.75 |
| contact.off_ball_episodes_per_10min | 89.67 | 93.56 | +3.90 |
| coord.cruise_over72_pct | 35.20 | 36.78 | +1.58 |
| coord.dual_chaser_pct_of_loose | 22.17 | 23.48 | +1.32 |
| coord.dual_chaser_ticks_per_min | 428.4 | 463.1 | +34.70 |
| coord.engagers3_pct_of_carrier_ticks | 0.12 | 0.18 | +0.07 |
| coord.engagers3_ticks_per_min | 1 | 1.42 | +0.42 |
| coord.mark_steal_per_defender_min | 0.23 | 0.17 | -0.06 |
| coord.max_simultaneous_chasers | 4.17 | 4.33 | +0.17 |
| def.interception_events_per_10min | 17.33 | 20.64 | +3.30 |
| def.interceptions_per_10min | 19 | 21.30 | +2.30 |
| def.tackle_attempts_per_10min | 32 | 37.61 | +5.61 |
| def.tackle_success_pct | 63.04 | 61.30 | -1.74 |
| def.tackles_won_per_10min | 20 | 23.14 | +3.14 |
| gk.catch_share_pct | 48.16 | 39.53 | -8.63 |
| gk.catches | 4 | 3.17 | -0.83 |
| gk.claims_non_save | 0.33 | 0.83 | +0.50 |
| gk.dive.count | 12.67 | 11.67 | -1.00 |
| gk.dive.down_max_ticks | 33.17 | 35.83 | +2.67 |
| gk.dive.down_mean_ticks | 17.99 | 17.09 | -0.90 |
| gk.dive.duration_max_ticks | 45 | 49.67 | +4.67 |
| gk.dive.duration_mean_ticks | 26.88 | 31.05 | +4.18 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0 | 0 | +0.00 |
| gk.dive.in_goal_scored_pct | 18.32 | 13.41 | -4.91 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 128 | 138.5 | +10.46 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 154 | 169.4 | +15.39 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 24.17 | 25.13 | +0.97 |
| gk.dive.live_ball_down_ticks | 178.2 | 194.8 | +16.67 |
| gk.dive.live_ball_down_ticks_per_10min | 178.2 | 194.5 | +16.36 |
| gk.dive.per_10min | 12.67 | 11.65 | -1.02 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 54.43 | 61.57 | +7.14 |
| gk.excursion_mean_s | 0.36 | 0.06 | -0.29 |
| gk.excursions_gt1s_per_10min | 0.17 | 0 | -0.17 |
| gk.gathers | 4.33 | 4 | -0.33 |
| gk.goals_conceded | 3.67 | 4 | +0.33 |
| gk.goals_conceded_gk_gt3m_off_line | 2.17 | 2.33 | +0.17 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.94 | 1.74 | -0.21 |
| gk.hands.hold_mean_s | 1.53 | 1.33 | -0.20 |
| gk.hands.holds | 4.33 | 3.67 | -0.67 |
| gk.line_dist_at_conceded_shot_mean_m | 3.05 | 2.66 | -0.39 |
| gk.line_dist_max_m | 5.74 | 5.46 | -0.29 |
| gk.line_dist_mean_m | 3.08 | 3.07 | -0.01 |
| gk.parries | 3.50 | 4.17 | +0.67 |
| gk.parry_central_rest_pct | 0 | 2.08 | +2.08 |
| gk.pct_outside_6yd | 0.06 | 0.01 | -0.05 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0.17 | 0.33 | +0.17 |
| gk.rush_count | 0.50 | 0.17 | -0.33 |
| gk.rush_per_10min | 0.50 | 0.17 | -0.33 |
| gk.saves | 8.67 | 8.83 | +0.17 |
| gk.tips_over | 1.17 | 1.50 | +0.33 |
| match.fouls | 1 | 1.83 | +0.83 |
| match.goals | 3.67 | 4 | +0.33 |
| match.offsides | 0.17 | 0.17 | +0.00 |
| match.passes_completed_pct | 88.18 | 87.75 | -0.42 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 18.67 | 16.83 | -1.83 |
| match.shots_on_target | 9.67 | 9.67 | -0.00 |
| move.accel_from_pos_mean_mps2 | 14.50 | 14.60 | +0.09 |
| move.accel_gt10_pct | 49.30 | 49.58 | +0.28 |
| move.accel_mean_mps2 | 14.39 | 14.48 | +0.09 |
| move.class_time_pct.0 | 12.70 | 12.81 | +0.11 |
| move.class_time_pct.1 | 7.41 | 7.63 | +0.22 |
| move.class_time_pct.2 | 62.24 | 62.31 | +0.07 |
| move.class_time_pct.3 | 17.65 | 17.25 | -0.40 |
| move.dspeed_max_mps_per_tick | 6.58 | 6.80 | +0.22 |
| move.heading_change_p95_deg_per_tick_gt3mps | 5.13 | 5.15 | +0.02 |
| move.heading_change_pct.0_10 | 97.27 | 97.20 | -0.08 |
| move.heading_change_pct.10_45 | 2.71 | 2.79 | +0.08 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | +0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 15.13 | 16.09 | +0.96 |
| move.lateral_accel_mean_mps2 | 9.64 | 9.65 | +0.01 |
| move.reversals_per_player_min | 0.02 | 0.03 | +0.01 |
| move.side_flips_by_class.0_per_player_min | 113.3 | 117.0 | +3.69 |
| move.side_flips_by_class.0_share_pct | 41.16 | 40.88 | -0.28 |
| move.side_flips_by_class.1_per_player_min | 32.54 | 35.78 | +3.24 |
| move.side_flips_by_class.1_share_pct | 7.01 | 7.44 | +0.43 |
| move.side_flips_by_class.2_per_player_min | 24.22 | 25.28 | +1.06 |
| move.side_flips_by_class.2_share_pct | 43.09 | 42.91 | -0.19 |
| move.side_flips_by_class.3_per_player_min | 17.35 | 18.67 | +1.32 |
| move.side_flips_by_class.3_share_pct | 8.74 | 8.78 | +0.04 |
| move.side_flips_cause.desired_per_player_min | 15.95 | 16.57 | +0.62 |
| move.side_flips_cause.filter_per_player_min | 15.37 | 16.15 | +0.78 |
| move.side_flips_cause.limiter_per_player_min | 1.60 | 1.60 | -0.01 |
| move.side_flips_cause.sampler_per_player_min | 2.07 | 2.37 | +0.30 |
| move.side_flips_per_player_min | 34.99 | 36.69 | +1.69 |
| move.side_flips_schmitt_per_player_min | 45.33 | 46.41 | +1.08 |
| move.side_flips_speed_ge3_per_player_min | 45.09 | 46.94 | +1.85 |
| move.side_flips_speed_lt3_per_player_min | 14.08 | 15.26 | +1.17 |
| move.speed_oscillation_pct | 5.79 | 5.90 | +0.10 |
| move.turn_rate_mean_deg_per_s | 122.0 | 122.8 | +0.73 |
| pass.attempts_per_10min | 195.8 | 205.9 | +10.06 |
| pass.clearances_per_10min | 3.33 | 4.33 | +0.99 |
| pass.completion.ground_pct | 94.32 | 93.23 | -1.09 |
| pass.completion.lofted_pct | 43.91 | 38.95 | -4.96 |
| pass.completion.switch_pct | 67.78 | 56.94 | -10.83 |
| pass.completion.through_pct | 89.37 | 89.52 | +0.15 |
| pass.completion_pct | 87.33 | 86.44 | -0.89 |
| pass.forward_share_pct | 54.80 | 53.46 | -1.34 |
| pass.ground_share_pct | 52.91 | 50.89 | -2.01 |
| pass.intercepted_pct | 10.04 | 10.62 | +0.59 |
| pass.lofted_share_pct | 10.02 | 9.48 | -0.54 |
| pass.mean_length_m | 11.65 | 11.24 | -0.41 |
| pass.restart_passes_per_10min | 13.50 | 13.81 | +0.31 |
| pass.switch_share_pct | 1.37 | 1.57 | +0.19 |
| pass.through_share_pct | 37.07 | 39.63 | +2.56 |
| press.closing_down_mean_s | 0.32 | 0.28 | -0.04 |
| press.closing_down_median_s | 0.08 | 0.05 | -0.03 |
| press.closing_down_unpressed_pct | 40.49 | 43.24 | +2.75 |
| press.pressure_share_pct | 33.06 | 34.62 | +1.56 |
| press.receptions_per_10min | 226.8 | 237.0 | +10.19 |
| punish.goal_pct_of_high_turnovers | 12.31 | 9.41 | -2.90 |
| punish.goals_within_10s_per_10min | 1.67 | 1.66 | -0.00 |
| punish.high_turnovers_won_per_10min | 12.67 | 16.47 | +3.81 |
| punish.shot_pct_of_high_turnovers | 40.35 | 50.26 | +9.91 |
| punish.shots_within_10s_per_10min | 6.17 | 9.16 | +2.99 |
| ref.advantages_played | 0.33 | 1.33 | +1.00 |
| ref.blue_cards | 0 | 0.17 | +0.17 |
| ref.fouls | 1 | 1.83 | +0.83 |
| ref.fouls.challenge_per_10min | 0.67 | 1.00 | +0.33 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.holding_pushing_per_10min | 0 | 0.17 | +0.17 |
| ref.fouls.impeding_per_10min | 0.33 | 0.67 | +0.33 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 1 | 1.83 | +0.83 |
| ref.fouls_per_yellow | 1 | 2 | +1.00 |
| ref.keeper_8s | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0.17 | 0.67 | +0.50 |
| ref.penalties_conceded | 0.17 | 0.67 | +0.50 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0.33 | 0.33 | +0.00 |
| ref.yellow_cards_per_10min | 0.33 | 0.33 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 6.06 | 6.43 | +0.36 |
| shape.attacking.anchor_dist_m.forward | 12.92 | 13.17 | +0.25 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.15 | 1.13 | -0.02 |
| shape.attacking.anchor_dist_m.midfielder | 15.01 | 16.23 | +1.23 |
| shape.attacking.anchor_dist_shape_m.defender | 6.44 | 6.61 | +0.17 |
| shape.attacking.anchor_dist_shape_m.forward | 9.16 | 9.37 | +0.22 |
| shape.attacking.anchor_dist_shape_m.midfielder | 9.70 | 11.13 | +1.44 |
| shape.attacking.bbox_area_m2 | 360.4 | 335.1 | -25.32 |
| shape.attacking.bbox_depth_m | 21.81 | 21.39 | -0.42 |
| shape.attacking.bbox_width_m | 16.16 | 15.38 | -0.78 |
| shape.attacking.length_m | 21.81 | 21.39 | -0.42 |
| shape.attacking.nearest_mate_mean_m | 10.96 | 10.67 | -0.29 |
| shape.attacking.nearest_mate_p10_m | 3.73 | 3.64 | -0.09 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 10.07 | 9.77 | -0.30 |
| shape.attacking.width_m | 16.16 | 15.38 | -0.78 |
| shape.defending.anchor_dist_m.defender | 6.77 | 6.96 | +0.19 |
| shape.defending.anchor_dist_m.forward | 15.98 | 15.85 | -0.14 |
| shape.defending.anchor_dist_m.goalkeeper | 1.33 | 1.33 | +0.01 |
| shape.defending.anchor_dist_m.midfielder | 13.68 | 14.90 | +1.22 |
| shape.defending.anchor_dist_shape_m.defender | 8.12 | 8.26 | +0.14 |
| shape.defending.anchor_dist_shape_m.forward | 9.55 | 9.69 | +0.14 |
| shape.defending.anchor_dist_shape_m.midfielder | 8.36 | 9.85 | +1.49 |
| shape.defending.bbox_area_m2 | 277.2 | 271.5 | -5.73 |
| shape.defending.bbox_depth_m | 16.76 | 16.52 | -0.24 |
| shape.defending.bbox_width_m | 16.12 | 16.04 | -0.08 |
| shape.defending.length_m | 16.76 | 16.52 | -0.24 |
| shape.defending.line_x_std_m | 5.13 | 5.25 | +0.12 |
| shape.defending.line_x_variance_m2 | 43.30 | 46.30 | +3.00 |
| shape.defending.nearest_mate_mean_m | 9.80 | 9.73 | -0.07 |
| shape.defending.nearest_mate_p10_m | 3.99 | 3.76 | -0.23 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 67.81 | 67.67 | -0.13 |
| shape.defending.stretch_m | 8.62 | 8.55 | -0.07 |
| shape.defending.swarm2_pct | 0.79 | 1.14 | +0.35 |
| shape.defending.swarm3_pct | 0 | 0.01 | +0.01 |
| shape.defending.width_m | 16.12 | 16.04 | -0.08 |
| shot.count | 18.67 | 16.83 | -1.83 |
| shot.goals_per_shot | 0.20 | 0.22 | +0.02 |
| shot.mean_distance_m | 9.90 | 9.76 | -0.14 |
| shot.outside_box_pct | 18.55 | 21.38 | +2.83 |
| shot.penalties | 0.17 | 0.67 | +0.50 |
| shot.per_10min | 18.67 | 16.81 | -1.86 |
| shot.sot_pct | 53.37 | 51.68 | -1.69 |
| shot.xg | 4.15 | 4.09 | -0.07 |
| shot.xg_per_10min | 4.15 | 4.08 | -0.07 |
| shot.xg_per_shot | 0.22 | 0.24 | +0.02 |
| support.carrier_pct_of_open_play | 22.06 | 21.72 | -0.34 |
| support.cluster_pct | 4.82 | 4.77 | -0.05 |
| support.depth_m | 22.87 | 22.53 | -0.33 |
| support.forward_options_mean | 0.22 | 0.20 | -0.01 |
| support.nearest_option_dist_m | 12.60 | 12.54 | -0.05 |
| support.open_options_mean | 1.12 | 1.12 | -0.00 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 61.98 | 61.88 | -0.11 |
| support.passes_completed_tracked | 167 | 174.3 | +7.33 |
| support.release_pass_completed_pct | 67.03 | 63.20 | -3.83 |
| support.releases_per_10min | 19.67 | 18.48 | -1.19 |
| support.run_abandon_per_10min | 0.17 | 0 | -0.17 |
| support.runs_in_behind_per_10min | 3.33 | 3.99 | +0.66 |
| support.ticks_with_le1_option_pct | 63.29 | 63.37 | +0.08 |
| support.width_m | 15.53 | 14.92 | -0.61 |
| trans.count_per_10min | 39.17 | 41.11 | +1.94 |
| trans.counterpress_pct | 54.31 | 61.25 | +6.94 |
| trans.forward_recovery_speed_mps_0_5s | 6.24 | 6.27 | +0.03 |
| trans.forward_sprint_share_0_5s | 56.38 | 55.53 | -0.85 |
| trans.forward_sprint_share_0_5s_7mps | 43.59 | 44.04 | +0.44 |
| trans.forwards_staying_high_mean | 0.81 | 0.81 | +0.00 |
| trans.in_shape_at_turnover_pct | 50.96 | 52.05 | +1.09 |
| trans.mid_recovery_speed_mps_0_5s | 6.15 | 6.18 | +0.04 |
| trans.mid_sprint_share_0_5s | 55.27 | 56.12 | +0.85 |
| trans.mid_sprint_share_0_5s_7mps | 45.01 | 46.65 | +1.64 |
| trans.outfield_stamina_end_permille | 979.3 | 975.8 | -3.50 |
| trans.pct_outfield_behind_ball_at_3s | 68.00 | 65.08 | -2.92 |
| trans.pct_outfield_behind_ball_at_6s | 66.97 | 62.02 | -4.95 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 16.02 | 15.25 | -0.77 |
| trans.time_to_shape_s | 0.54 | 0.64 | +0.10 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 29.98 | 26.63 | -3.35 |
| trans.time_to_shape_static_s | 0.56 | 0.78 | +0.23 |

Final hashes identical to baseline: false

## 5v5 legendary vs world_class (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 12.67 | 13.33 | +0.67 |
| aerial.headers_clear | 1.17 | 2.50 | +1.33 |
| aerial.headers_pass | 8.50 | 7.67 | -0.83 |
| aerial.headers_shot | 3 | 3.17 | +0.17 |
| aerial.jumps_gk | 7.33 | 6.83 | -0.50 |
| aerial.jumps_outfield | 27.33 | 27.33 | +0.00 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.01 | 0.15 | +0.14 |
| collision.any.depth_mean_m | 0.00 | 0.10 | +0.09 |
| collision.any.events_per_min | 0.13 | 0.17 | +0.03 |
| collision.any.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.any.stuck_pairs | 0 | 0 | +0.00 |
| collision.any.ticks_gt1cm_per_min | 0.23 | 0.07 | -0.17 |
| collision.any.ticks_per_min | 0.33 | 0.17 | -0.17 |
| collision.correction_vel_corrected_p50_mps | 0.40 | 0.32 | -0.08 |
| collision.correction_vel_corrected_p99_mps | 12.78 | 12.11 | -0.68 |
| collision.correction_vel_corrected_pct | 0.12 | 0.18 | +0.05 |
| collision.correction_vel_max_mps | 14.27 | 13.85 | -0.42 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.08 | 0.10 | +0.02 |
| collision.opponent.depth_max_m | 0.01 | 0.00 | -0.01 |
| collision.opponent.depth_mean_m | 0.00 | 0.00 | -0.00 |
| collision.opponent.events_per_min | 0.07 | 0.10 | +0.03 |
| collision.opponent.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.opponent.stuck_pairs | 0 | 0 | +0.00 |
| collision.opponent.ticks_gt1cm_per_min | 0.20 | 0 | -0.20 |
| collision.opponent.ticks_per_min | 0.33 | 0.10 | -0.23 |
| collision.teammate.depth_max_m | 0.00 | 0.07 | +0.07 |
| collision.teammate.depth_mean_m | 0.00 | 0.07 | +0.07 |
| collision.teammate.events_per_min | 0.03 | 0.03 | +0.00 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0.12 | 0.03 | -0.08 |
| collision.teammate.ticks_per_min | 0.17 | 0.03 | -0.13 |
| collisions.depth.carrier_episode_mean_ticks | 5 | 1.50 | -3.50 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 0 | 0 | +0.00 |
| collisions.depth.max_cm | 0.78 | 14.73 | +13.95 |
| collisions.depth.mean_cm | 1.36 | 9.90 | +8.54 |
| collisions.depth.onset_closing_speed_mean_mps | 3.09 | 4.44 | +1.35 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 3.09 | 4.44 | +1.35 |
| collisions.depth.restart_onset_episodes_per_10min | 0 | 0.67 | +0.67 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0 | 0.67 | +0.67 |
| collisions.depth.ticks_gt5cm_per_10min | 0 | 0.67 | +0.67 |
| contact.carrier_episodes_per_10min | 17.62 | 28.33 | +10.71 |
| contact.controlled_player_episodes_per_10min | 78.96 | 116.2 | +37.20 |
| contact.episodes_per_10min | 108.7 | 167.0 | +58.27 |
| contact.initiated_per_10min | 54.36 | 83.50 | +29.14 |
| contact.off_ball_episodes_per_10min | 73.48 | 110.3 | +36.85 |
| coord.cruise_over72_pct | 36.61 | 36.88 | +0.27 |
| coord.dual_chaser_pct_of_loose | 22.85 | 22.23 | -0.62 |
| coord.dual_chaser_ticks_per_min | 451.9 | 456.3 | +4.41 |
| coord.engagers3_pct_of_carrier_ticks | 0.16 | 1.28 | +1.12 |
| coord.engagers3_ticks_per_min | 1.30 | 10.00 | +8.70 |
| coord.mark_steal_per_defender_min | 0.28 | 0.25 | -0.03 |
| coord.max_simultaneous_chasers | 4.50 | 4.83 | +0.33 |
| def.interception_events_per_10min | 15.96 | 17.50 | +1.54 |
| def.interceptions_per_10min | 20.78 | 18.50 | -2.28 |
| def.tackle_attempts_per_10min | 33.41 | 43.33 | +9.92 |
| def.tackle_success_pct | 66.53 | 66.91 | +0.37 |
| def.tackles_won_per_10min | 21.94 | 29.17 | +7.22 |
| gk.catch_share_pct | 59.49 | 37.97 | -21.52 |
| gk.catches | 3.67 | 2.50 | -1.17 |
| gk.claims_non_save | 0.67 | 0.50 | -0.17 |
| gk.dive.count | 9.83 | 8.33 | -1.50 |
| gk.dive.down_max_ticks | 45.17 | 35.50 | -9.67 |
| gk.dive.down_mean_ticks | 22.37 | 19.13 | -3.24 |
| gk.dive.duration_max_ticks | 67.17 | 47.67 | -19.50 |
| gk.dive.duration_mean_ticks | 35.13 | 28.02 | -7.11 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0 | 0 | +0.00 |
| gk.dive.in_goal_scored_pct | 23.64 | 13.43 | -10.21 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 90.08 | 99.17 | +9.08 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 108.0 | 110.8 | +2.80 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 11.29 | 17.67 | +6.37 |
| gk.dive.live_ball_down_ticks | 119.7 | 128.5 | +8.83 |
| gk.dive.live_ball_down_ticks_per_10min | 119.3 | 128.5 | +9.17 |
| gk.dive.per_10min | 9.80 | 8.33 | -1.47 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 70.32 | 58.22 | -12.10 |
| gk.excursion_mean_s | 0.15 | 0.08 | -0.07 |
| gk.excursions_gt1s_per_10min | 0 | 0 | +0.00 |
| gk.gathers | 4.33 | 3 | -1.33 |
| gk.goals_conceded | 3.83 | 2.33 | -1.50 |
| gk.goals_conceded_gk_gt3m_off_line | 2.50 | 1.67 | -0.83 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.90 | 1.78 | -0.12 |
| gk.hands.hold_mean_s | 1.24 | 1.53 | +0.29 |
| gk.hands.holds | 4.17 | 2.50 | -1.67 |
| gk.line_dist_at_conceded_shot_mean_m | 2.99 | 2.81 | -0.18 |
| gk.line_dist_max_m | 5.59 | 5.28 | -0.31 |
| gk.line_dist_mean_m | 3.08 | 3.06 | -0.02 |
| gk.parries | 1.67 | 4.67 | +3.00 |
| gk.parry_central_rest_pct | 0 | 2.38 | +2.38 |
| gk.pct_outside_6yd | 0.04 | 0.01 | -0.02 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0 | 0 | +0.00 |
| gk.rush_count | 0.50 | 0.17 | -0.33 |
| gk.rush_per_10min | 0.50 | 0.17 | -0.33 |
| gk.saves | 6 | 7.50 | +1.50 |
| gk.tips_over | 0.67 | 0.33 | -0.33 |
| match.fouls | 1.50 | 1.83 | +0.33 |
| match.goals | 3.83 | 2.33 | -1.50 |
| match.offsides | 0.17 | 0.17 | +0.00 |
| match.passes_completed_pct | 90.53 | 89.04 | -1.49 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 15 | 13.67 | -1.33 |
| match.shots_on_target | 7.67 | 8.33 | +0.67 |
| move.accel_from_pos_mean_mps2 | 14.43 | 14.74 | +0.31 |
| move.accel_gt10_pct | 48.99 | 50.10 | +1.10 |
| move.accel_mean_mps2 | 14.30 | 14.60 | +0.30 |
| move.class_time_pct.0 | 12.75 | 13.08 | +0.33 |
| move.class_time_pct.1 | 7.21 | 8.12 | +0.91 |
| move.class_time_pct.2 | 62.38 | 62.07 | -0.31 |
| move.class_time_pct.3 | 17.65 | 16.72 | -0.93 |
| move.dspeed_max_mps_per_tick | 6.58 | 6.60 | +0.02 |
| move.heading_change_p95_deg_per_tick_gt3mps | 5.11 | 5.13 | +0.02 |
| move.heading_change_pct.0_10 | 97.21 | 97.23 | +0.02 |
| move.heading_change_pct.10_45 | 2.78 | 2.76 | -0.02 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | +0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 15.93 | 16.40 | +0.48 |
| move.lateral_accel_mean_mps2 | 9.53 | 9.71 | +0.18 |
| move.reversals_per_player_min | 0.01 | 0.01 | +0.01 |
| move.side_flips_by_class.0_per_player_min | 119.3 | 115.9 | -3.40 |
| move.side_flips_by_class.0_share_pct | 41.86 | 40.43 | -1.43 |
| move.side_flips_by_class.1_per_player_min | 34.55 | 40.49 | +5.94 |
| move.side_flips_by_class.1_share_pct | 6.84 | 8.79 | +1.94 |
| move.side_flips_by_class.2_per_player_min | 25.06 | 25.88 | +0.82 |
| move.side_flips_by_class.2_share_pct | 42.99 | 42.85 | -0.13 |
| move.side_flips_by_class.3_per_player_min | 17.11 | 17.77 | +0.66 |
| move.side_flips_by_class.3_share_pct | 8.31 | 7.93 | -0.38 |
| move.side_flips_cause.desired_per_player_min | 16.86 | 16.29 | -0.57 |
| move.side_flips_cause.filter_per_player_min | 16.02 | 16.37 | +0.34 |
| move.side_flips_cause.limiter_per_player_min | 1.40 | 2.02 | +0.62 |
| move.side_flips_cause.sampler_per_player_min | 2.08 | 2.79 | +0.71 |
| move.side_flips_per_player_min | 36.37 | 37.47 | +1.10 |
| move.side_flips_schmitt_per_player_min | 46.30 | 47.66 | +1.35 |
| move.side_flips_speed_ge3_per_player_min | 46.45 | 47.25 | +0.80 |
| move.side_flips_speed_lt3_per_player_min | 15.14 | 16.44 | +1.30 |
| move.speed_oscillation_pct | 5.87 | 6.01 | +0.14 |
| move.turn_rate_mean_deg_per_s | 121.9 | 122.7 | +0.84 |
| pass.attempts_per_10min | 206.3 | 199.5 | -6.81 |
| pass.clearances_per_10min | 4.99 | 4.67 | -0.32 |
| pass.completion.ground_pct | 96.16 | 95.95 | -0.21 |
| pass.completion.lofted_pct | 37.55 | 38.62 | +1.07 |
| pass.completion.switch_pct | 40 | 28.33 | -11.67 |
| pass.completion.through_pct | 89.42 | 89.20 | -0.22 |
| pass.completion_pct | 88.28 | 87.67 | -0.61 |
| pass.forward_share_pct | 54.39 | 53.49 | -0.90 |
| pass.ground_share_pct | 53.07 | 55.03 | +1.97 |
| pass.intercepted_pct | 10.01 | 9.29 | -0.72 |
| pass.lofted_share_pct | 9.16 | 10.50 | +1.34 |
| pass.mean_length_m | 11.51 | 11.41 | -0.09 |
| pass.restart_passes_per_10min | 12.47 | 12.50 | +0.03 |
| pass.switch_share_pct | 1.43 | 2.39 | +0.96 |
| pass.through_share_pct | 37.78 | 34.47 | -3.31 |
| press.closing_down_mean_s | 0.32 | 0.31 | -0.01 |
| press.closing_down_median_s | 0.06 | 0.06 | +0.00 |
| press.closing_down_unpressed_pct | 48.22 | 46.40 | -1.82 |
| press.pressure_share_pct | 29.05 | 33.04 | +3.99 |
| press.receptions_per_10min | 237.6 | 233.3 | -4.23 |
| punish.goal_pct_of_high_turnovers | 16.36 | 6.51 | -9.86 |
| punish.goals_within_10s_per_10min | 1.66 | 0.83 | -0.83 |
| punish.high_turnovers_won_per_10min | 11.14 | 14.00 | +2.86 |
| punish.shot_pct_of_high_turnovers | 38.28 | 36.71 | -1.56 |
| punish.shots_within_10s_per_10min | 4.49 | 5.67 | +1.18 |
| ref.advantages_played | 0.67 | 1.17 | +0.50 |
| ref.blue_cards | 0 | 0 | +0.00 |
| ref.fouls | 1.50 | 1.83 | +0.33 |
| ref.fouls.challenge_per_10min | 1.50 | 1.67 | +0.17 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.holding_pushing_per_10min | 0 | 0.17 | +0.17 |
| ref.fouls.impeding_per_10min | 0 | 0 | +0.00 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 1.50 | 1.83 | +0.34 |
| ref.keeper_8s | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0 | 0.17 | +0.17 |
| ref.penalties_conceded | 0 | 0.17 | +0.17 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0 | 0 | +0.00 |
| ref.yellow_cards_per_10min | 0 | 0 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 5.85 | 6.50 | +0.65 |
| shape.attacking.anchor_dist_m.forward | 12.63 | 13.53 | +0.90 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.13 | 1.17 | +0.04 |
| shape.attacking.anchor_dist_m.midfielder | 14.23 | 15.29 | +1.06 |
| shape.attacking.anchor_dist_shape_m.defender | 6.20 | 6.68 | +0.47 |
| shape.attacking.anchor_dist_shape_m.forward | 9.07 | 9.81 | +0.74 |
| shape.attacking.anchor_dist_shape_m.midfielder | 9.24 | 10.25 | +1.01 |
| shape.attacking.bbox_area_m2 | 351.8 | 337.0 | -14.79 |
| shape.attacking.bbox_depth_m | 21.70 | 20.53 | -1.17 |
| shape.attacking.bbox_width_m | 15.81 | 15.94 | +0.13 |
| shape.attacking.length_m | 21.70 | 20.53 | -1.17 |
| shape.attacking.nearest_mate_mean_m | 10.90 | 10.56 | -0.33 |
| shape.attacking.nearest_mate_p10_m | 3.73 | 3.39 | -0.33 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 9.91 | 9.65 | -0.26 |
| shape.attacking.width_m | 15.81 | 15.94 | +0.13 |
| shape.defending.anchor_dist_m.defender | 6.66 | 6.94 | +0.28 |
| shape.defending.anchor_dist_m.forward | 15.18 | 15.43 | +0.25 |
| shape.defending.anchor_dist_m.goalkeeper | 1.33 | 1.37 | +0.05 |
| shape.defending.anchor_dist_m.midfielder | 12.83 | 13.79 | +0.95 |
| shape.defending.anchor_dist_shape_m.defender | 7.99 | 8.41 | +0.42 |
| shape.defending.anchor_dist_shape_m.forward | 9.55 | 9.94 | +0.39 |
| shape.defending.anchor_dist_shape_m.midfielder | 7.78 | 8.87 | +1.10 |
| shape.defending.bbox_area_m2 | 268.0 | 273.3 | +5.38 |
| shape.defending.bbox_depth_m | 16.73 | 16.71 | -0.02 |
| shape.defending.bbox_width_m | 15.80 | 15.92 | +0.12 |
| shape.defending.length_m | 16.73 | 16.71 | -0.02 |
| shape.defending.line_x_std_m | 5.20 | 5.28 | +0.08 |
| shape.defending.line_x_variance_m2 | 44.59 | 46.52 | +1.92 |
| shape.defending.nearest_mate_mean_m | 9.68 | 9.64 | -0.05 |
| shape.defending.nearest_mate_p10_m | 4.07 | 3.45 | -0.61 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 67.04 | 66.73 | -0.31 |
| shape.defending.stretch_m | 8.52 | 8.57 | +0.05 |
| shape.defending.swarm2_pct | 0.82 | 3.38 | +2.56 |
| shape.defending.swarm3_pct | 0.00 | 0.07 | +0.07 |
| shape.defending.width_m | 15.80 | 15.92 | +0.12 |
| shot.count | 15 | 13.67 | -1.33 |
| shot.goals_per_shot | 0.24 | 0.18 | -0.06 |
| shot.mean_distance_m | 9.69 | 9.33 | -0.36 |
| shot.outside_box_pct | 12.78 | 13.55 | +0.77 |
| shot.penalties | 0 | 0.17 | +0.17 |
| shot.per_10min | 14.96 | 13.67 | -1.29 |
| shot.sot_pct | 48.86 | 61.46 | +12.60 |
| shot.xg | 3.33 | 3.26 | -0.07 |
| shot.xg_per_10min | 3.32 | 3.26 | -0.06 |
| shot.xg_per_shot | 0.22 | 0.24 | +0.02 |
| support.carrier_pct_of_open_play | 21.54 | 20.82 | -0.72 |
| support.cluster_pct | 4.55 | 5.97 | +1.42 |
| support.depth_m | 22.61 | 22.25 | -0.36 |
| support.forward_options_mean | 0.23 | 0.23 | -0.01 |
| support.nearest_option_dist_m | 12.24 | 12.30 | +0.06 |
| support.open_options_mean | 1.22 | 1.15 | -0.07 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 69.72 | 66.26 | -3.46 |
| support.passes_completed_tracked | 178.3 | 171.7 | -6.67 |
| support.release_pass_completed_pct | 74.68 | 66.90 | -7.77 |
| support.releases_per_10min | 20.95 | 18.17 | -2.78 |
| support.run_abandon_per_10min | 0.17 | 0 | -0.17 |
| support.runs_in_behind_per_10min | 4.82 | 4.33 | -0.49 |
| support.ticks_with_le1_option_pct | 60.20 | 62.66 | +2.46 |
| support.width_m | 14.93 | 15.52 | +0.59 |
| trans.count_per_10min | 39.24 | 41.17 | +1.93 |
| trans.counterpress_pct | 53.70 | 58.40 | +4.70 |
| trans.forward_recovery_speed_mps_0_5s | 6.34 | 6.43 | +0.09 |
| trans.forward_sprint_share_0_5s | 57.40 | 58.41 | +1.01 |
| trans.forward_sprint_share_0_5s_7mps | 46.70 | 47.40 | +0.71 |
| trans.forwards_staying_high_mean | 0.82 | 0.79 | -0.03 |
| trans.in_shape_at_turnover_pct | 64.67 | 51.51 | -13.16 |
| trans.mid_recovery_speed_mps_0_5s | 6.22 | 6.31 | +0.09 |
| trans.mid_sprint_share_0_5s | 57.16 | 58.05 | +0.89 |
| trans.mid_sprint_share_0_5s_7mps | 47.56 | 49.19 | +1.63 |
| trans.outfield_stamina_end_permille | 932.2 | 904.7 | -27.50 |
| trans.pct_outfield_behind_ball_at_3s | 63.25 | 61.85 | -1.40 |
| trans.pct_outfield_behind_ball_at_6s | 66.83 | 67.36 | +0.53 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 17.20 | 17.48 | +0.28 |
| trans.time_to_shape_s | 0.44 | 0.66 | +0.22 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 26.57 | 26.09 | -0.48 |
| trans.time_to_shape_static_s | 0.47 | 0.68 | +0.21 |

Final hashes identical to baseline: false

## 5v5 world_class vs legendary (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 12.33 | 12 | -0.33 |
| aerial.headers_clear | 0.67 | 1 | +0.33 |
| aerial.headers_pass | 9.33 | 9.17 | -0.17 |
| aerial.headers_shot | 2.33 | 1.83 | -0.50 |
| aerial.jumps_gk | 6.67 | 4.33 | -2.33 |
| aerial.jumps_outfield | 25.83 | 26 | +0.17 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0 | 0.07 | +0.07 |
| collision.any.depth_mean_m | 0 | 0.05 | +0.05 |
| collision.any.events_per_min | 0 | 0.10 | +0.10 |
| collision.any.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.any.stuck_pairs | 0 | 0 | +0.00 |
| collision.any.ticks_gt1cm_per_min | 0 | 0.07 | +0.07 |
| collision.any.ticks_per_min | 0 | 0.10 | +0.10 |
| collision.correction_vel_corrected_p50_mps | 0.41 | 0.38 | -0.04 |
| collision.correction_vel_corrected_p99_mps | 12.78 | 12.43 | -0.36 |
| collision.correction_vel_corrected_pct | 0.12 | 0.17 | +0.05 |
| collision.correction_vel_max_mps | 13.32 | 13.84 | +0.52 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.08 | 0.10 | +0.02 |
| collision.opponent.depth_max_m | 0 | 0.00 | +0.00 |
| collision.opponent.depth_mean_m | 0 | 0.00 | +0.00 |
| collision.opponent.events_per_min | 0 | 0.03 | +0.03 |
| collision.opponent.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.opponent.stuck_pairs | 0 | 0 | +0.00 |
| collision.opponent.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.opponent.ticks_per_min | 0 | 0.03 | +0.03 |
| collision.teammate.depth_max_m | 0 | 0.07 | +0.07 |
| collision.teammate.depth_mean_m | 0 | 0.07 | +0.07 |
| collision.teammate.events_per_min | 0 | 0.03 | +0.03 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0 | 0.03 | +0.03 |
| collision.teammate.ticks_per_min | 0 | 0.03 | +0.03 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 0 | 0 | +0.00 |
| collisions.depth.max_cm | 0 | 7.33 | +7.33 |
| collisions.depth.mean_cm | n/a | 14.79 | n/a |
| collisions.depth.onset_closing_speed_mean_mps | n/a | -0.02 | n/a |
| collisions.depth.onset_closing_speed_shallow_mean_mps | n/a | -0.02 | n/a |
| collisions.depth.restart_onset_episodes_per_10min | 0 | 0.67 | +0.67 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0 | 0.67 | +0.67 |
| collisions.depth.ticks_gt5cm_per_10min | 0 | 0.67 | +0.67 |
| contact.carrier_episodes_per_10min | 19.66 | 28.00 | +8.34 |
| contact.controlled_player_episodes_per_10min | 88.62 | 108.8 | +20.21 |
| contact.episodes_per_10min | 130.6 | 165.7 | +35.06 |
| contact.initiated_per_10min | 65.30 | 82.83 | +17.53 |
| contact.off_ball_episodes_per_10min | 91.28 | 109.7 | +18.37 |
| coord.cruise_over72_pct | 37.32 | 36.50 | -0.83 |
| coord.dual_chaser_pct_of_loose | 21.54 | 21.60 | +0.06 |
| coord.dual_chaser_ticks_per_min | 436.7 | 436.7 | +0.02 |
| coord.engagers3_pct_of_carrier_ticks | 0.07 | 1.17 | +1.11 |
| coord.engagers3_ticks_per_min | 0.53 | 8.98 | +8.45 |
| coord.mark_steal_per_defender_min | 0.23 | 0.23 | -0.00 |
| coord.max_simultaneous_chasers | 4.33 | 5 | +0.67 |
| def.interception_events_per_10min | 17.66 | 19.83 | +2.17 |
| def.interceptions_per_10min | 20.32 | 22.50 | +2.18 |
| def.tackle_attempts_per_10min | 38.31 | 46.83 | +8.52 |
| def.tackle_success_pct | 65.52 | 57.17 | -8.35 |
| def.tackles_won_per_10min | 25.15 | 26.66 | +1.51 |
| gk.catch_share_pct | 52.58 | 69.44 | +16.87 |
| gk.catches | 3 | 2.50 | -0.50 |
| gk.claims_non_save | 1 | 0.50 | -0.50 |
| gk.dive.count | 6.33 | 6.83 | +0.50 |
| gk.dive.down_max_ticks | 41 | 37 | -4.00 |
| gk.dive.down_mean_ticks | 19.21 | 23.46 | +4.25 |
| gk.dive.duration_max_ticks | 60 | 52.33 | -7.67 |
| gk.dive.duration_mean_ticks | 33.05 | 32.76 | -0.30 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0.17 | 0 | -0.17 |
| gk.dive.in_goal_scored_pct | 8.19 | 26.13 | +17.94 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 72.31 | 64.99 | -7.31 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 84.47 | 69.66 | -14.81 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 11.16 | 14.17 | +3.00 |
| gk.dive.live_ball_down_ticks | 95.67 | 83.83 | -11.83 |
| gk.dive.live_ball_down_ticks_per_10min | 95.63 | 83.83 | -11.80 |
| gk.dive.per_10min | 6.33 | 6.83 | +0.50 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 65.65 | 66.58 | +0.92 |
| gk.excursion_mean_s | 0.41 | 0.04 | -0.38 |
| gk.excursions_gt1s_per_10min | 0.17 | 0 | -0.17 |
| gk.gathers | 3.83 | 3 | -0.83 |
| gk.goals_conceded | 2.17 | 3.67 | +1.50 |
| gk.goals_conceded_gk_gt3m_off_line | 1.33 | 2.33 | +1.00 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.92 | 2.03 | +0.11 |
| gk.hands.hold_mean_s | 1.36 | 1.68 | +0.32 |
| gk.hands.holds | 3.33 | 2.50 | -0.83 |
| gk.line_dist_at_conceded_shot_mean_m | 2.72 | 3.22 | +0.50 |
| gk.line_dist_max_m | 6.14 | 5.40 | -0.74 |
| gk.line_dist_mean_m | 3.08 | 3.08 | +0.01 |
| gk.parries | 2.50 | 1.17 | -1.33 |
| gk.parry_central_rest_pct | 0 | 0 | +0.00 |
| gk.pct_outside_6yd | 0.08 | 0.01 | -0.07 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0.33 | 0.17 | -0.17 |
| gk.rush_count | 0.67 | 0.17 | -0.50 |
| gk.rush_per_10min | 0.67 | 0.17 | -0.50 |
| gk.saves | 6 | 3.83 | -2.17 |
| gk.tips_over | 0.50 | 0.17 | -0.33 |
| match.fouls | 1.17 | 0.83 | -0.33 |
| match.goals | 2.17 | 3.67 | +1.50 |
| match.offsides | 0.17 | 0.33 | +0.17 |
| match.passes_completed_pct | 88.38 | 86.85 | -1.54 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 12.67 | 10.33 | -2.33 |
| match.shots_on_target | 6 | 6.83 | +0.83 |
| move.accel_from_pos_mean_mps2 | 14.67 | 14.72 | +0.05 |
| move.accel_gt10_pct | 49.83 | 50.07 | +0.25 |
| move.accel_mean_mps2 | 14.53 | 14.59 | +0.06 |
| move.class_time_pct.0 | 12.78 | 12.92 | +0.13 |
| move.class_time_pct.1 | 7.30 | 8.20 | +0.90 |
| move.class_time_pct.2 | 62.81 | 61.94 | -0.87 |
| move.class_time_pct.3 | 17.11 | 16.94 | -0.16 |
| move.dspeed_max_mps_per_tick | 6.38 | 6.65 | +0.27 |
| move.heading_change_p95_deg_per_tick_gt3mps | 5.14 | 5.15 | +0.01 |
| move.heading_change_pct.0_10 | 97.12 | 97.15 | +0.03 |
| move.heading_change_pct.10_45 | 2.87 | 2.84 | -0.03 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | +0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | -0.00 |
| move.heading_sign_flips_per_player_min | 16.24 | 16.76 | +0.53 |
| move.lateral_accel_mean_mps2 | 9.64 | 9.73 | +0.09 |
| move.reversals_per_player_min | 0.02 | 0.01 | -0.01 |
| move.side_flips_by_class.0_per_player_min | 118.2 | 115.7 | -2.47 |
| move.side_flips_by_class.0_share_pct | 41.04 | 39.43 | -1.61 |
| move.side_flips_by_class.1_per_player_min | 36.14 | 38.91 | +2.77 |
| move.side_flips_by_class.1_share_pct | 7.17 | 8.40 | +1.22 |
| move.side_flips_by_class.2_per_player_min | 25.36 | 26.39 | +1.03 |
| move.side_flips_by_class.2_share_pct | 43.28 | 43.19 | -0.09 |
| move.side_flips_by_class.3_per_player_min | 18.41 | 20.12 | +1.72 |
| move.side_flips_by_class.3_share_pct | 8.51 | 8.99 | +0.48 |
| move.side_flips_cause.desired_per_player_min | 16.28 | 16.58 | +0.30 |
| move.side_flips_cause.filter_per_player_min | 16.45 | 16.64 | +0.20 |
| move.side_flips_cause.limiter_per_player_min | 1.71 | 1.86 | +0.15 |
| move.side_flips_cause.sampler_per_player_min | 2.36 | 2.79 | +0.42 |
| move.side_flips_per_player_min | 36.81 | 37.87 | +1.06 |
| move.side_flips_schmitt_per_player_min | 47.27 | 47.37 | +0.09 |
| move.side_flips_speed_ge3_per_player_min | 46.74 | 48.05 | +1.31 |
| move.side_flips_speed_lt3_per_player_min | 16.04 | 16.18 | +0.14 |
| move.speed_oscillation_pct | 5.92 | 6.02 | +0.10 |
| move.turn_rate_mean_deg_per_s | 123.7 | 123.5 | -0.14 |
| pass.attempts_per_10min | 208.6 | 211.0 | +2.43 |
| pass.clearances_per_10min | 5.33 | 4.83 | -0.50 |
| pass.completion.ground_pct | 94.38 | 92.89 | -1.48 |
| pass.completion.lofted_pct | 38.83 | 35.03 | -3.80 |
| pass.completion.switch_pct | 46.94 | 41.67 | -5.28 |
| pass.completion.through_pct | 87.64 | 88.27 | +0.63 |
| pass.completion_pct | 87.60 | 85.65 | -1.95 |
| pass.forward_share_pct | 50.11 | 52.98 | +2.87 |
| pass.ground_share_pct | 56.24 | 55.52 | -0.72 |
| pass.intercepted_pct | 9.77 | 10.61 | +0.84 |
| pass.lofted_share_pct | 7.98 | 9.79 | +1.81 |
| pass.mean_length_m | 11.43 | 11.25 | -0.18 |
| pass.restart_passes_per_10min | 11.16 | 12.33 | +1.17 |
| pass.switch_share_pct | 1.79 | 1.33 | -0.46 |
| pass.through_share_pct | 35.78 | 34.69 | -1.09 |
| press.closing_down_mean_s | 0.28 | 0.29 | +0.01 |
| press.closing_down_median_s | 0.03 | 0.06 | +0.03 |
| press.closing_down_unpressed_pct | 47.35 | 42.76 | -4.59 |
| press.pressure_share_pct | 30.29 | 33.67 | +3.38 |
| press.receptions_per_10min | 240.7 | 241.3 | +0.61 |
| punish.goal_pct_of_high_turnovers | 7.49 | 4.46 | -3.03 |
| punish.goals_within_10s_per_10min | 0.83 | 0.67 | -0.17 |
| punish.high_turnovers_won_per_10min | 13.49 | 12.50 | -0.99 |
| punish.shot_pct_of_high_turnovers | 30.32 | 25.39 | -4.93 |
| punish.shots_within_10s_per_10min | 3.67 | 3.50 | -0.17 |
| ref.advantages_played | 0.50 | 0.50 | +0.00 |
| ref.blue_cards | 0 | 0 | +0.00 |
| ref.fouls | 1.17 | 0.83 | -0.33 |
| ref.fouls.challenge_per_10min | 1.00 | 0.33 | -0.67 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.holding_pushing_per_10min | 0.17 | 0.17 | +0.00 |
| ref.fouls.impeding_per_10min | 0 | 0.33 | +0.33 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 1.17 | 0.83 | -0.33 |
| ref.keeper_8s | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0 | 0.17 | +0.17 |
| ref.penalties_conceded | 0 | 0.17 | +0.17 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0 | 0 | +0.00 |
| ref.yellow_cards_per_10min | 0 | 0 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 6.53 | 6.26 | -0.27 |
| shape.attacking.anchor_dist_m.forward | 12.96 | 13.28 | +0.32 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.14 | 1.12 | -0.01 |
| shape.attacking.anchor_dist_m.midfielder | 16.20 | 15.39 | -0.81 |
| shape.attacking.anchor_dist_shape_m.defender | 6.57 | 6.40 | -0.18 |
| shape.attacking.anchor_dist_shape_m.forward | 9.47 | 9.82 | +0.35 |
| shape.attacking.anchor_dist_shape_m.midfielder | 11.41 | 10.80 | -0.61 |
| shape.attacking.bbox_area_m2 | 337.8 | 329.0 | -8.77 |
| shape.attacking.bbox_depth_m | 21.08 | 20.62 | -0.47 |
| shape.attacking.bbox_width_m | 15.72 | 15.57 | -0.16 |
| shape.attacking.length_m | 21.08 | 20.62 | -0.47 |
| shape.attacking.nearest_mate_mean_m | 10.63 | 10.43 | -0.20 |
| shape.attacking.nearest_mate_p10_m | 3.58 | 3.34 | -0.23 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 9.76 | 9.58 | -0.18 |
| shape.attacking.width_m | 15.72 | 15.57 | -0.16 |
| shape.defending.anchor_dist_m.defender | 7.19 | 6.82 | -0.38 |
| shape.defending.anchor_dist_m.forward | 15.33 | 15.01 | -0.32 |
| shape.defending.anchor_dist_m.goalkeeper | 1.34 | 1.32 | -0.01 |
| shape.defending.anchor_dist_m.midfielder | 14.84 | 13.93 | -0.91 |
| shape.defending.anchor_dist_shape_m.defender | 8.19 | 8.12 | -0.07 |
| shape.defending.anchor_dist_shape_m.forward | 9.78 | 10.00 | +0.23 |
| shape.defending.anchor_dist_shape_m.midfielder | 10.10 | 9.26 | -0.84 |
| shape.defending.bbox_area_m2 | 266.0 | 263.0 | -3.05 |
| shape.defending.bbox_depth_m | 16.46 | 16.43 | -0.04 |
| shape.defending.bbox_width_m | 15.97 | 15.71 | -0.27 |
| shape.defending.length_m | 16.46 | 16.43 | -0.04 |
| shape.defending.line_x_std_m | 5.15 | 5.25 | +0.10 |
| shape.defending.line_x_variance_m2 | 43.55 | 45.91 | +2.36 |
| shape.defending.nearest_mate_mean_m | 9.66 | 9.51 | -0.15 |
| shape.defending.nearest_mate_p10_m | 4.14 | 3.41 | -0.73 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 67.13 | 67.70 | +0.57 |
| shape.defending.stretch_m | 8.48 | 8.43 | -0.06 |
| shape.defending.swarm2_pct | 0.46 | 2.95 | +2.49 |
| shape.defending.swarm3_pct | 0 | 0.15 | +0.15 |
| shape.defending.width_m | 15.97 | 15.71 | -0.27 |
| shot.count | 12.67 | 10.33 | -2.33 |
| shot.goals_per_shot | 0.16 | 0.36 | +0.20 |
| shot.mean_distance_m | 10.12 | 9.71 | -0.41 |
| shot.outside_box_pct | 16.77 | 23.06 | +6.29 |
| shot.penalties | 0 | 0.17 | +0.17 |
| shot.per_10min | 12.66 | 10.33 | -2.33 |
| shot.sot_pct | 45.20 | 65.66 | +20.46 |
| shot.xg | 2.57 | 2.43 | -0.14 |
| shot.xg_per_10min | 2.57 | 2.43 | -0.13 |
| shot.xg_per_shot | 0.20 | 0.24 | +0.04 |
| support.carrier_pct_of_open_play | 21.05 | 21.17 | +0.11 |
| support.cluster_pct | 5.18 | 7.84 | +2.66 |
| support.depth_m | 21.95 | 21.70 | -0.25 |
| support.forward_options_mean | 0.23 | 0.22 | -0.01 |
| support.nearest_option_dist_m | 12.19 | 12.30 | +0.11 |
| support.open_options_mean | 1.17 | 1.09 | -0.08 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 67.76 | 60.70 | -7.06 |
| support.passes_completed_tracked | 179.5 | 179 | -0.50 |
| support.release_pass_completed_pct | 68.69 | 61.45 | -7.24 |
| support.releases_per_10min | 22.32 | 21.50 | -0.82 |
| support.run_abandon_per_10min | 0.50 | 0 | -0.50 |
| support.runs_in_behind_per_10min | 4.33 | 4.67 | +0.34 |
| support.ticks_with_le1_option_pct | 61.70 | 65.81 | +4.11 |
| support.width_m | 14.89 | 14.78 | -0.11 |
| trans.count_per_10min | 42.98 | 43.83 | +0.85 |
| trans.counterpress_pct | 55.21 | 54.29 | -0.92 |
| trans.forward_recovery_speed_mps_0_5s | 6.35 | 6.38 | +0.02 |
| trans.forward_sprint_share_0_5s | 58.02 | 58.48 | +0.46 |
| trans.forward_sprint_share_0_5s_7mps | 46.84 | 48.02 | +1.19 |
| trans.forwards_staying_high_mean | 0.73 | 0.72 | -0.01 |
| trans.in_shape_at_turnover_pct | 49.15 | 48.04 | -1.11 |
| trans.mid_recovery_speed_mps_0_5s | 6.36 | 6.27 | -0.09 |
| trans.mid_sprint_share_0_5s | 58.77 | 58.06 | -0.70 |
| trans.mid_sprint_share_0_5s_7mps | 49.27 | 49.15 | -0.12 |
| trans.outfield_stamina_end_permille | 926.4 | 950.2 | +23.83 |
| trans.pct_outfield_behind_ball_at_3s | 68.25 | 65.58 | -2.67 |
| trans.pct_outfield_behind_ball_at_6s | 72.50 | 67.24 | -5.25 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 14.94 | 17.41 | +2.47 |
| trans.time_to_shape_s | 0.65 | 0.65 | +0.00 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 27.69 | 24.82 | -2.87 |
| trans.time_to_shape_static_s | 0.68 | 0.69 | +0.01 |

Final hashes identical to baseline: false

## 5v5 legendary vs amateur (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 9.33 | 11.67 | +2.33 |
| aerial.headers_clear | 0.83 | 1.67 | +0.83 |
| aerial.headers_pass | 6.67 | 6.83 | +0.17 |
| aerial.headers_shot | 1.83 | 3.17 | +1.33 |
| aerial.jumps_gk | 7.67 | 9.17 | +1.50 |
| aerial.jumps_outfield | 22.33 | 25.17 | +2.83 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.07 | 0.07 | -0.00 |
| collision.any.depth_mean_m | 0.05 | 0.07 | +0.03 |
| collision.any.events_per_min | 0.03 | 0.03 | +0.00 |
| collision.any.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.any.stuck_pairs | 0 | 0 | +0.00 |
| collision.any.ticks_gt1cm_per_min | 0.07 | 0.03 | -0.03 |
| collision.any.ticks_per_min | 0.07 | 0.03 | -0.03 |
| collision.correction_vel_corrected_p50_mps | 0.39 | 0.31 | -0.08 |
| collision.correction_vel_corrected_p99_mps | 11.98 | 11.58 | -0.40 |
| collision.correction_vel_corrected_pct | 0.11 | 0.13 | +0.03 |
| collision.correction_vel_max_mps | 13.46 | 13.55 | +0.09 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.07 | 0.07 | +0.00 |
| collision.opponent.depth_max_m | 0 | 0 | +0.00 |
| collision.opponent.depth_mean_m | 0 | 0 | +0.00 |
| collision.opponent.events_per_min | 0 | 0 | +0.00 |
| collision.opponent.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.opponent.stuck_pairs | 0 | 0 | +0.00 |
| collision.opponent.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.opponent.ticks_per_min | 0 | 0 | +0.00 |
| collision.teammate.depth_max_m | 0.04 | 0.04 | -0.00 |
| collision.teammate.depth_mean_m | 0.02 | 0.04 | +0.01 |
| collision.teammate.events_per_min | 0.02 | 0.02 | +0.00 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0.03 | 0.02 | -0.02 |
| collision.teammate.ticks_per_min | 0.03 | 0.02 | -0.02 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 0 | 0 | +0.00 |
| collisions.depth.max_cm | 7.33 | 7.33 | -0.00 |
| collisions.depth.mean_cm | 13.64 | 22.00 | +8.36 |
| collisions.depth.restart_onset_episodes_per_10min | 0.33 | 0.33 | +0.00 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | +0.00 |
| collisions.depth.ticks_gt5cm_per_10min | 0.67 | 0.33 | -0.33 |
| contact.carrier_episodes_per_10min | 13.67 | 16.97 | +3.30 |
| contact.controlled_player_episodes_per_10min | 79.83 | 87.03 | +7.19 |
| contact.episodes_per_10min | 109.3 | 123.8 | +14.47 |
| contact.initiated_per_10min | 54.67 | 61.90 | +7.24 |
| contact.off_ball_episodes_per_10min | 82 | 89.86 | +7.86 |
| coord.cruise_over72_pct | 35.95 | 35.94 | -0.01 |
| coord.dual_chaser_pct_of_loose | 20.24 | 20.42 | +0.18 |
| coord.dual_chaser_ticks_per_min | 409.5 | 407.0 | -2.51 |
| coord.engagers3_pct_of_carrier_ticks | 0.03 | 0.42 | +0.40 |
| coord.engagers3_ticks_per_min | 0.18 | 3.17 | +2.98 |
| coord.mark_steal_per_defender_min | 0.21 | 0.19 | -0.03 |
| coord.max_simultaneous_chasers | 4.33 | 4.67 | +0.33 |
| def.interception_events_per_10min | 18.67 | 15.64 | -3.02 |
| def.interceptions_per_10min | 19.33 | 17.81 | -1.53 |
| def.tackle_attempts_per_10min | 17.67 | 22.13 | +4.46 |
| def.tackle_success_pct | 81.66 | 73.37 | -8.28 |
| def.tackles_won_per_10min | 12.83 | 16.47 | +3.64 |
| gk.catch_share_pct | 41.18 | 28.04 | -13.13 |
| gk.catches | 2.17 | 2 | -0.17 |
| gk.claims_non_save | 0.83 | 0.67 | -0.17 |
| gk.dive.count | 9.67 | 10 | +0.33 |
| gk.dive.down_max_ticks | 39.83 | 41.50 | +1.67 |
| gk.dive.down_mean_ticks | 17.69 | 19.62 | +1.93 |
| gk.dive.duration_max_ticks | 56.33 | 59.33 | +3.00 |
| gk.dive.duration_mean_ticks | 29.03 | 32.57 | +3.53 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0 | 0 | +0.00 |
| gk.dive.in_goal_scored_pct | 24.90 | 21.68 | -3.23 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 113.3 | 115.5 | +2.12 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 132.3 | 143.1 | +10.75 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 12.83 | 17.96 | +5.13 |
| gk.dive.live_ball_down_ticks | 145.2 | 161.3 | +16.17 |
| gk.dive.live_ball_down_ticks_per_10min | 145.2 | 161.0 | +15.88 |
| gk.dive.per_10min | 9.67 | 9.98 | +0.32 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 56.92 | 61.47 | +4.55 |
| gk.excursion_mean_s | 0.15 | 0.24 | +0.09 |
| gk.excursions_gt1s_per_10min | 0 | 0.17 | +0.17 |
| gk.gathers | 3 | 2.67 | -0.33 |
| gk.goals_conceded | 3.83 | 5.67 | +1.83 |
| gk.goals_conceded_gk_gt3m_off_line | 3.17 | 3.17 | +0.00 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.75 | 2.17 | +0.42 |
| gk.hands.hold_mean_s | 1.27 | 1.54 | +0.28 |
| gk.hands.holds | 2.50 | 2.50 | +0.00 |
| gk.line_dist_at_conceded_shot_mean_m | 1.82 | 2.92 | +1.10 |
| gk.line_dist_max_m | 5.62 | 5.94 | +0.32 |
| gk.line_dist_mean_m | 3.06 | 3.06 | -0.00 |
| gk.parries | 4.17 | 4.33 | +0.17 |
| gk.parry_central_rest_pct | 0 | 5.56 | +5.56 |
| gk.pct_outside_6yd | 0.04 | 0.04 | +0.00 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0 | 0 | +0.00 |
| gk.rush_count | 0.50 | 0.67 | +0.17 |
| gk.rush_per_10min | 0.50 | 0.67 | +0.17 |
| gk.saves | 7 | 7.50 | +0.50 |
| gk.tips_over | 0.67 | 1.17 | +0.50 |
| match.fouls | 0.67 | 1 | +0.33 |
| match.goals | 3.83 | 5.67 | +1.83 |
| match.offsides | 0.67 | 0.83 | +0.17 |
| match.passes_completed_pct | 87.58 | 89.11 | +1.53 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 17.33 | 19.83 | +2.50 |
| match.shots_on_target | 7.83 | 10.67 | +2.83 |
| move.accel_from_pos_mean_mps2 | 13.80 | 13.83 | +0.02 |
| move.accel_gt10_pct | 46.94 | 46.98 | +0.03 |
| move.accel_mean_mps2 | 13.75 | 13.75 | -0.00 |
| move.class_time_pct.0 | 12.46 | 12.39 | -0.07 |
| move.class_time_pct.1 | 7.28 | 7.77 | +0.49 |
| move.class_time_pct.2 | 62.09 | 62.38 | +0.29 |
| move.class_time_pct.3 | 18.17 | 17.46 | -0.71 |
| move.dspeed_max_mps_per_tick | 6.32 | 6.29 | -0.04 |
| move.heading_change_p95_deg_per_tick_gt3mps | 4.98 | 5.00 | +0.02 |
| move.heading_change_pct.0_10 | 97.44 | 97.41 | -0.04 |
| move.heading_change_pct.10_45 | 2.55 | 2.58 | +0.03 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | +0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 12.42 | 13.62 | +1.21 |
| move.lateral_accel_mean_mps2 | 8.96 | 9.02 | +0.06 |
| move.reversals_per_player_min | 0.01 | 0.02 | +0.01 |
| move.side_flips_by_class.0_per_player_min | 100.8 | 106.1 | +5.31 |
| move.side_flips_by_class.0_share_pct | 40.97 | 40.28 | -0.69 |
| move.side_flips_by_class.1_per_player_min | 29.23 | 33.25 | +4.02 |
| move.side_flips_by_class.1_share_pct | 7.16 | 8.18 | +1.01 |
| move.side_flips_by_class.2_per_player_min | 21.04 | 22.10 | +1.06 |
| move.side_flips_by_class.2_share_pct | 42.59 | 42.40 | -0.19 |
| move.side_flips_by_class.3_per_player_min | 15.63 | 16.97 | +1.34 |
| move.side_flips_by_class.3_share_pct | 9.28 | 9.14 | -0.14 |
| move.side_flips_cause.desired_per_player_min | 13.52 | 13.98 | +0.46 |
| move.side_flips_cause.filter_per_player_min | 13.98 | 14.90 | +0.93 |
| move.side_flips_cause.limiter_per_player_min | 1.33 | 1.61 | +0.28 |
| move.side_flips_cause.sampler_per_player_min | 1.87 | 2.14 | +0.27 |
| move.side_flips_per_player_min | 30.70 | 32.63 | +1.93 |
| move.side_flips_schmitt_per_player_min | 41.65 | 43.11 | +1.46 |
| move.side_flips_speed_ge3_per_player_min | 39.82 | 42.16 | +2.35 |
| move.side_flips_speed_lt3_per_player_min | 12.04 | 13.00 | +0.96 |
| move.speed_oscillation_pct | 5.54 | 5.74 | +0.19 |
| move.turn_rate_mean_deg_per_s | 114.7 | 115.4 | +0.71 |
| pass.attempts_per_10min | 168 | 170.3 | +2.26 |
| pass.clearances_per_10min | 5.17 | 5.33 | +0.16 |
| pass.completion.ground_pct | 93.13 | 91.41 | -1.72 |
| pass.completion.lofted_pct | 36.69 | 32.66 | -4.02 |
| pass.completion.switch_pct | 39.44 | 25 | -14.44 |
| pass.completion.through_pct | 86.18 | 90.74 | +4.56 |
| pass.completion_pct | 86.07 | 86.86 | +0.79 |
| pass.forward_share_pct | 53.83 | 54.13 | +0.31 |
| pass.ground_share_pct | 63.18 | 63.43 | +0.25 |
| pass.intercepted_pct | 11.79 | 10.89 | -0.89 |
| pass.lofted_share_pct | 8.61 | 7.54 | -1.07 |
| pass.mean_length_m | 11.69 | 11.14 | -0.55 |
| pass.restart_passes_per_10min | 17.50 | 17.64 | +0.14 |
| pass.switch_share_pct | 1.60 | 1.25 | -0.35 |
| pass.through_share_pct | 28.20 | 29.03 | +0.82 |
| press.closing_down_mean_s | 0.34 | 0.36 | +0.02 |
| press.closing_down_median_s | 0.09 | 0.11 | +0.02 |
| press.closing_down_unpressed_pct | 43.43 | 43.17 | -0.26 |
| press.pressure_share_pct | 30.90 | 31.70 | +0.80 |
| press.receptions_per_10min | 196.3 | 201.7 | +5.38 |
| punish.goal_pct_of_high_turnovers | 11.83 | 19.52 | +7.69 |
| punish.goals_within_10s_per_10min | 1.33 | 2.16 | +0.83 |
| punish.high_turnovers_won_per_10min | 9.67 | 10.15 | +0.48 |
| punish.shot_pct_of_high_turnovers | 40.22 | 42.97 | +2.75 |
| punish.shots_within_10s_per_10min | 4 | 4.82 | +0.82 |
| ref.advantages_played | 0.17 | 0.83 | +0.67 |
| ref.blue_cards | 0 | 0 | +0.00 |
| ref.fouls | 0.67 | 1 | +0.33 |
| ref.fouls.challenge_per_10min | 0.67 | 0.67 | -0.00 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.holding_pushing_per_10min | 0 | 0.17 | +0.17 |
| ref.fouls.impeding_per_10min | 0 | 0.17 | +0.17 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 0.67 | 1.00 | +0.33 |
| ref.fouls_per_yellow | n/a | 2 | n/a |
| ref.keeper_8s | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0 | 0.33 | +0.33 |
| ref.penalties_conceded | 0 | 0.33 | +0.33 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0 | 0.17 | +0.17 |
| ref.yellow_cards_per_10min | 0 | 0.17 | +0.17 |
| shape.attacking.anchor_dist_m.defender | 6.62 | 6.55 | -0.07 |
| shape.attacking.anchor_dist_m.forward | 13.08 | 13.10 | +0.03 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.17 | 1.16 | -0.02 |
| shape.attacking.anchor_dist_m.midfielder | 15.48 | 15.09 | -0.39 |
| shape.attacking.anchor_dist_shape_m.defender | 6.61 | 6.58 | -0.03 |
| shape.attacking.anchor_dist_shape_m.forward | 9.43 | 9.36 | -0.07 |
| shape.attacking.anchor_dist_shape_m.midfielder | 10.46 | 9.95 | -0.52 |
| shape.attacking.bbox_area_m2 | 359.4 | 349.6 | -9.79 |
| shape.attacking.bbox_depth_m | 21.54 | 21.01 | -0.53 |
| shape.attacking.bbox_width_m | 16.45 | 16.36 | -0.09 |
| shape.attacking.length_m | 21.54 | 21.01 | -0.53 |
| shape.attacking.nearest_mate_mean_m | 11.00 | 10.82 | -0.18 |
| shape.attacking.nearest_mate_p10_m | 3.75 | 3.80 | +0.05 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 10.09 | 9.92 | -0.18 |
| shape.attacking.width_m | 16.45 | 16.36 | -0.09 |
| shape.defending.anchor_dist_m.defender | 6.92 | 6.84 | -0.08 |
| shape.defending.anchor_dist_m.forward | 15.45 | 15.51 | +0.06 |
| shape.defending.anchor_dist_m.goalkeeper | 1.34 | 1.33 | -0.02 |
| shape.defending.anchor_dist_m.midfielder | 13.63 | 13.85 | +0.22 |
| shape.defending.anchor_dist_shape_m.defender | 8.36 | 8.33 | -0.03 |
| shape.defending.anchor_dist_shape_m.forward | 9.42 | 9.52 | +0.10 |
| shape.defending.anchor_dist_shape_m.midfielder | 8.28 | 8.40 | +0.11 |
| shape.defending.bbox_area_m2 | 300.5 | 296.4 | -4.11 |
| shape.defending.bbox_depth_m | 16.98 | 16.86 | -0.12 |
| shape.defending.bbox_width_m | 17.10 | 16.86 | -0.24 |
| shape.defending.length_m | 16.98 | 16.86 | -0.12 |
| shape.defending.line_x_std_m | 5.12 | 5.32 | +0.20 |
| shape.defending.line_x_variance_m2 | 43.67 | 46.84 | +3.16 |
| shape.defending.nearest_mate_mean_m | 10.26 | 10.07 | -0.19 |
| shape.defending.nearest_mate_p10_m | 4.45 | 4.00 | -0.46 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 67.90 | 66.93 | -0.97 |
| shape.defending.stretch_m | 8.90 | 8.82 | -0.08 |
| shape.defending.swarm2_pct | 0.58 | 1.24 | +0.66 |
| shape.defending.swarm3_pct | 0 | 0 | +0.00 |
| shape.defending.width_m | 17.10 | 16.86 | -0.24 |
| shot.count | 17.33 | 19.83 | +2.50 |
| shot.goals_per_shot | 0.22 | 0.26 | +0.04 |
| shot.mean_distance_m | 11.48 | 10.78 | -0.70 |
| shot.outside_box_pct | 37.99 | 36.56 | -1.43 |
| shot.penalties | 0 | 0.33 | +0.33 |
| shot.per_10min | 17.33 | 19.80 | +2.47 |
| shot.sot_pct | 44.30 | 52.55 | +8.25 |
| shot.xg | 3.01 | 4.37 | +1.37 |
| shot.xg_per_10min | 3.01 | 4.37 | +1.36 |
| shot.xg_per_shot | 0.17 | 0.21 | +0.04 |
| support.carrier_pct_of_open_play | 21.26 | 21.66 | +0.40 |
| support.cluster_pct | 4.02 | 3.42 | -0.60 |
| support.depth_m | 22.71 | 22.30 | -0.41 |
| support.forward_options_mean | 0.21 | 0.20 | -0.01 |
| support.nearest_option_dist_m | 12.53 | 12.53 | +0.00 |
| support.open_options_mean | 1.22 | 1.20 | -0.02 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 66.44 | 65.79 | -0.65 |
| support.passes_completed_tracked | 141.7 | 146.5 | +4.83 |
| support.release_pass_completed_pct | 65.63 | 56.74 | -8.90 |
| support.releases_per_10min | 14 | 14.65 | +0.65 |
| support.run_abandon_per_10min | 0.17 | 0.17 | +0.00 |
| support.runs_in_behind_per_10min | 3.50 | 4.16 | +0.66 |
| support.ticks_with_le1_option_pct | 58.72 | 59.72 | +1.01 |
| support.width_m | 16.02 | 15.99 | -0.03 |
| trans.count_per_10min | 30 | 29.28 | -0.72 |
| trans.counterpress_pct | 48.80 | 48.01 | -0.79 |
| trans.forward_recovery_speed_mps_0_5s | 6.55 | 6.60 | +0.05 |
| trans.forward_sprint_share_0_5s | 60.86 | 61.53 | +0.67 |
| trans.forward_sprint_share_0_5s_7mps | 50.51 | 51.01 | +0.50 |
| trans.forwards_staying_high_mean | 0.78 | 0.84 | +0.05 |
| trans.in_shape_at_turnover_pct | 55.33 | 42.03 | -13.31 |
| trans.mid_recovery_speed_mps_0_5s | 6.31 | 6.45 | +0.14 |
| trans.mid_sprint_share_0_5s | 58.28 | 59.85 | +1.58 |
| trans.mid_sprint_share_0_5s_7mps | 48.52 | 51.11 | +2.58 |
| trans.outfield_stamina_end_permille | 966.9 | 922.8 | -44.04 |
| trans.pct_outfield_behind_ball_at_3s | 67.64 | 61.84 | -5.80 |
| trans.pct_outfield_behind_ball_at_6s | 67.94 | 67.25 | -0.69 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 15.60 | 19.53 | +3.93 |
| trans.time_to_shape_s | 0.71 | 0.90 | +0.19 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 25.72 | 32.52 | +6.81 |
| trans.time_to_shape_static_s | 0.74 | 0.76 | +0.02 |

Final hashes identical to baseline: false

## 5v5 amateur vs legendary (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 10.17 | 12 | +1.83 |
| aerial.headers_clear | 1.50 | 1.17 | -0.33 |
| aerial.headers_pass | 7 | 8.33 | +1.33 |
| aerial.headers_shot | 1.67 | 2.50 | +0.83 |
| aerial.jumps_gk | 9.33 | 7.50 | -1.83 |
| aerial.jumps_outfield | 24.17 | 28.17 | +4.00 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.07 | 0.15 | +0.07 |
| collision.any.depth_mean_m | 0.05 | 0.15 | +0.10 |
| collision.any.events_per_min | 0.03 | 0.07 | +0.03 |
| collision.any.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.any.stuck_pairs | 0 | 0 | +0.00 |
| collision.any.ticks_gt1cm_per_min | 0.07 | 0.07 | +0.00 |
| collision.any.ticks_per_min | 0.07 | 0.07 | +0.00 |
| collision.correction_vel_corrected_p50_mps | 0.36 | 0.35 | -0.01 |
| collision.correction_vel_corrected_p99_mps | 12.82 | 12.53 | -0.29 |
| collision.correction_vel_corrected_pct | 0.10 | 0.13 | +0.04 |
| collision.correction_vel_max_mps | 13.74 | 13.87 | +0.13 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.06 | 0.07 | +0.02 |
| collision.opponent.depth_max_m | 0 | 0 | +0.00 |
| collision.opponent.depth_mean_m | 0 | 0 | +0.00 |
| collision.opponent.events_per_min | 0 | 0 | +0.00 |
| collision.opponent.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.opponent.stuck_pairs | 0 | 0 | +0.00 |
| collision.opponent.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.opponent.ticks_per_min | 0 | 0 | +0.00 |
| collision.teammate.depth_max_m | 0.04 | 0.07 | +0.04 |
| collision.teammate.depth_mean_m | 0.02 | 0.07 | +0.05 |
| collision.teammate.events_per_min | 0.02 | 0.03 | +0.02 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0.03 | 0.03 | +0.00 |
| collision.teammate.ticks_per_min | 0.03 | 0.03 | +0.00 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 0 | 0 | +0.00 |
| collisions.depth.max_cm | 7.33 | 14.67 | +7.33 |
| collisions.depth.mean_cm | 13.67 | 22.00 | +8.33 |
| collisions.depth.restart_onset_episodes_per_10min | 0.33 | 0.67 | +0.33 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0.33 | 0.67 | +0.33 |
| collisions.depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | +0.00 |
| contact.carrier_episodes_per_10min | 16 | 21.83 | +5.83 |
| contact.controlled_player_episodes_per_10min | 72.33 | 104.5 | +32.17 |
| contact.episodes_per_10min | 104.3 | 146.7 | +42.33 |
| contact.initiated_per_10min | 52.17 | 73.33 | +21.17 |
| contact.off_ball_episodes_per_10min | 72.33 | 103 | +30.67 |
| coord.cruise_over72_pct | 34.57 | 35.03 | +0.46 |
| coord.dual_chaser_pct_of_loose | 19.14 | 19.85 | +0.70 |
| coord.dual_chaser_ticks_per_min | 378.5 | 404.5 | +25.93 |
| coord.engagers3_pct_of_carrier_ticks | 0.01 | 0.41 | +0.40 |
| coord.engagers3_ticks_per_min | 0.08 | 3.03 | +2.95 |
| coord.mark_steal_per_defender_min | 0.13 | 0.20 | +0.07 |
| coord.max_simultaneous_chasers | 4.33 | 4.33 | -0.00 |
| def.interception_events_per_10min | 15.33 | 16.83 | +1.50 |
| def.interceptions_per_10min | 17 | 18.50 | +1.50 |
| def.tackle_attempts_per_10min | 19.83 | 26.33 | +6.50 |
| def.tackle_success_pct | 78.04 | 78.27 | +0.24 |
| def.tackles_won_per_10min | 13.17 | 17.67 | +4.50 |
| gk.catch_share_pct | 38.66 | 41.54 | +2.88 |
| gk.catches | 3.67 | 2.83 | -0.83 |
| gk.claims_non_save | 1.17 | 1.50 | +0.33 |
| gk.dive.count | 11.83 | 10.33 | -1.50 |
| gk.dive.down_max_ticks | 33.67 | 38.67 | +5.00 |
| gk.dive.down_mean_ticks | 18.42 | 23.04 | +4.62 |
| gk.dive.duration_max_ticks | 48 | 58.50 | +10.50 |
| gk.dive.duration_mean_ticks | 27.62 | 32.82 | +5.20 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0.17 | 0.17 | +0.00 |
| gk.dive.in_goal_scored_pct | 19.09 | 16.75 | -2.35 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 116.8 | 113.8 | -3.00 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 132.2 | 120.2 | -12.00 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 13 | 11.50 | -1.50 |
| gk.dive.live_ball_down_ticks | 145.2 | 131.7 | -13.50 |
| gk.dive.live_ball_down_ticks_per_10min | 145.2 | 131.7 | -13.50 |
| gk.dive.per_10min | 11.83 | 10.33 | -1.50 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 53.89 | 64.90 | +11.00 |
| gk.excursion_mean_s | 0.14 | 0.04 | -0.11 |
| gk.excursions_gt1s_per_10min | 0 | 0 | +0.00 |
| gk.gathers | 4.83 | 4.33 | -0.50 |
| gk.goals_conceded | 5.33 | 4.67 | -0.67 |
| gk.goals_conceded_gk_gt3m_off_line | 3 | 2.50 | -0.50 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.47 | 1.68 | +0.21 |
| gk.hands.hold_mean_s | 1.63 | 1.37 | -0.26 |
| gk.hands.holds | 3.67 | 3.67 | +0.00 |
| gk.line_dist_at_conceded_shot_mean_m | 3.32 | 2.14 | -1.18 |
| gk.line_dist_max_m | 5.33 | 5.18 | -0.15 |
| gk.line_dist_mean_m | 3.06 | 3.06 | -0.01 |
| gk.parries | 3.50 | 3.50 | +0.00 |
| gk.parry_central_rest_pct | 8.33 | 0 | -8.33 |
| gk.pct_outside_6yd | 0.02 | 0.01 | -0.02 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0 | 0.17 | +0.17 |
| gk.rush_count | 0.33 | 0.33 | +0.00 |
| gk.rush_per_10min | 0.33 | 0.33 | +0.00 |
| gk.saves | 8 | 6.67 | -1.33 |
| gk.tips_over | 0.83 | 0.33 | -0.50 |
| match.fouls | 2.17 | 1.83 | -0.33 |
| match.goals | 5.33 | 4.67 | -0.67 |
| match.offsides | 0.83 | 0.17 | -0.67 |
| match.passes_completed_pct | 88.10 | 88.18 | +0.08 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 21.50 | 16.67 | -4.83 |
| match.shots_on_target | 11.17 | 10.17 | -1.00 |
| move.accel_from_pos_mean_mps2 | 13.89 | 13.93 | +0.04 |
| move.accel_gt10_pct | 47.26 | 47.09 | -0.17 |
| move.accel_mean_mps2 | 13.82 | 13.85 | +0.02 |
| move.class_time_pct.0 | 12.32 | 12.61 | +0.29 |
| move.class_time_pct.1 | 7.34 | 7.68 | +0.34 |
| move.class_time_pct.2 | 61.68 | 61.40 | -0.27 |
| move.class_time_pct.3 | 18.66 | 18.31 | -0.36 |
| move.dspeed_max_mps_per_tick | 6.30 | 6.47 | +0.18 |
| move.heading_change_p95_deg_per_tick_gt3mps | 4.97 | 5.04 | +0.06 |
| move.heading_change_pct.0_10 | 97.42 | 97.30 | -0.12 |
| move.heading_change_pct.10_45 | 2.56 | 2.68 | +0.12 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | +0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 12.61 | 13.36 | +0.76 |
| move.lateral_accel_mean_mps2 | 8.96 | 9.04 | +0.07 |
| move.reversals_per_player_min | 0.02 | 0.02 | +0.00 |
| move.side_flips_by_class.0_per_player_min | 102.0 | 103.9 | +1.88 |
| move.side_flips_by_class.0_share_pct | 40.94 | 41.46 | +0.51 |
| move.side_flips_by_class.1_per_player_min | 32.74 | 32.63 | -0.12 |
| move.side_flips_by_class.1_share_pct | 7.99 | 8.10 | +0.11 |
| move.side_flips_by_class.2_per_player_min | 20.67 | 21.28 | +0.60 |
| move.side_flips_by_class.2_share_pct | 41.69 | 41.67 | -0.02 |
| move.side_flips_by_class.3_per_player_min | 15.29 | 15.00 | -0.30 |
| move.side_flips_by_class.3_share_pct | 9.38 | 8.77 | -0.61 |
| move.side_flips_cause.desired_per_player_min | 13.50 | 13.40 | -0.10 |
| move.side_flips_cause.filter_per_player_min | 13.96 | 14.20 | +0.24 |
| move.side_flips_cause.limiter_per_player_min | 1.33 | 1.84 | +0.51 |
| move.side_flips_cause.sampler_per_player_min | 1.89 | 2.07 | +0.18 |
| move.side_flips_per_player_min | 30.67 | 31.51 | +0.84 |
| move.side_flips_schmitt_per_player_min | 41.05 | 41.67 | +0.62 |
| move.side_flips_speed_ge3_per_player_min | 39.55 | 40.87 | +1.32 |
| move.side_flips_speed_lt3_per_player_min | 12.89 | 12.91 | +0.02 |
| move.speed_oscillation_pct | 5.62 | 5.74 | +0.12 |
| move.turn_rate_mean_deg_per_s | 115.0 | 116.8 | +1.83 |
| pass.attempts_per_10min | 163.5 | 167 | +3.50 |
| pass.clearances_per_10min | 2.17 | 2.17 | -0.00 |
| pass.completion.ground_pct | 90.86 | 90.30 | -0.56 |
| pass.completion.lofted_pct | 39.62 | 44.38 | +4.75 |
| pass.completion.switch_pct | 50 | 71.34 | +21.34 |
| pass.completion.through_pct | 89.46 | 90.59 | +1.13 |
| pass.completion_pct | 85.46 | 84.93 | -0.53 |
| pass.forward_share_pct | 55.04 | 52.94 | -2.09 |
| pass.ground_share_pct | 67.54 | 66.41 | -1.13 |
| pass.intercepted_pct | 11.35 | 11.99 | +0.64 |
| pass.lofted_share_pct | 9.68 | 11.43 | +1.76 |
| pass.mean_length_m | 11.52 | 11.85 | +0.33 |
| pass.restart_passes_per_10min | 17.67 | 15 | -2.67 |
| pass.switch_share_pct | 1.00 | 2.14 | +1.14 |
| pass.through_share_pct | 22.79 | 22.15 | -0.63 |
| press.closing_down_mean_s | 0.34 | 0.34 | +0.00 |
| press.closing_down_median_s | 0.10 | 0.06 | -0.04 |
| press.closing_down_unpressed_pct | 43.11 | 42.79 | -0.32 |
| press.pressure_share_pct | 31.31 | 32.76 | +1.45 |
| press.receptions_per_10min | 191 | 192.8 | +1.83 |
| punish.goal_pct_of_high_turnovers | 18.15 | 21.11 | +2.96 |
| punish.goals_within_10s_per_10min | 3 | 2.67 | -0.33 |
| punish.high_turnovers_won_per_10min | 12.50 | 11.50 | -1.00 |
| punish.shot_pct_of_high_turnovers | 58.93 | 51.10 | -7.83 |
| punish.shots_within_10s_per_10min | 8.33 | 6.33 | -2.00 |
| ref.advantages_played | 1.50 | 0.50 | -1.00 |
| ref.blue_cards | 0 | 0.17 | +0.17 |
| ref.fouls | 2.17 | 1.83 | -0.33 |
| ref.fouls.challenge_per_10min | 1.33 | 1.50 | +0.17 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.holding_pushing_per_10min | 0.33 | 0 | -0.33 |
| ref.fouls.impeding_per_10min | 0.50 | 0.33 | -0.17 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 2.17 | 1.83 | -0.33 |
| ref.fouls_per_yellow | 3 | n/a | n/a |
| ref.keeper_8s | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0.50 | 0 | -0.50 |
| ref.penalties_conceded | 0.50 | 0 | -0.50 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0.17 | 0 | -0.17 |
| ref.yellow_cards_per_10min | 0.17 | 0 | -0.17 |
| shape.attacking.anchor_dist_m.defender | 6.23 | 6.34 | +0.11 |
| shape.attacking.anchor_dist_m.forward | 12.14 | 12.58 | +0.44 |
| shape.attacking.anchor_dist_m.goalkeeper | 1.16 | 1.16 | -0.00 |
| shape.attacking.anchor_dist_m.midfielder | 14.45 | 14.27 | -0.18 |
| shape.attacking.anchor_dist_shape_m.defender | 6.25 | 6.39 | +0.14 |
| shape.attacking.anchor_dist_shape_m.forward | 8.69 | 8.91 | +0.22 |
| shape.attacking.anchor_dist_shape_m.midfielder | 9.08 | 8.89 | -0.19 |
| shape.attacking.bbox_area_m2 | 377.0 | 368.8 | -8.25 |
| shape.attacking.bbox_depth_m | 22.34 | 21.77 | -0.57 |
| shape.attacking.bbox_width_m | 16.81 | 16.73 | -0.09 |
| shape.attacking.length_m | 22.34 | 21.77 | -0.57 |
| shape.attacking.nearest_mate_mean_m | 11.36 | 11.17 | -0.20 |
| shape.attacking.nearest_mate_p10_m | 4.10 | 3.77 | -0.33 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 10.41 | 10.25 | -0.16 |
| shape.attacking.width_m | 16.81 | 16.73 | -0.09 |
| shape.defending.anchor_dist_m.defender | 6.59 | 6.74 | +0.16 |
| shape.defending.anchor_dist_m.forward | 15.56 | 15.69 | +0.13 |
| shape.defending.anchor_dist_m.goalkeeper | 1.32 | 1.33 | +0.00 |
| shape.defending.anchor_dist_m.midfielder | 12.91 | 12.60 | -0.30 |
| shape.defending.anchor_dist_shape_m.defender | 8.18 | 8.27 | +0.09 |
| shape.defending.anchor_dist_shape_m.forward | 8.97 | 9.41 | +0.44 |
| shape.defending.anchor_dist_shape_m.midfielder | 7.15 | 7.21 | +0.05 |
| shape.defending.bbox_area_m2 | 296.2 | 288.9 | -7.30 |
| shape.defending.bbox_depth_m | 16.95 | 16.59 | -0.36 |
| shape.defending.bbox_width_m | 16.79 | 16.71 | -0.08 |
| shape.defending.length_m | 16.95 | 16.59 | -0.36 |
| shape.defending.line_x_std_m | 5.14 | 4.88 | -0.26 |
| shape.defending.line_x_variance_m2 | 44.43 | 39.84 | -4.59 |
| shape.defending.nearest_mate_mean_m | 10.24 | 10.07 | -0.17 |
| shape.defending.nearest_mate_p10_m | 4.38 | 4.13 | -0.26 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 68.78 | 68.92 | +0.14 |
| shape.defending.stretch_m | 8.80 | 8.73 | -0.07 |
| shape.defending.swarm2_pct | 0.52 | 1.49 | +0.96 |
| shape.defending.swarm3_pct | 0 | 0.09 | +0.09 |
| shape.defending.width_m | 16.79 | 16.71 | -0.08 |
| shot.count | 21.50 | 16.67 | -4.83 |
| shot.goals_per_shot | 0.21 | 0.20 | -0.01 |
| shot.mean_distance_m | 10.83 | 11.53 | +0.70 |
| shot.outside_box_pct | 31.85 | 39.52 | +7.67 |
| shot.penalties | 0.50 | 0 | -0.50 |
| shot.per_10min | 21.50 | 16.67 | -4.83 |
| shot.sot_pct | 46.58 | 56.88 | +10.30 |
| shot.xg | 4.87 | 3.47 | -1.40 |
| shot.xg_per_10min | 4.87 | 3.47 | -1.40 |
| shot.xg_per_shot | 0.22 | 0.18 | -0.03 |
| support.carrier_pct_of_open_play | 21.47 | 20.75 | -0.72 |
| support.cluster_pct | 2.86 | 4.10 | +1.24 |
| support.depth_m | 23.52 | 23.18 | -0.34 |
| support.forward_options_mean | 0.24 | 0.21 | -0.03 |
| support.nearest_option_dist_m | 12.77 | 12.51 | -0.26 |
| support.open_options_mean | 1.21 | 1.17 | -0.04 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 66.09 | 65.13 | -0.96 |
| support.passes_completed_tracked | 137.2 | 138 | +0.83 |
| support.release_pass_completed_pct | 70.18 | 81.37 | +11.18 |
| support.releases_per_10min | 14.33 | 12.50 | -1.83 |
| support.run_abandon_per_10min | 0.17 | 0 | -0.17 |
| support.runs_in_behind_per_10min | 4.17 | 4.67 | +0.50 |
| support.ticks_with_le1_option_pct | 58.91 | 60.59 | +1.68 |
| support.width_m | 16.25 | 16.17 | -0.08 |
| trans.count_per_10min | 31.33 | 31.83 | +0.50 |
| trans.counterpress_pct | 47.91 | 50.59 | +2.68 |
| trans.forward_recovery_speed_mps_0_5s | 6.36 | 6.30 | -0.06 |
| trans.forward_sprint_share_0_5s | 57.47 | 55.76 | -1.71 |
| trans.forward_sprint_share_0_5s_7mps | 47.02 | 45.96 | -1.06 |
| trans.forwards_staying_high_mean | 0.74 | 0.62 | -0.11 |
| trans.in_shape_at_turnover_pct | 54.97 | 59.18 | +4.20 |
| trans.mid_recovery_speed_mps_0_5s | 6.34 | 6.25 | -0.08 |
| trans.mid_sprint_share_0_5s | 58.20 | 57.23 | -0.97 |
| trans.mid_sprint_share_0_5s_7mps | 48.16 | 48.14 | -0.02 |
| trans.outfield_stamina_end_permille | 962.7 | 970.7 | +8.04 |
| trans.pct_outfield_behind_ball_at_3s | 59.67 | 67.39 | +7.71 |
| trans.pct_outfield_behind_ball_at_6s | 65.16 | 74.32 | +9.16 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 20.44 | 21.67 | +1.23 |
| trans.time_to_shape_s | 0.70 | 0.56 | -0.14 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 33.16 | 32.31 | -0.85 |
| trans.time_to_shape_static_s | 0.89 | 0.76 | -0.13 |

Final hashes identical to baseline: false

## 11v11 semi_pro vs amateur (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 21.50 | 21.50 | +0.00 |
| aerial.headers_clear | 1 | 1 | +0.00 |
| aerial.headers_pass | 18.83 | 18.83 | +0.00 |
| aerial.headers_shot | 1.67 | 1.67 | +0.00 |
| aerial.jumps_gk | 2.33 | 2.33 | +0.00 |
| aerial.jumps_outfield | 43.67 | 43.67 | +0.00 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0 | 0 | +0.00 |
| collision.any.depth_mean_m | 0 | 0 | +0.00 |
| collision.any.events_per_min | 0 | 0 | +0.00 |
| collision.any.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.any.stuck_pairs | 0 | 0 | +0.00 |
| collision.any.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.any.ticks_per_min | 0 | 0 | +0.00 |
| collision.correction_vel_corrected_p50_mps | 0.36 | 0.36 | +0.00 |
| collision.correction_vel_corrected_p99_mps | 10.29 | 10.29 | +0.00 |
| collision.correction_vel_corrected_pct | 0.05 | 0.05 | +0.00 |
| collision.correction_vel_max_mps | 11.63 | 11.63 | +0.00 |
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
| contact.carrier_episodes_per_10min | 9.83 | 9.83 | +0.00 |
| contact.controlled_player_episodes_per_10min | 90.67 | 90.67 | +0.00 |
| contact.episodes_per_10min | 124 | 124 | +0.00 |
| contact.initiated_per_10min | 62 | 62 | +0.00 |
| contact.off_ball_episodes_per_10min | 104.3 | 104.3 | +0.00 |
| coord.cruise_over72_pct | 39.62 | 39.62 | +0.00 |
| coord.dual_chaser_pct_of_loose | 15.42 | 15.42 | +0.00 |
| coord.dual_chaser_ticks_per_min | 358.9 | 358.9 | +0.00 |
| coord.engagers3_pct_of_carrier_ticks | 0.06 | 0.06 | +0.00 |
| coord.engagers3_ticks_per_min | 0.35 | 0.35 | +0.00 |
| coord.mark_steal_per_defender_min | 0.16 | 0.16 | +0.00 |
| coord.max_simultaneous_chasers | 4 | 4 | +0.00 |
| def.interception_events_per_10min | 20.33 | 20.33 | +0.00 |
| def.interceptions_per_10min | 25.67 | 25.67 | +0.00 |
| def.tackle_attempts_per_10min | 7.83 | 7.83 | +0.00 |
| def.tackle_success_pct | 62.25 | 62.25 | +0.00 |
| def.tackles_won_per_10min | 4.50 | 4.50 | +0.00 |
| gk.catch_share_pct | 29.17 | 29.17 | +0.00 |
| gk.catches | 0.50 | 0.50 | +0.00 |
| gk.claims_non_save | 0.67 | 0.67 | +0.00 |
| gk.dive.count | 2.83 | 2.83 | +0.00 |
| gk.dive.down_max_ticks | 35.67 | 35.67 | +0.00 |
| gk.dive.down_mean_ticks | 24.52 | 24.52 | +0.00 |
| gk.dive.duration_max_ticks | 49.83 | 49.83 | +0.00 |
| gk.dive.duration_mean_ticks | 37.37 | 37.37 | +0.00 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0 | 0 | +0.00 |
| gk.dive.in_goal_scored_pct | 5.56 | 5.56 | +0.00 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 39 | 39 | +0.00 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 41.17 | 41.17 | +0.00 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 7.50 | 7.50 | +0.00 |
| gk.dive.live_ball_down_ticks | 48.67 | 48.67 | +0.00 |
| gk.dive.live_ball_down_ticks_per_10min | 48.67 | 48.67 | +0.00 |
| gk.dive.per_10min | 2.83 | 2.83 | +0.00 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 69.81 | 69.81 | +0.00 |
| gk.excursion_mean_s | 0.70 | 0.70 | +0.00 |
| gk.excursions_gt1s_per_10min | 1.17 | 1.17 | +0.00 |
| gk.gathers | 1.17 | 1.17 | +0.00 |
| gk.goals_conceded | 1 | 1 | +0.00 |
| gk.goals_conceded_gk_gt3m_off_line | 0.50 | 0.50 | +0.00 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 0.84 | 0.84 | +0.00 |
| gk.hands.hold_mean_s | 1.57 | 1.57 | +0.00 |
| gk.hands.holds | 0.67 | 0.67 | +0.00 |
| gk.line_dist_at_conceded_shot_mean_m | 3.14 | 3.14 | +0.00 |
| gk.line_dist_max_m | 7.34 | 7.34 | +0.00 |
| gk.line_dist_mean_m | 4.51 | 4.51 | +0.00 |
| gk.parries | 1.83 | 1.83 | +0.00 |
| gk.parry_central_rest_pct | 25 | 25 | +0.00 |
| gk.pct_outside_6yd | 0.59 | 0.59 | +0.00 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0.17 | 0.17 | +0.00 |
| gk.rush_count | 4 | 4 | +0.00 |
| gk.rush_per_10min | 4 | 4 | +0.00 |
| gk.saves | 2.33 | 2.33 | +0.00 |
| gk.tips_over | 0 | 0 | +0.00 |
| match.fouls | 0.67 | 0.67 | +0.00 |
| match.goals | 1 | 1 | +0.00 |
| match.offsides | 0.17 | 0.17 | +0.00 |
| match.passes_completed_pct | 82.89 | 82.89 | +0.00 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 7.17 | 7.17 | +0.00 |
| match.shots_on_target | 2.67 | 2.67 | +0.00 |
| move.accel_from_pos_mean_mps2 | 10.92 | 10.92 | +0.00 |
| move.accel_gt10_pct | 40.40 | 40.40 | +0.00 |
| move.accel_mean_mps2 | 10.90 | 10.90 | +0.00 |
| move.class_time_pct.0 | 5.97 | 5.97 | +0.00 |
| move.class_time_pct.1 | 2.93 | 2.93 | +0.00 |
| move.class_time_pct.2 | 67.89 | 67.89 | +0.00 |
| move.class_time_pct.3 | 23.21 | 23.21 | +0.00 |
| move.dspeed_max_mps_per_tick | 6.53 | 6.53 | +0.00 |
| move.heading_change_p95_deg_per_tick_gt3mps | 4.02 | 4.02 | +0.00 |
| move.heading_change_pct.0_10 | 98.59 | 98.59 | +0.00 |
| move.heading_change_pct.10_45 | 1.40 | 1.40 | +0.00 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | +0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 5.74 | 5.74 | +0.00 |
| move.lateral_accel_mean_mps2 | 6.78 | 6.78 | +0.00 |
| move.reversals_per_player_min | 0.01 | 0.01 | +0.00 |
| move.side_flips_by_class.0_per_player_min | 87.86 | 87.86 | +0.00 |
| move.side_flips_by_class.0_share_pct | 35.37 | 35.37 | +0.00 |
| move.side_flips_by_class.1_per_player_min | 25.14 | 25.14 | +0.00 |
| move.side_flips_by_class.1_share_pct | 4.96 | 4.96 | +0.00 |
| move.side_flips_by_class.2_per_player_min | 10.00 | 10.00 | +0.00 |
| move.side_flips_by_class.2_share_pct | 45.79 | 45.79 | +0.00 |
| move.side_flips_by_class.3_per_player_min | 8.87 | 8.87 | +0.00 |
| move.side_flips_by_class.3_share_pct | 13.88 | 13.88 | +0.00 |
| move.side_flips_cause.desired_per_player_min | 5.16 | 5.16 | +0.00 |
| move.side_flips_cause.filter_per_player_min | 8.26 | 8.26 | +0.00 |
| move.side_flips_cause.limiter_per_player_min | 0.73 | 0.73 | +0.00 |
| move.side_flips_cause.sampler_per_player_min | 0.67 | 0.67 | +0.00 |
| move.side_flips_per_player_min | 14.82 | 14.82 | +0.00 |
| move.side_flips_schmitt_per_player_min | 33.22 | 33.22 | +0.00 |
| move.side_flips_speed_ge3_per_player_min | 16.71 | 16.71 | +0.00 |
| move.side_flips_speed_lt3_per_player_min | 8.87 | 8.87 | +0.00 |
| move.speed_oscillation_pct | 3.63 | 3.63 | +0.00 |
| move.turn_rate_mean_deg_per_s | 86.55 | 86.55 | +0.00 |
| pass.attempts_per_10min | 130.5 | 130.5 | +0.00 |
| pass.clearances_per_10min | 6 | 6 | +0.00 |
| pass.completion.ground_pct | 88.57 | 88.57 | +0.00 |
| pass.completion.lofted_pct | 39.15 | 39.15 | +0.00 |
| pass.completion.switch_pct | 0 | 0 | +0.00 |
| pass.completion.through_pct | 88.60 | 88.60 | +0.00 |
| pass.completion_pct | 76.82 | 76.82 | +0.00 |
| pass.forward_share_pct | 66.97 | 66.97 | +0.00 |
| pass.ground_share_pct | 48.26 | 48.26 | +0.00 |
| pass.intercepted_pct | 19.74 | 19.74 | +0.00 |
| pass.lofted_share_pct | 24.44 | 24.44 | +0.00 |
| pass.mean_length_m | 15.76 | 15.76 | +0.00 |
| pass.restart_passes_per_10min | 6.17 | 6.17 | +0.00 |
| pass.switch_share_pct | 0.14 | 0.14 | +0.00 |
| pass.through_share_pct | 27.29 | 27.29 | +0.00 |
| press.closing_down_mean_s | 0.40 | 0.40 | +0.00 |
| press.closing_down_median_s | 0.06 | 0.06 | +0.00 |
| press.closing_down_unpressed_pct | 54.11 | 54.11 | +0.00 |
| press.pressure_share_pct | 31.05 | 31.05 | +0.00 |
| press.receptions_per_10min | 143 | 143 | +0.00 |
| punish.goal_pct_of_high_turnovers | 1.52 | 1.52 | +0.00 |
| punish.goals_within_10s_per_10min | 0.17 | 0.17 | +0.00 |
| punish.high_turnovers_won_per_10min | 6.33 | 6.33 | +0.00 |
| punish.shot_pct_of_high_turnovers | 26.06 | 26.06 | +0.00 |
| punish.shots_within_10s_per_10min | 1.83 | 1.83 | +0.00 |
| ref.advantages_played | 0.33 | 0.33 | +0.00 |
| ref.blue_cards | 0 | 0 | +0.00 |
| ref.fouls | 0.67 | 0.67 | +0.00 |
| ref.fouls.challenge_per_10min | 0.33 | 0.33 | +0.00 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.holding_pushing_per_10min | 0 | 0 | +0.00 |
| ref.fouls.impeding_per_10min | 0.33 | 0.33 | +0.00 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 0.67 | 0.67 | +0.00 |
| ref.fouls_per_yellow | 1 | 1 | +0.00 |
| ref.keeper_8s | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0 | 0 | +0.00 |
| ref.penalties_conceded | 0 | 0 | +0.00 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0.17 | 0.17 | +0.00 |
| ref.yellow_cards_per_10min | 0.17 | 0.17 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 20.12 | 20.12 | +0.00 |
| shape.attacking.anchor_dist_m.forward | 22.65 | 22.65 | +0.00 |
| shape.attacking.anchor_dist_m.goalkeeper | 2.24 | 2.24 | +0.00 |
| shape.attacking.anchor_dist_m.midfielder | 16.92 | 16.92 | +0.00 |
| shape.attacking.anchor_dist_shape_m.defender | 15.74 | 15.74 | +0.00 |
| shape.attacking.anchor_dist_shape_m.forward | 16.59 | 16.59 | +0.00 |
| shape.attacking.anchor_dist_shape_m.midfielder | 9.91 | 9.91 | +0.00 |
| shape.attacking.bbox_area_m2 | 1910.2 | 1910.2 | +0.00 |
| shape.attacking.bbox_depth_m | 41.33 | 41.33 | +0.00 |
| shape.attacking.bbox_width_m | 44.79 | 44.79 | +0.00 |
| shape.attacking.length_m | 41.33 | 41.33 | +0.00 |
| shape.attacking.nearest_mate_mean_m | 12.10 | 12.10 | +0.00 |
| shape.attacking.nearest_mate_p10_m | 6.03 | 6.03 | +0.00 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 19.29 | 19.29 | +0.00 |
| shape.attacking.width_m | 44.79 | 44.79 | +0.00 |
| shape.defending.anchor_dist_m.defender | 18.40 | 18.40 | +0.00 |
| shape.defending.anchor_dist_m.forward | 25.62 | 25.62 | +0.00 |
| shape.defending.anchor_dist_m.goalkeeper | 2.51 | 2.51 | +0.00 |
| shape.defending.anchor_dist_m.midfielder | 17.05 | 17.05 | +0.00 |
| shape.defending.anchor_dist_shape_m.defender | 16.15 | 16.15 | +0.00 |
| shape.defending.anchor_dist_shape_m.forward | 17.46 | 17.46 | +0.00 |
| shape.defending.anchor_dist_shape_m.midfielder | 9.14 | 9.14 | +0.00 |
| shape.defending.bbox_area_m2 | 1480.4 | 1480.4 | +0.00 |
| shape.defending.bbox_depth_m | 36.86 | 36.86 | +0.00 |
| shape.defending.bbox_width_m | 38.17 | 38.17 | +0.00 |
| shape.defending.length_m | 36.86 | 36.86 | +0.00 |
| shape.defending.line_x_std_m | 5.23 | 5.23 | +0.00 |
| shape.defending.line_x_variance_m2 | 51.43 | 51.43 | +0.00 |
| shape.defending.nearest_mate_mean_m | 10.85 | 10.85 | +0.00 |
| shape.defending.nearest_mate_p10_m | 5.84 | 5.84 | +0.00 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 71.91 | 71.91 | +0.00 |
| shape.defending.stretch_m | 16.78 | 16.78 | +0.00 |
| shape.defending.swarm2_pct | 0.27 | 0.27 | +0.00 |
| shape.defending.swarm3_pct | 0 | 0 | +0.00 |
| shape.defending.width_m | 38.17 | 38.17 | +0.00 |
| shot.count | 7.17 | 7.17 | +0.00 |
| shot.goals_per_shot | 0.18 | 0.18 | +0.00 |
| shot.mean_distance_m | 12.11 | 12.11 | +0.00 |
| shot.outside_box_pct | 3.37 | 3.37 | +0.00 |
| shot.penalties | 0 | 0 | +0.00 |
| shot.per_10min | 7.17 | 7.17 | +0.00 |
| shot.sot_pct | 38.75 | 38.75 | +0.00 |
| shot.xg | 1.23 | 1.23 | +0.00 |
| shot.xg_per_10min | 1.23 | 1.23 | +0.00 |
| shot.xg_per_shot | 0.19 | 0.19 | +0.00 |
| support.carrier_pct_of_open_play | 17.47 | 17.47 | +0.00 |
| support.cluster_pct | 2.94 | 2.94 | +0.00 |
| support.depth_m | 41.08 | 41.08 | +0.00 |
| support.forward_options_mean | 0.62 | 0.62 | +0.00 |
| support.nearest_option_dist_m | 13.08 | 13.08 | +0.00 |
| support.open_options_mean | 3.05 | 3.05 | +0.00 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 64.01 | 64.01 | +0.00 |
| support.passes_completed_tracked | 101.3 | 101.3 | +0.00 |
| support.release_pass_completed_pct | 45.83 | 45.83 | +0.00 |
| support.releases_per_10min | 1 | 1 | +0.00 |
| support.run_abandon_per_10min | 0 | 0 | +0.00 |
| support.runs_in_behind_per_10min | 0.67 | 0.67 | +0.00 |
| support.ticks_with_le1_option_pct | 30.22 | 30.22 | +0.00 |
| support.width_m | 44.85 | 44.85 | +0.00 |
| trans.count_per_10min | 17.17 | 17.17 | +0.00 |
| trans.counterpress_pct | 48.04 | 48.04 | +0.00 |
| trans.forward_recovery_speed_mps_0_5s | 7.12 | 7.12 | +0.00 |
| trans.forward_sprint_share_0_5s | 66.65 | 66.65 | +0.00 |
| trans.forward_sprint_share_0_5s_7mps | 60.06 | 60.06 | +0.00 |
| trans.forwards_staying_high_mean | 1.38 | 1.38 | +0.00 |
| trans.in_shape_at_turnover_pct | 51.58 | 51.58 | +0.00 |
| trans.mid_recovery_speed_mps_0_5s | 6.45 | 6.45 | +0.00 |
| trans.mid_sprint_share_0_5s | 59.08 | 59.08 | +0.00 |
| trans.mid_sprint_share_0_5s_7mps | 49.83 | 49.83 | +0.00 |
| trans.outfield_stamina_end_permille | 927.7 | 927.7 | +0.00 |
| trans.pct_outfield_behind_ball_at_3s | 74.50 | 74.50 | +0.00 |
| trans.pct_outfield_behind_ball_at_6s | 78.08 | 78.08 | +0.00 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 6.87 | 6.87 | +0.00 |
| trans.time_to_shape_s | 1.20 | 1.20 | +0.00 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 18.65 | 18.65 | +0.00 |
| trans.time_to_shape_static_s | 0.89 | 0.89 | +0.00 |

Final hashes identical to baseline: true

## 11v11 amateur vs semi_pro (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 19.33 | 19.33 | +0.00 |
| aerial.headers_clear | 1.17 | 1.17 | +0.00 |
| aerial.headers_pass | 15 | 15 | +0.00 |
| aerial.headers_shot | 3.17 | 3.17 | +0.00 |
| aerial.jumps_gk | 3 | 3 | +0.00 |
| aerial.jumps_outfield | 39.50 | 39.50 | +0.00 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0 | 0 | +0.00 |
| collision.any.depth_mean_m | 0 | 0 | +0.00 |
| collision.any.events_per_min | 0 | 0 | +0.00 |
| collision.any.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.any.stuck_pairs | 0 | 0 | +0.00 |
| collision.any.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.any.ticks_per_min | 0 | 0 | +0.00 |
| collision.correction_vel_corrected_p50_mps | 0.36 | 0.36 | +0.00 |
| collision.correction_vel_corrected_p99_mps | 9.91 | 9.91 | +0.00 |
| collision.correction_vel_corrected_pct | 0.05 | 0.05 | +0.00 |
| collision.correction_vel_max_mps | 11.40 | 11.40 | +0.00 |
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
| contact.carrier_episodes_per_10min | 8.83 | 8.83 | +0.00 |
| contact.controlled_player_episodes_per_10min | 91.67 | 91.67 | +0.00 |
| contact.episodes_per_10min | 131.7 | 131.7 | +0.00 |
| contact.initiated_per_10min | 65.83 | 65.83 | +0.00 |
| contact.off_ball_episodes_per_10min | 114 | 114 | +0.00 |
| coord.cruise_over72_pct | 39.11 | 39.11 | +0.00 |
| coord.dual_chaser_pct_of_loose | 15.65 | 15.65 | +0.00 |
| coord.dual_chaser_ticks_per_min | 357.0 | 357.0 | +0.00 |
| coord.engagers3_pct_of_carrier_ticks | 0.07 | 0.07 | +0.00 |
| coord.engagers3_ticks_per_min | 0.45 | 0.45 | +0.00 |
| coord.mark_steal_per_defender_min | 0.20 | 0.20 | +0.00 |
| coord.max_simultaneous_chasers | 4 | 4 | +0.00 |
| def.interception_events_per_10min | 23.33 | 23.33 | +0.00 |
| def.interceptions_per_10min | 24.50 | 24.50 | +0.00 |
| def.tackle_attempts_per_10min | 7.33 | 7.33 | +0.00 |
| def.tackle_success_pct | 52.75 | 52.75 | +0.00 |
| def.tackles_won_per_10min | 3.33 | 3.33 | +0.00 |
| gk.catch_share_pct | 60.12 | 60.12 | +0.00 |
| gk.catches | 1.50 | 1.50 | +0.00 |
| gk.claims_non_save | 0.67 | 0.67 | +0.00 |
| gk.dive.count | 3.33 | 3.33 | +0.00 |
| gk.dive.down_max_ticks | 37.17 | 37.17 | +0.00 |
| gk.dive.down_mean_ticks | 25.89 | 25.89 | +0.00 |
| gk.dive.duration_max_ticks | 51.17 | 51.17 | +0.00 |
| gk.dive.duration_mean_ticks | 36.40 | 36.40 | +0.00 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0.17 | 0.17 | +0.00 |
| gk.dive.in_goal_scored_pct | 8.33 | 8.33 | +0.00 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 44.83 | 44.83 | +0.00 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 49 | 49 | +0.00 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 5.50 | 5.50 | +0.00 |
| gk.dive.live_ball_down_ticks | 54.50 | 54.50 | +0.00 |
| gk.dive.live_ball_down_ticks_per_10min | 54.50 | 54.50 | +0.00 |
| gk.dive.per_10min | 3.33 | 3.33 | +0.00 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 74.77 | 74.77 | +0.00 |
| gk.excursion_mean_s | 0.88 | 0.88 | +0.00 |
| gk.excursions_gt1s_per_10min | 1.50 | 1.50 | +0.00 |
| gk.gathers | 2.17 | 2.17 | +0.00 |
| gk.goals_conceded | 1 | 1 | +0.00 |
| gk.goals_conceded_gk_gt3m_off_line | 0.33 | 0.33 | +0.00 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.48 | 1.48 | +0.00 |
| gk.hands.hold_mean_s | 1.51 | 1.51 | +0.00 |
| gk.hands.holds | 1.50 | 1.50 | +0.00 |
| gk.line_dist_at_conceded_shot_mean_m | 1.81 | 1.81 | +0.00 |
| gk.line_dist_max_m | 7.60 | 7.60 | +0.00 |
| gk.line_dist_mean_m | 4.44 | 4.44 | +0.00 |
| gk.parries | 1.33 | 1.33 | +0.00 |
| gk.parry_central_rest_pct | 0 | 0 | +0.00 |
| gk.pct_outside_6yd | 0.70 | 0.70 | +0.00 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0 | 0 | +0.00 |
| gk.rush_count | 5 | 5 | +0.00 |
| gk.rush_per_10min | 5 | 5 | +0.00 |
| gk.saves | 3.17 | 3.17 | +0.00 |
| gk.tips_over | 0.33 | 0.33 | +0.00 |
| match.fouls | 0.67 | 0.67 | +0.00 |
| match.goals | 1 | 1 | +0.00 |
| match.offsides | 0.33 | 0.33 | +0.00 |
| match.passes_completed_pct | 80.32 | 80.32 | +0.00 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 8.67 | 8.67 | +0.00 |
| match.shots_on_target | 3.17 | 3.17 | +0.00 |
| move.accel_from_pos_mean_mps2 | 10.91 | 10.91 | +0.00 |
| move.accel_gt10_pct | 40.44 | 40.44 | +0.00 |
| move.accel_mean_mps2 | 10.91 | 10.91 | +0.00 |
| move.class_time_pct.0 | 5.90 | 5.90 | +0.00 |
| move.class_time_pct.1 | 3.02 | 3.02 | +0.00 |
| move.class_time_pct.2 | 67.59 | 67.59 | +0.00 |
| move.class_time_pct.3 | 23.49 | 23.49 | +0.00 |
| move.dspeed_max_mps_per_tick | 6.69 | 6.69 | +0.00 |
| move.heading_change_p95_deg_per_tick_gt3mps | 4.10 | 4.10 | +0.00 |
| move.heading_change_pct.0_10 | 98.56 | 98.56 | +0.00 |
| move.heading_change_pct.10_45 | 1.43 | 1.43 | +0.00 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | +0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 5.76 | 5.76 | +0.00 |
| move.lateral_accel_mean_mps2 | 6.82 | 6.82 | +0.00 |
| move.reversals_per_player_min | 0.00 | 0.00 | +0.00 |
| move.side_flips_by_class.0_per_player_min | 90.05 | 90.05 | +0.00 |
| move.side_flips_by_class.0_share_pct | 35.10 | 35.10 | +0.00 |
| move.side_flips_by_class.1_per_player_min | 26.47 | 26.47 | +0.00 |
| move.side_flips_by_class.1_share_pct | 5.33 | 5.33 | +0.00 |
| move.side_flips_by_class.2_per_player_min | 10.13 | 10.13 | +0.00 |
| move.side_flips_by_class.2_share_pct | 45.53 | 45.53 | +0.00 |
| move.side_flips_by_class.3_per_player_min | 9.02 | 9.02 | +0.00 |
| move.side_flips_by_class.3_share_pct | 14.04 | 14.04 | +0.00 |
| move.side_flips_cause.desired_per_player_min | 5.34 | 5.34 | +0.00 |
| move.side_flips_cause.filter_per_player_min | 8.26 | 8.26 | +0.00 |
| move.side_flips_cause.limiter_per_player_min | 0.77 | 0.77 | +0.00 |
| move.side_flips_cause.sampler_per_player_min | 0.68 | 0.68 | +0.00 |
| move.side_flips_per_player_min | 15.05 | 15.05 | +0.00 |
| move.side_flips_schmitt_per_player_min | 33.71 | 33.71 | +0.00 |
| move.side_flips_speed_ge3_per_player_min | 17.17 | 17.17 | +0.00 |
| move.side_flips_speed_lt3_per_player_min | 8.58 | 8.58 | +0.00 |
| move.speed_oscillation_pct | 3.58 | 3.58 | +0.00 |
| move.turn_rate_mean_deg_per_s | 87.74 | 87.74 | +0.00 |
| pass.attempts_per_10min | 134.2 | 134.2 | +0.00 |
| pass.clearances_per_10min | 4.83 | 4.83 | +0.00 |
| pass.completion.ground_pct | 88.17 | 88.17 | +0.00 |
| pass.completion.lofted_pct | 41.75 | 41.75 | +0.00 |
| pass.completion.switch_pct | 50 | 50 | +0.00 |
| pass.completion.through_pct | 84.15 | 84.15 | +0.00 |
| pass.completion_pct | 77.01 | 77.01 | +0.00 |
| pass.forward_share_pct | 66.93 | 66.93 | +0.00 |
| pass.ground_share_pct | 52.17 | 52.17 | +0.00 |
| pass.intercepted_pct | 18.35 | 18.35 | +0.00 |
| pass.lofted_share_pct | 21.36 | 21.36 | +0.00 |
| pass.mean_length_m | 15.71 | 15.71 | +0.00 |
| pass.restart_passes_per_10min | 9.17 | 9.17 | +0.00 |
| pass.switch_share_pct | 0.36 | 0.36 | +0.00 |
| pass.through_share_pct | 26.46 | 26.46 | +0.00 |
| press.closing_down_mean_s | 0.42 | 0.42 | +0.00 |
| press.closing_down_median_s | 0.08 | 0.08 | +0.00 |
| press.closing_down_unpressed_pct | 53.21 | 53.21 | +0.00 |
| press.pressure_share_pct | 31.57 | 31.57 | +0.00 |
| press.receptions_per_10min | 142.7 | 142.7 | +0.00 |
| punish.goal_pct_of_high_turnovers | 4.85 | 4.85 | +0.00 |
| punish.goals_within_10s_per_10min | 0.50 | 0.50 | +0.00 |
| punish.high_turnovers_won_per_10min | 6.50 | 6.50 | +0.00 |
| punish.shot_pct_of_high_turnovers | 31.25 | 31.25 | +0.00 |
| punish.shots_within_10s_per_10min | 2.67 | 2.67 | +0.00 |
| ref.advantages_played | 0.33 | 0.33 | +0.00 |
| ref.blue_cards | 0 | 0 | +0.00 |
| ref.fouls | 0.67 | 0.67 | +0.00 |
| ref.fouls.challenge_per_10min | 0.50 | 0.50 | +0.00 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.holding_pushing_per_10min | 0 | 0 | +0.00 |
| ref.fouls.impeding_per_10min | 0.17 | 0.17 | +0.00 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 0.67 | 0.67 | +0.00 |
| ref.fouls_per_yellow | 1 | 1 | +0.00 |
| ref.keeper_8s | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0 | 0 | +0.00 |
| ref.penalties_conceded | 0 | 0 | +0.00 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0.33 | 0.33 | +0.00 |
| ref.yellow_cards_per_10min | 0.33 | 0.33 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 19.88 | 19.88 | +0.00 |
| shape.attacking.anchor_dist_m.forward | 24.78 | 24.78 | +0.00 |
| shape.attacking.anchor_dist_m.goalkeeper | 2.21 | 2.21 | +0.00 |
| shape.attacking.anchor_dist_m.midfielder | 19.10 | 19.10 | +0.00 |
| shape.attacking.anchor_dist_shape_m.defender | 15.04 | 15.04 | +0.00 |
| shape.attacking.anchor_dist_shape_m.forward | 18.49 | 18.49 | +0.00 |
| shape.attacking.anchor_dist_shape_m.midfielder | 12.12 | 12.12 | +0.00 |
| shape.attacking.bbox_area_m2 | 1902.8 | 1902.8 | +0.00 |
| shape.attacking.bbox_depth_m | 41.35 | 41.35 | +0.00 |
| shape.attacking.bbox_width_m | 44.73 | 44.73 | +0.00 |
| shape.attacking.length_m | 41.35 | 41.35 | +0.00 |
| shape.attacking.nearest_mate_mean_m | 12.01 | 12.01 | +0.00 |
| shape.attacking.nearest_mate_p10_m | 5.80 | 5.80 | +0.00 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 19.35 | 19.35 | +0.00 |
| shape.attacking.width_m | 44.73 | 44.73 | +0.00 |
| shape.defending.anchor_dist_m.defender | 18.85 | 18.85 | +0.00 |
| shape.defending.anchor_dist_m.forward | 27.48 | 27.48 | +0.00 |
| shape.defending.anchor_dist_m.goalkeeper | 2.53 | 2.53 | +0.00 |
| shape.defending.anchor_dist_m.midfielder | 19.17 | 19.17 | +0.00 |
| shape.defending.anchor_dist_shape_m.defender | 16.13 | 16.13 | +0.00 |
| shape.defending.anchor_dist_shape_m.forward | 19.86 | 19.86 | +0.00 |
| shape.defending.anchor_dist_shape_m.midfielder | 11.52 | 11.52 | +0.00 |
| shape.defending.bbox_area_m2 | 1444.5 | 1444.5 | +0.00 |
| shape.defending.bbox_depth_m | 36.45 | 36.45 | +0.00 |
| shape.defending.bbox_width_m | 37.75 | 37.75 | +0.00 |
| shape.defending.length_m | 36.45 | 36.45 | +0.00 |
| shape.defending.line_x_std_m | 5.21 | 5.21 | +0.00 |
| shape.defending.line_x_variance_m2 | 52.23 | 52.23 | +0.00 |
| shape.defending.nearest_mate_mean_m | 10.64 | 10.64 | +0.00 |
| shape.defending.nearest_mate_p10_m | 5.73 | 5.73 | +0.00 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 72.28 | 72.28 | +0.00 |
| shape.defending.stretch_m | 16.53 | 16.53 | +0.00 |
| shape.defending.swarm2_pct | 0.42 | 0.42 | +0.00 |
| shape.defending.swarm3_pct | 0 | 0 | +0.00 |
| shape.defending.width_m | 37.75 | 37.75 | +0.00 |
| shot.count | 8.67 | 8.67 | +0.00 |
| shot.goals_per_shot | 0.08 | 0.08 | +0.00 |
| shot.mean_distance_m | 13.00 | 13.00 | +0.00 |
| shot.outside_box_pct | 7.46 | 7.46 | +0.00 |
| shot.penalties | 0 | 0 | +0.00 |
| shot.per_10min | 8.67 | 8.67 | +0.00 |
| shot.sot_pct | 27.42 | 27.42 | +0.00 |
| shot.xg | 1.59 | 1.59 | +0.00 |
| shot.xg_per_10min | 1.59 | 1.59 | +0.00 |
| shot.xg_per_shot | 0.15 | 0.15 | +0.00 |
| support.carrier_pct_of_open_play | 17.86 | 17.86 | +0.00 |
| support.cluster_pct | 4.32 | 4.32 | +0.00 |
| support.depth_m | 41.18 | 41.18 | +0.00 |
| support.forward_options_mean | 0.63 | 0.63 | +0.00 |
| support.nearest_option_dist_m | 13.20 | 13.20 | +0.00 |
| support.open_options_mean | 3.04 | 3.04 | +0.00 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 66.68 | 66.68 | +0.00 |
| support.passes_completed_tracked | 102.5 | 102.5 | +0.00 |
| support.release_pass_completed_pct | 11.11 | 11.11 | +0.00 |
| support.releases_per_10min | 2.33 | 2.33 | +0.00 |
| support.run_abandon_per_10min | 0 | 0 | +0.00 |
| support.runs_in_behind_per_10min | 0.67 | 0.67 | +0.00 |
| support.ticks_with_le1_option_pct | 31.40 | 31.40 | +0.00 |
| support.width_m | 44.93 | 44.93 | +0.00 |
| trans.count_per_10min | 18.17 | 18.17 | +0.00 |
| trans.counterpress_pct | 34.77 | 34.77 | +0.00 |
| trans.forward_recovery_speed_mps_0_5s | 7.23 | 7.23 | +0.00 |
| trans.forward_sprint_share_0_5s | 69.22 | 69.22 | +0.00 |
| trans.forward_sprint_share_0_5s_7mps | 62.09 | 62.09 | +0.00 |
| trans.forwards_staying_high_mean | 1.28 | 1.28 | +0.00 |
| trans.in_shape_at_turnover_pct | 49.85 | 49.85 | +0.00 |
| trans.mid_recovery_speed_mps_0_5s | 6.41 | 6.41 | +0.00 |
| trans.mid_sprint_share_0_5s | 57.83 | 57.83 | +0.00 |
| trans.mid_sprint_share_0_5s_7mps | 48.62 | 48.62 | +0.00 |
| trans.outfield_stamina_end_permille | 934.4 | 934.4 | +0.00 |
| trans.pct_outfield_behind_ball_at_3s | 74.65 | 74.65 | +0.00 |
| trans.pct_outfield_behind_ball_at_6s | 80.61 | 80.61 | +0.00 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 7.46 | 7.46 | +0.00 |
| trans.time_to_shape_s | 1.17 | 1.17 | +0.00 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 18.22 | 18.22 | +0.00 |
| trans.time_to_shape_static_s | 0.78 | 0.78 | +0.00 |

Final hashes identical to baseline: true

## 11v11 professional vs semi_pro (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 19.33 | 19.33 | +0.00 |
| aerial.headers_clear | 1.67 | 1.67 | +0.00 |
| aerial.headers_pass | 15.83 | 15.83 | +0.00 |
| aerial.headers_shot | 1.83 | 1.83 | +0.00 |
| aerial.jumps_gk | 2.17 | 2.17 | +0.00 |
| aerial.jumps_outfield | 44.17 | 44.17 | +0.00 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0 | 0 | +0.00 |
| collision.any.depth_mean_m | 0 | 0 | +0.00 |
| collision.any.events_per_min | 0 | 0 | +0.00 |
| collision.any.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.any.stuck_pairs | 0 | 0 | +0.00 |
| collision.any.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.any.ticks_per_min | 0 | 0 | +0.00 |
| collision.correction_vel_corrected_p50_mps | 0.35 | 0.35 | +0.00 |
| collision.correction_vel_corrected_p99_mps | 11.21 | 11.21 | +0.00 |
| collision.correction_vel_corrected_pct | 0.05 | 0.05 | +0.00 |
| collision.correction_vel_max_mps | 12.51 | 12.51 | +0.00 |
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
| contact.carrier_episodes_per_10min | 13.16 | 13.16 | +0.00 |
| contact.controlled_player_episodes_per_10min | 89.45 | 89.45 | +0.00 |
| contact.episodes_per_10min | 125.3 | 125.3 | +0.00 |
| contact.initiated_per_10min | 62.63 | 62.63 | +0.00 |
| contact.off_ball_episodes_per_10min | 98.94 | 98.94 | +0.00 |
| coord.cruise_over72_pct | 42.74 | 42.74 | +0.00 |
| coord.dual_chaser_pct_of_loose | 17.38 | 17.38 | +0.00 |
| coord.dual_chaser_ticks_per_min | 380.6 | 380.6 | +0.00 |
| coord.engagers3_pct_of_carrier_ticks | 0 | 0 | +0.00 |
| coord.engagers3_ticks_per_min | 0 | 0 | +0.00 |
| coord.mark_steal_per_defender_min | 0.17 | 0.17 | +0.00 |
| coord.max_simultaneous_chasers | 4.17 | 4.17 | +0.00 |
| def.interception_events_per_10min | 23.99 | 23.99 | +0.00 |
| def.interceptions_per_10min | 29.65 | 29.65 | +0.00 |
| def.tackle_attempts_per_10min | 16.49 | 16.49 | +0.00 |
| def.tackle_success_pct | 49.58 | 49.58 | +0.00 |
| def.tackles_won_per_10min | 8.00 | 8.00 | +0.00 |
| gk.catch_share_pct | 59.44 | 59.44 | +0.00 |
| gk.catches | 1.83 | 1.83 | +0.00 |
| gk.claims_non_save | 0.67 | 0.67 | +0.00 |
| gk.dive.count | 3.50 | 3.50 | +0.00 |
| gk.dive.down_max_ticks | 33.33 | 33.33 | +0.00 |
| gk.dive.down_mean_ticks | 21.86 | 21.86 | +0.00 |
| gk.dive.duration_max_ticks | 46.33 | 46.33 | +0.00 |
| gk.dive.duration_mean_ticks | 28.12 | 28.12 | +0.00 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0.17 | 0.17 | +0.00 |
| gk.dive.in_goal_scored_pct | 30.56 | 30.56 | +0.00 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 33.47 | 33.47 | +0.00 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 38.63 | 38.63 | +0.00 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 5.16 | 5.16 | +0.00 |
| gk.dive.live_ball_down_ticks | 43.83 | 43.83 | +0.00 |
| gk.dive.live_ball_down_ticks_per_10min | 43.79 | 43.79 | +0.00 |
| gk.dive.per_10min | 3.50 | 3.50 | +0.00 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 59.44 | 59.44 | +0.00 |
| gk.excursion_mean_s | 0.79 | 0.79 | +0.00 |
| gk.excursions_gt1s_per_10min | 1.67 | 1.67 | +0.00 |
| gk.gathers | 2.50 | 2.50 | +0.00 |
| gk.goals_conceded | 1.67 | 1.67 | +0.00 |
| gk.goals_conceded_gk_gt3m_off_line | 1 | 1 | +0.00 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.37 | 1.37 | +0.00 |
| gk.hands.hold_mean_s | 1.00 | 1.00 | +0.00 |
| gk.hands.holds | 2.50 | 2.50 | +0.00 |
| gk.line_dist_at_conceded_shot_mean_m | 3.16 | 3.16 | +0.00 |
| gk.line_dist_max_m | 7.89 | 7.89 | +0.00 |
| gk.line_dist_mean_m | 4.55 | 4.55 | +0.00 |
| gk.parries | 1 | 1 | +0.00 |
| gk.parry_central_rest_pct | 0 | 0 | +0.00 |
| gk.pct_outside_6yd | 0.76 | 0.76 | +0.00 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0 | 0 | +0.00 |
| gk.rush_count | 5.50 | 5.50 | +0.00 |
| gk.rush_per_10min | 5.50 | 5.50 | +0.00 |
| gk.saves | 3 | 3 | +0.00 |
| gk.tips_over | 0.17 | 0.17 | +0.00 |
| match.fouls | 1 | 1 | +0.00 |
| match.goals | 1.67 | 1.67 | +0.00 |
| match.offsides | 0.17 | 0.17 | +0.00 |
| match.passes_completed_pct | 82.04 | 82.04 | +0.00 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 8.17 | 8.17 | +0.00 |
| match.shots_on_target | 4.17 | 4.17 | +0.00 |
| move.accel_from_pos_mean_mps2 | 11.10 | 11.10 | +0.00 |
| move.accel_gt10_pct | 41.37 | 41.37 | +0.00 |
| move.accel_mean_mps2 | 11.08 | 11.08 | +0.00 |
| move.class_time_pct.0 | 6.01 | 6.01 | +0.00 |
| move.class_time_pct.1 | 3.09 | 3.09 | +0.00 |
| move.class_time_pct.2 | 69.16 | 69.16 | +0.00 |
| move.class_time_pct.3 | 21.74 | 21.74 | +0.00 |
| move.dspeed_max_mps_per_tick | 6.43 | 6.43 | +0.00 |
| move.heading_change_p95_deg_per_tick_gt3mps | 4.06 | 4.06 | +0.00 |
| move.heading_change_pct.0_10 | 98.61 | 98.61 | +0.00 |
| move.heading_change_pct.10_45 | 1.38 | 1.38 | +0.00 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | +0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 6.63 | 6.63 | +0.00 |
| move.lateral_accel_mean_mps2 | 7.03 | 7.03 | +0.00 |
| move.reversals_per_player_min | 0.00 | 0.00 | +0.00 |
| move.side_flips_by_class.0_per_player_min | 99.75 | 99.75 | +0.00 |
| move.side_flips_by_class.0_share_pct | 35.12 | 35.12 | +0.00 |
| move.side_flips_by_class.1_per_player_min | 34.97 | 34.97 | +0.00 |
| move.side_flips_by_class.1_share_pct | 6.33 | 6.33 | +0.00 |
| move.side_flips_by_class.2_per_player_min | 11.28 | 11.28 | +0.00 |
| move.side_flips_by_class.2_share_pct | 45.70 | 45.70 | +0.00 |
| move.side_flips_by_class.3_per_player_min | 10.10 | 10.10 | +0.00 |
| move.side_flips_by_class.3_share_pct | 12.85 | 12.85 | +0.00 |
| move.side_flips_cause.desired_per_player_min | 6.41 | 6.41 | +0.00 |
| move.side_flips_cause.filter_per_player_min | 9.14 | 9.14 | +0.00 |
| move.side_flips_cause.limiter_per_player_min | 0.74 | 0.74 | +0.00 |
| move.side_flips_cause.sampler_per_player_min | 0.78 | 0.78 | +0.00 |
| move.side_flips_per_player_min | 17.07 | 17.07 | +0.00 |
| move.side_flips_schmitt_per_player_min | 36.06 | 36.06 | +0.00 |
| move.side_flips_speed_ge3_per_player_min | 19.14 | 19.14 | +0.00 |
| move.side_flips_speed_lt3_per_player_min | 9.74 | 9.74 | +0.00 |
| move.speed_oscillation_pct | 3.60 | 3.60 | +0.00 |
| move.turn_rate_mean_deg_per_s | 87.18 | 87.18 | +0.00 |
| pass.attempts_per_10min | 158.2 | 158.2 | +0.00 |
| pass.clearances_per_10min | 6.66 | 6.66 | +0.00 |
| pass.completion.ground_pct | 92.76 | 92.76 | +0.00 |
| pass.completion.lofted_pct | 34.84 | 34.84 | +0.00 |
| pass.completion.switch_pct | 0 | 0 | +0.00 |
| pass.completion.through_pct | 89.18 | 89.18 | +0.00 |
| pass.completion_pct | 78.68 | 78.68 | +0.00 |
| pass.forward_share_pct | 65.91 | 65.91 | +0.00 |
| pass.ground_share_pct | 39.59 | 39.59 | +0.00 |
| pass.intercepted_pct | 18.80 | 18.80 | +0.00 |
| pass.lofted_share_pct | 21.69 | 21.69 | +0.00 |
| pass.mean_length_m | 15.72 | 15.72 | +0.00 |
| pass.restart_passes_per_10min | 6.16 | 6.16 | +0.00 |
| pass.switch_share_pct | 0.31 | 0.31 | +0.00 |
| pass.through_share_pct | 38.73 | 38.73 | +0.00 |
| press.closing_down_mean_s | 0.35 | 0.35 | +0.00 |
| press.closing_down_median_s | 0.04 | 0.04 | +0.00 |
| press.closing_down_unpressed_pct | 52.33 | 52.33 | +0.00 |
| press.pressure_share_pct | 28.87 | 28.87 | +0.00 |
| press.receptions_per_10min | 173.7 | 173.7 | +0.00 |
| punish.goal_pct_of_high_turnovers | 5.51 | 5.51 | +0.00 |
| punish.goals_within_10s_per_10min | 0.50 | 0.50 | +0.00 |
| punish.high_turnovers_won_per_10min | 9.16 | 9.16 | +0.00 |
| punish.shot_pct_of_high_turnovers | 24.60 | 24.60 | +0.00 |
| punish.shots_within_10s_per_10min | 2.17 | 2.17 | +0.00 |
| ref.advantages_played | 0.67 | 0.67 | +0.00 |
| ref.blue_cards | 0 | 0 | +0.00 |
| ref.fouls | 1 | 1 | +0.00 |
| ref.fouls.challenge_per_10min | 0.67 | 0.67 | +0.00 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.holding_pushing_per_10min | 0 | 0 | +0.00 |
| ref.fouls.impeding_per_10min | 0.33 | 0.33 | +0.00 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 1.00 | 1.00 | +0.00 |
| ref.fouls_per_yellow | 1.50 | 1.50 | +0.00 |
| ref.keeper_8s | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0.17 | 0.17 | +0.00 |
| ref.penalties_conceded | 0.17 | 0.17 | +0.00 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0.33 | 0.33 | +0.00 |
| ref.yellow_cards_per_10min | 0.33 | 0.33 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 18.45 | 18.45 | +0.00 |
| shape.attacking.anchor_dist_m.forward | 22.93 | 22.93 | +0.00 |
| shape.attacking.anchor_dist_m.goalkeeper | 2.23 | 2.23 | +0.00 |
| shape.attacking.anchor_dist_m.midfielder | 17.02 | 17.02 | +0.00 |
| shape.attacking.anchor_dist_shape_m.defender | 13.70 | 13.70 | +0.00 |
| shape.attacking.anchor_dist_shape_m.forward | 17.40 | 17.40 | +0.00 |
| shape.attacking.anchor_dist_shape_m.midfielder | 10.09 | 10.09 | +0.00 |
| shape.attacking.bbox_area_m2 | 1842.2 | 1842.2 | +0.00 |
| shape.attacking.bbox_depth_m | 40.19 | 40.19 | +0.00 |
| shape.attacking.bbox_width_m | 44.56 | 44.56 | +0.00 |
| shape.attacking.length_m | 40.19 | 40.19 | +0.00 |
| shape.attacking.nearest_mate_mean_m | 11.89 | 11.89 | +0.00 |
| shape.attacking.nearest_mate_p10_m | 5.91 | 5.91 | +0.00 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 18.91 | 18.91 | +0.00 |
| shape.attacking.width_m | 44.56 | 44.56 | +0.00 |
| shape.defending.anchor_dist_m.defender | 16.61 | 16.61 | +0.00 |
| shape.defending.anchor_dist_m.forward | 26.38 | 26.38 | +0.00 |
| shape.defending.anchor_dist_m.goalkeeper | 2.46 | 2.46 | +0.00 |
| shape.defending.anchor_dist_m.midfielder | 17.59 | 17.59 | +0.00 |
| shape.defending.anchor_dist_shape_m.defender | 14.60 | 14.60 | +0.00 |
| shape.defending.anchor_dist_shape_m.forward | 18.40 | 18.40 | +0.00 |
| shape.defending.anchor_dist_shape_m.midfielder | 9.74 | 9.74 | +0.00 |
| shape.defending.bbox_area_m2 | 1425.2 | 1425.2 | +0.00 |
| shape.defending.bbox_depth_m | 36.08 | 36.08 | +0.00 |
| shape.defending.bbox_width_m | 37.77 | 37.77 | +0.00 |
| shape.defending.length_m | 36.08 | 36.08 | +0.00 |
| shape.defending.line_x_std_m | 5.04 | 5.04 | +0.00 |
| shape.defending.line_x_variance_m2 | 47.18 | 47.18 | +0.00 |
| shape.defending.nearest_mate_mean_m | 10.48 | 10.48 | +0.00 |
| shape.defending.nearest_mate_p10_m | 5.68 | 5.68 | +0.00 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 70.83 | 70.83 | +0.00 |
| shape.defending.stretch_m | 16.40 | 16.40 | +0.00 |
| shape.defending.swarm2_pct | 0.10 | 0.10 | +0.00 |
| shape.defending.swarm3_pct | 0 | 0 | +0.00 |
| shape.defending.width_m | 37.77 | 37.77 | +0.00 |
| shot.count | 8.17 | 8.17 | +0.00 |
| shot.goals_per_shot | 0.25 | 0.25 | +0.00 |
| shot.mean_distance_m | 11.26 | 11.26 | +0.00 |
| shot.outside_box_pct | 4.23 | 4.23 | +0.00 |
| shot.penalties | 0.17 | 0.17 | +0.00 |
| shot.per_10min | 8.16 | 8.16 | +0.00 |
| shot.sot_pct | 54.96 | 54.96 | +0.00 |
| shot.xg | 1.62 | 1.62 | +0.00 |
| shot.xg_per_10min | 1.62 | 1.62 | +0.00 |
| shot.xg_per_shot | 0.20 | 0.20 | +0.00 |
| support.carrier_pct_of_open_play | 19.16 | 19.16 | +0.00 |
| support.cluster_pct | 3.92 | 3.92 | +0.00 |
| support.depth_m | 39.04 | 39.04 | +0.00 |
| support.forward_options_mean | 0.50 | 0.50 | +0.00 |
| support.nearest_option_dist_m | 13.19 | 13.19 | +0.00 |
| support.open_options_mean | 3.29 | 3.29 | +0.00 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 64.63 | 64.63 | +0.00 |
| support.passes_completed_tracked | 124.8 | 124.8 | +0.00 |
| support.release_pass_completed_pct | 33.89 | 33.89 | +0.00 |
| support.releases_per_10min | 3.16 | 3.16 | +0.00 |
| support.run_abandon_per_10min | 0 | 0 | +0.00 |
| support.runs_in_behind_per_10min | 1 | 1 | +0.00 |
| support.ticks_with_le1_option_pct | 26.62 | 26.62 | +0.00 |
| support.width_m | 44.38 | 44.38 | +0.00 |
| trans.count_per_10min | 25.49 | 25.49 | +0.00 |
| trans.counterpress_pct | 50.40 | 50.40 | +0.00 |
| trans.forward_recovery_speed_mps_0_5s | 7.13 | 7.13 | +0.00 |
| trans.forward_sprint_share_0_5s | 67.57 | 67.57 | +0.00 |
| trans.forward_sprint_share_0_5s_7mps | 60.32 | 60.32 | +0.00 |
| trans.forwards_staying_high_mean | 1.57 | 1.57 | +0.00 |
| trans.in_shape_at_turnover_pct | 63.60 | 63.60 | +0.00 |
| trans.mid_recovery_speed_mps_0_5s | 6.65 | 6.65 | +0.00 |
| trans.mid_sprint_share_0_5s | 62.42 | 62.42 | +0.00 |
| trans.mid_sprint_share_0_5s_7mps | 53.24 | 53.24 | +0.00 |
| trans.outfield_stamina_end_permille | 910.4 | 910.4 | +0.00 |
| trans.pct_outfield_behind_ball_at_3s | 73.96 | 73.96 | +0.00 |
| trans.pct_outfield_behind_ball_at_6s | 75.95 | 75.95 | +0.00 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 8.85 | 8.85 | +0.00 |
| trans.time_to_shape_s | 0.83 | 0.83 | +0.00 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 14.92 | 14.92 | +0.00 |
| trans.time_to_shape_static_s | 0.75 | 0.75 | +0.00 |

Final hashes identical to baseline: true

## 11v11 semi_pro vs professional (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 22.83 | 22.83 | +0.00 |
| aerial.headers_clear | 0.83 | 0.83 | +0.00 |
| aerial.headers_pass | 20.83 | 20.83 | +0.00 |
| aerial.headers_shot | 1.17 | 1.17 | +0.00 |
| aerial.jumps_gk | 2.50 | 2.50 | +0.00 |
| aerial.jumps_outfield | 52 | 52 | +0.00 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.00 | 0.00 | +0.00 |
| collision.any.depth_mean_m | 0.00 | 0.00 | +0.00 |
| collision.any.events_per_min | 0.03 | 0.03 | +0.00 |
| collision.any.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.any.stuck_pairs | 0 | 0 | +0.00 |
| collision.any.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.any.ticks_per_min | 0.10 | 0.10 | +0.00 |
| collision.correction_vel_corrected_p50_mps | 0.35 | 0.35 | +0.00 |
| collision.correction_vel_corrected_p99_mps | 12.36 | 12.36 | +0.00 |
| collision.correction_vel_corrected_pct | 0.05 | 0.05 | +0.00 |
| collision.correction_vel_max_mps | 12.99 | 12.99 | +0.00 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.03 | 0.03 | +0.00 |
| collision.opponent.depth_max_m | 0.00 | 0.00 | +0.00 |
| collision.opponent.depth_mean_m | 0.00 | 0.00 | +0.00 |
| collision.opponent.events_per_min | 0.03 | 0.03 | +0.00 |
| collision.opponent.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.opponent.stuck_pairs | 0 | 0 | +0.00 |
| collision.opponent.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.opponent.ticks_per_min | 0.10 | 0.10 | +0.00 |
| collision.teammate.depth_max_m | 0 | 0 | +0.00 |
| collision.teammate.depth_mean_m | 0 | 0 | +0.00 |
| collision.teammate.events_per_min | 0 | 0 | +0.00 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.teammate.ticks_per_min | 0 | 0 | +0.00 |
| collisions.depth.carrier_episode_mean_ticks | 3 | 3 | +0.00 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 0 | 0 | +0.00 |
| collisions.depth.max_cm | 0.33 | 0.33 | +0.00 |
| collisions.depth.mean_cm | 0.86 | 0.86 | +0.00 |
| collisions.depth.onset_closing_speed_mean_mps | 5.82 | 5.82 | +0.00 |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 5.82 | 5.82 | +0.00 |
| collisions.depth.restart_onset_episodes_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| contact.carrier_episodes_per_10min | 12.99 | 12.99 | +0.00 |
| contact.controlled_player_episodes_per_10min | 91.76 | 91.76 | +0.00 |
| contact.episodes_per_10min | 130.9 | 130.9 | +0.00 |
| contact.initiated_per_10min | 65.45 | 65.45 | +0.00 |
| contact.off_ball_episodes_per_10min | 104.9 | 104.9 | +0.00 |
| coord.cruise_over72_pct | 43.05 | 43.05 | +0.00 |
| coord.dual_chaser_pct_of_loose | 16.65 | 16.65 | +0.00 |
| coord.dual_chaser_ticks_per_min | 364.9 | 364.9 | +0.00 |
| coord.engagers3_pct_of_carrier_ticks | 0.04 | 0.04 | +0.00 |
| coord.engagers3_ticks_per_min | 0.27 | 0.27 | +0.00 |
| coord.mark_steal_per_defender_min | 0.07 | 0.07 | +0.00 |
| coord.max_simultaneous_chasers | 3.50 | 3.50 | +0.00 |
| def.interception_events_per_10min | 25.81 | 25.81 | +0.00 |
| def.interceptions_per_10min | 31.64 | 31.64 | +0.00 |
| def.tackle_attempts_per_10min | 19.81 | 19.81 | +0.00 |
| def.tackle_success_pct | 58.31 | 58.31 | +0.00 |
| def.tackles_won_per_10min | 11.16 | 11.16 | +0.00 |
| gk.catch_share_pct | 51.67 | 51.67 | +0.00 |
| gk.catches | 0.83 | 0.83 | +0.00 |
| gk.claims_non_save | 0.83 | 0.83 | +0.00 |
| gk.dive.count | 2.17 | 2.17 | +0.00 |
| gk.dive.down_max_ticks | 29.17 | 29.17 | +0.00 |
| gk.dive.down_mean_ticks | 24.97 | 24.97 | +0.00 |
| gk.dive.duration_max_ticks | 38.33 | 38.33 | +0.00 |
| gk.dive.duration_mean_ticks | 32.89 | 32.89 | +0.00 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0.17 | 0.17 | +0.00 |
| gk.dive.in_goal_scored_pct | 13.89 | 13.89 | +0.00 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 18.49 | 18.49 | +0.00 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 22.16 | 22.16 | +0.00 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 0.33 | 0.33 | +0.00 |
| gk.dive.live_ball_down_ticks | 22.50 | 22.50 | +0.00 |
| gk.dive.live_ball_down_ticks_per_10min | 22.49 | 22.49 | +0.00 |
| gk.dive.per_10min | 2.17 | 2.17 | +0.00 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 69.06 | 69.06 | +0.00 |
| gk.excursion_mean_s | 1.16 | 1.16 | +0.00 |
| gk.excursions_gt1s_per_10min | 2.50 | 2.50 | +0.00 |
| gk.gathers | 1.67 | 1.67 | +0.00 |
| gk.goals_conceded | 1.17 | 1.17 | +0.00 |
| gk.goals_conceded_gk_gt3m_off_line | 1 | 1 | +0.00 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.23 | 1.23 | +0.00 |
| gk.hands.hold_mean_s | 1.22 | 1.22 | +0.00 |
| gk.hands.holds | 1.17 | 1.17 | +0.00 |
| gk.line_dist_at_conceded_shot_mean_m | 4.31 | 4.31 | +0.00 |
| gk.line_dist_max_m | 8.22 | 8.22 | +0.00 |
| gk.line_dist_mean_m | 4.59 | 4.59 | +0.00 |
| gk.parries | 0.83 | 0.83 | +0.00 |
| gk.parry_central_rest_pct | 0 | 0 | +0.00 |
| gk.pct_outside_6yd | 0.84 | 0.84 | +0.00 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0 | 0 | +0.00 |
| gk.rush_count | 4.33 | 4.33 | +0.00 |
| gk.rush_per_10min | 4.33 | 4.33 | +0.00 |
| gk.saves | 1.83 | 1.83 | +0.00 |
| gk.tips_over | 0.17 | 0.17 | +0.00 |
| match.fouls | 0.67 | 0.67 | +0.00 |
| match.goals | 1.17 | 1.17 | +0.00 |
| match.offsides | 0.17 | 0.17 | +0.00 |
| match.passes_completed_pct | 80.59 | 80.59 | +0.00 |
| match.possession_pct | 50.00 | 50.00 | +0.00 |
| match.shots | 6 | 6 | +0.00 |
| match.shots_on_target | 2.50 | 2.50 | +0.00 |
| move.accel_from_pos_mean_mps2 | 10.96 | 10.96 | +0.00 |
| move.accel_gt10_pct | 40.66 | 40.66 | +0.00 |
| move.accel_mean_mps2 | 10.93 | 10.93 | +0.00 |
| move.class_time_pct.0 | 6.06 | 6.06 | +0.00 |
| move.class_time_pct.1 | 3.03 | 3.03 | +0.00 |
| move.class_time_pct.2 | 69.38 | 69.38 | +0.00 |
| move.class_time_pct.3 | 21.54 | 21.54 | +0.00 |
| move.dspeed_max_mps_per_tick | 6.72 | 6.72 | +0.00 |
| move.heading_change_p95_deg_per_tick_gt3mps | 4.04 | 4.04 | +0.00 |
| move.heading_change_pct.0_10 | 98.63 | 98.63 | +0.00 |
| move.heading_change_pct.10_45 | 1.36 | 1.36 | +0.00 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | +0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 6.49 | 6.49 | +0.00 |
| move.lateral_accel_mean_mps2 | 6.93 | 6.93 | +0.00 |
| move.reversals_per_player_min | 0.00 | 0.00 | +0.00 |
| move.side_flips_by_class.0_per_player_min | 98.62 | 98.62 | +0.00 |
| move.side_flips_by_class.0_share_pct | 36.14 | 36.14 | +0.00 |
| move.side_flips_by_class.1_per_player_min | 31.67 | 31.67 | +0.00 |
| move.side_flips_by_class.1_share_pct | 5.85 | 5.85 | +0.00 |
| move.side_flips_by_class.2_per_player_min | 10.57 | 10.57 | +0.00 |
| move.side_flips_by_class.2_share_pct | 44.69 | 44.69 | +0.00 |
| move.side_flips_by_class.3_per_player_min | 10.13 | 10.13 | +0.00 |
| move.side_flips_by_class.3_share_pct | 13.33 | 13.33 | +0.00 |
| move.side_flips_cause.desired_per_player_min | 6.11 | 6.11 | +0.00 |
| move.side_flips_cause.filter_per_player_min | 8.69 | 8.69 | +0.00 |
| move.side_flips_cause.limiter_per_player_min | 0.78 | 0.78 | +0.00 |
| move.side_flips_cause.sampler_per_player_min | 0.83 | 0.83 | +0.00 |
| move.side_flips_per_player_min | 16.40 | 16.40 | +0.00 |
| move.side_flips_schmitt_per_player_min | 35.60 | 35.60 | +0.00 |
| move.side_flips_speed_ge3_per_player_min | 17.96 | 17.96 | +0.00 |
| move.side_flips_speed_lt3_per_player_min | 10.57 | 10.57 | +0.00 |
| move.speed_oscillation_pct | 3.52 | 3.52 | +0.00 |
| move.turn_rate_mean_deg_per_s | 85.62 | 85.62 | +0.00 |
| pass.attempts_per_10min | 153.0 | 153.0 | +0.00 |
| pass.clearances_per_10min | 5.83 | 5.83 | +0.00 |
| pass.completion.ground_pct | 93.04 | 93.04 | +0.00 |
| pass.completion.lofted_pct | 36.51 | 36.51 | +0.00 |
| pass.completion.switch_pct | 0 | 0 | +0.00 |
| pass.completion.through_pct | 87.17 | 87.17 | +0.00 |
| pass.completion_pct | 76.97 | 76.97 | +0.00 |
| pass.forward_share_pct | 66.23 | 66.23 | +0.00 |
| pass.ground_share_pct | 37.26 | 37.26 | +0.00 |
| pass.intercepted_pct | 20.85 | 20.85 | +0.00 |
| pass.lofted_share_pct | 24.69 | 24.69 | +0.00 |
| pass.mean_length_m | 15.60 | 15.60 | +0.00 |
| pass.restart_passes_per_10min | 5.16 | 5.16 | +0.00 |
| pass.switch_share_pct | 0.46 | 0.46 | +0.00 |
| pass.through_share_pct | 38.05 | 38.05 | +0.00 |
| press.closing_down_mean_s | 0.37 | 0.37 | +0.00 |
| press.closing_down_median_s | 0.03 | 0.03 | +0.00 |
| press.closing_down_unpressed_pct | 52.17 | 52.17 | +0.00 |
| press.pressure_share_pct | 28.93 | 28.93 | +0.00 |
| press.receptions_per_10min | 170.9 | 170.9 | +0.00 |
| punish.goal_pct_of_high_turnovers | 1.19 | 1.19 | +0.00 |
| punish.goals_within_10s_per_10min | 0.17 | 0.17 | +0.00 |
| punish.high_turnovers_won_per_10min | 9.32 | 9.32 | +0.00 |
| punish.shot_pct_of_high_turnovers | 23.47 | 23.47 | +0.00 |
| punish.shots_within_10s_per_10min | 2.00 | 2.00 | +0.00 |
| ref.advantages_played | 0.17 | 0.17 | +0.00 |
| ref.blue_cards | 0 | 0 | +0.00 |
| ref.fouls | 0.67 | 0.67 | +0.00 |
| ref.fouls.challenge_per_10min | 0.33 | 0.33 | +0.00 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.holding_pushing_per_10min | 0 | 0 | +0.00 |
| ref.fouls.impeding_per_10min | 0.33 | 0.33 | +0.00 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 0.67 | 0.67 | +0.00 |
| ref.fouls_per_yellow | 1 | 1 | +0.00 |
| ref.keeper_8s | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0.17 | 0.17 | +0.00 |
| ref.penalties_conceded | 0.17 | 0.17 | +0.00 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0.17 | 0.17 | +0.00 |
| ref.yellow_cards_per_10min | 0.17 | 0.17 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 18.61 | 18.61 | +0.00 |
| shape.attacking.anchor_dist_m.forward | 22.97 | 22.97 | +0.00 |
| shape.attacking.anchor_dist_m.goalkeeper | 2.24 | 2.24 | +0.00 |
| shape.attacking.anchor_dist_m.midfielder | 15.93 | 15.93 | +0.00 |
| shape.attacking.anchor_dist_shape_m.defender | 14.71 | 14.71 | +0.00 |
| shape.attacking.anchor_dist_shape_m.forward | 17.82 | 17.82 | +0.00 |
| shape.attacking.anchor_dist_shape_m.midfielder | 9.77 | 9.77 | +0.00 |
| shape.attacking.bbox_area_m2 | 1830.9 | 1830.9 | +0.00 |
| shape.attacking.bbox_depth_m | 40.22 | 40.22 | +0.00 |
| shape.attacking.bbox_width_m | 44.30 | 44.30 | +0.00 |
| shape.attacking.length_m | 40.22 | 40.22 | +0.00 |
| shape.attacking.nearest_mate_mean_m | 11.87 | 11.87 | +0.00 |
| shape.attacking.nearest_mate_p10_m | 5.91 | 5.91 | +0.00 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 18.84 | 18.84 | +0.00 |
| shape.attacking.width_m | 44.30 | 44.30 | +0.00 |
| shape.defending.anchor_dist_m.defender | 17.11 | 17.11 | +0.00 |
| shape.defending.anchor_dist_m.forward | 25.30 | 25.30 | +0.00 |
| shape.defending.anchor_dist_m.goalkeeper | 2.47 | 2.47 | +0.00 |
| shape.defending.anchor_dist_m.midfielder | 16.63 | 16.63 | +0.00 |
| shape.defending.anchor_dist_shape_m.defender | 15.20 | 15.20 | +0.00 |
| shape.defending.anchor_dist_shape_m.forward | 18.32 | 18.32 | +0.00 |
| shape.defending.anchor_dist_shape_m.midfielder | 9.74 | 9.74 | +0.00 |
| shape.defending.bbox_area_m2 | 1440.4 | 1440.4 | +0.00 |
| shape.defending.bbox_depth_m | 36.60 | 36.60 | +0.00 |
| shape.defending.bbox_width_m | 37.65 | 37.65 | +0.00 |
| shape.defending.length_m | 36.60 | 36.60 | +0.00 |
| shape.defending.line_x_std_m | 5.02 | 5.02 | +0.00 |
| shape.defending.line_x_variance_m2 | 46.64 | 46.64 | +0.00 |
| shape.defending.nearest_mate_mean_m | 10.62 | 10.62 | +0.00 |
| shape.defending.nearest_mate_p10_m | 6.02 | 6.02 | +0.00 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 72.33 | 72.33 | +0.00 |
| shape.defending.stretch_m | 16.59 | 16.59 | +0.00 |
| shape.defending.swarm2_pct | 0.31 | 0.31 | +0.00 |
| shape.defending.swarm3_pct | 0 | 0 | +0.00 |
| shape.defending.width_m | 37.65 | 37.65 | +0.00 |
| shot.count | 6 | 6 | +0.00 |
| shot.goals_per_shot | 0.25 | 0.25 | +0.00 |
| shot.mean_distance_m | 12.14 | 12.14 | +0.00 |
| shot.outside_box_pct | 12.50 | 12.50 | +0.00 |
| shot.penalties | 0.17 | 0.17 | +0.00 |
| shot.per_10min | 5.99 | 5.99 | +0.00 |
| shot.sot_pct | 45.68 | 45.68 | +0.00 |
| shot.xg | 1.36 | 1.36 | +0.00 |
| shot.xg_per_10min | 1.36 | 1.36 | +0.00 |
| shot.xg_per_shot | 0.21 | 0.21 | +0.00 |
| support.carrier_pct_of_open_play | 19.30 | 19.30 | +0.00 |
| support.cluster_pct | 5.32 | 5.32 | +0.00 |
| support.depth_m | 39.00 | 39.00 | +0.00 |
| support.forward_options_mean | 0.54 | 0.54 | +0.00 |
| support.nearest_option_dist_m | 13.43 | 13.43 | +0.00 |
| support.open_options_mean | 3.36 | 3.36 | +0.00 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 63.48 | 63.48 | +0.00 |
| support.passes_completed_tracked | 119.3 | 119.3 | +0.00 |
| support.release_pass_completed_pct | 25 | 25 | +0.00 |
| support.releases_per_10min | 2.83 | 2.83 | +0.00 |
| support.run_abandon_per_10min | 0 | 0 | +0.00 |
| support.runs_in_behind_per_10min | 0.50 | 0.50 | +0.00 |
| support.ticks_with_le1_option_pct | 26.44 | 26.44 | +0.00 |
| support.width_m | 44.01 | 44.01 | +0.00 |
| trans.count_per_10min | 28.31 | 28.31 | +0.00 |
| trans.counterpress_pct | 60.53 | 60.53 | +0.00 |
| trans.forward_recovery_speed_mps_0_5s | 7.10 | 7.10 | +0.00 |
| trans.forward_sprint_share_0_5s | 66.88 | 66.88 | +0.00 |
| trans.forward_sprint_share_0_5s_7mps | 58.89 | 58.89 | +0.00 |
| trans.forwards_staying_high_mean | 1.43 | 1.43 | +0.00 |
| trans.in_shape_at_turnover_pct | 59.85 | 59.85 | +0.00 |
| trans.mid_recovery_speed_mps_0_5s | 6.52 | 6.52 | +0.00 |
| trans.mid_sprint_share_0_5s | 59.99 | 59.99 | +0.00 |
| trans.mid_sprint_share_0_5s_7mps | 50.49 | 50.49 | +0.00 |
| trans.outfield_stamina_end_permille | 902.6 | 902.6 | +0.00 |
| trans.pct_outfield_behind_ball_at_3s | 76.39 | 76.39 | +0.00 |
| trans.pct_outfield_behind_ball_at_6s | 76.20 | 76.20 | +0.00 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 12.09 | 12.09 | +0.00 |
| trans.time_to_shape_s | 0.85 | 0.85 | +0.00 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 18.51 | 18.51 | +0.00 |
| trans.time_to_shape_static_s | 0.67 | 0.67 | +0.00 |

Final hashes identical to baseline: true

## 11v11 world_class vs professional (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 24.83 | 25.50 | +0.67 |
| aerial.headers_clear | 1.17 | 0.67 | -0.50 |
| aerial.headers_pass | 21.17 | 22.33 | +1.17 |
| aerial.headers_shot | 2.50 | 2.50 | +0.00 |
| aerial.jumps_gk | 3.50 | 2.50 | -1.00 |
| aerial.jumps_outfield | 61 | 60.83 | -0.17 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.07 | 0.15 | +0.07 |
| collision.any.depth_mean_m | 0.05 | 0.07 | +0.02 |
| collision.any.events_per_min | 0.07 | 0.23 | +0.17 |
| collision.any.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.any.stuck_pairs | 0 | 0 | +0.00 |
| collision.any.ticks_gt1cm_per_min | 0.07 | 0.20 | +0.13 |
| collision.any.ticks_per_min | 0.07 | 0.37 | +0.30 |
| collision.correction_vel_corrected_p50_mps | 0.30 | 0.31 | +0.01 |
| collision.correction_vel_corrected_p99_mps | 11.84 | 12.24 | +0.40 |
| collision.correction_vel_corrected_pct | 0.06 | 0.06 | +0.00 |
| collision.correction_vel_max_mps | 12.82 | 12.93 | +0.11 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.03 | 0.03 | +0.00 |
| collision.opponent.depth_max_m | 0 | 0.00 | +0.00 |
| collision.opponent.depth_mean_m | 0 | 0.00 | +0.00 |
| collision.opponent.events_per_min | 0 | 0.03 | +0.03 |
| collision.opponent.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.opponent.stuck_pairs | 0 | 0 | +0.00 |
| collision.opponent.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.opponent.ticks_per_min | 0 | 0.13 | +0.13 |
| collision.teammate.depth_max_m | 0.04 | 0.07 | +0.04 |
| collision.teammate.depth_mean_m | 0.02 | 0.04 | +0.02 |
| collision.teammate.events_per_min | 0.03 | 0.10 | +0.07 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0.03 | 0.10 | +0.07 |
| collision.teammate.ticks_per_min | 0.03 | 0.12 | +0.08 |
| collisions.depth.carrier_episode_mean_ticks | n/a | 4 | n/a |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 0 | 0 | +0.00 |
| collisions.depth.max_cm | 7.33 | 14.67 | +7.33 |
| collisions.depth.mean_cm | 14.49 | 9.96 | -4.52 |
| collisions.depth.onset_closing_speed_mean_mps | n/a | 6.32 | n/a |
| collisions.depth.onset_closing_speed_shallow_mean_mps | n/a | 6.32 | n/a |
| collisions.depth.restart_onset_episodes_per_10min | 0.66 | 2.00 | +1.33 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0.33 | 1.00 | +0.67 |
| collisions.depth.ticks_gt5cm_per_10min | 0.66 | 2.00 | +1.33 |
| contact.carrier_episodes_per_10min | 13.65 | 12.99 | -0.67 |
| contact.controlled_player_episodes_per_10min | 104.6 | 98.89 | -5.68 |
| contact.episodes_per_10min | 141.5 | 141.8 | +0.31 |
| contact.initiated_per_10min | 70.77 | 70.92 | +0.15 |
| contact.off_ball_episodes_per_10min | 114.2 | 115.9 | +1.64 |
| coord.cruise_over72_pct | 44.68 | 44.26 | -0.43 |
| coord.dual_chaser_pct_of_loose | 16.16 | 16.83 | +0.67 |
| coord.dual_chaser_ticks_per_min | 372.7 | 399.6 | +26.86 |
| coord.engagers3_pct_of_carrier_ticks | 0.03 | 0.11 | +0.08 |
| coord.engagers3_ticks_per_min | 0.18 | 0.63 | +0.45 |
| coord.mark_steal_per_defender_min | 0.22 | 0.13 | -0.09 |
| coord.max_simultaneous_chasers | 4.17 | 4.17 | +0.00 |
| def.interception_events_per_10min | 27.81 | 27.64 | -0.17 |
| def.interceptions_per_10min | 33.64 | 32.14 | -1.50 |
| def.tackle_attempts_per_10min | 16.65 | 18.65 | +2.00 |
| def.tackle_success_pct | 58.66 | 61.69 | +3.03 |
| def.tackles_won_per_10min | 9.99 | 11.32 | +1.33 |
| gk.catch_share_pct | 43.06 | 54.17 | +11.11 |
| gk.catches | 1.67 | 1.17 | -0.50 |
| gk.claims_non_save | 0 | 0.33 | +0.33 |
| gk.dive.count | 3.83 | 3.50 | -0.33 |
| gk.dive.down_max_ticks | 52 | 44.83 | -7.17 |
| gk.dive.down_mean_ticks | 29.73 | 30.76 | +1.03 |
| gk.dive.duration_max_ticks | 82.17 | 76.83 | -5.33 |
| gk.dive.duration_mean_ticks | 44.56 | 50.02 | +5.46 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 1 | 0.83 | -0.17 |
| gk.dive.in_goal_scored_pct | 17.78 | 30.09 | +12.31 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 57.28 | 41.43 | -15.84 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 61.61 | 48.59 | -13.02 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 9.32 | 4.50 | -4.82 |
| gk.dive.live_ball_down_ticks | 71 | 53.17 | -17.83 |
| gk.dive.live_ball_down_ticks_per_10min | 70.93 | 53.09 | -17.84 |
| gk.dive.per_10min | 3.83 | 3.49 | -0.34 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 77.54 | 94.04 | +16.49 |
| gk.excursion_mean_s | 1.07 | 0.81 | -0.26 |
| gk.excursions_gt1s_per_10min | 2.83 | 0.50 | -2.33 |
| gk.gathers | 1.67 | 1.50 | -0.17 |
| gk.goals_conceded | 1 | 1.50 | +0.50 |
| gk.goals_conceded_gk_gt3m_off_line | 0.50 | 0.67 | +0.17 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.90 | 1.88 | -0.02 |
| gk.hands.hold_mean_s | 2.15 | 2.21 | +0.06 |
| gk.hands.holds | 1.67 | 1.33 | -0.33 |
| gk.line_dist_at_conceded_shot_mean_m | 2.59 | 2.90 | +0.30 |
| gk.line_dist_max_m | 7.93 | 7.19 | -0.74 |
| gk.line_dist_mean_m | 4.55 | 4.53 | -0.01 |
| gk.parries | 1.67 | 0.33 | -1.33 |
| gk.parry_central_rest_pct | 5.56 | 0 | -5.56 |
| gk.pct_outside_6yd | 0.98 | 0.40 | -0.58 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0 | 0 | +0.00 |
| gk.rush_count | 5.67 | 3 | -2.67 |
| gk.rush_per_10min | 5.66 | 3.00 | -2.67 |
| gk.saves | 3.67 | 2 | -1.67 |
| gk.tips_over | 0.33 | 0.50 | +0.17 |
| match.fouls | 1.50 | 1.17 | -0.33 |
| match.goals | 1 | 1.50 | +0.50 |
| match.offsides | 0.33 | 0 | -0.33 |
| match.passes_completed_pct | 78.20 | 79.94 | +1.75 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 6.67 | 5.50 | -1.17 |
| match.shots_on_target | 3.83 | 2.67 | -1.17 |
| move.accel_from_pos_mean_mps2 | 11.32 | 11.26 | -0.06 |
| move.accel_gt10_pct | 42.47 | 42.18 | -0.30 |
| move.accel_mean_mps2 | 11.30 | 11.23 | -0.07 |
| move.class_time_pct.0 | 6.26 | 6.36 | +0.10 |
| move.class_time_pct.1 | 2.88 | 2.99 | +0.11 |
| move.class_time_pct.2 | 70.23 | 69.43 | -0.79 |
| move.class_time_pct.3 | 20.63 | 21.21 | +0.58 |
| move.dspeed_max_mps_per_tick | 6.35 | 6.54 | +0.18 |
| move.heading_change_p95_deg_per_tick_gt3mps | 4.09 | 4.06 | -0.03 |
| move.heading_change_pct.0_10 | 98.61 | 98.61 | -0.00 |
| move.heading_change_pct.10_45 | 1.38 | 1.39 | +0.01 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | -0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | -0.00 |
| move.heading_sign_flips_per_player_min | 6.94 | 6.98 | +0.04 |
| move.lateral_accel_mean_mps2 | 7.13 | 7.10 | -0.02 |
| move.reversals_per_player_min | 0.01 | 0.01 | -0.00 |
| move.side_flips_by_class.0_per_player_min | 99.00 | 99.18 | +0.18 |
| move.side_flips_by_class.0_share_pct | 34.82 | 35.24 | +0.42 |
| move.side_flips_by_class.1_per_player_min | 37.01 | 35.57 | -1.45 |
| move.side_flips_by_class.1_share_pct | 6.00 | 5.94 | -0.06 |
| move.side_flips_by_class.2_per_player_min | 11.72 | 11.92 | +0.20 |
| move.side_flips_by_class.2_share_pct | 46.24 | 46.18 | -0.06 |
| move.side_flips_by_class.3_per_player_min | 11.17 | 10.68 | -0.49 |
| move.side_flips_by_class.3_share_pct | 12.94 | 12.64 | -0.30 |
| move.side_flips_cause.desired_per_player_min | 6.48 | 6.62 | +0.15 |
| move.side_flips_cause.filter_per_player_min | 9.65 | 9.63 | -0.02 |
| move.side_flips_cause.limiter_per_player_min | 0.87 | 0.84 | -0.03 |
| move.side_flips_cause.sampler_per_player_min | 0.80 | 0.82 | +0.02 |
| move.side_flips_per_player_min | 17.80 | 17.91 | +0.11 |
| move.side_flips_schmitt_per_player_min | 36.32 | 37.38 | +1.06 |
| move.side_flips_speed_ge3_per_player_min | 19.41 | 19.49 | +0.08 |
| move.side_flips_speed_lt3_per_player_min | 11.66 | 11.77 | +0.11 |
| move.speed_oscillation_pct | 3.66 | 3.67 | +0.01 |
| move.turn_rate_mean_deg_per_s | 86.82 | 86.83 | +0.00 |
| pass.attempts_per_10min | 165.2 | 169.0 | +3.83 |
| pass.clearances_per_10min | 4.16 | 5.49 | +1.33 |
| pass.completion.ground_pct | 92.37 | 90.48 | -1.89 |
| pass.completion.lofted_pct | 34.38 | 38.07 | +3.69 |
| pass.completion.switch_pct | 45.83 | 100 | +54.17 |
| pass.completion.through_pct | 86.35 | 92.76 | +6.41 |
| pass.completion_pct | 74.99 | 76.88 | +1.90 |
| pass.forward_share_pct | 61.48 | 60.27 | -1.21 |
| pass.ground_share_pct | 39.08 | 39.27 | +0.19 |
| pass.intercepted_pct | 20.42 | 19.02 | -1.40 |
| pass.lofted_share_pct | 26.25 | 27.27 | +1.02 |
| pass.mean_length_m | 15.80 | 15.76 | -0.04 |
| pass.restart_passes_per_10min | 9.16 | 8.66 | -0.50 |
| pass.switch_share_pct | 0.69 | 0.10 | -0.59 |
| pass.through_share_pct | 34.67 | 33.46 | -1.21 |
| press.closing_down_mean_s | 0.33 | 0.31 | -0.02 |
| press.closing_down_median_s | 0.04 | 0.00 | -0.04 |
| press.closing_down_unpressed_pct | 54.08 | 52.48 | -1.60 |
| press.pressure_share_pct | 25.66 | 27.95 | +2.29 |
| press.receptions_per_10min | 179.0 | 185.0 | +6.00 |
| punish.goal_pct_of_high_turnovers | 3.70 | 5.34 | +1.64 |
| punish.goals_within_10s_per_10min | 0.50 | 0.50 | +0.00 |
| punish.high_turnovers_won_per_10min | 10.99 | 9.66 | -1.33 |
| punish.shot_pct_of_high_turnovers | 26.39 | 17.04 | -9.35 |
| punish.shots_within_10s_per_10min | 3.16 | 1.66 | -1.50 |
| ref.advantages_played | 0.67 | 1 | +0.33 |
| ref.blue_cards | 0 | 0 | +0.00 |
| ref.fouls | 1.50 | 1.17 | -0.33 |
| ref.fouls.challenge_per_10min | 1.00 | 0.50 | -0.50 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.holding_pushing_per_10min | 0 | 0 | +0.00 |
| ref.fouls.impeding_per_10min | 0.50 | 0.67 | +0.17 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 1.50 | 1.16 | -0.33 |
| ref.fouls_per_yellow | 1.50 | 1.50 | +0.00 |
| ref.keeper_8s | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0 | 0 | +0.00 |
| ref.penalties_conceded | 0 | 0 | +0.00 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0.33 | 0.67 | +0.33 |
| ref.yellow_cards_per_10min | 0.33 | 0.67 | +0.33 |
| shape.attacking.anchor_dist_m.defender | 18.98 | 19.27 | +0.29 |
| shape.attacking.anchor_dist_m.forward | 25.06 | 24.05 | -1.01 |
| shape.attacking.anchor_dist_m.goalkeeper | 2.24 | 2.23 | -0.01 |
| shape.attacking.anchor_dist_m.midfielder | 16.29 | 17.36 | +1.07 |
| shape.attacking.anchor_dist_shape_m.defender | 14.81 | 15.27 | +0.46 |
| shape.attacking.anchor_dist_shape_m.forward | 19.86 | 19.39 | -0.46 |
| shape.attacking.anchor_dist_shape_m.midfielder | 9.60 | 11.62 | +2.02 |
| shape.attacking.bbox_area_m2 | 1818.1 | 1832.6 | +14.46 |
| shape.attacking.bbox_depth_m | 39.94 | 39.98 | +0.05 |
| shape.attacking.bbox_width_m | 44.32 | 44.68 | +0.36 |
| shape.attacking.length_m | 39.94 | 39.98 | +0.05 |
| shape.attacking.nearest_mate_mean_m | 11.79 | 11.81 | +0.03 |
| shape.attacking.nearest_mate_p10_m | 5.84 | 5.75 | -0.09 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 18.84 | 18.99 | +0.15 |
| shape.attacking.width_m | 44.32 | 44.68 | +0.36 |
| shape.defending.anchor_dist_m.defender | 17.78 | 17.76 | -0.02 |
| shape.defending.anchor_dist_m.forward | 27.56 | 26.66 | -0.90 |
| shape.defending.anchor_dist_m.goalkeeper | 2.49 | 2.49 | -0.00 |
| shape.defending.anchor_dist_m.midfielder | 17.02 | 17.63 | +0.61 |
| shape.defending.anchor_dist_shape_m.defender | 15.64 | 16.21 | +0.57 |
| shape.defending.anchor_dist_shape_m.forward | 20.68 | 20.17 | -0.51 |
| shape.defending.anchor_dist_shape_m.midfielder | 9.70 | 11.35 | +1.65 |
| shape.defending.bbox_area_m2 | 1460.8 | 1404.1 | -56.63 |
| shape.defending.bbox_depth_m | 36.63 | 35.91 | -0.72 |
| shape.defending.bbox_width_m | 38.22 | 37.56 | -0.66 |
| shape.defending.length_m | 36.63 | 35.91 | -0.72 |
| shape.defending.line_x_std_m | 5.45 | 5.13 | -0.31 |
| shape.defending.line_x_variance_m2 | 54.37 | 48.44 | -5.93 |
| shape.defending.nearest_mate_mean_m | 10.54 | 10.30 | -0.25 |
| shape.defending.nearest_mate_p10_m | 5.74 | 5.56 | -0.18 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 70.65 | 71.05 | +0.40 |
| shape.defending.stretch_m | 16.54 | 16.34 | -0.19 |
| shape.defending.swarm2_pct | 0.03 | 1.12 | +1.09 |
| shape.defending.swarm3_pct | 0 | 0 | +0.00 |
| shape.defending.width_m | 38.22 | 37.56 | -0.66 |
| shot.count | 6.67 | 5.50 | -1.17 |
| shot.goals_per_shot | 0.14 | 0.25 | +0.11 |
| shot.mean_distance_m | 11.98 | 13.94 | +1.95 |
| shot.outside_box_pct | 3.33 | 4.85 | +1.52 |
| shot.penalties | 0 | 0 | +0.00 |
| shot.per_10min | 6.66 | 5.49 | -1.17 |
| shot.sot_pct | 58.75 | 44.37 | -14.38 |
| shot.xg | 1.22 | 0.79 | -0.43 |
| shot.xg_per_10min | 1.22 | 0.79 | -0.43 |
| shot.xg_per_shot | 0.18 | 0.14 | -0.04 |
| support.carrier_pct_of_open_play | 17.51 | 16.55 | -0.96 |
| support.cluster_pct | 4.65 | 5.67 | +1.02 |
| support.depth_m | 38.90 | 38.47 | -0.43 |
| support.forward_options_mean | 0.56 | 0.56 | -0.00 |
| support.nearest_option_dist_m | 13.29 | 12.81 | -0.48 |
| support.open_options_mean | 3.21 | 3.38 | +0.16 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 67.85 | 63.67 | -4.19 |
| support.passes_completed_tracked | 123.3 | 131 | +7.67 |
| support.release_pass_completed_pct | 41.67 | 59.72 | +18.06 |
| support.releases_per_10min | 4.00 | 2.83 | -1.17 |
| support.run_abandon_per_10min | 0.17 | 0 | -0.17 |
| support.runs_in_behind_per_10min | 1 | 1.17 | +0.17 |
| support.ticks_with_le1_option_pct | 25.48 | 25.09 | -0.39 |
| support.width_m | 43.72 | 44.18 | +0.46 |
| trans.count_per_10min | 28.48 | 28.97 | +0.50 |
| trans.counterpress_pct | 58.93 | 57.83 | -1.11 |
| trans.forward_recovery_speed_mps_0_5s | 7.16 | 7.22 | +0.06 |
| trans.forward_sprint_share_0_5s | 68.56 | 68.56 | +0.00 |
| trans.forward_sprint_share_0_5s_7mps | 61.11 | 61.39 | +0.28 |
| trans.forwards_staying_high_mean | 1.60 | 1.65 | +0.06 |
| trans.in_shape_at_turnover_pct | 59.77 | 61.67 | +1.89 |
| trans.mid_recovery_speed_mps_0_5s | 6.58 | 6.61 | +0.03 |
| trans.mid_sprint_share_0_5s | 60.62 | 61.67 | +1.05 |
| trans.mid_sprint_share_0_5s_7mps | 52.03 | 52.53 | +0.50 |
| trans.outfield_stamina_end_permille | 902.8 | 901.1 | -1.72 |
| trans.pct_outfield_behind_ball_at_3s | 74.58 | 75.44 | +0.86 |
| trans.pct_outfield_behind_ball_at_6s | 73.77 | 74.53 | +0.76 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 10.35 | 15.18 | +4.83 |
| trans.time_to_shape_s | 0.89 | 0.78 | -0.11 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 19.94 | 26.59 | +6.64 |
| trans.time_to_shape_static_s | 0.68 | 0.68 | +0.00 |

Final hashes identical to baseline: false

## 11v11 professional vs world_class (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 21.83 | 25.67 | +3.83 |
| aerial.headers_clear | 0.67 | 1.33 | +0.67 |
| aerial.headers_pass | 19 | 21.83 | +2.83 |
| aerial.headers_shot | 2.17 | 2.50 | +0.33 |
| aerial.jumps_gk | 2.33 | 2.33 | -0.00 |
| aerial.jumps_outfield | 50.83 | 55.67 | +4.83 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.07 | 0.00 | -0.07 |
| collision.any.depth_mean_m | 0.03 | 0.00 | -0.03 |
| collision.any.events_per_min | 0.07 | 0.03 | -0.03 |
| collision.any.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.any.stuck_pairs | 0 | 0 | +0.00 |
| collision.any.ticks_gt1cm_per_min | 0.07 | 0 | -0.07 |
| collision.any.ticks_per_min | 0.10 | 0.07 | -0.03 |
| collision.correction_vel_corrected_p50_mps | 0.36 | 0.36 | -0.01 |
| collision.correction_vel_corrected_p99_mps | 12.08 | 12.43 | +0.35 |
| collision.correction_vel_corrected_pct | 0.05 | 0.06 | +0.01 |
| collision.correction_vel_max_mps | 13.21 | 14.05 | +0.84 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.03 | 0.04 | +0.01 |
| collision.opponent.depth_max_m | 0 | 0.00 | +0.00 |
| collision.opponent.depth_mean_m | 0 | 0.00 | +0.00 |
| collision.opponent.events_per_min | 0 | 0.03 | +0.03 |
| collision.opponent.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.opponent.stuck_pairs | 0 | 0 | +0.00 |
| collision.opponent.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.opponent.ticks_per_min | 0 | 0.07 | +0.07 |
| collision.teammate.depth_max_m | 0.04 | 0 | -0.04 |
| collision.teammate.depth_mean_m | 0.02 | 0 | -0.02 |
| collision.teammate.events_per_min | 0.03 | 0 | -0.03 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0.03 | 0 | -0.03 |
| collision.teammate.ticks_per_min | 0.05 | 0 | -0.05 |
| collisions.depth.carrier_episode_mean_ticks | n/a | 2 | n/a |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 0 | 0 | +0.00 |
| collisions.depth.max_cm | 7.33 | 0.08 | -7.25 |
| collisions.depth.mean_cm | 9.67 | 0.23 | -9.45 |
| collisions.depth.onset_closing_speed_mean_mps | n/a | 5.73 | n/a |
| collisions.depth.onset_closing_speed_shallow_mean_mps | n/a | 5.73 | n/a |
| collisions.depth.restart_onset_episodes_per_10min | 0.67 | 0 | -0.67 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0.33 | 0 | -0.33 |
| collisions.depth.ticks_gt5cm_per_10min | 0.67 | 0 | -0.67 |
| contact.carrier_episodes_per_10min | 11.33 | 17.33 | +6.00 |
| contact.controlled_player_episodes_per_10min | 82.81 | 101.5 | +18.69 |
| contact.episodes_per_10min | 119.6 | 149.3 | +29.70 |
| contact.initiated_per_10min | 59.82 | 74.67 | +14.85 |
| contact.off_ball_episodes_per_10min | 96.97 | 114.7 | +17.70 |
| coord.cruise_over72_pct | 37.84 | 44.16 | +6.32 |
| coord.dual_chaser_pct_of_loose | 12.67 | 16.53 | +3.87 |
| coord.dual_chaser_ticks_per_min | 308.8 | 385.7 | +76.88 |
| coord.engagers3_pct_of_carrier_ticks | 0.05 | 0.30 | +0.25 |
| coord.engagers3_ticks_per_min | 0.35 | 1.97 | +1.62 |
| coord.mark_steal_per_defender_min | 0.14 | 0.13 | -0.02 |
| coord.max_simultaneous_chasers | 4.33 | 4.17 | -0.17 |
| def.interception_events_per_10min | 21.16 | 26.17 | +5.01 |
| def.interceptions_per_10min | 28.82 | 34.50 | +5.68 |
| def.tackle_attempts_per_10min | 16.66 | 21.67 | +5.01 |
| def.tackle_success_pct | 64.36 | 59.78 | -4.57 |
| def.tackles_won_per_10min | 10.50 | 13 | +2.50 |
| gk.catch_share_pct | 41.67 | 50 | +8.33 |
| gk.catches | 0.83 | 0.83 | +0.00 |
| gk.claims_non_save | 0.67 | 0.17 | -0.50 |
| gk.dive.count | 3.33 | 3.17 | -0.17 |
| gk.dive.down_max_ticks | 41.67 | 38.50 | -3.17 |
| gk.dive.down_mean_ticks | 29.65 | 27.12 | -2.53 |
| gk.dive.duration_max_ticks | 63.33 | 60 | -3.33 |
| gk.dive.duration_mean_ticks | 44.49 | 41.22 | -3.27 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0.67 | 0.50 | -0.17 |
| gk.dive.in_goal_scored_pct | 12.22 | 10.97 | -1.25 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 34.83 | 32.83 | -1.99 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 38.66 | 36.50 | -2.16 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 13.50 | 1.67 | -11.83 |
| gk.dive.live_ball_down_ticks | 52.17 | 38.17 | -14.00 |
| gk.dive.live_ball_down_ticks_per_10min | 52.16 | 38.17 | -13.99 |
| gk.dive.per_10min | 3.33 | 3.17 | -0.17 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 86.71 | 80.27 | -6.43 |
| gk.excursion_mean_s | 1.20 | 0.78 | -0.42 |
| gk.excursions_gt1s_per_10min | 2.00 | 0.67 | -1.33 |
| gk.gathers | 1.50 | 1 | -0.50 |
| gk.goals_conceded | 1 | 1 | +0.00 |
| gk.goals_conceded_gk_gt3m_off_line | 0.50 | 0.50 | +0.00 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.27 | 1.59 | +0.32 |
| gk.hands.hold_mean_s | 1.60 | 2.27 | +0.67 |
| gk.hands.holds | 1.17 | 1 | -0.17 |
| gk.line_dist_at_conceded_shot_mean_m | 2.25 | 1.97 | -0.28 |
| gk.line_dist_max_m | 8.63 | 7.37 | -1.26 |
| gk.line_dist_mean_m | 4.56 | 4.57 | +0.02 |
| gk.parries | 1 | 0.83 | -0.17 |
| gk.parry_central_rest_pct | 0 | 0 | +0.00 |
| gk.pct_outside_6yd | 0.73 | 0.43 | -0.30 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0 | 0 | +0.00 |
| gk.rush_count | 3.67 | 3.33 | -0.33 |
| gk.rush_per_10min | 3.67 | 3.33 | -0.33 |
| gk.saves | 1.83 | 1.83 | +0.00 |
| gk.tips_over | 0 | 0.17 | +0.17 |
| match.fouls | 1.33 | 0.67 | -0.67 |
| match.goals | 1 | 1 | +0.00 |
| match.offsides | 0.33 | 0.17 | -0.17 |
| match.passes_completed_pct | 80.37 | 80.40 | +0.03 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 5.50 | 5.33 | -0.17 |
| match.shots_on_target | 2.50 | 2.50 | +0.00 |
| move.accel_from_pos_mean_mps2 | 9.85 | 11.27 | +1.42 |
| move.accel_gt10_pct | 36.66 | 42.18 | +5.52 |
| move.accel_mean_mps2 | 9.83 | 11.24 | +1.41 |
| move.class_time_pct.0 | 6.79 | 6.34 | -0.45 |
| move.class_time_pct.1 | 2.37 | 3.01 | +0.64 |
| move.class_time_pct.2 | 65.01 | 69.71 | +4.70 |
| move.class_time_pct.3 | 25.83 | 20.93 | -4.90 |
| move.dspeed_max_mps_per_tick | 6.82 | 6.66 | -0.15 |
| move.heading_change_p95_deg_per_tick_gt3mps | 4.10 | 4.08 | -0.02 |
| move.heading_change_pct.0_10 | 98.64 | 98.58 | -0.05 |
| move.heading_change_pct.10_45 | 1.36 | 1.41 | +0.05 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | -0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 5.66 | 6.87 | +1.21 |
| move.lateral_accel_mean_mps2 | 7.37 | 7.13 | -0.24 |
| move.reversals_per_player_min | 0.01 | 0.01 | +0.00 |
| move.side_flips_by_class.0_per_player_min | 79.36 | 103.0 | +23.67 |
| move.side_flips_by_class.0_share_pct | 35.57 | 36.48 | +0.91 |
| move.side_flips_by_class.1_per_player_min | 38.36 | 36.24 | -2.12 |
| move.side_flips_by_class.1_share_pct | 6.10 | 6.11 | +0.00 |
| move.side_flips_by_class.2_per_player_min | 10.42 | 11.57 | +1.15 |
| move.side_flips_by_class.2_share_pct | 45.69 | 45.03 | -0.65 |
| move.side_flips_by_class.3_per_player_min | 8.30 | 10.58 | +2.28 |
| move.side_flips_by_class.3_share_pct | 12.64 | 12.38 | -0.26 |
| move.side_flips_cause.desired_per_player_min | 5.57 | 6.72 | +1.14 |
| move.side_flips_cause.filter_per_player_min | 7.85 | 9.51 | +1.66 |
| move.side_flips_cause.limiter_per_player_min | 0.66 | 0.85 | +0.19 |
| move.side_flips_cause.sampler_per_player_min | 0.68 | 0.84 | +0.16 |
| move.side_flips_per_player_min | 14.76 | 17.91 | +3.15 |
| move.side_flips_schmitt_per_player_min | 31.14 | 37.13 | +5.99 |
| move.side_flips_speed_ge3_per_player_min | 19.03 | 19.61 | +0.58 |
| move.side_flips_speed_lt3_per_player_min | 8.28 | 11.43 | +3.15 |
| move.speed_oscillation_pct | 4.03 | 3.67 | -0.37 |
| move.turn_rate_mean_deg_per_s | 88.53 | 87.31 | -1.22 |
| pass.attempts_per_10min | 138.3 | 167 | +28.71 |
| pass.clearances_per_10min | 4.67 | 5.50 | +0.83 |
| pass.completion.ground_pct | 90.27 | 90.38 | +0.11 |
| pass.completion.lofted_pct | 30.15 | 31.85 | +1.70 |
| pass.completion.switch_pct | 33.33 | 72.22 | +38.89 |
| pass.completion.through_pct | 89.60 | 92.48 | +2.88 |
| pass.completion_pct | 74.62 | 76.23 | +1.61 |
| pass.forward_share_pct | 62.11 | 58.94 | -3.16 |
| pass.ground_share_pct | 42.34 | 38.65 | -3.68 |
| pass.intercepted_pct | 21.05 | 20.88 | -0.17 |
| pass.lofted_share_pct | 25.72 | 25.42 | -0.29 |
| pass.mean_length_m | 15.96 | 15.89 | -0.06 |
| pass.restart_passes_per_10min | 7.33 | 5 | -2.33 |
| pass.switch_share_pct | 0.31 | 0.57 | +0.25 |
| pass.through_share_pct | 31.95 | 35.92 | +3.98 |
| press.closing_down_mean_s | 0.33 | 0.38 | +0.05 |
| press.closing_down_median_s | 0.02 | 0.05 | +0.03 |
| press.closing_down_unpressed_pct | 48.95 | 49.26 | +0.31 |
| press.pressure_share_pct | 27.06 | 27.28 | +0.23 |
| press.receptions_per_10min | 152.5 | 183.2 | +30.72 |
| punish.goal_pct_of_high_turnovers | 3.04 | 3.19 | +0.15 |
| punish.goals_within_10s_per_10min | 0.33 | 0.50 | +0.17 |
| punish.high_turnovers_won_per_10min | 9.33 | 11.50 | +2.17 |
| punish.shot_pct_of_high_turnovers | 23.41 | 19.16 | -4.25 |
| punish.shots_within_10s_per_10min | 2.33 | 2.33 | +0.00 |
| ref.advantages_played | 0.33 | 0.17 | -0.17 |
| ref.blue_cards | 0 | 0 | +0.00 |
| ref.fouls | 1.33 | 0.67 | -0.67 |
| ref.fouls.challenge_per_10min | 1.17 | 0.33 | -0.83 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.holding_pushing_per_10min | 0 | 0 | +0.00 |
| ref.fouls.impeding_per_10min | 0.17 | 0.33 | +0.17 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 1.33 | 0.67 | -0.67 |
| ref.fouls_per_yellow | 3 | 2 | -1.00 |
| ref.keeper_8s | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0 | 0 | +0.00 |
| ref.penalties_conceded | 0 | 0 | +0.00 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0.17 | 0.17 | +0.00 |
| ref.yellow_cards_per_10min | 0.17 | 0.17 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 18.20 | 18.47 | +0.26 |
| shape.attacking.anchor_dist_m.forward | 20.79 | 24.15 | +3.36 |
| shape.attacking.anchor_dist_m.goalkeeper | 2.25 | 2.25 | +0.00 |
| shape.attacking.anchor_dist_m.midfielder | 15.09 | 16.46 | +1.37 |
| shape.attacking.anchor_dist_shape_m.defender | 15.01 | 14.08 | -0.94 |
| shape.attacking.anchor_dist_shape_m.forward | 16.51 | 18.94 | +2.43 |
| shape.attacking.anchor_dist_shape_m.midfielder | 9.73 | 10.06 | +0.33 |
| shape.attacking.bbox_area_m2 | 1901.3 | 1822.6 | -78.75 |
| shape.attacking.bbox_depth_m | 40.90 | 39.71 | -1.18 |
| shape.attacking.bbox_width_m | 45.29 | 44.65 | -0.64 |
| shape.attacking.length_m | 40.90 | 39.71 | -1.18 |
| shape.attacking.nearest_mate_mean_m | 12.12 | 11.87 | -0.25 |
| shape.attacking.nearest_mate_p10_m | 6.44 | 5.97 | -0.47 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 19.23 | 18.87 | -0.36 |
| shape.attacking.width_m | 45.29 | 44.65 | -0.64 |
| shape.defending.anchor_dist_m.defender | 17.35 | 16.94 | -0.41 |
| shape.defending.anchor_dist_m.forward | 24.95 | 27.36 | +2.41 |
| shape.defending.anchor_dist_m.goalkeeper | 2.52 | 2.47 | -0.05 |
| shape.defending.anchor_dist_m.midfielder | 15.72 | 17.04 | +1.31 |
| shape.defending.anchor_dist_shape_m.defender | 15.89 | 15.21 | -0.68 |
| shape.defending.anchor_dist_shape_m.forward | 19.27 | 20.02 | +0.75 |
| shape.defending.anchor_dist_shape_m.midfielder | 9.77 | 9.98 | +0.21 |
| shape.defending.bbox_area_m2 | 1358.5 | 1416.3 | +57.79 |
| shape.defending.bbox_depth_m | 35.36 | 35.90 | +0.54 |
| shape.defending.bbox_width_m | 36.84 | 37.78 | +0.94 |
| shape.defending.length_m | 35.36 | 35.90 | +0.54 |
| shape.defending.line_x_std_m | 4.76 | 5.09 | +0.33 |
| shape.defending.line_x_variance_m2 | 45.33 | 47.24 | +1.92 |
| shape.defending.nearest_mate_mean_m | 10.08 | 10.43 | +0.35 |
| shape.defending.nearest_mate_p10_m | 5.34 | 5.54 | +0.20 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 75.29 | 71.02 | -4.26 |
| shape.defending.stretch_m | 16.15 | 16.37 | +0.23 |
| shape.defending.swarm2_pct | 0.14 | 1.27 | +1.13 |
| shape.defending.swarm3_pct | 0 | 0 | +0.00 |
| shape.defending.width_m | 36.84 | 37.78 | +0.94 |
| shot.count | 5.50 | 5.33 | -0.17 |
| shot.goals_per_shot | 0.17 | 0.16 | -0.00 |
| shot.mean_distance_m | 12.45 | 14.89 | +2.44 |
| shot.outside_box_pct | 2.56 | 12.63 | +10.06 |
| shot.penalties | 0 | 0 | +0.00 |
| shot.per_10min | 5.50 | 5.33 | -0.17 |
| shot.sot_pct | 52.14 | 38.19 | -13.95 |
| shot.xg | 0.91 | 0.77 | -0.14 |
| shot.xg_per_10min | 0.91 | 0.77 | -0.14 |
| shot.xg_per_shot | 0.17 | 0.13 | -0.03 |
| support.carrier_pct_of_open_play | 14.28 | 17.23 | +2.95 |
| support.cluster_pct | 5.46 | 5.16 | -0.30 |
| support.depth_m | 38.77 | 38.26 | -0.51 |
| support.forward_options_mean | 0.60 | 0.55 | -0.06 |
| support.nearest_option_dist_m | 13.01 | 13.12 | +0.10 |
| support.open_options_mean | 3.38 | 3.47 | +0.09 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 65.28 | 66.03 | +0.75 |
| support.passes_completed_tracked | 103.3 | 128.7 | +25.33 |
| support.release_pass_completed_pct | 41.67 | 38.89 | -2.78 |
| support.releases_per_10min | 3.50 | 3.83 | +0.33 |
| support.run_abandon_per_10min | 0 | 0 | +0.00 |
| support.runs_in_behind_per_10min | 1.00 | 0.50 | -0.50 |
| support.ticks_with_le1_option_pct | 25.31 | 24.66 | -0.65 |
| support.width_m | 43.58 | 44.16 | +0.58 |
| trans.count_per_10min | 23.99 | 28.83 | +4.84 |
| trans.counterpress_pct | 61.78 | 62.94 | +1.16 |
| trans.forward_recovery_speed_mps_0_5s | 7.10 | 7.14 | +0.04 |
| trans.forward_sprint_share_0_5s | 66.27 | 67.35 | +1.08 |
| trans.forward_sprint_share_0_5s_7mps | 59.51 | 60.17 | +0.66 |
| trans.forwards_staying_high_mean | 1.73 | 1.34 | -0.40 |
| trans.in_shape_at_turnover_pct | 63.62 | 55.12 | -8.50 |
| trans.mid_recovery_speed_mps_0_5s | 6.54 | 6.56 | +0.02 |
| trans.mid_sprint_share_0_5s | 60.04 | 60.63 | +0.59 |
| trans.mid_sprint_share_0_5s_7mps | 50.63 | 50.91 | +0.28 |
| trans.outfield_stamina_end_permille | 926.4 | 899.9 | -26.50 |
| trans.pct_outfield_behind_ball_at_3s | 77.46 | 75.24 | -2.22 |
| trans.pct_outfield_behind_ball_at_6s | 69.25 | 79.38 | +10.14 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 13.73 | 11.80 | -1.93 |
| trans.time_to_shape_s | 0.78 | 1.01 | +0.23 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 23.58 | 19.03 | -4.55 |
| trans.time_to_shape_static_s | 0.57 | 0.90 | +0.32 |

Final hashes identical to baseline: false

## 11v11 legendary vs world_class (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 25.17 | 24.17 | -1.00 |
| aerial.headers_clear | 0.17 | 0.50 | +0.33 |
| aerial.headers_pass | 23.67 | 22.50 | -1.17 |
| aerial.headers_shot | 1.33 | 1.17 | -0.17 |
| aerial.jumps_gk | 3.17 | 2 | -1.17 |
| aerial.jumps_outfield | 58.33 | 59 | +0.67 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.07 | 0 | -0.07 |
| collision.any.depth_mean_m | 0.04 | 0 | -0.04 |
| collision.any.events_per_min | 0.07 | 0 | -0.07 |
| collision.any.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.any.stuck_pairs | 0 | 0 | +0.00 |
| collision.any.ticks_gt1cm_per_min | 0.10 | 0 | -0.10 |
| collision.any.ticks_per_min | 0.10 | 0 | -0.10 |
| collision.correction_vel_corrected_p50_mps | 0.31 | 0.34 | +0.02 |
| collision.correction_vel_corrected_p99_mps | 12.41 | 12.76 | +0.36 |
| collision.correction_vel_corrected_pct | 0.06 | 0.06 | -0.00 |
| collision.correction_vel_max_mps | 13.41 | 13.51 | +0.10 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.03 | 0.03 | +0.00 |
| collision.opponent.depth_max_m | 0 | 0 | +0.00 |
| collision.opponent.depth_mean_m | 0 | 0 | +0.00 |
| collision.opponent.events_per_min | 0 | 0 | +0.00 |
| collision.opponent.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.opponent.stuck_pairs | 0 | 0 | +0.00 |
| collision.opponent.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.opponent.ticks_per_min | 0 | 0 | +0.00 |
| collision.teammate.depth_max_m | 0.04 | 0 | -0.04 |
| collision.teammate.depth_mean_m | 0.02 | 0 | -0.02 |
| collision.teammate.events_per_min | 0.03 | 0 | -0.03 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0.05 | 0 | -0.05 |
| collision.teammate.ticks_per_min | 0.05 | 0 | -0.05 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 0 | 0 | +0.00 |
| collisions.depth.max_cm | 7.33 | 0 | -7.33 |
| collisions.depth.mean_cm | 11.19 | n/a | n/a |
| collisions.depth.restart_onset_episodes_per_10min | 0.67 | 0 | -0.67 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0.33 | 0 | -0.33 |
| collisions.depth.ticks_gt5cm_per_10min | 0.67 | 0 | -0.67 |
| contact.carrier_episodes_per_10min | 11.49 | 18.16 | +6.67 |
| contact.controlled_player_episodes_per_10min | 93.96 | 106.1 | +12.18 |
| contact.episodes_per_10min | 132.6 | 149.0 | +16.35 |
| contact.initiated_per_10min | 66.30 | 74.48 | +8.18 |
| contact.off_ball_episodes_per_10min | 109.6 | 112.6 | +3.02 |
| coord.cruise_over72_pct | 44.99 | 44.67 | -0.32 |
| coord.dual_chaser_pct_of_loose | 14.81 | 16.26 | +1.46 |
| coord.dual_chaser_ticks_per_min | 351.8 | 402.7 | +50.90 |
| coord.engagers3_pct_of_carrier_ticks | 0 | 0.29 | +0.29 |
| coord.engagers3_ticks_per_min | 0 | 1.68 | +1.68 |
| coord.mark_steal_per_defender_min | 0.09 | 0.15 | +0.06 |
| coord.max_simultaneous_chasers | 4 | 4.33 | +0.33 |
| def.interception_events_per_10min | 25.32 | 26.49 | +1.17 |
| def.interceptions_per_10min | 33.82 | 34.49 | +0.68 |
| def.tackle_attempts_per_10min | 16.33 | 23.99 | +7.67 |
| def.tackle_success_pct | 68.77 | 63.48 | -5.29 |
| def.tackles_won_per_10min | 11.33 | 15.66 | +4.33 |
| gk.catch_share_pct | 61.11 | 72.22 | +11.11 |
| gk.catches | 1.17 | 1 | -0.17 |
| gk.claims_non_save | 0.17 | 0.17 | +0.00 |
| gk.dive.count | 2.83 | 2.33 | -0.50 |
| gk.dive.down_max_ticks | 43.50 | 40.33 | -3.17 |
| gk.dive.down_mean_ticks | 29.65 | 29.31 | -0.35 |
| gk.dive.duration_max_ticks | 66.17 | 57.17 | -9.00 |
| gk.dive.duration_mean_ticks | 45.09 | 42.83 | -2.26 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0.33 | 0.17 | -0.17 |
| gk.dive.in_goal_scored_pct | 15 | 25 | +10.00 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 32.16 | 27.66 | -4.50 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 36.00 | 27.99 | -8.00 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 1.50 | 2.17 | +0.67 |
| gk.dive.live_ball_down_ticks | 37.50 | 30.17 | -7.33 |
| gk.dive.live_ball_down_ticks_per_10min | 37.50 | 30.16 | -7.34 |
| gk.dive.per_10min | 2.83 | 2.33 | -0.50 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 90.80 | 86.67 | -4.13 |
| gk.excursion_mean_s | 0.86 | 0.84 | -0.02 |
| gk.excursions_gt1s_per_10min | 1.83 | 0.67 | -1.17 |
| gk.gathers | 1.33 | 1.17 | -0.17 |
| gk.goals_conceded | 1.50 | 1 | -0.50 |
| gk.goals_conceded_gk_gt3m_off_line | 1 | 0.50 | -0.50 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.71 | 1.55 | -0.15 |
| gk.hands.hold_mean_s | 1.86 | 1.55 | -0.31 |
| gk.hands.holds | 1.17 | 1.17 | -0.00 |
| gk.line_dist_at_conceded_shot_mean_m | 3.25 | 2.71 | -0.54 |
| gk.line_dist_max_m | 7.43 | 7.29 | -0.15 |
| gk.line_dist_mean_m | 4.59 | 4.60 | +0.01 |
| gk.parries | 0.67 | 0.50 | -0.17 |
| gk.parry_central_rest_pct | 0 | 0 | +0.00 |
| gk.pct_outside_6yd | 0.81 | 0.40 | -0.41 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0 | 0.17 | +0.17 |
| gk.rush_count | 4.50 | 3 | -1.50 |
| gk.rush_per_10min | 4.50 | 3.00 | -1.50 |
| gk.saves | 1.83 | 1.50 | -0.33 |
| gk.tips_over | 0 | 0 | +0.00 |
| match.fouls | 1.50 | 1.17 | -0.33 |
| match.goals | 1.50 | 1 | -0.50 |
| match.offsides | 0 | 0.17 | +0.17 |
| match.passes_completed_pct | 79.61 | 80.48 | +0.86 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 4.67 | 3.83 | -0.83 |
| match.shots_on_target | 2.50 | 2.17 | -0.33 |
| move.accel_from_pos_mean_mps2 | 11.22 | 11.67 | +0.45 |
| move.accel_gt10_pct | 42.08 | 43.95 | +1.86 |
| move.accel_mean_mps2 | 11.19 | 11.64 | +0.45 |
| move.class_time_pct.0 | 6.35 | 6.43 | +0.08 |
| move.class_time_pct.1 | 2.74 | 3.24 | +0.49 |
| move.class_time_pct.2 | 70.14 | 69.41 | -0.73 |
| move.class_time_pct.3 | 20.77 | 20.92 | +0.15 |
| move.dspeed_max_mps_per_tick | 6.54 | 6.51 | -0.02 |
| move.heading_change_p95_deg_per_tick_gt3mps | 4.08 | 4.18 | +0.10 |
| move.heading_change_pct.0_10 | 98.63 | 98.54 | -0.09 |
| move.heading_change_pct.10_45 | 1.37 | 1.46 | +0.09 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | +0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 6.61 | 7.39 | +0.77 |
| move.lateral_accel_mean_mps2 | 7.07 | 7.41 | +0.34 |
| move.reversals_per_player_min | 0.00 | 0.01 | +0.00 |
| move.side_flips_by_class.0_per_player_min | 94.52 | 101.7 | +7.19 |
| move.side_flips_by_class.0_share_pct | 35.03 | 34.20 | -0.83 |
| move.side_flips_by_class.1_per_player_min | 35.82 | 41.43 | +5.61 |
| move.side_flips_by_class.1_share_pct | 5.73 | 6.98 | +1.26 |
| move.side_flips_by_class.2_per_player_min | 11.26 | 12.32 | +1.06 |
| move.side_flips_by_class.2_share_pct | 46.07 | 44.66 | -1.41 |
| move.side_flips_by_class.3_per_player_min | 10.88 | 12.96 | +2.08 |
| move.side_flips_by_class.3_share_pct | 13.17 | 14.16 | +0.98 |
| move.side_flips_cause.desired_per_player_min | 6.36 | 6.91 | +0.55 |
| move.side_flips_cause.filter_per_player_min | 9.31 | 10.43 | +1.12 |
| move.side_flips_cause.limiter_per_player_min | 0.80 | 0.86 | +0.05 |
| move.side_flips_cause.sampler_per_player_min | 0.67 | 0.93 | +0.27 |
| move.side_flips_per_player_min | 17.14 | 19.13 | +1.99 |
| move.side_flips_schmitt_per_player_min | 36.93 | 39.34 | +2.41 |
| move.side_flips_speed_ge3_per_player_min | 18.50 | 20.83 | +2.33 |
| move.side_flips_speed_lt3_per_player_min | 11.58 | 12.29 | +0.71 |
| move.speed_oscillation_pct | 3.61 | 3.66 | +0.05 |
| move.turn_rate_mean_deg_per_s | 85.83 | 90.22 | +4.39 |
| pass.attempts_per_10min | 166.1 | 181.9 | +15.86 |
| pass.clearances_per_10min | 5.00 | 4.16 | -0.83 |
| pass.completion.ground_pct | 88.09 | 91.19 | +3.10 |
| pass.completion.lofted_pct | 31.76 | 35.01 | +3.24 |
| pass.completion.switch_pct | 50 | 44.44 | -5.56 |
| pass.completion.through_pct | 91.14 | 91.81 | +0.67 |
| pass.completion_pct | 75.37 | 77.57 | +2.20 |
| pass.forward_share_pct | 61.11 | 60.09 | -1.02 |
| pass.ground_share_pct | 43.50 | 41.51 | -1.98 |
| pass.intercepted_pct | 20.59 | 18.94 | -1.66 |
| pass.lofted_share_pct | 24.34 | 24.73 | +0.39 |
| pass.mean_length_m | 16.24 | 15.70 | -0.54 |
| pass.restart_passes_per_10min | 7.33 | 6.66 | -0.67 |
| pass.switch_share_pct | 0.42 | 0.83 | +0.41 |
| pass.through_share_pct | 32.16 | 33.76 | +1.60 |
| press.closing_down_mean_s | 0.32 | 0.29 | -0.03 |
| press.closing_down_median_s | 0.04 | 0.03 | -0.01 |
| press.closing_down_unpressed_pct | 59.85 | 55.98 | -3.87 |
| press.pressure_share_pct | 21.13 | 25.65 | +4.52 |
| press.receptions_per_10min | 181.4 | 198.9 | +17.53 |
| punish.goal_pct_of_high_turnovers | 12.06 | 11.67 | -0.39 |
| punish.goals_within_10s_per_10min | 1.17 | 0.67 | -0.50 |
| punish.high_turnovers_won_per_10min | 10.99 | 10.66 | -0.33 |
| punish.shot_pct_of_high_turnovers | 21.22 | 22.71 | +1.50 |
| punish.shots_within_10s_per_10min | 2.17 | 2.00 | -0.17 |
| ref.advantages_played | 1.50 | 0.83 | -0.67 |
| ref.blue_cards | 0 | 0 | +0.00 |
| ref.fouls | 1.50 | 1.17 | -0.33 |
| ref.fouls.challenge_per_10min | 0.83 | 0.83 | +0.00 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.holding_pushing_per_10min | 0 | 0 | +0.00 |
| ref.fouls.impeding_per_10min | 0.67 | 0.33 | -0.33 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 1.50 | 1.17 | -0.33 |
| ref.fouls_per_yellow | 1.50 | 2.50 | +1.00 |
| ref.keeper_8s | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0.17 | 0 | -0.17 |
| ref.penalties_conceded | 0.17 | 0 | -0.17 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0.33 | 0.33 | +0.00 |
| ref.yellow_cards_per_10min | 0.33 | 0.33 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 17.53 | 18.82 | +1.29 |
| shape.attacking.anchor_dist_m.forward | 24.11 | 21.63 | -2.48 |
| shape.attacking.anchor_dist_m.goalkeeper | 2.25 | 2.24 | -0.01 |
| shape.attacking.anchor_dist_m.midfielder | 16.02 | 15.21 | -0.82 |
| shape.attacking.anchor_dist_shape_m.defender | 13.59 | 15.63 | +2.04 |
| shape.attacking.anchor_dist_shape_m.forward | 19.50 | 17.04 | -2.47 |
| shape.attacking.anchor_dist_shape_m.midfielder | 10.09 | 9.84 | -0.25 |
| shape.attacking.bbox_area_m2 | 1785.1 | 1800.8 | +15.68 |
| shape.attacking.bbox_depth_m | 39.39 | 39.45 | +0.06 |
| shape.attacking.bbox_width_m | 44.10 | 44.47 | +0.37 |
| shape.attacking.length_m | 39.39 | 39.45 | +0.06 |
| shape.attacking.nearest_mate_mean_m | 11.78 | 11.78 | +0.00 |
| shape.attacking.nearest_mate_p10_m | 5.96 | 5.76 | -0.20 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 18.76 | 18.73 | -0.03 |
| shape.attacking.width_m | 44.10 | 44.47 | +0.37 |
| shape.defending.anchor_dist_m.defender | 16.45 | 17.68 | +1.22 |
| shape.defending.anchor_dist_m.forward | 26.95 | 23.78 | -3.17 |
| shape.defending.anchor_dist_m.goalkeeper | 2.50 | 2.52 | +0.01 |
| shape.defending.anchor_dist_m.midfielder | 16.23 | 15.53 | -0.70 |
| shape.defending.anchor_dist_shape_m.defender | 14.97 | 16.23 | +1.26 |
| shape.defending.anchor_dist_shape_m.forward | 20.25 | 17.94 | -2.31 |
| shape.defending.anchor_dist_shape_m.midfielder | 9.90 | 9.75 | -0.15 |
| shape.defending.bbox_area_m2 | 1409.5 | 1394.6 | -14.97 |
| shape.defending.bbox_depth_m | 35.83 | 35.59 | -0.24 |
| shape.defending.bbox_width_m | 37.74 | 37.61 | -0.13 |
| shape.defending.length_m | 35.83 | 35.59 | -0.24 |
| shape.defending.line_x_std_m | 5.00 | 5.20 | +0.21 |
| shape.defending.line_x_variance_m2 | 45.80 | 48.94 | +3.14 |
| shape.defending.nearest_mate_mean_m | 10.49 | 10.31 | -0.18 |
| shape.defending.nearest_mate_p10_m | 5.82 | 5.57 | -0.25 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 71.45 | 72.51 | +1.05 |
| shape.defending.stretch_m | 16.41 | 16.30 | -0.10 |
| shape.defending.swarm2_pct | 0.16 | 2.48 | +2.32 |
| shape.defending.swarm3_pct | 0 | 0.14 | +0.14 |
| shape.defending.width_m | 37.74 | 37.61 | -0.13 |
| shot.count | 4.67 | 3.83 | -0.83 |
| shot.goals_per_shot | 0.30 | 0.26 | -0.03 |
| shot.mean_distance_m | 11.53 | 12.05 | +0.52 |
| shot.outside_box_pct | 3.33 | 4.17 | +0.83 |
| shot.penalties | 0.17 | 0 | -0.17 |
| shot.per_10min | 4.66 | 3.83 | -0.83 |
| shot.sot_pct | 51.07 | 55.56 | +4.48 |
| shot.xg | 0.95 | 0.72 | -0.23 |
| shot.xg_per_10min | 0.95 | 0.72 | -0.23 |
| shot.xg_per_shot | 0.21 | 0.18 | -0.02 |
| support.carrier_pct_of_open_play | 16.62 | 15.29 | -1.33 |
| support.cluster_pct | 5.41 | 5.31 | -0.09 |
| support.depth_m | 38.37 | 38.31 | -0.06 |
| support.forward_options_mean | 0.58 | 0.55 | -0.03 |
| support.nearest_option_dist_m | 13.42 | 12.76 | -0.65 |
| support.open_options_mean | 3.52 | 3.38 | -0.14 |
| support.open_options_p10 | 0.17 | 0 | -0.17 |
| support.pass_target_open_pct | 73.98 | 70.24 | -3.74 |
| support.passes_completed_tracked | 126.7 | 141.5 | +14.83 |
| support.release_pass_completed_pct | 63.89 | 32.74 | -31.15 |
| support.releases_per_10min | 3.33 | 5.17 | +1.83 |
| support.run_abandon_per_10min | 0 | 0 | +0.00 |
| support.runs_in_behind_per_10min | 1.17 | 0.83 | -0.33 |
| support.ticks_with_le1_option_pct | 19.37 | 25.66 | +6.30 |
| support.width_m | 43.79 | 43.41 | -0.38 |
| trans.count_per_10min | 27.49 | 30.66 | +3.17 |
| trans.counterpress_pct | 58.13 | 57.74 | -0.39 |
| trans.forward_recovery_speed_mps_0_5s | 7.15 | 7.09 | -0.06 |
| trans.forward_sprint_share_0_5s | 66.92 | 66.74 | -0.18 |
| trans.forward_sprint_share_0_5s_7mps | 60.24 | 59.18 | -1.06 |
| trans.forwards_staying_high_mean | 1.49 | 1.47 | -0.02 |
| trans.in_shape_at_turnover_pct | 55.96 | 62.13 | +6.16 |
| trans.mid_recovery_speed_mps_0_5s | 6.68 | 6.53 | -0.14 |
| trans.mid_sprint_share_0_5s | 62.13 | 60.56 | -1.57 |
| trans.mid_sprint_share_0_5s_7mps | 53.28 | 51.27 | -2.01 |
| trans.outfield_stamina_end_permille | 893.1 | 890.3 | -2.87 |
| trans.pct_outfield_behind_ball_at_3s | 72.75 | 75.93 | +3.19 |
| trans.pct_outfield_behind_ball_at_6s | 77.39 | 77.94 | +0.55 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 12.29 | 13.62 | +1.33 |
| trans.time_to_shape_s | 0.94 | 0.75 | -0.19 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 24.39 | 18.23 | -6.16 |
| trans.time_to_shape_static_s | 0.71 | 0.53 | -0.19 |

Final hashes identical to baseline: false

## 11v11 world_class vs legendary (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 25.17 | 20.83 | -4.33 |
| aerial.headers_clear | 0.67 | 0.50 | -0.17 |
| aerial.headers_pass | 22.17 | 19.17 | -3.00 |
| aerial.headers_shot | 2.33 | 1.17 | -1.17 |
| aerial.jumps_gk | 3.33 | 1.33 | -2.00 |
| aerial.jumps_outfield | 60.50 | 47.83 | -12.67 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.00 | 0 | -0.00 |
| collision.any.depth_mean_m | 0.00 | 0 | -0.00 |
| collision.any.events_per_min | 0.03 | 0 | -0.03 |
| collision.any.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.any.stuck_pairs | 0 | 0 | +0.00 |
| collision.any.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.any.ticks_per_min | 0.03 | 0 | -0.03 |
| collision.correction_vel_corrected_p50_mps | 0.36 | 0.32 | -0.05 |
| collision.correction_vel_corrected_p99_mps | 12.27 | 12.22 | -0.05 |
| collision.correction_vel_corrected_pct | 0.06 | 0.06 | +0.00 |
| collision.correction_vel_max_mps | 13.34 | 13.66 | +0.33 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.03 | 0.03 | -0.00 |
| collision.opponent.depth_max_m | 0 | 0 | +0.00 |
| collision.opponent.depth_mean_m | 0 | 0 | +0.00 |
| collision.opponent.events_per_min | 0 | 0 | +0.00 |
| collision.opponent.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.opponent.stuck_pairs | 0 | 0 | +0.00 |
| collision.opponent.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.opponent.ticks_per_min | 0 | 0 | +0.00 |
| collision.teammate.depth_max_m | 0.00 | 0 | -0.00 |
| collision.teammate.depth_mean_m | 0.00 | 0 | -0.00 |
| collision.teammate.events_per_min | 0.02 | 0 | -0.02 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.teammate.ticks_per_min | 0.02 | 0 | -0.02 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 0 | 0 | +0.00 |
| collisions.depth.max_cm | 0.07 | 0 | -0.07 |
| collisions.depth.mean_cm | 0.21 | n/a | n/a |
| collisions.depth.onset_closing_speed_mean_mps | 9.96 | n/a | n/a |
| collisions.depth.onset_closing_speed_shallow_mean_mps | 9.96 | n/a | n/a |
| collisions.depth.restart_onset_episodes_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| contact.carrier_episodes_per_10min | 10.83 | 18.50 | +7.67 |
| contact.controlled_player_episodes_per_10min | 97.96 | 98.67 | +0.71 |
| contact.episodes_per_10min | 133.9 | 141.7 | +7.73 |
| contact.initiated_per_10min | 66.97 | 70.83 | +3.86 |
| contact.off_ball_episodes_per_10min | 112.3 | 104.7 | -7.62 |
| coord.cruise_over72_pct | 42.62 | 38.89 | -3.73 |
| coord.dual_chaser_pct_of_loose | 14.06 | 14.23 | +0.17 |
| coord.dual_chaser_ticks_per_min | 336.0 | 360.1 | +24.15 |
| coord.engagers3_pct_of_carrier_ticks | 0 | 0.89 | +0.89 |
| coord.engagers3_ticks_per_min | 0 | 4.72 | +4.72 |
| coord.mark_steal_per_defender_min | 0.18 | 0.14 | -0.04 |
| coord.max_simultaneous_chasers | 4.33 | 3.83 | -0.50 |
| def.interception_events_per_10min | 22.49 | 19.67 | -2.82 |
| def.interceptions_per_10min | 28.65 | 26.83 | -1.82 |
| def.tackle_attempts_per_10min | 16.83 | 25.83 | +9.01 |
| def.tackle_success_pct | 64.01 | 67.56 | +3.54 |
| def.tackles_won_per_10min | 10.83 | 17.67 | +6.84 |
| gk.catch_share_pct | 61.67 | 58.33 | -3.33 |
| gk.catches | 2 | 0.50 | -1.50 |
| gk.claims_non_save | 0.50 | 0 | -0.50 |
| gk.dive.count | 4.50 | 1.50 | -3.00 |
| gk.dive.down_max_ticks | 41.67 | 31.17 | -10.50 |
| gk.dive.down_mean_ticks | 18.47 | 29.29 | +10.82 |
| gk.dive.duration_max_ticks | 73.17 | 53.83 | -19.33 |
| gk.dive.duration_mean_ticks | 34.98 | 48.58 | +13.61 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0.50 | 0.17 | -0.33 |
| gk.dive.in_goal_scored_pct | 6.94 | 16.67 | +9.72 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 41.48 | 20.33 | -21.15 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 46.32 | 20.50 | -25.82 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 10.83 | 0.17 | -10.66 |
| gk.dive.live_ball_down_ticks | 57.17 | 20.67 | -36.50 |
| gk.dive.live_ball_down_ticks_per_10min | 57.14 | 20.67 | -36.48 |
| gk.dive.per_10min | 4.50 | 1.50 | -3.00 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 65.18 | 94.58 | +29.41 |
| gk.excursion_mean_s | 1.38 | 0.77 | -0.61 |
| gk.excursions_gt1s_per_10min | 2.67 | 0.67 | -2.00 |
| gk.gathers | 2.50 | 0.50 | -2.00 |
| gk.goals_conceded | 1.17 | 0.67 | -0.50 |
| gk.goals_conceded_gk_gt3m_off_line | 0.33 | 0.50 | +0.17 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.76 | 1.10 | -0.66 |
| gk.hands.hold_mean_s | 1.62 | 2.29 | +0.66 |
| gk.hands.holds | 2.33 | 0.50 | -1.83 |
| gk.line_dist_at_conceded_shot_mean_m | 1.70 | 2.35 | +0.65 |
| gk.line_dist_max_m | 8.22 | 6.78 | -1.45 |
| gk.line_dist_mean_m | 4.55 | 4.60 | +0.05 |
| gk.parries | 1.33 | 0.33 | -1.00 |
| gk.parry_central_rest_pct | 0 | 0 | +0.00 |
| gk.pct_outside_6yd | 0.86 | 0.35 | -0.51 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0.17 | 0 | -0.17 |
| gk.rush_count | 3.83 | 2.17 | -1.67 |
| gk.rush_per_10min | 3.83 | 2.17 | -1.67 |
| gk.saves | 3.50 | 0.83 | -2.67 |
| gk.tips_over | 0.17 | 0 | -0.17 |
| match.fouls | 2 | 1.33 | -0.67 |
| match.goals | 1.17 | 0.67 | -0.50 |
| match.offsides | 0.17 | 0 | -0.17 |
| match.passes_completed_pct | 81.93 | 81.69 | -0.24 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 6.50 | 2.50 | -4.00 |
| match.shots_on_target | 3.50 | 1.33 | -2.17 |
| move.accel_from_pos_mean_mps2 | 11.45 | 10.75 | -0.70 |
| move.accel_gt10_pct | 43.08 | 40.29 | -2.79 |
| move.accel_mean_mps2 | 11.42 | 10.71 | -0.72 |
| move.class_time_pct.0 | 6.33 | 6.74 | +0.41 |
| move.class_time_pct.1 | 2.81 | 2.93 | +0.11 |
| move.class_time_pct.2 | 69.24 | 65.02 | -4.22 |
| move.class_time_pct.3 | 21.61 | 25.32 | +3.70 |
| move.dspeed_max_mps_per_tick | 6.48 | 6.92 | +0.44 |
| move.heading_change_p95_deg_per_tick_gt3mps | 4.12 | 4.19 | +0.07 |
| move.heading_change_pct.0_10 | 98.56 | 98.60 | +0.04 |
| move.heading_change_pct.10_45 | 1.43 | 1.39 | -0.04 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | +0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 6.82 | 6.65 | -0.18 |
| move.lateral_accel_mean_mps2 | 7.18 | 7.57 | +0.39 |
| move.reversals_per_player_min | 0.00 | 0.02 | +0.01 |
| move.side_flips_by_class.0_per_player_min | 99.73 | 85.98 | -13.75 |
| move.side_flips_by_class.0_share_pct | 35.32 | 33.84 | -1.48 |
| move.side_flips_by_class.1_per_player_min | 33.47 | 42.75 | +9.28 |
| move.side_flips_by_class.1_share_pct | 5.27 | 7.44 | +2.17 |
| move.side_flips_by_class.2_per_player_min | 11.65 | 11.50 | -0.15 |
| move.side_flips_by_class.2_share_pct | 45.17 | 44.86 | -0.31 |
| move.side_flips_by_class.3_per_player_min | 11.77 | 9.93 | -1.84 |
| move.side_flips_by_class.3_share_pct | 14.25 | 13.86 | -0.38 |
| move.side_flips_cause.desired_per_player_min | 6.50 | 6.08 | -0.42 |
| move.side_flips_cause.filter_per_player_min | 9.88 | 9.16 | -0.72 |
| move.side_flips_cause.limiter_per_player_min | 0.75 | 0.73 | -0.02 |
| move.side_flips_cause.sampler_per_player_min | 0.74 | 0.81 | +0.07 |
| move.side_flips_per_player_min | 17.86 | 16.77 | -1.09 |
| move.side_flips_schmitt_per_player_min | 37.72 | 34.42 | -3.29 |
| move.side_flips_speed_ge3_per_player_min | 19.64 | 20.47 | +0.83 |
| move.side_flips_speed_lt3_per_player_min | 11.22 | 9.47 | -1.75 |
| move.speed_oscillation_pct | 3.63 | 4.11 | +0.48 |
| move.turn_rate_mean_deg_per_s | 88.74 | 90.93 | +2.20 |
| pass.attempts_per_10min | 171.1 | 163 | -8.09 |
| pass.clearances_per_10min | 5.00 | 2 | -3.00 |
| pass.completion.ground_pct | 91.85 | 91.21 | -0.63 |
| pass.completion.lofted_pct | 37.39 | 28.78 | -8.61 |
| pass.completion.switch_pct | 50 | 16.67 | -33.33 |
| pass.completion.through_pct | 92.54 | 94.61 | +2.06 |
| pass.completion_pct | 79.01 | 78.30 | -0.72 |
| pass.forward_share_pct | 63.24 | 60.84 | -2.40 |
| pass.ground_share_pct | 43.60 | 41.33 | -2.27 |
| pass.intercepted_pct | 16.89 | 16.60 | -0.29 |
| pass.lofted_share_pct | 24.16 | 22.71 | -1.45 |
| pass.mean_length_m | 16.04 | 15.73 | -0.31 |
| pass.restart_passes_per_10min | 8.33 | 6.50 | -1.83 |
| pass.switch_share_pct | 0.20 | 0.50 | +0.30 |
| pass.through_share_pct | 32.25 | 35.96 | +3.72 |
| press.closing_down_mean_s | 0.38 | 0.26 | -0.12 |
| press.closing_down_median_s | 0.03 | 0.01 | -0.01 |
| press.closing_down_unpressed_pct | 61.98 | 54.76 | -7.21 |
| press.pressure_share_pct | 23.41 | 28.03 | +4.62 |
| press.receptions_per_10min | 184.6 | 178.8 | -5.75 |
| punish.goal_pct_of_high_turnovers | 3.33 | 5.04 | +1.71 |
| punish.goals_within_10s_per_10min | 0.33 | 0.33 | +0.00 |
| punish.high_turnovers_won_per_10min | 10.16 | 10.17 | +0.00 |
| punish.shot_pct_of_high_turnovers | 24.90 | 11.99 | -12.91 |
| punish.shots_within_10s_per_10min | 2.67 | 0.83 | -1.83 |
| ref.advantages_played | 1 | 1.17 | +0.17 |
| ref.blue_cards | 0 | 0 | +0.00 |
| ref.fouls | 2 | 1.33 | -0.67 |
| ref.fouls.challenge_per_10min | 1.17 | 0.67 | -0.50 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.holding_pushing_per_10min | 0 | 0 | +0.00 |
| ref.fouls.impeding_per_10min | 0.83 | 0.67 | -0.17 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 2.00 | 1.33 | -0.67 |
| ref.fouls_per_yellow | 2.75 | 1.42 | -1.33 |
| ref.keeper_8s | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0.17 | 0 | -0.17 |
| ref.penalties_conceded | 0.17 | 0 | -0.17 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0.50 | 0.83 | +0.33 |
| ref.yellow_cards_per_10min | 0.50 | 0.83 | +0.33 |
| shape.attacking.anchor_dist_m.defender | 19.86 | 19.16 | -0.71 |
| shape.attacking.anchor_dist_m.forward | 21.48 | 22.16 | +0.68 |
| shape.attacking.anchor_dist_m.goalkeeper | 2.24 | 2.24 | +0.00 |
| shape.attacking.anchor_dist_m.midfielder | 16.53 | 16.63 | +0.10 |
| shape.attacking.anchor_dist_shape_m.defender | 15.65 | 14.14 | -1.51 |
| shape.attacking.anchor_dist_shape_m.forward | 16.32 | 17.48 | +1.17 |
| shape.attacking.anchor_dist_shape_m.midfielder | 10.15 | 11.52 | +1.36 |
| shape.attacking.bbox_area_m2 | 1892.7 | 1845.4 | -47.35 |
| shape.attacking.bbox_depth_m | 40.91 | 40.32 | -0.59 |
| shape.attacking.bbox_width_m | 44.96 | 44.71 | -0.25 |
| shape.attacking.length_m | 40.91 | 40.32 | -0.59 |
| shape.attacking.nearest_mate_mean_m | 12.13 | 12.00 | -0.13 |
| shape.attacking.nearest_mate_p10_m | 5.96 | 6.08 | +0.12 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 19.20 | 19.23 | +0.03 |
| shape.attacking.width_m | 44.96 | 44.71 | -0.25 |
| shape.defending.anchor_dist_m.defender | 17.74 | 16.87 | -0.87 |
| shape.defending.anchor_dist_m.forward | 25.19 | 27.33 | +2.14 |
| shape.defending.anchor_dist_m.goalkeeper | 2.50 | 2.57 | +0.07 |
| shape.defending.anchor_dist_m.midfielder | 16.44 | 16.92 | +0.48 |
| shape.defending.anchor_dist_shape_m.defender | 16.23 | 15.99 | -0.24 |
| shape.defending.anchor_dist_shape_m.forward | 17.96 | 20.06 | +2.10 |
| shape.defending.anchor_dist_shape_m.midfielder | 9.54 | 10.42 | +0.88 |
| shape.defending.bbox_area_m2 | 1411.9 | 1327.2 | -84.67 |
| shape.defending.bbox_depth_m | 36.07 | 34.60 | -1.47 |
| shape.defending.bbox_width_m | 37.44 | 36.79 | -0.65 |
| shape.defending.length_m | 36.07 | 34.60 | -1.47 |
| shape.defending.line_x_std_m | 5.05 | 4.65 | -0.40 |
| shape.defending.line_x_variance_m2 | 49.73 | 42.22 | -7.51 |
| shape.defending.nearest_mate_mean_m | 10.44 | 10.10 | -0.35 |
| shape.defending.nearest_mate_p10_m | 5.62 | 5.60 | -0.02 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 71.76 | 73.51 | +1.75 |
| shape.defending.stretch_m | 16.32 | 15.85 | -0.47 |
| shape.defending.swarm2_pct | 0.22 | 2.58 | +2.36 |
| shape.defending.swarm3_pct | 0 | 0.15 | +0.15 |
| shape.defending.width_m | 37.44 | 36.79 | -0.65 |
| shot.count | 6.50 | 2.50 | -4.00 |
| shot.goals_per_shot | 0.18 | 0.20 | +0.02 |
| shot.mean_distance_m | 12.44 | 12.70 | +0.26 |
| shot.outside_box_pct | 6.25 | 7.50 | +1.25 |
| shot.penalties | 0.17 | 0 | -0.17 |
| shot.per_10min | 6.50 | 2.50 | -4.00 |
| shot.sot_pct | 50.18 | 65.83 | +15.65 |
| shot.xg | 1.25 | 0.41 | -0.83 |
| shot.xg_per_10min | 1.24 | 0.41 | -0.83 |
| shot.xg_per_shot | 0.19 | 0.17 | -0.02 |
| support.carrier_pct_of_open_play | 16.23 | 13.80 | -2.43 |
| support.cluster_pct | 4.82 | 9.17 | +4.35 |
| support.depth_m | 40.20 | 37.68 | -2.53 |
| support.forward_options_mean | 0.58 | 0.52 | -0.07 |
| support.nearest_option_dist_m | 13.59 | 12.56 | -1.02 |
| support.open_options_mean | 3.29 | 3.35 | +0.06 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 75.31 | 69.21 | -6.10 |
| support.passes_completed_tracked | 135 | 128.5 | -6.50 |
| support.release_pass_completed_pct | 22.22 | 39.44 | +17.22 |
| support.releases_per_10min | 3.00 | 4 | +1.00 |
| support.run_abandon_per_10min | 0.17 | 0 | -0.17 |
| support.runs_in_behind_per_10min | 1.00 | 0.83 | -0.17 |
| support.ticks_with_le1_option_pct | 23.88 | 27.73 | +3.84 |
| support.width_m | 44.46 | 43.42 | -1.03 |
| trans.count_per_10min | 24.66 | 26.67 | +2.01 |
| trans.counterpress_pct | 53.24 | 61.35 | +8.12 |
| trans.forward_recovery_speed_mps_0_5s | 7.14 | 7.06 | -0.08 |
| trans.forward_sprint_share_0_5s | 67.38 | 66.17 | -1.21 |
| trans.forward_sprint_share_0_5s_7mps | 59.88 | 57.77 | -2.11 |
| trans.forwards_staying_high_mean | 1.29 | 1.53 | +0.25 |
| trans.in_shape_at_turnover_pct | 54.81 | 58.13 | +3.32 |
| trans.mid_recovery_speed_mps_0_5s | 6.53 | 6.55 | +0.02 |
| trans.mid_sprint_share_0_5s | 60.36 | 60.55 | +0.19 |
| trans.mid_sprint_share_0_5s_7mps | 50.53 | 50.52 | -0.01 |
| trans.outfield_stamina_end_permille | 902.9 | 920.9 | +17.95 |
| trans.pct_outfield_behind_ball_at_3s | 69.83 | 75.04 | +5.21 |
| trans.pct_outfield_behind_ball_at_6s | 80.05 | 75.59 | -4.46 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 16.21 | 18.05 | +1.83 |
| trans.time_to_shape_s | 1.13 | 0.89 | -0.24 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 28.01 | 22.44 | -5.58 |
| trans.time_to_shape_static_s | 0.64 | 0.73 | +0.09 |

Final hashes identical to baseline: false

## 11v11 legendary vs amateur (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 21 | 20.33 | -0.67 |
| aerial.headers_clear | 0.67 | 1.50 | +0.83 |
| aerial.headers_pass | 17.83 | 16.83 | -1.00 |
| aerial.headers_shot | 2.50 | 2 | -0.50 |
| aerial.jumps_gk | 2.83 | 2.33 | -0.50 |
| aerial.jumps_outfield | 46.83 | 44.33 | -2.50 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0.08 | 0.07 | -0.00 |
| collision.any.depth_mean_m | 0.04 | 0.03 | -0.00 |
| collision.any.events_per_min | 0.10 | 0.07 | -0.03 |
| collision.any.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.any.stuck_pairs | 0 | 0 | +0.00 |
| collision.any.ticks_gt1cm_per_min | 0.20 | 0.07 | -0.13 |
| collision.any.ticks_per_min | 0.20 | 0.10 | -0.10 |
| collision.correction_vel_corrected_p50_mps | 0.34 | 0.36 | +0.02 |
| collision.correction_vel_corrected_p99_mps | 12.76 | 12.64 | -0.12 |
| collision.correction_vel_corrected_pct | 0.06 | 0.06 | +0.00 |
| collision.correction_vel_max_mps | 13.76 | 13.67 | -0.09 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | +0.00 |
| collision.correction_vel_p95_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_p99_mps | 0.00 | 0.00 | -0.00 |
| collision.correction_vel_pct_gt_0_3 | 0.03 | 0.04 | +0.00 |
| collision.opponent.depth_max_m | 0 | 0 | +0.00 |
| collision.opponent.depth_mean_m | 0 | 0 | +0.00 |
| collision.opponent.events_per_min | 0 | 0 | +0.00 |
| collision.opponent.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.opponent.stuck_pairs | 0 | 0 | +0.00 |
| collision.opponent.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.opponent.ticks_per_min | 0 | 0 | +0.00 |
| collision.teammate.depth_max_m | 0.04 | 0.04 | -0.00 |
| collision.teammate.depth_mean_m | 0.02 | 0.02 | -0.00 |
| collision.teammate.events_per_min | 0.05 | 0.03 | -0.02 |
| collision.teammate.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.teammate.stuck_pairs | 0 | 0 | +0.00 |
| collision.teammate.ticks_gt1cm_per_min | 0.10 | 0.03 | -0.07 |
| collision.teammate.ticks_per_min | 0.10 | 0.05 | -0.05 |
| collisions.depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.jostle_pair_ticks_per_10min | 0 | 0 | +0.00 |
| collisions.depth.max_cm | 7.74 | 7.33 | -0.41 |
| collisions.depth.mean_cm | 11.13 | 9.91 | -1.22 |
| collisions.depth.restart_onset_episodes_per_10min | 1 | 0.67 | -0.33 |
| collisions.depth.running_ticks_gt10cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.running_ticks_gt5cm_per_10min | 0 | 0 | +0.00 |
| collisions.depth.ticks_gt10cm_per_10min | 1.33 | 0.33 | -1.00 |
| collisions.depth.ticks_gt5cm_per_10min | 1.67 | 0.67 | -1.00 |
| contact.carrier_episodes_per_10min | 13.83 | 21.33 | +7.50 |
| contact.controlled_player_episodes_per_10min | 96.15 | 109.8 | +13.69 |
| contact.episodes_per_10min | 135.6 | 151.7 | +16.03 |
| contact.initiated_per_10min | 67.82 | 75.83 | +8.01 |
| contact.off_ball_episodes_per_10min | 108.0 | 109 | +1.02 |
| coord.cruise_over72_pct | 40.56 | 42.85 | +2.29 |
| coord.dual_chaser_pct_of_loose | 15.28 | 17.42 | +2.15 |
| coord.dual_chaser_ticks_per_min | 355.6 | 409.3 | +53.69 |
| coord.engagers3_pct_of_carrier_ticks | 0.13 | 0.38 | +0.25 |
| coord.engagers3_ticks_per_min | 0.73 | 2.35 | +1.62 |
| coord.mark_steal_per_defender_min | 0.18 | 0.21 | +0.03 |
| coord.max_simultaneous_chasers | 4.17 | 4.17 | +0.00 |
| def.interception_events_per_10min | 21.49 | 22.17 | +0.67 |
| def.interceptions_per_10min | 26.16 | 28.50 | +2.34 |
| def.tackle_attempts_per_10min | 15.66 | 18.33 | +2.67 |
| def.tackle_success_pct | 77.99 | 79.00 | +1.01 |
| def.tackles_won_per_10min | 11.66 | 12.67 | +1.00 |
| gk.catch_share_pct | 39.58 | 40.28 | +0.69 |
| gk.catches | 1 | 1.33 | +0.33 |
| gk.claims_non_save | 0.83 | 1.83 | +1.00 |
| gk.dive.count | 3.17 | 2.83 | -0.33 |
| gk.dive.down_max_ticks | 36.33 | 36 | -0.33 |
| gk.dive.down_mean_ticks | 29.10 | 25.35 | -3.75 |
| gk.dive.duration_max_ticks | 56.33 | 52.33 | -4.00 |
| gk.dive.duration_mean_ticks | 45.13 | 36.22 | -8.91 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0.33 | 0.67 | +0.33 |
| gk.dive.in_goal_scored_pct | 8.33 | 15 | +6.67 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 39.49 | 33.50 | -5.99 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 44.16 | 37.17 | -6.99 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 1.00 | 4.33 | +3.33 |
| gk.dive.live_ball_down_ticks | 45.17 | 41.50 | -3.67 |
| gk.dive.live_ball_down_ticks_per_10min | 45.16 | 41.50 | -3.66 |
| gk.dive.per_10min | 3.17 | 2.83 | -0.33 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 85.98 | 78.24 | -7.74 |
| gk.excursion_mean_s | 0.59 | 0.92 | +0.33 |
| gk.excursions_gt1s_per_10min | 0.17 | 1.67 | +1.50 |
| gk.gathers | 1.83 | 3.17 | +1.33 |
| gk.goals_conceded | 1.67 | 1.17 | -0.50 |
| gk.goals_conceded_gk_gt3m_off_line | 0.67 | 0.67 | +0.00 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.42 | 1.33 | -0.08 |
| gk.hands.hold_mean_s | 1.48 | 1.50 | +0.02 |
| gk.hands.holds | 1.67 | 2.17 | +0.50 |
| gk.line_dist_at_conceded_shot_mean_m | 1.60 | 2.19 | +0.58 |
| gk.line_dist_max_m | 6.96 | 7.54 | +0.58 |
| gk.line_dist_mean_m | 4.51 | 4.50 | -0.01 |
| gk.parries | 0.83 | 1.17 | +0.33 |
| gk.parry_central_rest_pct | 0 | 25 | +25.00 |
| gk.pct_outside_6yd | 0.40 | 0.75 | +0.35 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0 | 0.17 | +0.17 |
| gk.rush_count | 3.17 | 4.50 | +1.33 |
| gk.rush_per_10min | 3.17 | 4.50 | +1.33 |
| gk.saves | 2.33 | 2.50 | +0.17 |
| gk.tips_over | 0.50 | 0 | -0.50 |
| match.fouls | 1.50 | 1.83 | +0.33 |
| match.goals | 1.67 | 1.17 | -0.50 |
| match.offsides | 0.33 | 0.17 | -0.17 |
| match.passes_completed_pct | 81.70 | 80.66 | -1.03 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 6.50 | 6.83 | +0.33 |
| match.shots_on_target | 3.67 | 3.33 | -0.33 |
| move.accel_from_pos_mean_mps2 | 11.14 | 11.20 | +0.06 |
| move.accel_gt10_pct | 41.39 | 41.65 | +0.26 |
| move.accel_mean_mps2 | 11.11 | 11.17 | +0.06 |
| move.class_time_pct.0 | 6.09 | 6.16 | +0.07 |
| move.class_time_pct.1 | 2.94 | 3.24 | +0.29 |
| move.class_time_pct.2 | 67.75 | 69.08 | +1.33 |
| move.class_time_pct.3 | 23.22 | 21.52 | -1.70 |
| move.dspeed_max_mps_per_tick | 6.52 | 6.48 | -0.05 |
| move.heading_change_p95_deg_per_tick_gt3mps | 4.07 | 4.03 | -0.03 |
| move.heading_change_pct.0_10 | 98.52 | 98.54 | +0.01 |
| move.heading_change_pct.10_45 | 1.47 | 1.46 | -0.01 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | +0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 6.37 | 6.36 | -0.02 |
| move.lateral_accel_mean_mps2 | 6.93 | 6.90 | -0.03 |
| move.reversals_per_player_min | 0.00 | 0.00 | +0.00 |
| move.side_flips_by_class.0_per_player_min | 93.48 | 93.09 | -0.39 |
| move.side_flips_by_class.0_share_pct | 34.35 | 34.58 | +0.23 |
| move.side_flips_by_class.1_per_player_min | 33.20 | 35.10 | +1.91 |
| move.side_flips_by_class.1_share_pct | 5.90 | 6.84 | +0.93 |
| move.side_flips_by_class.2_per_player_min | 11.16 | 10.94 | -0.22 |
| move.side_flips_by_class.2_share_pct | 45.88 | 45.62 | -0.25 |
| move.side_flips_by_class.3_per_player_min | 9.86 | 10.07 | +0.21 |
| move.side_flips_by_class.3_share_pct | 13.87 | 12.96 | -0.91 |
| move.side_flips_cause.desired_per_player_min | 5.85 | 5.87 | +0.03 |
| move.side_flips_cause.filter_per_player_min | 9.09 | 8.96 | -0.13 |
| move.side_flips_cause.limiter_per_player_min | 0.82 | 0.86 | +0.04 |
| move.side_flips_cause.sampler_per_player_min | 0.73 | 0.88 | +0.15 |
| move.side_flips_per_player_min | 16.48 | 16.57 | +0.09 |
| move.side_flips_schmitt_per_player_min | 34.98 | 34.76 | -0.21 |
| move.side_flips_speed_ge3_per_player_min | 18.37 | 18.51 | +0.13 |
| move.side_flips_speed_lt3_per_player_min | 10.17 | 10.06 | -0.10 |
| move.speed_oscillation_pct | 3.67 | 3.65 | -0.03 |
| move.turn_rate_mean_deg_per_s | 87.83 | 86.34 | -1.49 |
| pass.attempts_per_10min | 150.3 | 145.8 | -4.47 |
| pass.clearances_per_10min | 3.33 | 6.17 | +2.83 |
| pass.completion.ground_pct | 87.66 | 86.93 | -0.73 |
| pass.completion.lofted_pct | 43.17 | 35.02 | -8.15 |
| pass.completion.switch_pct | 50 | 25 | -25.00 |
| pass.completion.through_pct | 89.75 | 89.67 | -0.08 |
| pass.completion_pct | 78.58 | 75.41 | -3.17 |
| pass.forward_share_pct | 63.11 | 63.66 | +0.54 |
| pass.ground_share_pct | 51.57 | 55.13 | +3.56 |
| pass.intercepted_pct | 17.49 | 19.43 | +1.94 |
| pass.lofted_share_pct | 22.10 | 22.85 | +0.74 |
| pass.mean_length_m | 15.69 | 15.54 | -0.15 |
| pass.restart_passes_per_10min | 7.83 | 8.17 | +0.34 |
| pass.switch_share_pct | 0.41 | 0.35 | -0.07 |
| pass.through_share_pct | 26.32 | 22.02 | -4.30 |
| press.closing_down_mean_s | 0.29 | 0.35 | +0.05 |
| press.closing_down_median_s | 0.03 | 0.04 | +0.01 |
| press.closing_down_unpressed_pct | 52.11 | 48.99 | -3.12 |
| press.pressure_share_pct | 31.16 | 30.72 | -0.44 |
| press.receptions_per_10min | 163.8 | 161.5 | -2.30 |
| punish.goal_pct_of_high_turnovers | 6.79 | 1.67 | -5.13 |
| punish.goals_within_10s_per_10min | 0.83 | 0.33 | -0.50 |
| punish.high_turnovers_won_per_10min | 10.83 | 10.50 | -0.33 |
| punish.shot_pct_of_high_turnovers | 19.87 | 20.68 | +0.81 |
| punish.shots_within_10s_per_10min | 2.50 | 3 | +0.50 |
| ref.advantages_played | 0.67 | 1.50 | +0.83 |
| ref.blue_cards | 0 | 0 | +0.00 |
| ref.fouls | 1.50 | 1.83 | +0.33 |
| ref.fouls.challenge_per_10min | 1.17 | 1 | -0.17 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.holding_pushing_per_10min | 0.17 | 0 | -0.17 |
| ref.fouls.impeding_per_10min | 0.17 | 0.83 | +0.67 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 1.50 | 1.83 | +0.33 |
| ref.fouls_per_yellow | 3 | 1.38 | -1.62 |
| ref.keeper_8s | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0 | 0.17 | +0.17 |
| ref.penalties_conceded | 0 | 0.17 | +0.17 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0.17 | 1 | +0.83 |
| ref.yellow_cards_per_10min | 0.17 | 1 | +0.83 |
| shape.attacking.anchor_dist_m.defender | 20.58 | 19.39 | -1.19 |
| shape.attacking.anchor_dist_m.forward | 24.59 | 24.19 | -0.40 |
| shape.attacking.anchor_dist_m.goalkeeper | 2.24 | 2.26 | +0.03 |
| shape.attacking.anchor_dist_m.midfielder | 17.94 | 17.90 | -0.04 |
| shape.attacking.anchor_dist_shape_m.defender | 16.23 | 15.32 | -0.91 |
| shape.attacking.anchor_dist_shape_m.forward | 19.23 | 18.82 | -0.41 |
| shape.attacking.anchor_dist_shape_m.midfielder | 11.54 | 11.68 | +0.14 |
| shape.attacking.bbox_area_m2 | 1865.8 | 1849.8 | -15.95 |
| shape.attacking.bbox_depth_m | 40.48 | 40.51 | +0.03 |
| shape.attacking.bbox_width_m | 44.71 | 44.36 | -0.35 |
| shape.attacking.length_m | 40.48 | 40.51 | +0.03 |
| shape.attacking.nearest_mate_mean_m | 11.91 | 11.85 | -0.06 |
| shape.attacking.nearest_mate_p10_m | 5.98 | 5.84 | -0.14 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 19.06 | 19.05 | -0.01 |
| shape.attacking.width_m | 44.71 | 44.36 | -0.35 |
| shape.defending.anchor_dist_m.defender | 18.56 | 18.11 | -0.45 |
| shape.defending.anchor_dist_m.forward | 27.83 | 26.68 | -1.15 |
| shape.defending.anchor_dist_m.goalkeeper | 2.52 | 2.51 | -0.01 |
| shape.defending.anchor_dist_m.midfielder | 18.27 | 17.76 | -0.52 |
| shape.defending.anchor_dist_shape_m.defender | 16.99 | 16.05 | -0.93 |
| shape.defending.anchor_dist_shape_m.forward | 20.33 | 19.83 | -0.51 |
| shape.defending.anchor_dist_shape_m.midfielder | 11.33 | 11.26 | -0.07 |
| shape.defending.bbox_area_m2 | 1404.5 | 1466.8 | +62.29 |
| shape.defending.bbox_depth_m | 35.74 | 36.96 | +1.22 |
| shape.defending.bbox_width_m | 37.56 | 38.02 | +0.46 |
| shape.defending.length_m | 35.74 | 36.96 | +1.22 |
| shape.defending.line_x_std_m | 5.13 | 5.41 | +0.28 |
| shape.defending.line_x_variance_m2 | 50.21 | 53.31 | +3.10 |
| shape.defending.nearest_mate_mean_m | 10.42 | 10.53 | +0.11 |
| shape.defending.nearest_mate_p10_m | 5.69 | 5.67 | -0.02 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 71.85 | 70.96 | -0.89 |
| shape.defending.stretch_m | 16.28 | 16.76 | +0.47 |
| shape.defending.swarm2_pct | 0.22 | 1.96 | +1.75 |
| shape.defending.swarm3_pct | 0 | 0.05 | +0.05 |
| shape.defending.width_m | 37.56 | 38.02 | +0.46 |
| shot.count | 6.50 | 6.83 | +0.33 |
| shot.goals_per_shot | 0.20 | 0.21 | +0.01 |
| shot.mean_distance_m | 13.74 | 11.00 | -2.73 |
| shot.outside_box_pct | 10.37 | 1.39 | -8.98 |
| shot.penalties | 0 | 0.17 | +0.17 |
| shot.per_10min | 6.50 | 6.83 | +0.33 |
| shot.sot_pct | 48.15 | 53.42 | +5.27 |
| shot.xg | 1.06 | 1.45 | +0.39 |
| shot.xg_per_10min | 1.06 | 1.45 | +0.39 |
| shot.xg_per_shot | 0.16 | 0.22 | +0.07 |
| support.carrier_pct_of_open_play | 17.18 | 16.70 | -0.48 |
| support.cluster_pct | 4.47 | 5.12 | +0.66 |
| support.depth_m | 39.96 | 39.61 | -0.36 |
| support.forward_options_mean | 0.60 | 0.55 | -0.05 |
| support.nearest_option_dist_m | 12.82 | 12.98 | +0.17 |
| support.open_options_mean | 3.17 | 3.11 | -0.06 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 68.15 | 66.40 | -1.75 |
| support.passes_completed_tracked | 116.7 | 108.2 | -8.50 |
| support.release_pass_completed_pct | 78.33 | 33.33 | -45.00 |
| support.releases_per_10min | 2.00 | 2.33 | +0.33 |
| support.run_abandon_per_10min | 0 | 0 | +0.00 |
| support.runs_in_behind_per_10min | 1.00 | 1.33 | +0.33 |
| support.ticks_with_le1_option_pct | 28.45 | 30.32 | +1.87 |
| support.width_m | 44.65 | 44.24 | -0.41 |
| trans.count_per_10min | 24.49 | 27.50 | +3.01 |
| trans.counterpress_pct | 48.22 | 55.31 | +7.09 |
| trans.forward_recovery_speed_mps_0_5s | 6.95 | 7.07 | +0.13 |
| trans.forward_sprint_share_0_5s | 63.89 | 66.72 | +2.82 |
| trans.forward_sprint_share_0_5s_7mps | 56.07 | 59.27 | +3.21 |
| trans.forwards_staying_high_mean | 1.56 | 1.12 | -0.44 |
| trans.in_shape_at_turnover_pct | 54.42 | 57.60 | +3.17 |
| trans.mid_recovery_speed_mps_0_5s | 6.43 | 6.49 | +0.06 |
| trans.mid_sprint_share_0_5s | 58.45 | 59.87 | +1.42 |
| trans.mid_sprint_share_0_5s_7mps | 48.73 | 50.50 | +1.77 |
| trans.outfield_stamina_end_permille | 917.3 | 919.4 | +2.17 |
| trans.pct_outfield_behind_ball_at_3s | 71.79 | 74.20 | +2.41 |
| trans.pct_outfield_behind_ball_at_6s | 73.67 | 81.00 | +7.33 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 12.50 | 10.12 | -2.38 |
| trans.time_to_shape_s | 0.90 | 0.94 | +0.04 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 20.49 | 23.86 | +3.37 |
| trans.time_to_shape_static_s | 0.72 | 0.69 | -0.03 |

Final hashes identical to baseline: false

## 11v11 amateur vs legendary (10 min x 3 seeds from 1) — before vs after (teams mean)

| metric | before | after | delta |
|---|---:|---:|---:|
| aerial.headers | 20.83 | 21.33 | +0.50 |
| aerial.headers_clear | 0.50 | 1.33 | +0.83 |
| aerial.headers_pass | 17.33 | 17.67 | +0.33 |
| aerial.headers_shot | 3 | 2.33 | -0.67 |
| aerial.jumps_gk | 2.33 | 1.83 | -0.50 |
| aerial.jumps_outfield | 45.33 | 45.17 | -0.17 |
| aerial.max_airborne_outfield | 1 | 1 | +0.00 |
| collision.any.depth_max_m | 0 | 0 | +0.00 |
| collision.any.depth_mean_m | 0 | 0 | +0.00 |
| collision.any.events_per_min | 0 | 0 | +0.00 |
| collision.any.stuck_mean_ticks | 0 | 0 | +0.00 |
| collision.any.stuck_pairs | 0 | 0 | +0.00 |
| collision.any.ticks_gt1cm_per_min | 0 | 0 | +0.00 |
| collision.any.ticks_per_min | 0 | 0 | +0.00 |
| collision.correction_vel_corrected_p50_mps | 0.30 | 0.36 | +0.06 |
| collision.correction_vel_corrected_p99_mps | 11.68 | 12.14 | +0.46 |
| collision.correction_vel_corrected_pct | 0.06 | 0.06 | +0.00 |
| collision.correction_vel_max_mps | 12.72 | 14.15 | +1.43 |
| collision.correction_vel_p50_mps | 0.00 | 0.00 | +0.00 |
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
| contact.carrier_episodes_per_10min | 9 | 18 | +9.00 |
| contact.controlled_player_episodes_per_10min | 92.50 | 107.3 | +14.83 |
| contact.episodes_per_10min | 127.3 | 149 | +21.67 |
| contact.initiated_per_10min | 63.67 | 74.50 | +10.83 |
| contact.off_ball_episodes_per_10min | 109.3 | 113 | +3.67 |
| coord.cruise_over72_pct | 41.96 | 43.65 | +1.68 |
| coord.dual_chaser_pct_of_loose | 15.27 | 16.78 | +1.51 |
| coord.dual_chaser_ticks_per_min | 355.1 | 398.5 | +43.37 |
| coord.engagers3_pct_of_carrier_ticks | 0.12 | 0.77 | +0.65 |
| coord.engagers3_ticks_per_min | 0.97 | 5.47 | +4.50 |
| coord.mark_steal_per_defender_min | 0.14 | 0.15 | +0.01 |
| coord.max_simultaneous_chasers | 4 | 4.17 | +0.17 |
| def.interception_events_per_10min | 21.50 | 21.50 | +0.00 |
| def.interceptions_per_10min | 28.50 | 27.50 | -1.00 |
| def.tackle_attempts_per_10min | 13 | 21.83 | +8.83 |
| def.tackle_success_pct | 78.30 | 82.23 | +3.93 |
| def.tackles_won_per_10min | 9 | 16.50 | +7.50 |
| gk.catch_share_pct | 85 | 45.83 | -39.17 |
| gk.catches | 1.17 | 0.83 | -0.33 |
| gk.claims_non_save | 0.17 | 0.17 | +0.00 |
| gk.dive.count | 2.83 | 2 | -0.83 |
| gk.dive.down_max_ticks | 38.33 | 29.67 | -8.67 |
| gk.dive.down_mean_ticks | 30.68 | 25.92 | -4.76 |
| gk.dive.duration_max_ticks | 54.17 | 47 | -7.17 |
| gk.dive.duration_mean_ticks | 46.26 | 40.32 | -5.94 |
| gk.dive.frozen_ticks | 0 | 0 | +0.00 |
| gk.dive.frozen_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.gt90_count | 0.17 | 0.33 | +0.17 |
| gk.dive.in_goal_scored_pct | 4.17 | 0 | -4.17 |
| gk.dive.live_ball_down.airborne_ticks_per_10min | 28.33 | 36.83 | +8.50 |
| gk.dive.live_ball_down.dead_ball_ticks_per_10min | 31.17 | 39.83 | +8.67 |
| gk.dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | +0.00 |
| gk.dive.live_ball_down.scramble_ticks_per_10min | 1.50 | 4 | +2.50 |
| gk.dive.live_ball_down_ticks | 32.67 | 43.83 | +11.17 |
| gk.dive.live_ball_down_ticks_per_10min | 32.67 | 43.83 | +11.17 |
| gk.dive.per_10min | 2.83 | 2 | -0.83 |
| gk.dive.reset_by_kickoff_pct | 0 | 0 | +0.00 |
| gk.dive.to_normal_mean_ticks | 89.99 | 63.51 | -26.47 |
| gk.excursion_mean_s | 0.81 | 0.64 | -0.16 |
| gk.excursions_gt1s_per_10min | 1 | 1.17 | +0.17 |
| gk.gathers | 1.33 | 1 | -0.33 |
| gk.goals_conceded | 1 | 1 | +0.00 |
| gk.goals_conceded_gk_gt3m_off_line | 0.17 | 0.50 | +0.33 |
| gk.goals_conceded_no_shot_found | 0 | 0 | +0.00 |
| gk.hands.gt6s_count | 0 | 0 | +0.00 |
| gk.hands.gt8s_count | 0 | 0 | +0.00 |
| gk.hands.hold_max_s | 1.28 | 1.16 | -0.13 |
| gk.hands.hold_mean_s | 2.22 | 1.76 | -0.47 |
| gk.hands.holds | 1.17 | 1 | -0.17 |
| gk.line_dist_at_conceded_shot_mean_m | 0.85 | 1.23 | +0.39 |
| gk.line_dist_max_m | 7.55 | 7.52 | -0.03 |
| gk.line_dist_mean_m | 4.51 | 4.53 | +0.01 |
| gk.parries | 0.50 | 0.83 | +0.33 |
| gk.parry_central_rest_pct | 0 | 0 | +0.00 |
| gk.pct_outside_6yd | 0.55 | 0.48 | -0.08 |
| gk.pct_outside_box | 0 | 0 | +0.00 |
| gk.rebound_goals_conceded | 0 | 0 | +0.00 |
| gk.rush_count | 3.83 | 3.83 | -0.00 |
| gk.rush_per_10min | 3.83 | 3.83 | -0.00 |
| gk.saves | 1.67 | 1.67 | -0.00 |
| gk.tips_over | 0 | 0 | +0.00 |
| match.fouls | 0.83 | 1.50 | +0.67 |
| match.goals | 1 | 1 | +0.00 |
| match.offsides | 0 | 0 | +0.00 |
| match.passes_completed_pct | 80.49 | 81.53 | +1.04 |
| match.possession_pct | 50 | 50 | +0.00 |
| match.shots | 7.33 | 5.50 | -1.83 |
| match.shots_on_target | 2.33 | 2.67 | +0.33 |
| move.accel_from_pos_mean_mps2 | 11.20 | 11.20 | -0.00 |
| move.accel_gt10_pct | 41.78 | 41.64 | -0.14 |
| move.accel_mean_mps2 | 11.18 | 11.16 | -0.02 |
| move.class_time_pct.0 | 6.08 | 6.11 | +0.02 |
| move.class_time_pct.1 | 2.90 | 3.37 | +0.48 |
| move.class_time_pct.2 | 69.24 | 68.96 | -0.28 |
| move.class_time_pct.3 | 21.78 | 21.56 | -0.22 |
| move.dspeed_max_mps_per_tick | 6.58 | 6.53 | -0.05 |
| move.heading_change_p95_deg_per_tick_gt3mps | 4.08 | 4.02 | -0.06 |
| move.heading_change_pct.0_10 | 98.48 | 98.56 | +0.08 |
| move.heading_change_pct.10_45 | 1.51 | 1.44 | -0.08 |
| move.heading_change_pct.45_90 | 0.01 | 0.01 | +0.00 |
| move.heading_change_pct.gt90 | 0.00 | 0.00 | +0.00 |
| move.heading_sign_flips_per_player_min | 6.04 | 6.13 | +0.09 |
| move.lateral_accel_mean_mps2 | 6.95 | 6.94 | -0.01 |
| move.reversals_per_player_min | 0.01 | 0.01 | +0.00 |
| move.side_flips_by_class.0_per_player_min | 90.39 | 92.00 | +1.61 |
| move.side_flips_by_class.0_share_pct | 34.02 | 34.18 | +0.15 |
| move.side_flips_by_class.1_per_player_min | 34.66 | 33.98 | -0.69 |
| move.side_flips_by_class.1_share_pct | 6.14 | 6.90 | +0.76 |
| move.side_flips_by_class.2_per_player_min | 10.80 | 10.89 | +0.08 |
| move.side_flips_by_class.2_share_pct | 46.31 | 45.96 | -0.35 |
| move.side_flips_by_class.3_per_player_min | 10.02 | 9.83 | -0.19 |
| move.side_flips_by_class.3_share_pct | 13.53 | 12.96 | -0.57 |
| move.side_flips_cause.desired_per_player_min | 5.60 | 5.65 | +0.05 |
| move.side_flips_cause.filter_per_player_min | 9.10 | 9.03 | -0.08 |
| move.side_flips_cause.limiter_per_player_min | 0.74 | 0.82 | +0.08 |
| move.side_flips_cause.sampler_per_player_min | 0.69 | 0.85 | +0.16 |
| move.side_flips_per_player_min | 16.14 | 16.35 | +0.21 |
| move.side_flips_schmitt_per_player_min | 35.15 | 35.46 | +0.32 |
| move.side_flips_speed_ge3_per_player_min | 17.82 | 18.03 | +0.21 |
| move.side_flips_speed_lt3_per_player_min | 10.42 | 10.38 | -0.04 |
| move.speed_oscillation_pct | 3.65 | 3.60 | -0.05 |
| move.turn_rate_mean_deg_per_s | 88.20 | 86.55 | -1.65 |
| pass.attempts_per_10min | 144.8 | 145.2 | +0.33 |
| pass.clearances_per_10min | 3.67 | 5.50 | +1.83 |
| pass.completion.ground_pct | 87.21 | 86.20 | -1.01 |
| pass.completion.lofted_pct | 41.65 | 36.22 | -5.43 |
| pass.completion.switch_pct | 50 | 75 | +25.00 |
| pass.completion.through_pct | 85.06 | 90.16 | +5.10 |
| pass.completion_pct | 75.79 | 76.45 | +0.66 |
| pass.forward_share_pct | 65.46 | 64.38 | -1.07 |
| pass.ground_share_pct | 53.70 | 51.97 | -1.74 |
| pass.intercepted_pct | 19.71 | 18.87 | -0.84 |
| pass.lofted_share_pct | 22.61 | 21.78 | -0.83 |
| pass.mean_length_m | 16.27 | 15.52 | -0.76 |
| pass.restart_passes_per_10min | 6.83 | 8 | +1.17 |
| pass.switch_share_pct | 0.22 | 0.57 | +0.35 |
| pass.through_share_pct | 23.69 | 26.26 | +2.57 |
| press.closing_down_mean_s | 0.31 | 0.33 | +0.02 |
| press.closing_down_median_s | 0.05 | 0.10 | +0.04 |
| press.closing_down_unpressed_pct | 53.11 | 51.00 | -2.10 |
| press.pressure_share_pct | 30.04 | 32.83 | +2.79 |
| press.receptions_per_10min | 156 | 164.5 | +8.50 |
| punish.goal_pct_of_high_turnovers | 2.56 | 5.21 | +2.64 |
| punish.goals_within_10s_per_10min | 0.33 | 0.67 | +0.33 |
| punish.high_turnovers_won_per_10min | 9 | 10.17 | +1.17 |
| punish.shot_pct_of_high_turnovers | 28.64 | 15.14 | -13.50 |
| punish.shots_within_10s_per_10min | 2.33 | 1.67 | -0.67 |
| ref.advantages_played | 0.33 | 0.83 | +0.50 |
| ref.blue_cards | 0 | 0 | +0.00 |
| ref.fouls | 0.83 | 1.50 | +0.67 |
| ref.fouls.challenge_per_10min | 0.67 | 1.17 | +0.50 |
| ref.fouls.double_touch_per_10min | 0 | 0 | +0.00 |
| ref.fouls.holding_pushing_per_10min | 0 | 0.17 | +0.17 |
| ref.fouls.impeding_per_10min | 0.17 | 0.17 | +0.00 |
| ref.fouls.other_per_10min | 0 | 0 | +0.00 |
| ref.fouls_per_10min | 0.83 | 1.50 | +0.67 |
| ref.fouls_per_yellow | 2 | 1 | -1.00 |
| ref.keeper_8s | 0 | 0 | +0.00 |
| ref.penalties_awarded | 0.17 | 0.33 | +0.17 |
| ref.penalties_conceded | 0.17 | 0.33 | +0.17 |
| ref.red_cards | 0 | 0 | +0.00 |
| ref.red_cards_per_10min | 0 | 0 | +0.00 |
| ref.yellow_cards | 0.17 | 0.17 | +0.00 |
| ref.yellow_cards_per_10min | 0.17 | 0.17 | +0.00 |
| shape.attacking.anchor_dist_m.defender | 20.73 | 19.31 | -1.43 |
| shape.attacking.anchor_dist_m.forward | 24.50 | 22.37 | -2.13 |
| shape.attacking.anchor_dist_m.goalkeeper | 2.24 | 2.26 | +0.02 |
| shape.attacking.anchor_dist_m.midfielder | 17.78 | 16.66 | -1.12 |
| shape.attacking.anchor_dist_shape_m.defender | 16.47 | 15.66 | -0.80 |
| shape.attacking.anchor_dist_shape_m.forward | 18.41 | 17.10 | -1.31 |
| shape.attacking.anchor_dist_shape_m.midfielder | 10.62 | 10.46 | -0.16 |
| shape.attacking.bbox_area_m2 | 1837.1 | 1842.4 | +5.29 |
| shape.attacking.bbox_depth_m | 40.23 | 40.46 | +0.23 |
| shape.attacking.bbox_width_m | 44.39 | 44.31 | -0.08 |
| shape.attacking.length_m | 40.23 | 40.46 | +0.23 |
| shape.attacking.nearest_mate_mean_m | 11.87 | 11.84 | -0.04 |
| shape.attacking.nearest_mate_p10_m | 5.97 | 5.86 | -0.11 |
| shape.attacking.pct_of_open_play | 50 | 50 | +0.00 |
| shape.attacking.stretch_m | 18.92 | 19.10 | +0.18 |
| shape.attacking.width_m | 44.39 | 44.31 | -0.08 |
| shape.defending.anchor_dist_m.defender | 19.09 | 18.31 | -0.78 |
| shape.defending.anchor_dist_m.forward | 26.92 | 24.48 | -2.44 |
| shape.defending.anchor_dist_m.goalkeeper | 2.48 | 2.53 | +0.05 |
| shape.defending.anchor_dist_m.midfielder | 17.63 | 17.13 | -0.51 |
| shape.defending.anchor_dist_shape_m.defender | 16.98 | 16.33 | -0.65 |
| shape.defending.anchor_dist_shape_m.forward | 19.20 | 17.98 | -1.22 |
| shape.defending.anchor_dist_shape_m.midfielder | 10.05 | 10.30 | +0.25 |
| shape.defending.bbox_area_m2 | 1453.0 | 1498.0 | +44.95 |
| shape.defending.bbox_depth_m | 36.53 | 37.13 | +0.61 |
| shape.defending.bbox_width_m | 37.96 | 38.66 | +0.69 |
| shape.defending.length_m | 36.53 | 37.13 | +0.61 |
| shape.defending.line_x_std_m | 5.16 | 5.69 | +0.52 |
| shape.defending.line_x_variance_m2 | 50.11 | 56.69 | +6.58 |
| shape.defending.nearest_mate_mean_m | 10.64 | 10.67 | +0.03 |
| shape.defending.nearest_mate_p10_m | 5.76 | 5.50 | -0.26 |
| shape.defending.pct_of_open_play | 50 | 50 | +0.00 |
| shape.defending.pct_outfield_behind_ball | 70.84 | 70.94 | +0.10 |
| shape.defending.stretch_m | 16.62 | 16.93 | +0.31 |
| shape.defending.swarm2_pct | 0.15 | 2.57 | +2.42 |
| shape.defending.swarm3_pct | 0 | 0.14 | +0.14 |
| shape.defending.width_m | 37.96 | 38.66 | +0.69 |
| shot.count | 7.33 | 5.50 | -1.83 |
| shot.goals_per_shot | 0.11 | 0.12 | +0.01 |
| shot.mean_distance_m | 14.37 | 14.39 | +0.02 |
| shot.outside_box_pct | 11.31 | 7.64 | -3.67 |
| shot.penalties | 0.17 | 0.33 | +0.17 |
| shot.per_10min | 7.33 | 5.50 | -1.83 |
| shot.sot_pct | 38.10 | 33.38 | -4.71 |
| shot.xg | 1.21 | 1.13 | -0.08 |
| shot.xg_per_10min | 1.21 | 1.13 | -0.08 |
| shot.xg_per_shot | 0.15 | 0.21 | +0.06 |
| support.carrier_pct_of_open_play | 17.31 | 16.73 | -0.57 |
| support.cluster_pct | 3.98 | 5.49 | +1.51 |
| support.depth_m | 39.53 | 39.58 | +0.05 |
| support.forward_options_mean | 0.60 | 0.55 | -0.05 |
| support.nearest_option_dist_m | 13.06 | 12.96 | -0.09 |
| support.open_options_mean | 3.30 | 3.10 | -0.20 |
| support.open_options_p10 | 0 | 0 | +0.00 |
| support.pass_target_open_pct | 69.51 | 66.86 | -2.65 |
| support.passes_completed_tracked | 108.8 | 111 | +2.17 |
| support.release_pass_completed_pct | 29.72 | 46.03 | +16.31 |
| support.releases_per_10min | 3 | 3 | +0.00 |
| support.run_abandon_per_10min | 0 | 0.17 | +0.17 |
| support.runs_in_behind_per_10min | 1 | 0.33 | -0.67 |
| support.ticks_with_le1_option_pct | 26.61 | 30.77 | +4.16 |
| support.width_m | 43.96 | 43.92 | -0.03 |
| trans.count_per_10min | 24.33 | 28 | +3.67 |
| trans.counterpress_pct | 49.87 | 57.32 | +7.45 |
| trans.forward_recovery_speed_mps_0_5s | 7.04 | 7.16 | +0.11 |
| trans.forward_sprint_share_0_5s | 65.66 | 67.60 | +1.94 |
| trans.forward_sprint_share_0_5s_7mps | 58.65 | 61.20 | +2.55 |
| trans.forwards_staying_high_mean | 1.49 | 1.52 | +0.03 |
| trans.in_shape_at_turnover_pct | 58.17 | 52.03 | -6.14 |
| trans.mid_recovery_speed_mps_0_5s | 6.43 | 6.59 | +0.16 |
| trans.mid_sprint_share_0_5s | 58.24 | 61.25 | +3.01 |
| trans.mid_sprint_share_0_5s_7mps | 49.14 | 52.72 | +3.58 |
| trans.outfield_stamina_end_permille | 914.5 | 910.2 | -4.30 |
| trans.pct_outfield_behind_ball_at_3s | 73.83 | 72.17 | -1.66 |
| trans.pct_outfield_behind_ball_at_6s | 76.73 | 78.78 | +2.06 |
| trans.time_to_shape_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_excluded_pct | 11.89 | 12.98 | +1.09 |
| trans.time_to_shape_s | 1.09 | 1.08 | -0.01 |
| trans.time_to_shape_static_capped_pct | 0 | 0 | +0.00 |
| trans.time_to_shape_static_excluded_pct | 25.93 | 22.02 | -3.91 |
| trans.time_to_shape_static_s | 0.68 | 0.91 | +0.23 |

Final hashes identical to baseline: false


