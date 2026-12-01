# Match analytics

Preset: `ladder`

## Difficulty ladder: CPU vs CPU at different levels, higher level's point of view

Both orientations (higher level at home and away) are pooled, so home advantage cancels.

| format | higher vs lower | matches | W-D-L (higher) | goal diff mean (SD) | GD higher at home / away | shot share % | xG share % |
|---|---|---:|---|---:|---|---:|---:|
| 11v11 | semi_pro vs amateur | 6 | 4-1-1 | +1.00 (1.41) | +0.67 / +1.33 | 54.47 | 61.95 |
| 11v11 | professional vs semi_pro | 6 | 3-2-1 | +0.50 (1.05) | +0.67 / +0.33 | 41.75 | 41.46 |
| 11v11 | world_class vs professional | 6 | 3-1-2 | +0.00 (1.26) | +0.67 / -0.67 | 46.66 | 50.04 |
| 11v11 | legendary vs world_class | 6 | 2-0-4 | +0.00 (2) | +0.33 / -0.33 | 56.07 | 54.93 |
| 11v11 | legendary vs amateur | 6 | 4-0-2 | +1.00 (2.53) | +1.33 / +0.67 | 47.02 | 50.38 |
| 5v5 | semi_pro vs amateur | 6 | 4-2-0 | +3.67 (3.01) | +1.33 / +6.00 | 61.86 | 69.10 |
| 5v5 | professional vs semi_pro | 6 | 3-1-2 | +0.17 (1.47) | +0.67 / -0.33 | 55.30 | 55.52 |
| 5v5 | world_class vs professional | 6 | 5-0-1 | +2.00 (2.37) | +1.33 / +2.67 | 65.08 | 67.45 |
| 5v5 | legendary vs world_class | 6 | 3-0-3 | +0.00 (2.90) | +1.00 / -1.00 | 49.89 | 51.98 |
| 5v5 | legendary vs amateur | 6 | 6-0-0 | +8.50 (1.05) | +7.67 / +9.33 | 57.63 | 67.96 |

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
| 11v11 | world_class vs professional | 1 | H | 1-0 | 5-6 | 0.85-0.79 | 45.45 | 51.77 |
| 11v11 | world_class vs professional | 2 | H | 2-2 | 8-10 | 2.61-1.19 | 44.44 | 68.75 |
| 11v11 | world_class vs professional | 3 | H | 1-0 | 6-5 | 0.96-0.92 | 54.55 | 51.15 |
| 11v11 | world_class vs professional | 1 | A | 0-1 | 1-6 | 0.09-1.22 | 14.29 | 7.07 |
| 11v11 | world_class vs professional | 2 | A | 1-0 | 13-3 | 1.72-0.58 | 81.25 | 74.86 |
| 11v11 | world_class vs professional | 3 | A | 1-3 | 4-6 | 0.87-0.99 | 40 | 46.62 |
| 11v11 | legendary vs world_class | 1 | H | 0-1 | 4-5 | 0.73-0.52 | 44.44 | 58.51 |
| 11v11 | legendary vs world_class | 2 | H | 1-2 | 4-4 | 0.68-1.37 | 50 | 33.31 |
| 11v11 | legendary vs world_class | 3 | H | 4-1 | 7-4 | 1.45-0.96 | 63.64 | 60.10 |
| 11v11 | legendary vs world_class | 1 | A | 2-0 | 8-4 | 1.79-0.62 | 66.67 | 74.43 |
| 11v11 | legendary vs world_class | 2 | A | 0-2 | 7-5 | 1.15-1.41 | 58.33 | 44.98 |
| 11v11 | legendary vs world_class | 3 | A | 1-2 | 8-7 | 1.46-1.05 | 53.33 | 58.27 |
| 11v11 | legendary vs amateur | 1 | H | 4-0 | 9-5 | 1.78-0.59 | 64.29 | 75.21 |
| 11v11 | legendary vs amateur | 2 | H | 3-1 | 9-5 | 1.48-0.96 | 64.29 | 60.64 |
| 11v11 | legendary vs amateur | 3 | H | 0-2 | 2-9 | 0.24-1.32 | 18.18 | 15.47 |
| 11v11 | legendary vs amateur | 1 | A | 0-2 | 2-7 | 0.23-0.84 | 22.22 | 21.63 |
| 11v11 | legendary vs amateur | 2 | A | 1-0 | 8-8 | 1.63-1.30 | 50 | 55.58 |
| 11v11 | legendary vs amateur | 3 | A | 3-0 | 12-7 | 2.43-0.86 | 63.16 | 73.74 |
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
| 5v5 | world_class vs professional | 1 | H | 1-3 | 10-14 | 2.57-2.76 | 41.67 | 48.26 |
| 5v5 | world_class vs professional | 2 | H | 6-1 | 22-15 | 4.85-2.71 | 59.46 | 64.16 |
| 5v5 | world_class vs professional | 3 | H | 3-2 | 19-5 | 3.93-1.07 | 79.17 | 78.52 |
| 5v5 | world_class vs professional | 1 | A | 5-2 | 20-11 | 4.46-2.41 | 64.52 | 64.94 |
| 5v5 | world_class vs professional | 2 | A | 5-2 | 29-11 | 6.74-2.37 | 72.50 | 74.00 |
| 5v5 | world_class vs professional | 3 | A | 5-3 | 30-11 | 6.69-2.25 | 73.17 | 74.82 |
| 5v5 | legendary vs world_class | 1 | H | 5-7 | 20-16 | 4.08-3.92 | 55.56 | 50.99 |
| 5v5 | legendary vs world_class | 2 | H | 4-3 | 15-16 | 3.54-3.63 | 48.39 | 49.38 |
| 5v5 | legendary vs world_class | 3 | H | 4-0 | 13-10 | 2.88-1.92 | 56.52 | 59.99 |
| 5v5 | legendary vs world_class | 1 | A | 2-0 | 15-12 | 3.24-2.09 | 55.56 | 60.77 |
| 5v5 | legendary vs world_class | 2 | A | 2-6 | 10-18 | 2.32-3.49 | 35.71 | 39.96 |
| 5v5 | legendary vs world_class | 3 | A | 1-2 | 10-11 | 2.17-2.10 | 47.62 | 50.79 |
| 5v5 | legendary vs amateur | 1 | H | 7-0 | 17-17 | 3.32-2.14 | 50 | 60.80 |
| 5v5 | legendary vs amateur | 2 | H | 8-0 | 14-20 | 3.11-2.51 | 41.18 | 55.37 |
| 5v5 | legendary vs amateur | 3 | H | 8-0 | 23-13 | 4.99-1.97 | 63.89 | 71.66 |
| 5v5 | legendary vs amateur | 1 | A | 10-1 | 27-16 | 7.29-3.51 | 62.79 | 67.52 |
| 5v5 | legendary vs amateur | 2 | A | 10-1 | 23-20 | 6.17-2.58 | 53.49 | 70.49 |
| 5v5 | legendary vs amateur | 3 | A | 10-0 | 32-11 | 7.92-1.75 | 74.42 | 81.92 |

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
| 5v5_world_class_vs_professional_10min_3x1 | 17 **high** / 11.33 | 53.43 **high** / 52.22 **high** | 0.67 / 3 **high** | 0.33 / 0 **low** | 0 / 0 | 87.71 / 85.16 |
| 5v5_professional_vs_world_class_10min_3x1 | 11 / 26.33 **high** | 54.55 **high** / 52.20 **high** | 1 / 1 | 0.67 **high** / 0 **low** | 0 / 0 | 85.67 / 89.00 |
| 5v5_legendary_vs_world_class_10min_3x1 | 16 **high** / 14 **high** | 58.97 **high** / 38.75 **low** | 1.33 / 1.67 | 0 **low** / 0 **low** | 0 / 0 | 88.44 / 88.12 |
| 5v5_world_class_vs_legendary_10min_3x1 | 13.67 **high** / 11.67 | 51.52 **high** / 38.89 **low** | 1.33 / 1 | 0 **low** / 0 **low** | 0 / 0 | 88.09 / 87.11 |
| 5v5_legendary_vs_amateur_10min_3x1 | 18 **high** / 16.67 **high** | 64.74 **high** / 23.87 **low** | 1 / 0.33 | 0 **low** / 0 **low** | 0 / 0 | 85.81 / 86.34 |
| 5v5_amateur_vs_legendary_10min_3x1 | 15.67 **high** / 27.33 **high** | 30.23 **low** / 62.94 **high** | 1.67 / 2.67 **high** | 0 **low** / 0.33 | 0 / 0 | 82.83 / 88.08 |
| 11v11_semi_pro_vs_amateur_10min_3x1 | 5.33 / 9 **high** | 47.78 / 29.73 **low** | 0.67 / 0.67 | 0.33 / 0 **low** | 0 / 0 | 76.02 **low** / 77.62 **low** |
| 11v11_amateur_vs_semi_pro_10min_3x1 | 4 / 13.33 **high** | 17.78 **low** / 37.06 **low** | 0.67 / 0.67 | 0.67 **high** / 0 **low** | 0 / 0 | 77.20 **low** / 76.83 **low** |
| 11v11_professional_vs_semi_pro_10min_3x1 | 5.33 / 11 **high** | 66.90 **high** / 43.02 **low** | 1.67 / 0.33 | 0.67 **high** / 0 **low** | 0 / 0 | 79.75 / 77.60 **low** |
| 11v11_semi_pro_vs_professional_10min_3x1 | 6.67 / 5.33 | 46.92 / 44.44 **low** | 0.67 / 0.67 | 0 **low** / 0.33 | 0 / 0 | 77.21 **low** / 76.72 **low** |
| 11v11_world_class_vs_professional_10min_3x1 | 6.33 / 7 | 58.61 **high** / 58.89 **high** | 1.67 / 1.33 | 0 **low** / 0.67 **high** | 0 / 0 | 75.91 **low** / 74.06 **low** |
| 11v11_professional_vs_world_class_10min_3x1 | 5 / 6 | 38.89 **low** / 65.38 **high** | 1.33 / 1.33 | 0.33 / 0 **low** | 0 / 0 | 76.22 **low** / 73.02 **low** |
| 11v11_legendary_vs_world_class_10min_3x1 | 5 / 4.33 | 40.48 **low** / 61.67 **high** | 1.67 / 1.33 | 0.67 **high** / 0 **low** | 0 / 0 | 75.19 **low** / 75.54 **low** |
| 11v11_world_class_vs_legendary_10min_3x1 | 5.33 / 7.67 **high** | 39.05 **low** / 61.31 **high** | 2.33 **high** / 1.67 | 1 **high** / 0 **low** | 0 / 0 | 80.88 / 77.15 **low** |
| 11v11_legendary_vs_amateur_10min_3x1 | 6.67 / 6.33 | 48.15 / 48.15 | 0.33 / 2.67 **high** | 0 **low** / 0.33 | 0 / 0 | 77.45 **low** / 79.72 |
| 11v11_amateur_vs_legendary_10min_3x1 | 7.33 **high** / 7.33 **high** | 13.69 **low** / 62.50 **high** | 1 / 0.67 | 0.33 / 0 **low** | 0 / 0 | 78.08 / 73.49 **low** |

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
| 1 | `9a4a46c181807e41` | |
| 2 | `bd5604225c65b777` | |
| 3 | `5622e6c41aca69d8` | |

Match meta (mean over seeds): goals_total = 5.33, open_play_minutes = 10.01, open_play_pct_of_ticks = 93.54, shots_total = 28.33, ticks_simulated = 38515.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 3 | **1.83** |
| goals | 3.33 | 2 | **2.67** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 89.85 | 86.18 | **88.01** |
| possession_pct | 52.33 | 47.67 | **50** |
| shots | 17 | 11.33 | **14.17** |
| shots_on_target | 9.33 | 5.67 | **7.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 17 | 11.33 | **14.17** |
| goals_per_shot | 0.18 | 0.23 | **0.20** |
| mean_distance_m | 9.53 | 10.43 | **9.98** |
| outside_box_pct | 6.54 | 27.30 | **16.92** |
| penalties | 0 | 0 | **0** |
| per_10min | 16.99 | 11.33 | **14.16** |
| sot_pct | 53.43 | 52.22 | **52.83** |
| xg | 3.78 | 2.18 | **2.98** |
| xg_per_10min | 3.78 | 2.18 | **2.98** |
| xg_per_shot | 0.23 | 0.20 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 228.5 | 176.2 | **202.4** |
| clearances_per_10min | 5.33 | 4.00 | **4.66** |
| completion.ground_pct | 95.20 | 94.28 | **94.74** |
| completion.lofted_pct | 28.17 | 39.68 | **33.92** |
| completion.switch_pct | 27.78 | 53.33 | **40.56** |
| completion.through_pct | 87.82 | 83.30 | **85.56** |
| completion_pct | 87.71 | 85.16 | **86.43** |
| forward_share_pct | 54.82 | 55.94 | **55.38** |
| ground_share_pct | 55.13 | 51.04 | **53.08** |
| intercepted_pct | 10.08 | 12.85 | **11.46** |
| lofted_share_pct | 7.43 | 8.53 | **7.98** |
| mean_length_m | 11.03 | 12.05 | **11.54** |
| restart_passes_per_10min | 12.66 | 11.99 | **12.32** |
| switch_share_pct | 1.61 | 2.08 | **1.85** |
| through_share_pct | 37.44 | 40.44 | **38.94** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 23.98 | 19.32 | **21.65** |
| interceptions_per_10min | 22.32 | 22.99 | **22.65** |
| tackle_attempts_per_10min | 37.64 | 33.31 | **35.48** |
| tackle_success_pct | 67.84 | 63.33 | **65.59** |
| tackles_won_per_10min | 25.98 | 20.99 | **23.48** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.28 | 0.29 | **0.28** |
| closing_down_median_s | 0.07 | 0.07 | **0.07** |
| closing_down_unpressed_pct | 40.01 | 44.66 | **42.34** |
| pressure_share_pct | 33.23 | 36.14 | **34.68** |
| receptions_per_10min | 209.2 | 262.2 | **235.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 17.35 | 4.32 | **10.83** |
| goals_within_10s_per_10min | 2.33 | 0.67 | **1.50** |
| high_turnovers_won_per_10min | 12.66 | 14.99 | **13.82** |
| shot_pct_of_high_turnovers | 57.61 | 21.46 | **39.53** |
| shots_within_10s_per_10min | 7.66 | 3.00 | **5.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 0.67 | **0.83** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 3 | **1.83** |
| fouls.challenge_per_10min | 0.67 | 3.00 | **1.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 3.00 | **1.83** |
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
| carrier_episodes_per_10min | 17.65 | 21.65 | **19.65** |
| controlled_player_episodes_per_10min | 88.28 | 86.61 | **87.45** |
| episodes_per_10min | 126.9 | 126.9 | **126.9** |
| initiated_per_10min | 61.30 | 65.62 | **63.46** |
| off_ball_episodes_per_10min | 87.61 | 87.61 | **87.61** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 41.67 | 49.13 | **45.40** |
| catches | 2.67 | 3.67 | **3.17** |
| claims_non_save | 1 | 1 | **1** |
| dive.count | 7.67 | 11 | **9.33** |
| dive.down_max_ticks | 43.67 | 42.33 | **43** |
| dive.down_mean_ticks | 22.34 | 19.34 | **20.84** |
| dive.duration_max_ticks | 64.67 | 61.67 | **63.17** |
| dive.duration_mean_ticks | 31.68 | 27.19 | **29.43** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 20.37 | 14.14 | **17.26** |
| dive.live_ball_down.airborne_ticks_per_10min | 74.63 | 99.93 | **87.28** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 87.28 | 110.6 | **98.94** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 12.66 | 34.98 | **23.82** |
| dive.live_ball_down_ticks | 100 | 145.7 | **122.8** |
| dive.live_ball_down_ticks_per_10min | 99.95 | 145.6 | **122.8** |
| dive.per_10min | 7.66 | 10.99 | **9.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 57.66 | 57.64 | **57.65** |
| excursion_mean_s | 0.45 | 0.12 | **0.28** |
| excursions_gt1s_per_10min | 0.33 | 0 | **0.17** |
| gathers | 3.67 | 4.67 | **4.17** |
| goals_conceded | 2 | 3.33 | **2.67** |
| goals_conceded_gk_gt3m_off_line | 1.33 | 2 | **1.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.36 | 2.02 | **1.69** |
| hands.hold_mean_s | 1.68 | 1.51 | **1.59** |
| hands.holds | 2.67 | 4.33 | **3.50** |
| line_dist_at_conceded_shot_mean_m | 3.49 | 2.94 | **3.22** |
| line_dist_max_m | 5.53 | 5.62 | **5.57** |
| line_dist_mean_m | 3.10 | 3.08 | **3.09** |
| parries | 1.67 | 3.67 | **2.67** |
| parry_central_rest_pct | 0 | 8.33 | **4.17** |
| pct_outside_6yd | 0.07 | 0.04 | **0.06** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 1 | 0.67 | **0.83** |
| rush_per_10min | 1.00 | 0.67 | **0.83** |
| saves | 5 | 7.33 | **6.17** |
| tips_over | 0.67 | 0 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 5.78 | 6.25 | **6.02** |
| attacking.anchor_dist_m.forward | 12.81 | 12.91 | **12.86** |
| attacking.anchor_dist_m.goalkeeper | 1.12 | 1.16 | **1.14** |
| attacking.anchor_dist_m.midfielder | 15.01 | 14.97 | **14.99** |
| attacking.anchor_dist_shape_m.defender | 6.28 | 6.35 | **6.31** |
| attacking.anchor_dist_shape_m.forward | 9.41 | 9.56 | **9.48** |
| attacking.anchor_dist_shape_m.midfielder | 9.94 | 9.89 | **9.92** |
| attacking.bbox_area_m2 | 337.5 | 350.6 | **344.1** |
| attacking.bbox_depth_m | 21.81 | 21.14 | **21.48** |
| attacking.bbox_width_m | 15.24 | 16.34 | **15.79** |
| attacking.length_m | 21.81 | 21.14 | **21.48** |
| attacking.nearest_mate_mean_m | 10.69 | 10.89 | **10.79** |
| attacking.nearest_mate_p10_m | 3.63 | 3.71 | **3.67** |
| attacking.pct_of_open_play | 53.21 | 46.79 | **50** |
| attacking.stretch_m | 9.83 | 9.90 | **9.86** |
| attacking.width_m | 15.24 | 16.34 | **15.79** |
| defending.anchor_dist_m.defender | 6.60 | 6.68 | **6.64** |
| defending.anchor_dist_m.forward | 15.43 | 15.82 | **15.63** |
| defending.anchor_dist_m.goalkeeper | 1.31 | 1.31 | **1.31** |
| defending.anchor_dist_m.midfielder | 13.57 | 13.96 | **13.76** |
| defending.anchor_dist_shape_m.defender | 8.01 | 8.08 | **8.04** |
| defending.anchor_dist_shape_m.forward | 9.62 | 10.13 | **9.87** |
| defending.anchor_dist_shape_m.midfielder | 8.70 | 8.84 | **8.77** |
| defending.bbox_area_m2 | 285.5 | 253.7 | **269.6** |
| defending.bbox_depth_m | 17.15 | 16.03 | **16.59** |
| defending.bbox_width_m | 16.23 | 15.84 | **16.03** |
| defending.length_m | 17.15 | 16.03 | **16.59** |
| defending.line_x_std_m | 5.37 | 4.93 | **5.15** |
| defending.line_x_variance_m2 | 46.06 | 40.28 | **43.17** |
| defending.nearest_mate_mean_m | 9.92 | 9.44 | **9.68** |
| defending.nearest_mate_p10_m | 4.01 | 4.00 | **4.01** |
| defending.pct_of_open_play | 46.79 | 53.21 | **50** |
| defending.pct_outfield_behind_ball | 67.54 | 69.20 | **68.37** |
| defending.stretch_m | 8.73 | 8.32 | **8.53** |
| defending.swarm2_pct | 0.72 | 0.47 | **0.60** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.23 | 15.84 | **16.03** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 42.64 | 46.97 | **44.80** |
| counterpress_pct | 61.03 | 51.66 | **56.35** |
| forward_recovery_speed_mps_0_5s | 6.40 | 6.33 | **6.37** |
| forward_sprint_share_0_5s | 58.70 | 57.98 | **58.34** |
| forward_sprint_share_0_5s_7mps | 46.55 | 46.73 | **46.64** |
| forwards_staying_high_mean | 0.84 | 0.83 | **0.83** |
| in_shape_at_turnover_pct | 59.14 | 44.61 | **51.88** |
| mid_recovery_speed_mps_0_5s | 6.32 | 6.43 | **6.37** |
| mid_sprint_share_0_5s | 58.12 | 59.05 | **58.59** |
| mid_sprint_share_0_5s_7mps | 48.87 | 50.07 | **49.47** |
| outfield_stamina_end_permille | 954.3 | 981 | **967.7** |
| pct_outfield_behind_ball_at_3s | 63.19 | 68.23 | **65.71** |
| pct_outfield_behind_ball_at_6s | 61.18 | 70 | **65.59** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 20.45 | 14.02 | **17.23** |
| time_to_shape_s | 0.42 | 0.67 | **0.55** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 25.64 | 28.11 | **26.87** |
| time_to_shape_static_s | 0.53 | 0.71 | **0.62** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 23.45 | 21.04 | **22.25** |
| cluster_pct | 5.39 | 3.78 | **4.59** |
| depth_m | 22.61 | 22.24 | **22.42** |
| forward_options_mean | 0.23 | 0.22 | **0.22** |
| nearest_option_dist_m | 11.71 | 12.57 | **12.14** |
| open_options_mean | 1.13 | 1.18 | **1.16** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 63.37 | 60.65 | **62.01** |
| passes_completed_tracked | 198 | 146 | **172** |
| release_pass_completed_pct | 69.51 | 52.79 | **61.15** |
| releases_per_10min | 25.32 | 23.99 | **24.65** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 4.66 | 4.66 | **4.66** |
| ticks_with_le1_option_pct | 61.04 | 60.09 | **60.56** |
| width_m | 14.78 | 15.83 | **15.31** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 14.30 | 14.44 | **14.37** |
| accel_gt10_pct | 48.66 | 48.87 | **48.77** |
| accel_mean_mps2 | 14.18 | 14.30 | **14.24** |
| class_time_pct.0 | 13.09 | 12.17 | **12.63** |
| class_time_pct.1 | 6.83 | 8.04 | **7.43** |
| class_time_pct.2 | 62.57 | 62.71 | **62.64** |
| class_time_pct.3 | 17.51 | 17.09 | **17.30** |
| dspeed_max_mps_per_tick | 6.55 | 6.64 | **6.59** |
| heading_change_p95_deg_per_tick_gt3mps | 5.15 | 5.13 | **5.14** |
| heading_change_pct.0_10 | 97.29 | 97.29 | **97.29** |
| heading_change_pct.10_45 | 2.69 | 2.70 | **2.69** |
| heading_change_pct.45_90 | 0.01 | 0.02 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 16.09 | 15.29 | **15.69** |
| lateral_accel_mean_mps2 | 9.60 | 9.57 | **9.58** |
| reversals_per_player_min | 0.01 | 0.02 | **0.02** |
| side_flips_by_class.0_per_player_min | 117.7 | 115.8 | **116.8** |
| side_flips_by_class.0_share_pct | 43.35 | 40.58 | **41.96** |
| side_flips_by_class.1_per_player_min | 31.22 | 36.85 | **34.04** |
| side_flips_by_class.1_share_pct | 6.00 | 8.54 | **7.27** |
| side_flips_by_class.2_per_player_min | 23.24 | 23.37 | **23.31** |
| side_flips_by_class.2_share_pct | 40.88 | 42.27 | **41.58** |
| side_flips_by_class.3_per_player_min | 19.83 | 17.55 | **18.69** |
| side_flips_by_class.3_share_pct | 9.76 | 8.62 | **9.19** |
| side_flips_cause.desired_per_player_min | 16.78 | 15.27 | **16.02** |
| side_flips_cause.filter_per_player_min | 15.29 | 15.75 | **15.52** |
| side_flips_cause.limiter_per_player_min | 1.31 | 1.67 | **1.49** |
| side_flips_cause.sampler_per_player_min | 2.17 | 2.01 | **2.09** |
| side_flips_per_player_min | 35.56 | 34.71 | **35.13** |
| side_flips_schmitt_per_player_min | 46.20 | 45.56 | **45.88** |
| side_flips_speed_ge3_per_player_min | 45.95 | 44.54 | **45.25** |
| side_flips_speed_lt3_per_player_min | 14.23 | 13.83 | **14.03** |
| speed_oscillation_pct | 5.78 | 5.83 | **5.80** |
| turn_rate_mean_deg_per_s | 122.0 | 120.9 | **121.5** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.15 | 0.15 | **0.15** |
| any.depth_mean_m | 0.13 | 0.13 | **0.13** |
| any.events_per_min | 0.13 | 0.13 | **0.13** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.17 | 0.17 | **0.17** |
| any.ticks_per_min | 0.17 | 0.17 | **0.17** |
| correction_vel_corrected_p50_mps | 0.38 | 0.39 | **0.38** |
| correction_vel_corrected_p99_mps | 12.43 | 12.48 | **12.46** |
| correction_vel_corrected_pct | 0.12 | 0.12 | **0.12** |
| correction_vel_max_mps | 14.61 | 14.33 | **14.47** |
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
| teammate.depth_max_m | 0.07 | 0.07 | **0.07** |
| teammate.depth_mean_m | 0.06 | 0.07 | **0.06** |
| teammate.events_per_min | 0.07 | 0.07 | **0.07** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.10 | 0.07 | **0.08** |
| teammate.ticks_per_min | 0.10 | 0.07 | **0.08** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 14.67 | 14.67 | **14.67** |
| depth.mean_cm | 19.38 | 19.38 | **19.38** |
| depth.restart_onset_episodes_per_10min | 1.33 | 1.33 | **1.33** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1.33 | 1.33 | **1.33** |
| depth.ticks_gt5cm_per_10min | 1.67 | 1.67 | **1.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 36.93 | 37.15 | **37.04** |
| dual_chaser_pct_of_loose | 22.75 | 21.36 | **22.06** |
| dual_chaser_ticks_per_min | 437.7 | 411.0 | **424.3** |
| engagers3_pct_of_carrier_ticks | 0.06 | 0.10 | **0.08** |
| engagers3_ticks_per_min | 0.50 | 0.87 | **0.68** |
| mark_steal_per_defender_min | 0.30 | 0.24 | **0.27** |
| max_simultaneous_chasers | 4.67 | 4.67 | **4.67** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 10 | 8.67 | **9.33** |
| headers_clear | 1 | 0.67 | **0.83** |
| headers_pass | 7 | 7.33 | **7.17** |
| headers_shot | 2 | 0.67 | **1.33** |
| jumps_gk | 6.67 | 6.33 | **6.50** |
| jumps_outfield | 22.33 | 20 | **21.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 21.48 | 16.59 | 31-46 |
| width_m | 15.79 | 16.03 | 35-48 |
| stretch_m | 9.86 | 8.53 | 7-16 |
| nearest_mate_mean_m | 10.79 | 9.68 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.67 | 4.01 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `02c38bf4c5b27557` | |
| 2 | `62db16d4bbea5ec2` | |
| 3 | `464bc5dd7ada935e` | |

Match meta (mean over seeds): goals_total = 7.33, open_play_minutes = 10, open_play_pct_of_ticks = 91.90, shots_total = 37.33, ticks_simulated = 39176

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 1 | **1** |
| goals | 2.33 | 5 | **3.67** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 86.41 | 89.94 | **88.18** |
| possession_pct | 43.48 | 56.52 | **50** |
| shots | 11 | 26.33 | **18.67** |
| shots_on_target | 6 | 13.33 | **9.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 11 | 26.33 | **18.67** |
| goals_per_shot | 0.21 | 0.20 | **0.20** |
| mean_distance_m | 10.21 | 9.59 | **9.90** |
| outside_box_pct | 24.24 | 12.85 | **18.55** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 11 | 26.33 | **18.67** |
| sot_pct | 54.55 | 52.20 | **53.37** |
| xg | 2.34 | 5.96 | **4.15** |
| xg_per_10min | 2.34 | 5.96 | **4.15** |
| xg_per_shot | 0.21 | 0.23 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 166.3 | 225.3 | **195.8** |
| clearances_per_10min | 3.67 | 3 | **3.33** |
| completion.ground_pct | 94.27 | 94.37 | **94.32** |
| completion.lofted_pct | 37.51 | 50.31 | **43.91** |
| completion.switch_pct | 80 | 55.56 | **67.78** |
| completion.through_pct | 89.13 | 89.61 | **89.37** |
| completion_pct | 85.67 | 89.00 | **87.33** |
| forward_share_pct | 60.08 | 49.52 | **54.80** |
| ground_share_pct | 47.86 | 57.95 | **52.91** |
| intercepted_pct | 12.01 | 8.06 | **10.04** |
| lofted_share_pct | 11.43 | 8.61 | **10.02** |
| mean_length_m | 11.84 | 11.46 | **11.65** |
| restart_passes_per_10min | 14 | 13 | **13.50** |
| switch_share_pct | 1.71 | 1.04 | **1.37** |
| through_share_pct | 40.71 | 33.43 | **37.07** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 14 | 20.67 | **17.33** |
| interceptions_per_10min | 18 | 20 | **19** |
| tackle_attempts_per_10min | 32.67 | 31.33 | **32** |
| tackle_success_pct | 49.19 | 76.89 | **63.04** |
| tackles_won_per_10min | 16.33 | 23.67 | **20** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.30 | 0.33 | **0.32** |
| closing_down_median_s | 0.07 | 0.08 | **0.08** |
| closing_down_unpressed_pct | 42.07 | 38.90 | **40.49** |
| pressure_share_pct | 37.78 | 28.34 | **33.06** |
| receptions_per_10min | 257.7 | 196 | **226.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 8.89 | 15.73 | **12.31** |
| goals_within_10s_per_10min | 0.67 | 2.67 | **1.67** |
| high_turnovers_won_per_10min | 8 | 17.33 | **12.67** |
| shot_pct_of_high_turnovers | 35 | 45.69 | **40.35** |
| shots_within_10s_per_10min | 2.67 | 9.67 | **6.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.33 | **0.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 1 | **1** |
| fouls.challenge_per_10min | 0.67 | 0.67 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1 | 1 | **1** |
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
| carrier_episodes_per_10min | 16 | 21 | **18.50** |
| controlled_player_episodes_per_10min | 83.33 | 91 | **87.17** |
| episodes_per_10min | 126.7 | 126.7 | **126.7** |
| initiated_per_10min | 59.33 | 67.33 | **63.33** |
| off_ball_episodes_per_10min | 89.67 | 89.67 | **89.67** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 39.18 | 57.14 | **48.16** |
| catches | 4.67 | 3.33 | **4** |
| claims_non_save | 0.67 | 0 | **0.33** |
| dive.count | 18.33 | 7 | **12.67** |
| dive.down_max_ticks | 39.33 | 27 | **33.17** |
| dive.down_mean_ticks | 16.12 | 19.87 | **17.99** |
| dive.duration_max_ticks | 57.67 | 32.33 | **45** |
| dive.duration_mean_ticks | 27.94 | 25.81 | **26.88** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 14.10 | 22.54 | **18.32** |
| dive.live_ball_down.airborne_ticks_per_10min | 202.3 | 53.67 | **128** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 246.3 | 61.67 | **154** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 34.67 | 13.67 | **24.17** |
| dive.live_ball_down_ticks | 281 | 75.33 | **178.2** |
| dive.live_ball_down_ticks_per_10min | 281 | 75.33 | **178.2** |
| dive.per_10min | 18.33 | 7 | **12.67** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 53.16 | 55.70 | **54.43** |
| excursion_mean_s | 0.08 | 0.63 | **0.36** |
| excursions_gt1s_per_10min | 0 | 0.33 | **0.17** |
| gathers | 5.33 | 3.33 | **4.33** |
| goals_conceded | 5 | 2.33 | **3.67** |
| goals_conceded_gk_gt3m_off_line | 2.33 | 2 | **2.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.23 | 1.66 | **1.94** |
| hands.hold_mean_s | 1.59 | 1.47 | **1.53** |
| hands.holds | 5.33 | 3.33 | **4.33** |
| line_dist_at_conceded_shot_mean_m | 3.18 | 2.92 | **3.05** |
| line_dist_max_m | 5.52 | 5.97 | **5.74** |
| line_dist_mean_m | 3.02 | 3.13 | **3.08** |
| parries | 5 | 2 | **3.50** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.01 | 0.11 | **0.06** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 0.33 | 0.67 | **0.50** |
| rush_per_10min | 0.33 | 0.67 | **0.50** |
| saves | 12 | 5.33 | **8.67** |
| tips_over | 2.33 | 0 | **1.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 5.99 | 6.14 | **6.06** |
| attacking.anchor_dist_m.forward | 13.95 | 11.89 | **12.92** |
| attacking.anchor_dist_m.goalkeeper | 1.18 | 1.12 | **1.15** |
| attacking.anchor_dist_m.midfielder | 14.69 | 15.33 | **15.01** |
| attacking.anchor_dist_shape_m.defender | 6.28 | 6.60 | **6.44** |
| attacking.anchor_dist_shape_m.forward | 9.18 | 9.14 | **9.16** |
| attacking.anchor_dist_shape_m.midfielder | 9.55 | 9.85 | **9.70** |
| attacking.bbox_area_m2 | 348.9 | 372.0 | **360.4** |
| attacking.bbox_depth_m | 20.65 | 22.98 | **21.81** |
| attacking.bbox_width_m | 16.36 | 15.96 | **16.16** |
| attacking.length_m | 20.65 | 22.98 | **21.81** |
| attacking.nearest_mate_mean_m | 10.81 | 11.10 | **10.96** |
| attacking.nearest_mate_p10_m | 3.94 | 3.51 | **3.73** |
| attacking.pct_of_open_play | 44.69 | 55.31 | **50** |
| attacking.stretch_m | 9.77 | 10.37 | **10.07** |
| attacking.width_m | 16.36 | 15.96 | **16.16** |
| defending.anchor_dist_m.defender | 7.00 | 6.54 | **6.77** |
| defending.anchor_dist_m.forward | 17.76 | 14.21 | **15.98** |
| defending.anchor_dist_m.goalkeeper | 1.38 | 1.27 | **1.33** |
| defending.anchor_dist_m.midfielder | 14.56 | 12.80 | **13.68** |
| defending.anchor_dist_shape_m.defender | 8.67 | 7.58 | **8.12** |
| defending.anchor_dist_shape_m.forward | 10.38 | 8.72 | **9.55** |
| defending.anchor_dist_shape_m.midfielder | 8.92 | 7.80 | **8.36** |
| defending.bbox_area_m2 | 236.4 | 318.0 | **277.2** |
| defending.bbox_depth_m | 14.54 | 18.97 | **16.76** |
| defending.bbox_width_m | 15.95 | 16.28 | **16.12** |
| defending.length_m | 14.54 | 18.97 | **16.76** |
| defending.line_x_std_m | 4.49 | 5.78 | **5.13** |
| defending.line_x_variance_m2 | 34.04 | 52.56 | **43.30** |
| defending.nearest_mate_mean_m | 9.10 | 10.50 | **9.80** |
| defending.nearest_mate_p10_m | 3.73 | 4.25 | **3.99** |
| defending.pct_of_open_play | 55.31 | 44.69 | **50** |
| defending.pct_outfield_behind_ball | 66.49 | 69.12 | **67.81** |
| defending.stretch_m | 7.99 | 9.25 | **8.62** |
| defending.swarm2_pct | 1.06 | 0.51 | **0.79** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.95 | 16.28 | **16.12** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 43 | 35.33 | **39.17** |
| counterpress_pct | 42.57 | 66.05 | **54.31** |
| forward_recovery_speed_mps_0_5s | 6.21 | 6.27 | **6.24** |
| forward_sprint_share_0_5s | 56.43 | 56.33 | **56.38** |
| forward_sprint_share_0_5s_7mps | 43.12 | 44.06 | **43.59** |
| forwards_staying_high_mean | 0.85 | 0.77 | **0.81** |
| in_shape_at_turnover_pct | 47.14 | 54.78 | **50.96** |
| mid_recovery_speed_mps_0_5s | 6.14 | 6.16 | **6.15** |
| mid_sprint_share_0_5s | 54.95 | 55.58 | **55.27** |
| mid_sprint_share_0_5s_7mps | 44.19 | 45.84 | **45.01** |
| outfield_stamina_end_permille | 988.8 | 969.8 | **979.3** |
| pct_outfield_behind_ball_at_3s | 66.36 | 69.65 | **68.00** |
| pct_outfield_behind_ball_at_6s | 63.37 | 70.58 | **66.97** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 13.16 | 18.89 | **16.02** |
| time_to_shape_s | 0.63 | 0.45 | **0.54** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 29.83 | 30.13 | **29.98** |
| time_to_shape_static_s | 0.72 | 0.40 | **0.56** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.80 | 25.31 | **22.06** |
| cluster_pct | 4.08 | 5.55 | **4.82** |
| depth_m | 21.73 | 24.00 | **22.87** |
| forward_options_mean | 0.26 | 0.17 | **0.22** |
| nearest_option_dist_m | 12.84 | 12.36 | **12.60** |
| open_options_mean | 1.20 | 1.04 | **1.12** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 60.89 | 63.08 | **61.98** |
| passes_completed_tracked | 138 | 196 | **167** |
| release_pass_completed_pct | 66.51 | 67.54 | **67.03** |
| releases_per_10min | 14.67 | 24.67 | **19.67** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 2 | 4.67 | **3.33** |
| ticks_with_le1_option_pct | 59.56 | 67.01 | **63.29** |
| width_m | 15.90 | 15.15 | **15.53** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 14.70 | 14.31 | **14.50** |
| accel_gt10_pct | 50.37 | 48.23 | **49.30** |
| accel_mean_mps2 | 14.57 | 14.21 | **14.39** |
| class_time_pct.0 | 11.89 | 13.50 | **12.70** |
| class_time_pct.1 | 8.61 | 6.21 | **7.41** |
| class_time_pct.2 | 62.90 | 61.58 | **62.24** |
| class_time_pct.3 | 16.60 | 18.71 | **17.65** |
| dspeed_max_mps_per_tick | 6.75 | 6.41 | **6.58** |
| heading_change_p95_deg_per_tick_gt3mps | 5.12 | 5.14 | **5.13** |
| heading_change_pct.0_10 | 97.23 | 97.32 | **97.27** |
| heading_change_pct.10_45 | 2.76 | 2.67 | **2.71** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 14.99 | 15.26 | **15.13** |
| lateral_accel_mean_mps2 | 9.59 | 9.68 | **9.64** |
| reversals_per_player_min | 0.03 | 0.01 | **0.02** |
| side_flips_by_class.0_per_player_min | 111.2 | 115.5 | **113.3** |
| side_flips_by_class.0_share_pct | 38.25 | 44.07 | **41.16** |
| side_flips_by_class.1_per_player_min | 35.32 | 29.76 | **32.54** |
| side_flips_by_class.1_share_pct | 8.80 | 5.22 | **7.01** |
| side_flips_by_class.2_per_player_min | 24.52 | 23.91 | **24.22** |
| side_flips_by_class.2_share_pct | 44.50 | 41.68 | **43.09** |
| side_flips_by_class.3_per_player_min | 17.65 | 17.05 | **17.35** |
| side_flips_by_class.3_share_pct | 8.44 | 9.03 | **8.74** |
| side_flips_cause.desired_per_player_min | 15.12 | 16.78 | **15.95** |
| side_flips_cause.filter_per_player_min | 16.13 | 14.61 | **15.37** |
| side_flips_cause.limiter_per_player_min | 1.48 | 1.72 | **1.60** |
| side_flips_cause.sampler_per_player_min | 1.91 | 2.24 | **2.07** |
| side_flips_per_player_min | 34.64 | 35.35 | **34.99** |
| side_flips_schmitt_per_player_min | 45.59 | 45.07 | **45.33** |
| side_flips_speed_ge3_per_player_min | 43.91 | 46.27 | **45.09** |
| side_flips_speed_lt3_per_player_min | 14.50 | 13.66 | **14.08** |
| speed_oscillation_pct | 5.81 | 5.77 | **5.79** |
| turn_rate_mean_deg_per_s | 122.9 | 121.2 | **122.0** |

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
| correction_vel_corrected_p50_mps | 0.37 | 0.39 | **0.38** |
| correction_vel_corrected_p99_mps | 12.99 | 12.37 | **12.68** |
| correction_vel_corrected_pct | 0.13 | 0.13 | **0.13** |
| correction_vel_max_mps | 13.25 | 13.06 | **13.16** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.07 | 0.08 | **0.08** |
| opponent.depth_max_m | 0 | 0 | **0** |
| opponent.depth_mean_m | 0 | 0 | **0** |
| opponent.events_per_min | 0 | 0 | **0** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0 | 0 | **0** |
| teammate.depth_max_m | 0 | 0.07 | **0.04** |
| teammate.depth_mean_m | 0 | 0.07 | **0.04** |
| teammate.events_per_min | 0 | 0.03 | **0.02** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.03 | **0.02** |
| teammate.ticks_per_min | 0 | 0.03 | **0.02** |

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
| cruise_over72_pct | 36.52 | 33.87 | **35.20** |
| dual_chaser_pct_of_loose | 23.40 | 20.94 | **22.17** |
| dual_chaser_ticks_per_min | 452.2 | 404.6 | **428.4** |
| engagers3_pct_of_carrier_ticks | 0.17 | 0.07 | **0.12** |
| engagers3_ticks_per_min | 1.50 | 0.50 | **1** |
| mark_steal_per_defender_min | 0.32 | 0.14 | **0.23** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 7.33 | 14.33 | **10.83** |
| headers_clear | 0.67 | 1 | **0.83** |
| headers_pass | 6.33 | 9 | **7.67** |
| headers_shot | 0.33 | 4.33 | **2.33** |
| jumps_gk | 15 | 4 | **9.50** |
| jumps_outfield | 30.33 | 27.33 | **28.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 21.81 | 16.76 | 31-46 |
| width_m | 16.16 | 16.12 | 35-48 |
| stretch_m | 10.07 | 8.62 | 7-16 |
| nearest_mate_mean_m | 10.96 | 9.80 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.73 | 3.99 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 legendary vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `d33c6dc4a329ebcd` | |
| 2 | `1f6788560561d12c` | |
| 3 | `7bdd386fa413039a` | |

Match meta (mean over seeds): goals_total = 7.67, open_play_minutes = 10.03, open_play_pct_of_ticks = 91.98, shots_total = 30, ticks_simulated = 39265

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 1.67 | **1.50** |
| goals | 4.33 | 3.33 | **3.83** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 90.71 | 90.34 | **90.53** |
| possession_pct | 50.31 | 49.69 | **50** |
| shots | 16 | 14 | **15** |
| shots_on_target | 9.33 | 6 | **7.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 16 | 14 | **15** |
| goals_per_shot | 0.27 | 0.21 | **0.24** |
| mean_distance_m | 9.66 | 9.72 | **9.69** |
| outside_box_pct | 7.22 | 18.33 | **12.78** |
| penalties | 0 | 0 | **0** |
| per_10min | 15.96 | 13.96 | **14.96** |
| sot_pct | 58.97 | 38.75 | **48.86** |
| xg | 3.50 | 3.16 | **3.33** |
| xg_per_10min | 3.49 | 3.15 | **3.32** |
| xg_per_shot | 0.22 | 0.22 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 199.8 | 212.8 | **206.3** |
| clearances_per_10min | 4.99 | 4.98 | **4.99** |
| completion.ground_pct | 96.79 | 95.52 | **96.16** |
| completion.lofted_pct | 38.66 | 36.44 | **37.55** |
| completion.switch_pct | 16.67 | 63.33 | **40** |
| completion.through_pct | 89.77 | 89.07 | **89.42** |
| completion_pct | 88.44 | 88.12 | **88.28** |
| forward_share_pct | 53.63 | 55.14 | **54.39** |
| ground_share_pct | 54.15 | 51.98 | **53.07** |
| intercepted_pct | 9.85 | 10.17 | **10.01** |
| lofted_share_pct | 10.06 | 8.25 | **9.16** |
| mean_length_m | 11.35 | 11.66 | **11.51** |
| restart_passes_per_10min | 11.97 | 12.97 | **12.47** |
| switch_share_pct | 0.96 | 1.90 | **1.43** |
| through_share_pct | 35.79 | 39.76 | **37.78** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 15.30 | 16.63 | **15.96** |
| interceptions_per_10min | 21.62 | 19.95 | **20.78** |
| tackle_attempts_per_10min | 31.58 | 35.24 | **33.41** |
| tackle_success_pct | 70.33 | 62.74 | **66.53** |
| tackles_won_per_10min | 21.94 | 21.94 | **21.94** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.29 | 0.34 | **0.32** |
| closing_down_median_s | 0.07 | 0.04 | **0.06** |
| closing_down_unpressed_pct | 48.40 | 48.05 | **48.22** |
| pressure_share_pct | 28.74 | 29.37 | **29.05** |
| receptions_per_10min | 243.7 | 231.4 | **237.6** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 13.68 | 19.05 | **16.36** |
| goals_within_10s_per_10min | 1.99 | 1.33 | **1.66** |
| high_turnovers_won_per_10min | 14.30 | 7.98 | **11.14** |
| shot_pct_of_high_turnovers | 31.79 | 44.76 | **38.28** |
| shots_within_10s_per_10min | 5.32 | 3.66 | **4.49** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 0.67 | **0.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 1.67 | **1.50** |
| fouls.challenge_per_10min | 1.33 | 1.66 | **1.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 1.66 | **1.50** |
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
| carrier_episodes_per_10min | 16.30 | 18.95 | **17.62** |
| controlled_player_episodes_per_10min | 77.47 | 80.46 | **78.96** |
| episodes_per_10min | 108.7 | 108.7 | **108.7** |
| initiated_per_10min | 52.52 | 56.20 | **54.36** |
| off_ball_episodes_per_10min | 73.48 | 73.48 | **73.48** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 75.56 | 43.43 | **59.49** |
| catches | 3.67 | 3.67 | **3.67** |
| claims_non_save | 1 | 0.33 | **0.67** |
| dive.count | 8.33 | 11.33 | **9.83** |
| dive.down_max_ticks | 45.67 | 44.67 | **45.17** |
| dive.down_mean_ticks | 24.27 | 20.48 | **22.37** |
| dive.duration_max_ticks | 67.67 | 66.67 | **67.17** |
| dive.duration_mean_ticks | 39.53 | 30.73 | **35.13** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 20 | 27.29 | **23.64** |
| dive.live_ball_down.airborne_ticks_per_10min | 81.75 | 98.42 | **90.08** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 102.4 | 113.7 | **108.0** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 12.62 | 9.96 | **11.29** |
| dive.live_ball_down_ticks | 115.3 | 124 | **119.7** |
| dive.live_ball_down_ticks_per_10min | 115.0 | 123.7 | **119.3** |
| dive.per_10min | 8.31 | 11.30 | **9.80** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 77.43 | 63.20 | **70.32** |
| excursion_mean_s | 0.18 | 0.13 | **0.15** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 4.67 | 4 | **4.33** |
| goals_conceded | 3.33 | 4.33 | **3.83** |
| goals_conceded_gk_gt3m_off_line | 2.33 | 2.67 | **2.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.50 | 1.30 | **1.90** |
| hands.hold_mean_s | 1.35 | 1.14 | **1.24** |
| hands.holds | 4.33 | 4 | **4.17** |
| line_dist_at_conceded_shot_mean_m | 2.34 | 3.65 | **2.99** |
| line_dist_max_m | 5.70 | 5.48 | **5.59** |
| line_dist_mean_m | 3.06 | 3.10 | **3.08** |
| parries | 1 | 2.33 | **1.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.03 | 0.04 | **0.04** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.33 | 0.67 | **0.50** |
| rush_per_10min | 0.33 | 0.66 | **0.50** |
| saves | 5.33 | 6.67 | **6** |
| tips_over | 0.67 | 0.67 | **0.67** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 5.83 | 5.87 | **5.85** |
| attacking.anchor_dist_m.forward | 12.51 | 12.74 | **12.63** |
| attacking.anchor_dist_m.goalkeeper | 1.14 | 1.13 | **1.13** |
| attacking.anchor_dist_m.midfielder | 14.70 | 13.76 | **14.23** |
| attacking.anchor_dist_shape_m.defender | 6.08 | 6.33 | **6.20** |
| attacking.anchor_dist_shape_m.forward | 9.08 | 9.05 | **9.07** |
| attacking.anchor_dist_shape_m.midfielder | 9.86 | 8.62 | **9.24** |
| attacking.bbox_area_m2 | 349.0 | 354.6 | **351.8** |
| attacking.bbox_depth_m | 21.66 | 21.75 | **21.70** |
| attacking.bbox_width_m | 15.77 | 15.86 | **15.81** |
| attacking.length_m | 21.66 | 21.75 | **21.70** |
| attacking.nearest_mate_mean_m | 10.88 | 10.91 | **10.90** |
| attacking.nearest_mate_p10_m | 3.82 | 3.64 | **3.73** |
| attacking.pct_of_open_play | 49.67 | 50.33 | **50** |
| attacking.stretch_m | 9.88 | 9.93 | **9.91** |
| attacking.width_m | 15.77 | 15.86 | **15.81** |
| defending.anchor_dist_m.defender | 6.85 | 6.46 | **6.66** |
| defending.anchor_dist_m.forward | 15.27 | 15.10 | **15.18** |
| defending.anchor_dist_m.goalkeeper | 1.33 | 1.32 | **1.33** |
| defending.anchor_dist_m.midfielder | 13.08 | 12.59 | **12.83** |
| defending.anchor_dist_shape_m.defender | 8.19 | 7.80 | **7.99** |
| defending.anchor_dist_shape_m.forward | 9.54 | 9.55 | **9.55** |
| defending.anchor_dist_shape_m.midfielder | 8.03 | 7.52 | **7.78** |
| defending.bbox_area_m2 | 265.5 | 270.4 | **268.0** |
| defending.bbox_depth_m | 16.52 | 16.93 | **16.73** |
| defending.bbox_width_m | 15.90 | 15.69 | **15.80** |
| defending.length_m | 16.52 | 16.93 | **16.73** |
| defending.line_x_std_m | 5.15 | 5.25 | **5.20** |
| defending.line_x_variance_m2 | 44.34 | 44.85 | **44.59** |
| defending.nearest_mate_mean_m | 9.66 | 9.71 | **9.68** |
| defending.nearest_mate_p10_m | 4.01 | 4.12 | **4.07** |
| defending.pct_of_open_play | 50.33 | 49.67 | **50** |
| defending.pct_outfield_behind_ball | 67.20 | 66.88 | **67.04** |
| defending.stretch_m | 8.50 | 8.54 | **8.52** |
| defending.swarm2_pct | 0.67 | 0.98 | **0.82** |
| defending.swarm3_pct | 0 | 0.00 | **0.00** |
| defending.width_m | 15.90 | 15.69 | **15.80** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 38.57 | 39.90 | **39.24** |
| counterpress_pct | 52.35 | 55.05 | **53.70** |
| forward_recovery_speed_mps_0_5s | 6.23 | 6.44 | **6.34** |
| forward_sprint_share_0_5s | 55.91 | 58.89 | **57.40** |
| forward_sprint_share_0_5s_7mps | 45.20 | 48.20 | **46.70** |
| forwards_staying_high_mean | 0.79 | 0.84 | **0.82** |
| in_shape_at_turnover_pct | 66.99 | 62.35 | **64.67** |
| mid_recovery_speed_mps_0_5s | 6.09 | 6.35 | **6.22** |
| mid_sprint_share_0_5s | 55.89 | 58.43 | **57.16** |
| mid_sprint_share_0_5s_7mps | 46.61 | 48.52 | **47.56** |
| outfield_stamina_end_permille | 922.2 | 942.2 | **932.2** |
| pct_outfield_behind_ball_at_3s | 66.92 | 59.58 | **63.25** |
| pct_outfield_behind_ball_at_6s | 65.83 | 67.82 | **66.83** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 15.56 | 18.84 | **17.20** |
| time_to_shape_s | 0.40 | 0.48 | **0.44** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 24.24 | 28.91 | **26.57** |
| time_to_shape_static_s | 0.51 | 0.42 | **0.47** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.68 | 21.40 | **21.54** |
| cluster_pct | 3.70 | 5.40 | **4.55** |
| depth_m | 22.85 | 22.36 | **22.61** |
| forward_options_mean | 0.24 | 0.22 | **0.23** |
| nearest_option_dist_m | 12.27 | 12.22 | **12.24** |
| open_options_mean | 1.22 | 1.21 | **1.22** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 69.80 | 69.64 | **69.72** |
| passes_completed_tracked | 172.3 | 184.3 | **178.3** |
| release_pass_completed_pct | 75.19 | 74.17 | **74.68** |
| releases_per_10min | 22.28 | 19.62 | **20.95** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 3.99 | 5.65 | **4.82** |
| ticks_with_le1_option_pct | 58.77 | 61.63 | **60.20** |
| width_m | 15.03 | 14.83 | **14.93** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 14.36 | 14.50 | **14.43** |
| accel_gt10_pct | 48.97 | 49.02 | **48.99** |
| accel_mean_mps2 | 14.22 | 14.37 | **14.30** |
| class_time_pct.0 | 12.89 | 12.62 | **12.75** |
| class_time_pct.1 | 7.19 | 7.24 | **7.21** |
| class_time_pct.2 | 62.29 | 62.48 | **62.38** |
| class_time_pct.3 | 17.63 | 17.67 | **17.65** |
| dspeed_max_mps_per_tick | 6.65 | 6.50 | **6.58** |
| heading_change_p95_deg_per_tick_gt3mps | 5.11 | 5.10 | **5.11** |
| heading_change_pct.0_10 | 97.19 | 97.23 | **97.21** |
| heading_change_pct.10_45 | 2.80 | 2.76 | **2.78** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0 | **0.00** |
| heading_sign_flips_per_player_min | 15.71 | 16.14 | **15.93** |
| lateral_accel_mean_mps2 | 9.53 | 9.52 | **9.53** |
| reversals_per_player_min | 0.01 | 0 | **0.01** |
| side_flips_by_class.0_per_player_min | 119.1 | 119.6 | **119.3** |
| side_flips_by_class.0_share_pct | 42.44 | 41.29 | **41.86** |
| side_flips_by_class.1_per_player_min | 34.39 | 34.70 | **34.55** |
| side_flips_by_class.1_share_pct | 6.83 | 6.86 | **6.84** |
| side_flips_by_class.2_per_player_min | 24.37 | 25.76 | **25.06** |
| side_flips_by_class.2_share_pct | 41.95 | 44.02 | **42.99** |
| side_flips_by_class.3_per_player_min | 17.99 | 16.24 | **17.11** |
| side_flips_by_class.3_share_pct | 8.78 | 7.84 | **8.31** |
| side_flips_cause.desired_per_player_min | 16.79 | 16.94 | **16.86** |
| side_flips_cause.filter_per_player_min | 16.07 | 15.98 | **16.02** |
| side_flips_cause.limiter_per_player_min | 1.32 | 1.48 | **1.40** |
| side_flips_cause.sampler_per_player_min | 1.99 | 2.18 | **2.08** |
| side_flips_per_player_min | 36.17 | 36.57 | **36.37** |
| side_flips_schmitt_per_player_min | 45.54 | 47.07 | **46.30** |
| side_flips_speed_ge3_per_player_min | 46.38 | 46.52 | **46.45** |
| side_flips_speed_lt3_per_player_min | 14.90 | 15.38 | **15.14** |
| speed_oscillation_pct | 5.82 | 5.92 | **5.87** |
| turn_rate_mean_deg_per_s | 122.5 | 121.2 | **121.9** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.01 | 0.01 | **0.01** |
| any.depth_mean_m | 0.00 | 0.00 | **0.00** |
| any.events_per_min | 0.13 | 0.13 | **0.13** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.23 | 0.23 | **0.23** |
| any.ticks_per_min | 0.33 | 0.33 | **0.33** |
| correction_vel_corrected_p50_mps | 0.39 | 0.42 | **0.40** |
| correction_vel_corrected_p99_mps | 12.99 | 12.58 | **12.78** |
| correction_vel_corrected_pct | 0.12 | 0.13 | **0.12** |
| correction_vel_max_mps | 14.40 | 14.13 | **14.27** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.07 | 0.08 | **0.08** |
| opponent.depth_max_m | 0.01 | 0.01 | **0.01** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.07 | 0.07 | **0.07** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0.20 | 0.20 | **0.20** |
| opponent.ticks_per_min | 0.33 | 0.33 | **0.33** |
| teammate.depth_max_m | 0.01 | 0 | **0.00** |
| teammate.depth_mean_m | 0.00 | 0 | **0.00** |
| teammate.events_per_min | 0.07 | 0 | **0.03** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.23 | 0 | **0.12** |
| teammate.ticks_per_min | 0.33 | 0 | **0.17** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 5 | 5 | **5** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 0.78 | 0.78 | **0.78** |
| depth.mean_cm | 1.36 | 1.36 | **1.36** |
| depth.onset_closing_speed_mean_mps | 3.09 | 3.09 | **3.09** |
| depth.onset_closing_speed_shallow_mean_mps | 3.09 | 3.09 | **3.09** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 36.45 | 36.76 | **36.61** |
| dual_chaser_pct_of_loose | 22.49 | 23.21 | **22.85** |
| dual_chaser_ticks_per_min | 444.7 | 459.1 | **451.9** |
| engagers3_pct_of_carrier_ticks | 0.09 | 0.23 | **0.16** |
| engagers3_ticks_per_min | 0.73 | 1.86 | **1.30** |
| mark_steal_per_defender_min | 0.45 | 0.11 | **0.28** |
| max_simultaneous_chasers | 4.67 | 4.33 | **4.50** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 11.33 | 14 | **12.67** |
| headers_clear | 0.67 | 1.67 | **1.17** |
| headers_pass | 7.67 | 9.33 | **8.50** |
| headers_shot | 3 | 3 | **3** |
| jumps_gk | 7.33 | 7.33 | **7.33** |
| jumps_outfield | 26.67 | 28 | **27.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 21.70 | 16.73 | 31-46 |
| width_m | 15.81 | 15.80 | 35-48 |
| stretch_m | 9.91 | 8.52 | 7-16 |
| nearest_mate_mean_m | 10.90 | 9.68 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.73 | 4.07 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 world_class vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `d02b8ef890e3a3fc` | |
| 2 | `2bbd650b63cf454c` | |
| 3 | `101c2fb96e1f2e34` | |

Match meta (mean over seeds): goals_total = 4.33, open_play_minutes = 10.01, open_play_pct_of_ticks = 94.52, shots_total = 25.33, ticks_simulated = 38129.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 1 | **1.17** |
| goals | 2.67 | 1.67 | **2.17** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 88.62 | 88.15 | **88.38** |
| possession_pct | 48.99 | 51.01 | **50** |
| shots | 13.67 | 11.67 | **12.67** |
| shots_on_target | 7.33 | 4.67 | **6** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 13.67 | 11.67 | **12.67** |
| goals_per_shot | 0.17 | 0.14 | **0.16** |
| mean_distance_m | 10.80 | 9.43 | **10.12** |
| outside_box_pct | 31.31 | 2.22 | **16.77** |
| penalties | 0 | 0 | **0** |
| per_10min | 13.66 | 11.66 | **12.66** |
| sot_pct | 51.52 | 38.89 | **45.20** |
| xg | 2.56 | 2.58 | **2.57** |
| xg_per_10min | 2.56 | 2.58 | **2.57** |
| xg_per_shot | 0.19 | 0.22 | **0.20** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 199.9 | 217.2 | **208.6** |
| clearances_per_10min | 7.33 | 3.33 | **5.33** |
| completion.ground_pct | 94.72 | 94.04 | **94.38** |
| completion.lofted_pct | 36.24 | 41.42 | **38.83** |
| completion.switch_pct | 49.44 | 44.44 | **46.94** |
| completion.through_pct | 88.72 | 86.57 | **87.64** |
| completion_pct | 88.09 | 87.11 | **87.60** |
| forward_share_pct | 50.11 | 50.10 | **50.11** |
| ground_share_pct | 56.20 | 56.28 | **56.24** |
| intercepted_pct | 8.99 | 10.54 | **9.77** |
| lofted_share_pct | 7.64 | 8.33 | **7.98** |
| mean_length_m | 11.63 | 11.22 | **11.43** |
| restart_passes_per_10min | 11.33 | 11.00 | **11.16** |
| switch_share_pct | 2.01 | 1.58 | **1.79** |
| through_share_pct | 36.16 | 35.39 | **35.78** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 19.32 | 15.99 | **17.66** |
| interceptions_per_10min | 22.65 | 17.99 | **20.32** |
| tackle_attempts_per_10min | 37.65 | 38.98 | **38.31** |
| tackle_success_pct | 65.51 | 65.52 | **65.52** |
| tackles_won_per_10min | 24.65 | 25.65 | **25.15** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.28 | 0.28 | **0.28** |
| closing_down_median_s | 0.02 | 0.04 | **0.03** |
| closing_down_unpressed_pct | 50.12 | 44.59 | **47.35** |
| pressure_share_pct | 30.75 | 29.84 | **30.29** |
| receptions_per_10min | 246.5 | 234.9 | **240.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 6.06 | 8.93 | **7.49** |
| goals_within_10s_per_10min | 0.67 | 1.00 | **0.83** |
| high_turnovers_won_per_10min | 13.99 | 12.99 | **13.49** |
| shot_pct_of_high_turnovers | 27.01 | 33.63 | **30.32** |
| shots_within_10s_per_10min | 3.67 | 3.66 | **3.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.67 | **0.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 1 | **1.17** |
| fouls.challenge_per_10min | 1.00 | 1.00 | **1.00** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0 | **0.17** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 1.00 | **1.17** |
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
| carrier_episodes_per_10min | 19.99 | 19.32 | **19.66** |
| controlled_player_episodes_per_10min | 85.62 | 91.62 | **88.62** |
| episodes_per_10min | 130.6 | 130.6 | **130.6** |
| initiated_per_10min | 61.30 | 69.29 | **65.30** |
| off_ball_episodes_per_10min | 91.28 | 91.28 | **91.28** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 57.38 | 47.78 | **52.58** |
| catches | 3 | 3 | **3** |
| claims_non_save | 1.33 | 0.67 | **1** |
| dive.count | 5.33 | 7.33 | **6.33** |
| dive.down_max_ticks | 44 | 38 | **41** |
| dive.down_mean_ticks | 21.70 | 16.72 | **19.21** |
| dive.duration_max_ticks | 63.67 | 56.33 | **60** |
| dive.duration_mean_ticks | 37.33 | 28.77 | **33.05** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 4.17 | 12.22 | **8.19** |
| dive.live_ball_down.airborne_ticks_per_10min | 58.97 | 85.64 | **72.31** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 69.64 | 99.30 | **84.47** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 4.00 | 18.32 | **11.16** |
| dive.live_ball_down_ticks | 73.67 | 117.7 | **95.67** |
| dive.live_ball_down_ticks_per_10min | 73.64 | 117.6 | **95.63** |
| dive.per_10min | 5.33 | 7.33 | **6.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 70.70 | 60.61 | **65.65** |
| excursion_mean_s | 0.69 | 0.14 | **0.41** |
| excursions_gt1s_per_10min | 0.33 | 0 | **0.17** |
| gathers | 4.33 | 3.33 | **3.83** |
| goals_conceded | 1.67 | 2.67 | **2.17** |
| goals_conceded_gk_gt3m_off_line | 1 | 1.67 | **1.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.69 | 2.14 | **1.92** |
| hands.hold_mean_s | 1.24 | 1.49 | **1.36** |
| hands.holds | 3.67 | 3 | **3.33** |
| line_dist_at_conceded_shot_mean_m | 2.92 | 2.52 | **2.72** |
| line_dist_max_m | 6.81 | 5.47 | **6.14** |
| line_dist_mean_m | 3.05 | 3.10 | **3.08** |
| parries | 1.67 | 3.33 | **2.50** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.11 | 0.05 | **0.08** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0.33 | **0.33** |
| rush_count | 0.67 | 0.67 | **0.67** |
| rush_per_10min | 0.67 | 0.67 | **0.67** |
| saves | 5.33 | 6.67 | **6** |
| tips_over | 0.67 | 0.33 | **0.50** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 6.59 | 6.48 | **6.53** |
| attacking.anchor_dist_m.forward | 13.22 | 12.71 | **12.96** |
| attacking.anchor_dist_m.goalkeeper | 1.14 | 1.13 | **1.14** |
| attacking.anchor_dist_m.midfielder | 15.72 | 16.68 | **16.20** |
| attacking.anchor_dist_shape_m.defender | 6.40 | 6.74 | **6.57** |
| attacking.anchor_dist_shape_m.forward | 9.43 | 9.51 | **9.47** |
| attacking.anchor_dist_shape_m.midfielder | 11.16 | 11.66 | **11.41** |
| attacking.bbox_area_m2 | 334.7 | 340.9 | **337.8** |
| attacking.bbox_depth_m | 20.59 | 21.57 | **21.08** |
| attacking.bbox_width_m | 15.95 | 15.50 | **15.72** |
| attacking.length_m | 20.59 | 21.57 | **21.08** |
| attacking.nearest_mate_mean_m | 10.59 | 10.68 | **10.63** |
| attacking.nearest_mate_p10_m | 3.55 | 3.61 | **3.58** |
| attacking.pct_of_open_play | 48.87 | 51.13 | **50** |
| attacking.stretch_m | 9.68 | 9.84 | **9.76** |
| attacking.width_m | 15.95 | 15.50 | **15.72** |
| defending.anchor_dist_m.defender | 7.01 | 7.38 | **7.19** |
| defending.anchor_dist_m.forward | 15.85 | 14.81 | **15.33** |
| defending.anchor_dist_m.goalkeeper | 1.35 | 1.32 | **1.34** |
| defending.anchor_dist_m.midfielder | 14.79 | 14.89 | **14.84** |
| defending.anchor_dist_shape_m.defender | 8.23 | 8.16 | **8.19** |
| defending.anchor_dist_shape_m.forward | 9.84 | 9.72 | **9.78** |
| defending.anchor_dist_shape_m.midfielder | 9.86 | 10.34 | **10.10** |
| defending.bbox_area_m2 | 262.9 | 269.2 | **266.0** |
| defending.bbox_depth_m | 16.17 | 16.76 | **16.46** |
| defending.bbox_width_m | 15.96 | 15.99 | **15.97** |
| defending.length_m | 16.17 | 16.76 | **16.46** |
| defending.line_x_std_m | 5.11 | 5.19 | **5.15** |
| defending.line_x_variance_m2 | 43.32 | 43.78 | **43.55** |
| defending.nearest_mate_mean_m | 9.56 | 9.76 | **9.66** |
| defending.nearest_mate_p10_m | 4.03 | 4.25 | **4.14** |
| defending.pct_of_open_play | 51.13 | 48.87 | **50** |
| defending.pct_outfield_behind_ball | 65.91 | 68.35 | **67.13** |
| defending.stretch_m | 8.41 | 8.56 | **8.48** |
| defending.swarm2_pct | 0.57 | 0.34 | **0.46** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.96 | 15.99 | **15.97** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 42.64 | 43.31 | **42.98** |
| counterpress_pct | 51.59 | 58.82 | **55.21** |
| forward_recovery_speed_mps_0_5s | 6.23 | 6.48 | **6.35** |
| forward_sprint_share_0_5s | 56.12 | 59.92 | **58.02** |
| forward_sprint_share_0_5s_7mps | 45.20 | 48.47 | **46.84** |
| forwards_staying_high_mean | 0.74 | 0.73 | **0.73** |
| in_shape_at_turnover_pct | 50.98 | 47.33 | **49.15** |
| mid_recovery_speed_mps_0_5s | 6.32 | 6.39 | **6.36** |
| mid_sprint_share_0_5s | 58.09 | 59.44 | **58.77** |
| mid_sprint_share_0_5s_7mps | 48.29 | 50.26 | **49.27** |
| outfield_stamina_end_permille | 954.2 | 898.6 | **926.4** |
| pct_outfield_behind_ball_at_3s | 69.38 | 67.12 | **68.25** |
| pct_outfield_behind_ball_at_6s | 70.78 | 74.22 | **72.50** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 15.52 | 14.35 | **14.94** |
| time_to_shape_s | 0.61 | 0.69 | **0.65** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 28.74 | 26.63 | **27.69** |
| time_to_shape_static_s | 0.64 | 0.72 | **0.68** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.61 | 21.49 | **21.05** |
| cluster_pct | 5.53 | 4.83 | **5.18** |
| depth_m | 21.42 | 22.48 | **21.95** |
| forward_options_mean | 0.24 | 0.23 | **0.23** |
| nearest_option_dist_m | 12.20 | 12.18 | **12.19** |
| open_options_mean | 1.20 | 1.13 | **1.17** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 65.77 | 69.75 | **67.76** |
| passes_completed_tracked | 173.3 | 185.7 | **179.5** |
| release_pass_completed_pct | 71.03 | 66.36 | **68.69** |
| releases_per_10min | 19.32 | 25.32 | **22.32** |
| run_abandon_per_10min | 0.67 | 0.33 | **0.50** |
| runs_in_behind_per_10min | 2.67 | 6.00 | **4.33** |
| ticks_with_le1_option_pct | 59.50 | 63.90 | **61.70** |
| width_m | 15.19 | 14.59 | **14.89** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 14.77 | 14.57 | **14.67** |
| accel_gt10_pct | 50.45 | 49.20 | **49.83** |
| accel_mean_mps2 | 14.62 | 14.43 | **14.53** |
| class_time_pct.0 | 12.55 | 13.01 | **12.78** |
| class_time_pct.1 | 7.49 | 7.11 | **7.30** |
| class_time_pct.2 | 62.87 | 62.76 | **62.81** |
| class_time_pct.3 | 17.09 | 17.12 | **17.11** |
| dspeed_max_mps_per_tick | 6.44 | 6.32 | **6.38** |
| heading_change_p95_deg_per_tick_gt3mps | 5.15 | 5.13 | **5.14** |
| heading_change_pct.0_10 | 97.05 | 97.19 | **97.12** |
| heading_change_pct.10_45 | 2.94 | 2.79 | **2.87** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 16.49 | 15.98 | **16.24** |
| lateral_accel_mean_mps2 | 9.66 | 9.63 | **9.64** |
| reversals_per_player_min | 0.01 | 0.02 | **0.02** |
| side_flips_by_class.0_per_player_min | 119.4 | 117.0 | **118.2** |
| side_flips_by_class.0_share_pct | 40.53 | 41.55 | **41.04** |
| side_flips_by_class.1_per_player_min | 35.87 | 36.40 | **36.14** |
| side_flips_by_class.1_share_pct | 7.29 | 7.06 | **7.17** |
| side_flips_by_class.2_per_player_min | 25.50 | 25.23 | **25.36** |
| side_flips_by_class.2_share_pct | 43.41 | 43.15 | **43.28** |
| side_flips_by_class.3_per_player_min | 19.12 | 17.70 | **18.41** |
| side_flips_by_class.3_share_pct | 8.77 | 8.24 | **8.51** |
| side_flips_cause.desired_per_player_min | 16.41 | 16.16 | **16.28** |
| side_flips_cause.filter_per_player_min | 16.51 | 16.39 | **16.45** |
| side_flips_cause.limiter_per_player_min | 1.66 | 1.77 | **1.71** |
| side_flips_cause.sampler_per_player_min | 2.36 | 2.37 | **2.36** |
| side_flips_per_player_min | 36.94 | 36.68 | **36.81** |
| side_flips_schmitt_per_player_min | 47.43 | 47.12 | **47.27** |
| side_flips_speed_ge3_per_player_min | 46.43 | 47.05 | **46.74** |
| side_flips_speed_lt3_per_player_min | 16.83 | 15.25 | **16.04** |
| speed_oscillation_pct | 5.89 | 5.95 | **5.92** |
| turn_rate_mean_deg_per_s | 124.9 | 122.4 | **123.7** |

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
| correction_vel_corrected_p50_mps | 0.41 | 0.41 | **0.41** |
| correction_vel_corrected_p99_mps | 13.10 | 12.47 | **12.78** |
| correction_vel_corrected_pct | 0.12 | 0.13 | **0.12** |
| correction_vel_max_mps | 13.81 | 12.84 | **13.32** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.08 | 0.08 | **0.08** |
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
| cruise_over72_pct | 37.24 | 37.40 | **37.32** |
| dual_chaser_pct_of_loose | 22.19 | 20.88 | **21.54** |
| dual_chaser_ticks_per_min | 450.1 | 423.3 | **436.7** |
| engagers3_pct_of_carrier_ticks | 0.06 | 0.07 | **0.07** |
| engagers3_ticks_per_min | 0.47 | 0.60 | **0.53** |
| mark_steal_per_defender_min | 0.26 | 0.19 | **0.23** |
| max_simultaneous_chasers | 4.33 | 4.33 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 10.33 | 14.33 | **12.33** |
| headers_clear | 0.67 | 0.67 | **0.67** |
| headers_pass | 7.67 | 11 | **9.33** |
| headers_shot | 2 | 2.67 | **2.33** |
| jumps_gk | 7 | 6.33 | **6.67** |
| jumps_outfield | 25 | 26.67 | **25.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 21.08 | 16.46 | 31-46 |
| width_m | 15.72 | 15.97 | 35-48 |
| stretch_m | 9.76 | 8.48 | 7-16 |
| nearest_mate_mean_m | 10.63 | 9.66 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.58 | 4.14 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 legendary vs amateur (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `7db48fd9ac3d4292` | |
| 2 | `402ccd11cc8ea2c3` | |
| 3 | `1a1533f6e225fa79` | |

Match meta (mean over seeds): goals_total = 7.67, open_play_minutes = 10, open_play_pct_of_ticks = 90.96, shots_total = 34.67, ticks_simulated = 39576.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 0.33 | **0.67** |
| goals | 7.67 | 0 | **3.83** |
| offsides | 0.33 | 1 | **0.67** |
| passes_completed_pct | 86.43 | 88.73 | **87.58** |
| possession_pct | 49.98 | 50.02 | **50** |
| shots | 18 | 16.67 | **17.33** |
| shots_on_target | 11.67 | 4 | **7.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 18 | 16.67 | **17.33** |
| goals_per_shot | 0.44 | 0 | **0.22** |
| mean_distance_m | 9.73 | 13.22 | **11.48** |
| outside_box_pct | 3.92 | 72.07 | **37.99** |
| penalties | 0 | 0 | **0** |
| per_10min | 18 | 16.67 | **17.33** |
| sot_pct | 64.74 | 23.87 | **44.30** |
| xg | 3.81 | 2.21 | **3.01** |
| xg_per_10min | 3.81 | 2.21 | **3.01** |
| xg_per_shot | 0.21 | 0.13 | **0.17** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 206.3 | 129.7 | **168** |
| clearances_per_10min | 8.67 | 1.67 | **5.17** |
| completion.ground_pct | 95.61 | 90.65 | **93.13** |
| completion.lofted_pct | 39.40 | 33.97 | **36.69** |
| completion.switch_pct | 45.56 | 33.33 | **39.44** |
| completion.through_pct | 86.49 | 85.87 | **86.18** |
| completion_pct | 85.81 | 86.34 | **86.07** |
| forward_share_pct | 50.78 | 56.88 | **53.83** |
| ground_share_pct | 55.38 | 70.99 | **63.18** |
| intercepted_pct | 10.92 | 12.65 | **11.79** |
| lofted_share_pct | 11.84 | 5.39 | **8.61** |
| mean_length_m | 11.66 | 11.72 | **11.69** |
| restart_passes_per_10min | 14.67 | 20.33 | **17.50** |
| switch_share_pct | 1.67 | 1.52 | **1.60** |
| through_share_pct | 32.79 | 23.62 | **28.20** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 15.33 | 22 | **18.67** |
| interceptions_per_10min | 16.33 | 22.33 | **19.33** |
| tackle_attempts_per_10min | 28 | 7.33 | **17.67** |
| tackle_success_pct | 67.02 | 96.30 | **81.66** |
| tackles_won_per_10min | 18.67 | 7 | **12.83** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.34 | 0.34 | **0.34** |
| closing_down_median_s | 0.08 | 0.09 | **0.09** |
| closing_down_unpressed_pct | 37.34 | 49.53 | **43.43** |
| pressure_share_pct | 30.17 | 31.63 | **30.90** |
| receptions_per_10min | 161 | 231.7 | **196.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 23.67 | 0 | **11.83** |
| goals_within_10s_per_10min | 2.67 | 0 | **1.33** |
| high_turnovers_won_per_10min | 11.33 | 8 | **9.67** |
| shot_pct_of_high_turnovers | 46.63 | 33.81 | **40.22** |
| shots_within_10s_per_10min | 5.33 | 2.67 | **4** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0 | **0.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 0.33 | **0.67** |
| fouls.challenge_per_10min | 1 | 0.33 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1 | 0.33 | **0.67** |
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
| carrier_episodes_per_10min | 14.33 | 13 | **13.67** |
| controlled_player_episodes_per_10min | 83 | 76.67 | **79.83** |
| episodes_per_10min | 109.3 | 109.3 | **109.3** |
| initiated_per_10min | 54.33 | 55 | **54.67** |
| off_ball_episodes_per_10min | 82 | 82 | **82** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 16.80 | 65.56 | **41.18** |
| catches | 1.33 | 3 | **2.17** |
| claims_non_save | 1.33 | 0.33 | **0.83** |
| dive.count | 8.67 | 10.67 | **9.67** |
| dive.down_max_ticks | 45.33 | 34.33 | **39.83** |
| dive.down_mean_ticks | 14.01 | 21.38 | **17.69** |
| dive.duration_max_ticks | 67.33 | 45.33 | **56.33** |
| dive.duration_mean_ticks | 31.65 | 26.41 | **29.03** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 0 | 49.80 | **24.90** |
| dive.live_ball_down.airborne_ticks_per_10min | 129 | 97.67 | **113.3** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 159.7 | 105 | **132.3** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 21 | 4.67 | **12.83** |
| dive.live_ball_down_ticks | 180.7 | 109.7 | **145.2** |
| dive.live_ball_down_ticks_per_10min | 180.7 | 109.7 | **145.2** |
| dive.per_10min | 8.67 | 10.67 | **9.67** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 57.24 | 56.59 | **56.92** |
| excursion_mean_s | 0.29 | 0 | **0.15** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 2.67 | 3.33 | **3** |
| goals_conceded | 0 | 7.67 | **3.83** |
| goals_conceded_gk_gt3m_off_line | 0 | 6.33 | **3.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.66 | 1.85 | **1.75** |
| hands.hold_mean_s | 1.15 | 1.39 | **1.27** |
| hands.holds | 2 | 3 | **2.50** |
| line_dist_at_conceded_shot_mean_m | 0 | 3.64 | **1.82** |
| line_dist_max_m | 5.84 | 5.39 | **5.62** |
| line_dist_mean_m | 3.07 | 3.05 | **3.06** |
| parries | 5.67 | 2.67 | **4.17** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.07 | 0 | **0.04** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 1 | 0 | **0.50** |
| rush_per_10min | 1 | 0 | **0.50** |
| saves | 8 | 6 | **7** |
| tips_over | 1 | 0.33 | **0.67** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 6.51 | 6.73 | **6.62** |
| attacking.anchor_dist_m.forward | 12.73 | 13.42 | **13.08** |
| attacking.anchor_dist_m.goalkeeper | 1.16 | 1.18 | **1.17** |
| attacking.anchor_dist_m.midfielder | 16.32 | 14.64 | **15.48** |
| attacking.anchor_dist_shape_m.defender | 6.87 | 6.35 | **6.61** |
| attacking.anchor_dist_shape_m.forward | 9.14 | 9.72 | **9.43** |
| attacking.anchor_dist_shape_m.midfielder | 11.21 | 9.72 | **10.46** |
| attacking.bbox_area_m2 | 375.7 | 343.0 | **359.4** |
| attacking.bbox_depth_m | 22.46 | 20.61 | **21.54** |
| attacking.bbox_width_m | 16.50 | 16.40 | **16.45** |
| attacking.length_m | 22.46 | 20.61 | **21.54** |
| attacking.nearest_mate_mean_m | 11.27 | 10.73 | **11.00** |
| attacking.nearest_mate_p10_m | 3.84 | 3.66 | **3.75** |
| attacking.pct_of_open_play | 51.84 | 48.16 | **50** |
| attacking.stretch_m | 10.37 | 9.81 | **10.09** |
| attacking.width_m | 16.50 | 16.40 | **16.45** |
| defending.anchor_dist_m.defender | 6.58 | 7.27 | **6.92** |
| defending.anchor_dist_m.forward | 14.97 | 15.93 | **15.45** |
| defending.anchor_dist_m.goalkeeper | 1.30 | 1.38 | **1.34** |
| defending.anchor_dist_m.midfielder | 13.04 | 14.22 | **13.63** |
| defending.anchor_dist_shape_m.defender | 8.15 | 8.56 | **8.36** |
| defending.anchor_dist_shape_m.forward | 9.49 | 9.35 | **9.42** |
| defending.anchor_dist_shape_m.midfielder | 8.20 | 8.37 | **8.28** |
| defending.bbox_area_m2 | 319.6 | 281.4 | **300.5** |
| defending.bbox_depth_m | 17.42 | 16.54 | **16.98** |
| defending.bbox_width_m | 17.79 | 16.41 | **17.10** |
| defending.length_m | 17.42 | 16.54 | **16.98** |
| defending.line_x_std_m | 5.34 | 4.90 | **5.12** |
| defending.line_x_variance_m2 | 46.05 | 41.29 | **43.67** |
| defending.nearest_mate_mean_m | 10.65 | 9.88 | **10.26** |
| defending.nearest_mate_p10_m | 4.68 | 4.23 | **4.45** |
| defending.pct_of_open_play | 48.16 | 51.84 | **50** |
| defending.pct_outfield_behind_ball | 66.69 | 69.11 | **67.90** |
| defending.stretch_m | 9.20 | 8.59 | **8.90** |
| defending.swarm2_pct | 0.47 | 0.69 | **0.58** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 17.79 | 16.41 | **17.10** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 26 | 34 | **30** |
| counterpress_pct | 59.57 | 38.03 | **48.80** |
| forward_recovery_speed_mps_0_5s | 6.74 | 6.36 | **6.55** |
| forward_sprint_share_0_5s | 64.36 | 57.35 | **60.86** |
| forward_sprint_share_0_5s_7mps | 54.59 | 46.42 | **50.51** |
| forwards_staying_high_mean | 0.81 | 0.76 | **0.78** |
| in_shape_at_turnover_pct | 63.24 | 47.43 | **55.33** |
| mid_recovery_speed_mps_0_5s | 6.45 | 6.17 | **6.31** |
| mid_sprint_share_0_5s | 61.11 | 55.45 | **58.28** |
| mid_sprint_share_0_5s_7mps | 51.84 | 45.21 | **48.52** |
| outfield_stamina_end_permille | 944.6 | 989.2 | **966.9** |
| pct_outfield_behind_ball_at_3s | 64.60 | 70.68 | **67.64** |
| pct_outfield_behind_ball_at_6s | 68.96 | 66.93 | **67.94** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 11.73 | 19.48 | **15.60** |
| time_to_shape_s | 0.89 | 0.53 | **0.71** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 24.07 | 27.36 | **25.72** |
| time_to_shape_static_s | 0.92 | 0.57 | **0.74** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.35 | 21.17 | **21.26** |
| cluster_pct | 5.12 | 2.92 | **4.02** |
| depth_m | 23.69 | 21.73 | **22.71** |
| forward_options_mean | 0.22 | 0.19 | **0.21** |
| nearest_option_dist_m | 12.77 | 12.28 | **12.53** |
| open_options_mean | 1.19 | 1.25 | **1.22** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 70.76 | 62.13 | **66.44** |
| passes_completed_tracked | 175 | 108.3 | **141.7** |
| release_pass_completed_pct | 59.05 | 72.22 | **65.63** |
| releases_per_10min | 21.33 | 6.67 | **14** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 4.33 | 2.67 | **3.50** |
| ticks_with_le1_option_pct | 60.11 | 57.32 | **58.72** |
| width_m | 15.95 | 16.08 | **16.02** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.67 | 13.94 | **13.80** |
| accel_gt10_pct | 46.56 | 47.33 | **46.94** |
| accel_mean_mps2 | 13.63 | 13.86 | **13.75** |
| class_time_pct.0 | 12.81 | 12.11 | **12.46** |
| class_time_pct.1 | 6.53 | 8.03 | **7.28** |
| class_time_pct.2 | 63.58 | 60.60 | **62.09** |
| class_time_pct.3 | 17.08 | 19.25 | **18.17** |
| dspeed_max_mps_per_tick | 6.31 | 6.34 | **6.32** |
| heading_change_p95_deg_per_tick_gt3mps | 5.00 | 4.95 | **4.98** |
| heading_change_pct.0_10 | 97.44 | 97.44 | **97.44** |
| heading_change_pct.10_45 | 2.54 | 2.55 | **2.55** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 13.35 | 11.48 | **12.42** |
| lateral_accel_mean_mps2 | 9.03 | 8.89 | **8.96** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 111.3 | 90.35 | **100.8** |
| side_flips_by_class.0_share_pct | 44.72 | 37.22 | **40.97** |
| side_flips_by_class.1_per_player_min | 24.47 | 33.99 | **29.23** |
| side_flips_by_class.1_share_pct | 5.06 | 9.27 | **7.16** |
| side_flips_by_class.2_per_player_min | 20.93 | 21.16 | **21.04** |
| side_flips_by_class.2_share_pct | 41.78 | 43.40 | **42.59** |
| side_flips_by_class.3_per_player_min | 15.73 | 15.54 | **15.63** |
| side_flips_by_class.3_share_pct | 8.45 | 10.11 | **9.28** |
| side_flips_cause.desired_per_player_min | 14.79 | 12.25 | **13.52** |
| side_flips_cause.filter_per_player_min | 13.73 | 14.23 | **13.98** |
| side_flips_cause.limiter_per_player_min | 1.27 | 1.40 | **1.33** |
| side_flips_cause.sampler_per_player_min | 2.08 | 1.65 | **1.87** |
| side_flips_per_player_min | 31.86 | 29.54 | **30.70** |
| side_flips_schmitt_per_player_min | 42.15 | 41.14 | **41.65** |
| side_flips_speed_ge3_per_player_min | 41.51 | 38.12 | **39.82** |
| side_flips_speed_lt3_per_player_min | 12.17 | 11.92 | **12.04** |
| speed_oscillation_pct | 5.44 | 5.64 | **5.54** |
| turn_rate_mean_deg_per_s | 114.7 | 114.7 | **114.7** |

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
| correction_vel_corrected_p50_mps | 0.38 | 0.39 | **0.39** |
| correction_vel_corrected_p99_mps | 11.30 | 12.66 | **11.98** |
| correction_vel_corrected_pct | 0.11 | 0.11 | **0.11** |
| correction_vel_max_mps | 12.83 | 14.10 | **13.46** |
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
| depth.mean_cm | 13.64 | 13.64 | **13.64** |
| depth.restart_onset_episodes_per_10min | 0.33 | 0.33 | **0.33** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 36.96 | 34.94 | **35.95** |
| dual_chaser_pct_of_loose | 19.65 | 20.83 | **20.24** |
| dual_chaser_ticks_per_min | 397.5 | 421.4 | **409.5** |
| engagers3_pct_of_carrier_ticks | 0 | 0.05 | **0.03** |
| engagers3_ticks_per_min | 0 | 0.37 | **0.18** |
| mark_steal_per_defender_min | 0.31 | 0.11 | **0.21** |
| max_simultaneous_chasers | 4 | 4.67 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 11.33 | 7.33 | **9.33** |
| headers_clear | 0 | 1.67 | **0.83** |
| headers_pass | 9 | 4.33 | **6.67** |
| headers_shot | 2.33 | 1.33 | **1.83** |
| jumps_gk | 9.33 | 6 | **7.67** |
| jumps_outfield | 24 | 20.67 | **22.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 21.54 | 16.98 | 31-46 |
| width_m | 16.45 | 17.10 | 35-48 |
| stretch_m | 10.09 | 8.90 | 7-16 |
| nearest_mate_mean_m | 11.00 | 10.26 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.75 | 4.45 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 amateur vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `34c076fb3dd078c4` | |
| 2 | `874a5e6028ba7a9f` | |
| 3 | `651c9b09bee4f5c8` | |

Match meta (mean over seeds): goals_total = 10.67, open_play_minutes = 10, open_play_pct_of_ticks = 88.85, shots_total = 43, ticks_simulated = 40518

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.67 | 2.67 | **2.17** |
| goals | 0.67 | 10 | **5.33** |
| offsides | 1 | 0.67 | **0.83** |
| passes_completed_pct | 88.40 | 87.81 | **88.10** |
| possession_pct | 46.10 | 53.90 | **50** |
| shots | 15.67 | 27.33 | **21.50** |
| shots_on_target | 5 | 17.33 | **11.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 15.67 | 27.33 | **21.50** |
| goals_per_shot | 0.04 | 0.37 | **0.21** |
| mean_distance_m | 12.70 | 8.95 | **10.83** |
| outside_box_pct | 59.13 | 4.57 | **31.85** |
| penalties | 0.33 | 0.67 | **0.50** |
| per_10min | 15.67 | 27.33 | **21.50** |
| sot_pct | 30.23 | 62.94 | **46.58** |
| xg | 2.61 | 7.13 | **4.87** |
| xg_per_10min | 2.61 | 7.13 | **4.87** |
| xg_per_shot | 0.17 | 0.26 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 116.7 | 210.3 | **163.5** |
| clearances_per_10min | 2 | 2.33 | **2.17** |
| completion.ground_pct | 86.21 | 95.51 | **90.86** |
| completion.lofted_pct | 28.28 | 50.96 | **39.62** |
| completion.switch_pct | 50 | 50 | **50** |
| completion.through_pct | 91.56 | 87.36 | **89.46** |
| completion_pct | 82.83 | 88.08 | **85.46** |
| forward_share_pct | 58.55 | 51.52 | **55.04** |
| ground_share_pct | 75.20 | 59.87 | **67.54** |
| intercepted_pct | 14.53 | 8.17 | **11.35** |
| lofted_share_pct | 7.35 | 12.00 | **9.68** |
| mean_length_m | 11.18 | 11.85 | **11.52** |
| restart_passes_per_10min | 22.33 | 13 | **17.67** |
| switch_share_pct | 0.88 | 1.13 | **1.00** |
| through_share_pct | 17.44 | 28.13 | **22.79** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 17.67 | 13 | **15.33** |
| interceptions_per_10min | 17 | 17 | **17** |
| tackle_attempts_per_10min | 8 | 31.67 | **19.83** |
| tackle_success_pct | 95.24 | 60.84 | **78.04** |
| tackles_won_per_10min | 7.33 | 19 | **13.17** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.36 | **0.34** |
| closing_down_median_s | 0.11 | 0.09 | **0.10** |
| closing_down_unpressed_pct | 47.24 | 38.97 | **43.11** |
| pressure_share_pct | 35.32 | 27.31 | **31.31** |
| receptions_per_10min | 237 | 145 | **191** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 2.38 | 33.93 | **18.15** |
| goals_within_10s_per_10min | 0.33 | 5.67 | **3** |
| high_turnovers_won_per_10min | 8 | 17 | **12.50** |
| shot_pct_of_high_turnovers | 50 | 67.86 | **58.93** |
| shots_within_10s_per_10min | 4 | 12.67 | **8.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 2 | 1 | **1.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.67 | 2.67 | **2.17** |
| fouls.challenge_per_10min | 1 | 1.67 | **1.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.impeding_per_10min | 0.33 | 0.67 | **0.50** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.67 | 2.67 | **2.17** |
| fouls_per_yellow | NaN | 3 | **3** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.33 | 0.67 | **0.50** |
| penalties_conceded | 0.67 | 0.33 | **0.50** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0.33 | **0.17** |
| yellow_cards_per_10min | 0 | 0.33 | **0.17** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 12 | 20 | **16** |
| controlled_player_episodes_per_10min | 68 | 76.67 | **72.33** |
| episodes_per_10min | 104.3 | 104.3 | **104.3** |
| initiated_per_10min | 50.67 | 53.67 | **52.17** |
| off_ball_episodes_per_10min | 72.33 | 72.33 | **72.33** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 48.75 | 28.57 | **38.66** |
| catches | 5.33 | 2 | **3.67** |
| claims_non_save | 1.67 | 0.67 | **1.17** |
| dive.count | 16.33 | 7.33 | **11.83** |
| dive.down_max_ticks | 40.67 | 26.67 | **33.67** |
| dive.down_mean_ticks | 18.78 | 18.06 | **18.42** |
| dive.duration_max_ticks | 57.67 | 38.33 | **48** |
| dive.duration_mean_ticks | 25.92 | 29.32 | **27.62** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 31.15 | 7.04 | **19.09** |
| dive.live_ball_down.airborne_ticks_per_10min | 144.3 | 89.33 | **116.8** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 159.7 | 104.7 | **132.2** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 13.67 | 12.33 | **13** |
| dive.live_ball_down_ticks | 173.3 | 117 | **145.2** |
| dive.live_ball_down_ticks_per_10min | 173.3 | 117 | **145.2** |
| dive.per_10min | 16.33 | 7.33 | **11.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 56.30 | 51.49 | **53.89** |
| excursion_mean_s | 0.29 | 0 | **0.14** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 7 | 2.67 | **4.83** |
| goals_conceded | 10 | 0.67 | **5.33** |
| goals_conceded_gk_gt3m_off_line | 5.33 | 0.67 | **3** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.77 | 1.17 | **1.47** |
| hands.hold_mean_s | 1.59 | 1.67 | **1.63** |
| hands.holds | 5.33 | 2 | **3.67** |
| line_dist_at_conceded_shot_mean_m | 3.28 | 3.36 | **3.32** |
| line_dist_max_m | 5.56 | 5.09 | **5.33** |
| line_dist_mean_m | 3.03 | 3.10 | **3.06** |
| parries | 4.33 | 2.67 | **3.50** |
| parry_central_rest_pct | 0 | 16.67 | **8.33** |
| pct_outside_6yd | 0.05 | 0 | **0.02** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.67 | 0 | **0.33** |
| rush_per_10min | 0.67 | 0 | **0.33** |
| saves | 10.33 | 5.67 | **8** |
| tips_over | 0.67 | 1 | **0.83** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 6.37 | 6.09 | **6.23** |
| attacking.anchor_dist_m.forward | 12.97 | 11.31 | **12.14** |
| attacking.anchor_dist_m.goalkeeper | 1.21 | 1.10 | **1.16** |
| attacking.anchor_dist_m.midfielder | 14.35 | 14.55 | **14.45** |
| attacking.anchor_dist_shape_m.defender | 6.15 | 6.35 | **6.25** |
| attacking.anchor_dist_shape_m.forward | 8.50 | 8.88 | **8.69** |
| attacking.anchor_dist_shape_m.midfielder | 9.37 | 8.79 | **9.08** |
| attacking.bbox_area_m2 | 341.2 | 412.9 | **377.0** |
| attacking.bbox_depth_m | 20.98 | 23.69 | **22.34** |
| attacking.bbox_width_m | 16.14 | 17.49 | **16.81** |
| attacking.length_m | 20.98 | 23.69 | **22.34** |
| attacking.nearest_mate_mean_m | 10.74 | 11.98 | **11.36** |
| attacking.nearest_mate_p10_m | 3.96 | 4.23 | **4.10** |
| attacking.pct_of_open_play | 46.32 | 53.68 | **50** |
| attacking.stretch_m | 9.88 | 10.94 | **10.41** |
| attacking.width_m | 16.14 | 17.49 | **16.81** |
| defending.anchor_dist_m.defender | 7.21 | 5.97 | **6.59** |
| defending.anchor_dist_m.forward | 16.76 | 14.35 | **15.56** |
| defending.anchor_dist_m.goalkeeper | 1.41 | 1.23 | **1.32** |
| defending.anchor_dist_m.midfielder | 13.73 | 12.09 | **12.91** |
| defending.anchor_dist_shape_m.defender | 8.73 | 7.63 | **8.18** |
| defending.anchor_dist_shape_m.forward | 9.37 | 8.56 | **8.97** |
| defending.anchor_dist_shape_m.midfielder | 7.84 | 6.47 | **7.15** |
| defending.bbox_area_m2 | 251.4 | 341.0 | **296.2** |
| defending.bbox_depth_m | 14.91 | 19.00 | **16.95** |
| defending.bbox_width_m | 16.33 | 17.25 | **16.79** |
| defending.length_m | 14.91 | 19.00 | **16.95** |
| defending.line_x_std_m | 4.36 | 5.93 | **5.14** |
| defending.line_x_variance_m2 | 33.24 | 55.61 | **44.43** |
| defending.nearest_mate_mean_m | 9.46 | 11.02 | **10.24** |
| defending.nearest_mate_p10_m | 4.18 | 4.58 | **4.38** |
| defending.pct_of_open_play | 53.68 | 46.32 | **50** |
| defending.pct_outfield_behind_ball | 66.20 | 71.36 | **68.78** |
| defending.stretch_m | 8.14 | 9.45 | **8.80** |
| defending.swarm2_pct | 0.68 | 0.36 | **0.52** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.33 | 17.25 | **16.79** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 36.67 | 26 | **31.33** |
| counterpress_pct | 32.20 | 63.62 | **47.91** |
| forward_recovery_speed_mps_0_5s | 6.30 | 6.41 | **6.36** |
| forward_sprint_share_0_5s | 57.19 | 57.75 | **57.47** |
| forward_sprint_share_0_5s_7mps | 46.12 | 47.91 | **47.02** |
| forwards_staying_high_mean | 0.88 | 0.59 | **0.74** |
| in_shape_at_turnover_pct | 43.55 | 66.40 | **54.97** |
| mid_recovery_speed_mps_0_5s | 6.27 | 6.41 | **6.34** |
| mid_sprint_share_0_5s | 57.09 | 59.32 | **58.20** |
| mid_sprint_share_0_5s_7mps | 46.37 | 49.95 | **48.16** |
| outfield_stamina_end_permille | 987.8 | 937.5 | **962.7** |
| pct_outfield_behind_ball_at_3s | 57.86 | 61.49 | **59.67** |
| pct_outfield_behind_ball_at_6s | 61.15 | 69.17 | **65.16** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 25.75 | 15.13 | **20.44** |
| time_to_shape_s | 0.81 | 0.59 | **0.70** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 41.74 | 24.59 | **33.16** |
| time_to_shape_static_s | 1.03 | 0.74 | **0.89** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.22 | 23.72 | **21.47** |
| cluster_pct | 1.95 | 3.77 | **2.86** |
| depth_m | 22.40 | 24.63 | **23.52** |
| forward_options_mean | 0.23 | 0.25 | **0.24** |
| nearest_option_dist_m | 12.76 | 12.78 | **12.77** |
| open_options_mean | 1.27 | 1.15 | **1.21** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 63.53 | 68.65 | **66.09** |
| passes_completed_tracked | 92.33 | 182 | **137.2** |
| release_pass_completed_pct | 63.33 | 77.03 | **70.18** |
| releases_per_10min | 3.67 | 25 | **14.33** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 2 | 6.33 | **4.17** |
| ticks_with_le1_option_pct | 56.84 | 60.98 | **58.91** |
| width_m | 15.63 | 16.86 | **16.25** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.99 | 13.79 | **13.89** |
| accel_gt10_pct | 47.96 | 46.57 | **47.26** |
| accel_mean_mps2 | 13.89 | 13.75 | **13.82** |
| class_time_pct.0 | 11.68 | 12.95 | **12.32** |
| class_time_pct.1 | 8.63 | 6.06 | **7.34** |
| class_time_pct.2 | 61.28 | 62.07 | **61.68** |
| class_time_pct.3 | 18.41 | 18.92 | **18.66** |
| dspeed_max_mps_per_tick | 6.24 | 6.35 | **6.30** |
| heading_change_p95_deg_per_tick_gt3mps | 4.91 | 5.03 | **4.97** |
| heading_change_pct.0_10 | 97.46 | 97.39 | **97.42** |
| heading_change_pct.10_45 | 2.53 | 2.60 | **2.56** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 11.49 | 13.73 | **12.61** |
| lateral_accel_mean_mps2 | 8.81 | 9.12 | **8.96** |
| reversals_per_player_min | 0.02 | 0.01 | **0.02** |
| side_flips_by_class.0_per_player_min | 87.44 | 116.6 | **102.0** |
| side_flips_by_class.0_share_pct | 35.30 | 46.58 | **40.94** |
| side_flips_by_class.1_per_player_min | 33.40 | 32.09 | **32.74** |
| side_flips_by_class.1_share_pct | 9.98 | 6.01 | **7.99** |
| side_flips_by_class.2_per_player_min | 20.71 | 20.64 | **20.67** |
| side_flips_by_class.2_share_pct | 43.85 | 39.53 | **41.69** |
| side_flips_by_class.3_per_player_min | 17.07 | 13.52 | **15.29** |
| side_flips_by_class.3_share_pct | 10.87 | 7.88 | **9.38** |
| side_flips_cause.desired_per_player_min | 11.47 | 15.52 | **13.50** |
| side_flips_cause.filter_per_player_min | 14.54 | 13.37 | **13.96** |
| side_flips_cause.limiter_per_player_min | 1.25 | 1.40 | **1.33** |
| side_flips_cause.sampler_per_player_min | 1.66 | 2.12 | **1.89** |
| side_flips_per_player_min | 28.93 | 32.41 | **30.67** |
| side_flips_schmitt_per_player_min | 41.17 | 40.93 | **41.05** |
| side_flips_speed_ge3_per_player_min | 36.48 | 42.62 | **39.55** |
| side_flips_speed_lt3_per_player_min | 13.01 | 12.78 | **12.89** |
| speed_oscillation_pct | 5.69 | 5.55 | **5.62** |
| turn_rate_mean_deg_per_s | 114.2 | 115.9 | **115.0** |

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
| correction_vel_corrected_p50_mps | 0.37 | 0.36 | **0.36** |
| correction_vel_corrected_p99_mps | 12.76 | 12.88 | **12.82** |
| correction_vel_corrected_pct | 0.10 | 0.10 | **0.10** |
| correction_vel_max_mps | 13.47 | 14.01 | **13.74** |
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
| teammate.depth_max_m | 0.07 | 0 | **0.04** |
| teammate.depth_mean_m | 0.05 | 0 | **0.02** |
| teammate.events_per_min | 0.03 | 0 | **0.02** |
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
| depth.mean_cm | 13.67 | 13.67 | **13.67** |
| depth.restart_onset_episodes_per_10min | 0.33 | 0.33 | **0.33** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 35.56 | 33.58 | **34.57** |
| dual_chaser_pct_of_loose | 20.60 | 17.68 | **19.14** |
| dual_chaser_ticks_per_min | 407.7 | 349.4 | **378.5** |
| engagers3_pct_of_carrier_ticks | 0.02 | 0 | **0.01** |
| engagers3_ticks_per_min | 0.17 | 0 | **0.08** |
| mark_steal_per_defender_min | 0.07 | 0.20 | **0.13** |
| max_simultaneous_chasers | 4.67 | 4 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 7.33 | 13 | **10.17** |
| headers_clear | 2.67 | 0.33 | **1.50** |
| headers_pass | 4 | 10 | **7** |
| headers_shot | 0.67 | 2.67 | **1.67** |
| jumps_gk | 12.33 | 6.33 | **9.33** |
| jumps_outfield | 25.33 | 23 | **24.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 22.34 | 16.95 | 31-46 |
| width_m | 16.81 | 16.79 | 35-48 |
| stretch_m | 10.41 | 8.80 | 7-16 |
| nearest_mate_mean_m | 11.36 | 10.24 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.10 | 4.38 | none published (in-possession mean near 9-10 m, estimate) |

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
| 1 | `4c1a446d179799ca` | |
| 2 | `7822e2133d0fc9ce` | |
| 3 | `f5135843ba33dfd9` | |

Match meta (mean over seeds): goals_total = 2, open_play_minutes = 10.01, open_play_pct_of_ticks = 96.46, shots_total = 13.33, ticks_simulated = 37362

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.67 | 1.33 | **1.50** |
| goals | 1.33 | 0.67 | **1** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 77.34 | 79.06 | **78.20** |
| possession_pct | 49.89 | 50.11 | **50** |
| shots | 6.33 | 7 | **6.67** |
| shots_on_target | 3.67 | 4 | **3.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 6.33 | 7 | **6.67** |
| goals_per_shot | 0.21 | 0.07 | **0.14** |
| mean_distance_m | 10.70 | 13.26 | **11.98** |
| outside_box_pct | 0 | 6.67 | **3.33** |
| penalties | 0 | 0 | **0** |
| per_10min | 6.33 | 6.99 | **6.66** |
| sot_pct | 58.61 | 58.89 | **58.75** |
| xg | 1.47 | 0.96 | **1.22** |
| xg_per_10min | 1.47 | 0.96 | **1.22** |
| xg_per_shot | 0.22 | 0.14 | **0.18** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 173.5 | 156.8 | **165.2** |
| clearances_per_10min | 4.66 | 3.66 | **4.16** |
| completion.ground_pct | 89.95 | 94.79 | **92.37** |
| completion.lofted_pct | 35.66 | 33.10 | **34.38** |
| completion.switch_pct | 41.67 | 50 | **45.83** |
| completion.through_pct | 87.78 | 84.91 | **86.35** |
| completion_pct | 75.91 | 74.06 | **74.99** |
| forward_share_pct | 61.46 | 61.51 | **61.48** |
| ground_share_pct | 42.47 | 35.69 | **39.08** |
| intercepted_pct | 17.84 | 23.01 | **20.42** |
| lofted_share_pct | 24.95 | 27.55 | **26.25** |
| mean_length_m | 15.78 | 15.83 | **15.80** |
| restart_passes_per_10min | 6.33 | 11.99 | **9.16** |
| switch_share_pct | 0.96 | 0.42 | **0.69** |
| through_share_pct | 32.58 | 36.76 | **34.67** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 29.31 | 26.31 | **27.81** |
| interceptions_per_10min | 35.97 | 31.31 | **33.64** |
| tackle_attempts_per_10min | 17.65 | 15.65 | **16.65** |
| tackle_success_pct | 58.08 | 59.25 | **58.66** |
| tackles_won_per_10min | 10.66 | 9.32 | **9.99** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.30 | 0.36 | **0.33** |
| closing_down_median_s | 0.03 | 0.06 | **0.04** |
| closing_down_unpressed_pct | 52.27 | 55.89 | **54.08** |
| pressure_share_pct | 24.15 | 27.18 | **25.66** |
| receptions_per_10min | 170.2 | 187.8 | **179.0** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 1.85 | 5.56 | **3.70** |
| goals_within_10s_per_10min | 0.33 | 0.67 | **0.50** |
| high_turnovers_won_per_10min | 10.99 | 10.99 | **10.99** |
| shot_pct_of_high_turnovers | 20.37 | 32.41 | **26.39** |
| shots_within_10s_per_10min | 2.33 | 4.00 | **3.16** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 0.67 | **0.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.67 | 1.33 | **1.50** |
| fouls.challenge_per_10min | 1.33 | 0.67 | **1.00** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0.67 | **0.50** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.66 | 1.33 | **1.50** |
| fouls_per_yellow | NaN | 1.50 | **1.50** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0.67 | **0.33** |
| yellow_cards_per_10min | 0 | 0.67 | **0.33** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 13.99 | 13.32 | **13.65** |
| controlled_player_episodes_per_10min | 103.6 | 105.6 | **104.6** |
| episodes_per_10min | 141.5 | 141.5 | **141.5** |
| initiated_per_10min | 68.60 | 72.94 | **70.77** |
| off_ball_episodes_per_10min | 114.2 | 114.2 | **114.2** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 24.44 | 61.67 | **43.06** |
| catches | 1 | 2.33 | **1.67** |
| claims_non_save | 0 | 0 | **0** |
| dive.count | 4.33 | 3.33 | **3.83** |
| dive.down_max_ticks | 47.67 | 56.33 | **52** |
| dive.down_mean_ticks | 29.22 | 30.25 | **29.73** |
| dive.duration_max_ticks | 76.33 | 88 | **82.17** |
| dive.duration_mean_ticks | 43.17 | 45.94 | **44.56** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 1.33 | 0.67 | **1** |
| dive.in_goal_scored_pct | 13.33 | 22.22 | **17.78** |
| dive.live_ball_down.airborne_ticks_per_10min | 61.27 | 53.28 | **57.28** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 62.61 | 60.61 | **61.61** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 10.33 | 8.31 | **9.32** |
| dive.live_ball_down_ticks | 73 | 69 | **71** |
| dive.live_ball_down_ticks_per_10min | 72.93 | 68.92 | **70.93** |
| dive.per_10min | 4.33 | 3.33 | **3.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 79.37 | 75.72 | **77.54** |
| excursion_mean_s | 0.97 | 1.18 | **1.07** |
| excursions_gt1s_per_10min | 2.66 | 3.00 | **2.83** |
| gathers | 1 | 2.33 | **1.67** |
| goals_conceded | 0.67 | 1.33 | **1** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 0.33 | **0.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.88 | 1.92 | **1.90** |
| hands.hold_mean_s | 2.81 | 1.49 | **2.15** |
| hands.holds | 1 | 2.33 | **1.67** |
| line_dist_at_conceded_shot_mean_m | 2.09 | 3.09 | **2.59** |
| line_dist_max_m | 7.84 | 8.02 | **7.93** |
| line_dist_mean_m | 4.51 | 4.58 | **4.55** |
| parries | 2.67 | 0.67 | **1.67** |
| parry_central_rest_pct | 11.11 | 0 | **5.56** |
| pct_outside_6yd | 1.02 | 0.95 | **0.98** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 6.33 | 5 | **5.67** |
| rush_per_10min | 6.33 | 5.00 | **5.66** |
| saves | 3.67 | 3.67 | **3.67** |
| tips_over | 0 | 0.67 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.42 | 19.53 | **18.98** |
| attacking.anchor_dist_m.forward | 24.86 | 25.27 | **25.06** |
| attacking.anchor_dist_m.goalkeeper | 2.23 | 2.25 | **2.24** |
| attacking.anchor_dist_m.midfielder | 15.92 | 16.66 | **16.29** |
| attacking.anchor_dist_shape_m.defender | 15.34 | 14.28 | **14.81** |
| attacking.anchor_dist_shape_m.forward | 19.23 | 20.48 | **19.86** |
| attacking.anchor_dist_shape_m.midfielder | 9.40 | 9.80 | **9.60** |
| attacking.bbox_area_m2 | 1800.1 | 1836.1 | **1818.1** |
| attacking.bbox_depth_m | 40.46 | 39.41 | **39.94** |
| attacking.bbox_width_m | 43.42 | 45.23 | **44.32** |
| attacking.length_m | 40.46 | 39.41 | **39.94** |
| attacking.nearest_mate_mean_m | 11.72 | 11.85 | **11.79** |
| attacking.nearest_mate_p10_m | 5.90 | 5.79 | **5.84** |
| attacking.pct_of_open_play | 51.06 | 48.94 | **50** |
| attacking.stretch_m | 18.77 | 18.92 | **18.84** |
| attacking.width_m | 43.42 | 45.23 | **44.32** |
| defending.anchor_dist_m.defender | 17.52 | 18.04 | **17.78** |
| defending.anchor_dist_m.forward | 27.97 | 27.15 | **27.56** |
| defending.anchor_dist_m.goalkeeper | 2.47 | 2.50 | **2.49** |
| defending.anchor_dist_m.midfielder | 17.22 | 16.81 | **17.02** |
| defending.anchor_dist_shape_m.defender | 16.14 | 15.14 | **15.64** |
| defending.anchor_dist_shape_m.forward | 20.28 | 21.09 | **20.68** |
| defending.anchor_dist_shape_m.midfielder | 9.64 | 9.77 | **9.70** |
| defending.bbox_area_m2 | 1465.2 | 1456.4 | **1460.8** |
| defending.bbox_depth_m | 37.06 | 36.21 | **36.63** |
| defending.bbox_width_m | 38.04 | 38.40 | **38.22** |
| defending.length_m | 37.06 | 36.21 | **36.63** |
| defending.line_x_std_m | 5.51 | 5.39 | **5.45** |
| defending.line_x_variance_m2 | 55.59 | 53.16 | **54.37** |
| defending.nearest_mate_mean_m | 10.58 | 10.51 | **10.54** |
| defending.nearest_mate_p10_m | 5.74 | 5.73 | **5.74** |
| defending.pct_of_open_play | 48.94 | 51.06 | **50** |
| defending.pct_outfield_behind_ball | 69.57 | 71.73 | **70.65** |
| defending.stretch_m | 16.62 | 16.46 | **16.54** |
| defending.swarm2_pct | 0.01 | 0.05 | **0.03** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 38.04 | 38.40 | **38.22** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 27.64 | 29.31 | **28.48** |
| counterpress_pct | 63.09 | 54.77 | **58.93** |
| forward_recovery_speed_mps_0_5s | 7.04 | 7.29 | **7.16** |
| forward_sprint_share_0_5s | 66.26 | 70.86 | **68.56** |
| forward_sprint_share_0_5s_7mps | 58.80 | 63.42 | **61.11** |
| forwards_staying_high_mean | 1.92 | 1.27 | **1.60** |
| in_shape_at_turnover_pct | 59.29 | 60.26 | **59.77** |
| mid_recovery_speed_mps_0_5s | 6.53 | 6.64 | **6.58** |
| mid_sprint_share_0_5s | 60.51 | 60.73 | **60.62** |
| mid_sprint_share_0_5s_7mps | 51.97 | 52.10 | **52.03** |
| outfield_stamina_end_permille | 902.8 | 902.8 | **902.8** |
| pct_outfield_behind_ball_at_3s | 71.42 | 77.74 | **74.58** |
| pct_outfield_behind_ball_at_6s | 66.81 | 80.73 | **73.77** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 7.32 | 13.38 | **10.35** |
| time_to_shape_s | 0.92 | 0.86 | **0.89** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 17.92 | 21.96 | **19.94** |
| time_to_shape_static_s | 0.63 | 0.73 | **0.68** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 17.45 | 17.57 | **17.51** |
| cluster_pct | 4.99 | 4.31 | **4.65** |
| depth_m | 39.63 | 38.18 | **38.90** |
| forward_options_mean | 0.55 | 0.58 | **0.56** |
| nearest_option_dist_m | 13.48 | 13.09 | **13.29** |
| open_options_mean | 3.10 | 3.33 | **3.21** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 71.16 | 64.55 | **67.85** |
| passes_completed_tracked | 132.7 | 114 | **123.3** |
| release_pass_completed_pct | 25 | 58.33 | **41.67** |
| releases_per_10min | 3.66 | 4.33 | **4.00** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 1 | 1 | **1** |
| ticks_with_le1_option_pct | 27.64 | 23.32 | **25.48** |
| width_m | 42.88 | 44.56 | **43.72** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.31 | 11.33 | **11.32** |
| accel_gt10_pct | 42.38 | 42.57 | **42.47** |
| accel_mean_mps2 | 11.29 | 11.30 | **11.30** |
| class_time_pct.0 | 6.36 | 6.16 | **6.26** |
| class_time_pct.1 | 2.73 | 3.03 | **2.88** |
| class_time_pct.2 | 69.79 | 70.67 | **70.23** |
| class_time_pct.3 | 21.11 | 20.15 | **20.63** |
| dspeed_max_mps_per_tick | 6.40 | 6.31 | **6.35** |
| heading_change_p95_deg_per_tick_gt3mps | 4.09 | 4.09 | **4.09** |
| heading_change_pct.0_10 | 98.61 | 98.62 | **98.61** |
| heading_change_pct.10_45 | 1.39 | 1.38 | **1.38** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 7.14 | 6.73 | **6.94** |
| lateral_accel_mean_mps2 | 7.08 | 7.17 | **7.13** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 98.39 | 99.60 | **99.00** |
| side_flips_by_class.0_share_pct | 34.59 | 35.06 | **34.82** |
| side_flips_by_class.1_per_player_min | 37.19 | 36.84 | **37.01** |
| side_flips_by_class.1_share_pct | 5.64 | 6.36 | **6.00** |
| side_flips_by_class.2_per_player_min | 11.97 | 11.47 | **11.72** |
| side_flips_by_class.2_share_pct | 46.26 | 46.22 | **46.24** |
| side_flips_by_class.3_per_player_min | 11.55 | 10.79 | **11.17** |
| side_flips_by_class.3_share_pct | 13.51 | 12.36 | **12.94** |
| side_flips_cause.desired_per_player_min | 6.56 | 6.39 | **6.48** |
| side_flips_cause.filter_per_player_min | 9.88 | 9.41 | **9.65** |
| side_flips_cause.limiter_per_player_min | 0.82 | 0.91 | **0.87** |
| side_flips_cause.sampler_per_player_min | 0.80 | 0.80 | **0.80** |
| side_flips_per_player_min | 18.07 | 17.53 | **17.80** |
| side_flips_schmitt_per_player_min | 36.41 | 36.23 | **36.32** |
| side_flips_speed_ge3_per_player_min | 19.70 | 19.13 | **19.41** |
| side_flips_speed_lt3_per_player_min | 11.97 | 11.35 | **11.66** |
| speed_oscillation_pct | 3.67 | 3.65 | **3.66** |
| turn_rate_mean_deg_per_s | 86.92 | 86.73 | **86.82** |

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
| correction_vel_corrected_p50_mps | 0.30 | 0.31 | **0.30** |
| correction_vel_corrected_p99_mps | 12.27 | 11.40 | **11.84** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 13.08 | 12.55 | **12.82** |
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
| depth.mean_cm | 14.49 | 14.49 | **14.49** |
| depth.restart_onset_episodes_per_10min | 0.66 | 0.66 | **0.66** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.66 | 0.66 | **0.66** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 44.46 | 44.91 | **44.68** |
| dual_chaser_pct_of_loose | 16.06 | 16.26 | **16.16** |
| dual_chaser_ticks_per_min | 370.8 | 374.7 | **372.7** |
| engagers3_pct_of_carrier_ticks | 0.05 | 0 | **0.03** |
| engagers3_ticks_per_min | 0.37 | 0 | **0.18** |
| mark_steal_per_defender_min | 0.26 | 0.18 | **0.22** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 24.33 | 25.33 | **24.83** |
| headers_clear | 1.33 | 1 | **1.17** |
| headers_pass | 21.67 | 20.67 | **21.17** |
| headers_shot | 1.33 | 3.67 | **2.50** |
| jumps_gk | 3.67 | 3.33 | **3.50** |
| jumps_outfield | 61 | 61 | **61** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.94 | 36.63 | 31-46 |
| width_m | 44.32 | 38.22 | 35-48 |
| stretch_m | 18.84 (outside) | 16.54 (outside) | 7-16 |
| nearest_mate_mean_m | 11.79 | 10.54 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.84 | 5.74 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 professional vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `b24c4ffe6dbd9282` | |
| 2 | `60906e62058f209c` | |
| 3 | `25b107833a001b74` | |

Match meta (mean over seeds): goals_total = 2, open_play_minutes = 10.00, open_play_pct_of_ticks = 96.84, shots_total = 11, ticks_simulated = 37194

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 1.33 | **1.33** |
| goals | 1.33 | 0.67 | **1** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 82.04 | 78.71 | **80.37** |
| possession_pct | 55.60 | 44.40 | **50** |
| shots | 5 | 6 | **5.50** |
| shots_on_target | 2 | 3 | **2.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5 | 6 | **5.50** |
| goals_per_shot | 0.22 | 0.11 | **0.17** |
| mean_distance_m | 11.54 | 13.36 | **12.45** |
| outside_box_pct | 0 | 5.13 | **2.56** |
| penalties | 0 | 0 | **0** |
| per_10min | 5.00 | 6.00 | **5.50** |
| sot_pct | 38.89 | 65.38 | **52.14** |
| xg | 0.93 | 0.89 | **0.91** |
| xg_per_10min | 0.93 | 0.89 | **0.91** |
| xg_per_shot | 0.19 | 0.15 | **0.17** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 140.0 | 136.6 | **138.3** |
| clearances_per_10min | 5.00 | 4.33 | **4.67** |
| completion.ground_pct | 93.19 | 87.35 | **90.27** |
| completion.lofted_pct | 32.37 | 27.93 | **30.15** |
| completion.switch_pct | NaN | 33.33 | **33.33** |
| completion.through_pct | 88.48 | 90.72 | **89.60** |
| completion_pct | 76.22 | 73.02 | **74.62** |
| forward_share_pct | 65.25 | 58.96 | **62.11** |
| ground_share_pct | 42.95 | 41.72 | **42.34** |
| intercepted_pct | 19.83 | 22.27 | **21.05** |
| lofted_share_pct | 25.29 | 26.14 | **25.72** |
| mean_length_m | 15.53 | 16.38 | **15.96** |
| restart_passes_per_10min | 8.33 | 6.33 | **7.33** |
| switch_share_pct | 0 | 0.63 | **0.31** |
| through_share_pct | 31.76 | 32.14 | **31.95** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 22.33 | 19.99 | **21.16** |
| interceptions_per_10min | 28.99 | 28.66 | **28.82** |
| tackle_attempts_per_10min | 13.00 | 20.33 | **16.66** |
| tackle_success_pct | 59.63 | 69.08 | **64.36** |
| tackles_won_per_10min | 7.00 | 14.00 | **10.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.36 | 0.30 | **0.33** |
| closing_down_median_s | 0 | 0.04 | **0.02** |
| closing_down_unpressed_pct | 52.23 | 45.67 | **48.95** |
| pressure_share_pct | 27.04 | 27.07 | **27.06** |
| receptions_per_10min | 147.3 | 157.6 | **152.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 3.70 | 2.38 | **3.04** |
| goals_within_10s_per_10min | 0.33 | 0.33 | **0.33** |
| high_turnovers_won_per_10min | 9.00 | 9.66 | **9.33** |
| shot_pct_of_high_turnovers | 25.93 | 20.89 | **23.41** |
| shots_within_10s_per_10min | 2.33 | 2.33 | **2.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.33 | **0.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 1.33 | **1.33** |
| fouls.challenge_per_10min | 1.00 | 1.33 | **1.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 1.33 | **1.33** |
| fouls_per_yellow | 3 | NaN | **3** |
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
| carrier_episodes_per_10min | 11.66 | 11.00 | **11.33** |
| controlled_player_episodes_per_10min | 81.31 | 84.31 | **82.81** |
| episodes_per_10min | 119.6 | 119.6 | **119.6** |
| initiated_per_10min | 58.65 | 60.98 | **59.82** |
| off_ball_episodes_per_10min | 96.97 | 96.97 | **96.97** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 33.33 | 50 | **41.67** |
| catches | 1.33 | 0.33 | **0.83** |
| claims_non_save | 0 | 1.33 | **0.67** |
| dive.count | 3.67 | 3 | **3.33** |
| dive.down_max_ticks | 48 | 35.33 | **41.67** |
| dive.down_mean_ticks | 37.43 | 21.87 | **29.65** |
| dive.duration_max_ticks | 76 | 50.67 | **63.33** |
| dive.duration_mean_ticks | 60.11 | 28.87 | **44.49** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 1 | 0.33 | **0.67** |
| dive.in_goal_scored_pct | 11.11 | 13.33 | **12.22** |
| dive.live_ball_down.airborne_ticks_per_10min | 52.99 | 16.67 | **34.83** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 55.32 | 22.00 | **38.66** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 11.99 | 15 | **13.50** |
| dive.live_ball_down_ticks | 67.33 | 37 | **52.17** |
| dive.live_ball_down_ticks_per_10min | 67.31 | 37.00 | **52.16** |
| dive.per_10min | 3.67 | 3.00 | **3.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 115.1 | 58.33 | **86.71** |
| excursion_mean_s | 1.06 | 1.34 | **1.20** |
| excursions_gt1s_per_10min | 1 | 3.00 | **2.00** |
| gathers | 1.33 | 1.67 | **1.50** |
| goals_conceded | 0.67 | 1.33 | **1** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 0.67 | **0.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.89 | 0.64 | **1.27** |
| hands.hold_mean_s | 2.57 | 0.64 | **1.60** |
| hands.holds | 1.33 | 1 | **1.17** |
| line_dist_at_conceded_shot_mean_m | 2.17 | 2.33 | **2.25** |
| line_dist_max_m | 7.51 | 9.74 | **8.63** |
| line_dist_mean_m | 4.51 | 4.60 | **4.56** |
| parries | 1.67 | 0.33 | **1** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.51 | 0.95 | **0.73** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 3 | 4.33 | **3.67** |
| rush_per_10min | 3.00 | 4.33 | **3.67** |
| saves | 3 | 0.67 | **1.83** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 16.38 | 20.03 | **18.20** |
| attacking.anchor_dist_m.forward | 17.87 | 23.72 | **20.79** |
| attacking.anchor_dist_m.goalkeeper | 2.20 | 2.29 | **2.25** |
| attacking.anchor_dist_m.midfielder | 14.19 | 15.99 | **15.09** |
| attacking.anchor_dist_shape_m.defender | 13.57 | 16.45 | **15.01** |
| attacking.anchor_dist_shape_m.forward | 14.11 | 18.91 | **16.51** |
| attacking.anchor_dist_shape_m.midfielder | 9.47 | 9.98 | **9.73** |
| attacking.bbox_area_m2 | 1998.7 | 1803.9 | **1901.3** |
| attacking.bbox_depth_m | 42.61 | 39.18 | **40.90** |
| attacking.bbox_width_m | 45.92 | 44.65 | **45.29** |
| attacking.length_m | 42.61 | 39.18 | **40.90** |
| attacking.nearest_mate_mean_m | 12.47 | 11.78 | **12.12** |
| attacking.nearest_mate_p10_m | 7.17 | 5.71 | **6.44** |
| attacking.pct_of_open_play | 59.12 | 40.88 | **50** |
| attacking.stretch_m | 19.74 | 18.73 | **19.23** |
| attacking.width_m | 45.92 | 44.65 | **45.29** |
| defending.anchor_dist_m.defender | 15.99 | 18.70 | **17.35** |
| defending.anchor_dist_m.forward | 24.31 | 25.60 | **24.95** |
| defending.anchor_dist_m.goalkeeper | 2.48 | 2.57 | **2.52** |
| defending.anchor_dist_m.midfielder | 16.29 | 15.16 | **15.72** |
| defending.anchor_dist_shape_m.defender | 14.56 | 17.21 | **15.89** |
| defending.anchor_dist_shape_m.forward | 17.32 | 21.22 | **19.27** |
| defending.anchor_dist_shape_m.midfielder | 9.36 | 10.17 | **9.77** |
| defending.bbox_area_m2 | 1424.4 | 1292.7 | **1358.5** |
| defending.bbox_depth_m | 36.44 | 34.28 | **35.36** |
| defending.bbox_width_m | 37.73 | 35.95 | **36.84** |
| defending.length_m | 36.44 | 34.28 | **35.36** |
| defending.line_x_std_m | 5.45 | 4.07 | **4.76** |
| defending.line_x_variance_m2 | 54.03 | 36.63 | **45.33** |
| defending.nearest_mate_mean_m | 10.33 | 9.83 | **10.08** |
| defending.nearest_mate_p10_m | 5.84 | 4.84 | **5.34** |
| defending.pct_of_open_play | 40.88 | 59.12 | **50** |
| defending.pct_outfield_behind_ball | 74.07 | 76.51 | **75.29** |
| defending.stretch_m | 16.56 | 15.73 | **16.15** |
| defending.swarm2_pct | 0.04 | 0.23 | **0.14** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.73 | 35.95 | **36.84** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 26.99 | 20.99 | **23.99** |
| counterpress_pct | 62.07 | 61.50 | **61.78** |
| forward_recovery_speed_mps_0_5s | 7.26 | 6.95 | **7.10** |
| forward_sprint_share_0_5s | 69.05 | 63.50 | **66.27** |
| forward_sprint_share_0_5s_7mps | 62.05 | 56.98 | **59.51** |
| forwards_staying_high_mean | 1.80 | 1.67 | **1.73** |
| in_shape_at_turnover_pct | 60.88 | 66.35 | **63.62** |
| mid_recovery_speed_mps_0_5s | 6.65 | 6.44 | **6.54** |
| mid_sprint_share_0_5s | 62.88 | 57.20 | **60.04** |
| mid_sprint_share_0_5s_7mps | 53.23 | 48.03 | **50.63** |
| outfield_stamina_end_permille | 928.8 | 924.0 | **926.4** |
| pct_outfield_behind_ball_at_3s | 75.88 | 79.03 | **77.46** |
| pct_outfield_behind_ball_at_6s | 69.44 | 69.05 | **69.25** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 5.37 | 22.09 | **13.73** |
| time_to_shape_s | 0.77 | 0.78 | **0.78** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 14.91 | 32.24 | **23.58** |
| time_to_shape_static_s | 0.60 | 0.55 | **0.57** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 15.36 | 13.20 | **14.28** |
| cluster_pct | 5.31 | 5.61 | **5.46** |
| depth_m | 40.47 | 37.06 | **38.77** |
| forward_options_mean | 0.58 | 0.63 | **0.60** |
| nearest_option_dist_m | 13.12 | 12.90 | **13.01** |
| open_options_mean | 3.24 | 3.52 | **3.38** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 65.64 | 64.91 | **65.28** |
| passes_completed_tracked | 108 | 98.67 | **103.3** |
| release_pass_completed_pct | 41.67 | 41.67 | **41.67** |
| releases_per_10min | 3.67 | 3.33 | **3.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1.33 | 0.67 | **1.00** |
| ticks_with_le1_option_pct | 26.80 | 23.82 | **25.31** |
| width_m | 43.64 | 43.52 | **43.58** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.89 | 9.82 | **9.85** |
| accel_gt10_pct | 36.87 | 36.45 | **36.66** |
| accel_mean_mps2 | 9.86 | 9.80 | **9.83** |
| class_time_pct.0 | 6.89 | 6.70 | **6.79** |
| class_time_pct.1 | 2.28 | 2.45 | **2.37** |
| class_time_pct.2 | 60.04 | 69.98 | **65.01** |
| class_time_pct.3 | 30.79 | 20.87 | **25.83** |
| dspeed_max_mps_per_tick | 6.83 | 6.80 | **6.82** |
| heading_change_p95_deg_per_tick_gt3mps | 4.05 | 4.15 | **4.10** |
| heading_change_pct.0_10 | 98.62 | 98.65 | **98.64** |
| heading_change_pct.10_45 | 1.37 | 1.34 | **1.36** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 5.83 | 5.50 | **5.66** |
| lateral_accel_mean_mps2 | 7.05 | 7.70 | **7.37** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 80.71 | 78.02 | **79.36** |
| side_flips_by_class.0_share_pct | 36.50 | 34.64 | **35.57** |
| side_flips_by_class.1_per_player_min | 37.96 | 38.77 | **38.36** |
| side_flips_by_class.1_share_pct | 5.64 | 6.56 | **6.10** |
| side_flips_by_class.2_per_player_min | 11.36 | 9.48 | **10.42** |
| side_flips_by_class.2_share_pct | 45.19 | 46.18 | **45.69** |
| side_flips_by_class.3_per_player_min | 7.82 | 8.78 | **8.30** |
| side_flips_by_class.3_share_pct | 12.68 | 12.61 | **12.64** |
| side_flips_cause.desired_per_player_min | 5.80 | 5.35 | **5.57** |
| side_flips_cause.filter_per_player_min | 7.90 | 7.79 | **7.85** |
| side_flips_cause.limiter_per_player_min | 0.68 | 0.63 | **0.66** |
| side_flips_cause.sampler_per_player_min | 0.68 | 0.68 | **0.68** |
| side_flips_per_player_min | 15.07 | 14.45 | **14.76** |
| side_flips_schmitt_per_player_min | 31.51 | 30.77 | **31.14** |
| side_flips_speed_ge3_per_player_min | 19.94 | 18.12 | **19.03** |
| side_flips_speed_lt3_per_player_min | 8.22 | 8.33 | **8.28** |
| speed_oscillation_pct | 4.39 | 3.68 | **4.03** |
| turn_rate_mean_deg_per_s | 85.90 | 91.16 | **88.53** |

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
| correction_vel_corrected_p50_mps | 0.36 | 0.36 | **0.36** |
| correction_vel_corrected_p99_mps | 12.25 | 11.90 | **12.08** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 13.24 | 13.18 | **13.21** |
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
| cruise_over72_pct | 37.39 | 38.30 | **37.84** |
| dual_chaser_pct_of_loose | 12.03 | 13.30 | **12.67** |
| dual_chaser_ticks_per_min | 292.4 | 325.3 | **308.8** |
| engagers3_pct_of_carrier_ticks | 0 | 0.10 | **0.05** |
| engagers3_ticks_per_min | 0 | 0.70 | **0.35** |
| mark_steal_per_defender_min | 0.12 | 0.17 | **0.14** |
| max_simultaneous_chasers | 4 | 4.67 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 22.67 | 21 | **21.83** |
| headers_clear | 1.33 | 0 | **0.67** |
| headers_pass | 20 | 18 | **19** |
| headers_shot | 1.33 | 3 | **2.17** |
| jumps_gk | 3.33 | 1.33 | **2.33** |
| jumps_outfield | 51.67 | 50 | **50.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.90 | 35.36 | 31-46 |
| width_m | 45.29 | 36.84 | 35-48 |
| stretch_m | 19.23 (outside) | 16.15 (outside) | 7-16 |
| nearest_mate_mean_m | 12.12 | 10.08 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.44 | 5.34 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 legendary vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `46b36dd85f02d46c` | |
| 2 | `3658feac05d851f8` | |
| 3 | `9855abd7d2aede03` | |

Match meta (mean over seeds): goals_total = 3, open_play_minutes = 10.01, open_play_pct_of_ticks = 96.06, shots_total = 9.33, ticks_simulated = 37501.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.67 | 1.33 | **1.50** |
| goals | 1.67 | 1.33 | **1.50** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 78.76 | 80.47 | **79.61** |
| possession_pct | 52.34 | 47.66 | **50** |
| shots | 5 | 4.33 | **4.67** |
| shots_on_target | 2.33 | 2.67 | **2.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5 | 4.33 | **4.67** |
| goals_per_shot | 0.27 | 0.32 | **0.30** |
| mean_distance_m | 10.98 | 12.08 | **11.53** |
| outside_box_pct | 0 | 6.67 | **3.33** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 5.00 | 4.33 | **4.66** |
| sot_pct | 40.48 | 61.67 | **51.07** |
| xg | 0.95 | 0.95 | **0.95** |
| xg_per_10min | 0.95 | 0.95 | **0.95** |
| xg_per_shot | 0.19 | 0.23 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 161.3 | 170.9 | **166.1** |
| clearances_per_10min | 4.33 | 5.66 | **5.00** |
| completion.ground_pct | 89.49 | 86.70 | **88.09** |
| completion.lofted_pct | 33.87 | 29.66 | **31.76** |
| completion.switch_pct | 50 | 50 | **50** |
| completion.through_pct | 88.82 | 93.47 | **91.14** |
| completion_pct | 75.19 | 75.54 | **75.37** |
| forward_share_pct | 61.98 | 60.24 | **61.11** |
| ground_share_pct | 44.69 | 42.30 | **43.50** |
| intercepted_pct | 21.48 | 19.70 | **20.59** |
| lofted_share_pct | 25.41 | 23.27 | **24.34** |
| mean_length_m | 16.25 | 16.23 | **16.24** |
| restart_passes_per_10min | 6.66 | 8.00 | **7.33** |
| switch_share_pct | 0.42 | 0.42 | **0.42** |
| through_share_pct | 29.90 | 34.42 | **32.16** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 24.99 | 25.65 | **25.32** |
| interceptions_per_10min | 32.98 | 34.65 | **33.82** |
| tackle_attempts_per_10min | 16.99 | 15.66 | **16.33** |
| tackle_success_pct | 77.82 | 59.71 | **68.77** |
| tackles_won_per_10min | 13.00 | 9.66 | **11.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.28 | 0.36 | **0.32** |
| closing_down_median_s | 0.02 | 0.05 | **0.04** |
| closing_down_unpressed_pct | 60.68 | 59.02 | **59.85** |
| pressure_share_pct | 17.54 | 24.73 | **21.13** |
| receptions_per_10min | 186.9 | 175.9 | **181.4** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 10.23 | 13.89 | **12.06** |
| goals_within_10s_per_10min | 1.00 | 1.33 | **1.17** |
| high_turnovers_won_per_10min | 12.00 | 9.99 | **10.99** |
| shot_pct_of_high_turnovers | 28.54 | 13.89 | **21.22** |
| shots_within_10s_per_10min | 3.00 | 1.33 | **2.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.33 | 1.67 | **1.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.67 | 1.33 | **1.50** |
| fouls.challenge_per_10min | 1.00 | 0.67 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.67 | 0.67 | **0.67** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.67 | 1.33 | **1.50** |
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
| carrier_episodes_per_10min | 11.00 | 11.99 | **11.49** |
| controlled_player_episodes_per_10min | 92.29 | 95.62 | **93.96** |
| episodes_per_10min | 132.6 | 132.6 | **132.6** |
| initiated_per_10min | 66.97 | 65.64 | **66.30** |
| off_ball_episodes_per_10min | 109.6 | 109.6 | **109.6** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 88.89 | 33.33 | **61.11** |
| catches | 1.67 | 0.67 | **1.17** |
| claims_non_save | 0 | 0.33 | **0.17** |
| dive.count | 3 | 2.67 | **2.83** |
| dive.down_max_ticks | 53.33 | 33.67 | **43.50** |
| dive.down_mean_ticks | 33.64 | 25.67 | **29.65** |
| dive.duration_max_ticks | 81.67 | 50.67 | **66.17** |
| dive.duration_mean_ticks | 50.44 | 39.73 | **45.09** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0.33 | **0.33** |
| dive.in_goal_scored_pct | 16.67 | 13.33 | **15** |
| dive.live_ball_down.airborne_ticks_per_10min | 36.32 | 28 | **32.16** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 36.99 | 35 | **36.00** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 1.33 | 1.67 | **1.50** |
| dive.live_ball_down_ticks | 38.33 | 36.67 | **37.50** |
| dive.live_ball_down_ticks_per_10min | 38.32 | 36.67 | **37.50** |
| dive.per_10min | 3.00 | 2.67 | **2.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 99.33 | 82.27 | **90.80** |
| excursion_mean_s | 0.56 | 1.16 | **0.86** |
| excursions_gt1s_per_10min | 1.67 | 2.00 | **1.83** |
| gathers | 1.67 | 1 | **1.33** |
| goals_conceded | 1.33 | 1.67 | **1.50** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 1.33 | **1** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.33 | 1.08 | **1.71** |
| hands.hold_mean_s | 2.11 | 1.62 | **1.86** |
| hands.holds | 1.67 | 0.67 | **1.17** |
| line_dist_at_conceded_shot_mean_m | 3.41 | 3.10 | **3.25** |
| line_dist_max_m | 7.05 | 7.82 | **7.43** |
| line_dist_mean_m | 4.60 | 4.58 | **4.59** |
| parries | 0.33 | 1 | **0.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.71 | 0.91 | **0.81** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 4.33 | 4.67 | **4.50** |
| rush_per_10min | 4.33 | 4.66 | **4.50** |
| saves | 2 | 1.67 | **1.83** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 16.61 | 18.45 | **17.53** |
| attacking.anchor_dist_m.forward | 22.93 | 25.28 | **24.11** |
| attacking.anchor_dist_m.goalkeeper | 2.25 | 2.25 | **2.25** |
| attacking.anchor_dist_m.midfielder | 16.35 | 15.70 | **16.02** |
| attacking.anchor_dist_shape_m.defender | 12.83 | 14.35 | **13.59** |
| attacking.anchor_dist_shape_m.forward | 18.66 | 20.34 | **19.50** |
| attacking.anchor_dist_shape_m.midfielder | 10.92 | 9.26 | **10.09** |
| attacking.bbox_area_m2 | 1803.7 | 1766.5 | **1785.1** |
| attacking.bbox_depth_m | 40.31 | 38.47 | **39.39** |
| attacking.bbox_width_m | 43.71 | 44.49 | **44.10** |
| attacking.length_m | 40.31 | 38.47 | **39.39** |
| attacking.nearest_mate_mean_m | 11.94 | 11.62 | **11.78** |
| attacking.nearest_mate_p10_m | 6.23 | 5.69 | **5.96** |
| attacking.pct_of_open_play | 50.17 | 49.83 | **50** |
| attacking.stretch_m | 18.94 | 18.58 | **18.76** |
| attacking.width_m | 43.71 | 44.49 | **44.10** |
| defending.anchor_dist_m.defender | 16.03 | 16.88 | **16.45** |
| defending.anchor_dist_m.forward | 26.55 | 27.35 | **26.95** |
| defending.anchor_dist_m.goalkeeper | 2.49 | 2.52 | **2.50** |
| defending.anchor_dist_m.midfielder | 16.99 | 15.47 | **16.23** |
| defending.anchor_dist_shape_m.defender | 14.41 | 15.53 | **14.97** |
| defending.anchor_dist_shape_m.forward | 19.25 | 21.26 | **20.25** |
| defending.anchor_dist_shape_m.midfielder | 10.72 | 9.09 | **9.90** |
| defending.bbox_area_m2 | 1442.3 | 1376.8 | **1409.5** |
| defending.bbox_depth_m | 36.77 | 34.90 | **35.83** |
| defending.bbox_width_m | 37.69 | 37.78 | **37.74** |
| defending.length_m | 36.77 | 34.90 | **35.83** |
| defending.line_x_std_m | 5.18 | 4.82 | **5.00** |
| defending.line_x_variance_m2 | 49.65 | 41.95 | **45.80** |
| defending.nearest_mate_mean_m | 10.69 | 10.30 | **10.49** |
| defending.nearest_mate_p10_m | 6.01 | 5.63 | **5.82** |
| defending.pct_of_open_play | 49.83 | 50.17 | **50** |
| defending.pct_outfield_behind_ball | 72.76 | 70.14 | **71.45** |
| defending.stretch_m | 16.72 | 16.10 | **16.41** |
| defending.swarm2_pct | 0.21 | 0.12 | **0.16** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.69 | 37.78 | **37.74** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 26.32 | 28.65 | **27.49** |
| counterpress_pct | 61.24 | 55.02 | **58.13** |
| forward_recovery_speed_mps_0_5s | 7.15 | 7.14 | **7.15** |
| forward_sprint_share_0_5s | 67.36 | 66.49 | **66.92** |
| forward_sprint_share_0_5s_7mps | 60.53 | 59.95 | **60.24** |
| forwards_staying_high_mean | 1.24 | 1.74 | **1.49** |
| in_shape_at_turnover_pct | 58.33 | 53.59 | **55.96** |
| mid_recovery_speed_mps_0_5s | 6.65 | 6.71 | **6.68** |
| mid_sprint_share_0_5s | 62.19 | 62.06 | **62.13** |
| mid_sprint_share_0_5s_7mps | 53.50 | 53.07 | **53.28** |
| outfield_stamina_end_permille | 896.5 | 889.8 | **893.1** |
| pct_outfield_behind_ball_at_3s | 77.05 | 68.45 | **72.75** |
| pct_outfield_behind_ball_at_6s | 80.08 | 74.69 | **77.39** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 9.22 | 15.35 | **12.29** |
| time_to_shape_s | 0.79 | 1.10 | **0.94** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 19.19 | 29.59 | **24.39** |
| time_to_shape_static_s | 0.59 | 0.84 | **0.71** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 17.21 | 16.02 | **16.62** |
| cluster_pct | 4.13 | 6.68 | **5.41** |
| depth_m | 39.36 | 37.38 | **38.37** |
| forward_options_mean | 0.49 | 0.66 | **0.58** |
| nearest_option_dist_m | 14.07 | 12.76 | **13.42** |
| open_options_mean | 3.25 | 3.78 | **3.52** |
| open_options_p10 | 0.33 | 0 | **0.17** |
| pass_target_open_pct | 73.03 | 74.92 | **73.98** |
| passes_completed_tracked | 121.7 | 131.7 | **126.7** |
| release_pass_completed_pct | 44.44 | 83.33 | **63.89** |
| releases_per_10min | 4.00 | 2.67 | **3.33** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1.33 | 1.00 | **1.17** |
| ticks_with_le1_option_pct | 22.17 | 16.56 | **19.37** |
| width_m | 43.00 | 44.57 | **43.79** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.21 | 11.23 | **11.22** |
| accel_gt10_pct | 42.10 | 42.06 | **42.08** |
| accel_mean_mps2 | 11.19 | 11.19 | **11.19** |
| class_time_pct.0 | 6.41 | 6.29 | **6.35** |
| class_time_pct.1 | 2.66 | 2.83 | **2.74** |
| class_time_pct.2 | 69.52 | 70.75 | **70.14** |
| class_time_pct.3 | 21.40 | 20.13 | **20.77** |
| dspeed_max_mps_per_tick | 6.78 | 6.30 | **6.54** |
| heading_change_p95_deg_per_tick_gt3mps | 4.07 | 4.08 | **4.08** |
| heading_change_pct.0_10 | 98.65 | 98.60 | **98.63** |
| heading_change_pct.10_45 | 1.34 | 1.39 | **1.37** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.53 | 6.69 | **6.61** |
| lateral_accel_mean_mps2 | 7.10 | 7.04 | **7.07** |
| reversals_per_player_min | 0.01 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 92.81 | 96.22 | **94.52** |
| side_flips_by_class.0_share_pct | 34.76 | 35.30 | **35.03** |
| side_flips_by_class.1_per_player_min | 36.57 | 35.08 | **35.82** |
| side_flips_by_class.1_share_pct | 5.68 | 5.77 | **5.73** |
| side_flips_by_class.2_per_player_min | 11.44 | 11.08 | **11.26** |
| side_flips_by_class.2_share_pct | 46.45 | 45.70 | **46.07** |
| side_flips_by_class.3_per_player_min | 10.47 | 11.28 | **10.88** |
| side_flips_by_class.3_share_pct | 13.11 | 13.23 | **13.17** |
| side_flips_cause.desired_per_player_min | 6.35 | 6.38 | **6.36** |
| side_flips_cause.filter_per_player_min | 9.30 | 9.32 | **9.31** |
| side_flips_cause.limiter_per_player_min | 0.80 | 0.81 | **0.80** |
| side_flips_cause.sampler_per_player_min | 0.68 | 0.65 | **0.67** |
| side_flips_per_player_min | 17.12 | 17.16 | **17.14** |
| side_flips_schmitt_per_player_min | 37.11 | 36.75 | **36.93** |
| side_flips_speed_ge3_per_player_min | 18.63 | 18.37 | **18.50** |
| side_flips_speed_lt3_per_player_min | 11.03 | 12.12 | **11.58** |
| speed_oscillation_pct | 3.55 | 3.66 | **3.61** |
| turn_rate_mean_deg_per_s | 86.03 | 85.63 | **85.83** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.04 | 0.04 | **0.04** |
| any.events_per_min | 0.07 | 0.07 | **0.07** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.10 | 0.10 | **0.10** |
| any.ticks_per_min | 0.10 | 0.10 | **0.10** |
| correction_vel_corrected_p50_mps | 0.31 | 0.32 | **0.31** |
| correction_vel_corrected_p99_mps | 12.08 | 12.73 | **12.41** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 13.50 | 13.33 | **13.41** |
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
| teammate.depth_mean_m | 0.04 | 0 | **0.02** |
| teammate.events_per_min | 0.07 | 0 | **0.03** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.10 | 0 | **0.05** |
| teammate.ticks_per_min | 0.10 | 0 | **0.05** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.33 | 7.33 | **7.33** |
| depth.mean_cm | 11.19 | 11.19 | **11.19** |
| depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 44.42 | 45.56 | **44.99** |
| dual_chaser_pct_of_loose | 13.80 | 15.81 | **14.81** |
| dual_chaser_ticks_per_min | 328.0 | 375.5 | **351.8** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.13 | 0.06 | **0.09** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 24.33 | 26 | **25.17** |
| headers_clear | 0 | 0.33 | **0.17** |
| headers_pass | 23.67 | 23.67 | **23.67** |
| headers_shot | 0.67 | 2 | **1.33** |
| jumps_gk | 3 | 3.33 | **3.17** |
| jumps_outfield | 55.67 | 61 | **58.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.39 | 35.83 | 31-46 |
| width_m | 44.10 | 37.74 | 35-48 |
| stretch_m | 18.76 (outside) | 16.41 (outside) | 7-16 |
| nearest_mate_mean_m | 11.78 | 10.49 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.96 | 5.82 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 world_class vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `d42fb30be0220378` | |
| 2 | `cf431df943024989` | |
| 3 | `14a241f2b41d1e45` | |

Match meta (mean over seeds): goals_total = 2.33, open_play_minutes = 10.00, open_play_pct_of_ticks = 96.31, shots_total = 13, ticks_simulated = 37396.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 2.33 | 1.67 | **2** |
| goals | 1.33 | 1 | **1.17** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 83.21 | 80.66 | **81.93** |
| possession_pct | 48.86 | 51.14 | **50** |
| shots | 5.33 | 7.67 | **6.50** |
| shots_on_target | 2.33 | 4.67 | **3.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5.33 | 7.67 | **6.50** |
| goals_per_shot | 0.23 | 0.12 | **0.18** |
| mean_distance_m | 13.27 | 11.61 | **12.44** |
| outside_box_pct | 8.33 | 4.17 | **6.25** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 5.33 | 7.66 | **6.50** |
| sot_pct | 39.05 | 61.31 | **50.18** |
| xg | 1.02 | 1.47 | **1.25** |
| xg_per_10min | 1.02 | 1.47 | **1.24** |
| xg_per_shot | 0.19 | 0.19 | **0.19** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 177.9 | 164.3 | **171.1** |
| clearances_per_10min | 5.00 | 5.00 | **5.00** |
| completion.ground_pct | 93.08 | 90.61 | **91.85** |
| completion.lofted_pct | 39.48 | 35.30 | **37.39** |
| completion.switch_pct | NaN | 50 | **50** |
| completion.through_pct | 93.70 | 91.38 | **92.54** |
| completion_pct | 80.88 | 77.15 | **79.01** |
| forward_share_pct | 64.06 | 62.43 | **63.24** |
| ground_share_pct | 44.18 | 43.02 | **43.60** |
| intercepted_pct | 14.62 | 19.15 | **16.89** |
| lofted_share_pct | 23.22 | 25.09 | **24.16** |
| mean_length_m | 16.32 | 15.75 | **16.04** |
| restart_passes_per_10min | 8.00 | 8.66 | **8.33** |
| switch_share_pct | 0 | 0.40 | **0.20** |
| through_share_pct | 32.60 | 31.89 | **32.25** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 23.66 | 21.32 | **22.49** |
| interceptions_per_10min | 31.32 | 25.99 | **28.65** |
| tackle_attempts_per_10min | 14.99 | 18.66 | **16.83** |
| tackle_success_pct | 62.26 | 65.76 | **64.01** |
| tackles_won_per_10min | 9.33 | 12.33 | **10.83** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.44 | 0.32 | **0.38** |
| closing_down_median_s | 0.01 | 0.04 | **0.03** |
| closing_down_unpressed_pct | 62.43 | 61.52 | **61.98** |
| pressure_share_pct | 23.92 | 22.91 | **23.41** |
| receptions_per_10min | 175.6 | 193.6 | **184.6** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 6.67 | 0 | **3.33** |
| goals_within_10s_per_10min | 0.67 | 0 | **0.33** |
| high_turnovers_won_per_10min | 10.99 | 9.33 | **10.16** |
| shot_pct_of_high_turnovers | 28.46 | 21.34 | **24.90** |
| shots_within_10s_per_10min | 3.00 | 2.33 | **2.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 1.67 | **1** |
| blue_cards | 0 | 0 | **0** |
| fouls | 2.33 | 1.67 | **2** |
| fouls.challenge_per_10min | 1.00 | 1.33 | **1.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 1.33 | 0.33 | **0.83** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 2.33 | 1.67 | **2.00** |
| fouls_per_yellow | 2.75 | NaN | **2.75** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.33 | 0 | **0.17** |
| penalties_conceded | 0 | 0.33 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 1 | 0 | **0.50** |
| yellow_cards_per_10min | 1.00 | 0 | **0.50** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 11.33 | 10.33 | **10.83** |
| controlled_player_episodes_per_10min | 97.62 | 98.29 | **97.96** |
| episodes_per_10min | 133.9 | 133.9 | **133.9** |
| initiated_per_10min | 69.97 | 63.98 | **66.97** |
| off_ball_episodes_per_10min | 112.3 | 112.3 | **112.3** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 40 | 83.33 | **61.67** |
| catches | 2 | 2 | **2** |
| claims_non_save | 0.67 | 0.33 | **0.50** |
| dive.count | 4.67 | 4.33 | **4.50** |
| dive.down_max_ticks | 46 | 37.33 | **41.67** |
| dive.down_mean_ticks | 21.27 | 15.67 | **18.47** |
| dive.duration_max_ticks | 74.67 | 71.67 | **73.17** |
| dive.duration_mean_ticks | 34.12 | 35.83 | **34.98** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0.67 | **0.50** |
| dive.in_goal_scored_pct | 8.33 | 5.56 | **6.94** |
| dive.live_ball_down.airborne_ticks_per_10min | 42.31 | 40.66 | **41.48** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 45.64 | 46.99 | **46.32** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 20.99 | 0.67 | **10.83** |
| dive.live_ball_down_ticks | 66.67 | 47.67 | **57.17** |
| dive.live_ball_down_ticks_per_10min | 66.63 | 47.66 | **57.14** |
| dive.per_10min | 4.66 | 4.33 | **4.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 60.18 | 70.17 | **65.18** |
| excursion_mean_s | 1.34 | 1.41 | **1.38** |
| excursions_gt1s_per_10min | 2.66 | 2.67 | **2.67** |
| gathers | 2.67 | 2.33 | **2.50** |
| goals_conceded | 1 | 1.33 | **1.17** |
| goals_conceded_gk_gt3m_off_line | 0 | 0.67 | **0.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.06 | 2.46 | **1.76** |
| hands.hold_mean_s | 1.14 | 2.11 | **1.62** |
| hands.holds | 2.33 | 2.33 | **2.33** |
| line_dist_at_conceded_shot_mean_m | 1.60 | 1.81 | **1.70** |
| line_dist_max_m | 8.45 | 7.99 | **8.22** |
| line_dist_mean_m | 4.49 | 4.60 | **4.55** |
| parries | 2.67 | 0 | **1.33** |
| parry_central_rest_pct | 0 | NaN | **0** |
| pct_outside_6yd | 0.87 | 0.85 | **0.86** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 4 | 3.67 | **3.83** |
| rush_per_10min | 4.00 | 3.67 | **3.83** |
| saves | 4.67 | 2.33 | **3.50** |
| tips_over | 0 | 0.33 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.58 | 21.15 | **19.86** |
| attacking.anchor_dist_m.forward | 21.00 | 21.97 | **21.48** |
| attacking.anchor_dist_m.goalkeeper | 2.23 | 2.25 | **2.24** |
| attacking.anchor_dist_m.midfielder | 16.05 | 17.01 | **16.53** |
| attacking.anchor_dist_shape_m.defender | 15.31 | 15.98 | **15.65** |
| attacking.anchor_dist_shape_m.forward | 15.82 | 16.81 | **16.32** |
| attacking.anchor_dist_shape_m.midfielder | 10.00 | 10.31 | **10.15** |
| attacking.bbox_area_m2 | 1870.7 | 1914.7 | **1892.7** |
| attacking.bbox_depth_m | 41.35 | 40.46 | **40.91** |
| attacking.bbox_width_m | 44.17 | 45.75 | **44.96** |
| attacking.length_m | 41.35 | 40.46 | **40.91** |
| attacking.nearest_mate_mean_m | 12.01 | 12.25 | **12.13** |
| attacking.nearest_mate_p10_m | 5.91 | 6.02 | **5.96** |
| attacking.pct_of_open_play | 50.77 | 49.23 | **50** |
| attacking.stretch_m | 19.10 | 19.31 | **19.20** |
| attacking.width_m | 44.17 | 45.75 | **44.96** |
| defending.anchor_dist_m.defender | 16.90 | 18.58 | **17.74** |
| defending.anchor_dist_m.forward | 26.19 | 24.19 | **25.19** |
| defending.anchor_dist_m.goalkeeper | 2.49 | 2.52 | **2.50** |
| defending.anchor_dist_m.midfielder | 16.82 | 16.06 | **16.44** |
| defending.anchor_dist_shape_m.defender | 15.92 | 16.53 | **16.23** |
| defending.anchor_dist_shape_m.forward | 18.01 | 17.90 | **17.96** |
| defending.anchor_dist_shape_m.midfielder | 9.28 | 9.80 | **9.54** |
| defending.bbox_area_m2 | 1421.8 | 1401.9 | **1411.9** |
| defending.bbox_depth_m | 36.70 | 35.44 | **36.07** |
| defending.bbox_width_m | 37.29 | 37.58 | **37.44** |
| defending.length_m | 36.70 | 35.44 | **36.07** |
| defending.line_x_std_m | 5.04 | 5.06 | **5.05** |
| defending.line_x_variance_m2 | 49.21 | 50.26 | **49.73** |
| defending.nearest_mate_mean_m | 10.49 | 10.40 | **10.44** |
| defending.nearest_mate_p10_m | 5.72 | 5.52 | **5.62** |
| defending.pct_of_open_play | 49.23 | 50.77 | **50** |
| defending.pct_outfield_behind_ball | 70.59 | 72.92 | **71.76** |
| defending.stretch_m | 16.42 | 16.22 | **16.32** |
| defending.swarm2_pct | 0.05 | 0.40 | **0.22** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.29 | 37.58 | **37.44** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 22.32 | 26.99 | **24.66** |
| counterpress_pct | 56.85 | 49.63 | **53.24** |
| forward_recovery_speed_mps_0_5s | 7.08 | 7.21 | **7.14** |
| forward_sprint_share_0_5s | 66.22 | 68.53 | **67.38** |
| forward_sprint_share_0_5s_7mps | 58.76 | 61.00 | **59.88** |
| forwards_staying_high_mean | 1.34 | 1.23 | **1.29** |
| in_shape_at_turnover_pct | 56.29 | 53.33 | **54.81** |
| mid_recovery_speed_mps_0_5s | 6.54 | 6.51 | **6.53** |
| mid_sprint_share_0_5s | 60.97 | 59.75 | **60.36** |
| mid_sprint_share_0_5s_7mps | 51.13 | 49.93 | **50.53** |
| outfield_stamina_end_permille | 907.3 | 898.5 | **902.9** |
| pct_outfield_behind_ball_at_3s | 68.08 | 71.59 | **69.83** |
| pct_outfield_behind_ball_at_6s | 76.68 | 83.43 | **80.05** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 9.09 | 23.34 | **16.21** |
| time_to_shape_s | 1.03 | 1.23 | **1.13** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 22.60 | 33.43 | **28.01** |
| time_to_shape_static_s | 0.65 | 0.63 | **0.64** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 15.99 | 16.47 | **16.23** |
| cluster_pct | 4.97 | 4.67 | **4.82** |
| depth_m | 41.04 | 39.37 | **40.20** |
| forward_options_mean | 0.65 | 0.52 | **0.58** |
| nearest_option_dist_m | 13.35 | 13.82 | **13.59** |
| open_options_mean | 3.31 | 3.27 | **3.29** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 79.16 | 71.46 | **75.31** |
| passes_completed_tracked | 143.7 | 126.3 | **135** |
| release_pass_completed_pct | 27.78 | 16.67 | **22.22** |
| releases_per_10min | 3.33 | 2.67 | **3.00** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 0.67 | 1.33 | **1.00** |
| ticks_with_le1_option_pct | 25.45 | 22.31 | **23.88** |
| width_m | 43.50 | 45.42 | **44.46** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.52 | 11.38 | **11.45** |
| accel_gt10_pct | 43.40 | 42.76 | **43.08** |
| accel_mean_mps2 | 11.49 | 11.36 | **11.42** |
| class_time_pct.0 | 6.30 | 6.37 | **6.33** |
| class_time_pct.1 | 2.81 | 2.82 | **2.81** |
| class_time_pct.2 | 68.80 | 69.68 | **69.24** |
| class_time_pct.3 | 22.10 | 21.13 | **21.61** |
| dspeed_max_mps_per_tick | 6.49 | 6.47 | **6.48** |
| heading_change_p95_deg_per_tick_gt3mps | 4.14 | 4.09 | **4.12** |
| heading_change_pct.0_10 | 98.56 | 98.56 | **98.56** |
| heading_change_pct.10_45 | 1.43 | 1.44 | **1.43** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.99 | 6.65 | **6.82** |
| lateral_accel_mean_mps2 | 7.24 | 7.12 | **7.18** |
| reversals_per_player_min | 0.00 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 102.1 | 97.39 | **99.73** |
| side_flips_by_class.0_share_pct | 35.23 | 35.40 | **35.32** |
| side_flips_by_class.1_per_player_min | 33.47 | 33.47 | **33.47** |
| side_flips_by_class.1_share_pct | 5.14 | 5.39 | **5.27** |
| side_flips_by_class.2_per_player_min | 12.02 | 11.28 | **11.65** |
| side_flips_by_class.2_share_pct | 45.32 | 45.02 | **45.17** |
| side_flips_by_class.3_per_player_min | 11.80 | 11.75 | **11.77** |
| side_flips_by_class.3_share_pct | 14.30 | 14.19 | **14.25** |
| side_flips_cause.desired_per_player_min | 6.76 | 6.23 | **6.50** |
| side_flips_cause.filter_per_player_min | 9.91 | 9.84 | **9.88** |
| side_flips_cause.limiter_per_player_min | 0.75 | 0.75 | **0.75** |
| side_flips_cause.sampler_per_player_min | 0.82 | 0.66 | **0.74** |
| side_flips_per_player_min | 18.24 | 17.48 | **17.86** |
| side_flips_schmitt_per_player_min | 37.65 | 37.78 | **37.72** |
| side_flips_speed_ge3_per_player_min | 20.08 | 19.20 | **19.64** |
| side_flips_speed_lt3_per_player_min | 11.49 | 10.96 | **11.22** |
| speed_oscillation_pct | 3.57 | 3.69 | **3.63** |
| turn_rate_mean_deg_per_s | 89.65 | 87.82 | **88.74** |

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
| correction_vel_corrected_p50_mps | 0.37 | 0.35 | **0.36** |
| correction_vel_corrected_p99_mps | 12.44 | 12.09 | **12.27** |
| correction_vel_corrected_pct | 0.06 | 0.05 | **0.06** |
| correction_vel_max_mps | 13.15 | 13.53 | **13.34** |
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
| depth.max_cm | 0.07 | 0.07 | **0.07** |
| depth.mean_cm | 0.21 | 0.21 | **0.21** |
| depth.onset_closing_speed_mean_mps | 9.96 | 9.96 | **9.96** |
| depth.onset_closing_speed_shallow_mean_mps | 9.96 | 9.96 | **9.96** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 42.27 | 42.97 | **42.62** |
| dual_chaser_pct_of_loose | 14.65 | 13.46 | **14.06** |
| dual_chaser_ticks_per_min | 350.3 | 321.6 | **336.0** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.14 | 0.22 | **0.18** |
| max_simultaneous_chasers | 4.33 | 4.33 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 23 | 27.33 | **25.17** |
| headers_clear | 0.67 | 0.67 | **0.67** |
| headers_pass | 20 | 24.33 | **22.17** |
| headers_shot | 2.33 | 2.33 | **2.33** |
| jumps_gk | 2.67 | 4 | **3.33** |
| jumps_outfield | 57.67 | 63.33 | **60.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.91 | 36.07 | 31-46 |
| width_m | 44.96 | 37.44 | 35-48 |
| stretch_m | 19.20 (outside) | 16.32 (outside) | 7-16 |
| nearest_mate_mean_m | 12.13 | 10.44 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.96 | 5.62 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 legendary vs amateur (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `0a28ca6fbd9c0dcf` | |
| 2 | `138711c3b782b6e8` | |
| 3 | `f04803bf8296568c` | |

Match meta (mean over seeds): goals_total = 3.33, open_play_minutes = 10.00, open_play_pct_of_ticks = 95.69, shots_total = 13, ticks_simulated = 37633.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 2.67 | **1.50** |
| goals | 2.33 | 1 | **1.67** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 78.01 | 85.39 | **81.70** |
| possession_pct | 41.07 | 58.93 | **50** |
| shots | 6.67 | 6.33 | **6.50** |
| shots_on_target | 4.33 | 3 | **3.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 6.67 | 6.33 | **6.50** |
| goals_per_shot | 0.26 | 0.14 | **0.20** |
| mean_distance_m | 13.59 | 13.89 | **13.74** |
| outside_box_pct | 7.41 | 13.33 | **10.37** |
| penalties | 0 | 0 | **0** |
| per_10min | 6.66 | 6.33 | **6.50** |
| sot_pct | 48.15 | 48.15 | **48.15** |
| xg | 1.16 | 0.95 | **1.06** |
| xg_per_10min | 1.16 | 0.95 | **1.06** |
| xg_per_shot | 0.16 | 0.15 | **0.16** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 161.0 | 139.6 | **150.3** |
| clearances_per_10min | 5.00 | 1.67 | **3.33** |
| completion.ground_pct | 88.99 | 86.32 | **87.66** |
| completion.lofted_pct | 46.89 | 39.44 | **43.17** |
| completion.switch_pct | 50 | NaN | **50** |
| completion.through_pct | 92.15 | 87.36 | **89.75** |
| completion_pct | 77.45 | 79.72 | **78.58** |
| forward_share_pct | 59.42 | 66.80 | **63.11** |
| ground_share_pct | 42.04 | 61.10 | **51.57** |
| intercepted_pct | 16.36 | 18.61 | **17.49** |
| lofted_share_pct | 29.42 | 14.79 | **22.10** |
| mean_length_m | 16.54 | 14.85 | **15.69** |
| restart_passes_per_10min | 6.00 | 9.66 | **7.83** |
| switch_share_pct | 0.83 | 0 | **0.41** |
| through_share_pct | 28.54 | 24.11 | **26.32** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 18.00 | 24.99 | **21.49** |
| interceptions_per_10min | 25.99 | 26.33 | **26.16** |
| tackle_attempts_per_10min | 21.33 | 10.00 | **15.66** |
| tackle_success_pct | 69.03 | 86.94 | **77.99** |
| tackles_won_per_10min | 14.66 | 8.66 | **11.66** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.31 | 0.27 | **0.29** |
| closing_down_median_s | 0.06 | 0 | **0.03** |
| closing_down_unpressed_pct | 50.45 | 53.76 | **52.11** |
| pressure_share_pct | 29.42 | 32.89 | **31.16** |
| receptions_per_10min | 155.6 | 172.0 | **163.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 10.26 | 3.33 | **6.79** |
| goals_within_10s_per_10min | 1.33 | 0.33 | **0.83** |
| high_turnovers_won_per_10min | 13.00 | 8.66 | **10.83** |
| shot_pct_of_high_turnovers | 23.08 | 16.67 | **19.87** |
| shots_within_10s_per_10min | 3.33 | 1.67 | **2.50** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.33 | 0 | **0.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.33 | 2.67 | **1.50** |
| fouls.challenge_per_10min | 0 | 2.33 | **1.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0 | **0.17** |
| fouls.impeding_per_10min | 0 | 0.33 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 2.67 | **1.50** |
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
| carrier_episodes_per_10min | 17.66 | 10.00 | **13.83** |
| controlled_player_episodes_per_10min | 97.98 | 94.31 | **96.15** |
| episodes_per_10min | 135.6 | 135.6 | **135.6** |
| initiated_per_10min | 62.32 | 73.32 | **67.82** |
| off_ball_episodes_per_10min | 108.0 | 108.0 | **108.0** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 25 | 54.17 | **39.58** |
| catches | 0.67 | 1.33 | **1** |
| claims_non_save | 0.67 | 1 | **0.83** |
| dive.count | 2.33 | 4 | **3.17** |
| dive.down_max_ticks | 32.33 | 40.33 | **36.33** |
| dive.down_mean_ticks | 29.70 | 28.50 | **29.10** |
| dive.duration_max_ticks | 49 | 63.67 | **56.33** |
| dive.duration_mean_ticks | 47.85 | 42.42 | **45.13** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.67 | **0.33** |
| dive.in_goal_scored_pct | 0 | 16.67 | **8.33** |
| dive.live_ball_down.airborne_ticks_per_10min | 39.33 | 39.66 | **39.49** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 44.66 | 43.66 | **44.16** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 2.00 | 0 | **1.00** |
| dive.live_ball_down_ticks | 46.67 | 43.67 | **45.17** |
| dive.live_ball_down_ticks_per_10min | 46.66 | 43.66 | **45.16** |
| dive.per_10min | 2.33 | 4.00 | **3.17** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 90.55 | 81.42 | **85.98** |
| excursion_mean_s | 0.71 | 0.47 | **0.59** |
| excursions_gt1s_per_10min | 0.33 | 0 | **0.17** |
| gathers | 1.33 | 2.33 | **1.83** |
| goals_conceded | 1 | 2.33 | **1.67** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 1 | **0.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.97 | 1.86 | **1.42** |
| hands.hold_mean_s | 1.09 | 1.86 | **1.48** |
| hands.holds | 1.33 | 2 | **1.67** |
| line_dist_at_conceded_shot_mean_m | 1.33 | 1.88 | **1.60** |
| line_dist_max_m | 7.44 | 6.48 | **6.96** |
| line_dist_mean_m | 4.51 | 4.51 | **4.51** |
| parries | 1.33 | 0.33 | **0.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.55 | 0.25 | **0.40** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 4.33 | 2 | **3.17** |
| rush_per_10min | 4.33 | 2.00 | **3.17** |
| saves | 2.33 | 2.33 | **2.33** |
| tips_over | 0.33 | 0.67 | **0.50** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 21.34 | 19.82 | **20.58** |
| attacking.anchor_dist_m.forward | 23.53 | 25.65 | **24.59** |
| attacking.anchor_dist_m.goalkeeper | 2.22 | 2.25 | **2.24** |
| attacking.anchor_dist_m.midfielder | 17.03 | 18.85 | **17.94** |
| attacking.anchor_dist_shape_m.defender | 17.25 | 15.21 | **16.23** |
| attacking.anchor_dist_shape_m.forward | 18.11 | 20.35 | **19.23** |
| attacking.anchor_dist_shape_m.midfielder | 10.80 | 12.29 | **11.54** |
| attacking.bbox_area_m2 | 1891.3 | 1840.3 | **1865.8** |
| attacking.bbox_depth_m | 41.34 | 39.63 | **40.48** |
| attacking.bbox_width_m | 44.64 | 44.78 | **44.71** |
| attacking.length_m | 41.34 | 39.63 | **40.48** |
| attacking.nearest_mate_mean_m | 12.20 | 11.62 | **11.91** |
| attacking.nearest_mate_p10_m | 6.35 | 5.62 | **5.98** |
| attacking.pct_of_open_play | 47.49 | 52.51 | **50** |
| attacking.stretch_m | 19.22 | 18.90 | **19.06** |
| attacking.width_m | 44.64 | 44.78 | **44.71** |
| defending.anchor_dist_m.defender | 19.64 | 17.49 | **18.56** |
| defending.anchor_dist_m.forward | 27.47 | 28.18 | **27.83** |
| defending.anchor_dist_m.goalkeeper | 2.56 | 2.48 | **2.52** |
| defending.anchor_dist_m.midfielder | 18.36 | 18.19 | **18.27** |
| defending.anchor_dist_shape_m.defender | 18.06 | 15.91 | **16.99** |
| defending.anchor_dist_shape_m.forward | 19.61 | 21.06 | **20.33** |
| defending.anchor_dist_shape_m.midfielder | 11.62 | 11.03 | **11.33** |
| defending.bbox_area_m2 | 1510.4 | 1298.5 | **1404.5** |
| defending.bbox_depth_m | 37.61 | 33.86 | **35.74** |
| defending.bbox_width_m | 38.46 | 36.65 | **37.56** |
| defending.length_m | 37.61 | 33.86 | **35.74** |
| defending.line_x_std_m | 5.62 | 4.64 | **5.13** |
| defending.line_x_variance_m2 | 57.72 | 42.70 | **50.21** |
| defending.nearest_mate_mean_m | 10.96 | 9.88 | **10.42** |
| defending.nearest_mate_p10_m | 5.95 | 5.43 | **5.69** |
| defending.pct_of_open_play | 52.51 | 47.49 | **50** |
| defending.pct_outfield_behind_ball | 70.36 | 73.33 | **71.85** |
| defending.stretch_m | 16.93 | 15.63 | **16.28** |
| defending.swarm2_pct | 0.10 | 0.33 | **0.22** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 38.46 | 36.65 | **37.56** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 16.66 | 32.33 | **24.49** |
| counterpress_pct | 47.80 | 48.65 | **48.22** |
| forward_recovery_speed_mps_0_5s | 6.74 | 7.15 | **6.95** |
| forward_sprint_share_0_5s | 60.55 | 67.24 | **63.89** |
| forward_sprint_share_0_5s_7mps | 52.99 | 59.15 | **56.07** |
| forwards_staying_high_mean | 1.54 | 1.58 | **1.56** |
| in_shape_at_turnover_pct | 55.69 | 53.15 | **54.42** |
| mid_recovery_speed_mps_0_5s | 6.14 | 6.72 | **6.43** |
| mid_sprint_share_0_5s | 54.39 | 62.51 | **58.45** |
| mid_sprint_share_0_5s_7mps | 44.11 | 53.34 | **48.73** |
| outfield_stamina_end_permille | 918.4 | 916.1 | **917.3** |
| pct_outfield_behind_ball_at_3s | 71.94 | 71.64 | **71.79** |
| pct_outfield_behind_ball_at_6s | 73.73 | 73.61 | **73.67** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 9.59 | 15.41 | **12.50** |
| time_to_shape_s | 0.80 | 1.01 | **0.90** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 19.32 | 21.65 | **20.49** |
| time_to_shape_static_s | 0.70 | 0.75 | **0.72** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 14.22 | 20.15 | **17.18** |
| cluster_pct | 4.10 | 4.83 | **4.47** |
| depth_m | 39.77 | 40.15 | **39.96** |
| forward_options_mean | 0.64 | 0.57 | **0.60** |
| nearest_option_dist_m | 13.07 | 12.57 | **12.82** |
| open_options_mean | 3.21 | 3.13 | **3.17** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 71.00 | 65.31 | **68.15** |
| passes_completed_tracked | 124.7 | 108.7 | **116.7** |
| release_pass_completed_pct | 56.67 | 100 | **78.33** |
| releases_per_10min | 3.67 | 0.33 | **2.00** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.67 | 1.33 | **1.00** |
| ticks_with_le1_option_pct | 30.36 | 26.55 | **28.45** |
| width_m | 43.76 | 45.54 | **44.65** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.23 | 11.05 | **11.14** |
| accel_gt10_pct | 41.75 | 41.04 | **41.39** |
| accel_mean_mps2 | 11.20 | 11.02 | **11.11** |
| class_time_pct.0 | 5.81 | 6.37 | **6.09** |
| class_time_pct.1 | 3.04 | 2.85 | **2.94** |
| class_time_pct.2 | 67.57 | 67.92 | **67.75** |
| class_time_pct.3 | 23.58 | 22.86 | **23.22** |
| dspeed_max_mps_per_tick | 6.66 | 6.39 | **6.52** |
| heading_change_p95_deg_per_tick_gt3mps | 4.09 | 4.05 | **4.07** |
| heading_change_pct.0_10 | 98.47 | 98.57 | **98.52** |
| heading_change_pct.10_45 | 1.52 | 1.42 | **1.47** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0 | **0.00** |
| heading_sign_flips_per_player_min | 6.63 | 6.12 | **6.37** |
| lateral_accel_mean_mps2 | 6.87 | 6.98 | **6.93** |
| reversals_per_player_min | 0.01 | 0 | **0.00** |
| side_flips_by_class.0_per_player_min | 101.2 | 85.73 | **93.48** |
| side_flips_by_class.0_share_pct | 34.89 | 33.81 | **34.35** |
| side_flips_by_class.1_per_player_min | 28.87 | 37.52 | **33.20** |
| side_flips_by_class.1_share_pct | 5.17 | 6.64 | **5.90** |
| side_flips_by_class.2_per_player_min | 11.56 | 10.76 | **11.16** |
| side_flips_by_class.2_share_pct | 46.32 | 45.44 | **45.88** |
| side_flips_by_class.3_per_player_min | 9.77 | 9.95 | **9.86** |
| side_flips_by_class.3_share_pct | 13.62 | 14.12 | **13.87** |
| side_flips_cause.desired_per_player_min | 6.00 | 5.69 | **5.85** |
| side_flips_cause.filter_per_player_min | 9.28 | 8.90 | **9.09** |
| side_flips_cause.limiter_per_player_min | 0.78 | 0.85 | **0.82** |
| side_flips_cause.sampler_per_player_min | 0.80 | 0.66 | **0.73** |
| side_flips_per_player_min | 16.86 | 16.10 | **16.48** |
| side_flips_schmitt_per_player_min | 35.07 | 34.89 | **34.98** |
| side_flips_speed_ge3_per_player_min | 18.82 | 17.93 | **18.37** |
| side_flips_speed_lt3_per_player_min | 10.60 | 9.73 | **10.17** |
| speed_oscillation_pct | 3.67 | 3.67 | **3.67** |
| turn_rate_mean_deg_per_s | 88.15 | 87.51 | **87.83** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.08 | 0.08 | **0.08** |
| any.depth_mean_m | 0.04 | 0.04 | **0.04** |
| any.events_per_min | 0.10 | 0.10 | **0.10** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.20 | 0.20 | **0.20** |
| any.ticks_per_min | 0.20 | 0.20 | **0.20** |
| correction_vel_corrected_p50_mps | 0.34 | 0.35 | **0.34** |
| correction_vel_corrected_p99_mps | 12.50 | 13.02 | **12.76** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 13.70 | 13.82 | **13.76** |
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
| teammate.ticks_gt1cm_per_min | 0 | 0.20 | **0.10** |
| teammate.ticks_per_min | 0 | 0.20 | **0.10** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.74 | 7.74 | **7.74** |
| depth.mean_cm | 11.13 | 11.13 | **11.13** |
| depth.restart_onset_episodes_per_10min | 1 | 1 | **1** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1.33 | 1.33 | **1.33** |
| depth.ticks_gt5cm_per_10min | 1.67 | 1.67 | **1.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 41.23 | 39.89 | **40.56** |
| dual_chaser_pct_of_loose | 13.22 | 17.34 | **15.28** |
| dual_chaser_ticks_per_min | 307.7 | 403.5 | **355.6** |
| engagers3_pct_of_carrier_ticks | 0 | 0.26 | **0.13** |
| engagers3_ticks_per_min | 0 | 1.47 | **0.73** |
| mark_steal_per_defender_min | 0.16 | 0.20 | **0.18** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 23.33 | 18.67 | **21** |
| headers_clear | 1 | 0.33 | **0.67** |
| headers_pass | 19.67 | 16 | **17.83** |
| headers_shot | 2.67 | 2.33 | **2.50** |
| jumps_gk | 3 | 2.67 | **2.83** |
| jumps_outfield | 47.67 | 46 | **46.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.48 | 35.74 | 31-46 |
| width_m | 44.71 | 37.56 | 35-48 |
| stretch_m | 19.06 (outside) | 16.28 (outside) | 7-16 |
| nearest_mate_mean_m | 11.91 | 10.42 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.98 | 5.69 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 amateur vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `86b375eba9bb19cf` | |
| 2 | `38d0881b93f4a7da` | |
| 3 | `d5ea18d45fd54426` | |

Match meta (mean over seeds): goals_total = 2, open_play_minutes = 10, open_play_pct_of_ticks = 96.85, shots_total = 14.67, ticks_simulated = 37172.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 0.67 | **0.83** |
| goals | 0.67 | 1.33 | **1** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 84.19 | 76.80 | **80.49** |
| possession_pct | 58.67 | 41.33 | **50** |
| shots | 7.33 | 7.33 | **7.33** |
| shots_on_target | 1 | 3.67 | **2.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 7.33 | 7.33 | **7.33** |
| goals_per_shot | 0.10 | 0.12 | **0.11** |
| mean_distance_m | 14.46 | 14.27 | **14.37** |
| outside_box_pct | 18.45 | 4.17 | **11.31** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 7.33 | 7.33 | **7.33** |
| sot_pct | 13.69 | 62.50 | **38.10** |
| xg | 1.00 | 1.43 | **1.21** |
| xg_per_10min | 1.00 | 1.43 | **1.21** |
| xg_per_shot | 0.14 | 0.17 | **0.15** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 142.3 | 147.3 | **144.8** |
| clearances_per_10min | 2.67 | 4.67 | **3.67** |
| completion.ground_pct | 84.06 | 90.36 | **87.21** |
| completion.lofted_pct | 45.02 | 38.29 | **41.65** |
| completion.switch_pct | NaN | 50 | **50** |
| completion.through_pct | 82.11 | 88.01 | **85.06** |
| completion_pct | 78.08 | 73.49 | **75.79** |
| forward_share_pct | 70.61 | 60.31 | **65.46** |
| ground_share_pct | 64.90 | 42.50 | **53.70** |
| intercepted_pct | 18.81 | 20.62 | **19.71** |
| lofted_share_pct | 13.74 | 31.47 | **22.61** |
| mean_length_m | 15.53 | 17.02 | **16.27** |
| restart_passes_per_10min | 7 | 6.67 | **6.83** |
| switch_share_pct | 0 | 0.43 | **0.22** |
| through_share_pct | 21.35 | 26.03 | **23.69** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 23.67 | 19.33 | **21.50** |
| interceptions_per_10min | 30.33 | 26.67 | **28.50** |
| tackle_attempts_per_10min | 6.33 | 19.67 | **13** |
| tackle_success_pct | 95.24 | 61.36 | **78.30** |
| tackles_won_per_10min | 6 | 12 | **9** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.28 | 0.34 | **0.31** |
| closing_down_median_s | 0 | 0.11 | **0.05** |
| closing_down_unpressed_pct | 54.07 | 52.14 | **53.11** |
| pressure_share_pct | 32.46 | 27.62 | **30.04** |
| receptions_per_10min | 155.7 | 156.3 | **156** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 5.13 | **2.56** |
| goals_within_10s_per_10min | 0 | 0.67 | **0.33** |
| high_turnovers_won_per_10min | 4 | 14 | **9** |
| shot_pct_of_high_turnovers | 37.50 | 19.78 | **28.64** |
| shots_within_10s_per_10min | 1.67 | 3 | **2.33** |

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
| fouls_per_10min | 1 | 0.67 | **0.83** |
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
| carrier_episodes_per_10min | 7.67 | 10.33 | **9** |
| controlled_player_episodes_per_10min | 90 | 95 | **92.50** |
| episodes_per_10min | 127.3 | 127.3 | **127.3** |
| initiated_per_10min | 60.33 | 67 | **63.67** |
| off_ball_episodes_per_10min | 109.3 | 109.3 | **109.3** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 70 | 100 | **85** |
| catches | 2 | 0.33 | **1.17** |
| claims_non_save | 0.33 | 0 | **0.17** |
| dive.count | 3.33 | 2.33 | **2.83** |
| dive.down_max_ticks | 39.67 | 37 | **38.33** |
| dive.down_mean_ticks | 31.28 | 30.08 | **30.68** |
| dive.duration_max_ticks | 53.33 | 55 | **54.17** |
| dive.duration_mean_ticks | 39.78 | 52.75 | **46.26** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 0 | 8.33 | **4.17** |
| dive.live_ball_down.airborne_ticks_per_10min | 30 | 26.67 | **28.33** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 30.67 | 31.67 | **31.17** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 1 | 2 | **1.50** |
| dive.live_ball_down_ticks | 31.67 | 33.67 | **32.67** |
| dive.live_ball_down_ticks_per_10min | 31.67 | 33.67 | **32.67** |
| dive.per_10min | 3.33 | 2.33 | **2.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 77.56 | 102.4 | **89.99** |
| excursion_mean_s | 0.67 | 0.95 | **0.81** |
| excursions_gt1s_per_10min | 0.33 | 1.67 | **1** |
| gathers | 2.33 | 0.33 | **1.33** |
| goals_conceded | 1.33 | 0.67 | **1** |
| goals_conceded_gk_gt3m_off_line | 0 | 0.33 | **0.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.62 | 0.94 | **1.28** |
| hands.hold_mean_s | 1.61 | 2.83 | **2.22** |
| hands.holds | 2 | 0.33 | **1.17** |
| line_dist_at_conceded_shot_mean_m | 0.47 | 1.23 | **0.85** |
| line_dist_max_m | 7.40 | 7.70 | **7.55** |
| line_dist_mean_m | 4.40 | 4.63 | **4.51** |
| parries | 1 | 0 | **0.50** |
| parry_central_rest_pct | 0 | NaN | **0** |
| pct_outside_6yd | 0.22 | 0.89 | **0.55** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 2 | 5.67 | **3.83** |
| rush_per_10min | 2 | 5.67 | **3.83** |
| saves | 3 | 0.33 | **1.67** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.19 | 22.27 | **20.73** |
| attacking.anchor_dist_m.forward | 26.37 | 22.63 | **24.50** |
| attacking.anchor_dist_m.goalkeeper | 2.23 | 2.25 | **2.24** |
| attacking.anchor_dist_m.midfielder | 17.57 | 17.99 | **17.78** |
| attacking.anchor_dist_shape_m.defender | 16.45 | 16.48 | **16.47** |
| attacking.anchor_dist_shape_m.forward | 19.92 | 16.90 | **18.41** |
| attacking.anchor_dist_shape_m.midfielder | 10.54 | 10.71 | **10.62** |
| attacking.bbox_area_m2 | 1815.7 | 1858.5 | **1837.1** |
| attacking.bbox_depth_m | 40.51 | 39.95 | **40.23** |
| attacking.bbox_width_m | 43.57 | 45.21 | **44.39** |
| attacking.length_m | 40.51 | 39.95 | **40.23** |
| attacking.nearest_mate_mean_m | 11.72 | 12.03 | **11.87** |
| attacking.nearest_mate_p10_m | 5.86 | 6.08 | **5.97** |
| attacking.pct_of_open_play | 53.56 | 46.44 | **50** |
| attacking.stretch_m | 18.79 | 19.05 | **18.92** |
| attacking.width_m | 43.57 | 45.21 | **44.39** |
| defending.anchor_dist_m.defender | 17.13 | 21.04 | **19.09** |
| defending.anchor_dist_m.forward | 29.28 | 24.55 | **26.92** |
| defending.anchor_dist_m.goalkeeper | 2.46 | 2.49 | **2.48** |
| defending.anchor_dist_m.midfielder | 17.82 | 17.45 | **17.63** |
| defending.anchor_dist_shape_m.defender | 16.30 | 17.66 | **16.98** |
| defending.anchor_dist_shape_m.forward | 20.61 | 17.79 | **19.20** |
| defending.anchor_dist_shape_m.midfielder | 9.53 | 10.57 | **10.05** |
| defending.bbox_area_m2 | 1398.3 | 1507.7 | **1453.0** |
| defending.bbox_depth_m | 36.22 | 36.83 | **36.53** |
| defending.bbox_width_m | 37.11 | 38.82 | **37.96** |
| defending.length_m | 36.22 | 36.83 | **36.53** |
| defending.line_x_std_m | 5.04 | 5.28 | **5.16** |
| defending.line_x_variance_m2 | 47.34 | 52.87 | **50.11** |
| defending.nearest_mate_mean_m | 10.36 | 10.92 | **10.64** |
| defending.nearest_mate_p10_m | 5.61 | 5.91 | **5.76** |
| defending.pct_of_open_play | 46.44 | 53.56 | **50** |
| defending.pct_outfield_behind_ball | 69.64 | 72.04 | **70.84** |
| defending.stretch_m | 16.38 | 16.86 | **16.62** |
| defending.swarm2_pct | 0.29 | 0.02 | **0.15** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.11 | 38.82 | **37.96** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 32.67 | 16 | **24.33** |
| counterpress_pct | 43.38 | 56.36 | **49.87** |
| forward_recovery_speed_mps_0_5s | 7.18 | 6.91 | **7.04** |
| forward_sprint_share_0_5s | 67.46 | 63.87 | **65.66** |
| forward_sprint_share_0_5s_7mps | 60.11 | 57.18 | **58.65** |
| forwards_staying_high_mean | 1.67 | 1.31 | **1.49** |
| in_shape_at_turnover_pct | 49.83 | 66.50 | **58.17** |
| mid_recovery_speed_mps_0_5s | 6.62 | 6.24 | **6.43** |
| mid_sprint_share_0_5s | 61.76 | 54.72 | **58.24** |
| mid_sprint_share_0_5s_7mps | 51.99 | 46.30 | **49.14** |
| outfield_stamina_end_permille | 915.3 | 913.8 | **914.5** |
| pct_outfield_behind_ball_at_3s | 70.77 | 76.89 | **73.83** |
| pct_outfield_behind_ball_at_6s | 75.13 | 78.33 | **76.73** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 8.76 | 15.02 | **11.89** |
| time_to_shape_s | 1.15 | 1.04 | **1.09** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 24.46 | 27.41 | **25.93** |
| time_to_shape_static_s | 0.96 | 0.41 | **0.68** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.17 | 14.45 | **17.31** |
| cluster_pct | 3.22 | 4.73 | **3.98** |
| depth_m | 41.12 | 37.94 | **39.53** |
| forward_options_mean | 0.62 | 0.59 | **0.60** |
| nearest_option_dist_m | 13.19 | 12.93 | **13.06** |
| open_options_mean | 3.26 | 3.34 | **3.30** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 72.49 | 66.52 | **69.51** |
| passes_completed_tracked | 109.7 | 108 | **108.8** |
| release_pass_completed_pct | 25 | 34.44 | **29.72** |
| releases_per_10min | 2.67 | 3.33 | **3** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1.67 | 0.33 | **1** |
| ticks_with_le1_option_pct | 25.82 | 27.41 | **26.61** |
| width_m | 43.83 | 44.08 | **43.96** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.22 | 11.17 | **11.20** |
| accel_gt10_pct | 41.82 | 41.75 | **41.78** |
| accel_mean_mps2 | 11.20 | 11.16 | **11.18** |
| class_time_pct.0 | 6.43 | 5.74 | **6.08** |
| class_time_pct.1 | 2.77 | 3.03 | **2.90** |
| class_time_pct.2 | 69.23 | 69.25 | **69.24** |
| class_time_pct.3 | 21.57 | 21.98 | **21.78** |
| dspeed_max_mps_per_tick | 6.42 | 6.74 | **6.58** |
| heading_change_p95_deg_per_tick_gt3mps | 4.04 | 4.11 | **4.08** |
| heading_change_pct.0_10 | 98.52 | 98.44 | **98.48** |
| heading_change_pct.10_45 | 1.47 | 1.56 | **1.51** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.14 | 5.94 | **6.04** |
| lateral_accel_mean_mps2 | 7.00 | 6.89 | **6.95** |
| reversals_per_player_min | 0.00 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 83.00 | 97.78 | **90.39** |
| side_flips_by_class.0_share_pct | 31.98 | 36.06 | **34.02** |
| side_flips_by_class.1_per_player_min | 41.51 | 27.82 | **34.66** |
| side_flips_by_class.1_share_pct | 6.88 | 5.40 | **6.14** |
| side_flips_by_class.2_per_player_min | 11.52 | 10.09 | **10.80** |
| side_flips_by_class.2_share_pct | 47.79 | 44.82 | **46.31** |
| side_flips_by_class.3_per_player_min | 10.33 | 9.72 | **10.02** |
| side_flips_by_class.3_share_pct | 13.34 | 13.71 | **13.53** |
| side_flips_cause.desired_per_player_min | 5.90 | 5.31 | **5.60** |
| side_flips_cause.filter_per_player_min | 9.36 | 8.84 | **9.10** |
| side_flips_cause.limiter_per_player_min | 0.80 | 0.68 | **0.74** |
| side_flips_cause.sampler_per_player_min | 0.62 | 0.76 | **0.69** |
| side_flips_per_player_min | 16.69 | 15.58 | **16.14** |
| side_flips_schmitt_per_player_min | 35.87 | 34.42 | **35.15** |
| side_flips_speed_ge3_per_player_min | 18.54 | 17.10 | **17.82** |
| side_flips_speed_lt3_per_player_min | 10.33 | 10.50 | **10.42** |
| speed_oscillation_pct | 3.59 | 3.71 | **3.65** |
| turn_rate_mean_deg_per_s | 88.09 | 88.30 | **88.20** |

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
| correction_vel_corrected_p50_mps | 0.30 | 0.30 | **0.30** |
| correction_vel_corrected_p99_mps | 11.92 | 11.43 | **11.68** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 12.63 | 12.81 | **12.72** |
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
| cruise_over72_pct | 41.77 | 42.16 | **41.96** |
| dual_chaser_pct_of_loose | 17.46 | 13.08 | **15.27** |
| dual_chaser_ticks_per_min | 406.5 | 303.7 | **355.1** |
| engagers3_pct_of_carrier_ticks | 0 | 0.24 | **0.12** |
| engagers3_ticks_per_min | 0 | 1.93 | **0.97** |
| mark_steal_per_defender_min | 0.23 | 0.05 | **0.14** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 17.33 | 24.33 | **20.83** |
| headers_clear | 0.33 | 0.67 | **0.50** |
| headers_pass | 15.33 | 19.33 | **17.33** |
| headers_shot | 1.67 | 4.33 | **3** |
| jumps_gk | 2.33 | 2.33 | **2.33** |
| jumps_outfield | 44.33 | 46.33 | **45.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.23 | 36.53 | 31-46 |
| width_m | 44.39 | 37.96 | 35-48 |
| stretch_m | 18.92 (outside) | 16.62 (outside) | 7-16 |
| nearest_mate_mean_m | 11.87 | 10.64 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.97 | 5.76 | none published (in-possession mean near 9-10 m, estimate) |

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

