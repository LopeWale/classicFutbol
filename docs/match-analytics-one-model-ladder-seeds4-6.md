# Match analytics

Preset: `ladder`

## Difficulty ladder: CPU vs CPU at different levels, higher level's point of view

Both orientations (higher level at home and away) are pooled, so home advantage cancels.

| format | higher vs lower | matches | W-D-L (higher) | goal diff mean (SD) | GD higher at home / away | shot share % | xG share % |
|---|---|---:|---|---:|---|---:|---:|
| 11v11 | semi_pro vs amateur | 6 | 4-2-0 | +0.83 (0.75) | +0.67 / +1.00 | 47.26 | 51.88 |
| 11v11 | professional vs semi_pro | 6 | 2-1-3 | +0.17 (1.94) | +0.33 / +0.00 | 56.66 | 58.03 |
| 11v11 | world_class vs professional | 6 | 4-0-2 | +0.83 (1.60) | +0.33 / +1.33 | 60.78 | 68.22 |
| 11v11 | legendary vs world_class | 6 | 2-3-1 | +0.17 (0.75) | -0.33 / +0.67 | 53.52 | 47.65 |
| 11v11 | legendary vs amateur | 6 | 3-3-0 | +1.17 (1.60) | +1.33 / +1.00 | 64.06 | 64.92 |
| 5v5 | semi_pro vs amateur | 6 | 3-2-1 | +1.50 (2.66) | +0.00 / +3.00 | 56.02 | 62.34 |
| 5v5 | professional vs semi_pro | 6 | 4-1-1 | +1.50 (2.43) | +0.33 / +2.67 | 52.02 | 54.00 |
| 5v5 | world_class vs professional | 6 | 3-3-0 | +1.50 (1.76) | +0.00 / +3.00 | 61.66 | 60.86 |
| 5v5 | legendary vs world_class | 6 | 5-0-1 | +1.83 (2.14) | +1.33 / +2.33 | 54.84 | 60.39 |
| 5v5 | legendary vs amateur | 6 | 6-0-0 | +9.50 (1.52) | +10.00 / +9.00 | 72.00 | 79.80 |

Per seed (higher level first; H = higher level at home):

| format | pairing | seed | higher at | score (higher-lower) | shots | xG | shot share % | xG share % |
|---|---|---:|---|---|---|---|---:|---:|
| 11v11 | semi_pro vs amateur | 4 | H | 2-1 | 6-7 | 1.62-1.08 | 46.15 | 59.96 |
| 11v11 | semi_pro vs amateur | 5 | H | 1-1 | 4-5 | 1.15-0.91 | 44.44 | 55.87 |
| 11v11 | semi_pro vs amateur | 6 | H | 1-0 | 10-6 | 1.64-1.06 | 62.50 | 60.69 |
| 11v11 | semi_pro vs amateur | 4 | A | 2-0 | 8-6 | 1.35-0.94 | 57.14 | 58.90 |
| 11v11 | semi_pro vs amateur | 5 | A | 2-2 | 12-10 | 1.82-1.40 | 54.55 | 56.43 |
| 11v11 | semi_pro vs amateur | 6 | A | 1-0 | 3-13 | 0.42-1.72 | 18.75 | 19.44 |
| 11v11 | professional vs semi_pro | 4 | H | 3-0 | 9-3 | 1.45-0.32 | 75 | 81.91 |
| 11v11 | professional vs semi_pro | 5 | H | 0-1 | 5-8 | 1.02-1.42 | 38.46 | 41.73 |
| 11v11 | professional vs semi_pro | 6 | H | 2-3 | 6-7 | 1.08-1.59 | 46.15 | 40.35 |
| 11v11 | professional vs semi_pro | 4 | A | 2-4 | 12-10 | 2.83-2.45 | 54.55 | 53.55 |
| 11v11 | professional vs semi_pro | 5 | A | 3-1 | 11-7 | 2.28-1.57 | 61.11 | 59.19 |
| 11v11 | professional vs semi_pro | 6 | A | 2-2 | 11-6 | 2.29-0.91 | 64.71 | 71.46 |
| 11v11 | world_class vs professional | 4 | H | 1-2 | 5-7 | 1.13-1.28 | 41.67 | 46.80 |
| 11v11 | world_class vs professional | 5 | H | 1-0 | 8-3 | 1.31-0.46 | 72.73 | 73.92 |
| 11v11 | world_class vs professional | 6 | H | 2-1 | 7-3 | 1.52-0.34 | 70 | 81.88 |
| 11v11 | world_class vs professional | 4 | A | 3-1 | 5-5 | 1.08-0.68 | 50 | 61.39 |
| 11v11 | world_class vs professional | 5 | A | 1-2 | 8-4 | 1.47-0.76 | 66.67 | 65.85 |
| 11v11 | world_class vs professional | 6 | A | 3-0 | 7-4 | 1.85-0.48 | 63.64 | 79.47 |
| 11v11 | legendary vs world_class | 4 | H | 0-0 | 5-4 | 0.78-0.63 | 55.56 | 55.13 |
| 11v11 | legendary vs world_class | 5 | H | 0-0 | 2-2 | 0.09-0.33 | 50 | 21.08 |
| 11v11 | legendary vs world_class | 6 | H | 0-1 | 3-3 | 0.57-0.59 | 50 | 49.34 |
| 11v11 | legendary vs world_class | 4 | A | 2-1 | 5-4 | 0.72-0.61 | 55.56 | 54.17 |
| 11v11 | legendary vs world_class | 5 | A | 1-0 | 3-2 | 0.59-0.19 | 60 | 75.77 |
| 11v11 | legendary vs world_class | 6 | A | 0-0 | 4-4 | 0.65-1.48 | 50 | 30.42 |
| 11v11 | legendary vs amateur | 4 | H | 1-1 | 6-3 | 0.92-0.35 | 66.67 | 72.27 |
| 11v11 | legendary vs amateur | 5 | H | 4-0 | 9-5 | 1.76-0.62 | 64.29 | 74.11 |
| 11v11 | legendary vs amateur | 6 | H | 2-2 | 10-8 | 1.97-1.62 | 55.56 | 54.81 |
| 11v11 | legendary vs amateur | 4 | A | 3-3 | 9-6 | 1.80-0.64 | 60 | 73.73 |
| 11v11 | legendary vs amateur | 5 | A | 1-0 | 6-5 | 1.01-2.57 | 54.55 | 28.32 |
| 11v11 | legendary vs amateur | 6 | A | 2-0 | 5-1 | 1.57-0.25 | 83.33 | 86.30 |
| 5v5 | semi_pro vs amateur | 4 | H | 5-7 | 26-20 | 6.36-4.38 | 56.52 | 59.25 |
| 5v5 | semi_pro vs amateur | 5 | H | 2-2 | 18-20 | 4.47-3.13 | 47.37 | 58.80 |
| 5v5 | semi_pro vs amateur | 6 | H | 6-4 | 23-18 | 5.74-3.10 | 56.10 | 64.91 |
| 5v5 | semi_pro vs amateur | 4 | A | 10-5 | 31-15 | 7.54-2.90 | 67.39 | 72.22 |
| 5v5 | semi_pro vs amateur | 5 | A | 2-2 | 24-16 | 4.29-3.06 | 60 | 58.36 |
| 5v5 | semi_pro vs amateur | 6 | A | 5-1 | 19-20 | 4.19-2.74 | 48.72 | 60.53 |
| 5v5 | professional vs semi_pro | 4 | H | 3-2 | 19-21 | 3.90-4.30 | 47.50 | 47.53 |
| 5v5 | professional vs semi_pro | 5 | H | 3-5 | 18-19 | 4.23-3.76 | 48.65 | 52.93 |
| 5v5 | professional vs semi_pro | 6 | H | 6-4 | 24-18 | 5.28-3.71 | 57.14 | 58.75 |
| 5v5 | professional vs semi_pro | 4 | A | 7-2 | 32-16 | 6.50-3.22 | 66.67 | 66.89 |
| 5v5 | professional vs semi_pro | 5 | A | 5-2 | 20-14 | 4.02-2.43 | 58.82 | 62.33 |
| 5v5 | professional vs semi_pro | 6 | A | 0-0 | 1-2 | 0.17-0.30 | 33.33 | 35.56 |
| 5v5 | world_class vs professional | 4 | H | 3-3 | 14-7 | 3.00-1.57 | 66.67 | 65.60 |
| 5v5 | world_class vs professional | 5 | H | 5-5 | 15-11 | 3.16-2.36 | 57.69 | 57.20 |
| 5v5 | world_class vs professional | 6 | H | 3-3 | 16-14 | 3.13-2.63 | 53.33 | 54.36 |
| 5v5 | world_class vs professional | 4 | A | 5-1 | 20-7 | 4.69-1.23 | 74.07 | 79.27 |
| 5v5 | world_class vs professional | 5 | A | 4-2 | 12-10 | 2.49-2.24 | 54.55 | 52.56 |
| 5v5 | world_class vs professional | 6 | A | 6-3 | 14-8 | 2.73-2.14 | 63.64 | 56.14 |
| 5v5 | legendary vs world_class | 4 | H | 5-1 | 6-9 | 1.37-1.64 | 40 | 45.56 |
| 5v5 | legendary vs world_class | 5 | H | 2-4 | 9-9 | 2.01-1.71 | 50 | 54.09 |
| 5v5 | legendary vs world_class | 6 | H | 4-2 | 14-10 | 3.11-1.75 | 58.33 | 63.97 |
| 5v5 | legendary vs world_class | 4 | A | 4-1 | 15-9 | 3.33-1.64 | 62.50 | 67.03 |
| 5v5 | legendary vs world_class | 5 | A | 6-3 | 13-13 | 3.37-2.17 | 50 | 60.85 |
| 5v5 | legendary vs world_class | 6 | A | 3-2 | 15-7 | 3.88-1.60 | 68.18 | 70.82 |
| 5v5 | legendary vs amateur | 4 | H | 9-1 | 26-8 | 6.29-1.19 | 76.47 | 84.10 |
| 5v5 | legendary vs amateur | 5 | H | 10-0 | 25-8 | 6.29-1.03 | 75.76 | 85.97 |
| 5v5 | legendary vs amateur | 6 | H | 12-0 | 28-5 | 7.68-0.64 | 84.85 | 92.26 |
| 5v5 | legendary vs amateur | 4 | A | 8-0 | 25-6 | 5.56-0.76 | 80.65 | 88.03 |
| 5v5 | legendary vs amateur | 5 | A | 10-1 | 16-12 | 3.12-2.45 | 57.14 | 56.04 |
| 5v5 | legendary vs amateur | 6 | A | 10-0 | 16-12 | 4.16-1.59 | 57.14 | 72.39 |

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
| 5v5_semi_pro_vs_amateur_10min_3x4 | 22.33 **high** / 19.33 **high** | 49.61 / 36.67 **low** | 0.67 / 0.67 | 0 **low** / 0.33 | 0 / 0 | 88.50 / 86.24 |
| 5v5_amateur_vs_semi_pro_10min_3x4 | 17 **high** / 24.67 **high** | 32.64 **low** / 43.82 | 0.33 / 1.67 | 0 **low** / 0 **low** | 0 / 0 | 82.57 / 87.56 |
| 5v5_professional_vs_semi_pro_10min_3x4 | 20.33 **high** / 19.33 **high** | 49.85 / 53.95 **high** | 0.33 / 0 **low** | 0.33 / 0 **low** | 0 / 0 | 86.86 / 88.13 |
| 5v5_semi_pro_vs_professional_10min_3x4 | 10.67 / 17.67 **high** | 38.39 **low** / 35 **low** | 1 / 0 **low** | 0.33 / 0 **low** | 0 / 0 | 81.24 / 80.80 |
| 5v5_world_class_vs_professional_10min_3x4 | 15 **high** / 10.67 | 55.56 **high** / 67.10 **high** | 1 / 0.33 | 0 **low** / 0 **low** | 0 / 0 | 85.96 / 87.76 |
| 5v5_professional_vs_world_class_10min_3x4 | 8.33 / 15.33 **high** | 52.98 **high** / 70.48 **high** | 0.33 / 1.33 | 0 **low** / 0 **low** | 0 / 0 | 87.78 / 85.40 |
| 5v5_legendary_vs_world_class_10min_3x4 | 9.67 / 9.33 | 67.20 **high** / 64.44 **high** | 0.67 / 0.67 | 0 **low** / 0.33 | 0 / 0 | 84.94 / 88.52 |
| 5v5_world_class_vs_legendary_10min_3x4 | 9.67 / 14.33 **high** | 66.54 **high** / 62.39 **high** | 0.67 / 1 | 0 **low** / 0 **low** | 0 / 0 | 87.53 / 86.36 |
| 5v5_legendary_vs_amateur_10min_3x4 | 26.33 **high** / 7 **low** | 64.71 **high** / 31.67 **low** | 1 / 2.33 **high** | 0 **low** / 0.33 | 0 / 0 | 86.67 / 84.21 |
| 5v5_amateur_vs_legendary_10min_3x4 | 10 / 19 **high** | 44.44 / 61.25 **high** | 0.33 / 1.33 | 0.33 / 0 **low** | 0 / 0 | 86.03 / 86.95 |
| 11v11_semi_pro_vs_amateur_10min_3x4 | 6.67 / 6 | 30 **low** / 37.94 **low** | 0.33 / 2 | 0 **low** / 0 **low** | 0 / 0 | 74.28 **low** / 76.03 **low** |
| 11v11_amateur_vs_semi_pro_10min_3x4 | 9.67 **high** / 7.67 **high** | 25.81 **low** / 62.50 **high** | 1.67 / 0.67 | 0 **low** / 0 **low** | 0 / 0 | 79.30 / 77.86 **low** |
| 11v11_professional_vs_semi_pro_10min_3x4 | 6.67 / 6 | 52.22 / 52.18 | 1.33 / 0.67 | 0 **low** / 0 **low** | 0 / 0 | 77.41 **low** / 77.37 **low** |
| 11v11_semi_pro_vs_professional_10min_3x4 | 7.67 **high** / 11.33 **high** | 45.71 / 50 | 1.67 / 2.33 **high** | 0 **low** / 0 **low** | 0 / 0 | 76.69 **low** / 77.48 **low** |
| 11v11_world_class_vs_professional_10min_3x4 | 6.67 / 4.33 | 53.21 / 41.27 **low** | 1 / 0.67 | 0 **low** / 0.33 | 0 / 0 | 74.47 **low** / 76.88 **low** |
| 11v11_professional_vs_world_class_10min_3x4 | 4.33 / 6.67 | 55 / 57.62 **high** | 1.67 / 1.33 | 0 **low** / 0 **low** | 0 / 0 | 74.96 **low** / 72.33 **low** |
| 11v11_legendary_vs_world_class_10min_3x4 | 3.33 **low** / 3 **low** | 24.44 **low** / 55.56 **high** | 2.33 **high** / 0.67 | 0.67 **high** / 0 **low** | 0 / 0 | 74.43 **low** / 73.47 **low** |
| 11v11_world_class_vs_legendary_10min_3x4 | 3.33 **low** / 4 | 41.67 **low** / 67.22 **high** | 0.33 / 2.67 **high** | 0 **low** / 0 **low** | 0 / 0 | 74.75 **low** / 80.22 |
| 11v11_legendary_vs_amateur_10min_3x4 | 8.33 **high** / 5.33 | 60.74 **high** / 41.94 **low** | 2 / 1 | 0 **low** / 0 **low** | 0 / 0 | 79.04 / 79.36 |
| 11v11_amateur_vs_legendary_10min_3x4 | 4 / 6.67 | 17.78 **low** / 42.22 **low** | 2 / 1.67 | 0.33 / 0 **low** | 0 / 0 | 80.29 / 72.78 **low** |

## 5v5 semi_pro vs amateur (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty semi_pro --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `ec20b2655d32afd2` | |
| 5 | `255c60e73fa7ab6d` | |
| 6 | `ed70edb1ea1365a5` | |

Match meta (mean over seeds): goals_total = 8.67, open_play_minutes = 10.00, open_play_pct_of_ticks = 90.83, shots_total = 41.67, ticks_simulated = 39663.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 0.67 | **0.67** |
| goals | 4.33 | 4.33 | **4.33** |
| offsides | 1 | 0 | **0.50** |
| passes_completed_pct | 88.18 | 85.92 | **87.05** |
| possession_pct | 51.01 | 48.99 | **50** |
| shots | 22.33 | 19.33 | **20.83** |
| shots_on_target | 11 | 7 | **9** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 22.33 | 19.33 | **20.83** |
| goals_per_shot | 0.19 | 0.22 | **0.21** |
| mean_distance_m | 9.82 | 11.76 | **10.79** |
| outside_box_pct | 34.75 | 58.70 | **46.72** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 22.33 | 19.33 | **20.83** |
| sot_pct | 49.61 | 36.67 | **43.14** |
| xg | 5.52 | 3.54 | **4.53** |
| xg_per_10min | 5.52 | 3.54 | **4.53** |
| xg_per_shot | 0.25 | 0.18 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 171.0 | 145.7 | **158.3** |
| clearances_per_10min | 2.33 | 3.00 | **2.67** |
| completion.ground_pct | 90.86 | 90.51 | **90.69** |
| completion.lofted_pct | 62.70 | 30 | **46.35** |
| completion.switch_pct | 16.67 | 66.67 | **41.67** |
| completion.through_pct | 86.79 | 78.40 | **82.60** |
| completion_pct | 88.50 | 86.24 | **87.37** |
| forward_share_pct | 54.83 | 61.07 | **57.95** |
| ground_share_pct | 62.31 | 74.78 | **68.55** |
| intercepted_pct | 10.26 | 12.43 | **11.34** |
| lofted_share_pct | 3.27 | 2.95 | **3.11** |
| mean_length_m | 12.07 | 12.22 | **12.14** |
| restart_passes_per_10min | 16.67 | 12.00 | **14.33** |
| switch_share_pct | 0.72 | 1.14 | **0.93** |
| through_share_pct | 34.41 | 22.26 | **28.34** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 18.66 | 18.66 | **18.66** |
| interceptions_per_10min | 18.00 | 17.33 | **17.66** |
| tackle_attempts_per_10min | 24.66 | 12.00 | **18.33** |
| tackle_success_pct | 36.30 | 89.83 | **63.06** |
| tackles_won_per_10min | 9.33 | 10.67 | **10.00** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.35 | 0.32 | **0.34** |
| closing_down_median_s | 0.14 | 0.09 | **0.11** |
| closing_down_unpressed_pct | 45.06 | 46.96 | **46.01** |
| pressure_share_pct | 39.20 | 39.30 | **39.25** |
| receptions_per_10min | 168.0 | 198.3 | **183.1** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 10 | 14.81 | **12.41** |
| goals_within_10s_per_10min | 1.67 | 1.33 | **1.50** |
| high_turnovers_won_per_10min | 13.33 | 9.00 | **11.17** |
| shot_pct_of_high_turnovers | 56.67 | 66.67 | **61.67** |
| shots_within_10s_per_10min | 8.67 | 6.00 | **7.33** |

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
| carrier_episodes_per_10min | 16.00 | 13.00 | **14.50** |
| controlled_player_episodes_per_10min | 63.33 | 63.33 | **63.33** |
| episodes_per_10min | 100.3 | 100.3 | **100.3** |
| initiated_per_10min | 46.00 | 54.33 | **50.16** |
| off_ball_episodes_per_10min | 71.33 | 71.33 | **71.33** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 13.33 | 48.15 | **30.74** |
| catches | 0.67 | 3.67 | **2.17** |
| claims_non_save | 1.33 | 3.33 | **2.33** |
| dive.count | 7.33 | 11 | **9.17** |
| dive.down_max_ticks | 38.67 | 46.33 | **42.50** |
| dive.down_mean_ticks | 18.42 | 19.96 | **19.19** |
| dive.duration_max_ticks | 52.33 | 69 | **60.67** |
| dive.duration_mean_ticks | 26.78 | 30.54 | **28.66** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.67 | **0.33** |
| dive.in_goal_scored_pct | 22.22 | 12.47 | **17.35** |
| dive.live_ball_down.airborne_ticks_per_10min | 83.32 | 121.0 | **102.2** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 97.99 | 135.7 | **116.8** |
| dive.live_ball_down.gather_ticks_per_10min | 5.00 | 0 | **2.50** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 25.66 | 32.00 | **28.83** |
| dive.live_ball_down_ticks | 128.7 | 167.7 | **148.2** |
| dive.live_ball_down_ticks_per_10min | 128.7 | 167.6 | **148.2** |
| dive.per_10min | 7.33 | 11.00 | **9.17** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 51.86 | 59.23 | **55.55** |
| excursion_mean_s | 0.10 | 0.49 | **0.30** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 2 | 7 | **4.50** |
| goals_conceded | 4.33 | 4.33 | **4.33** |
| goals_conceded_gk_gt3m_off_line | 2.33 | 2.33 | **2.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.69 | 2.37 | **1.53** |
| hands.hold_mean_s | 0.68 | 1.29 | **0.98** |
| hands.holds | 1.33 | 4.67 | **3** |
| line_dist_at_conceded_shot_mean_m | 3.38 | 2.54 | **2.96** |
| line_dist_max_m | 5.45 | 6.38 | **5.92** |
| line_dist_mean_m | 3.11 | 3.06 | **3.08** |
| parries | 3 | 3 | **3** |
| parry_central_rest_pct | 16.67 | 0 | **8.33** |
| pct_outside_6yd | 0.03 | 0.08 | **0.06** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.67 | 0.67 | **0.67** |
| rush_per_10min | 0.67 | 0.67 | **0.67** |
| saves | 4.33 | 7.67 | **6** |
| tips_over | 0.67 | 1 | **0.83** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.32 | 8.61 | **8.96** |
| attacking.anchor_dist_m.forward | 11.20 | 12.73 | **11.96** |
| attacking.anchor_dist_m.goalkeeper | 1.11 | 1.15 | **1.13** |
| attacking.anchor_dist_m.midfielder | 15.10 | 14.44 | **14.77** |
| attacking.anchor_dist_shape_m.defender | 4.97 | 5.05 | **5.01** |
| attacking.anchor_dist_shape_m.forward | 8.68 | 8.55 | **8.61** |
| attacking.anchor_dist_shape_m.midfielder | 9.07 | 8.60 | **8.84** |
| attacking.bbox_area_m2 | 362.6 | 357.6 | **360.1** |
| attacking.bbox_depth_m | 20.82 | 20.51 | **20.67** |
| attacking.bbox_width_m | 17.48 | 17.35 | **17.41** |
| attacking.length_m | 20.82 | 20.51 | **20.67** |
| attacking.nearest_mate_mean_m | 11.24 | 11.15 | **11.20** |
| attacking.nearest_mate_p10_m | 4.54 | 4.72 | **4.63** |
| attacking.pct_of_open_play | 49.57 | 50.43 | **50** |
| attacking.stretch_m | 10.02 | 9.91 | **9.97** |
| attacking.width_m | 17.48 | 17.35 | **17.41** |
| defending.anchor_dist_m.defender | 8.29 | 8.04 | **8.16** |
| defending.anchor_dist_m.forward | 13.49 | 15.45 | **14.47** |
| defending.anchor_dist_m.goalkeeper | 1.27 | 1.35 | **1.31** |
| defending.anchor_dist_m.midfielder | 13.05 | 12.78 | **12.92** |
| defending.anchor_dist_shape_m.defender | 7.06 | 7.80 | **7.43** |
| defending.anchor_dist_shape_m.forward | 8.02 | 8.36 | **8.19** |
| defending.anchor_dist_shape_m.midfielder | 6.76 | 6.59 | **6.67** |
| defending.bbox_area_m2 | 322.5 | 283.9 | **303.2** |
| defending.bbox_depth_m | 17.68 | 15.75 | **16.71** |
| defending.bbox_width_m | 17.63 | 17.43 | **17.53** |
| defending.length_m | 17.68 | 15.75 | **16.71** |
| defending.line_x_std_m | 5.11 | 4.13 | **4.62** |
| defending.line_x_variance_m2 | 38.16 | 25.66 | **31.91** |
| defending.nearest_mate_mean_m | 10.76 | 10.24 | **10.50** |
| defending.nearest_mate_p10_m | 5.53 | 5.16 | **5.34** |
| defending.pct_of_open_play | 50.43 | 49.57 | **50** |
| defending.pct_outfield_behind_ball | 68.29 | 63.01 | **65.65** |
| defending.stretch_m | 9.12 | 8.53 | **8.83** |
| defending.swarm2_pct | 0.31 | 0.98 | **0.65** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 17.63 | 17.43 | **17.53** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 34.00 | 27.33 | **30.66** |
| counterpress_pct | 33.82 | 38.88 | **36.35** |
| forward_recovery_speed_mps_0_5s | 6.16 | 6.05 | **6.10** |
| forward_sprint_share_0_5s | 52.63 | 51.47 | **52.05** |
| forward_sprint_share_0_5s_7mps | 41.41 | 40.28 | **40.85** |
| forwards_staying_high_mean | 0.81 | 0.94 | **0.88** |
| in_shape_at_turnover_pct | 52.03 | 36.06 | **44.05** |
| mid_recovery_speed_mps_0_5s | 6.52 | 6.30 | **6.41** |
| mid_sprint_share_0_5s | 58.64 | 55.79 | **57.22** |
| mid_sprint_share_0_5s_7mps | 51.13 | 46.00 | **48.56** |
| outfield_stamina_end_permille | 983.7 | 988.2 | **985.9** |
| pct_outfield_behind_ball_at_3s | 69.00 | 60.30 | **64.65** |
| pct_outfield_behind_ball_at_6s | 70.24 | 50.11 | **60.17** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 11.52 | 11.06 | **11.29** |
| time_to_shape_s | 0.91 | 1.10 | **1.00** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 26.80 | 40.31 | **33.56** |
| time_to_shape_static_s | 0.83 | 0.71 | **0.77** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 23.57 | 21.84 | **22.70** |
| cluster_pct | 1.43 | 1.53 | **1.48** |
| depth_m | 20.89 | 20.20 | **20.55** |
| forward_options_mean | 0.23 | 0.22 | **0.22** |
| nearest_option_dist_m | 13.10 | 12.53 | **12.82** |
| open_options_mean | 1.18 | 1.15 | **1.16** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 57.25 | 57.51 | **57.38** |
| passes_completed_tracked | 148.3 | 119.7 | **134** |
| release_pass_completed_pct | 70.61 | 75 | **72.80** |
| releases_per_10min | 21.00 | 5.67 | **13.33** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 6.33 | 3.67 | **5.00** |
| ticks_with_le1_option_pct | 59.14 | 58.82 | **58.98** |
| width_m | 17.59 | 17.35 | **17.47** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.55 | 12.85 | **12.70** |
| accel_gt10_pct | 47.95 | 49.11 | **48.53** |
| accel_mean_mps2 | 12.48 | 12.81 | **12.65** |
| class_time_pct.0 | 12.07 | 11.95 | **12.01** |
| class_time_pct.1 | 7.34 | 7.74 | **7.54** |
| class_time_pct.2 | 59.53 | 59.31 | **59.42** |
| class_time_pct.3 | 21.05 | 21.00 | **21.03** |
| dspeed_max_mps_per_tick | 6.86 | 6.49 | **6.68** |
| heading_change_p95_deg_per_tick_gt3mps | 4.65 | 4.62 | **4.63** |
| heading_change_pct.0_10 | 98.08 | 98.04 | **98.06** |
| heading_change_pct.10_45 | 1.91 | 1.95 | **1.93** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0 | **0.00** |
| heading_sign_flips_per_player_min | 12.50 | 10.28 | **11.39** |
| lateral_accel_mean_mps2 | 8.68 | 8.57 | **8.63** |
| reversals_per_player_min | 0.03 | 0 | **0.01** |
| side_flips_by_class.0_per_player_min | 109.6 | 85.23 | **97.40** |
| side_flips_by_class.0_share_pct | 44.17 | 37.63 | **40.90** |
| side_flips_by_class.1_per_player_min | 21.93 | 30.14 | **26.04** |
| side_flips_by_class.1_share_pct | 5.37 | 8.58 | **6.97** |
| side_flips_by_class.2_per_player_min | 19.41 | 19.69 | **19.55** |
| side_flips_by_class.2_share_pct | 38.58 | 42.94 | **40.76** |
| side_flips_by_class.3_per_player_min | 16.90 | 14.05 | **15.48** |
| side_flips_by_class.3_share_pct | 11.88 | 10.86 | **11.37** |
| side_flips_cause.desired_per_player_min | 13.89 | 10.95 | **12.42** |
| side_flips_cause.filter_per_player_min | 13.16 | 13.60 | **13.38** |
| side_flips_cause.limiter_per_player_min | 1.03 | 1.23 | **1.13** |
| side_flips_cause.sampler_per_player_min | 1.88 | 1.37 | **1.63** |
| side_flips_per_player_min | 29.95 | 27.16 | **28.56** |
| side_flips_schmitt_per_player_min | 42.20 | 41.42 | **41.81** |
| side_flips_speed_ge3_per_player_min | 39.31 | 34.81 | **37.06** |
| side_flips_speed_lt3_per_player_min | 10.82 | 10.99 | **10.90** |
| speed_oscillation_pct | 4.69 | 4.90 | **4.79** |
| turn_rate_mean_deg_per_s | 110.5 | 109.8 | **110.2** |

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
| correction_vel_corrected_p50_mps | 0.39 | 0.36 | **0.38** |
| correction_vel_corrected_p99_mps | 12.49 | 11.37 | **11.93** |
| correction_vel_corrected_pct | 0.08 | 0.08 | **0.08** |
| correction_vel_max_mps | 12.90 | 12.41 | **12.66** |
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
| cruise_over72_pct | 32.64 | 34.07 | **33.36** |
| dual_chaser_pct_of_loose | 15.28 | 16.18 | **15.73** |
| dual_chaser_ticks_per_min | 293.0 | 309.8 | **301.4** |
| engagers3_pct_of_carrier_ticks | 0 | 0.04 | **0.02** |
| engagers3_ticks_per_min | 0 | 0.30 | **0.15** |
| mark_steal_per_defender_min | 0 | 0 | **0** |
| max_simultaneous_chasers | 3.67 | 3.67 | **3.67** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 5 | 2.33 | **3.67** |
| headers_clear | 0 | 0.33 | **0.17** |
| headers_pass | 1.33 | 1 | **1.17** |
| headers_shot | 3.67 | 1 | **2.33** |
| jumps_gk | 5 | 11 | **8** |
| jumps_outfield | 9.33 | 9.33 | **9.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.67 | 16.71 | 31-46 |
| width_m | 17.41 | 17.53 | 35-48 |
| stretch_m | 9.97 | 8.83 | 7-16 |
| nearest_mate_mean_m | 11.20 | 10.50 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.63 | 5.34 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 amateur vs semi_pro (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty amateur --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `647a3acdfd181793` | |
| 5 | `a2b3ab666396dade` | |
| 6 | `6293b303cdfec574` | |

Match meta (mean over seeds): goals_total = 8.33, open_play_minutes = 10.01, open_play_pct_of_ticks = 90.80, shots_total = 41.67, ticks_simulated = 39764.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 1.67 | **1** |
| goals | 2.67 | 5.67 | **4.17** |
| offsides | 1 | 0.67 | **0.83** |
| passes_completed_pct | 89.21 | 85.88 | **87.54** |
| possession_pct | 47.60 | 52.40 | **50** |
| shots | 17 | 24.67 | **20.83** |
| shots_on_target | 5.33 | 11.33 | **8.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 17 | 24.67 | **20.83** |
| goals_per_shot | 0.17 | 0.22 | **0.20** |
| mean_distance_m | 12.05 | 10.32 | **11.18** |
| outside_box_pct | 62.22 | 38.99 | **50.61** |
| penalties | 0 | 0 | **0** |
| per_10min | 16.98 | 24.63 | **20.81** |
| sot_pct | 32.64 | 43.82 | **38.23** |
| xg | 2.90 | 5.34 | **4.12** |
| xg_per_10min | 2.90 | 5.34 | **4.12** |
| xg_per_shot | 0.17 | 0.21 | **0.19** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 132.1 | 158.1 | **145.1** |
| clearances_per_10min | 2.33 | 1.33 | **1.83** |
| completion.ground_pct | 85.05 | 92.28 | **88.67** |
| completion.lofted_pct | 20 | 50.08 | **35.04** |
| completion.switch_pct | 27.78 | 48.41 | **38.10** |
| completion.through_pct | 83.65 | 87.71 | **85.68** |
| completion_pct | 82.57 | 87.56 | **85.06** |
| forward_share_pct | 62.35 | 49.88 | **56.12** |
| ground_share_pct | 71.92 | 55.22 | **63.57** |
| intercepted_pct | 14.36 | 9.36 | **11.86** |
| lofted_share_pct | 3.28 | 7.11 | **5.19** |
| mean_length_m | 12.96 | 12.84 | **12.90** |
| restart_passes_per_10min | 16.32 | 16.64 | **16.48** |
| switch_share_pct | 2.34 | 2.90 | **2.62** |
| through_share_pct | 24.81 | 37.67 | **31.24** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 19.97 | 13.65 | **16.81** |
| interceptions_per_10min | 14.65 | 18.64 | **16.65** |
| tackle_attempts_per_10min | 5.00 | 18.97 | **11.99** |
| tackle_success_pct | 76.30 | 37 | **56.65** |
| tackles_won_per_10min | 3.67 | 6.66 | **5.16** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.44 | 0.48 | **0.46** |
| closing_down_median_s | 0.14 | 0.21 | **0.18** |
| closing_down_unpressed_pct | 45.12 | 46.03 | **45.58** |
| pressure_share_pct | 37.57 | 30.84 | **34.21** |
| receptions_per_10min | 178.1 | 150.4 | **164.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 13.96 | **6.98** |
| goals_within_10s_per_10min | 0 | 1.67 | **0.83** |
| high_turnovers_won_per_10min | 2.67 | 10.65 | **6.66** |
| shot_pct_of_high_turnovers | 40 | 48.66 | **44.33** |
| shots_within_10s_per_10min | 0.67 | 5.66 | **3.16** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 0 | **0.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.33 | 1.67 | **1** |
| fouls.challenge_per_10min | 0.33 | 1.33 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0.33 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 1.66 | **1.00** |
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
| carrier_episodes_per_10min | 9.98 | 15.32 | **12.65** |
| controlled_player_episodes_per_10min | 79.22 | 79.56 | **79.39** |
| episodes_per_10min | 110.2 | 110.2 | **110.2** |
| initiated_per_10min | 60.60 | 49.59 | **55.09** |
| off_ball_episodes_per_10min | 84.88 | 84.88 | **84.88** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 35.26 | 6.67 | **20.96** |
| catches | 3.67 | 0.33 | **2** |
| claims_non_save | 0.67 | 1 | **0.83** |
| dive.count | 11.33 | 6.33 | **8.83** |
| dive.down_max_ticks | 35.67 | 43.33 | **39.50** |
| dive.down_mean_ticks | 16.58 | 17.43 | **17.01** |
| dive.duration_max_ticks | 49.33 | 67.33 | **58.33** |
| dive.duration_mean_ticks | 28.45 | 28.89 | **28.67** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 5.13 | 16.39 | **10.76** |
| dive.live_ball_down.airborne_ticks_per_10min | 122.4 | 79.91 | **101.2** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 161.7 | 89.24 | **125.5** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 44.92 | 16.65 | **30.78** |
| dive.live_ball_down_ticks | 207 | 106 | **156.5** |
| dive.live_ball_down_ticks_per_10min | 206.6 | 105.9 | **156.2** |
| dive.per_10min | 11.31 | 6.33 | **8.82** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 53.38 | 56.21 | **54.80** |
| excursion_mean_s | 0.03 | 0 | **0.01** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 4.33 | 1.33 | **2.83** |
| goals_conceded | 5.67 | 2.67 | **4.17** |
| goals_conceded_gk_gt3m_off_line | 2 | 1.67 | **1.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.63 | 0.45 | **1.04** |
| hands.hold_mean_s | 1.45 | 0.91 | **1.18** |
| hands.holds | 3.67 | 0.67 | **2.17** |
| line_dist_at_conceded_shot_mean_m | 2.24 | 2.57 | **2.40** |
| line_dist_max_m | 5.16 | 5.18 | **5.17** |
| line_dist_mean_m | 2.97 | 3.10 | **3.03** |
| parries | 4.33 | 3 | **3.67** |
| parry_central_rest_pct | 0 | 11.11 | **5.56** |
| pct_outside_6yd | 0.00 | 0 | **0.00** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0.33 | **0.33** |
| rush_count | 0.33 | 0 | **0.17** |
| rush_per_10min | 0.33 | 0 | **0.17** |
| saves | 10.33 | 3.67 | **7** |
| tips_over | 2.33 | 0.33 | **1.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.74 | 10.10 | **9.42** |
| attacking.anchor_dist_m.forward | 13.43 | 12.30 | **12.87** |
| attacking.anchor_dist_m.goalkeeper | 1.19 | 1.10 | **1.15** |
| attacking.anchor_dist_m.midfielder | 15.44 | 15.65 | **15.54** |
| attacking.anchor_dist_shape_m.defender | 5.41 | 5.55 | **5.48** |
| attacking.anchor_dist_shape_m.forward | 9.30 | 9.94 | **9.62** |
| attacking.anchor_dist_shape_m.midfielder | 9.98 | 8.84 | **9.41** |
| attacking.bbox_area_m2 | 343.8 | 366.5 | **355.1** |
| attacking.bbox_depth_m | 20.25 | 19.60 | **19.92** |
| attacking.bbox_width_m | 16.94 | 18.74 | **17.84** |
| attacking.length_m | 20.25 | 19.60 | **19.92** |
| attacking.nearest_mate_mean_m | 10.90 | 11.33 | **11.12** |
| attacking.nearest_mate_p10_m | 4.83 | 4.71 | **4.77** |
| attacking.pct_of_open_play | 49.74 | 50.26 | **50** |
| attacking.stretch_m | 9.75 | 10.04 | **9.89** |
| attacking.width_m | 16.94 | 18.74 | **17.84** |
| defending.anchor_dist_m.defender | 8.03 | 9.27 | **8.65** |
| defending.anchor_dist_m.forward | 16.01 | 13.71 | **14.86** |
| defending.anchor_dist_m.goalkeeper | 1.38 | 1.30 | **1.34** |
| defending.anchor_dist_m.midfielder | 14.13 | 13.11 | **13.62** |
| defending.anchor_dist_shape_m.defender | 8.04 | 7.70 | **7.87** |
| defending.anchor_dist_shape_m.forward | 8.74 | 8.77 | **8.76** |
| defending.anchor_dist_shape_m.midfielder | 7.79 | 6.98 | **7.39** |
| defending.bbox_area_m2 | 271.4 | 325.2 | **298.3** |
| defending.bbox_depth_m | 15.41 | 17.23 | **16.32** |
| defending.bbox_width_m | 16.89 | 18.28 | **17.59** |
| defending.length_m | 15.41 | 17.23 | **16.32** |
| defending.line_x_std_m | 4.07 | 4.83 | **4.45** |
| defending.line_x_variance_m2 | 25.41 | 36.12 | **30.76** |
| defending.nearest_mate_mean_m | 9.90 | 10.87 | **10.39** |
| defending.nearest_mate_p10_m | 4.90 | 5.64 | **5.27** |
| defending.pct_of_open_play | 50.26 | 49.74 | **50** |
| defending.pct_outfield_behind_ball | 59.90 | 70.05 | **64.98** |
| defending.stretch_m | 8.32 | 9.16 | **8.74** |
| defending.swarm2_pct | 0.51 | 0.53 | **0.52** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.89 | 18.28 | **17.59** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 23.98 | 17.98 | **20.98** |
| counterpress_pct | 30.59 | 47.68 | **39.13** |
| forward_recovery_speed_mps_0_5s | 6.12 | 6.56 | **6.34** |
| forward_sprint_share_0_5s | 52.32 | 60.63 | **56.47** |
| forward_sprint_share_0_5s_7mps | 39.46 | 49.03 | **44.24** |
| forwards_staying_high_mean | 0.95 | 0.67 | **0.81** |
| in_shape_at_turnover_pct | 31.55 | 51.36 | **41.46** |
| mid_recovery_speed_mps_0_5s | 6.36 | 6.47 | **6.42** |
| mid_sprint_share_0_5s | 55.61 | 57.17 | **56.39** |
| mid_sprint_share_0_5s_7mps | 46.72 | 50.41 | **48.56** |
| outfield_stamina_end_permille | 983.8 | 987.7 | **985.7** |
| pct_outfield_behind_ball_at_3s | 61.09 | 68.14 | **64.61** |
| pct_outfield_behind_ball_at_6s | 57.74 | 77.78 | **67.76** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 18.30 | 8.65 | **13.48** |
| time_to_shape_s | 1.06 | 1.24 | **1.15** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 44.16 | 25.36 | **34.76** |
| time_to_shape_static_s | 1.38 | 0.82 | **1.10** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.59 | 23.54 | **22.07** |
| cluster_pct | 1.48 | 1.45 | **1.46** |
| depth_m | 20.62 | 19.56 | **20.09** |
| forward_options_mean | 0.28 | 0.15 | **0.22** |
| nearest_option_dist_m | 12.35 | 13.20 | **12.77** |
| open_options_mean | 1.31 | 1.20 | **1.26** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 59.86 | 63.07 | **61.47** |
| passes_completed_tracked | 106.3 | 135.7 | **121** |
| release_pass_completed_pct | 71.43 | 62.04 | **66.74** |
| releases_per_10min | 6.99 | 17.97 | **12.48** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 5.65 | 6.66 | **6.16** |
| ticks_with_le1_option_pct | 55.15 | 59.19 | **57.17** |
| width_m | 16.81 | 18.82 | **17.81** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.70 | 12.44 | **12.57** |
| accel_gt10_pct | 48.89 | 47.41 | **48.15** |
| accel_mean_mps2 | 12.67 | 12.42 | **12.54** |
| class_time_pct.0 | 12.41 | 12.16 | **12.29** |
| class_time_pct.1 | 7.60 | 7.04 | **7.32** |
| class_time_pct.2 | 59.21 | 59.83 | **59.52** |
| class_time_pct.3 | 20.78 | 20.97 | **20.87** |
| dspeed_max_mps_per_tick | 6.28 | 6.61 | **6.44** |
| heading_change_p95_deg_per_tick_gt3mps | 4.59 | 4.58 | **4.58** |
| heading_change_pct.0_10 | 98.12 | 98.13 | **98.13** |
| heading_change_pct.10_45 | 1.87 | 1.86 | **1.87** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 10.61 | 11.52 | **11.07** |
| lateral_accel_mean_mps2 | 8.37 | 8.65 | **8.51** |
| reversals_per_player_min | 0.01 | 0.04 | **0.02** |
| side_flips_by_class.0_per_player_min | 80.95 | 104.7 | **92.83** |
| side_flips_by_class.0_share_pct | 37.58 | 45.92 | **41.75** |
| side_flips_by_class.1_per_player_min | 25.11 | 25.14 | **25.12** |
| side_flips_by_class.1_share_pct | 7.09 | 6.33 | **6.71** |
| side_flips_by_class.2_per_player_min | 19.68 | 16.93 | **18.31** |
| side_flips_by_class.2_share_pct | 43.59 | 36.51 | **40.05** |
| side_flips_by_class.3_per_player_min | 15.10 | 14.79 | **14.94** |
| side_flips_by_class.3_share_pct | 11.73 | 11.24 | **11.48** |
| side_flips_cause.desired_per_player_min | 10.87 | 12.58 | **11.73** |
| side_flips_cause.filter_per_player_min | 13.22 | 12.46 | **12.84** |
| side_flips_cause.limiter_per_player_min | 1.43 | 1.27 | **1.35** |
| side_flips_cause.sampler_per_player_min | 1.21 | 1.44 | **1.33** |
| side_flips_per_player_min | 26.73 | 27.75 | **27.24** |
| side_flips_schmitt_per_player_min | 40.87 | 40.38 | **40.63** |
| side_flips_speed_ge3_per_player_min | 34.15 | 36.58 | **35.37** |
| side_flips_speed_lt3_per_player_min | 10.58 | 9.16 | **9.87** |
| speed_oscillation_pct | 4.82 | 4.67 | **4.75** |
| turn_rate_mean_deg_per_s | 107.5 | 107.9 | **107.7** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.08 | 0.08 | **0.08** |
| any.depth_mean_m | 0.08 | 0.08 | **0.08** |
| any.events_per_min | 0.07 | 0.07 | **0.07** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.03 | 0.03 | **0.03** |
| any.ticks_per_min | 0.07 | 0.07 | **0.07** |
| correction_vel_corrected_p50_mps | 0.31 | 0.31 | **0.31** |
| correction_vel_corrected_p99_mps | 11.55 | 7.68 | **9.61** |
| correction_vel_corrected_pct | 0.11 | 0.11 | **0.11** |
| correction_vel_max_mps | 12.60 | 12.46 | **12.53** |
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
| teammate.depth_max_m | 0.00 | 0.07 | **0.04** |
| teammate.depth_mean_m | 0.00 | 0.07 | **0.04** |
| teammate.events_per_min | 0.03 | 0.03 | **0.03** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.03 | **0.02** |
| teammate.ticks_per_min | 0.03 | 0.03 | **0.03** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.67 | 7.67 | **7.67** |
| depth.mean_cm | 11.50 | 11.50 | **11.50** |
| depth.onset_closing_speed_mean_mps | 9.53 | 9.53 | **9.53** |
| depth.onset_closing_speed_shallow_mean_mps | 9.53 | 9.53 | **9.53** |
| depth.restart_onset_episodes_per_10min | 0.33 | 0.33 | **0.33** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 33.71 | 33.32 | **33.52** |
| dual_chaser_pct_of_loose | 17.86 | 13.89 | **15.87** |
| dual_chaser_ticks_per_min | 351.5 | 274.3 | **312.9** |
| engagers3_pct_of_carrier_ticks | 0.02 | 0 | **0.01** |
| engagers3_ticks_per_min | 0.17 | 0 | **0.08** |
| mark_steal_per_defender_min | 0.10 | 0.08 | **0.09** |
| max_simultaneous_chasers | 3.67 | 3.33 | **3.50** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 6.33 | 5.67 | **6** |
| headers_clear | 2 | 0 | **1** |
| headers_pass | 3.33 | 0.33 | **1.83** |
| headers_shot | 1 | 5.33 | **3.17** |
| jumps_gk | 11.33 | 6 | **8.67** |
| jumps_outfield | 15.33 | 13 | **14.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.92 | 16.32 | 31-46 |
| width_m | 17.84 | 17.59 | 35-48 |
| stretch_m | 9.89 | 8.74 | 7-16 |
| nearest_mate_mean_m | 11.12 | 10.39 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.77 | 5.27 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs semi_pro (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty professional --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `c3268e916b15b6d8` | |
| 5 | `0899343a4f9e1f60` | |
| 6 | `0f5c2e7656c7e7e6` | |

Match meta (mean over seeds): goals_total = 7.67, open_play_minutes = 10.01, open_play_pct_of_ticks = 91.90, shots_total = 39.67, ticks_simulated = 39234

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 0 | **0.17** |
| goals | 4 | 3.67 | **3.83** |
| offsides | 0.67 | 0.67 | **0.67** |
| passes_completed_pct | 86.91 | 88.94 | **87.93** |
| possession_pct | 45.75 | 54.25 | **50** |
| shots | 20.33 | 19.33 | **19.83** |
| shots_on_target | 10.33 | 10.33 | **10.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 20.33 | 19.33 | **19.83** |
| goals_per_shot | 0.19 | 0.19 | **0.19** |
| mean_distance_m | 10.08 | 11.05 | **10.56** |
| outside_box_pct | 25.51 | 48.76 | **37.14** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 20.31 | 19.30 | **19.81** |
| sot_pct | 49.85 | 53.95 | **51.90** |
| xg | 4.47 | 3.92 | **4.20** |
| xg_per_10min | 4.46 | 3.92 | **4.19** |
| xg_per_shot | 0.22 | 0.20 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 172.4 | 181.1 | **176.8** |
| clearances_per_10min | 2.33 | 1.00 | **1.66** |
| completion.ground_pct | 90.95 | 92.15 | **91.55** |
| completion.lofted_pct | 53.70 | 32.38 | **43.04** |
| completion.switch_pct | 22.22 | 33.33 | **27.78** |
| completion.through_pct | 84.16 | 87.28 | **85.72** |
| completion_pct | 86.86 | 88.13 | **87.50** |
| forward_share_pct | 57.18 | 52.91 | **55.05** |
| ground_share_pct | 55.24 | 58.66 | **56.95** |
| intercepted_pct | 11.79 | 10.05 | **10.92** |
| lofted_share_pct | 2.64 | 3.51 | **3.07** |
| mean_length_m | 12.43 | 12.40 | **12.42** |
| restart_passes_per_10min | 11.32 | 13.31 | **12.32** |
| switch_share_pct | 1.32 | 1.11 | **1.21** |
| through_share_pct | 42.12 | 37.83 | **39.98** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 17.64 | 19.97 | **18.80** |
| interceptions_per_10min | 18.30 | 20.31 | **19.30** |
| tackle_attempts_per_10min | 24.96 | 20.97 | **22.97** |
| tackle_success_pct | 56.02 | 57.97 | **57.00** |
| tackles_won_per_10min | 13.98 | 12.31 | **13.15** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.37 | **0.35** |
| closing_down_median_s | 0.07 | 0.11 | **0.09** |
| closing_down_unpressed_pct | 44.36 | 47.33 | **45.85** |
| pressure_share_pct | 37.17 | 35.49 | **36.33** |
| receptions_per_10min | 208.7 | 199.4 | **204.0** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 25 | 7.64 | **16.32** |
| goals_within_10s_per_10min | 1.67 | 1.00 | **1.33** |
| high_turnovers_won_per_10min | 8.32 | 12.98 | **10.65** |
| shot_pct_of_high_turnovers | 64.29 | 52.90 | **58.59** |
| shots_within_10s_per_10min | 5.32 | 6.99 | **6.15** |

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
| fouls_per_yellow | 1 | NaN | **1** |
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
| carrier_episodes_per_10min | 15.31 | 18.30 | **16.80** |
| controlled_player_episodes_per_10min | 59.24 | 59.58 | **59.41** |
| episodes_per_10min | 95.86 | 95.86 | **95.86** |
| initiated_per_10min | 50.92 | 44.94 | **47.93** |
| off_ball_episodes_per_10min | 62.25 | 62.25 | **62.25** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 17.86 | 34.60 | **26.23** |
| catches | 1.33 | 3 | **2.17** |
| claims_non_save | 1 | 1.33 | **1.17** |
| dive.count | 10 | 9.33 | **9.67** |
| dive.down_max_ticks | 31 | 35.33 | **33.17** |
| dive.down_mean_ticks | 16.85 | 17.43 | **17.14** |
| dive.duration_max_ticks | 39 | 54 | **46.50** |
| dive.duration_mean_ticks | 24.45 | 26.19 | **25.32** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 10.07 | 16.67 | **13.37** |
| dive.live_ball_down.airborne_ticks_per_10min | 123.8 | 102.1 | **113.0** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 137.5 | 120.1 | **128.8** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 30.97 | 13.98 | **22.48** |
| dive.live_ball_down_ticks | 168.7 | 134.3 | **151.5** |
| dive.live_ball_down_ticks_per_10min | 168.4 | 134.1 | **151.3** |
| dive.per_10min | 9.99 | 9.32 | **9.65** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 49.97 | 50.78 | **50.37** |
| excursion_mean_s | 0.07 | 0.33 | **0.20** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 2.33 | 4.33 | **3.33** |
| goals_conceded | 3.67 | 4 | **3.83** |
| goals_conceded_gk_gt3m_off_line | 3.33 | 2.33 | **2.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.14 | 1.26 | **1.20** |
| hands.hold_mean_s | 1.04 | 0.98 | **1.01** |
| hands.holds | 2 | 4 | **3** |
| line_dist_at_conceded_shot_mean_m | 3.68 | 2.57 | **3.12** |
| line_dist_max_m | 5.58 | 6.24 | **5.91** |
| line_dist_mean_m | 3.09 | 3.10 | **3.10** |
| parries | 6.33 | 4 | **5.17** |
| parry_central_rest_pct | 6.67 | 0 | **3.33** |
| pct_outside_6yd | 0.02 | 0.10 | **0.06** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0.33 | **0.33** |
| rush_count | 0.67 | 1 | **0.83** |
| rush_per_10min | 0.67 | 1 | **0.83** |
| saves | 8.67 | 8 | **8.33** |
| tips_over | 1 | 1 | **1** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.60 | 9.40 | **9.00** |
| attacking.anchor_dist_m.forward | 12.80 | 12.32 | **12.56** |
| attacking.anchor_dist_m.goalkeeper | 1.13 | 1.12 | **1.12** |
| attacking.anchor_dist_m.midfielder | 14.96 | 15.14 | **15.05** |
| attacking.anchor_dist_shape_m.defender | 5.16 | 5.37 | **5.26** |
| attacking.anchor_dist_shape_m.forward | 8.99 | 9.30 | **9.14** |
| attacking.anchor_dist_shape_m.midfielder | 8.84 | 9.14 | **8.99** |
| attacking.bbox_area_m2 | 327.0 | 343.3 | **335.1** |
| attacking.bbox_depth_m | 19.74 | 19.74 | **19.74** |
| attacking.bbox_width_m | 16.48 | 17.30 | **16.89** |
| attacking.length_m | 19.74 | 19.74 | **19.74** |
| attacking.nearest_mate_mean_m | 10.63 | 10.93 | **10.78** |
| attacking.nearest_mate_p10_m | 4.43 | 4.29 | **4.36** |
| attacking.pct_of_open_play | 46.70 | 53.30 | **50** |
| attacking.stretch_m | 9.50 | 9.74 | **9.62** |
| attacking.width_m | 16.48 | 17.30 | **16.89** |
| defending.anchor_dist_m.defender | 7.89 | 8.26 | **8.08** |
| defending.anchor_dist_m.forward | 15.33 | 14.41 | **14.87** |
| defending.anchor_dist_m.goalkeeper | 1.34 | 1.27 | **1.31** |
| defending.anchor_dist_m.midfielder | 13.74 | 13.65 | **13.70** |
| defending.anchor_dist_shape_m.defender | 7.45 | 7.44 | **7.45** |
| defending.anchor_dist_shape_m.forward | 8.89 | 8.26 | **8.57** |
| defending.anchor_dist_shape_m.midfielder | 7.77 | 7.52 | **7.65** |
| defending.bbox_area_m2 | 282.3 | 289.9 | **286.1** |
| defending.bbox_depth_m | 16.31 | 16.61 | **16.46** |
| defending.bbox_width_m | 16.79 | 16.93 | **16.86** |
| defending.length_m | 16.31 | 16.61 | **16.46** |
| defending.line_x_std_m | 4.61 | 4.68 | **4.65** |
| defending.line_x_variance_m2 | 31.03 | 33.40 | **32.21** |
| defending.nearest_mate_mean_m | 10.04 | 10.25 | **10.15** |
| defending.nearest_mate_p10_m | 5.01 | 5.14 | **5.07** |
| defending.pct_of_open_play | 53.30 | 46.70 | **50** |
| defending.pct_outfield_behind_ball | 62.09 | 64.13 | **63.11** |
| defending.stretch_m | 8.56 | 8.67 | **8.61** |
| defending.swarm2_pct | 0.96 | 0.79 | **0.87** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.79 | 16.93 | **16.86** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 35.28 | 36.95 | **36.11** |
| counterpress_pct | 49.37 | 45.75 | **47.56** |
| forward_recovery_speed_mps_0_5s | 6.24 | 6.35 | **6.29** |
| forward_sprint_share_0_5s | 53.75 | 56.72 | **55.23** |
| forward_sprint_share_0_5s_7mps | 42.20 | 44.31 | **43.25** |
| forwards_staying_high_mean | 0.85 | 0.87 | **0.86** |
| in_shape_at_turnover_pct | 44.02 | 44.44 | **44.23** |
| mid_recovery_speed_mps_0_5s | 6.50 | 6.45 | **6.48** |
| mid_sprint_share_0_5s | 59.26 | 57.62 | **58.44** |
| mid_sprint_share_0_5s_7mps | 50.24 | 48.76 | **49.50** |
| outfield_stamina_end_permille | 953.3 | 983.4 | **968.4** |
| pct_outfield_behind_ball_at_3s | 58.83 | 68.70 | **63.76** |
| pct_outfield_behind_ball_at_6s | 64.71 | 65.48 | **65.09** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 14.44 | 12.65 | **13.54** |
| time_to_shape_s | 1.13 | 0.95 | **1.04** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 36.77 | 30.58 | **33.67** |
| time_to_shape_static_s | 0.99 | 0.76 | **0.87** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.42 | 26.34 | **24.38** |
| cluster_pct | 2.42 | 2.47 | **2.44** |
| depth_m | 20.00 | 19.79 | **19.89** |
| forward_options_mean | 0.22 | 0.15 | **0.19** |
| nearest_option_dist_m | 12.36 | 12.83 | **12.60** |
| open_options_mean | 1.20 | 1.19 | **1.20** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 60.76 | 57.60 | **59.18** |
| passes_completed_tracked | 146.7 | 156 | **151.3** |
| release_pass_completed_pct | 64.83 | 67.78 | **66.30** |
| releases_per_10min | 26.31 | 15.64 | **20.97** |
| run_abandon_per_10min | 0.33 | 0.33 | **0.33** |
| runs_in_behind_per_10min | 7.33 | 3.99 | **5.66** |
| ticks_with_le1_option_pct | 59.28 | 58.94 | **59.11** |
| width_m | 16.18 | 17.32 | **16.75** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.88 | 12.80 | **12.84** |
| accel_gt10_pct | 49.81 | 48.77 | **49.29** |
| accel_mean_mps2 | 12.81 | 12.71 | **12.76** |
| class_time_pct.0 | 11.84 | 12.61 | **12.22** |
| class_time_pct.1 | 7.99 | 7.34 | **7.67** |
| class_time_pct.2 | 61.09 | 59.37 | **60.23** |
| class_time_pct.3 | 19.08 | 20.69 | **19.88** |
| dspeed_max_mps_per_tick | 6.41 | 5.86 | **6.14** |
| heading_change_p95_deg_per_tick_gt3mps | 4.60 | 4.64 | **4.62** |
| heading_change_pct.0_10 | 98.12 | 98.13 | **98.12** |
| heading_change_pct.10_45 | 1.87 | 1.86 | **1.87** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0 | **0.00** |
| heading_sign_flips_per_player_min | 12.76 | 12.96 | **12.86** |
| lateral_accel_mean_mps2 | 8.88 | 8.90 | **8.89** |
| reversals_per_player_min | 0.01 | 0 | **0.00** |
| side_flips_by_class.0_per_player_min | 106.2 | 102.3 | **104.3** |
| side_flips_by_class.0_share_pct | 40.77 | 42.05 | **41.41** |
| side_flips_by_class.1_per_player_min | 27.34 | 26.31 | **26.83** |
| side_flips_by_class.1_share_pct | 7.13 | 6.29 | **6.71** |
| side_flips_by_class.2_per_player_min | 21.72 | 21.21 | **21.46** |
| side_flips_by_class.2_share_pct | 43.00 | 41.06 | **42.03** |
| side_flips_by_class.3_per_player_min | 14.74 | 15.73 | **15.24** |
| side_flips_by_class.3_share_pct | 9.11 | 10.60 | **9.86** |
| side_flips_cause.desired_per_player_min | 13.64 | 14.16 | **13.90** |
| side_flips_cause.filter_per_player_min | 14.34 | 13.82 | **14.08** |
| side_flips_cause.limiter_per_player_min | 1.14 | 0.99 | **1.07** |
| side_flips_cause.sampler_per_player_min | 1.75 | 1.71 | **1.73** |
| side_flips_per_player_min | 30.87 | 30.68 | **30.77** |
| side_flips_schmitt_per_player_min | 45.37 | 43.33 | **44.35** |
| side_flips_speed_ge3_per_player_min | 39.21 | 39.43 | **39.32** |
| side_flips_speed_lt3_per_player_min | 11.99 | 11.78 | **11.89** |
| speed_oscillation_pct | 4.81 | 4.89 | **4.85** |
| turn_rate_mean_deg_per_s | 111.2 | 110.2 | **110.7** |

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
| correction_vel_corrected_p99_mps | 12.20 | 12.08 | **12.14** |
| correction_vel_corrected_pct | 0.07 | 0.08 | **0.07** |
| correction_vel_max_mps | 12.74 | 13.25 | **12.99** |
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
| cruise_over72_pct | 33.41 | 33.88 | **33.64** |
| dual_chaser_pct_of_loose | 20.86 | 19.83 | **20.35** |
| dual_chaser_ticks_per_min | 376.1 | 357.5 | **366.8** |
| engagers3_pct_of_carrier_ticks | 0 | 0.01 | **0.00** |
| engagers3_ticks_per_min | 0 | 0.07 | **0.03** |
| mark_steal_per_defender_min | 0.12 | 0.11 | **0.11** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4.67 | 1.67 | **3.17** |
| headers_clear | 0.67 | 0.33 | **0.50** |
| headers_pass | 1.33 | 1 | **1.17** |
| headers_shot | 2.67 | 0.33 | **1.50** |
| jumps_gk | 8.33 | 7 | **7.67** |
| jumps_outfield | 7 | 6.33 | **6.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.74 | 16.46 | 31-46 |
| width_m | 16.89 | 16.86 | 35-48 |
| stretch_m | 9.62 | 8.61 | 7-16 |
| nearest_mate_mean_m | 10.78 | 10.15 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.36 | 5.07 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 semi_pro vs professional (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty semi_pro --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `367cbba6d794c0b4` | |
| 5 | `bf01df13b75e8557` | |
| 6 | `c967e46cb0716394` | |

Match meta (mean over seeds): goals_total = 5.33, open_play_minutes = 10.01, open_play_pct_of_ticks = 94.46, shots_total = 28.33, ticks_simulated = 38229

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 0 | **0.50** |
| goals | 1.33 | 4 | **2.67** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 86.75 | 80.04 | **83.39** |
| possession_pct | 46.54 | 53.46 | **50** |
| shots | 10.67 | 17.67 | **14.17** |
| shots_on_target | 5.67 | 9 | **7.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 10.67 | 17.67 | **14.17** |
| goals_per_shot | 0.09 | 0.16 | **0.12** |
| mean_distance_m | 11.47 | 10.78 | **11.13** |
| outside_box_pct | 48.21 | 23.12 | **35.67** |
| penalties | 0 | 0 | **0** |
| per_10min | 10.65 | 17.64 | **14.14** |
| sot_pct | 38.39 | 35 | **36.70** |
| xg | 1.98 | 3.56 | **2.77** |
| xg_per_10min | 1.98 | 3.56 | **2.77** |
| xg_per_shot | 0.18 | 0.19 | **0.18** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 100.1 | 137.7 | **118.9** |
| clearances_per_10min | 1.33 | 2.99 | **2.16** |
| completion.ground_pct | 83.75 | 88.00 | **85.87** |
| completion.lofted_pct | 36.51 | 61.90 | **49.21** |
| completion.switch_pct | 20 | 58.33 | **39.17** |
| completion.through_pct | 85.82 | 73.24 | **79.53** |
| completion_pct | 81.24 | 80.80 | **81.02** |
| forward_share_pct | 61.07 | 59.79 | **60.43** |
| ground_share_pct | 52.12 | 52.40 | **52.26** |
| intercepted_pct | 18.05 | 15.01 | **16.53** |
| lofted_share_pct | 6.10 | 5.35 | **5.72** |
| mean_length_m | 13.44 | 12.73 | **13.08** |
| restart_passes_per_10min | 10.65 | 5.99 | **8.32** |
| switch_share_pct | 5.17 | 0.83 | **3.00** |
| through_share_pct | 41.78 | 42.26 | **42.02** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 16.63 | 14.31 | **15.47** |
| interceptions_per_10min | 12.97 | 15.97 | **14.47** |
| tackle_attempts_per_10min | 18.97 | 16.96 | **17.96** |
| tackle_success_pct | 65.72 | 61.47 | **63.59** |
| tackles_won_per_10min | 9.32 | 10.98 | **10.15** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.31 | 0.47 | **0.39** |
| closing_down_median_s | 0.04 | 0.11 | **0.08** |
| closing_down_unpressed_pct | 45.95 | 44.16 | **45.06** |
| pressure_share_pct | 40.15 | 28.57 | **34.36** |
| receptions_per_10min | 160.3 | 118.4 | **139.4** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 10.83 | 8.10 | **9.47** |
| goals_within_10s_per_10min | 0.67 | 1.33 | **1.00** |
| high_turnovers_won_per_10min | 4.99 | 10.98 | **7.98** |
| shot_pct_of_high_turnovers | 44.17 | 37.39 | **40.78** |
| shots_within_10s_per_10min | 2.33 | 5.99 | **4.16** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 1 | **0.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 0 | **0.50** |
| fouls.challenge_per_10min | 1.00 | 0 | **0.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.00 | 0 | **0.50** |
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
| carrier_episodes_per_10min | 10.64 | 17.63 | **14.14** |
| controlled_player_episodes_per_10min | 49.91 | 48.59 | **49.25** |
| episodes_per_10min | 70.54 | 70.54 | **70.54** |
| initiated_per_10min | 35.28 | 35.27 | **35.27** |
| off_ball_episodes_per_10min | 42.27 | 42.27 | **42.27** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 37.50 | 63.33 | **50.42** |
| catches | 2.33 | 3.33 | **2.83** |
| claims_non_save | 0.33 | 0 | **0.17** |
| dive.count | 10 | 6 | **8** |
| dive.down_max_ticks | 21 | 34 | **27.50** |
| dive.down_mean_ticks | 14.39 | 21.85 | **18.12** |
| dive.duration_max_ticks | 27.33 | 45.33 | **36.33** |
| dive.duration_mean_ticks | 22.94 | 27.10 | **25.02** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 11.11 | 3.33 | **7.22** |
| dive.live_ball_down.airborne_ticks_per_10min | 91.87 | 68.90 | **80.38** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 107.8 | 75.89 | **91.86** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0.33 | 0 | **0.17** |
| dive.live_ball_down.scramble_ticks_per_10min | 30.32 | 10.97 | **20.64** |
| dive.live_ball_down_ticks | 138.7 | 87 | **112.8** |
| dive.live_ball_down_ticks_per_10min | 138.5 | 86.86 | **112.7** |
| dive.per_10min | 9.98 | 5.99 | **7.99** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 48.58 | 57.51 | **53.05** |
| excursion_mean_s | 0.08 | 0 | **0.04** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 2.67 | 3.33 | **3** |
| goals_conceded | 4 | 1.33 | **2.67** |
| goals_conceded_gk_gt3m_off_line | 1.67 | 1 | **1.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.07 | 1.68 | **1.37** |
| hands.hold_mean_s | 1.40 | 1.35 | **1.38** |
| hands.holds | 2.67 | 3.33 | **3** |
| line_dist_at_conceded_shot_mean_m | 2.04 | 2.03 | **2.04** |
| line_dist_max_m | 4.78 | 5.09 | **4.94** |
| line_dist_mean_m | 2.92 | 2.98 | **2.95** |
| parries | 4 | 3 | **3.50** |
| parry_central_rest_pct | 11.11 | 0 | **5.56** |
| pct_outside_6yd | 0.01 | 0 | **0.01** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.33 | 0 | **0.17** |
| rush_per_10min | 0.33 | 0 | **0.17** |
| saves | 6.67 | 7 | **6.83** |
| tips_over | 0.33 | 0.67 | **0.50** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.57 | 8.51 | **8.54** |
| attacking.anchor_dist_m.forward | 17.06 | 12.34 | **14.70** |
| attacking.anchor_dist_m.goalkeeper | 1.50 | 1.20 | **1.35** |
| attacking.anchor_dist_m.midfielder | 13.35 | 15.06 | **14.20** |
| attacking.anchor_dist_shape_m.defender | 5.09 | 5.16 | **5.13** |
| attacking.anchor_dist_shape_m.forward | 13.69 | 9.16 | **11.42** |
| attacking.anchor_dist_shape_m.midfielder | 9.33 | 9.47 | **9.40** |
| attacking.bbox_area_m2 | 422.9 | 361.8 | **392.3** |
| attacking.bbox_depth_m | 21.34 | 20.01 | **20.67** |
| attacking.bbox_width_m | 19.24 | 17.97 | **18.60** |
| attacking.length_m | 21.34 | 20.01 | **20.67** |
| attacking.nearest_mate_mean_m | 12.38 | 11.20 | **11.79** |
| attacking.nearest_mate_p10_m | 6.86 | 4.45 | **5.66** |
| attacking.pct_of_open_play | 62.58 | 37.42 | **50** |
| attacking.stretch_m | 10.69 | 9.99 | **10.34** |
| attacking.width_m | 19.24 | 17.97 | **18.60** |
| defending.anchor_dist_m.defender | 8.56 | 8.26 | **8.41** |
| defending.anchor_dist_m.forward | 13.87 | 13.87 | **13.87** |
| defending.anchor_dist_m.goalkeeper | 1.31 | 1.52 | **1.41** |
| defending.anchor_dist_m.midfielder | 13.90 | 16.53 | **15.22** |
| defending.anchor_dist_shape_m.defender | 7.57 | 8.43 | **8.00** |
| defending.anchor_dist_shape_m.forward | 9.09 | 7.63 | **8.36** |
| defending.anchor_dist_shape_m.midfielder | 7.86 | 9.51 | **8.69** |
| defending.bbox_area_m2 | 272.3 | 614.4 | **443.4** |
| defending.bbox_depth_m | 16.92 | 24.18 | **20.55** |
| defending.bbox_width_m | 15.86 | 22.40 | **19.13** |
| defending.length_m | 16.92 | 24.18 | **20.55** |
| defending.line_x_std_m | 5.11 | 7.92 | **6.51** |
| defending.line_x_variance_m2 | 40.03 | 84.42 | **62.22** |
| defending.nearest_mate_mean_m | 9.92 | 14.61 | **12.27** |
| defending.nearest_mate_p10_m | 5.11 | 10.21 | **7.66** |
| defending.pct_of_open_play | 37.42 | 62.58 | **50** |
| defending.pct_outfield_behind_ball | 61.66 | 52.35 | **57.00** |
| defending.stretch_m | 8.50 | 11.89 | **10.19** |
| defending.swarm2_pct | 0.28 | 0.23 | **0.26** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.86 | 22.40 | **19.13** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 30.27 | 26.28 | **28.27** |
| counterpress_pct | 51.01 | 60.59 | **55.80** |
| forward_recovery_speed_mps_0_5s | 6.03 | 6.44 | **6.24** |
| forward_sprint_share_0_5s | 51.34 | 58.29 | **54.82** |
| forward_sprint_share_0_5s_7mps | 41.58 | 44.87 | **43.22** |
| forwards_staying_high_mean | 0.95 | 0.85 | **0.90** |
| in_shape_at_turnover_pct | 44.76 | 47.73 | **46.25** |
| mid_recovery_speed_mps_0_5s | 6.03 | 6.62 | **6.32** |
| mid_sprint_share_0_5s | 51.80 | 61.34 | **56.57** |
| mid_sprint_share_0_5s_7mps | 42.85 | 52.03 | **47.44** |
| outfield_stamina_end_permille | 951.3 | 984.5 | **967.9** |
| pct_outfield_behind_ball_at_3s | 61.42 | 59.14 | **60.28** |
| pct_outfield_behind_ball_at_6s | 61.33 | 63.02 | **62.17** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 8.97 | 7.97 | **8.47** |
| time_to_shape_s | 0.97 | 1.14 | **1.05** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 40.44 | 36.20 | **38.32** |
| time_to_shape_static_s | 0.80 | 1.28 | **1.04** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 14.64 | 17.86 | **16.25** |
| cluster_pct | 0.59 | 2.00 | **1.29** |
| depth_m | 18.81 | 19.06 | **18.94** |
| forward_options_mean | 0.19 | 0.20 | **0.19** |
| nearest_option_dist_m | 12.07 | 12.42 | **12.25** |
| open_options_mean | 1.36 | 1.25 | **1.30** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 59.49 | 62.53 | **61.01** |
| passes_completed_tracked | 81 | 120 | **100.5** |
| release_pass_completed_pct | 44.79 | 50.36 | **47.57** |
| releases_per_10min | 10.31 | 22.95 | **16.63** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 1.66 | 3.33 | **2.49** |
| ticks_with_le1_option_pct | 49.82 | 53.99 | **51.91** |
| width_m | 17.22 | 18.30 | **17.76** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.74 | 8.79 | **9.77** |
| accel_gt10_pct | 40.76 | 33.28 | **37.02** |
| accel_mean_mps2 | 10.68 | 8.73 | **9.71** |
| class_time_pct.0 | 14.08 | 8.96 | **11.52** |
| class_time_pct.1 | 6.04 | 4.51 | **5.28** |
| class_time_pct.2 | 59.83 | 66.32 | **63.07** |
| class_time_pct.3 | 20.05 | 20.21 | **20.13** |
| dspeed_max_mps_per_tick | 6.71 | 6.86 | **6.79** |
| heading_change_p95_deg_per_tick_gt3mps | 4.60 | 4.64 | **4.62** |
| heading_change_pct.0_10 | 98.60 | 98.19 | **98.39** |
| heading_change_pct.10_45 | 1.39 | 1.80 | **1.60** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 8.37 | 9.30 | **8.83** |
| lateral_accel_mean_mps2 | 13.63 | 8.72 | **11.17** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 63.14 | 121.6 | **92.37** |
| side_flips_by_class.0_share_pct | 40.32 | 45.68 | **43.00** |
| side_flips_by_class.1_per_player_min | 26.01 | 35.03 | **30.52** |
| side_flips_by_class.1_share_pct | 7.61 | 6.46 | **7.04** |
| side_flips_by_class.2_per_player_min | 15.47 | 14.16 | **14.81** |
| side_flips_by_class.2_share_pct | 43.10 | 38.31 | **40.70** |
| side_flips_by_class.3_per_player_min | 10.40 | 10.59 | **10.50** |
| side_flips_by_class.3_share_pct | 8.97 | 9.55 | **9.26** |
| side_flips_cause.desired_per_player_min | 8.07 | 10.17 | **9.12** |
| side_flips_cause.filter_per_player_min | 9.83 | 9.57 | **9.70** |
| side_flips_cause.limiter_per_player_min | 1.11 | 0.77 | **0.94** |
| side_flips_cause.sampler_per_player_min | 1.33 | 1.30 | **1.32** |
| side_flips_per_player_min | 20.34 | 21.82 | **21.08** |
| side_flips_schmitt_per_player_min | 29.81 | 29.79 | **29.80** |
| side_flips_speed_ge3_per_player_min | 27.13 | 44.42 | **35.78** |
| side_flips_speed_lt3_per_player_min | 8.42 | 7.71 | **8.07** |
| speed_oscillation_pct | 4.79 | 4.87 | **4.83** |
| turn_rate_mean_deg_per_s | 149.5 | 108.0 | **128.7** |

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
| correction_vel_corrected_p50_mps | 0.43 | 0.35 | **0.39** |
| correction_vel_corrected_p99_mps | 12.18 | 13.29 | **12.74** |
| correction_vel_corrected_pct | 0.07 | 0.07 | **0.07** |
| correction_vel_max_mps | 13.58 | 14.11 | **13.84** |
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
| depth.onset_closing_speed_mean_mps | 5.32 | 5.32 | **5.32** |
| depth.onset_closing_speed_shallow_mean_mps | 5.32 | 5.32 | **5.32** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 23.04 | 24.26 | **23.65** |
| dual_chaser_pct_of_loose | 12.12 | 11.06 | **11.59** |
| dual_chaser_ticks_per_min | 226.5 | 205.9 | **216.2** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.03 | 0 | **0.01** |
| max_simultaneous_chasers | 3.33 | 3 | **3.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 6 | 2 | **4** |
| headers_clear | 1.67 | 0 | **0.83** |
| headers_pass | 3.33 | 1 | **2.17** |
| headers_shot | 1 | 1 | **1** |
| jumps_gk | 6.33 | 4.67 | **5.50** |
| jumps_outfield | 9 | 8 | **8.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.67 | 20.55 | 31-46 |
| width_m | 18.60 | 19.13 | 35-48 |
| stretch_m | 10.34 | 10.19 | 7-16 |
| nearest_mate_mean_m | 11.79 | 12.27 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.66 | 7.66 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 world_class vs professional (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty world_class --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `314f49ff933e14dd` | |
| 5 | `d63abcc6482a9598` | |
| 6 | `d12c8218f84c19db` | |

Match meta (mean over seeds): goals_total = 7.33, open_play_minutes = 10.02, open_play_pct_of_ticks = 92.12, shots_total = 25.67, ticks_simulated = 39150.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 0.33 | **0.67** |
| goals | 3.67 | 3.67 | **3.67** |
| offsides | 1.33 | 0.67 | **1** |
| passes_completed_pct | 86.57 | 88.28 | **87.43** |
| possession_pct | 48.50 | 51.50 | **50** |
| shots | 15 | 10.67 | **12.83** |
| shots_on_target | 8.33 | 7 | **7.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 15 | 10.67 | **12.83** |
| goals_per_shot | 0.25 | 0.37 | **0.31** |
| mean_distance_m | 10.06 | 10.50 | **10.28** |
| outside_box_pct | 22.00 | 45.45 | **33.73** |
| penalties | 0 | 0 | **0** |
| per_10min | 14.98 | 10.65 | **12.82** |
| sot_pct | 55.56 | 67.10 | **61.33** |
| xg | 3.10 | 2.19 | **2.64** |
| xg_per_10min | 3.09 | 2.19 | **2.64** |
| xg_per_shot | 0.21 | 0.21 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 209.3 | 187.7 | **198.5** |
| clearances_per_10min | 2.66 | 1.67 | **2.16** |
| completion.ground_pct | 90.58 | 92.64 | **91.61** |
| completion.lofted_pct | 27.62 | 47.22 | **37.42** |
| completion.switch_pct | 27.78 | 86.67 | **57.22** |
| completion.through_pct | 83.75 | 85.09 | **84.42** |
| completion_pct | 85.96 | 87.76 | **86.86** |
| forward_share_pct | 48.72 | 52.60 | **50.66** |
| ground_share_pct | 63.08 | 52.60 | **57.84** |
| intercepted_pct | 9.71 | 10.27 | **9.99** |
| lofted_share_pct | 3.81 | 3.15 | **3.48** |
| mean_length_m | 12.07 | 12.67 | **12.37** |
| restart_passes_per_10min | 10.99 | 14.64 | **12.82** |
| switch_share_pct | 1.58 | 1.66 | **1.62** |
| through_share_pct | 33.11 | 44.25 | **38.68** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 19.30 | 17.30 | **18.30** |
| interceptions_per_10min | 19.30 | 20.30 | **19.80** |
| tackle_attempts_per_10min | 43.60 | 25.29 | **34.44** |
| tackle_success_pct | 65.83 | 67.64 | **66.74** |
| tackles_won_per_10min | 28.28 | 17.30 | **22.79** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.27 | **0.29** |
| closing_down_median_s | 0.08 | 0.02 | **0.05** |
| closing_down_unpressed_pct | 41.33 | 48.67 | **45.00** |
| pressure_share_pct | 36.41 | 34.03 | **35.22** |
| receptions_per_10min | 219.0 | 236.3 | **227.6** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 13.22 | 12.45 | **12.84** |
| goals_within_10s_per_10min | 1.66 | 1.33 | **1.50** |
| high_turnovers_won_per_10min | 12.31 | 10.65 | **11.48** |
| shot_pct_of_high_turnovers | 43.96 | 24.91 | **34.43** |
| shots_within_10s_per_10min | 5.99 | 3.00 | **4.49** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0.67 | **0.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 0.33 | **0.67** |
| fouls.challenge_per_10min | 1.00 | 0.33 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.00 | 0.33 | **0.67** |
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
| carrier_episodes_per_10min | 15.98 | 27.96 | **21.97** |
| controlled_player_episodes_per_10min | 75.88 | 75.88 | **75.88** |
| episodes_per_10min | 116.8 | 116.8 | **116.8** |
| initiated_per_10min | 63.55 | 53.25 | **58.40** |
| off_ball_episodes_per_10min | 72.87 | 72.87 | **72.87** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 38.89 | 37.62 | **38.25** |
| catches | 1.67 | 2.33 | **2** |
| claims_non_save | 1 | 0.67 | **0.83** |
| dive.count | 4.33 | 11 | **7.67** |
| dive.down_max_ticks | 29 | 42.33 | **35.67** |
| dive.down_mean_ticks | 19.22 | 20.68 | **19.95** |
| dive.duration_max_ticks | 34.67 | 60 | **47.33** |
| dive.duration_mean_ticks | 24.28 | 29.41 | **26.85** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 15 | 25 | **20** |
| dive.live_ball_down.airborne_ticks_per_10min | 44.25 | 121.2 | **82.73** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 46.25 | 136.9 | **91.55** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0.33 | **0.17** |
| dive.live_ball_down.scramble_ticks_per_10min | 11.33 | 9.66 | **10.49** |
| dive.live_ball_down_ticks | 57.67 | 147 | **102.3** |
| dive.live_ball_down_ticks_per_10min | 57.57 | 146.8 | **102.2** |
| dive.per_10min | 4.33 | 10.99 | **7.66** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 51.88 | 59.04 | **55.46** |
| excursion_mean_s | 0.26 | 0.14 | **0.20** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 2.67 | 3 | **2.83** |
| goals_conceded | 3.67 | 3.67 | **3.67** |
| goals_conceded_gk_gt3m_off_line | 2.33 | 3 | **2.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.50 | 1.82 | **1.66** |
| hands.hold_mean_s | 1.16 | 1.61 | **1.39** |
| hands.holds | 2 | 2.67 | **2.33** |
| line_dist_at_conceded_shot_mean_m | 3.23 | 3.69 | **3.46** |
| line_dist_max_m | 6.08 | 5.41 | **5.74** |
| line_dist_mean_m | 3.12 | 3.10 | **3.11** |
| parries | 2.33 | 3 | **2.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.09 | 0.07 | **0.08** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.67 | 1 | **0.83** |
| rush_per_10min | 0.67 | 1 | **0.83** |
| saves | 4 | 6 | **5** |
| tips_over | 0 | 0.67 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.71 | 9.41 | **9.06** |
| attacking.anchor_dist_m.forward | 13.15 | 11.69 | **12.42** |
| attacking.anchor_dist_m.goalkeeper | 1.13 | 1.13 | **1.13** |
| attacking.anchor_dist_m.midfielder | 14.75 | 15.56 | **15.15** |
| attacking.anchor_dist_shape_m.defender | 5.69 | 5.62 | **5.65** |
| attacking.anchor_dist_shape_m.forward | 9.71 | 9.28 | **9.49** |
| attacking.anchor_dist_shape_m.midfielder | 9.28 | 10.21 | **9.74** |
| attacking.bbox_area_m2 | 314.1 | 333.2 | **323.6** |
| attacking.bbox_depth_m | 18.73 | 19.28 | **19.00** |
| attacking.bbox_width_m | 16.40 | 17.10 | **16.75** |
| attacking.length_m | 18.73 | 19.28 | **19.00** |
| attacking.nearest_mate_mean_m | 10.31 | 10.81 | **10.56** |
| attacking.nearest_mate_p10_m | 3.96 | 4.69 | **4.33** |
| attacking.pct_of_open_play | 50.75 | 49.25 | **50** |
| attacking.stretch_m | 9.20 | 9.50 | **9.35** |
| attacking.width_m | 16.40 | 17.10 | **16.75** |
| defending.anchor_dist_m.defender | 8.26 | 8.62 | **8.44** |
| defending.anchor_dist_m.forward | 15.03 | 13.78 | **14.41** |
| defending.anchor_dist_m.goalkeeper | 1.34 | 1.29 | **1.31** |
| defending.anchor_dist_m.midfielder | 13.67 | 13.80 | **13.74** |
| defending.anchor_dist_shape_m.defender | 8.49 | 7.65 | **8.07** |
| defending.anchor_dist_shape_m.forward | 9.44 | 9.18 | **9.31** |
| defending.anchor_dist_shape_m.midfielder | 8.20 | 8.50 | **8.35** |
| defending.bbox_area_m2 | 261.2 | 265.3 | **263.3** |
| defending.bbox_depth_m | 15.42 | 15.95 | **15.68** |
| defending.bbox_width_m | 16.07 | 16.45 | **16.26** |
| defending.length_m | 15.42 | 15.95 | **15.68** |
| defending.line_x_std_m | 4.47 | 4.53 | **4.50** |
| defending.line_x_variance_m2 | 31.74 | 30.05 | **30.90** |
| defending.nearest_mate_mean_m | 9.41 | 9.84 | **9.62** |
| defending.nearest_mate_p10_m | 3.59 | 5.05 | **4.32** |
| defending.pct_of_open_play | 49.25 | 50.75 | **50** |
| defending.pct_outfield_behind_ball | 65.61 | 66.19 | **65.90** |
| defending.stretch_m | 8.17 | 8.36 | **8.26** |
| defending.swarm2_pct | 2.02 | 0.47 | **1.25** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.07 | 16.45 | **16.26** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 37.94 | 44.92 | **41.43** |
| counterpress_pct | 51.75 | 43.32 | **47.53** |
| forward_recovery_speed_mps_0_5s | 6.23 | 6.08 | **6.16** |
| forward_sprint_share_0_5s | 54.72 | 51.76 | **53.24** |
| forward_sprint_share_0_5s_7mps | 42.43 | 38.87 | **40.65** |
| forwards_staying_high_mean | 0.91 | 0.94 | **0.92** |
| in_shape_at_turnover_pct | 43.16 | 44.31 | **43.74** |
| mid_recovery_speed_mps_0_5s | 6.43 | 6.43 | **6.43** |
| mid_sprint_share_0_5s | 58.06 | 57.00 | **57.53** |
| mid_sprint_share_0_5s_7mps | 49.26 | 47.68 | **48.47** |
| outfield_stamina_end_permille | 982.2 | 994.2 | **988.2** |
| pct_outfield_behind_ball_at_3s | 68.25 | 64.19 | **66.22** |
| pct_outfield_behind_ball_at_6s | 62.62 | 60.22 | **61.42** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 12.70 | 6.82 | **9.76** |
| time_to_shape_s | 0.70 | 0.77 | **0.73** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 31.59 | 27.66 | **29.62** |
| time_to_shape_static_s | 0.70 | 0.50 | **0.60** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.63 | 23.63 | **23.13** |
| cluster_pct | 4.56 | 3.26 | **3.91** |
| depth_m | 18.98 | 19.03 | **19.01** |
| forward_options_mean | 0.23 | 0.20 | **0.22** |
| nearest_option_dist_m | 12.50 | 12.87 | **12.69** |
| open_options_mean | 1.24 | 1.20 | **1.22** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 66.25 | 56.48 | **61.37** |
| passes_completed_tracked | 177.3 | 162.3 | **169.8** |
| release_pass_completed_pct | 67.69 | 69.61 | **68.65** |
| releases_per_10min | 29.95 | 40.26 | **35.10** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 4.99 | 5.33 | **5.16** |
| ticks_with_le1_option_pct | 57.06 | 58.66 | **57.86** |
| width_m | 16.38 | 17.26 | **16.82** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.67 | 13.52 | **13.59** |
| accel_gt10_pct | 52.80 | 51.68 | **52.24** |
| accel_mean_mps2 | 13.56 | 13.37 | **13.47** |
| class_time_pct.0 | 12.41 | 12.72 | **12.56** |
| class_time_pct.1 | 9.18 | 7.56 | **8.37** |
| class_time_pct.2 | 59.22 | 59.41 | **59.31** |
| class_time_pct.3 | 19.19 | 20.31 | **19.75** |
| dspeed_max_mps_per_tick | 6.97 | 6.20 | **6.58** |
| heading_change_p95_deg_per_tick_gt3mps | 4.76 | 4.70 | **4.73** |
| heading_change_pct.0_10 | 97.93 | 98.06 | **97.99** |
| heading_change_pct.10_45 | 2.06 | 1.93 | **2.00** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 15.24 | 14.11 | **14.67** |
| lateral_accel_mean_mps2 | 9.38 | 9.29 | **9.34** |
| reversals_per_player_min | 0.01 | 0.02 | **0.01** |
| side_flips_by_class.0_per_player_min | 116.4 | 106.7 | **111.6** |
| side_flips_by_class.0_share_pct | 40.72 | 41.15 | **40.93** |
| side_flips_by_class.1_per_player_min | 34.46 | 29.38 | **31.92** |
| side_flips_by_class.1_share_pct | 8.90 | 6.74 | **7.82** |
| side_flips_by_class.2_per_player_min | 24.34 | 23.39 | **23.86** |
| side_flips_by_class.2_share_pct | 40.65 | 42.14 | **41.40** |
| side_flips_by_class.3_per_player_min | 17.99 | 16.19 | **17.09** |
| side_flips_by_class.3_share_pct | 9.73 | 9.97 | **9.85** |
| side_flips_cause.desired_per_player_min | 16.17 | 14.50 | **15.34** |
| side_flips_cause.filter_per_player_min | 15.78 | 14.73 | **15.26** |
| side_flips_cause.limiter_per_player_min | 1.35 | 1.45 | **1.40** |
| side_flips_cause.sampler_per_player_min | 2.16 | 2.29 | **2.23** |
| side_flips_per_player_min | 35.47 | 32.98 | **34.22** |
| side_flips_schmitt_per_player_min | 46.70 | 46.09 | **46.39** |
| side_flips_speed_ge3_per_player_min | 44.80 | 41.61 | **43.21** |
| side_flips_speed_lt3_per_player_min | 14.25 | 13.17 | **13.71** |
| speed_oscillation_pct | 5.04 | 4.91 | **4.98** |
| turn_rate_mean_deg_per_s | 117.2 | 114.8 | **116.0** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.15 | 0.15 | **0.15** |
| any.depth_mean_m | 0.11 | 0.11 | **0.11** |
| any.events_per_min | 0.10 | 0.10 | **0.10** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.07 | 0.07 | **0.07** |
| any.ticks_per_min | 0.10 | 0.10 | **0.10** |
| correction_vel_corrected_p50_mps | 0.38 | 0.39 | **0.38** |
| correction_vel_corrected_p99_mps | 12.56 | 12.88 | **12.72** |
| correction_vel_corrected_pct | 0.11 | 0.11 | **0.11** |
| correction_vel_max_mps | 14.66 | 14.34 | **14.50** |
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
| teammate.depth_max_m | 0.15 | 0 | **0.07** |
| teammate.depth_mean_m | 0.11 | 0 | **0.06** |
| teammate.events_per_min | 0.10 | 0 | **0.05** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.07 | 0 | **0.03** |
| teammate.ticks_per_min | 0.10 | 0 | **0.05** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 14.67 | 14.67 | **14.67** |
| depth.mean_cm | 16.56 | 16.56 | **16.56** |
| depth.onset_closing_speed_mean_mps | 4.76 | 4.76 | **4.76** |
| depth.onset_closing_speed_shallow_mean_mps | 4.76 | 4.76 | **4.76** |
| depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.67 | 0.67 | **0.67** |
| depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 35.62 | 34.61 | **35.11** |
| dual_chaser_pct_of_loose | 21.80 | 17.12 | **19.46** |
| dual_chaser_ticks_per_min | 411.9 | 323.4 | **367.7** |
| engagers3_pct_of_carrier_ticks | 0.95 | 0.05 | **0.50** |
| engagers3_ticks_per_min | 8.26 | 0.40 | **4.33** |
| mark_steal_per_defender_min | 0.10 | 0.04 | **0.07** |
| max_simultaneous_chasers | 4 | 3.67 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 6 | 4 | **5** |
| headers_clear | 1 | 2 | **1.50** |
| headers_pass | 2.67 | 2 | **2.33** |
| headers_shot | 2.33 | 0 | **1.17** |
| jumps_gk | 3 | 6 | **4.50** |
| jumps_outfield | 12 | 10 | **11** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.00 | 15.68 | 31-46 |
| width_m | 16.75 | 16.26 | 35-48 |
| stretch_m | 9.35 | 8.26 | 7-16 |
| nearest_mate_mean_m | 10.56 | 9.62 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.33 | 4.32 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs world_class (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty professional --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `0da158c2e6b5d767` | |
| 5 | `4c62fc6547752946` | |
| 6 | `21e8bf5a876013bc` | |

Match meta (mean over seeds): goals_total = 7, open_play_minutes = 10.02, open_play_pct_of_ticks = 92.33, shots_total = 23.67, ticks_simulated = 39056.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 1.33 | **0.83** |
| goals | 2 | 5 | **3.50** |
| offsides | 0.67 | 1.67 | **1.17** |
| passes_completed_pct | 88.37 | 86.70 | **87.54** |
| possession_pct | 50.87 | 49.13 | **50** |
| shots | 8.33 | 15.33 | **11.83** |
| shots_on_target | 4.33 | 10.67 | **7.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 8.33 | 15.33 | **11.83** |
| goals_per_shot | 0.24 | 0.34 | **0.29** |
| mean_distance_m | 10.37 | 9.95 | **10.16** |
| outside_box_pct | 41.55 | 21.03 | **31.29** |
| penalties | 0 | 0 | **0** |
| per_10min | 8.32 | 15.31 | **11.82** |
| sot_pct | 52.98 | 70.48 | **61.73** |
| xg | 1.87 | 3.30 | **2.59** |
| xg_per_10min | 1.87 | 3.30 | **2.58** |
| xg_per_shot | 0.22 | 0.21 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 187.0 | 194.7 | **190.9** |
| clearances_per_10min | 3.00 | 2.66 | **2.83** |
| completion.ground_pct | 93.22 | 90.54 | **91.88** |
| completion.lofted_pct | 22.22 | 24.44 | **23.33** |
| completion.switch_pct | 33.33 | 27.78 | **30.56** |
| completion.through_pct | 83.42 | 84.78 | **84.10** |
| completion_pct | 87.78 | 85.40 | **86.59** |
| forward_share_pct | 55.62 | 51.30 | **53.46** |
| ground_share_pct | 57.82 | 59.98 | **58.90** |
| intercepted_pct | 10.10 | 10.42 | **10.26** |
| lofted_share_pct | 2.40 | 4.43 | **3.42** |
| mean_length_m | 12.22 | 12.92 | **12.57** |
| restart_passes_per_10min | 18.64 | 6.99 | **12.82** |
| switch_share_pct | 0.89 | 3.05 | **1.97** |
| through_share_pct | 39.78 | 35.58 | **37.68** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 15.64 | 19.29 | **17.47** |
| interceptions_per_10min | 20.30 | 19.29 | **19.80** |
| tackle_attempts_per_10min | 20.30 | 39.61 | **29.95** |
| tackle_success_pct | 55.19 | 72.28 | **63.73** |
| tackles_won_per_10min | 11.31 | 28.62 | **19.97** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.35 | 0.33 | **0.34** |
| closing_down_median_s | 0.07 | 0.12 | **0.10** |
| closing_down_unpressed_pct | 48.40 | 43.90 | **46.15** |
| pressure_share_pct | 32.96 | 31.70 | **32.33** |
| receptions_per_10min | 218.7 | 216.0 | **217.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 6.55 | 5.13 | **5.84** |
| goals_within_10s_per_10min | 0.67 | 0.66 | **0.66** |
| high_turnovers_won_per_10min | 8.98 | 11.98 | **10.48** |
| shot_pct_of_high_turnovers | 31.19 | 36.27 | **33.73** |
| shots_within_10s_per_10min | 2.99 | 4.33 | **3.66** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 0.33 | **0.67** |
| blue_cards | 0 | 0.33 | **0.17** |
| fouls | 0.33 | 1.33 | **0.83** |
| fouls.challenge_per_10min | 0.33 | 1.33 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 1.33 | **0.83** |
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
| carrier_episodes_per_10min | 26.29 | 13.98 | **20.14** |
| controlled_player_episodes_per_10min | 75.55 | 72.23 | **73.89** |
| episodes_per_10min | 109.8 | 109.8 | **109.8** |
| initiated_per_10min | 40.94 | 68.88 | **54.91** |
| off_ball_episodes_per_10min | 69.55 | 69.55 | **69.55** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 35.71 | 20 | **27.86** |
| catches | 2.67 | 1 | **1.83** |
| claims_non_save | 1 | 0.67 | **0.83** |
| dive.count | 9.67 | 4 | **6.83** |
| dive.down_max_ticks | 42.33 | 24.67 | **33.50** |
| dive.down_mean_ticks | 18.93 | 12.22 | **15.58** |
| dive.duration_max_ticks | 62.33 | 48.33 | **55.33** |
| dive.duration_mean_ticks | 27.01 | 28.17 | **27.59** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 6.73 | 11.11 | **8.92** |
| dive.live_ball_down.airborne_ticks_per_10min | 115.5 | 55.58 | **85.55** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 134.5 | 64.89 | **99.69** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 33.27 | 8.31 | **20.79** |
| dive.live_ball_down_ticks | 168 | 73.33 | **120.7** |
| dive.live_ball_down_ticks_per_10min | 167.8 | 73.20 | **120.5** |
| dive.per_10min | 9.65 | 3.99 | **6.82** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 55.87 | 56.17 | **56.02** |
| excursion_mean_s | 0.15 | 0.09 | **0.12** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 3.67 | 1.67 | **2.67** |
| goals_conceded | 5 | 2 | **3.50** |
| goals_conceded_gk_gt3m_off_line | 1.33 | 1 | **1.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.09 | 0.87 | **1.48** |
| hands.hold_mean_s | 1.54 | 1.91 | **1.73** |
| hands.holds | 3 | 1 | **2** |
| line_dist_at_conceded_shot_mean_m | 2.77 | 2.69 | **2.73** |
| line_dist_max_m | 5.41 | 5.63 | **5.52** |
| line_dist_mean_m | 3.10 | 3.12 | **3.11** |
| parries | 4.33 | 2.33 | **3.33** |
| parry_central_rest_pct | 8.33 | 0 | **4.17** |
| pct_outside_6yd | 0.02 | 0.04 | **0.03** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 0.33 | 1 | **0.67** |
| rush_per_10min | 0.33 | 1.00 | **0.66** |
| saves | 7.33 | 3.67 | **5.50** |
| tips_over | 0.33 | 0.33 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.49 | 8.71 | **9.10** |
| attacking.anchor_dist_m.forward | 12.32 | 12.65 | **12.49** |
| attacking.anchor_dist_m.goalkeeper | 1.14 | 1.12 | **1.13** |
| attacking.anchor_dist_m.midfielder | 15.01 | 15.12 | **15.06** |
| attacking.anchor_dist_shape_m.defender | 5.77 | 5.64 | **5.70** |
| attacking.anchor_dist_shape_m.forward | 9.74 | 9.47 | **9.60** |
| attacking.anchor_dist_shape_m.midfielder | 9.77 | 9.93 | **9.85** |
| attacking.bbox_area_m2 | 318.6 | 340.7 | **329.6** |
| attacking.bbox_depth_m | 19.41 | 19.48 | **19.44** |
| attacking.bbox_width_m | 16.17 | 17.01 | **16.59** |
| attacking.length_m | 19.41 | 19.48 | **19.44** |
| attacking.nearest_mate_mean_m | 10.41 | 10.89 | **10.65** |
| attacking.nearest_mate_p10_m | 4.17 | 4.22 | **4.19** |
| attacking.pct_of_open_play | 49.13 | 50.87 | **50** |
| attacking.stretch_m | 9.35 | 9.58 | **9.47** |
| attacking.width_m | 16.17 | 17.01 | **16.59** |
| defending.anchor_dist_m.defender | 8.37 | 8.20 | **8.29** |
| defending.anchor_dist_m.forward | 14.07 | 15.20 | **14.64** |
| defending.anchor_dist_m.goalkeeper | 1.33 | 1.35 | **1.34** |
| defending.anchor_dist_m.midfielder | 13.76 | 13.97 | **13.87** |
| defending.anchor_dist_shape_m.defender | 7.72 | 8.25 | **7.99** |
| defending.anchor_dist_shape_m.forward | 9.03 | 9.45 | **9.24** |
| defending.anchor_dist_shape_m.midfielder | 8.47 | 8.81 | **8.64** |
| defending.bbox_area_m2 | 254.5 | 263.4 | **259.0** |
| defending.bbox_depth_m | 15.76 | 15.75 | **15.75** |
| defending.bbox_width_m | 16.06 | 16.00 | **16.03** |
| defending.length_m | 15.76 | 15.75 | **15.75** |
| defending.line_x_std_m | 4.29 | 4.66 | **4.47** |
| defending.line_x_variance_m2 | 26.94 | 34.15 | **30.55** |
| defending.nearest_mate_mean_m | 9.67 | 9.62 | **9.64** |
| defending.nearest_mate_p10_m | 4.79 | 3.78 | **4.29** |
| defending.pct_of_open_play | 50.87 | 49.13 | **50** |
| defending.pct_outfield_behind_ball | 64.55 | 65.59 | **65.07** |
| defending.stretch_m | 8.21 | 8.30 | **8.26** |
| defending.swarm2_pct | 0.28 | 2.03 | **1.16** |
| defending.swarm3_pct | 0 | 0.10 | **0.05** |
| defending.width_m | 16.06 | 16.00 | **16.03** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 42.59 | 31.61 | **37.10** |
| counterpress_pct | 40.00 | 45.93 | **42.97** |
| forward_recovery_speed_mps_0_5s | 6.19 | 6.48 | **6.33** |
| forward_sprint_share_0_5s | 53.38 | 58.31 | **55.84** |
| forward_sprint_share_0_5s_7mps | 42.10 | 47.57 | **44.84** |
| forwards_staying_high_mean | 0.88 | 0.78 | **0.83** |
| in_shape_at_turnover_pct | 44.23 | 42.39 | **43.31** |
| mid_recovery_speed_mps_0_5s | 6.40 | 6.59 | **6.50** |
| mid_sprint_share_0_5s | 57.16 | 60.62 | **58.89** |
| mid_sprint_share_0_5s_7mps | 46.69 | 51.49 | **49.09** |
| outfield_stamina_end_permille | 991.7 | 972.1 | **981.9** |
| pct_outfield_behind_ball_at_3s | 63.79 | 64.26 | **64.02** |
| pct_outfield_behind_ball_at_6s | 62.99 | 67.73 | **65.36** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 12.55 | 17.08 | **14.81** |
| time_to_shape_s | 0.75 | 1.03 | **0.89** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 34.71 | 39.00 | **36.85** |
| time_to_shape_static_s | 0.69 | 0.99 | **0.84** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 23.09 | 22.79 | **22.94** |
| cluster_pct | 3.57 | 3.31 | **3.44** |
| depth_m | 19.42 | 19.37 | **19.39** |
| forward_options_mean | 0.23 | 0.21 | **0.22** |
| nearest_option_dist_m | 12.60 | 12.69 | **12.64** |
| open_options_mean | 1.26 | 1.20 | **1.23** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 65.46 | 62.66 | **64.06** |
| passes_completed_tracked | 161.7 | 165.3 | **163.5** |
| release_pass_completed_pct | 68.05 | 62.13 | **65.09** |
| releases_per_10min | 30.61 | 27.62 | **29.12** |
| run_abandon_per_10min | 0.33 | 0.33 | **0.33** |
| runs_in_behind_per_10min | 5.32 | 5.32 | **5.32** |
| ticks_with_le1_option_pct | 57.19 | 59.80 | **58.49** |
| width_m | 16.06 | 16.71 | **16.38** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.22 | 13.47 | **13.35** |
| accel_gt10_pct | 50.91 | 51.64 | **51.28** |
| accel_mean_mps2 | 13.11 | 13.40 | **13.25** |
| class_time_pct.0 | 12.45 | 12.64 | **12.55** |
| class_time_pct.1 | 7.90 | 8.93 | **8.42** |
| class_time_pct.2 | 59.38 | 59.67 | **59.53** |
| class_time_pct.3 | 20.28 | 18.75 | **19.51** |
| dspeed_max_mps_per_tick | 6.88 | 6.41 | **6.65** |
| heading_change_p95_deg_per_tick_gt3mps | 4.63 | 4.71 | **4.67** |
| heading_change_pct.0_10 | 97.99 | 97.96 | **97.97** |
| heading_change_pct.10_45 | 2.00 | 2.03 | **2.02** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 14.19 | 14.25 | **14.22** |
| lateral_accel_mean_mps2 | 9.01 | 9.19 | **9.10** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 106.5 | 106.9 | **106.7** |
| side_flips_by_class.0_share_pct | 40.51 | 40.02 | **40.27** |
| side_flips_by_class.1_per_player_min | 31.85 | 33.50 | **32.68** |
| side_flips_by_class.1_share_pct | 7.68 | 8.90 | **8.29** |
| side_flips_by_class.2_per_player_min | 22.00 | 23.71 | **22.85** |
| side_flips_by_class.2_share_pct | 39.91 | 41.86 | **40.88** |
| side_flips_by_class.3_per_player_min | 19.15 | 16.55 | **17.85** |
| side_flips_by_class.3_share_pct | 11.89 | 9.22 | **10.56** |
| side_flips_cause.desired_per_player_min | 14.71 | 14.69 | **14.70** |
| side_flips_cause.filter_per_player_min | 14.65 | 15.34 | **14.99** |
| side_flips_cause.limiter_per_player_min | 1.23 | 1.39 | **1.31** |
| side_flips_cause.sampler_per_player_min | 2.12 | 2.31 | **2.21** |
| side_flips_per_player_min | 32.70 | 33.73 | **33.22** |
| side_flips_schmitt_per_player_min | 44.79 | 46.54 | **45.67** |
| side_flips_speed_ge3_per_player_min | 41.15 | 42.82 | **41.98** |
| side_flips_speed_lt3_per_player_min | 13.53 | 13.38 | **13.45** |
| speed_oscillation_pct | 4.94 | 5.01 | **4.98** |
| turn_rate_mean_deg_per_s | 113.2 | 113.9 | **113.5** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.15 | 0.15 | **0.15** |
| any.depth_mean_m | 0.15 | 0.15 | **0.15** |
| any.events_per_min | 0.17 | 0.17 | **0.17** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.10 | 0.10 | **0.10** |
| any.ticks_per_min | 0.13 | 0.13 | **0.13** |
| correction_vel_corrected_p50_mps | 0.39 | 0.35 | **0.37** |
| correction_vel_corrected_p99_mps | 13.32 | 12.01 | **12.67** |
| correction_vel_corrected_pct | 0.09 | 0.10 | **0.10** |
| correction_vel_max_mps | 15.55 | 12.53 | **14.04** |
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
| teammate.depth_max_m | 0.00 | 0.15 | **0.07** |
| teammate.depth_mean_m | 0.00 | 0.15 | **0.07** |
| teammate.events_per_min | 0.07 | 0.10 | **0.08** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.10 | **0.05** |
| teammate.ticks_per_min | 0.03 | 0.10 | **0.07** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 14.71 | 14.71 | **14.71** |
| depth.mean_cm | 14.70 | 14.70 | **14.70** |
| depth.onset_closing_speed_mean_mps | 3.23 | 3.23 | **3.23** |
| depth.onset_closing_speed_shallow_mean_mps | 3.23 | 3.23 | **3.23** |
| depth.restart_onset_episodes_per_10min | 1.00 | 1.00 | **1.00** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1.00 | 1.00 | **1.00** |
| depth.ticks_gt5cm_per_10min | 1.00 | 1.00 | **1.00** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 34.79 | 35.65 | **35.22** |
| dual_chaser_pct_of_loose | 18.91 | 19.84 | **19.37** |
| dual_chaser_ticks_per_min | 360.4 | 378.3 | **369.4** |
| engagers3_pct_of_carrier_ticks | 0.10 | 0.97 | **0.53** |
| engagers3_ticks_per_min | 0.87 | 8.19 | **4.53** |
| mark_steal_per_defender_min | 0.04 | 0.10 | **0.07** |
| max_simultaneous_chasers | 3.67 | 4 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 2 | 4.67 | **3.33** |
| headers_clear | 1 | 0 | **0.50** |
| headers_pass | 0.67 | 3.33 | **2** |
| headers_shot | 0.33 | 1.33 | **0.83** |
| jumps_gk | 5.33 | 4 | **4.67** |
| jumps_outfield | 9.67 | 11 | **10.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.44 | 15.75 | 31-46 |
| width_m | 16.59 | 16.03 | 35-48 |
| stretch_m | 9.47 | 8.26 | 7-16 |
| nearest_mate_mean_m | 10.65 | 9.64 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.19 | 4.29 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 legendary vs world_class (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty legendary --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `17798d80df1d6976` | |
| 5 | `36e5ca2de894ff78` | |
| 6 | `80b2baf123099172` | |

Match meta (mean over seeds): goals_total = 6, open_play_minutes = 10, open_play_pct_of_ticks = 93.36, shots_total = 19, ticks_simulated = 38564

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 0.67 | **0.67** |
| goals | 3.67 | 2.33 | **3** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 84.83 | 89.23 | **87.03** |
| possession_pct | 53.56 | 46.44 | **50** |
| shots | 9.67 | 9.33 | **9.50** |
| shots_on_target | 6 | 6 | **6** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 9.67 | 9.33 | **9.50** |
| goals_per_shot | 0.45 | 0.25 | **0.35** |
| mean_distance_m | 9.50 | 11.10 | **10.30** |
| outside_box_pct | 4.76 | 46.30 | **25.53** |
| penalties | 0 | 0 | **0** |
| per_10min | 9.67 | 9.33 | **9.50** |
| sot_pct | 67.20 | 64.44 | **65.82** |
| xg | 2.16 | 1.70 | **1.93** |
| xg_per_10min | 2.16 | 1.70 | **1.93** |
| xg_per_shot | 0.22 | 0.18 | **0.20** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 224.7 | 190.7 | **207.7** |
| clearances_per_10min | 2.33 | 4 | **3.17** |
| completion.ground_pct | 89.01 | 91.58 | **90.29** |
| completion.lofted_pct | 39.50 | 57.94 | **48.72** |
| completion.switch_pct | 66.67 | 50 | **58.33** |
| completion.through_pct | 82.02 | 86.72 | **84.37** |
| completion_pct | 84.94 | 88.52 | **86.73** |
| forward_share_pct | 50.54 | 49.00 | **49.77** |
| ground_share_pct | 60.32 | 56.48 | **58.40** |
| intercepted_pct | 11.32 | 9.04 | **10.18** |
| lofted_share_pct | 3.29 | 3.34 | **3.31** |
| mean_length_m | 12.19 | 12.34 | **12.26** |
| restart_passes_per_10min | 10 | 12 | **11** |
| switch_share_pct | 1.19 | 1.74 | **1.47** |
| through_share_pct | 36.39 | 40.17 | **38.28** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 14.67 | 21.33 | **18** |
| interceptions_per_10min | 17.33 | 25.33 | **21.33** |
| tackle_attempts_per_10min | 45.33 | 36.67 | **41** |
| tackle_success_pct | 73.51 | 64.25 | **68.88** |
| tackles_won_per_10min | 33 | 23.67 | **28.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.27 | 0.29 | **0.28** |
| closing_down_median_s | 0.06 | 0.04 | **0.05** |
| closing_down_unpressed_pct | 46.83 | 45.63 | **46.23** |
| pressure_share_pct | 31.27 | 32.61 | **31.94** |
| receptions_per_10min | 230 | 249.3 | **239.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 9.84 | 4.37 | **7.10** |
| goals_within_10s_per_10min | 1.33 | 0.67 | **1** |
| high_turnovers_won_per_10min | 15.67 | 14.33 | **15** |
| shot_pct_of_high_turnovers | 17.18 | 26.27 | **21.73** |
| shots_within_10s_per_10min | 3 | 4.33 | **3.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 0.33 | **0.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 0.67 | **0.67** |
| fouls.challenge_per_10min | 0.67 | 0.67 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 0.67 | **0.67** |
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
| carrier_episodes_per_10min | 22.67 | 22 | **22.33** |
| controlled_player_episodes_per_10min | 85.67 | 89 | **87.33** |
| episodes_per_10min | 140 | 140 | **140** |
| initiated_per_10min | 71.33 | 68.67 | **70** |
| off_ball_episodes_per_10min | 95.33 | 95.33 | **95.33** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 38.33 | 72.22 | **55.28** |
| catches | 1.67 | 2.33 | **2** |
| claims_non_save | 2 | 0 | **1** |
| dive.count | 7 | 7.67 | **7.33** |
| dive.down_max_ticks | 35 | 46.33 | **40.67** |
| dive.down_mean_ticks | 18.95 | 29.13 | **24.04** |
| dive.duration_max_ticks | 46 | 75.33 | **60.67** |
| dive.duration_mean_ticks | 26.10 | 38.79 | **32.44** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.67 | **0.33** |
| dive.in_goal_scored_pct | 28.57 | 40.16 | **34.37** |
| dive.live_ball_down.airborne_ticks_per_10min | 75.33 | 54 | **64.67** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 82.33 | 55.67 | **69** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 1 | **0.50** |
| dive.live_ball_down.scramble_ticks_per_10min | 25.33 | 1.33 | **13.33** |
| dive.live_ball_down_ticks | 107.7 | 58 | **82.83** |
| dive.live_ball_down_ticks_per_10min | 107.7 | 58 | **82.83** |
| dive.per_10min | 7 | 7.67 | **7.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 53.52 | 77.25 | **65.39** |
| excursion_mean_s | 0.56 | 0.27 | **0.42** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 3.67 | 2.33 | **3** |
| goals_conceded | 2.33 | 3.67 | **3** |
| goals_conceded_gk_gt3m_off_line | 1.67 | 3 | **2.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.45 | 2.08 | **1.76** |
| hands.hold_mean_s | 1.25 | 1.57 | **1.41** |
| hands.holds | 2.67 | 2.33 | **2.50** |
| line_dist_at_conceded_shot_mean_m | 3.83 | 4.34 | **4.08** |
| line_dist_max_m | 6.52 | 5.69 | **6.10** |
| line_dist_mean_m | 3.11 | 3.06 | **3.08** |
| parries | 2 | 1 | **1.50** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.18 | 0.09 | **0.13** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 1.33 | 1.33 | **1.33** |
| rush_per_10min | 1.33 | 1.33 | **1.33** |
| saves | 3.67 | 3.33 | **3.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.70 | 9.72 | **9.21** |
| attacking.anchor_dist_m.forward | 12.24 | 13.33 | **12.79** |
| attacking.anchor_dist_m.goalkeeper | 1.14 | 1.29 | **1.21** |
| attacking.anchor_dist_m.midfielder | 16.29 | 16.12 | **16.21** |
| attacking.anchor_dist_shape_m.defender | 5.55 | 6.95 | **6.25** |
| attacking.anchor_dist_shape_m.forward | 9.84 | 9.84 | **9.84** |
| attacking.anchor_dist_shape_m.midfielder | 11.41 | 10.93 | **11.17** |
| attacking.bbox_area_m2 | 312.5 | 333.0 | **322.7** |
| attacking.bbox_depth_m | 19.31 | 18.79 | **19.05** |
| attacking.bbox_width_m | 15.96 | 17.09 | **16.53** |
| attacking.length_m | 19.31 | 18.79 | **19.05** |
| attacking.nearest_mate_mean_m | 10.33 | 10.53 | **10.43** |
| attacking.nearest_mate_p10_m | 3.82 | 4.12 | **3.97** |
| attacking.pct_of_open_play | 50.72 | 49.28 | **50** |
| attacking.stretch_m | 9.26 | 9.38 | **9.32** |
| attacking.width_m | 15.96 | 17.09 | **16.53** |
| defending.anchor_dist_m.defender | 8.67 | 7.94 | **8.31** |
| defending.anchor_dist_m.forward | 14.53 | 14.87 | **14.70** |
| defending.anchor_dist_m.goalkeeper | 1.36 | 1.36 | **1.36** |
| defending.anchor_dist_m.midfielder | 15.18 | 15.50 | **15.34** |
| defending.anchor_dist_shape_m.defender | 8.24 | 8.15 | **8.19** |
| defending.anchor_dist_shape_m.forward | 9.37 | 9.68 | **9.52** |
| defending.anchor_dist_shape_m.midfielder | 9.97 | 10.97 | **10.47** |
| defending.bbox_area_m2 | 315.9 | 249.7 | **282.8** |
| defending.bbox_depth_m | 17.16 | 15.33 | **16.24** |
| defending.bbox_width_m | 16.85 | 15.60 | **16.22** |
| defending.length_m | 17.16 | 15.33 | **16.24** |
| defending.line_x_std_m | 5.21 | 4.47 | **4.84** |
| defending.line_x_variance_m2 | 41.40 | 30.63 | **36.02** |
| defending.nearest_mate_mean_m | 10.14 | 9.30 | **9.72** |
| defending.nearest_mate_p10_m | 3.62 | 3.58 | **3.60** |
| defending.pct_of_open_play | 49.28 | 50.72 | **50** |
| defending.pct_outfield_behind_ball | 66.94 | 64.76 | **65.85** |
| defending.stretch_m | 8.83 | 8.03 | **8.43** |
| defending.swarm2_pct | 2.54 | 2.69 | **2.61** |
| defending.swarm3_pct | 0.10 | 0.02 | **0.06** |
| defending.width_m | 16.85 | 15.60 | **16.22** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 46 | 47.67 | **46.83** |
| counterpress_pct | 63.76 | 53.10 | **58.43** |
| forward_recovery_speed_mps_0_5s | 6.45 | 6.23 | **6.34** |
| forward_sprint_share_0_5s | 58.56 | 53.71 | **56.14** |
| forward_sprint_share_0_5s_7mps | 47.69 | 41.96 | **44.82** |
| forwards_staying_high_mean | 0.84 | 0.92 | **0.88** |
| in_shape_at_turnover_pct | 48.17 | 49.15 | **48.66** |
| mid_recovery_speed_mps_0_5s | 6.48 | 6.28 | **6.38** |
| mid_sprint_share_0_5s | 58.46 | 55.26 | **56.86** |
| mid_sprint_share_0_5s_7mps | 49.27 | 45.52 | **47.39** |
| outfield_stamina_end_permille | 988.3 | 961.8 | **975.1** |
| pct_outfield_behind_ball_at_3s | 59.46 | 63.61 | **61.53** |
| pct_outfield_behind_ball_at_6s | 65.19 | 56.59 | **60.89** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 21.55 | 11.18 | **16.37** |
| time_to_shape_s | 0.64 | 0.57 | **0.61** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 31.87 | 28.65 | **30.26** |
| time_to_shape_static_s | 0.65 | 0.59 | **0.62** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.83 | 18.75 | **20.29** |
| cluster_pct | 5.01 | 4.29 | **4.65** |
| depth_m | 19.75 | 18.66 | **19.21** |
| forward_options_mean | 0.24 | 0.24 | **0.24** |
| nearest_option_dist_m | 12.41 | 12.59 | **12.50** |
| open_options_mean | 1.19 | 1.26 | **1.22** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 59.97 | 63.95 | **61.96** |
| passes_completed_tracked | 187.7 | 167.3 | **177.5** |
| release_pass_completed_pct | 63.49 | 69.31 | **66.40** |
| releases_per_10min | 41.33 | 32.67 | **37** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 9.33 | 3 | **6.17** |
| ticks_with_le1_option_pct | 60.93 | 58.36 | **59.64** |
| width_m | 15.55 | 16.67 | **16.11** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.77 | 14.17 | **13.97** |
| accel_gt10_pct | 53.45 | 54.45 | **53.95** |
| accel_mean_mps2 | 13.66 | 14.01 | **13.83** |
| class_time_pct.0 | 12.93 | 12.60 | **12.76** |
| class_time_pct.1 | 8.66 | 9.24 | **8.95** |
| class_time_pct.2 | 59.76 | 59.35 | **59.56** |
| class_time_pct.3 | 18.65 | 18.81 | **18.73** |
| dspeed_max_mps_per_tick | 6.06 | 7.06 | **6.56** |
| heading_change_p95_deg_per_tick_gt3mps | 4.81 | 4.83 | **4.82** |
| heading_change_pct.0_10 | 97.91 | 97.80 | **97.86** |
| heading_change_pct.10_45 | 2.07 | 2.19 | **2.13** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0 | **0.00** |
| heading_sign_flips_per_player_min | 16.34 | 16.46 | **16.40** |
| lateral_accel_mean_mps2 | 9.69 | 9.87 | **9.78** |
| reversals_per_player_min | 0.01 | 0 | **0.01** |
| side_flips_by_class.0_per_player_min | 118.2 | 112.2 | **115.2** |
| side_flips_by_class.0_share_pct | 40.85 | 37.88 | **39.36** |
| side_flips_by_class.1_per_player_min | 37.63 | 39.08 | **38.36** |
| side_flips_by_class.1_share_pct | 8.72 | 9.63 | **9.18** |
| side_flips_by_class.2_per_player_min | 25.29 | 26.20 | **25.75** |
| side_flips_by_class.2_share_pct | 40.48 | 41.67 | **41.07** |
| side_flips_by_class.3_per_player_min | 19.86 | 21.59 | **20.72** |
| side_flips_by_class.3_share_pct | 9.94 | 10.83 | **10.38** |
| side_flips_cause.desired_per_player_min | 16.72 | 16.21 | **16.46** |
| side_flips_cause.filter_per_player_min | 16.41 | 16.94 | **16.68** |
| side_flips_cause.limiter_per_player_min | 1.41 | 1.59 | **1.50** |
| side_flips_cause.sampler_per_player_min | 2.78 | 2.59 | **2.68** |
| side_flips_per_player_min | 37.32 | 37.34 | **37.33** |
| side_flips_schmitt_per_player_min | 48.71 | 48.16 | **48.43** |
| side_flips_speed_ge3_per_player_min | 47.71 | 46.94 | **47.32** |
| side_flips_speed_lt3_per_player_min | 15.69 | 16.04 | **15.87** |
| speed_oscillation_pct | 5.12 | 5.15 | **5.13** |
| turn_rate_mean_deg_per_s | 119.9 | 122.3 | **121.1** |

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
| correction_vel_corrected_p50_mps | 0.39 | 0.39 | **0.39** |
| correction_vel_corrected_p99_mps | 11.90 | 12.64 | **12.27** |
| correction_vel_corrected_pct | 0.12 | 0.12 | **0.12** |
| correction_vel_max_mps | 13.14 | 12.83 | **12.98** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.08 | 0.07 | **0.07** |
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
| cruise_over72_pct | 35.36 | 35.08 | **35.22** |
| dual_chaser_pct_of_loose | 19.98 | 18.64 | **19.31** |
| dual_chaser_ticks_per_min | 418.5 | 390.3 | **404.4** |
| engagers3_pct_of_carrier_ticks | 0.95 | 0.73 | **0.84** |
| engagers3_ticks_per_min | 6.63 | 5.70 | **6.17** |
| mark_steal_per_defender_min | 0.09 | 0.22 | **0.15** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 3.33 | 5.67 | **4.50** |
| headers_clear | 1 | 1.67 | **1.33** |
| headers_pass | 1 | 2.33 | **1.67** |
| headers_shot | 1.33 | 1.67 | **1.50** |
| jumps_gk | 4 | 4 | **4** |
| jumps_outfield | 7.67 | 9.33 | **8.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.05 | 16.24 | 31-46 |
| width_m | 16.53 | 16.22 | 35-48 |
| stretch_m | 9.32 | 8.43 | 7-16 |
| nearest_mate_mean_m | 10.43 | 9.72 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.97 | 3.60 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 world_class vs legendary (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty world_class --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `e4d95df71999f769` | |
| 5 | `4bc3d2838aad5bd5` | |
| 6 | `64097759d4dc58f9` | |

Match meta (mean over seeds): goals_total = 6.33, open_play_minutes = 10, open_play_pct_of_ticks = 92.56, shots_total = 24, ticks_simulated = 38902.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 1 | **0.83** |
| goals | 2 | 4.33 | **3.17** |
| offsides | 1.33 | 0.33 | **0.83** |
| passes_completed_pct | 87.45 | 86.00 | **86.72** |
| possession_pct | 47.85 | 52.15 | **50** |
| shots | 9.67 | 14.33 | **12** |
| shots_on_target | 6.33 | 9 | **7.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 9.67 | 14.33 | **12** |
| goals_per_shot | 0.21 | 0.31 | **0.26** |
| mean_distance_m | 10.73 | 9.35 | **10.04** |
| outside_box_pct | 17.30 | 9.23 | **13.26** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 9.67 | 14.33 | **12** |
| sot_pct | 66.54 | 62.39 | **64.47** |
| xg | 1.80 | 3.52 | **2.66** |
| xg_per_10min | 1.80 | 3.52 | **2.66** |
| xg_per_shot | 0.19 | 0.25 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 193.7 | 232 | **212.8** |
| clearances_per_10min | 3.67 | 2.67 | **3.17** |
| completion.ground_pct | 92.75 | 93.13 | **92.94** |
| completion.lofted_pct | 52.78 | 25.40 | **39.09** |
| completion.switch_pct | 60.71 | 55.56 | **58.13** |
| completion.through_pct | 82.58 | 79.84 | **81.21** |
| completion_pct | 87.53 | 86.36 | **86.95** |
| forward_share_pct | 54.21 | 48.23 | **51.22** |
| ground_share_pct | 56.81 | 61.87 | **59.34** |
| intercepted_pct | 8.60 | 9.69 | **9.15** |
| lofted_share_pct | 2.48 | 3.58 | **3.03** |
| mean_length_m | 12.36 | 12.13 | **12.24** |
| restart_passes_per_10min | 16.67 | 11.33 | **14** |
| switch_share_pct | 1.62 | 1.25 | **1.43** |
| through_share_pct | 40.71 | 34.55 | **37.63** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 22 | 15 | **18.50** |
| interceptions_per_10min | 22.33 | 17 | **19.67** |
| tackle_attempts_per_10min | 33 | 45.33 | **39.17** |
| tackle_success_pct | 55.12 | 67.74 | **61.43** |
| tackles_won_per_10min | 18 | 30.67 | **24.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.36 | **0.34** |
| closing_down_median_s | 0.04 | 0.11 | **0.08** |
| closing_down_unpressed_pct | 51.76 | 46.52 | **49.14** |
| pressure_share_pct | 31.21 | 30.26 | **30.74** |
| receptions_per_10min | 257 | 225.7 | **241.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 5.56 | 16.24 | **10.90** |
| goals_within_10s_per_10min | 0.67 | 1.67 | **1.17** |
| high_turnovers_won_per_10min | 11.67 | 10.67 | **11.17** |
| shot_pct_of_high_turnovers | 23.33 | 43.93 | **33.63** |
| shots_within_10s_per_10min | 3 | 5 | **4** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 0 | **0.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 1 | **0.83** |
| fouls.challenge_per_10min | 0.33 | 0.67 | **0.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.33 | **0.17** |
| fouls.impeding_per_10min | 0.33 | 0 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 1 | **0.83** |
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
| carrier_episodes_per_10min | 22.33 | 28 | **25.17** |
| controlled_player_episodes_per_10min | 89.67 | 85.67 | **87.67** |
| episodes_per_10min | 144 | 144 | **144** |
| initiated_per_10min | 65.67 | 78.33 | **72** |
| off_ball_episodes_per_10min | 93.67 | 93.67 | **93.67** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 40.48 | 53.33 | **46.90** |
| catches | 2 | 2.67 | **2.33** |
| claims_non_save | 0.33 | 1 | **0.67** |
| dive.count | 9.33 | 7.67 | **8.50** |
| dive.down_max_ticks | 47.67 | 44.33 | **46** |
| dive.down_mean_ticks | 18.27 | 21.05 | **19.66** |
| dive.duration_max_ticks | 71 | 64 | **67.50** |
| dive.duration_mean_ticks | 29.30 | 28.14 | **28.72** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.67 | 0.33 | **0.50** |
| dive.in_goal_scored_pct | 18.61 | 20.83 | **19.72** |
| dive.live_ball_down.airborne_ticks_per_10min | 93.33 | 56.33 | **74.83** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 97.33 | 62.33 | **79.83** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 12.67 | 8.33 | **10.50** |
| dive.live_ball_down_ticks | 110 | 70.67 | **90.33** |
| dive.live_ball_down_ticks_per_10min | 110 | 70.67 | **90.33** |
| dive.per_10min | 9.33 | 7.67 | **8.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 57.74 | 59.09 | **58.42** |
| excursion_mean_s | 0.29 | 0.12 | **0.21** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 2.33 | 3.67 | **3** |
| goals_conceded | 4.33 | 2 | **3.17** |
| goals_conceded_gk_gt3m_off_line | 3.33 | 1.67 | **2.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.48 | 2.12 | **1.80** |
| hands.hold_mean_s | 1.45 | 1.74 | **1.59** |
| hands.holds | 2.33 | 2.67 | **2.50** |
| line_dist_at_conceded_shot_mean_m | 3.64 | 3.88 | **3.76** |
| line_dist_max_m | 5.62 | 5.63 | **5.62** |
| line_dist_mean_m | 3.08 | 3.12 | **3.10** |
| parries | 3.33 | 2 | **2.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.09 | 0.05 | **0.07** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 1.67 | 1.67 | **1.67** |
| rush_per_10min | 1.67 | 1.67 | **1.67** |
| saves | 5.33 | 5 | **5.17** |
| tips_over | 0 | 0.33 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.36 | 8.97 | **9.17** |
| attacking.anchor_dist_m.forward | 12.35 | 12.73 | **12.54** |
| attacking.anchor_dist_m.goalkeeper | 1.14 | 1.15 | **1.15** |
| attacking.anchor_dist_m.midfielder | 15.51 | 16.71 | **16.11** |
| attacking.anchor_dist_shape_m.defender | 6.30 | 5.93 | **6.12** |
| attacking.anchor_dist_shape_m.forward | 10.02 | 9.69 | **9.86** |
| attacking.anchor_dist_shape_m.midfielder | 10.46 | 11.53 | **10.99** |
| attacking.bbox_area_m2 | 298.3 | 331.6 | **315.0** |
| attacking.bbox_depth_m | 18.57 | 19.16 | **18.86** |
| attacking.bbox_width_m | 15.79 | 16.64 | **16.22** |
| attacking.length_m | 18.57 | 19.16 | **18.86** |
| attacking.nearest_mate_mean_m | 10.10 | 10.49 | **10.29** |
| attacking.nearest_mate_p10_m | 3.80 | 3.72 | **3.76** |
| attacking.pct_of_open_play | 46.88 | 53.12 | **50** |
| attacking.stretch_m | 9.01 | 9.35 | **9.18** |
| attacking.width_m | 15.79 | 16.64 | **16.22** |
| defending.anchor_dist_m.defender | 8.29 | 8.23 | **8.26** |
| defending.anchor_dist_m.forward | 14.84 | 14.89 | **14.87** |
| defending.anchor_dist_m.goalkeeper | 1.39 | 1.37 | **1.38** |
| defending.anchor_dist_m.midfielder | 15.41 | 14.61 | **15.01** |
| defending.anchor_dist_shape_m.defender | 7.99 | 8.15 | **8.07** |
| defending.anchor_dist_shape_m.forward | 9.63 | 9.87 | **9.75** |
| defending.anchor_dist_shape_m.midfielder | 10.54 | 10.13 | **10.33** |
| defending.bbox_area_m2 | 259.2 | 263.4 | **261.3** |
| defending.bbox_depth_m | 15.62 | 15.98 | **15.80** |
| defending.bbox_width_m | 15.90 | 15.75 | **15.82** |
| defending.length_m | 15.62 | 15.98 | **15.80** |
| defending.line_x_std_m | 4.26 | 4.63 | **4.44** |
| defending.line_x_variance_m2 | 28.27 | 32.75 | **30.51** |
| defending.nearest_mate_mean_m | 9.50 | 9.41 | **9.45** |
| defending.nearest_mate_p10_m | 3.77 | 3.41 | **3.59** |
| defending.pct_of_open_play | 53.12 | 46.88 | **50** |
| defending.pct_outfield_behind_ball | 65.66 | 63.98 | **64.82** |
| defending.stretch_m | 8.16 | 8.27 | **8.21** |
| defending.swarm2_pct | 2.04 | 3.16 | **2.60** |
| defending.swarm3_pct | 0.02 | 0.09 | **0.05** |
| defending.width_m | 15.90 | 15.75 | **15.82** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 43.67 | 37.67 | **40.67** |
| counterpress_pct | 38.95 | 59.42 | **49.18** |
| forward_recovery_speed_mps_0_5s | 6.29 | 6.57 | **6.43** |
| forward_sprint_share_0_5s | 55.53 | 59.50 | **57.51** |
| forward_sprint_share_0_5s_7mps | 43.85 | 48.70 | **46.28** |
| forwards_staying_high_mean | 0.85 | 0.83 | **0.84** |
| in_shape_at_turnover_pct | 46.39 | 45.38 | **45.89** |
| mid_recovery_speed_mps_0_5s | 6.31 | 6.68 | **6.49** |
| mid_sprint_share_0_5s | 55.00 | 61.46 | **58.23** |
| mid_sprint_share_0_5s_7mps | 46.07 | 52.46 | **49.26** |
| outfield_stamina_end_permille | 967.2 | 956.9 | **962.1** |
| pct_outfield_behind_ball_at_3s | 64.66 | 56.74 | **60.70** |
| pct_outfield_behind_ball_at_6s | 62.50 | 63.89 | **63.19** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 12.82 | 15.76 | **14.29** |
| time_to_shape_s | 0.78 | 1.05 | **0.91** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 26.70 | 37.07 | **31.88** |
| time_to_shape_static_s | 0.91 | 1.01 | **0.96** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.94 | 22.60 | **21.77** |
| cluster_pct | 6.38 | 5.03 | **5.71** |
| depth_m | 18.61 | 19.42 | **19.01** |
| forward_options_mean | 0.25 | 0.22 | **0.24** |
| nearest_option_dist_m | 12.55 | 12.59 | **12.57** |
| open_options_mean | 1.22 | 1.25 | **1.24** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 63.08 | 68.32 | **65.70** |
| passes_completed_tracked | 168 | 197.3 | **182.7** |
| release_pass_completed_pct | 57.66 | 58.51 | **58.08** |
| releases_per_10min | 34.33 | 35 | **34.67** |
| run_abandon_per_10min | 0 | 0.67 | **0.33** |
| runs_in_behind_per_10min | 6 | 5 | **5.50** |
| ticks_with_le1_option_pct | 59.22 | 57.44 | **58.33** |
| width_m | 15.67 | 16.75 | **16.21** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 14.07 | 14.15 | **14.11** |
| accel_gt10_pct | 54.48 | 54.52 | **54.50** |
| accel_mean_mps2 | 13.93 | 14.07 | **14.00** |
| class_time_pct.0 | 12.26 | 13.14 | **12.70** |
| class_time_pct.1 | 9.53 | 9.27 | **9.40** |
| class_time_pct.2 | 59.56 | 59.18 | **59.37** |
| class_time_pct.3 | 18.65 | 18.40 | **18.53** |
| dspeed_max_mps_per_tick | 7.20 | 6.54 | **6.87** |
| heading_change_p95_deg_per_tick_gt3mps | 4.79 | 4.79 | **4.79** |
| heading_change_pct.0_10 | 97.81 | 97.90 | **97.85** |
| heading_change_pct.10_45 | 2.18 | 2.09 | **2.14** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 16.49 | 16.52 | **16.50** |
| lateral_accel_mean_mps2 | 9.52 | 9.69 | **9.61** |
| reversals_per_player_min | 0.03 | 0.02 | **0.03** |
| side_flips_by_class.0_per_player_min | 116.4 | 111.4 | **113.9** |
| side_flips_by_class.0_share_pct | 37.89 | 38.79 | **38.34** |
| side_flips_by_class.1_per_player_min | 35.29 | 40.04 | **37.66** |
| side_flips_by_class.1_share_pct | 9.03 | 9.84 | **9.43** |
| side_flips_by_class.2_per_player_min | 26.38 | 25.82 | **26.10** |
| side_flips_by_class.2_share_pct | 41.79 | 40.49 | **41.14** |
| side_flips_by_class.3_per_player_min | 22.78 | 22.30 | **22.54** |
| side_flips_by_class.3_share_pct | 11.29 | 10.88 | **11.09** |
| side_flips_cause.desired_per_player_min | 16.16 | 16.58 | **16.37** |
| side_flips_cause.filter_per_player_min | 17.37 | 17.21 | **17.29** |
| side_flips_cause.limiter_per_player_min | 1.50 | 1.53 | **1.52** |
| side_flips_cause.sampler_per_player_min | 2.60 | 2.41 | **2.50** |
| side_flips_per_player_min | 37.63 | 37.74 | **37.68** |
| side_flips_schmitt_per_player_min | 48.91 | 49.39 | **49.15** |
| side_flips_speed_ge3_per_player_min | 46.47 | 47.27 | **46.87** |
| side_flips_speed_lt3_per_player_min | 17.00 | 15.64 | **16.32** |
| speed_oscillation_pct | 5.20 | 5.24 | **5.22** |
| turn_rate_mean_deg_per_s | 120.2 | 118.2 | **119.2** |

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
| correction_vel_corrected_p50_mps | 0.42 | 0.41 | **0.41** |
| correction_vel_corrected_p99_mps | 13.06 | 12.88 | **12.97** |
| correction_vel_corrected_pct | 0.13 | 0.12 | **0.12** |
| correction_vel_max_mps | 15.86 | 13.45 | **14.66** |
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
| cruise_over72_pct | 36.09 | 37.07 | **36.58** |
| dual_chaser_pct_of_loose | 21.29 | 21.72 | **21.50** |
| dual_chaser_ticks_per_min | 420.9 | 429.1 | **425.0** |
| engagers3_pct_of_carrier_ticks | 0.61 | 0.78 | **0.70** |
| engagers3_ticks_per_min | 5.17 | 6.20 | **5.68** |
| mark_steal_per_defender_min | 0.07 | 0.08 | **0.07** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 3.33 | 3.67 | **3.50** |
| headers_clear | 0.67 | 0.67 | **0.67** |
| headers_pass | 1.33 | 1.33 | **1.33** |
| headers_shot | 1.33 | 1.67 | **1.50** |
| jumps_gk | 6.67 | 3 | **4.83** |
| jumps_outfield | 7.33 | 9.67 | **8.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 18.86 | 15.80 | 31-46 |
| width_m | 16.22 | 15.82 | 35-48 |
| stretch_m | 9.18 | 8.21 | 7-16 |
| nearest_mate_mean_m | 10.29 | 9.45 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.76 | 3.59 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 legendary vs amateur (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty legendary --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `b7ed0fd871bf015a` | |
| 5 | `83ac5dd9b6d96480` | |
| 6 | `b7075489babf6282` | |

Match meta (mean over seeds): goals_total = 10.67, open_play_minutes = 10.00, open_play_pct_of_ticks = 88.98, shots_total = 33.33, ticks_simulated = 40477.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 2.33 | **1.67** |
| goals | 10.33 | 0.33 | **5.33** |
| offsides | 1 | 0 | **0.50** |
| passes_completed_pct | 86.95 | 88.74 | **87.84** |
| possession_pct | 56.70 | 43.30 | **50** |
| shots | 26.33 | 7 | **16.67** |
| shots_on_target | 17 | 2.33 | **9.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 26.33 | 7 | **16.67** |
| goals_per_shot | 0.39 | 0.04 | **0.22** |
| mean_distance_m | 9.09 | 13.69 | **11.39** |
| outside_box_pct | 13.99 | 76.67 | **45.33** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 26.32 | 7.00 | **16.66** |
| sot_pct | 64.71 | 31.67 | **48.19** |
| xg | 6.76 | 0.95 | **3.85** |
| xg_per_10min | 6.75 | 0.95 | **3.85** |
| xg_per_shot | 0.26 | 0.14 | **0.20** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 221.3 | 129.6 | **175.4** |
| clearances_per_10min | 5.33 | 2.33 | **3.83** |
| completion.ground_pct | 92.20 | 86.00 | **89.10** |
| completion.lofted_pct | 55.18 | 38.33 | **46.76** |
| completion.switch_pct | 74.60 | 0 | **37.30** |
| completion.through_pct | 80.12 | 84.85 | **82.49** |
| completion_pct | 86.67 | 84.21 | **85.44** |
| forward_share_pct | 47.93 | 59.77 | **53.85** |
| ground_share_pct | 64.07 | 74.40 | **69.24** |
| intercepted_pct | 8.29 | 14.15 | **11.22** |
| lofted_share_pct | 4.70 | 2.85 | **3.78** |
| mean_length_m | 12.28 | 11.72 | **12.00** |
| restart_passes_per_10min | 11.33 | 23.99 | **17.66** |
| switch_share_pct | 2.06 | 0.28 | **1.17** |
| through_share_pct | 31.23 | 22.74 | **26.98** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 15.00 | 15.33 | **15.16** |
| interceptions_per_10min | 18.33 | 17.99 | **18.16** |
| tackle_attempts_per_10min | 43.65 | 5.67 | **24.66** |
| tackle_success_pct | 71.70 | 87.50 | **79.60** |
| tackles_won_per_10min | 31.32 | 4.67 | **17.99** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.37 | 0.35 | **0.36** |
| closing_down_median_s | 0.17 | 0.04 | **0.11** |
| closing_down_unpressed_pct | 41.86 | 52.33 | **47.10** |
| pressure_share_pct | 36.20 | 35.20 | **35.70** |
| receptions_per_10min | 154.3 | 246.9 | **200.6** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 25.99 | 0 | **12.99** |
| goals_within_10s_per_10min | 5.00 | 0 | **2.50** |
| high_turnovers_won_per_10min | 19.66 | 3.00 | **11.33** |
| shot_pct_of_high_turnovers | 53.01 | 0 | **26.51** |
| shots_within_10s_per_10min | 11.33 | 0 | **5.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 0.67 | **0.83** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 2.33 | **1.67** |
| fouls.challenge_per_10min | 0.33 | 1.00 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.impeding_per_10min | 0.33 | 1.00 | **0.67** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.00 | 2.33 | **1.67** |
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
| carrier_episodes_per_10min | 20.66 | 19.33 | **19.99** |
| controlled_player_episodes_per_10min | 86.30 | 80.64 | **83.47** |
| episodes_per_10min | 128.6 | 128.6 | **128.6** |
| initiated_per_10min | 74.31 | 54.31 | **64.31** |
| off_ball_episodes_per_10min | 88.63 | 88.63 | **88.63** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 27.78 | 40.74 | **34.26** |
| catches | 0.67 | 3.67 | **2.17** |
| claims_non_save | 0.67 | 2.67 | **1.67** |
| dive.count | 5 | 14.67 | **9.83** |
| dive.down_max_ticks | 32.33 | 57.33 | **44.83** |
| dive.down_mean_ticks | 15.41 | 26.43 | **20.92** |
| dive.duration_max_ticks | 50.33 | 89 | **69.67** |
| dive.duration_mean_ticks | 30.40 | 35.57 | **32.98** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 1 | **0.50** |
| dive.in_goal_scored_pct | 0 | 20 | **10** |
| dive.live_ball_down.airborne_ticks_per_10min | 58.31 | 141.6 | **99.96** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 75.97 | 154.9 | **115.5** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 23.33 | 16.33 | **19.83** |
| dive.live_ball_down_ticks | 99.33 | 171.3 | **135.3** |
| dive.live_ball_down_ticks_per_10min | 99.30 | 171.3 | **135.3** |
| dive.per_10min | 5.00 | 14.66 | **9.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 55.27 | 72.94 | **64.10** |
| excursion_mean_s | 0.32 | 0.17 | **0.24** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 1.33 | 6.33 | **3.83** |
| goals_conceded | 0.33 | 10.33 | **5.33** |
| goals_conceded_gk_gt3m_off_line | 0 | 6 | **3** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.05 | 2.58 | **1.81** |
| hands.hold_mean_s | 1.20 | 1.51 | **1.36** |
| hands.holds | 1 | 4.33 | **2.67** |
| line_dist_at_conceded_shot_mean_m | 0.83 | 3.21 | **2.02** |
| line_dist_max_m | 5.82 | 5.46 | **5.64** |
| line_dist_mean_m | 3.12 | 3.02 | **3.07** |
| parries | 1.33 | 5 | **3.17** |
| parry_central_rest_pct | 0 | 11.11 | **5.56** |
| pct_outside_6yd | 0.05 | 0.03 | **0.04** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.67 | **0.33** |
| rush_count | 0.67 | 0.33 | **0.50** |
| rush_per_10min | 0.67 | 0.33 | **0.50** |
| saves | 2.67 | 9 | **5.83** |
| tips_over | 0.67 | 0.33 | **0.50** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.56 | 9.03 | **9.30** |
| attacking.anchor_dist_m.forward | 12.03 | 13.66 | **12.85** |
| attacking.anchor_dist_m.goalkeeper | 1.10 | 1.21 | **1.16** |
| attacking.anchor_dist_m.midfielder | 16.02 | 14.34 | **15.18** |
| attacking.anchor_dist_shape_m.defender | 5.36 | 6.17 | **5.77** |
| attacking.anchor_dist_shape_m.forward | 9.36 | 9.47 | **9.41** |
| attacking.anchor_dist_shape_m.midfielder | 9.60 | 9.14 | **9.37** |
| attacking.bbox_area_m2 | 373.1 | 297.9 | **335.5** |
| attacking.bbox_depth_m | 20.91 | 18.39 | **19.65** |
| attacking.bbox_width_m | 17.62 | 15.93 | **16.78** |
| attacking.length_m | 20.91 | 18.39 | **19.65** |
| attacking.nearest_mate_mean_m | 11.30 | 10.08 | **10.69** |
| attacking.nearest_mate_p10_m | 4.31 | 4.06 | **4.18** |
| attacking.pct_of_open_play | 55.36 | 44.64 | **50** |
| attacking.stretch_m | 10.11 | 9.03 | **9.57** |
| attacking.width_m | 17.62 | 15.93 | **16.78** |
| defending.anchor_dist_m.defender | 8.65 | 8.60 | **8.62** |
| defending.anchor_dist_m.forward | 13.83 | 16.02 | **14.92** |
| defending.anchor_dist_m.goalkeeper | 1.27 | 1.46 | **1.36** |
| defending.anchor_dist_m.midfielder | 12.80 | 14.17 | **13.48** |
| defending.anchor_dist_shape_m.defender | 7.65 | 8.25 | **7.95** |
| defending.anchor_dist_shape_m.forward | 9.11 | 8.99 | **9.05** |
| defending.anchor_dist_shape_m.midfielder | 7.23 | 8.13 | **7.68** |
| defending.bbox_area_m2 | 331.6 | 245.6 | **288.6** |
| defending.bbox_depth_m | 17.69 | 14.99 | **16.34** |
| defending.bbox_width_m | 17.70 | 16.19 | **16.95** |
| defending.length_m | 17.69 | 14.99 | **16.34** |
| defending.line_x_std_m | 5.35 | 3.74 | **4.55** |
| defending.line_x_variance_m2 | 41.60 | 21.73 | **31.67** |
| defending.nearest_mate_mean_m | 10.57 | 9.46 | **10.02** |
| defending.nearest_mate_p10_m | 3.82 | 4.61 | **4.22** |
| defending.pct_of_open_play | 44.64 | 55.36 | **50** |
| defending.pct_outfield_behind_ball | 66.77 | 62.22 | **64.50** |
| defending.stretch_m | 9.21 | 8.04 | **8.62** |
| defending.swarm2_pct | 2.83 | 0.46 | **1.64** |
| defending.swarm3_pct | 0.05 | 0 | **0.02** |
| defending.width_m | 17.70 | 16.19 | **16.95** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 21.33 | 42.32 | **31.82** |
| counterpress_pct | 51.21 | 26.92 | **39.07** |
| forward_recovery_speed_mps_0_5s | 6.66 | 5.85 | **6.25** |
| forward_sprint_share_0_5s | 61.20 | 47.24 | **54.22** |
| forward_sprint_share_0_5s_7mps | 51.27 | 37.05 | **44.16** |
| forwards_staying_high_mean | 0.80 | 0.93 | **0.87** |
| in_shape_at_turnover_pct | 52.15 | 35.80 | **43.98** |
| mid_recovery_speed_mps_0_5s | 6.64 | 6.17 | **6.40** |
| mid_sprint_share_0_5s | 61.87 | 53.04 | **57.45** |
| mid_sprint_share_0_5s_7mps | 54.35 | 43.06 | **48.71** |
| outfield_stamina_end_permille | 943.9 | 982.4 | **963.2** |
| pct_outfield_behind_ball_at_3s | 64.87 | 63.19 | **64.03** |
| pct_outfield_behind_ball_at_6s | 66.19 | 65.12 | **65.66** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 12.58 | 10.11 | **11.34** |
| time_to_shape_s | 1.07 | 1.01 | **1.04** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 23.18 | 38.40 | **30.79** |
| time_to_shape_static_s | 1.10 | 0.81 | **0.95** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 24.88 | 17.98 | **21.43** |
| cluster_pct | 2.95 | 3.45 | **3.20** |
| depth_m | 20.83 | 18.62 | **19.73** |
| forward_options_mean | 0.21 | 0.18 | **0.20** |
| nearest_option_dist_m | 12.79 | 12.48 | **12.63** |
| open_options_mean | 1.20 | 1.10 | **1.15** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 65.16 | 63.77 | **64.47** |
| passes_completed_tracked | 190 | 105.3 | **147.7** |
| release_pass_completed_pct | 62.89 | 88.89 | **75.89** |
| releases_per_10min | 37.32 | 4.66 | **20.99** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 7.00 | 3.67 | **5.33** |
| ticks_with_le1_option_pct | 58.16 | 63.90 | **61.03** |
| width_m | 17.74 | 15.72 | **16.73** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.01 | 13.70 | **13.35** |
| accel_gt10_pct | 50.12 | 52.52 | **51.32** |
| accel_mean_mps2 | 12.98 | 13.56 | **13.27** |
| class_time_pct.0 | 13.46 | 11.43 | **12.45** |
| class_time_pct.1 | 7.80 | 9.05 | **8.42** |
| class_time_pct.2 | 60.13 | 58.50 | **59.32** |
| class_time_pct.3 | 18.61 | 21.02 | **19.81** |
| dspeed_max_mps_per_tick | 6.23 | 6.49 | **6.36** |
| heading_change_p95_deg_per_tick_gt3mps | 4.71 | 4.70 | **4.70** |
| heading_change_pct.0_10 | 98.05 | 97.86 | **97.95** |
| heading_change_pct.10_45 | 1.93 | 2.13 | **2.03** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 14.06 | 12.30 | **13.18** |
| lateral_accel_mean_mps2 | 9.06 | 8.76 | **8.91** |
| reversals_per_player_min | 0.03 | 0.01 | **0.02** |
| side_flips_by_class.0_per_player_min | 111.9 | 86.65 | **99.29** |
| side_flips_by_class.0_share_pct | 44.11 | 33.26 | **38.68** |
| side_flips_by_class.1_per_player_min | 32.27 | 34.03 | **33.15** |
| side_flips_by_class.1_share_pct | 7.34 | 10.36 | **8.85** |
| side_flips_by_class.2_per_player_min | 21.97 | 21.97 | **21.97** |
| side_flips_by_class.2_share_pct | 38.73 | 43.24 | **40.99** |
| side_flips_by_class.3_per_player_min | 18.04 | 18.55 | **18.30** |
| side_flips_by_class.3_share_pct | 9.82 | 13.14 | **11.48** |
| side_flips_cause.desired_per_player_min | 15.48 | 11.53 | **13.51** |
| side_flips_cause.filter_per_player_min | 15.06 | 14.90 | **14.98** |
| side_flips_cause.limiter_per_player_min | 1.57 | 1.43 | **1.50** |
| side_flips_cause.sampler_per_player_min | 2.09 | 1.87 | **1.98** |
| side_flips_per_player_min | 34.20 | 29.73 | **31.96** |
| side_flips_schmitt_per_player_min | 43.90 | 43.73 | **43.82** |
| side_flips_speed_ge3_per_player_min | 44.69 | 36.20 | **40.45** |
| side_flips_speed_lt3_per_player_min | 11.96 | 15.39 | **13.68** |
| speed_oscillation_pct | 4.88 | 5.16 | **5.02** |
| turn_rate_mean_deg_per_s | 111.8 | 114.3 | **113.0** |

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
| correction_vel_corrected_p50_mps | 0.39 | 0.40 | **0.40** |
| correction_vel_corrected_p99_mps | 10.18 | 12.83 | **11.50** |
| correction_vel_corrected_pct | 0.11 | 0.12 | **0.11** |
| correction_vel_max_mps | 12.08 | 13.58 | **12.83** |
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
| cruise_over72_pct | 36.91 | 33.59 | **35.25** |
| dual_chaser_pct_of_loose | 16.95 | 17.65 | **17.30** |
| dual_chaser_ticks_per_min | 340.6 | 354.3 | **347.5** |
| engagers3_pct_of_carrier_ticks | 0.57 | 0.07 | **0.32** |
| engagers3_ticks_per_min | 3.90 | 0.67 | **2.28** |
| mark_steal_per_defender_min | 0.05 | 0.16 | **0.11** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 6.33 | 3.33 | **4.83** |
| headers_clear | 0 | 1.33 | **0.67** |
| headers_pass | 2.33 | 1.67 | **2** |
| headers_shot | 4 | 0.33 | **2.17** |
| jumps_gk | 5 | 8 | **6.50** |
| jumps_outfield | 10.67 | 9.33 | **10** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.65 | 16.34 | 31-46 |
| width_m | 16.78 | 16.95 | 35-48 |
| stretch_m | 9.57 | 8.62 | 7-16 |
| nearest_mate_mean_m | 10.69 | 10.02 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.18 | 4.22 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 amateur vs legendary (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty amateur --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `1f28884fb01c073b` | |
| 5 | `6d402e8cf44e8b7d` | |
| 6 | `d62150ac218fbbed` | |

Match meta (mean over seeds): goals_total = 9.67, open_play_minutes = 10.00, open_play_pct_of_ticks = 90.29, shots_total = 29, ticks_simulated = 39882.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 1.33 | **0.83** |
| goals | 0.33 | 9.33 | **4.83** |
| offsides | 0 | 1 | **0.50** |
| passes_completed_pct | 89.48 | 86.75 | **88.12** |
| possession_pct | 45.40 | 54.60 | **50** |
| shots | 10 | 19 | **14.50** |
| shots_on_target | 4.33 | 11 | **7.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 10 | 19 | **14.50** |
| goals_per_shot | 0.03 | 0.52 | **0.28** |
| mean_distance_m | 13.44 | 9.62 | **11.53** |
| outside_box_pct | 63.89 | 17.08 | **40.49** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 10.00 | 19.00 | **14.50** |
| sot_pct | 44.44 | 61.25 | **52.85** |
| xg | 1.60 | 4.28 | **2.94** |
| xg_per_10min | 1.60 | 4.28 | **2.94** |
| xg_per_shot | 0.15 | 0.23 | **0.19** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 130.0 | 211.3 | **170.6** |
| clearances_per_10min | 1.67 | 2.67 | **2.17** |
| completion.ground_pct | 87.25 | 92.67 | **89.96** |
| completion.lofted_pct | 16.67 | 47.56 | **32.11** |
| completion.switch_pct | 0 | 77.78 | **38.89** |
| completion.through_pct | 88.80 | 82.06 | **85.43** |
| completion_pct | 86.03 | 86.95 | **86.49** |
| forward_share_pct | 58.47 | 51.42 | **54.94** |
| ground_share_pct | 73.78 | 64.76 | **69.27** |
| intercepted_pct | 12.46 | 9.42 | **10.94** |
| lofted_share_pct | 2.03 | 5.08 | **3.56** |
| mean_length_m | 11.89 | 12.46 | **12.17** |
| restart_passes_per_10min | 21.00 | 6.67 | **13.83** |
| switch_share_pct | 0.53 | 2.04 | **1.28** |
| through_share_pct | 24.19 | 30.16 | **27.18** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 18.33 | 12.33 | **15.33** |
| interceptions_per_10min | 20.00 | 16.33 | **18.16** |
| tackle_attempts_per_10min | 8.67 | 40.66 | **24.66** |
| tackle_success_pct | 93.52 | 72.20 | **82.86** |
| tackles_won_per_10min | 8.00 | 29.33 | **18.66** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.30 | 0.37 | **0.34** |
| closing_down_median_s | 0.01 | 0.14 | **0.08** |
| closing_down_unpressed_pct | 55.01 | 43.59 | **49.30** |
| pressure_share_pct | 34.58 | 32.52 | **33.55** |
| receptions_per_10min | 232.6 | 162.3 | **197.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 34.80 | **17.40** |
| goals_within_10s_per_10min | 0 | 4.67 | **2.33** |
| high_turnovers_won_per_10min | 5.67 | 13.66 | **9.67** |
| shot_pct_of_high_turnovers | 26.19 | 58.50 | **42.34** |
| shots_within_10s_per_10min | 1.67 | 8.33 | **5.00** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 0 | **0.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.33 | 1.33 | **0.83** |
| fouls.challenge_per_10min | 0.33 | 1.00 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.33 | **0.17** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 1.33 | **0.83** |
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
| carrier_episodes_per_10min | 24.00 | 17.00 | **20.50** |
| controlled_player_episodes_per_10min | 75.99 | 74.65 | **75.32** |
| episodes_per_10min | 118.6 | 118.6 | **118.6** |
| initiated_per_10min | 42.99 | 75.65 | **59.32** |
| off_ball_episodes_per_10min | 77.65 | 77.65 | **77.65** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 33.33 | 62.22 | **47.78** |
| catches | 1 | 3.33 | **2.17** |
| claims_non_save | 1.33 | 1.33 | **1.33** |
| dive.count | 6.67 | 4.67 | **5.67** |
| dive.down_max_ticks | 46.33 | 24 | **35.17** |
| dive.down_mean_ticks | 26.90 | 16.08 | **21.49** |
| dive.duration_max_ticks | 69 | 38.67 | **53.83** |
| dive.duration_mean_ticks | 35.36 | 26.17 | **30.77** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 27.02 | 0 | **13.51** |
| dive.live_ball_down.airborne_ticks_per_10min | 66.66 | 45.99 | **56.33** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 71.32 | 47.66 | **59.49** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 4.33 | 8 | **6.17** |
| dive.live_ball_down.scramble_ticks_per_10min | 18.67 | 9.33 | **14.00** |
| dive.live_ball_down_ticks | 94.33 | 65 | **79.67** |
| dive.live_ball_down_ticks_per_10min | 94.32 | 64.99 | **79.66** |
| dive.per_10min | 6.67 | 4.67 | **5.67** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 69.12 | 48.56 | **58.84** |
| excursion_mean_s | 0.36 | 0.40 | **0.38** |
| excursions_gt1s_per_10min | 0.67 | 0 | **0.33** |
| gathers | 2.33 | 4.67 | **3.50** |
| goals_conceded | 9.33 | 0.33 | **4.83** |
| goals_conceded_gk_gt3m_off_line | 6.67 | 0.33 | **3.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.67 | 1.67 | **1.67** |
| hands.hold_mean_s | 1.45 | 1.02 | **1.23** |
| hands.holds | 1.67 | 4 | **2.83** |
| line_dist_at_conceded_shot_mean_m | 3.34 | 1.75 | **2.54** |
| line_dist_max_m | 6.92 | 6.33 | **6.62** |
| line_dist_mean_m | 3.08 | 3.12 | **3.10** |
| parries | 2 | 2 | **2** |
| parry_central_rest_pct | 33.33 | 0 | **16.67** |
| pct_outside_6yd | 0.17 | 0.11 | **0.14** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.67 | 0 | **0.33** |
| rush_count | 2 | 1 | **1.50** |
| rush_per_10min | 2 | 1 | **1.50** |
| saves | 3.33 | 5.33 | **4.33** |
| tips_over | 0.33 | 0 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.70 | 8.69 | **8.70** |
| attacking.anchor_dist_m.forward | 12.23 | 12.41 | **12.32** |
| attacking.anchor_dist_m.goalkeeper | 1.13 | 1.12 | **1.13** |
| attacking.anchor_dist_m.midfielder | 14.02 | 14.35 | **14.18** |
| attacking.anchor_dist_shape_m.defender | 5.67 | 5.26 | **5.47** |
| attacking.anchor_dist_shape_m.forward | 8.83 | 9.19 | **9.01** |
| attacking.anchor_dist_shape_m.midfielder | 8.99 | 8.37 | **8.68** |
| attacking.bbox_area_m2 | 323.9 | 365.9 | **344.9** |
| attacking.bbox_depth_m | 19.38 | 20.07 | **19.73** |
| attacking.bbox_width_m | 16.51 | 17.92 | **17.21** |
| attacking.length_m | 19.38 | 20.07 | **19.73** |
| attacking.nearest_mate_mean_m | 10.57 | 11.22 | **10.89** |
| attacking.nearest_mate_p10_m | 4.27 | 4.14 | **4.21** |
| attacking.pct_of_open_play | 46.42 | 53.58 | **50** |
| attacking.stretch_m | 9.37 | 9.94 | **9.65** |
| attacking.width_m | 16.51 | 17.92 | **17.21** |
| defending.anchor_dist_m.defender | 8.46 | 7.92 | **8.19** |
| defending.anchor_dist_m.forward | 14.48 | 13.52 | **14.00** |
| defending.anchor_dist_m.goalkeeper | 1.34 | 1.29 | **1.31** |
| defending.anchor_dist_m.midfielder | 13.11 | 12.48 | **12.80** |
| defending.anchor_dist_shape_m.defender | 7.98 | 7.56 | **7.77** |
| defending.anchor_dist_shape_m.forward | 8.53 | 8.81 | **8.67** |
| defending.anchor_dist_shape_m.midfielder | 7.01 | 7.22 | **7.12** |
| defending.bbox_area_m2 | 263.2 | 330.4 | **296.8** |
| defending.bbox_depth_m | 15.41 | 17.20 | **16.30** |
| defending.bbox_width_m | 16.73 | 17.97 | **17.35** |
| defending.length_m | 15.41 | 17.20 | **16.30** |
| defending.line_x_std_m | 3.99 | 5.25 | **4.62** |
| defending.line_x_variance_m2 | 24.50 | 40.88 | **32.69** |
| defending.nearest_mate_mean_m | 9.81 | 10.63 | **10.22** |
| defending.nearest_mate_p10_m | 4.92 | 3.70 | **4.31** |
| defending.pct_of_open_play | 53.58 | 46.42 | **50** |
| defending.pct_outfield_behind_ball | 65.32 | 64.23 | **64.77** |
| defending.stretch_m | 8.29 | 9.11 | **8.70** |
| defending.swarm2_pct | 0.70 | 3.41 | **2.05** |
| defending.swarm3_pct | 0 | 0.07 | **0.04** |
| defending.width_m | 16.73 | 17.97 | **17.35** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 42.66 | 24.66 | **33.66** |
| counterpress_pct | 25.95 | 58.70 | **42.32** |
| forward_recovery_speed_mps_0_5s | 6.05 | 6.84 | **6.45** |
| forward_sprint_share_0_5s | 50.85 | 63.78 | **57.32** |
| forward_sprint_share_0_5s_7mps | 39.75 | 55.02 | **47.39** |
| forwards_staying_high_mean | 0.85 | 0.94 | **0.90** |
| in_shape_at_turnover_pct | 40.20 | 41.80 | **41.00** |
| mid_recovery_speed_mps_0_5s | 6.21 | 6.97 | **6.59** |
| mid_sprint_share_0_5s | 53.10 | 67.04 | **60.07** |
| mid_sprint_share_0_5s_7mps | 43.67 | 59.79 | **51.73** |
| outfield_stamina_end_permille | 994.7 | 970.4 | **982.5** |
| pct_outfield_behind_ball_at_3s | 66.75 | 53.08 | **59.92** |
| pct_outfield_behind_ball_at_6s | 66.57 | 58.08 | **62.32** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 12.30 | 26.85 | **19.58** |
| time_to_shape_s | 0.85 | 1.43 | **1.14** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 29.66 | 42.16 | **35.91** |
| time_to_shape_static_s | 1.01 | 1.26 | **1.14** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.51 | 24.52 | **22.51** |
| cluster_pct | 2.64 | 3.05 | **2.84** |
| depth_m | 19.40 | 19.97 | **19.68** |
| forward_options_mean | 0.20 | 0.20 | **0.20** |
| nearest_option_dist_m | 12.40 | 12.77 | **12.58** |
| open_options_mean | 1.21 | 1.26 | **1.23** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 67.45 | 70.85 | **69.15** |
| passes_completed_tracked | 109.7 | 179.7 | **144.7** |
| release_pass_completed_pct | 71.43 | 63.06 | **67.24** |
| releases_per_10min | 6.00 | 32.33 | **19.16** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 2.00 | 4.67 | **3.33** |
| ticks_with_le1_option_pct | 59.40 | 55.34 | **57.37** |
| width_m | 16.81 | 17.92 | **17.36** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.07 | 13.23 | **13.15** |
| accel_gt10_pct | 50.34 | 50.61 | **50.47** |
| accel_mean_mps2 | 12.95 | 13.19 | **13.07** |
| class_time_pct.0 | 11.48 | 12.64 | **12.06** |
| class_time_pct.1 | 8.88 | 8.72 | **8.80** |
| class_time_pct.2 | 58.41 | 59.42 | **58.91** |
| class_time_pct.3 | 21.22 | 19.22 | **20.22** |
| dspeed_max_mps_per_tick | 6.53 | 6.42 | **6.48** |
| heading_change_p95_deg_per_tick_gt3mps | 4.64 | 4.74 | **4.69** |
| heading_change_pct.0_10 | 97.97 | 97.96 | **97.97** |
| heading_change_pct.10_45 | 2.02 | 2.03 | **2.03** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 11.49 | 14.24 | **12.86** |
| lateral_accel_mean_mps2 | 8.70 | 9.14 | **8.92** |
| reversals_per_player_min | 0 | 0.02 | **0.01** |
| side_flips_by_class.0_per_player_min | 83.74 | 109.7 | **96.71** |
| side_flips_by_class.0_share_pct | 34.06 | 42.54 | **38.30** |
| side_flips_by_class.1_per_player_min | 29.18 | 32.13 | **30.65** |
| side_flips_by_class.1_share_pct | 9.17 | 8.63 | **8.90** |
| side_flips_by_class.2_per_player_min | 20.64 | 21.66 | **21.15** |
| side_flips_by_class.2_share_pct | 42.73 | 39.47 | **41.10** |
| side_flips_by_class.3_per_player_min | 18.72 | 15.90 | **17.31** |
| side_flips_by_class.3_share_pct | 14.04 | 9.36 | **11.70** |
| side_flips_cause.desired_per_player_min | 11.22 | 14.82 | **13.02** |
| side_flips_cause.filter_per_player_min | 14.00 | 14.09 | **14.04** |
| side_flips_cause.limiter_per_player_min | 1.06 | 1.73 | **1.39** |
| side_flips_cause.sampler_per_player_min | 1.94 | 1.95 | **1.94** |
| side_flips_per_player_min | 28.22 | 32.59 | **30.40** |
| side_flips_schmitt_per_player_min | 42.81 | 43.47 | **43.14** |
| side_flips_speed_ge3_per_player_min | 34.55 | 41.76 | **38.16** |
| side_flips_speed_lt3_per_player_min | 13.89 | 12.63 | **13.26** |
| speed_oscillation_pct | 4.84 | 5.01 | **4.93** |
| turn_rate_mean_deg_per_s | 112.6 | 113.2 | **112.9** |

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
| correction_vel_corrected_p50_mps | 0.40 | 0.42 | **0.41** |
| correction_vel_corrected_p99_mps | 13.78 | 11.80 | **12.79** |
| correction_vel_corrected_pct | 0.10 | 0.10 | **0.10** |
| correction_vel_max_mps | 14.49 | 12.37 | **13.43** |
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
| cruise_over72_pct | 33.57 | 36.67 | **35.12** |
| dual_chaser_pct_of_loose | 17.05 | 16.82 | **16.94** |
| dual_chaser_ticks_per_min | 331.1 | 325.0 | **328.1** |
| engagers3_pct_of_carrier_ticks | 0 | 0.67 | **0.33** |
| engagers3_ticks_per_min | 0 | 5.03 | **2.52** |
| mark_steal_per_defender_min | 0.03 | 0.16 | **0.10** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 3 | 4 | **3.50** |
| headers_clear | 2 | 0 | **1** |
| headers_pass | 0.67 | 2 | **1.33** |
| headers_shot | 0.33 | 2 | **1.17** |
| jumps_gk | 5 | 3.67 | **4.33** |
| jumps_outfield | 5.67 | 8.67 | **7.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.73 | 16.30 | 31-46 |
| width_m | 17.21 | 17.35 | 35-48 |
| stretch_m | 9.65 | 8.70 | 7-16 |
| nearest_mate_mean_m | 10.89 | 10.22 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.21 | 4.31 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 11v11 semi_pro vs amateur (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty semi_pro --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `38b27421dcc01e06` | |
| 5 | `d7248faab8b3f60a` | |
| 6 | `d659c20d754c3891` | |

Match meta (mean over seeds): goals_total = 2, open_play_minutes = 10, open_play_pct_of_ticks = 97.03, shots_total = 12.67, ticks_simulated = 37103.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 2 | **1.17** |
| goals | 1.33 | 0.67 | **1** |
| offsides | 0.67 | 0 | **0.33** |
| passes_completed_pct | 78.07 | 80.01 | **79.04** |
| possession_pct | 49.45 | 50.55 | **50** |
| shots | 6.67 | 6 | **6.33** |
| shots_on_target | 2.33 | 2.33 | **2.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 6.67 | 6 | **6.33** |
| goals_per_shot | 0.23 | 0.11 | **0.17** |
| mean_distance_m | 12.86 | 12.12 | **12.49** |
| outside_box_pct | 3.33 | 4.76 | **4.05** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 6.67 | 6 | **6.33** |
| sot_pct | 30 | 37.94 | **33.97** |
| xg | 1.47 | 1.02 | **1.24** |
| xg_per_10min | 1.47 | 1.02 | **1.24** |
| xg_per_shot | 0.24 | 0.17 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 148 | 135.7 | **141.8** |
| clearances_per_10min | 5.33 | 3.33 | **4.33** |
| completion.ground_pct | 90.12 | 85.35 | **87.73** |
| completion.lofted_pct | 37.10 | 24.88 | **30.99** |
| completion.switch_pct | NaN | 0 | **0** |
| completion.through_pct | 82.28 | 84.54 | **83.41** |
| completion_pct | 74.28 | 76.03 | **75.15** |
| forward_share_pct | 65.09 | 70.74 | **67.92** |
| ground_share_pct | 43.73 | 60.26 | **52.00** |
| intercepted_pct | 20.03 | 21.50 | **20.76** |
| lofted_share_pct | 25.50 | 15.45 | **20.48** |
| mean_length_m | 16.10 | 14.99 | **15.55** |
| restart_passes_per_10min | 7 | 5 | **6** |
| switch_share_pct | 0 | 0.26 | **0.13** |
| through_share_pct | 30.76 | 24.29 | **27.53** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 22.67 | 27.67 | **25.17** |
| interceptions_per_10min | 29 | 29.67 | **29.33** |
| tackle_attempts_per_10min | 14.67 | 6.67 | **10.67** |
| tackle_success_pct | 58.93 | 88.57 | **73.75** |
| tackles_won_per_10min | 8.67 | 6 | **7.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.33 | 0.31 | **0.32** |
| closing_down_median_s | 0.05 | 0.01 | **0.03** |
| closing_down_unpressed_pct | 46.96 | 50.17 | **48.56** |
| pressure_share_pct | 34.40 | 34.52 | **34.46** |
| receptions_per_10min | 150.3 | 158 | **154.2** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 2.78 | 0 | **1.39** |
| goals_within_10s_per_10min | 0.33 | 0 | **0.17** |
| high_turnovers_won_per_10min | 11.67 | 8.67 | **10.17** |
| shot_pct_of_high_turnovers | 17.68 | 32.14 | **24.91** |
| shots_within_10s_per_10min | 2.33 | 2.67 | **2.50** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.33 | 0.33 | **0.83** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.33 | 2 | **1.17** |
| fouls.challenge_per_10min | 0.33 | 1 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 1 | **0.50** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 2 | **1.17** |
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
| carrier_episodes_per_10min | 15.33 | 12 | **13.67** |
| controlled_player_episodes_per_10min | 98 | 97.67 | **97.83** |
| episodes_per_10min | 136.3 | 136.3 | **136.3** |
| initiated_per_10min | 67.67 | 68.67 | **68.17** |
| off_ball_episodes_per_10min | 109 | 109 | **109** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 36.11 | 0 | **18.06** |
| catches | 1 | 0 | **0.50** |
| claims_non_save | 0 | 0.67 | **0.33** |
| dive.count | 2 | 3 | **2.50** |
| dive.down_max_ticks | 15.33 | 23.67 | **19.50** |
| dive.down_mean_ticks | 13.75 | 13.47 | **13.61** |
| dive.duration_max_ticks | 37.67 | 33.33 | **35.50** |
| dive.duration_mean_ticks | 33.42 | 24.43 | **28.92** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 0 | 16.67 | **8.33** |
| dive.live_ball_down.airborne_ticks_per_10min | 29 | 34.67 | **31.83** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 33.67 | 42.33 | **38** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 11.33 | 12 | **11.67** |
| dive.live_ball_down_ticks | 45 | 54.33 | **49.67** |
| dive.live_ball_down_ticks_per_10min | 45 | 54.33 | **49.67** |
| dive.per_10min | 2 | 3 | **2.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 65.42 | 44.57 | **54.99** |
| excursion_mean_s | 1.00 | 0.89 | **0.94** |
| excursions_gt1s_per_10min | 1.67 | 1.33 | **1.50** |
| gathers | 1 | 0.67 | **0.83** |
| goals_conceded | 0.67 | 1.33 | **1** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 0.67 | **0.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.14 | 0.54 | **0.84** |
| hands.hold_mean_s | 1.14 | 1.14 | **1.14** |
| hands.holds | 1 | 0.67 | **0.83** |
| line_dist_at_conceded_shot_mean_m | 2.31 | 3.59 | **2.95** |
| line_dist_max_m | 8.04 | 7.61 | **7.82** |
| line_dist_mean_m | 4.55 | 4.58 | **4.57** |
| parries | 2 | 1.33 | **1.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.79 | 0.58 | **0.69** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 5 | 4 | **4.50** |
| rush_per_10min | 5 | 4 | **4.50** |
| saves | 3 | 2 | **2.50** |
| tips_over | 0 | 0.67 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.58 | 19.67 | **19.63** |
| attacking.anchor_dist_m.forward | 21.52 | 24.82 | **23.17** |
| attacking.anchor_dist_m.goalkeeper | 2.23 | 2.24 | **2.24** |
| attacking.anchor_dist_m.midfielder | 16.70 | 17.07 | **16.89** |
| attacking.anchor_dist_shape_m.defender | 16.08 | 15.41 | **15.74** |
| attacking.anchor_dist_shape_m.forward | 16.01 | 19.16 | **17.58** |
| attacking.anchor_dist_shape_m.midfielder | 10.51 | 10.26 | **10.38** |
| attacking.bbox_area_m2 | 1928.1 | 1786.0 | **1857.0** |
| attacking.bbox_depth_m | 41.98 | 38.91 | **40.45** |
| attacking.bbox_width_m | 44.77 | 44.32 | **44.54** |
| attacking.length_m | 41.98 | 38.91 | **40.45** |
| attacking.nearest_mate_mean_m | 12.32 | 11.47 | **11.90** |
| attacking.nearest_mate_p10_m | 6.28 | 5.55 | **5.91** |
| attacking.pct_of_open_play | 50.67 | 49.33 | **50** |
| attacking.stretch_m | 19.43 | 18.56 | **19.00** |
| attacking.width_m | 44.77 | 44.32 | **44.54** |
| defending.anchor_dist_m.defender | 18.14 | 17.91 | **18.02** |
| defending.anchor_dist_m.forward | 25.24 | 25.90 | **25.57** |
| defending.anchor_dist_m.goalkeeper | 2.53 | 2.44 | **2.49** |
| defending.anchor_dist_m.midfielder | 16.96 | 16.78 | **16.87** |
| defending.anchor_dist_shape_m.defender | 16.35 | 15.83 | **16.09** |
| defending.anchor_dist_shape_m.forward | 16.99 | 19.82 | **18.40** |
| defending.anchor_dist_shape_m.midfielder | 9.66 | 9.68 | **9.67** |
| defending.bbox_area_m2 | 1516.0 | 1387.8 | **1451.9** |
| defending.bbox_depth_m | 37.67 | 35.16 | **36.41** |
| defending.bbox_width_m | 38.50 | 37.65 | **38.08** |
| defending.length_m | 37.67 | 35.16 | **36.41** |
| defending.line_x_std_m | 5.78 | 5.11 | **5.45** |
| defending.line_x_variance_m2 | 59.13 | 49.31 | **54.22** |
| defending.nearest_mate_mean_m | 10.99 | 10.18 | **10.58** |
| defending.nearest_mate_p10_m | 5.99 | 5.52 | **5.76** |
| defending.pct_of_open_play | 49.33 | 50.67 | **50** |
| defending.pct_outfield_behind_ball | 70.78 | 73.34 | **72.06** |
| defending.stretch_m | 17.09 | 16.16 | **16.62** |
| defending.swarm2_pct | 0.26 | 0.74 | **0.50** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 38.50 | 37.65 | **38.08** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 21.67 | 28 | **24.83** |
| counterpress_pct | 52.45 | 44.76 | **48.61** |
| forward_recovery_speed_mps_0_5s | 7.09 | 7.23 | **7.16** |
| forward_sprint_share_0_5s | 66.69 | 68.19 | **67.44** |
| forward_sprint_share_0_5s_7mps | 58.54 | 61.88 | **60.21** |
| forwards_staying_high_mean | 1.22 | 1.28 | **1.25** |
| in_shape_at_turnover_pct | 63.10 | 46.96 | **55.03** |
| mid_recovery_speed_mps_0_5s | 6.56 | 6.55 | **6.56** |
| mid_sprint_share_0_5s | 61.49 | 60.15 | **60.82** |
| mid_sprint_share_0_5s_7mps | 51.96 | 50.42 | **51.19** |
| outfield_stamina_end_permille | 925.1 | 916.5 | **920.8** |
| pct_outfield_behind_ball_at_3s | 72.38 | 73.57 | **72.97** |
| pct_outfield_behind_ball_at_6s | 81.11 | 81.74 | **81.43** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 9.56 | 12.69 | **11.13** |
| time_to_shape_s | 0.93 | 1.25 | **1.09** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 21.66 | 22.15 | **21.91** |
| time_to_shape_static_s | 0.44 | 0.93 | **0.69** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.41 | 18.89 | **18.65** |
| cluster_pct | 4.68 | 4.75 | **4.72** |
| depth_m | 40.74 | 39.17 | **39.95** |
| forward_options_mean | 0.57 | 0.58 | **0.57** |
| nearest_option_dist_m | 12.99 | 12.50 | **12.75** |
| open_options_mean | 3.11 | 3.13 | **3.12** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 64.25 | 62.30 | **63.28** |
| passes_completed_tracked | 110.7 | 104.7 | **107.7** |
| release_pass_completed_pct | 19.44 | 37.50 | **28.47** |
| releases_per_10min | 3 | 2.67 | **2.83** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 2 | 0.67 | **1.33** |
| ticks_with_le1_option_pct | 30.32 | 30.46 | **30.39** |
| width_m | 44.38 | 44.92 | **44.65** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.10 | 11.02 | **11.06** |
| accel_gt10_pct | 41.16 | 41.01 | **41.08** |
| accel_mean_mps2 | 11.08 | 10.99 | **11.04** |
| class_time_pct.0 | 5.94 | 6.00 | **5.97** |
| class_time_pct.1 | 2.95 | 3.15 | **3.05** |
| class_time_pct.2 | 67.43 | 68.75 | **68.09** |
| class_time_pct.3 | 23.68 | 22.10 | **22.89** |
| dspeed_max_mps_per_tick | 6.85 | 6.72 | **6.78** |
| heading_change_p95_deg_per_tick_gt3mps | 4.10 | 4.09 | **4.10** |
| heading_change_pct.0_10 | 98.61 | 98.60 | **98.61** |
| heading_change_pct.10_45 | 1.38 | 1.39 | **1.39** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0 | **0.00** |
| heading_sign_flips_per_player_min | 6.18 | 5.47 | **5.83** |
| lateral_accel_mean_mps2 | 6.95 | 6.97 | **6.96** |
| reversals_per_player_min | 0.02 | 0 | **0.01** |
| side_flips_by_class.0_per_player_min | 97.61 | 81.60 | **89.61** |
| side_flips_by_class.0_share_pct | 36.11 | 32.68 | **34.39** |
| side_flips_by_class.1_per_player_min | 28.70 | 30.12 | **29.41** |
| side_flips_by_class.1_share_pct | 5.27 | 6.27 | **5.77** |
| side_flips_by_class.2_per_player_min | 10.92 | 10.17 | **10.55** |
| side_flips_by_class.2_share_pct | 45.83 | 46.65 | **46.24** |
| side_flips_by_class.3_per_player_min | 8.67 | 9.76 | **9.22** |
| side_flips_by_class.3_share_pct | 12.80 | 14.40 | **13.60** |
| side_flips_cause.desired_per_player_min | 5.83 | 5.04 | **5.44** |
| side_flips_cause.filter_per_player_min | 8.76 | 8.59 | **8.67** |
| side_flips_cause.limiter_per_player_min | 0.75 | 0.68 | **0.71** |
| side_flips_cause.sampler_per_player_min | 0.73 | 0.69 | **0.71** |
| side_flips_per_player_min | 16.07 | 15.00 | **15.53** |
| side_flips_schmitt_per_player_min | 35.07 | 35.00 | **35.03** |
| side_flips_speed_ge3_per_player_min | 18.25 | 16.89 | **17.57** |
| side_flips_speed_lt3_per_player_min | 9.08 | 8.56 | **8.82** |
| speed_oscillation_pct | 3.54 | 3.65 | **3.59** |
| turn_rate_mean_deg_per_s | 88.18 | 87.74 | **87.96** |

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
| correction_vel_corrected_p50_mps | 0.34 | 0.34 | **0.34** |
| correction_vel_corrected_p99_mps | 11.52 | 11.81 | **11.67** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 13.29 | 13.04 | **13.16** |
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
| cruise_over72_pct | 40.01 | 40.84 | **40.43** |
| dual_chaser_pct_of_loose | 14.20 | 17.62 | **15.91** |
| dual_chaser_ticks_per_min | 318.8 | 396.4 | **357.6** |
| engagers3_pct_of_carrier_ticks | 0.05 | 0 | **0.03** |
| engagers3_ticks_per_min | 0.37 | 0 | **0.18** |
| mark_steal_per_defender_min | 0.16 | 0.22 | **0.19** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 21.67 | 12 | **16.83** |
| headers_clear | 0.33 | 0.33 | **0.33** |
| headers_pass | 19 | 11.33 | **15.17** |
| headers_shot | 2.33 | 0.33 | **1.33** |
| jumps_gk | 2.33 | 2.33 | **2.33** |
| jumps_outfield | 42 | 37.33 | **39.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.45 | 36.41 | 31-46 |
| width_m | 44.54 | 38.08 | 35-48 |
| stretch_m | 19.00 (outside) | 16.62 (outside) | 7-16 |
| nearest_mate_mean_m | 11.90 | 10.58 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.91 | 5.76 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 amateur vs semi_pro (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty amateur --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `71c0b73723ff740f` | |
| 5 | `9c3cc980fdbff340` | |
| 6 | `e62a30664e536f5c` | |

Match meta (mean over seeds): goals_total = 2.33, open_play_minutes = 10, open_play_pct_of_ticks = 96.51, shots_total = 17.33, ticks_simulated = 37311.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.67 | 0.67 | **1.17** |
| goals | 0.67 | 1.67 | **1.17** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 84.71 | 81.20 | **82.96** |
| possession_pct | 56.03 | 43.97 | **50** |
| shots | 9.67 | 7.67 | **8.67** |
| shots_on_target | 2.67 | 4.67 | **3.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 9.67 | 7.67 | **8.67** |
| goals_per_shot | 0.07 | 0.25 | **0.16** |
| mean_distance_m | 13.03 | 13.40 | **13.22** |
| outside_box_pct | 5.90 | 5.56 | **5.73** |
| penalties | 0 | 0 | **0** |
| per_10min | 9.67 | 7.67 | **8.67** |
| sot_pct | 25.81 | 62.50 | **44.16** |
| xg | 1.35 | 1.19 | **1.27** |
| xg_per_10min | 1.35 | 1.19 | **1.27** |
| xg_per_shot | 0.14 | 0.15 | **0.15** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 124.7 | 145 | **134.8** |
| clearances_per_10min | 2 | 6 | **4** |
| completion.ground_pct | 85.63 | 89.57 | **87.60** |
| completion.lofted_pct | 31.40 | 39.83 | **35.61** |
| completion.switch_pct | NaN | 100 | **100** |
| completion.through_pct | 87.89 | 91.23 | **89.56** |
| completion_pct | 79.30 | 77.86 | **78.58** |
| forward_share_pct | 71.33 | 65.28 | **68.30** |
| ground_share_pct | 64.57 | 37.51 | **51.04** |
| intercepted_pct | 17.88 | 17.76 | **17.82** |
| lofted_share_pct | 12.47 | 25.29 | **18.88** |
| mean_length_m | 14.88 | 16.70 | **15.79** |
| restart_passes_per_10min | 6 | 9 | **7.50** |
| switch_share_pct | 0 | 0.45 | **0.22** |
| through_share_pct | 22.96 | 37.20 | **30.08** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 22.67 | 17.33 | **20** |
| interceptions_per_10min | 25.67 | 22 | **23.83** |
| tackle_attempts_per_10min | 3 | 15 | **9** |
| tackle_success_pct | 88.89 | 39.28 | **64.08** |
| tackles_won_per_10min | 2.67 | 6 | **4.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.36 | 0.42 | **0.39** |
| closing_down_median_s | 0.13 | 0.09 | **0.11** |
| closing_down_unpressed_pct | 51.52 | 53.48 | **52.50** |
| pressure_share_pct | 27.51 | 28.66 | **28.08** |
| receptions_per_10min | 154.3 | 139 | **146.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 25.19 | **12.59** |
| goals_within_10s_per_10min | 0 | 1.33 | **0.67** |
| high_turnovers_won_per_10min | 3.67 | 5.67 | **4.67** |
| shot_pct_of_high_turnovers | 60.32 | 28.89 | **44.60** |
| shots_within_10s_per_10min | 1.33 | 1.67 | **1.50** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 0.67 | **0.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.67 | 0.67 | **1.17** |
| fouls.challenge_per_10min | 1.33 | 0 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0.67 | **0.50** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.67 | 0.67 | **1.17** |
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
| carrier_episodes_per_10min | 8 | 8.67 | **8.33** |
| controlled_player_episodes_per_10min | 81.67 | 83.67 | **82.67** |
| episodes_per_10min | 125.3 | 125.3 | **125.3** |
| initiated_per_10min | 63.33 | 62 | **62.67** |
| off_ball_episodes_per_10min | 108.7 | 108.7 | **108.7** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 50 | 16.67 | **33.33** |
| catches | 1.67 | 0.67 | **1.17** |
| claims_non_save | 0 | 0.67 | **0.33** |
| dive.count | 4 | 2.67 | **3.33** |
| dive.down_max_ticks | 40.33 | 18.67 | **29.50** |
| dive.down_mean_ticks | 28.83 | 12.64 | **20.74** |
| dive.duration_max_ticks | 62.33 | 25 | **43.67** |
| dive.duration_mean_ticks | 40.07 | 21.78 | **30.92** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 23.33 | 8.33 | **15.83** |
| dive.live_ball_down.airborne_ticks_per_10min | 61.33 | 37.33 | **49.33** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 63.33 | 39.33 | **51.33** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 11 | 11.67 | **11.33** |
| dive.live_ball_down_ticks | 74.33 | 51 | **62.67** |
| dive.live_ball_down_ticks_per_10min | 74.33 | 51 | **62.67** |
| dive.per_10min | 4 | 2.67 | **3.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 77.93 | 46.22 | **62.08** |
| excursion_mean_s | 0.93 | 0.90 | **0.91** |
| excursions_gt1s_per_10min | 2 | 2.33 | **2.17** |
| gathers | 1.67 | 1.33 | **1.50** |
| goals_conceded | 1.67 | 0.67 | **1.17** |
| goals_conceded_gk_gt3m_off_line | 1.33 | 0.67 | **1** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.56 | 0.18 | **0.87** |
| hands.hold_mean_s | 1.49 | 0.39 | **0.94** |
| hands.holds | 1.67 | 1 | **1.33** |
| line_dist_at_conceded_shot_mean_m | 5.09 | 1.49 | **3.29** |
| line_dist_max_m | 7.65 | 7.76 | **7.71** |
| line_dist_mean_m | 4.48 | 4.54 | **4.51** |
| parries | 2.67 | 2 | **2.33** |
| parry_central_rest_pct | 10 | 0 | **5** |
| pct_outside_6yd | 0.92 | 0.97 | **0.94** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 6 | 6 | **6** |
| rush_per_10min | 6 | 6 | **6** |
| saves | 4.33 | 2.67 | **3.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.16 | 20.20 | **19.18** |
| attacking.anchor_dist_m.forward | 24.78 | 21.16 | **22.97** |
| attacking.anchor_dist_m.goalkeeper | 2.25 | 2.22 | **2.24** |
| attacking.anchor_dist_m.midfielder | 17.73 | 16.98 | **17.36** |
| attacking.anchor_dist_shape_m.defender | 14.23 | 15.31 | **14.77** |
| attacking.anchor_dist_shape_m.forward | 19.03 | 14.77 | **16.90** |
| attacking.anchor_dist_shape_m.midfielder | 11.66 | 9.94 | **10.80** |
| attacking.bbox_area_m2 | 1850.8 | 1929.2 | **1890.0** |
| attacking.bbox_depth_m | 41.57 | 41.25 | **41.41** |
| attacking.bbox_width_m | 43.35 | 45.31 | **44.33** |
| attacking.length_m | 41.57 | 41.25 | **41.41** |
| attacking.nearest_mate_mean_m | 11.86 | 12.06 | **11.96** |
| attacking.nearest_mate_p10_m | 6.14 | 5.81 | **5.97** |
| attacking.pct_of_open_play | 51.60 | 48.40 | **50** |
| attacking.stretch_m | 19.09 | 19.44 | **19.26** |
| attacking.width_m | 43.35 | 45.31 | **44.33** |
| defending.anchor_dist_m.defender | 16.92 | 18.53 | **17.72** |
| defending.anchor_dist_m.forward | 28.26 | 22.38 | **25.32** |
| defending.anchor_dist_m.goalkeeper | 2.55 | 2.53 | **2.54** |
| defending.anchor_dist_m.midfielder | 18.09 | 17.15 | **17.62** |
| defending.anchor_dist_shape_m.defender | 15.04 | 15.58 | **15.31** |
| defending.anchor_dist_shape_m.forward | 20.05 | 14.97 | **17.51** |
| defending.anchor_dist_shape_m.midfielder | 10.86 | 9.72 | **10.29** |
| defending.bbox_area_m2 | 1447.9 | 1580.5 | **1514.2** |
| defending.bbox_depth_m | 37.07 | 38.00 | **37.53** |
| defending.bbox_width_m | 37.45 | 39.34 | **38.39** |
| defending.length_m | 37.07 | 38.00 | **37.53** |
| defending.line_x_std_m | 5.26 | 5.69 | **5.48** |
| defending.line_x_variance_m2 | 52.70 | 58.67 | **55.68** |
| defending.nearest_mate_mean_m | 10.65 | 11.08 | **10.87** |
| defending.nearest_mate_p10_m | 5.85 | 5.97 | **5.91** |
| defending.pct_of_open_play | 48.40 | 51.60 | **50** |
| defending.pct_outfield_behind_ball | 73.43 | 68.24 | **70.83** |
| defending.stretch_m | 16.80 | 17.20 | **17.00** |
| defending.swarm2_pct | 0.09 | 0.73 | **0.41** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.45 | 39.34 | **38.39** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 22.67 | 13.33 | **18** |
| counterpress_pct | 46.74 | 48.46 | **47.60** |
| forward_recovery_speed_mps_0_5s | 7.15 | 7.28 | **7.21** |
| forward_sprint_share_0_5s | 67.72 | 68.40 | **68.06** |
| forward_sprint_share_0_5s_7mps | 59.96 | 62.28 | **61.12** |
| forwards_staying_high_mean | 1.36 | 1.28 | **1.32** |
| in_shape_at_turnover_pct | 41.71 | 44.96 | **43.33** |
| mid_recovery_speed_mps_0_5s | 6.57 | 6.52 | **6.55** |
| mid_sprint_share_0_5s | 61.29 | 59.51 | **60.40** |
| mid_sprint_share_0_5s_7mps | 52.74 | 50.10 | **51.42** |
| outfield_stamina_end_permille | 936.9 | 942.6 | **939.8** |
| pct_outfield_behind_ball_at_3s | 75.51 | 69.62 | **72.57** |
| pct_outfield_behind_ball_at_6s | 82.44 | 81.89 | **82.17** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 0 | 12.08 | **6.04** |
| time_to_shape_s | 1.23 | 1.34 | **1.28** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 11.05 | 22.58 | **16.82** |
| time_to_shape_static_s | 1.03 | 0.81 | **0.92** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.15 | 16.00 | **18.07** |
| cluster_pct | 3.43 | 4.86 | **4.15** |
| depth_m | 41.90 | 40.77 | **41.34** |
| forward_options_mean | 0.54 | 0.81 | **0.68** |
| nearest_option_dist_m | 13.22 | 12.68 | **12.95** |
| open_options_mean | 2.97 | 3.37 | **3.17** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 68.05 | 63.67 | **65.86** |
| passes_completed_tracked | 98 | 112 | **105** |
| release_pass_completed_pct | 66.67 | 25 | **45.83** |
| releases_per_10min | 1.33 | 1.67 | **1.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0 | 3.33 | **1.67** |
| ticks_with_le1_option_pct | 29.00 | 22.88 | **25.94** |
| width_m | 44.32 | 45.13 | **44.73** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.90 | 10.93 | **10.92** |
| accel_gt10_pct | 40.44 | 40.64 | **40.54** |
| accel_mean_mps2 | 10.89 | 10.92 | **10.91** |
| class_time_pct.0 | 6.08 | 5.57 | **5.83** |
| class_time_pct.1 | 2.88 | 3.15 | **3.02** |
| class_time_pct.2 | 68.36 | 68.18 | **68.27** |
| class_time_pct.3 | 22.67 | 23.10 | **22.89** |
| dspeed_max_mps_per_tick | 6.45 | 6.84 | **6.65** |
| heading_change_p95_deg_per_tick_gt3mps | 4.01 | 4.09 | **4.05** |
| heading_change_pct.0_10 | 98.59 | 98.49 | **98.54** |
| heading_change_pct.10_45 | 1.40 | 1.50 | **1.45** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 5.42 | 6.09 | **5.76** |
| lateral_accel_mean_mps2 | 6.91 | 6.87 | **6.89** |
| reversals_per_player_min | 0 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 82.48 | 107.4 | **94.94** |
| side_flips_by_class.0_share_pct | 33.81 | 38.10 | **35.96** |
| side_flips_by_class.1_per_player_min | 30.74 | 26.20 | **28.47** |
| side_flips_by_class.1_share_pct | 5.99 | 5.24 | **5.62** |
| side_flips_by_class.2_per_player_min | 10.24 | 9.98 | **10.11** |
| side_flips_by_class.2_share_pct | 47.18 | 43.31 | **45.24** |
| side_flips_by_class.3_per_player_min | 8.53 | 9.10 | **8.81** |
| side_flips_by_class.3_share_pct | 13.01 | 13.35 | **13.18** |
| side_flips_cause.desired_per_player_min | 5.16 | 6.04 | **5.60** |
| side_flips_cause.filter_per_player_min | 8.26 | 8.31 | **8.29** |
| side_flips_cause.limiter_per_player_min | 0.76 | 0.69 | **0.72** |
| side_flips_cause.sampler_per_player_min | 0.66 | 0.67 | **0.66** |
| side_flips_per_player_min | 14.84 | 15.71 | **15.27** |
| side_flips_schmitt_per_player_min | 34.05 | 33.32 | **33.68** |
| side_flips_speed_ge3_per_player_min | 17.05 | 18.04 | **17.54** |
| side_flips_speed_lt3_per_player_min | 7.97 | 8.76 | **8.36** |
| speed_oscillation_pct | 3.50 | 3.62 | **3.56** |
| turn_rate_mean_deg_per_s | 86.78 | 88.05 | **87.42** |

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
| correction_vel_corrected_p50_mps | 0.34 | 0.34 | **0.34** |
| correction_vel_corrected_p99_mps | 11.45 | 7.62 | **9.54** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 12.08 | 10.81 | **11.44** |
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
| cruise_over72_pct | 40.09 | 40.48 | **40.29** |
| dual_chaser_pct_of_loose | 15.61 | 15.29 | **15.45** |
| dual_chaser_ticks_per_min | 357.1 | 348.1 | **352.6** |
| engagers3_pct_of_carrier_ticks | 0.25 | 0.11 | **0.18** |
| engagers3_ticks_per_min | 1.40 | 0.93 | **1.17** |
| mark_steal_per_defender_min | 0.20 | 0.19 | **0.19** |
| max_simultaneous_chasers | 3.67 | 4 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 14 | 18.67 | **16.33** |
| headers_clear | 0.67 | 0.33 | **0.50** |
| headers_pass | 13 | 14.67 | **13.83** |
| headers_shot | 0.33 | 3.67 | **2** |
| jumps_gk | 3 | 3 | **3** |
| jumps_outfield | 34 | 37.67 | **35.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.41 | 37.53 | 31-46 |
| width_m | 44.33 | 38.39 | 35-48 |
| stretch_m | 19.26 (outside) | 17.00 (outside) | 7-16 |
| nearest_mate_mean_m | 11.96 | 10.87 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.97 | 5.91 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 professional vs semi_pro (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty professional --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `9416b8bc8e451308` | |
| 5 | `198d5a3fa044d111` | |
| 6 | `e60a442338b60817` | |

Match meta (mean over seeds): goals_total = 3, open_play_minutes = 10, open_play_pct_of_ticks = 96.69, shots_total = 12.67, ticks_simulated = 37237

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 0.67 | **1** |
| goals | 1.67 | 1.33 | **1.50** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 80.61 | 80.25 | **80.43** |
| possession_pct | 48.12 | 51.88 | **50** |
| shots | 6.67 | 6 | **6.33** |
| shots_on_target | 3.67 | 3.33 | **3.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 6.67 | 6 | **6.33** |
| goals_per_shot | 0.22 | 0.18 | **0.20** |
| mean_distance_m | 11.90 | 13.79 | **12.84** |
| outside_box_pct | 0 | 11.11 | **5.56** |
| penalties | 0 | 0 | **0** |
| per_10min | 6.67 | 6 | **6.33** |
| sot_pct | 52.22 | 52.18 | **52.20** |
| xg | 1.18 | 1.11 | **1.15** |
| xg_per_10min | 1.18 | 1.11 | **1.15** |
| xg_per_shot | 0.18 | 0.17 | **0.18** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 157.7 | 160 | **158.8** |
| clearances_per_10min | 4.67 | 3 | **3.83** |
| completion.ground_pct | 93.66 | 90.50 | **92.08** |
| completion.lofted_pct | 41.04 | 33.77 | **37.40** |
| completion.switch_pct | NaN | 50 | **50** |
| completion.through_pct | 89.70 | 89.31 | **89.50** |
| completion_pct | 77.41 | 77.37 | **77.39** |
| forward_share_pct | 68.41 | 65.72 | **67.07** |
| ground_share_pct | 36.23 | 35.25 | **35.74** |
| intercepted_pct | 19.50 | 21.17 | **20.34** |
| lofted_share_pct | 28.19 | 22.26 | **25.23** |
| mean_length_m | 15.93 | 16.27 | **16.10** |
| restart_passes_per_10min | 3 | 5.67 | **4.33** |
| switch_share_pct | 0 | 0.84 | **0.42** |
| through_share_pct | 35.58 | 42.49 | **39.04** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 27.33 | 27.33 | **27.33** |
| interceptions_per_10min | 34 | 30.67 | **32.33** |
| tackle_attempts_per_10min | 16 | 16.33 | **16.17** |
| tackle_success_pct | 59.99 | 67.71 | **63.85** |
| tackles_won_per_10min | 9.33 | 11 | **10.17** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.31 | **0.31** |
| closing_down_median_s | 0.02 | 0.03 | **0.03** |
| closing_down_unpressed_pct | 53.34 | 50.53 | **51.94** |
| pressure_share_pct | 28.98 | 31.53 | **30.25** |
| receptions_per_10min | 173.3 | 173 | **173.2** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 9.52 | 8.47 | **8.99** |
| goals_within_10s_per_10min | 0.67 | 0.67 | **0.67** |
| high_turnovers_won_per_10min | 7.67 | 7.67 | **7.67** |
| shot_pct_of_high_turnovers | 31.22 | 26.46 | **28.84** |
| shots_within_10s_per_10min | 2.67 | 2 | **2.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 1 | **0.83** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 0.67 | **1** |
| fouls.challenge_per_10min | 1 | 0.33 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 0.67 | **1** |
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
| carrier_episodes_per_10min | 17 | 12.67 | **14.83** |
| controlled_player_episodes_per_10min | 104.7 | 105.7 | **105.2** |
| episodes_per_10min | 143.3 | 143.3 | **143.3** |
| initiated_per_10min | 76.67 | 66.67 | **71.67** |
| off_ball_episodes_per_10min | 113.7 | 113.7 | **113.7** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 61.11 | 33.33 | **47.22** |
| catches | 1 | 0.67 | **0.83** |
| claims_non_save | 0 | 0 | **0** |
| dive.count | 2.33 | 2.67 | **2.50** |
| dive.down_max_ticks | 28.33 | 13.67 | **21** |
| dive.down_mean_ticks | 24.08 | 10.73 | **17.41** |
| dive.duration_max_ticks | 31 | 22.67 | **26.83** |
| dive.duration_mean_ticks | 24.75 | 19.73 | **22.24** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 16.67 | 13.33 | **15** |
| dive.live_ball_down.airborne_ticks_per_10min | 15 | 26.67 | **20.83** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 15.67 | 29.33 | **22.50** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 1 | 7 | **4** |
| dive.live_ball_down_ticks | 16.67 | 36.33 | **26.50** |
| dive.live_ball_down_ticks_per_10min | 16.67 | 36.33 | **26.50** |
| dive.per_10min | 2.33 | 2.67 | **2.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 56.75 | 43.87 | **50.31** |
| excursion_mean_s | 0.94 | 0.95 | **0.95** |
| excursions_gt1s_per_10min | 2.33 | 1.33 | **1.83** |
| gathers | 1 | 0.67 | **0.83** |
| goals_conceded | 1.33 | 1.67 | **1.50** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 1 | **0.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.57 | 0.38 | **0.97** |
| hands.hold_mean_s | 1.57 | 0.57 | **1.07** |
| hands.holds | 1 | 0.67 | **0.83** |
| line_dist_at_conceded_shot_mean_m | 2.08 | 2.92 | **2.50** |
| line_dist_max_m | 7.63 | 7.25 | **7.44** |
| line_dist_mean_m | 4.55 | 4.65 | **4.60** |
| parries | 1 | 1.67 | **1.33** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 1.00 | 0.43 | **0.71** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 6.33 | 2.33 | **4.33** |
| rush_per_10min | 6.33 | 2.33 | **4.33** |
| saves | 2 | 2.33 | **2.17** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 16.94 | 19.78 | **18.36** |
| attacking.anchor_dist_m.forward | 23.84 | 23.60 | **23.72** |
| attacking.anchor_dist_m.goalkeeper | 2.20 | 2.25 | **2.22** |
| attacking.anchor_dist_m.midfielder | 15.74 | 16.57 | **16.16** |
| attacking.anchor_dist_shape_m.defender | 14.36 | 14.65 | **14.51** |
| attacking.anchor_dist_shape_m.forward | 17.51 | 18.86 | **18.18** |
| attacking.anchor_dist_shape_m.midfielder | 9.45 | 10.11 | **9.78** |
| attacking.bbox_area_m2 | 1769.7 | 1779.9 | **1774.8** |
| attacking.bbox_depth_m | 39.45 | 38.68 | **39.06** |
| attacking.bbox_width_m | 43.68 | 44.55 | **44.12** |
| attacking.length_m | 39.45 | 38.68 | **39.06** |
| attacking.nearest_mate_mean_m | 11.74 | 11.57 | **11.66** |
| attacking.nearest_mate_p10_m | 5.97 | 5.68 | **5.83** |
| attacking.pct_of_open_play | 48.58 | 51.42 | **50** |
| attacking.stretch_m | 18.55 | 18.65 | **18.60** |
| attacking.width_m | 43.68 | 44.55 | **44.12** |
| defending.anchor_dist_m.defender | 15.77 | 18.37 | **17.07** |
| defending.anchor_dist_m.forward | 26.38 | 25.18 | **25.78** |
| defending.anchor_dist_m.goalkeeper | 2.48 | 2.43 | **2.46** |
| defending.anchor_dist_m.midfielder | 16.67 | 16.73 | **16.70** |
| defending.anchor_dist_shape_m.defender | 14.86 | 15.18 | **15.02** |
| defending.anchor_dist_shape_m.forward | 17.64 | 18.90 | **18.27** |
| defending.anchor_dist_shape_m.midfielder | 9.04 | 9.73 | **9.39** |
| defending.bbox_area_m2 | 1449.0 | 1405.2 | **1427.1** |
| defending.bbox_depth_m | 36.51 | 35.26 | **35.89** |
| defending.bbox_width_m | 37.93 | 37.92 | **37.92** |
| defending.length_m | 36.51 | 35.26 | **35.89** |
| defending.line_x_std_m | 5.38 | 5.10 | **5.24** |
| defending.line_x_variance_m2 | 53.42 | 47.27 | **50.35** |
| defending.nearest_mate_mean_m | 10.72 | 10.48 | **10.60** |
| defending.nearest_mate_p10_m | 5.91 | 5.83 | **5.87** |
| defending.pct_of_open_play | 51.42 | 48.58 | **50** |
| defending.pct_outfield_behind_ball | 69.24 | 72.88 | **71.06** |
| defending.stretch_m | 16.68 | 16.27 | **16.47** |
| defending.swarm2_pct | 0.41 | 0.26 | **0.33** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.93 | 37.92 | **37.92** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 24 | 29.33 | **26.67** |
| counterpress_pct | 59.10 | 52.24 | **55.67** |
| forward_recovery_speed_mps_0_5s | 6.93 | 7.26 | **7.09** |
| forward_sprint_share_0_5s | 64.90 | 69.00 | **66.95** |
| forward_sprint_share_0_5s_7mps | 56.04 | 62.50 | **59.27** |
| forwards_staying_high_mean | 1.64 | 1.54 | **1.59** |
| in_shape_at_turnover_pct | 51.06 | 58.56 | **54.81** |
| mid_recovery_speed_mps_0_5s | 6.41 | 6.58 | **6.49** |
| mid_sprint_share_0_5s | 58.58 | 60.64 | **59.61** |
| mid_sprint_share_0_5s_7mps | 47.95 | 50.09 | **49.02** |
| outfield_stamina_end_permille | 907.3 | 906.5 | **906.9** |
| pct_outfield_behind_ball_at_3s | 70.80 | 75.79 | **73.29** |
| pct_outfield_behind_ball_at_6s | 78.71 | 76.33 | **77.52** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 5.36 | 11.33 | **8.35** |
| time_to_shape_s | 1.05 | 0.87 | **0.96** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 21.62 | 21.66 | **21.64** |
| time_to_shape_static_s | 0.68 | 0.87 | **0.78** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 17.74 | 19.35 | **18.55** |
| cluster_pct | 3.26 | 3.43 | **3.35** |
| depth_m | 38.51 | 38.12 | **38.31** |
| forward_options_mean | 0.58 | 0.50 | **0.54** |
| nearest_option_dist_m | 12.88 | 13.08 | **12.98** |
| open_options_mean | 3.46 | 3.38 | **3.42** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 68.07 | 66.10 | **67.09** |
| passes_completed_tracked | 124 | 124 | **124** |
| release_pass_completed_pct | 16.67 | 23.33 | **20** |
| releases_per_10min | 2.33 | 3.33 | **2.83** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 0.33 | 1 | **0.67** |
| ticks_with_le1_option_pct | 25.36 | 25.56 | **25.46** |
| width_m | 43.33 | 44.57 | **43.95** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.25 | 10.91 | **11.08** |
| accel_gt10_pct | 41.98 | 40.38 | **41.18** |
| accel_mean_mps2 | 11.22 | 10.89 | **11.05** |
| class_time_pct.0 | 6.00 | 6.21 | **6.11** |
| class_time_pct.1 | 2.95 | 2.97 | **2.96** |
| class_time_pct.2 | 68.86 | 69.51 | **69.19** |
| class_time_pct.3 | 22.18 | 21.31 | **21.75** |
| dspeed_max_mps_per_tick | 6.85 | 6.50 | **6.68** |
| heading_change_p95_deg_per_tick_gt3mps | 4.07 | 4.01 | **4.04** |
| heading_change_pct.0_10 | 98.58 | 98.63 | **98.61** |
| heading_change_pct.10_45 | 1.41 | 1.36 | **1.39** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.77 | 6.67 | **6.72** |
| lateral_accel_mean_mps2 | 7.08 | 6.96 | **7.02** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 99.10 | 99.78 | **99.44** |
| side_flips_by_class.0_share_pct | 33.81 | 36.72 | **35.27** |
| side_flips_by_class.1_per_player_min | 33.05 | 29.20 | **31.12** |
| side_flips_by_class.1_share_pct | 5.55 | 5.12 | **5.33** |
| side_flips_by_class.2_per_player_min | 12.20 | 10.90 | **11.55** |
| side_flips_by_class.2_share_pct | 47.78 | 44.83 | **46.31** |
| side_flips_by_class.3_per_player_min | 10.20 | 10.56 | **10.38** |
| side_flips_by_class.3_share_pct | 12.87 | 13.33 | **13.10** |
| side_flips_cause.desired_per_player_min | 6.23 | 6.49 | **6.36** |
| side_flips_cause.filter_per_player_min | 9.64 | 8.81 | **9.22** |
| side_flips_cause.limiter_per_player_min | 0.88 | 0.81 | **0.84** |
| side_flips_cause.sampler_per_player_min | 0.84 | 0.78 | **0.81** |
| side_flips_per_player_min | 17.58 | 16.89 | **17.24** |
| side_flips_schmitt_per_player_min | 37.12 | 36.37 | **36.74** |
| side_flips_speed_ge3_per_player_min | 19.08 | 18.50 | **18.79** |
| side_flips_speed_lt3_per_player_min | 12.10 | 11.00 | **11.55** |
| speed_oscillation_pct | 3.63 | 3.62 | **3.62** |
| turn_rate_mean_deg_per_s | 88.07 | 85.62 | **86.84** |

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
| correction_vel_corrected_p50_mps | 0.32 | 0.33 | **0.33** |
| correction_vel_corrected_p99_mps | 12.31 | 12.11 | **12.21** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 12.58 | 13.33 | **12.95** |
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
| cruise_over72_pct | 42.10 | 42.73 | **42.41** |
| dual_chaser_pct_of_loose | 16.62 | 17.15 | **16.88** |
| dual_chaser_ticks_per_min | 374.6 | 386.3 | **380.4** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.12 | 0.21 | **0.17** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 25 | 22.33 | **23.67** |
| headers_clear | 2.33 | 1 | **1.67** |
| headers_pass | 21.67 | 19.67 | **20.67** |
| headers_shot | 1 | 1.67 | **1.33** |
| jumps_gk | 0.67 | 1 | **0.83** |
| jumps_outfield | 53 | 55.67 | **54.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.06 | 35.89 | 31-46 |
| width_m | 44.12 | 37.92 | 35-48 |
| stretch_m | 18.60 (outside) | 16.47 (outside) | 7-16 |
| nearest_mate_mean_m | 11.66 | 10.60 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.83 | 5.87 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 semi_pro vs professional (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty semi_pro --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `2edfab6ce03076e9` | |
| 5 | `295f7bca4666e472` | |
| 6 | `74457243e159ca37` | |

Match meta (mean over seeds): goals_total = 4.67, open_play_minutes = 10, open_play_pct_of_ticks = 94.71, shots_total = 19, ticks_simulated = 38015.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.67 | 2.33 | **2** |
| goals | 2.33 | 2.33 | **2.33** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 81.27 | 80.68 | **80.97** |
| possession_pct | 50.98 | 49.02 | **50** |
| shots | 7.67 | 11.33 | **9.50** |
| shots_on_target | 3.33 | 5.67 | **4.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 7.67 | 11.33 | **9.50** |
| goals_per_shot | 0.29 | 0.21 | **0.25** |
| mean_distance_m | 11.41 | 12.38 | **11.90** |
| outside_box_pct | 0 | 8.84 | **4.42** |
| penalties | 0 | 0.67 | **0.33** |
| per_10min | 7.67 | 11.33 | **9.50** |
| sot_pct | 45.71 | 50 | **47.86** |
| xg | 1.65 | 2.47 | **2.06** |
| xg_per_10min | 1.65 | 2.47 | **2.06** |
| xg_per_shot | 0.21 | 0.22 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 135.7 | 150.7 | **143.2** |
| clearances_per_10min | 7.67 | 7.33 | **7.50** |
| completion.ground_pct | 89.70 | 93.63 | **91.67** |
| completion.lofted_pct | 32.64 | 35.09 | **33.86** |
| completion.switch_pct | 100 | 0 | **50** |
| completion.through_pct | 91.67 | 90.06 | **90.86** |
| completion_pct | 76.69 | 77.48 | **77.08** |
| forward_share_pct | 69.00 | 64.61 | **66.80** |
| ground_share_pct | 40.49 | 36.77 | **38.63** |
| intercepted_pct | 20.59 | 18.82 | **19.71** |
| lofted_share_pct | 24.05 | 25.39 | **24.72** |
| mean_length_m | 16.11 | 15.88 | **16.00** |
| restart_passes_per_10min | 6.67 | 8.67 | **7.67** |
| switch_share_pct | 0.51 | 0.43 | **0.47** |
| through_share_pct | 35.46 | 37.84 | **36.65** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 25.67 | 22 | **23.83** |
| interceptions_per_10min | 28.33 | 28 | **28.17** |
| tackle_attempts_per_10min | 13.67 | 17.67 | **15.67** |
| tackle_success_pct | 58.71 | 45.12 | **51.91** |
| tackles_won_per_10min | 8.33 | 8 | **8.17** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.33 | 0.38 | **0.36** |
| closing_down_median_s | 0.07 | 0.10 | **0.09** |
| closing_down_unpressed_pct | 52.90 | 52.91 | **52.91** |
| pressure_share_pct | 28.81 | 29.20 | **29.00** |
| receptions_per_10min | 167.7 | 153 | **160.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 4.76 | 4.88 | **4.82** |
| goals_within_10s_per_10min | 0.33 | 0.67 | **0.50** |
| high_turnovers_won_per_10min | 7.33 | 12.33 | **9.83** |
| shot_pct_of_high_turnovers | 31.75 | 36.20 | **33.97** |
| shots_within_10s_per_10min | 2.33 | 4 | **3.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 1.33 | **1.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.67 | 2.33 | **2** |
| fouls.challenge_per_10min | 1.67 | 2.33 | **2** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.67 | 2.33 | **2** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0.67 | **0.33** |
| penalties_conceded | 0.67 | 0 | **0.33** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0 | **0** |
| yellow_cards_per_10min | 0 | 0 | **0** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 14.67 | 14 | **14.33** |
| controlled_player_episodes_per_10min | 101.7 | 100.7 | **101.2** |
| episodes_per_10min | 145 | 145 | **145** |
| initiated_per_10min | 73 | 72 | **72.50** |
| off_ball_episodes_per_10min | 116.3 | 116.3 | **116.3** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 30 | 33.33 | **31.67** |
| catches | 1.33 | 0.67 | **1** |
| claims_non_save | 0.67 | 0.67 | **0.67** |
| dive.count | 5.67 | 3.67 | **4.67** |
| dive.down_max_ticks | 40.67 | 46.33 | **43.50** |
| dive.down_mean_ticks | 22.12 | 32.16 | **27.14** |
| dive.duration_max_ticks | 60.67 | 66.33 | **63.50** |
| dive.duration_mean_ticks | 29.29 | 44.69 | **36.99** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0.67 | **0.50** |
| dive.in_goal_scored_pct | 19.44 | 28.89 | **24.17** |
| dive.live_ball_down.airborne_ticks_per_10min | 54.67 | 56.33 | **55.50** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 61 | 57.67 | **59.33** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 10 | 7.33 | **8.67** |
| dive.live_ball_down_ticks | 71 | 65 | **68** |
| dive.live_ball_down_ticks_per_10min | 71 | 65 | **68** |
| dive.per_10min | 5.67 | 3.67 | **4.67** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 61.40 | 90.53 | **75.97** |
| excursion_mean_s | 0.82 | 1.05 | **0.93** |
| excursions_gt1s_per_10min | 1.67 | 2 | **1.83** |
| gathers | 2 | 1.33 | **1.67** |
| goals_conceded | 2.33 | 2.33 | **2.33** |
| goals_conceded_gk_gt3m_off_line | 1 | 1.67 | **1.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.71 | 1.18 | **1.44** |
| hands.hold_mean_s | 1.88 | 1.14 | **1.51** |
| hands.holds | 1.67 | 1.33 | **1.50** |
| line_dist_at_conceded_shot_mean_m | 2.97 | 4.29 | **3.63** |
| line_dist_max_m | 7.86 | 7.57 | **7.71** |
| line_dist_mean_m | 4.49 | 4.63 | **4.56** |
| parries | 2.33 | 1 | **1.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.69 | 0.99 | **0.84** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.67 | 0 | **0.33** |
| rush_count | 5.33 | 5.67 | **5.50** |
| rush_per_10min | 5.33 | 5.67 | **5.50** |
| saves | 4 | 1.67 | **2.83** |
| tips_over | 0.33 | 0 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.54 | 20.87 | **19.20** |
| attacking.anchor_dist_m.forward | 22.22 | 20.92 | **21.57** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.24 | **2.24** |
| attacking.anchor_dist_m.midfielder | 16.34 | 16.53 | **16.44** |
| attacking.anchor_dist_shape_m.defender | 14.45 | 15.13 | **14.79** |
| attacking.anchor_dist_shape_m.forward | 15.64 | 16.39 | **16.02** |
| attacking.anchor_dist_shape_m.midfielder | 9.24 | 9.67 | **9.45** |
| attacking.bbox_area_m2 | 1786.1 | 1909.7 | **1847.9** |
| attacking.bbox_depth_m | 40.15 | 40.51 | **40.33** |
| attacking.bbox_width_m | 43.22 | 45.76 | **44.49** |
| attacking.length_m | 40.15 | 40.51 | **40.33** |
| attacking.nearest_mate_mean_m | 11.74 | 12.28 | **12.01** |
| attacking.nearest_mate_p10_m | 5.95 | 6.02 | **5.98** |
| attacking.pct_of_open_play | 51.98 | 48.02 | **50** |
| attacking.stretch_m | 18.66 | 19.28 | **18.97** |
| attacking.width_m | 43.22 | 45.76 | **44.49** |
| defending.anchor_dist_m.defender | 15.82 | 19.23 | **17.52** |
| defending.anchor_dist_m.forward | 25.46 | 24.22 | **24.84** |
| defending.anchor_dist_m.goalkeeper | 2.43 | 2.46 | **2.45** |
| defending.anchor_dist_m.midfielder | 16.49 | 17.03 | **16.76** |
| defending.anchor_dist_shape_m.defender | 15.16 | 15.79 | **15.47** |
| defending.anchor_dist_shape_m.forward | 16.52 | 17.32 | **16.92** |
| defending.anchor_dist_shape_m.midfielder | 8.24 | 9.83 | **9.03** |
| defending.bbox_area_m2 | 1396.8 | 1518.4 | **1457.6** |
| defending.bbox_depth_m | 35.96 | 37.07 | **36.52** |
| defending.bbox_width_m | 37.36 | 38.85 | **38.11** |
| defending.length_m | 35.96 | 37.07 | **36.52** |
| defending.line_x_std_m | 4.83 | 5.17 | **5.00** |
| defending.line_x_variance_m2 | 44.55 | 49.06 | **46.81** |
| defending.nearest_mate_mean_m | 10.50 | 10.90 | **10.70** |
| defending.nearest_mate_p10_m | 5.79 | 5.92 | **5.85** |
| defending.pct_of_open_play | 48.02 | 51.98 | **50** |
| defending.pct_outfield_behind_ball | 71.55 | 71.65 | **71.60** |
| defending.stretch_m | 16.24 | 16.93 | **16.59** |
| defending.swarm2_pct | 0.14 | 0 | **0.07** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.36 | 38.85 | **38.11** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 25.67 | 20 | **22.83** |
| counterpress_pct | 54.14 | 54.28 | **54.21** |
| forward_recovery_speed_mps_0_5s | 7.18 | 7.33 | **7.25** |
| forward_sprint_share_0_5s | 68.21 | 70.34 | **69.28** |
| forward_sprint_share_0_5s_7mps | 61.48 | 63.22 | **62.35** |
| forwards_staying_high_mean | 1.49 | 1.49 | **1.49** |
| in_shape_at_turnover_pct | 54.52 | 64.12 | **59.32** |
| mid_recovery_speed_mps_0_5s | 6.67 | 6.52 | **6.59** |
| mid_sprint_share_0_5s | 63.87 | 59.16 | **61.51** |
| mid_sprint_share_0_5s_7mps | 53.67 | 49.65 | **51.66** |
| outfield_stamina_end_permille | 912.4 | 914.1 | **913.2** |
| pct_outfield_behind_ball_at_3s | 73.48 | 72.33 | **72.90** |
| pct_outfield_behind_ball_at_6s | 73.56 | 75.83 | **74.69** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 10.47 | 9.11 | **9.79** |
| time_to_shape_s | 1.09 | 0.98 | **1.04** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 23.47 | 19.35 | **21.41** |
| time_to_shape_static_s | 0.74 | 0.67 | **0.70** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.85 | 18.19 | **18.52** |
| cluster_pct | 3.58 | 4.27 | **3.93** |
| depth_m | 40.17 | 38.60 | **39.38** |
| forward_options_mean | 0.56 | 0.54 | **0.55** |
| nearest_option_dist_m | 13.27 | 13.18 | **13.23** |
| open_options_mean | 3.19 | 3.38 | **3.29** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 66.64 | 64.58 | **65.61** |
| passes_completed_tracked | 104.7 | 118.3 | **111.5** |
| release_pass_completed_pct | 33.33 | 47.78 | **40.56** |
| releases_per_10min | 3.67 | 3.33 | **3.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1 | 0.67 | **0.83** |
| ticks_with_le1_option_pct | 28.14 | 25.19 | **26.67** |
| width_m | 43.12 | 45.52 | **44.32** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.09 | 11.06 | **11.07** |
| accel_gt10_pct | 41.33 | 41.20 | **41.27** |
| accel_mean_mps2 | 11.08 | 11.04 | **11.06** |
| class_time_pct.0 | 6.14 | 5.99 | **6.07** |
| class_time_pct.1 | 2.96 | 2.94 | **2.95** |
| class_time_pct.2 | 69.77 | 69.29 | **69.53** |
| class_time_pct.3 | 21.13 | 21.77 | **21.45** |
| dspeed_max_mps_per_tick | 6.40 | 6.81 | **6.61** |
| heading_change_p95_deg_per_tick_gt3mps | 4.03 | 4.08 | **4.06** |
| heading_change_pct.0_10 | 98.64 | 98.56 | **98.60** |
| heading_change_pct.10_45 | 1.36 | 1.43 | **1.39** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 5.86 | 6.73 | **6.30** |
| lateral_accel_mean_mps2 | 6.92 | 6.96 | **6.94** |
| reversals_per_player_min | 0.01 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 88.91 | 101.0 | **94.97** |
| side_flips_by_class.0_share_pct | 34.44 | 36.35 | **35.39** |
| side_flips_by_class.1_per_player_min | 32.96 | 29.66 | **31.31** |
| side_flips_by_class.1_share_pct | 6.18 | 5.21 | **5.70** |
| side_flips_by_class.2_per_player_min | 10.68 | 10.86 | **10.77** |
| side_flips_by_class.2_share_pct | 47.04 | 45.20 | **46.12** |
| side_flips_by_class.3_per_player_min | 9.21 | 10.12 | **9.67** |
| side_flips_by_class.3_share_pct | 12.35 | 13.24 | **12.79** |
| side_flips_cause.desired_per_player_min | 5.81 | 6.18 | **6.00** |
| side_flips_cause.filter_per_player_min | 8.43 | 8.93 | **8.68** |
| side_flips_cause.limiter_per_player_min | 0.82 | 0.80 | **0.81** |
| side_flips_cause.sampler_per_player_min | 0.78 | 0.72 | **0.75** |
| side_flips_per_player_min | 15.83 | 16.64 | **16.24** |
| side_flips_schmitt_per_player_min | 34.47 | 35.03 | **34.75** |
| side_flips_speed_ge3_per_player_min | 17.70 | 18.30 | **18.00** |
| side_flips_speed_lt3_per_player_min | 9.26 | 10.71 | **9.98** |
| speed_oscillation_pct | 3.52 | 3.62 | **3.57** |
| turn_rate_mean_deg_per_s | 85.91 | 86.48 | **86.20** |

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
| correction_vel_corrected_p50_mps | 0.35 | 0.37 | **0.36** |
| correction_vel_corrected_p99_mps | 11.80 | 11.31 | **11.56** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 13.31 | 12.24 | **12.78** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.03 | 0.04 | **0.03** |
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
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 0.11 | 0.11 | **0.11** |
| depth.mean_cm | 0.27 | 0.27 | **0.27** |
| depth.onset_closing_speed_mean_mps | 0.16 | 0.16 | **0.16** |
| depth.onset_closing_speed_shallow_mean_mps | 0.16 | 0.16 | **0.16** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 42.73 | 42.90 | **42.81** |
| dual_chaser_pct_of_loose | 16.96 | 15.08 | **16.02** |
| dual_chaser_ticks_per_min | 379.0 | 337.5 | **358.3** |
| engagers3_pct_of_carrier_ticks | 0.12 | 0.02 | **0.07** |
| engagers3_ticks_per_min | 0.77 | 0.20 | **0.48** |
| mark_steal_per_defender_min | 0.32 | 0.21 | **0.26** |
| max_simultaneous_chasers | 5 | 3.67 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 21.67 | 22.67 | **22.17** |
| headers_clear | 1 | 0.33 | **0.67** |
| headers_pass | 19 | 19.33 | **19.17** |
| headers_shot | 1.67 | 3 | **2.33** |
| jumps_gk | 3.33 | 3.33 | **3.33** |
| jumps_outfield | 51.33 | 47.67 | **49.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.33 | 36.52 | 31-46 |
| width_m | 44.49 | 38.11 | 35-48 |
| stretch_m | 18.97 (outside) | 16.59 (outside) | 7-16 |
| nearest_mate_mean_m | 12.01 | 10.70 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.98 | 5.85 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 world_class vs professional (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty world_class --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `0d196de82b6c4646` | |
| 5 | `94ff196469867afd` | |
| 6 | `cc57c60bb43b6d44` | |

Match meta (mean over seeds): goals_total = 2.33, open_play_minutes = 10, open_play_pct_of_ticks = 96.72, shots_total = 11, ticks_simulated = 37223.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 0.67 | **0.83** |
| goals | 1.33 | 1 | **1.17** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 78.38 | 82.07 | **80.23** |
| possession_pct | 50.43 | 49.57 | **50** |
| shots | 6.67 | 4.33 | **5.50** |
| shots_on_target | 3.67 | 2 | **2.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 6.67 | 4.33 | **5.50** |
| goals_per_shot | 0.20 | 0.21 | **0.20** |
| mean_distance_m | 10.68 | 13.16 | **11.92** |
| outside_box_pct | 0 | 0 | **0** |
| penalties | 0 | 0 | **0** |
| per_10min | 6.67 | 4.33 | **5.50** |
| sot_pct | 53.21 | 41.27 | **47.24** |
| xg | 1.32 | 0.69 | **1.01** |
| xg_per_10min | 1.32 | 0.69 | **1.01** |
| xg_per_shot | 0.20 | 0.15 | **0.18** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 177.7 | 158.3 | **168** |
| clearances_per_10min | 5 | 4.67 | **4.83** |
| completion.ground_pct | 90.41 | 94.23 | **92.32** |
| completion.lofted_pct | 34.34 | 30.45 | **32.39** |
| completion.through_pct | 87.27 | 90.09 | **88.68** |
| completion_pct | 74.47 | 76.88 | **75.68** |
| forward_share_pct | 62.65 | 65.47 | **64.06** |
| ground_share_pct | 40.83 | 38.73 | **39.78** |
| intercepted_pct | 21.94 | 21.21 | **21.58** |
| lofted_share_pct | 26.51 | 24.84 | **25.68** |
| mean_length_m | 15.75 | 16.10 | **15.93** |
| restart_passes_per_10min | 4.67 | 8.67 | **6.67** |
| switch_share_pct | 0 | 0 | **0** |
| through_share_pct | 32.66 | 36.43 | **34.54** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 26.67 | 27.33 | **27** |
| interceptions_per_10min | 33.67 | 39 | **36.33** |
| tackle_attempts_per_10min | 24.33 | 16 | **20.17** |
| tackle_success_pct | 76.02 | 38.80 | **57.41** |
| tackles_won_per_10min | 18.33 | 6.33 | **12.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.35 | 0.29 | **0.32** |
| closing_down_median_s | 0.05 | 0.01 | **0.03** |
| closing_down_unpressed_pct | 53.26 | 56.44 | **54.85** |
| pressure_share_pct | 22.45 | 27.29 | **24.87** |
| receptions_per_10min | 180.7 | 188.7 | **184.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 8.82 | 2.08 | **5.45** |
| goals_within_10s_per_10min | 1 | 0.33 | **0.67** |
| high_turnovers_won_per_10min | 12 | 12 | **12** |
| shot_pct_of_high_turnovers | 24.56 | 13.10 | **18.83** |
| shots_within_10s_per_10min | 3.67 | 1.67 | **2.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.67 | **0.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 0.67 | **0.83** |
| fouls.challenge_per_10min | 0.67 | 0.67 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1 | 0.67 | **0.83** |
| fouls_per_yellow | NaN | 2 | **2** |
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
| carrier_episodes_per_10min | 13.67 | 15.67 | **14.67** |
| controlled_player_episodes_per_10min | 94.33 | 97.33 | **95.83** |
| episodes_per_10min | 131.7 | 131.7 | **131.7** |
| initiated_per_10min | 66.33 | 65.33 | **65.83** |
| off_ball_episodes_per_10min | 102.3 | 102.3 | **102.3** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 55.56 | 45 | **50.28** |
| catches | 1.67 | 1.67 | **1.67** |
| claims_non_save | 0 | 0 | **0** |
| dive.count | 3.33 | 4.67 | **4** |
| dive.down_max_ticks | 31 | 44.67 | **37.83** |
| dive.down_mean_ticks | 20.96 | 21.21 | **21.08** |
| dive.duration_max_ticks | 41.67 | 72.33 | **57** |
| dive.duration_mean_ticks | 28.16 | 41.58 | **34.87** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 1.33 | **0.67** |
| dive.in_goal_scored_pct | 13.33 | 4.17 | **8.75** |
| dive.live_ball_down.airborne_ticks_per_10min | 34.33 | 71.33 | **52.83** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 40.67 | 77.67 | **59.17** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0.67 | 0 | **0.33** |
| dive.live_ball_down.scramble_ticks_per_10min | 9.67 | 15 | **12.33** |
| dive.live_ball_down_ticks | 51 | 92.67 | **71.83** |
| dive.live_ball_down_ticks_per_10min | 51 | 92.67 | **71.83** |
| dive.per_10min | 3.33 | 4.67 | **4** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 52.22 | 81.17 | **66.69** |
| excursion_mean_s | 1.03 | 1.18 | **1.10** |
| excursions_gt1s_per_10min | 1.67 | 3.33 | **2.50** |
| gathers | 1.67 | 1.67 | **1.67** |
| goals_conceded | 1 | 1.33 | **1.17** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 0.33 | **0.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.16 | 2.43 | **1.79** |
| hands.hold_mean_s | 1.17 | 2.26 | **1.71** |
| hands.holds | 1.67 | 1.67 | **1.67** |
| line_dist_at_conceded_shot_mean_m | 2.15 | 2.50 | **2.32** |
| line_dist_max_m | 7.49 | 7.84 | **7.66** |
| line_dist_mean_m | 4.61 | 4.59 | **4.60** |
| parries | 0.33 | 2 | **1.17** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.80 | 1.12 | **0.96** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 4.33 | 5 | **4.67** |
| rush_per_10min | 4.33 | 5 | **4.67** |
| saves | 2.33 | 3.67 | **3** |
| tips_over | 0.33 | 0 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.37 | 18.99 | **19.18** |
| attacking.anchor_dist_m.forward | 25.05 | 23.02 | **24.04** |
| attacking.anchor_dist_m.goalkeeper | 2.23 | 2.25 | **2.24** |
| attacking.anchor_dist_m.midfielder | 16.58 | 15.66 | **16.12** |
| attacking.anchor_dist_shape_m.defender | 16.18 | 15.08 | **15.63** |
| attacking.anchor_dist_shape_m.forward | 19.49 | 18.49 | **18.99** |
| attacking.anchor_dist_shape_m.midfielder | 10.45 | 9.37 | **9.91** |
| attacking.bbox_area_m2 | 1759.5 | 1799.4 | **1779.5** |
| attacking.bbox_depth_m | 39.46 | 39.16 | **39.31** |
| attacking.bbox_width_m | 43.53 | 44.54 | **44.04** |
| attacking.length_m | 39.46 | 39.16 | **39.31** |
| attacking.nearest_mate_mean_m | 11.73 | 11.68 | **11.71** |
| attacking.nearest_mate_p10_m | 5.92 | 5.89 | **5.90** |
| attacking.pct_of_open_play | 50.94 | 49.06 | **50** |
| attacking.stretch_m | 18.60 | 18.72 | **18.66** |
| attacking.width_m | 43.53 | 44.54 | **44.04** |
| defending.anchor_dist_m.defender | 17.67 | 18.61 | **18.14** |
| defending.anchor_dist_m.forward | 26.36 | 25.52 | **25.94** |
| defending.anchor_dist_m.goalkeeper | 2.48 | 2.48 | **2.48** |
| defending.anchor_dist_m.midfielder | 16.28 | 16.38 | **16.33** |
| defending.anchor_dist_shape_m.defender | 16.46 | 16.01 | **16.24** |
| defending.anchor_dist_shape_m.forward | 19.66 | 19.49 | **19.57** |
| defending.anchor_dist_shape_m.midfielder | 10.03 | 9.36 | **9.69** |
| defending.bbox_area_m2 | 1500.7 | 1410.5 | **1455.6** |
| defending.bbox_depth_m | 37.65 | 35.61 | **36.63** |
| defending.bbox_width_m | 38.39 | 37.98 | **38.19** |
| defending.length_m | 37.65 | 35.61 | **36.63** |
| defending.line_x_std_m | 5.59 | 4.94 | **5.27** |
| defending.line_x_variance_m2 | 53.04 | 42.55 | **47.79** |
| defending.nearest_mate_mean_m | 10.85 | 10.45 | **10.65** |
| defending.nearest_mate_p10_m | 5.85 | 5.76 | **5.80** |
| defending.pct_of_open_play | 49.06 | 50.94 | **50** |
| defending.pct_outfield_behind_ball | 71.98 | 70.00 | **70.99** |
| defending.stretch_m | 16.86 | 16.25 | **16.56** |
| defending.swarm2_pct | 1.33 | 0.13 | **0.73** |
| defending.swarm3_pct | 0 | 0.01 | **0.01** |
| defending.width_m | 38.39 | 37.98 | **38.19** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 26.67 | 34 | **30.33** |
| counterpress_pct | 70.12 | 55.65 | **62.88** |
| forward_recovery_speed_mps_0_5s | 7.18 | 7.14 | **7.16** |
| forward_sprint_share_0_5s | 67.87 | 67.14 | **67.51** |
| forward_sprint_share_0_5s_7mps | 61.06 | 60.11 | **60.59** |
| forwards_staying_high_mean | 1.40 | 1.49 | **1.44** |
| in_shape_at_turnover_pct | 62.54 | 56.28 | **59.41** |
| mid_recovery_speed_mps_0_5s | 6.53 | 6.66 | **6.60** |
| mid_sprint_share_0_5s | 60.66 | 61.79 | **61.22** |
| mid_sprint_share_0_5s_7mps | 51.58 | 52.54 | **52.06** |
| outfield_stamina_end_permille | 897.3 | 890.1 | **893.7** |
| pct_outfield_behind_ball_at_3s | 74.60 | 70.21 | **72.40** |
| pct_outfield_behind_ball_at_6s | 79.89 | 76.87 | **78.38** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 15.02 | 9.78 | **12.40** |
| time_to_shape_s | 0.77 | 1.08 | **0.93** |
| time_to_shape_static_capped_pct | 0 | 0.95 | **0.48** |
| time_to_shape_static_excluded_pct | 28.21 | 21.53 | **24.87** |
| time_to_shape_static_s | 0.48 | 0.86 | **0.67** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 17.42 | 16.80 | **17.11** |
| cluster_pct | 5.81 | 4.73 | **5.27** |
| depth_m | 38.54 | 38.09 | **38.31** |
| forward_options_mean | 0.49 | 0.67 | **0.58** |
| nearest_option_dist_m | 13.48 | 12.82 | **13.15** |
| open_options_mean | 3.27 | 3.74 | **3.50** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 67.06 | 71.31 | **69.19** |
| passes_completed_tracked | 131.7 | 122 | **126.8** |
| release_pass_completed_pct | 20 | 30.56 | **25.28** |
| releases_per_10min | 4 | 4 | **4** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1 | 0.67 | **0.83** |
| ticks_with_le1_option_pct | 28.77 | 20.55 | **24.66** |
| width_m | 42.51 | 43.91 | **43.21** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.24 | 11.29 | **11.27** |
| accel_gt10_pct | 42.09 | 42.12 | **42.11** |
| accel_mean_mps2 | 11.23 | 11.24 | **11.23** |
| class_time_pct.0 | 6.31 | 6.30 | **6.31** |
| class_time_pct.1 | 3.16 | 2.91 | **3.03** |
| class_time_pct.2 | 69.57 | 71.32 | **70.44** |
| class_time_pct.3 | 20.97 | 19.47 | **20.22** |
| dspeed_max_mps_per_tick | 6.67 | 6.38 | **6.53** |
| heading_change_p95_deg_per_tick_gt3mps | 4.07 | 4.11 | **4.09** |
| heading_change_pct.0_10 | 98.63 | 98.60 | **98.62** |
| heading_change_pct.10_45 | 1.37 | 1.39 | **1.38** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.64 | 6.79 | **6.71** |
| lateral_accel_mean_mps2 | 7.12 | 7.18 | **7.15** |
| reversals_per_player_min | 0.00 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 98.94 | 97.14 | **98.04** |
| side_flips_by_class.0_share_pct | 35.48 | 35.34 | **35.41** |
| side_flips_by_class.1_per_player_min | 35.99 | 37.12 | **36.56** |
| side_flips_by_class.1_share_pct | 6.43 | 6.24 | **6.33** |
| side_flips_by_class.2_per_player_min | 11.44 | 11.13 | **11.28** |
| side_flips_by_class.2_share_pct | 45.17 | 45.87 | **45.52** |
| side_flips_by_class.3_per_player_min | 10.85 | 11.17 | **11.01** |
| side_flips_by_class.3_share_pct | 12.92 | 12.56 | **12.74** |
| side_flips_cause.desired_per_player_min | 6.61 | 6.26 | **6.44** |
| side_flips_cause.filter_per_player_min | 9.36 | 9.39 | **9.38** |
| side_flips_cause.limiter_per_player_min | 0.85 | 0.80 | **0.82** |
| side_flips_cause.sampler_per_player_min | 0.78 | 0.86 | **0.82** |
| side_flips_per_player_min | 17.61 | 17.31 | **17.46** |
| side_flips_schmitt_per_player_min | 36.19 | 35.84 | **36.02** |
| side_flips_speed_ge3_per_player_min | 19.44 | 18.68 | **19.06** |
| side_flips_speed_lt3_per_player_min | 10.32 | 11.69 | **11.00** |
| speed_oscillation_pct | 3.53 | 3.56 | **3.54** |
| turn_rate_mean_deg_per_s | 86.25 | 87.02 | **86.63** |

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
| correction_vel_corrected_p50_mps | 0.31 | 0.34 | **0.32** |
| correction_vel_corrected_p99_mps | 10.21 | 13.16 | **11.69** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 12.60 | 14.25 | **13.42** |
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
| cruise_over72_pct | 45.65 | 45.93 | **45.79** |
| dual_chaser_pct_of_loose | 16.47 | 16.81 | **16.64** |
| dual_chaser_ticks_per_min | 383.9 | 391.5 | **387.7** |
| engagers3_pct_of_carrier_ticks | 0.02 | 0.11 | **0.07** |
| engagers3_ticks_per_min | 0.17 | 0.80 | **0.48** |
| mark_steal_per_defender_min | 0.15 | 0.08 | **0.11** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 27.33 | 24.33 | **25.83** |
| headers_clear | 0.67 | 0.33 | **0.50** |
| headers_pass | 24.67 | 22.67 | **23.67** |
| headers_shot | 2 | 1.33 | **1.67** |
| jumps_gk | 1.67 | 4.33 | **3** |
| jumps_outfield | 57.67 | 59.33 | **58.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.31 | 36.63 | 31-46 |
| width_m | 44.04 | 38.19 | 35-48 |
| stretch_m | 18.66 (outside) | 16.56 (outside) | 7-16 |
| nearest_mate_mean_m | 11.71 | 10.65 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.90 | 5.80 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 professional vs world_class (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty professional --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `6d4303ae69934090` | |
| 5 | `fa7878bf78a8aac4` | |
| 6 | `64f610617588a479` | |

Match meta (mean over seeds): goals_total = 3.33, open_play_minutes = 10, open_play_pct_of_ticks = 95.52, shots_total = 11, ticks_simulated = 37689.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.67 | 1.33 | **1.50** |
| goals | 1 | 2.33 | **1.67** |
| offsides | 0.33 | 0.67 | **0.50** |
| passes_completed_pct | 79.80 | 76.43 | **78.11** |
| possession_pct | 53.87 | 46.13 | **50** |
| shots | 4.33 | 6.67 | **5.50** |
| shots_on_target | 2.33 | 3.67 | **3** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 4.33 | 6.67 | **5.50** |
| goals_per_shot | 0.23 | 0.38 | **0.31** |
| mean_distance_m | 12.73 | 12.64 | **12.69** |
| outside_box_pct | 6.67 | 4.76 | **5.71** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 4.33 | 6.67 | **5.50** |
| sot_pct | 55 | 57.62 | **56.31** |
| xg | 0.64 | 1.47 | **1.05** |
| xg_per_10min | 0.64 | 1.47 | **1.05** |
| xg_per_shot | 0.15 | 0.22 | **0.18** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 157.7 | 178.3 | **168** |
| clearances_per_10min | 6 | 5.33 | **5.67** |
| completion.ground_pct | 92.53 | 88.31 | **90.42** |
| completion.lofted_pct | 31.21 | 25.23 | **28.22** |
| completion.switch_pct | 0 | 50 | **25** |
| completion.through_pct | 88.08 | 86.61 | **87.35** |
| completion_pct | 74.96 | 72.33 | **73.65** |
| forward_share_pct | 60.95 | 62.69 | **61.82** |
| ground_share_pct | 36.79 | 43.76 | **40.27** |
| intercepted_pct | 21.28 | 22.67 | **21.97** |
| lofted_share_pct | 25.94 | 24.82 | **25.38** |
| mean_length_m | 15.64 | 15.89 | **15.76** |
| restart_passes_per_10min | 12.33 | 5.33 | **8.83** |
| switch_share_pct | 0.22 | 0.55 | **0.38** |
| through_share_pct | 37.28 | 31.42 | **34.35** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 28.33 | 27.33 | **27.83** |
| interceptions_per_10min | 40.33 | 33.33 | **36.83** |
| tackle_attempts_per_10min | 14.33 | 30 | **22.17** |
| tackle_success_pct | 59.40 | 77.87 | **68.64** |
| tackles_won_per_10min | 8.67 | 23.33 | **16** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.29 | 0.39 | **0.34** |
| closing_down_median_s | 0 | 0.09 | **0.04** |
| closing_down_unpressed_pct | 56.83 | 48.48 | **52.65** |
| pressure_share_pct | 25.85 | 29.92 | **27.89** |
| receptions_per_10min | 191 | 181 | **186** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 5.59 | 6.13 | **5.86** |
| goals_within_10s_per_10min | 0.67 | 1 | **0.83** |
| high_turnovers_won_per_10min | 13.33 | 16.33 | **14.83** |
| shot_pct_of_high_turnovers | 15.36 | 18.50 | **16.93** |
| shots_within_10s_per_10min | 2 | 3 | **2.50** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 0.67 | **0.83** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.67 | 1.33 | **1.50** |
| fouls.challenge_per_10min | 0.67 | 0.67 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.impeding_per_10min | 0.67 | 0.33 | **0.50** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.67 | 1.33 | **1.50** |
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
| carrier_episodes_per_10min | 17.33 | 13.67 | **15.50** |
| controlled_player_episodes_per_10min | 103 | 102.7 | **102.8** |
| episodes_per_10min | 148.3 | 148.3 | **148.3** |
| initiated_per_10min | 69 | 79.33 | **74.17** |
| off_ball_episodes_per_10min | 117.3 | 117.3 | **117.3** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 53.33 | 27.78 | **40.56** |
| catches | 1.67 | 0.67 | **1.17** |
| claims_non_save | 1 | 0.33 | **0.67** |
| dive.count | 3 | 3 | **3** |
| dive.down_max_ticks | 36.67 | 38.67 | **37.67** |
| dive.down_mean_ticks | 22.56 | 22 | **22.28** |
| dive.duration_max_ticks | 48.33 | 53.67 | **51** |
| dive.duration_mean_ticks | 31.92 | 38.11 | **35.01** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0.33 | **0.33** |
| dive.in_goal_scored_pct | 52.78 | 33.33 | **43.06** |
| dive.live_ball_down.airborne_ticks_per_10min | 24.33 | 34.67 | **29.50** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 25 | 45.67 | **35.33** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 1 | 2 | **1.50** |
| dive.live_ball_down_ticks | 26 | 47.67 | **36.83** |
| dive.live_ball_down_ticks_per_10min | 26 | 47.67 | **36.83** |
| dive.per_10min | 3 | 3 | **3** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 69.58 | 70.67 | **70.12** |
| excursion_mean_s | 1.31 | 0.88 | **1.09** |
| excursions_gt1s_per_10min | 3 | 1.33 | **2.17** |
| gathers | 2.67 | 1 | **1.83** |
| goals_conceded | 2.33 | 1 | **1.67** |
| goals_conceded_gk_gt3m_off_line | 1.67 | 1 | **1.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.27 | 1.27 | **1.27** |
| hands.hold_mean_s | 0.74 | 1.27 | **1.01** |
| hands.holds | 2.33 | 1 | **1.67** |
| line_dist_at_conceded_shot_mean_m | 4.20 | 5.27 | **4.74** |
| line_dist_max_m | 10.29 | 7.98 | **9.13** |
| line_dist_mean_m | 4.56 | 4.61 | **4.59** |
| parries | 1 | 1 | **1** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 1.21 | 0.84 | **1.02** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 5.67 | 5.67 | **5.67** |
| rush_per_10min | 5.67 | 5.67 | **5.67** |
| saves | 2.67 | 2.33 | **2.50** |
| tips_over | 0 | 0.67 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.76 | 21.03 | **19.40** |
| attacking.anchor_dist_m.forward | 23.97 | 22.70 | **23.34** |
| attacking.anchor_dist_m.goalkeeper | 2.26 | 2.24 | **2.25** |
| attacking.anchor_dist_m.midfielder | 17.09 | 16.99 | **17.04** |
| attacking.anchor_dist_shape_m.defender | 14.22 | 16.97 | **15.59** |
| attacking.anchor_dist_shape_m.forward | 19.31 | 17.45 | **18.38** |
| attacking.anchor_dist_shape_m.midfielder | 11.12 | 10.19 | **10.66** |
| attacking.bbox_area_m2 | 1766.5 | 1782.7 | **1774.6** |
| attacking.bbox_depth_m | 39.41 | 38.69 | **39.05** |
| attacking.bbox_width_m | 43.76 | 44.70 | **44.23** |
| attacking.length_m | 39.41 | 38.69 | **39.05** |
| attacking.nearest_mate_mean_m | 11.64 | 11.72 | **11.68** |
| attacking.nearest_mate_p10_m | 5.99 | 5.60 | **5.80** |
| attacking.pct_of_open_play | 49.93 | 50.07 | **50** |
| attacking.stretch_m | 18.59 | 18.63 | **18.61** |
| attacking.width_m | 43.76 | 44.70 | **44.23** |
| defending.anchor_dist_m.defender | 17.04 | 19.20 | **18.12** |
| defending.anchor_dist_m.forward | 27.72 | 23.74 | **25.73** |
| defending.anchor_dist_m.goalkeeper | 2.52 | 2.48 | **2.50** |
| defending.anchor_dist_m.midfielder | 18.36 | 16.91 | **17.64** |
| defending.anchor_dist_shape_m.defender | 15.32 | 17.15 | **16.24** |
| defending.anchor_dist_shape_m.forward | 20.72 | 17.68 | **19.20** |
| defending.anchor_dist_shape_m.midfielder | 11.56 | 10.28 | **10.92** |
| defending.bbox_area_m2 | 1426.8 | 1441.4 | **1434.1** |
| defending.bbox_depth_m | 36.35 | 35.66 | **36.01** |
| defending.bbox_width_m | 37.85 | 38.79 | **38.32** |
| defending.length_m | 36.35 | 35.66 | **36.01** |
| defending.line_x_std_m | 5.26 | 5.45 | **5.36** |
| defending.line_x_variance_m2 | 48.64 | 50.25 | **49.45** |
| defending.nearest_mate_mean_m | 10.51 | 10.32 | **10.41** |
| defending.nearest_mate_p10_m | 5.91 | 5.09 | **5.50** |
| defending.pct_of_open_play | 50.07 | 49.93 | **50** |
| defending.pct_outfield_behind_ball | 72.18 | 68.57 | **70.37** |
| defending.stretch_m | 16.47 | 16.43 | **16.45** |
| defending.swarm2_pct | 0.31 | 2.53 | **1.42** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.85 | 38.79 | **38.32** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 39.33 | 30.67 | **35** |
| counterpress_pct | 60.17 | 68.61 | **64.39** |
| forward_recovery_speed_mps_0_5s | 7.19 | 7.00 | **7.10** |
| forward_sprint_share_0_5s | 68.10 | 64.60 | **66.35** |
| forward_sprint_share_0_5s_7mps | 60.35 | 56.63 | **58.49** |
| forwards_staying_high_mean | 1.55 | 1.32 | **1.43** |
| in_shape_at_turnover_pct | 64.49 | 58.18 | **61.33** |
| mid_recovery_speed_mps_0_5s | 6.59 | 6.45 | **6.52** |
| mid_sprint_share_0_5s | 61.00 | 58.35 | **59.68** |
| mid_sprint_share_0_5s_7mps | 52.10 | 48.46 | **50.28** |
| outfield_stamina_end_permille | 888.6 | 889.8 | **889.2** |
| pct_outfield_behind_ball_at_3s | 74.90 | 70.49 | **72.69** |
| pct_outfield_behind_ball_at_6s | 75.11 | 80.74 | **77.93** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 11.88 | 21.74 | **16.81** |
| time_to_shape_s | 0.68 | 0.97 | **0.82** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 18.65 | 27.29 | **22.97** |
| time_to_shape_static_s | 0.61 | 0.77 | **0.69** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.19 | 16.49 | **17.84** |
| cluster_pct | 3.27 | 5.99 | **4.63** |
| depth_m | 38.77 | 37.44 | **38.11** |
| forward_options_mean | 0.46 | 0.54 | **0.50** |
| nearest_option_dist_m | 13.13 | 13.35 | **13.24** |
| open_options_mean | 3.04 | 3.52 | **3.28** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 67.46 | 70.50 | **68.98** |
| passes_completed_tracked | 118.7 | 129 | **123.8** |
| release_pass_completed_pct | 16.67 | 31.11 | **23.89** |
| releases_per_10min | 4 | 4 | **4** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1 | 0.33 | **0.67** |
| ticks_with_le1_option_pct | 28.83 | 24.16 | **26.49** |
| width_m | 43.36 | 43.96 | **43.66** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.44 | 11.35 | **11.39** |
| accel_gt10_pct | 42.76 | 42.39 | **42.58** |
| accel_mean_mps2 | 11.39 | 11.33 | **11.36** |
| class_time_pct.0 | 6.30 | 6.26 | **6.28** |
| class_time_pct.1 | 2.94 | 3.58 | **3.26** |
| class_time_pct.2 | 70.45 | 70.05 | **70.25** |
| class_time_pct.3 | 20.31 | 20.11 | **20.21** |
| dspeed_max_mps_per_tick | 6.52 | 6.88 | **6.70** |
| heading_change_p95_deg_per_tick_gt3mps | 4.08 | 4.07 | **4.08** |
| heading_change_pct.0_10 | 98.64 | 98.62 | **98.63** |
| heading_change_pct.10_45 | 1.35 | 1.37 | **1.36** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.76 | 7.05 | **6.90** |
| lateral_accel_mean_mps2 | 7.20 | 7.08 | **7.14** |
| reversals_per_player_min | 0.00 | 0.01 | **0.00** |
| side_flips_by_class.0_per_player_min | 98.14 | 101.2 | **99.65** |
| side_flips_by_class.0_share_pct | 34.64 | 35.72 | **35.18** |
| side_flips_by_class.1_per_player_min | 39.25 | 36.61 | **37.93** |
| side_flips_by_class.1_share_pct | 6.48 | 7.34 | **6.91** |
| side_flips_by_class.2_per_player_min | 11.78 | 10.97 | **11.38** |
| side_flips_by_class.2_share_pct | 46.47 | 43.40 | **44.94** |
| side_flips_by_class.3_per_player_min | 10.92 | 11.94 | **11.43** |
| side_flips_by_class.3_share_pct | 12.41 | 13.53 | **12.97** |
| side_flips_cause.desired_per_player_min | 6.60 | 6.25 | **6.43** |
| side_flips_cause.filter_per_player_min | 9.48 | 9.70 | **9.59** |
| side_flips_cause.limiter_per_player_min | 0.96 | 0.85 | **0.90** |
| side_flips_cause.sampler_per_player_min | 0.82 | 0.93 | **0.88** |
| side_flips_per_player_min | 17.86 | 17.72 | **17.79** |
| side_flips_schmitt_per_player_min | 37.85 | 36.92 | **37.38** |
| side_flips_speed_ge3_per_player_min | 19.31 | 19.14 | **19.22** |
| side_flips_speed_lt3_per_player_min | 11.99 | 11.97 | **11.98** |
| speed_oscillation_pct | 3.51 | 3.63 | **3.57** |
| turn_rate_mean_deg_per_s | 87.13 | 85.89 | **86.51** |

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
| correction_vel_corrected_p50_mps | 0.31 | 0.31 | **0.31** |
| correction_vel_corrected_p99_mps | 13.06 | 11.46 | **12.26** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 14.12 | 14.25 | **14.18** |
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
| teammate.depth_mean_m | 0.03 | 0 | **0.02** |
| teammate.events_per_min | 0.07 | 0 | **0.03** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.07 | 0 | **0.03** |
| teammate.ticks_per_min | 0.10 | 0 | **0.05** |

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
| cruise_over72_pct | 45.13 | 46.70 | **45.92** |
| dual_chaser_pct_of_loose | 16.22 | 17.49 | **16.86** |
| dual_chaser_ticks_per_min | 372.1 | 400.6 | **386.3** |
| engagers3_pct_of_carrier_ticks | 0 | 0.22 | **0.11** |
| engagers3_ticks_per_min | 0 | 1.53 | **0.77** |
| mark_steal_per_defender_min | 0.20 | 0.10 | **0.15** |
| max_simultaneous_chasers | 3.67 | 5 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 21.67 | 22.67 | **22.17** |
| headers_clear | 0.33 | 0 | **0.17** |
| headers_pass | 19.67 | 20.67 | **20.17** |
| headers_shot | 1.67 | 2 | **1.83** |
| jumps_gk | 2 | 2 | **2** |
| jumps_outfield | 56.67 | 59.67 | **58.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.05 | 36.01 | 31-46 |
| width_m | 44.23 | 38.32 | 35-48 |
| stretch_m | 18.61 (outside) | 16.45 (outside) | 7-16 |
| nearest_mate_mean_m | 11.68 | 10.41 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.80 | 5.50 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 legendary vs world_class (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty legendary --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `09b873a1d85035c7` | |
| 5 | `db59eaf5435167d6` | |
| 6 | `724189d8375f7905` | |

Match meta (mean over seeds): goals_total = 0.33, open_play_minutes = 10, open_play_pct_of_ticks = 98.23, shots_total = 6.33, ticks_simulated = 36649.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 2.33 | 0.67 | **1.50** |
| goals | 0 | 0.33 | **0.17** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 79.35 | 78.28 | **78.82** |
| possession_pct | 48.01 | 51.99 | **50** |
| shots | 3.33 | 3 | **3.17** |
| shots_on_target | 1 | 1.67 | **1.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 3.33 | 3 | **3.17** |
| goals_per_shot | 0 | 0.11 | **0.06** |
| mean_distance_m | 14.00 | 12.92 | **13.46** |
| outside_box_pct | 0 | 0 | **0** |
| penalties | 0 | 0 | **0** |
| per_10min | 3.33 | 3 | **3.17** |
| sot_pct | 24.44 | 55.56 | **40.00** |
| xg | 0.48 | 0.52 | **0.50** |
| xg_per_10min | 0.48 | 0.52 | **0.50** |
| xg_per_shot | 0.13 | 0.17 | **0.15** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 186.7 | 169.3 | **178** |
| clearances_per_10min | 5 | 3 | **4** |
| completion.ground_pct | 88.13 | 89.44 | **88.79** |
| completion.lofted_pct | 22.90 | 28.49 | **25.69** |
| completion.switch_pct | 50 | 100 | **75** |
| completion.through_pct | 95.95 | 90.68 | **93.32** |
| completion_pct | 74.43 | 73.47 | **73.95** |
| forward_share_pct | 56.27 | 59.05 | **57.66** |
| ground_share_pct | 44.04 | 39.00 | **41.52** |
| intercepted_pct | 22.38 | 21.51 | **21.94** |
| lofted_share_pct | 25.14 | 26.48 | **25.81** |
| mean_length_m | 15.28 | 16.34 | **15.81** |
| restart_passes_per_10min | 6 | 7.33 | **6.67** |
| switch_share_pct | 0.36 | 0.19 | **0.27** |
| through_share_pct | 30.82 | 34.52 | **32.67** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 28.67 | 30.67 | **29.67** |
| interceptions_per_10min | 36.33 | 41.67 | **39** |
| tackle_attempts_per_10min | 30 | 24.33 | **27.17** |
| tackle_success_pct | 77.26 | 71.28 | **74.27** |
| tackles_won_per_10min | 23 | 17.33 | **20.17** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.29 | 0.26 | **0.28** |
| closing_down_median_s | 0.01 | 0 | **0.01** |
| closing_down_unpressed_pct | 50.51 | 53.78 | **52.14** |
| pressure_share_pct | 29.08 | 28.03 | **28.55** |
| receptions_per_10min | 189.7 | 206.3 | **198** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 1.67 | **0.83** |
| goals_within_10s_per_10min | 0 | 0.33 | **0.17** |
| high_turnovers_won_per_10min | 14 | 14 | **14** |
| shot_pct_of_high_turnovers | 12.35 | 12.38 | **12.36** |
| shots_within_10s_per_10min | 1.67 | 1.67 | **1.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 1.67 | **1.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 2.33 | 0.67 | **1.50** |
| fouls.challenge_per_10min | 0.67 | 0.67 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.67 | 0 | **0.33** |
| fouls.impeding_per_10min | 1 | 0 | **0.50** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 2.33 | 0.67 | **1.50** |
| fouls_per_yellow | 1.50 | NaN | **1.50** |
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
| carrier_episodes_per_10min | 17.67 | 21.33 | **19.50** |
| controlled_player_episodes_per_10min | 119 | 123.3 | **121.2** |
| episodes_per_10min | 168 | 168 | **168** |
| initiated_per_10min | 84 | 84 | **84** |
| off_ball_episodes_per_10min | 129 | 129 | **129** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 66.67 | 50 | **58.33** |
| catches | 0.67 | 0.67 | **0.67** |
| claims_non_save | 0.33 | 0.33 | **0.33** |
| dive.count | 1 | 1.33 | **1.17** |
| dive.down_max_ticks | 49.67 | 20.33 | **35** |
| dive.down_mean_ticks | 49.67 | 15.50 | **32.58** |
| dive.duration_max_ticks | 73 | 41 | **57** |
| dive.duration_mean_ticks | 73 | 40.50 | **56.75** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.67 | 0.33 | **0.50** |
| dive.in_goal_scored_pct | 0 | 0 | **0** |
| dive.live_ball_down.airborne_ticks_per_10min | 17.33 | 16.33 | **16.83** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 17.33 | 23 | **20.17** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 0 | 0.33 | **0.17** |
| dive.live_ball_down_ticks | 17.33 | 23.33 | **20.33** |
| dive.live_ball_down_ticks_per_10min | 17.33 | 23.33 | **20.33** |
| dive.per_10min | 1 | 1.33 | **1.17** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 145 | 82.83 | **113.9** |
| excursion_mean_s | 0.61 | 1.17 | **0.89** |
| excursions_gt1s_per_10min | 0.33 | 1.33 | **0.83** |
| gathers | 1 | 1 | **1** |
| goals_conceded | 0.33 | 0 | **0.17** |
| goals_conceded_gk_gt3m_off_line | 0 | 0 | **0** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.46 | 1.09 | **1.27** |
| hands.hold_mean_s | 1.83 | 1.29 | **1.56** |
| hands.holds | 1 | 1 | **1** |
| line_dist_at_conceded_shot_mean_m | 0.92 | 0 | **0.46** |
| line_dist_max_m | 6.90 | 7.64 | **7.27** |
| line_dist_mean_m | 4.57 | 4.65 | **4.61** |
| parries | 0.67 | 0.67 | **0.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.21 | 0.71 | **0.46** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 2 | 3.67 | **2.83** |
| rush_per_10min | 2 | 3.67 | **2.83** |
| saves | 1.33 | 1.33 | **1.33** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.98 | 19.46 | **18.72** |
| attacking.anchor_dist_m.forward | 25.41 | 23.08 | **24.24** |
| attacking.anchor_dist_m.goalkeeper | 2.23 | 2.27 | **2.25** |
| attacking.anchor_dist_m.midfielder | 16.30 | 16.18 | **16.24** |
| attacking.anchor_dist_shape_m.defender | 15.94 | 15.46 | **15.70** |
| attacking.anchor_dist_shape_m.forward | 20.48 | 19.07 | **19.77** |
| attacking.anchor_dist_shape_m.midfielder | 11.06 | 10.69 | **10.88** |
| attacking.bbox_area_m2 | 1732.5 | 1714.0 | **1723.3** |
| attacking.bbox_depth_m | 39.21 | 37.43 | **38.32** |
| attacking.bbox_width_m | 43.11 | 44.49 | **43.80** |
| attacking.length_m | 39.21 | 37.43 | **38.32** |
| attacking.nearest_mate_mean_m | 11.45 | 11.47 | **11.46** |
| attacking.nearest_mate_p10_m | 5.43 | 5.66 | **5.55** |
| attacking.pct_of_open_play | 50.29 | 49.71 | **50** |
| attacking.stretch_m | 18.40 | 18.38 | **18.39** |
| attacking.width_m | 43.11 | 44.49 | **43.80** |
| defending.anchor_dist_m.defender | 17.30 | 18.31 | **17.80** |
| defending.anchor_dist_m.forward | 27.70 | 24.58 | **26.14** |
| defending.anchor_dist_m.goalkeeper | 2.48 | 2.52 | **2.50** |
| defending.anchor_dist_m.midfielder | 16.48 | 16.32 | **16.40** |
| defending.anchor_dist_shape_m.defender | 16.31 | 15.89 | **16.10** |
| defending.anchor_dist_shape_m.forward | 21.50 | 19.43 | **20.47** |
| defending.anchor_dist_shape_m.midfielder | 10.84 | 10.68 | **10.76** |
| defending.bbox_area_m2 | 1441.5 | 1427.8 | **1434.7** |
| defending.bbox_depth_m | 36.32 | 35.53 | **35.92** |
| defending.bbox_width_m | 38.37 | 38.53 | **38.45** |
| defending.length_m | 36.32 | 35.53 | **35.92** |
| defending.line_x_std_m | 5.57 | 5.29 | **5.43** |
| defending.line_x_variance_m2 | 50.85 | 48.03 | **49.44** |
| defending.nearest_mate_mean_m | 10.42 | 10.40 | **10.41** |
| defending.nearest_mate_p10_m | 5.29 | 5.55 | **5.42** |
| defending.pct_of_open_play | 49.71 | 50.29 | **50** |
| defending.pct_outfield_behind_ball | 70.08 | 72.73 | **71.40** |
| defending.stretch_m | 16.63 | 16.47 | **16.55** |
| defending.swarm2_pct | 3.39 | 1.48 | **2.44** |
| defending.swarm3_pct | 0.04 | 0 | **0.02** |
| defending.width_m | 38.37 | 38.53 | **38.45** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 35.67 | 39.33 | **37.50** |
| counterpress_pct | 63.32 | 68.21 | **65.76** |
| forward_recovery_speed_mps_0_5s | 7.17 | 7.12 | **7.14** |
| forward_sprint_share_0_5s | 68.13 | 67.03 | **67.58** |
| forward_sprint_share_0_5s_7mps | 60.70 | 59.61 | **60.15** |
| forwards_staying_high_mean | 1.86 | 1.51 | **1.68** |
| in_shape_at_turnover_pct | 52.69 | 54.90 | **53.80** |
| mid_recovery_speed_mps_0_5s | 6.55 | 6.64 | **6.59** |
| mid_sprint_share_0_5s | 61.28 | 62.01 | **61.64** |
| mid_sprint_share_0_5s_7mps | 51.72 | 52.44 | **52.08** |
| outfield_stamina_end_permille | 885.0 | 886.1 | **885.6** |
| pct_outfield_behind_ball_at_3s | 70.09 | 75.68 | **72.89** |
| pct_outfield_behind_ball_at_6s | 70.10 | 79.00 | **74.55** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 15.86 | 14.86 | **15.36** |
| time_to_shape_s | 1.11 | 0.78 | **0.94** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 26.97 | 20.37 | **23.67** |
| time_to_shape_static_s | 0.82 | 0.70 | **0.76** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 15.13 | 16.55 | **15.84** |
| cluster_pct | 8.82 | 7.21 | **8.01** |
| depth_m | 38.14 | 35.85 | **36.99** |
| forward_options_mean | 0.54 | 0.49 | **0.52** |
| nearest_option_dist_m | 13.23 | 13.17 | **13.20** |
| open_options_mean | 3.36 | 3.34 | **3.35** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 70.31 | 67.42 | **68.87** |
| passes_completed_tracked | 141 | 124 | **132.5** |
| release_pass_completed_pct | 33.33 | 27.78 | **30.56** |
| releases_per_10min | 1.67 | 3.33 | **2.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1 | 1 | **1** |
| ticks_with_le1_option_pct | 26.33 | 27.56 | **26.95** |
| width_m | 42.21 | 43.50 | **42.86** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.75 | 11.51 | **11.63** |
| accel_gt10_pct | 44.21 | 43.10 | **43.66** |
| accel_mean_mps2 | 11.70 | 11.46 | **11.58** |
| class_time_pct.0 | 6.47 | 6.46 | **6.47** |
| class_time_pct.1 | 3.54 | 3.02 | **3.28** |
| class_time_pct.2 | 69.59 | 71.42 | **70.50** |
| class_time_pct.3 | 20.40 | 19.10 | **19.75** |
| dspeed_max_mps_per_tick | 6.85 | 6.61 | **6.73** |
| heading_change_p95_deg_per_tick_gt3mps | 4.11 | 4.07 | **4.09** |
| heading_change_pct.0_10 | 98.56 | 98.58 | **98.57** |
| heading_change_pct.10_45 | 1.43 | 1.42 | **1.42** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0 | **0.00** |
| heading_sign_flips_per_player_min | 7.76 | 7.16 | **7.46** |
| lateral_accel_mean_mps2 | 7.38 | 7.29 | **7.33** |
| reversals_per_player_min | 0.01 | 0 | **0.00** |
| side_flips_by_class.0_per_player_min | 105.2 | 100.7 | **102.9** |
| side_flips_by_class.0_share_pct | 34.74 | 35.20 | **34.97** |
| side_flips_by_class.1_per_player_min | 36.96 | 45.81 | **41.39** |
| side_flips_by_class.1_share_pct | 6.66 | 7.44 | **7.05** |
| side_flips_by_class.2_per_player_min | 12.66 | 11.75 | **12.20** |
| side_flips_by_class.2_share_pct | 44.95 | 45.41 | **45.18** |
| side_flips_by_class.3_per_player_min | 13.24 | 11.57 | **12.40** |
| side_flips_by_class.3_share_pct | 13.66 | 11.95 | **12.80** |
| side_flips_cause.desired_per_player_min | 7.02 | 6.58 | **6.80** |
| side_flips_cause.filter_per_player_min | 10.57 | 9.94 | **10.25** |
| side_flips_cause.limiter_per_player_min | 0.94 | 0.92 | **0.93** |
| side_flips_cause.sampler_per_player_min | 1.10 | 1.04 | **1.07** |
| side_flips_per_player_min | 19.62 | 18.49 | **19.05** |
| side_flips_schmitt_per_player_min | 38.74 | 37.93 | **38.34** |
| side_flips_speed_ge3_per_player_min | 21.14 | 19.83 | **20.49** |
| side_flips_speed_lt3_per_player_min | 13.36 | 12.86 | **13.11** |
| speed_oscillation_pct | 3.67 | 3.63 | **3.65** |
| turn_rate_mean_deg_per_s | 89.22 | 87.25 | **88.24** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.03 | 0.03 | **0.03** |
| any.events_per_min | 0.13 | 0.13 | **0.13** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.07 | 0.07 | **0.07** |
| any.ticks_per_min | 0.13 | 0.13 | **0.13** |
| correction_vel_corrected_p50_mps | 0.32 | 0.33 | **0.33** |
| correction_vel_corrected_p99_mps | 11.99 | 12.81 | **12.40** |
| correction_vel_corrected_pct | 0.08 | 0.08 | **0.08** |
| correction_vel_max_mps | 13.41 | 13.68 | **13.54** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.04 | 0.04 | **0.04** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.07 | 0.07 | **0.07** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.03 | 0.03 | **0.03** |
| teammate.depth_max_m | 0.07 | 0 | **0.04** |
| teammate.depth_mean_m | 0.03 | 0 | **0.02** |
| teammate.events_per_min | 0.07 | 0 | **0.03** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.07 | 0 | **0.03** |
| teammate.ticks_per_min | 0.10 | 0 | **0.05** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 1 | 1 | **1** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.39 | 7.39 | **7.39** |
| depth.mean_cm | 4.95 | 4.95 | **4.95** |
| depth.onset_closing_speed_mean_mps | 4.55 | 4.55 | **4.55** |
| depth.onset_closing_speed_shallow_mean_mps | 4.55 | 4.55 | **4.55** |
| depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 46.07 | 47.80 | **46.94** |
| dual_chaser_pct_of_loose | 17.46 | 16.29 | **16.87** |
| dual_chaser_ticks_per_min | 425.4 | 398.0 | **411.7** |
| engagers3_pct_of_carrier_ticks | 0.20 | 0 | **0.10** |
| engagers3_ticks_per_min | 1.27 | 0 | **0.63** |
| mark_steal_per_defender_min | 0.11 | 0.07 | **0.09** |
| max_simultaneous_chasers | 4.33 | 4.33 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 23 | 27.33 | **25.17** |
| headers_clear | 0.67 | 0.33 | **0.50** |
| headers_pass | 21 | 25.67 | **23.33** |
| headers_shot | 1.33 | 1.33 | **1.33** |
| jumps_gk | 1 | 1.67 | **1.33** |
| jumps_outfield | 58 | 59.33 | **58.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 38.32 | 35.92 | 31-46 |
| width_m | 43.80 | 38.45 | 35-48 |
| stretch_m | 18.39 (outside) | 16.55 (outside) | 7-16 |
| nearest_mate_mean_m | 11.46 | 10.41 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.55 | 5.42 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 world_class vs legendary (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty world_class --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `c968490a88b258a8` | |
| 5 | `4a2d819ec9a5c8d5` | |
| 6 | `8ab8d048aefadcc5` | |

Match meta (mean over seeds): goals_total = 1.33, open_play_minutes = 10, open_play_pct_of_ticks = 97.32, shots_total = 7.33, ticks_simulated = 36996.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 2.67 | **1.50** |
| goals | 0.33 | 1 | **0.67** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 82.17 | 80.89 | **81.53** |
| possession_pct | 46.64 | 53.36 | **50** |
| shots | 3.33 | 4 | **3.67** |
| shots_on_target | 1.33 | 2.67 | **2** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 3.33 | 4 | **3.67** |
| goals_per_shot | 0.08 | 0.24 | **0.16** |
| mean_distance_m | 13.65 | 11.90 | **12.77** |
| outside_box_pct | 0 | 0 | **0** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 3.33 | 4 | **3.67** |
| sot_pct | 41.67 | 67.22 | **54.44** |
| xg | 0.76 | 0.65 | **0.71** |
| xg_per_10min | 0.76 | 0.65 | **0.71** |
| xg_per_shot | 0.21 | 0.17 | **0.19** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 156 | 200.7 | **178.3** |
| clearances_per_10min | 3.67 | 4 | **3.83** |
| completion.ground_pct | 88.29 | 92.11 | **90.20** |
| completion.lofted_pct | 23.76 | 37.80 | **30.78** |
| completion.switch_pct | NaN | 25 | **25** |
| completion.through_pct | 95.17 | 93.55 | **94.36** |
| completion_pct | 74.75 | 80.22 | **77.49** |
| forward_share_pct | 62.21 | 61.30 | **61.75** |
| ground_share_pct | 41.04 | 38.10 | **39.57** |
| intercepted_pct | 21.16 | 15.53 | **18.34** |
| lofted_share_pct | 24.69 | 23.06 | **23.88** |
| mean_length_m | 16.11 | 15.93 | **16.02** |
| restart_passes_per_10min | 8.67 | 6 | **7.33** |
| switch_share_pct | 0 | 0.85 | **0.43** |
| through_share_pct | 34.27 | 38.84 | **36.56** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 25.33 | 21 | **23.17** |
| interceptions_per_10min | 31 | 32.67 | **31.83** |
| tackle_attempts_per_10min | 18 | 24.67 | **21.33** |
| tackle_success_pct | 76.67 | 67.82 | **72.25** |
| tackles_won_per_10min | 13.67 | 16.67 | **15.17** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.30 | 0.36 | **0.33** |
| closing_down_median_s | 0.05 | 0.04 | **0.04** |
| closing_down_unpressed_pct | 59.90 | 56.83 | **58.37** |
| pressure_share_pct | 22.61 | 27.26 | **24.93** |
| receptions_per_10min | 215.7 | 171 | **193.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 2.22 | **1.11** |
| goals_within_10s_per_10min | 0 | 0.33 | **0.17** |
| high_turnovers_won_per_10min | 6.33 | 11.33 | **8.83** |
| shot_pct_of_high_turnovers | 12.04 | 7.78 | **9.91** |
| shots_within_10s_per_10min | 0.67 | 1 | **0.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 0.33 | **0.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.33 | 2.67 | **1.50** |
| fouls.challenge_per_10min | 0.33 | 2 | **1.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.33 | **0.17** |
| fouls.impeding_per_10min | 0 | 0.33 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 2.67 | **1.50** |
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
| carrier_episodes_per_10min | 18.67 | 15.67 | **17.17** |
| controlled_player_episodes_per_10min | 112.3 | 107.7 | **110** |
| episodes_per_10min | 158.7 | 158.7 | **158.7** |
| initiated_per_10min | 79 | 79.67 | **79.33** |
| off_ball_episodes_per_10min | 124.3 | 124.3 | **124.3** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 61.11 | 33.33 | **47.22** |
| catches | 1.33 | 0.33 | **0.83** |
| claims_non_save | 0.33 | 0 | **0.17** |
| dive.count | 3.33 | 1.67 | **2.50** |
| dive.down_max_ticks | 43 | 32 | **37.50** |
| dive.down_mean_ticks | 21.08 | 28.22 | **24.65** |
| dive.duration_max_ticks | 72.67 | 51.33 | **62** |
| dive.duration_mean_ticks | 37.08 | 45.78 | **41.43** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.67 | 0 | **0.33** |
| dive.in_goal_scored_pct | 8.33 | 11.11 | **9.72** |
| dive.live_ball_down.airborne_ticks_per_10min | 41 | 27.67 | **34.33** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 47.67 | 35 | **41.33** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 7.67 | 1 | **4.33** |
| dive.live_ball_down_ticks | 55.33 | 36 | **45.67** |
| dive.live_ball_down_ticks_per_10min | 55.33 | 36 | **45.67** |
| dive.per_10min | 3.33 | 1.67 | **2.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 72.75 | 84.44 | **78.60** |
| excursion_mean_s | 0.80 | 0.51 | **0.66** |
| excursions_gt1s_per_10min | 1.33 | 0.67 | **1** |
| gathers | 1.67 | 0.33 | **1** |
| goals_conceded | 1 | 0.33 | **0.67** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 0.33 | **0.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.93 | 0.77 | **1.35** |
| hands.hold_mean_s | 1.90 | 2.30 | **2.10** |
| hands.holds | 1.33 | 0.33 | **0.83** |
| line_dist_at_conceded_shot_mean_m | 2.24 | 1.09 | **1.66** |
| line_dist_max_m | 6.93 | 6.28 | **6.60** |
| line_dist_mean_m | 4.53 | 4.62 | **4.58** |
| parries | 1 | 0.67 | **0.83** |
| parry_central_rest_pct | 50 | 0 | **25** |
| pct_outside_6yd | 0.43 | 0.20 | **0.32** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 2.67 | 1.33 | **2** |
| rush_per_10min | 2.67 | 1.33 | **2** |
| saves | 2.67 | 1.33 | **2** |
| tips_over | 0.33 | 0.33 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.03 | 21.29 | **19.66** |
| attacking.anchor_dist_m.forward | 24.96 | 20.62 | **22.79** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.26 | **2.25** |
| attacking.anchor_dist_m.midfielder | 17.66 | 15.96 | **16.81** |
| attacking.anchor_dist_shape_m.defender | 16.34 | 15.68 | **16.01** |
| attacking.anchor_dist_shape_m.forward | 18.38 | 17.55 | **17.97** |
| attacking.anchor_dist_shape_m.midfielder | 11.85 | 10.78 | **11.31** |
| attacking.bbox_area_m2 | 1696.6 | 1878.7 | **1787.6** |
| attacking.bbox_depth_m | 38.36 | 39.97 | **39.16** |
| attacking.bbox_width_m | 43.02 | 45.76 | **44.39** |
| attacking.length_m | 38.36 | 39.97 | **39.16** |
| attacking.nearest_mate_mean_m | 11.38 | 11.96 | **11.67** |
| attacking.nearest_mate_p10_m | 5.42 | 5.64 | **5.53** |
| attacking.pct_of_open_play | 47.86 | 52.14 | **50** |
| attacking.stretch_m | 18.22 | 19.20 | **18.71** |
| attacking.width_m | 43.02 | 45.76 | **44.39** |
| defending.anchor_dist_m.defender | 16.47 | 20.36 | **18.42** |
| defending.anchor_dist_m.forward | 27.11 | 22.43 | **24.77** |
| defending.anchor_dist_m.goalkeeper | 2.52 | 2.49 | **2.50** |
| defending.anchor_dist_m.midfielder | 17.33 | 16.19 | **16.76** |
| defending.anchor_dist_shape_m.defender | 16.70 | 16.77 | **16.74** |
| defending.anchor_dist_shape_m.forward | 19.44 | 17.85 | **18.64** |
| defending.anchor_dist_shape_m.midfielder | 11.22 | 10.64 | **10.93** |
| defending.bbox_area_m2 | 1332.6 | 1480.8 | **1406.7** |
| defending.bbox_depth_m | 34.75 | 36.49 | **35.62** |
| defending.bbox_width_m | 37.00 | 38.81 | **37.91** |
| defending.length_m | 34.75 | 36.49 | **35.62** |
| defending.line_x_std_m | 4.77 | 5.81 | **5.29** |
| defending.line_x_variance_m2 | 42.53 | 57.16 | **49.85** |
| defending.nearest_mate_mean_m | 10.16 | 10.47 | **10.32** |
| defending.nearest_mate_p10_m | 5.50 | 5.25 | **5.37** |
| defending.pct_of_open_play | 52.14 | 47.86 | **50** |
| defending.pct_outfield_behind_ball | 72.53 | 71.06 | **71.79** |
| defending.stretch_m | 15.96 | 16.78 | **16.37** |
| defending.swarm2_pct | 0.51 | 2.64 | **1.57** |
| defending.swarm3_pct | 0 | 0.02 | **0.01** |
| defending.width_m | 37.00 | 38.81 | **37.91** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 24.67 | 27.67 | **26.17** |
| counterpress_pct | 58.13 | 64.90 | **61.52** |
| forward_recovery_speed_mps_0_5s | 7.11 | 7.37 | **7.24** |
| forward_sprint_share_0_5s | 66.55 | 70.69 | **68.62** |
| forward_sprint_share_0_5s_7mps | 58.55 | 63.75 | **61.15** |
| forwards_staying_high_mean | 1.34 | 1.15 | **1.25** |
| in_shape_at_turnover_pct | 56.57 | 69.03 | **62.80** |
| mid_recovery_speed_mps_0_5s | 6.56 | 6.74 | **6.65** |
| mid_sprint_share_0_5s | 61.66 | 62.80 | **62.23** |
| mid_sprint_share_0_5s_7mps | 50.84 | 54.00 | **52.42** |
| outfield_stamina_end_permille | 891.4 | 894.7 | **893.1** |
| pct_outfield_behind_ball_at_3s | 76.44 | 77.11 | **76.77** |
| pct_outfield_behind_ball_at_6s | 80.91 | 79.81 | **80.36** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 13.87 | 16.62 | **15.25** |
| time_to_shape_s | 0.71 | 0.75 | **0.73** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 19.18 | 15.29 | **17.24** |
| time_to_shape_static_s | 0.77 | 0.49 | **0.63** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 14.27 | 16.92 | **15.60** |
| cluster_pct | 7.14 | 7.55 | **7.34** |
| depth_m | 37.88 | 38.36 | **38.12** |
| forward_options_mean | 0.55 | 0.60 | **0.57** |
| nearest_option_dist_m | 12.64 | 13.10 | **12.87** |
| open_options_mean | 3.50 | 3.39 | **3.44** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 74.84 | 72.55 | **73.70** |
| passes_completed_tracked | 117 | 162 | **139.5** |
| release_pass_completed_pct | 33.33 | 27.38 | **30.36** |
| releases_per_10min | 4.67 | 6.67 | **5.67** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.67 | 0.67 | **0.67** |
| ticks_with_le1_option_pct | 25.36 | 22.26 | **23.81** |
| width_m | 42.87 | 45.31 | **44.09** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.66 | 11.44 | **11.55** |
| accel_gt10_pct | 44.11 | 42.81 | **43.46** |
| accel_mean_mps2 | 11.63 | 11.41 | **11.52** |
| class_time_pct.0 | 6.20 | 6.65 | **6.42** |
| class_time_pct.1 | 3.43 | 3.06 | **3.25** |
| class_time_pct.2 | 70.09 | 68.77 | **69.43** |
| class_time_pct.3 | 20.28 | 21.52 | **20.90** |
| dspeed_max_mps_per_tick | 6.58 | 6.75 | **6.67** |
| heading_change_p95_deg_per_tick_gt3mps | 4.08 | 4.10 | **4.09** |
| heading_change_pct.0_10 | 98.60 | 98.59 | **98.59** |
| heading_change_pct.10_45 | 1.40 | 1.40 | **1.40** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.98 | 7.38 | **7.18** |
| lateral_accel_mean_mps2 | 7.35 | 7.28 | **7.31** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 98.74 | 104.3 | **101.5** |
| side_flips_by_class.0_share_pct | 33.88 | 36.54 | **35.21** |
| side_flips_by_class.1_per_player_min | 41.41 | 39.55 | **40.48** |
| side_flips_by_class.1_share_pct | 7.92 | 6.45 | **7.18** |
| side_flips_by_class.2_per_player_min | 11.87 | 12.01 | **11.94** |
| side_flips_by_class.2_share_pct | 46.03 | 43.49 | **44.76** |
| side_flips_by_class.3_per_player_min | 10.88 | 11.93 | **11.40** |
| side_flips_by_class.3_share_pct | 12.18 | 13.52 | **12.85** |
| side_flips_cause.desired_per_player_min | 6.13 | 7.21 | **6.67** |
| side_flips_cause.filter_per_player_min | 10.13 | 9.96 | **10.05** |
| side_flips_cause.limiter_per_player_min | 0.98 | 0.86 | **0.92** |
| side_flips_cause.sampler_per_player_min | 0.84 | 0.95 | **0.90** |
| side_flips_per_player_min | 18.08 | 18.98 | **18.53** |
| side_flips_schmitt_per_player_min | 38.73 | 38.54 | **38.64** |
| side_flips_speed_ge3_per_player_min | 19.42 | 20.84 | **20.13** |
| side_flips_speed_lt3_per_player_min | 12.64 | 11.58 | **12.11** |
| speed_oscillation_pct | 3.70 | 3.76 | **3.73** |
| turn_rate_mean_deg_per_s | 88.65 | 87.53 | **88.09** |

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
| correction_vel_corrected_p99_mps | 11.94 | 12.78 | **12.36** |
| correction_vel_corrected_pct | 0.07 | 0.07 | **0.07** |
| correction_vel_max_mps | 12.91 | 14.13 | **13.52** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.04 | 0.03 | **0.03** |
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
| cruise_over72_pct | 44.53 | 45.22 | **44.87** |
| dual_chaser_pct_of_loose | 17.32 | 18.01 | **17.66** |
| dual_chaser_ticks_per_min | 423.4 | 441.5 | **432.4** |
| engagers3_pct_of_carrier_ticks | 0.14 | 0.82 | **0.48** |
| engagers3_ticks_per_min | 0.67 | 4.57 | **2.62** |
| mark_steal_per_defender_min | 0.07 | 0.07 | **0.07** |
| max_simultaneous_chasers | 4.67 | 4.33 | **4.50** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 29.67 | 19.67 | **24.67** |
| headers_clear | 0.67 | 0.67 | **0.67** |
| headers_pass | 27.67 | 17.67 | **22.67** |
| headers_shot | 1.33 | 1.33 | **1.33** |
| jumps_gk | 2 | 1.33 | **1.67** |
| jumps_outfield | 55.33 | 54 | **54.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.16 | 35.62 | 31-46 |
| width_m | 44.39 | 37.91 | 35-48 |
| stretch_m | 18.71 (outside) | 16.37 (outside) | 7-16 |
| nearest_mate_mean_m | 11.67 | 10.32 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.53 | 5.37 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 legendary vs amateur (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty legendary --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `30aed0dd70c889db` | |
| 5 | `9d0e23ae5ac63810` | |
| 6 | `9ce8f83aac8a250d` | |

Match meta (mean over seeds): goals_total = 3.33, open_play_minutes = 10, open_play_pct_of_ticks = 96.02, shots_total = 13.67, ticks_simulated = 37495.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 2 | 1 | **1.50** |
| goals | 2.33 | 1 | **1.67** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 79.39 | 84.91 | **82.15** |
| possession_pct | 44.92 | 55.08 | **50** |
| shots | 8.33 | 5.33 | **6.83** |
| shots_on_target | 5 | 2 | **3.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 8.33 | 5.33 | **6.83** |
| goals_per_shot | 0.27 | 0.19 | **0.23** |
| mean_distance_m | 10.90 | 13.89 | **12.39** |
| outside_box_pct | 3.33 | 10.83 | **7.08** |
| penalties | 0 | 0 | **0** |
| per_10min | 8.33 | 5.33 | **6.83** |
| sot_pct | 60.74 | 41.94 | **51.34** |
| xg | 1.55 | 0.86 | **1.21** |
| xg_per_10min | 1.55 | 0.86 | **1.21** |
| xg_per_shot | 0.18 | 0.15 | **0.16** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 158 | 138 | **148** |
| clearances_per_10min | 8 | 2.33 | **5.17** |
| completion.ground_pct | 93.58 | 86.86 | **90.22** |
| completion.lofted_pct | 43.16 | 44.06 | **43.61** |
| completion.switch_pct | NaN | 0 | **0** |
| completion.through_pct | 89.08 | 86.04 | **87.56** |
| completion_pct | 79.04 | 79.36 | **79.20** |
| forward_share_pct | 60.60 | 66.16 | **63.38** |
| ground_share_pct | 42.94 | 58.33 | **50.63** |
| intercepted_pct | 16.74 | 17.70 | **17.22** |
| lofted_share_pct | 26.60 | 16.14 | **21.37** |
| mean_length_m | 15.84 | 14.96 | **15.40** |
| restart_passes_per_10min | 6 | 6.67 | **6.33** |
| switch_share_pct | 0 | 0.25 | **0.13** |
| through_share_pct | 30.46 | 25.53 | **28.00** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 17 | 25.33 | **21.17** |
| interceptions_per_10min | 24.33 | 26.33 | **25.33** |
| tackle_attempts_per_10min | 36.67 | 10.33 | **23.50** |
| tackle_success_pct | 65.53 | 87.75 | **76.64** |
| tackles_won_per_10min | 24 | 9 | **16.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.31 | 0.38 | **0.35** |
| closing_down_median_s | 0.07 | 0 | **0.03** |
| closing_down_unpressed_pct | 43.94 | 52.58 | **48.26** |
| pressure_share_pct | 35.82 | 30.29 | **33.06** |
| receptions_per_10min | 155 | 178 | **166.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 6.98 | 7.94 | **7.46** |
| goals_within_10s_per_10min | 0.67 | 0.67 | **0.67** |
| high_turnovers_won_per_10min | 10.67 | 8.67 | **9.67** |
| shot_pct_of_high_turnovers | 26.19 | 29.37 | **27.78** |
| shots_within_10s_per_10min | 3.67 | 2.67 | **3.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 1.33 | **0.83** |
| blue_cards | 0 | 0 | **0** |
| fouls | 2 | 1 | **1.50** |
| fouls.challenge_per_10min | 2 | 1 | **1.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 2 | 1 | **1.50** |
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
| carrier_episodes_per_10min | 18.33 | 25.33 | **21.83** |
| controlled_player_episodes_per_10min | 110.3 | 121.3 | **115.8** |
| episodes_per_10min | 158.3 | 158.3 | **158.3** |
| initiated_per_10min | 95.33 | 63 | **79.17** |
| off_ball_episodes_per_10min | 114.7 | 114.7 | **114.7** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 0 | 47.22 | **23.61** |
| catches | 0 | 1.33 | **0.67** |
| claims_non_save | 0.67 | 0.67 | **0.67** |
| dive.count | 1 | 4 | **2.50** |
| dive.down_max_ticks | 6 | 48.33 | **27.17** |
| dive.down_mean_ticks | 9 | 30.06 | **19.53** |
| dive.duration_max_ticks | 17 | 83.33 | **50.17** |
| dive.duration_mean_ticks | 25.50 | 43.31 | **34.41** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.67 | **0.33** |
| dive.in_goal_scored_pct | 16.67 | 13.33 | **15** |
| dive.live_ball_down.airborne_ticks_per_10min | 17.33 | 31 | **24.17** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 19.33 | 32 | **25.67** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 3.67 | 8.67 | **6.17** |
| dive.live_ball_down_ticks | 23 | 40.67 | **31.83** |
| dive.live_ball_down_ticks_per_10min | 23 | 40.67 | **31.83** |
| dive.per_10min | 1 | 4 | **2.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 53.50 | 74.48 | **63.99** |
| excursion_mean_s | 0.81 | 1.01 | **0.91** |
| excursions_gt1s_per_10min | 1 | 1.33 | **1.17** |
| gathers | 0.67 | 2 | **1.33** |
| goals_conceded | 1 | 2.33 | **1.67** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 0.67 | **0.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.16 | 2.02 | **1.09** |
| hands.hold_mean_s | 0.47 | 1.62 | **1.04** |
| hands.holds | 0.33 | 2 | **1.17** |
| line_dist_at_conceded_shot_mean_m | 1.64 | 4.13 | **2.89** |
| line_dist_max_m | 7.07 | 7.90 | **7.48** |
| line_dist_mean_m | 4.62 | 4.56 | **4.59** |
| parries | 1.33 | 1.67 | **1.50** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.33 | 0.66 | **0.50** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 2.67 | 4 | **3.33** |
| rush_per_10min | 2.67 | 4 | **3.33** |
| saves | 1.33 | 3 | **2.17** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.46 | 18.06 | **17.76** |
| attacking.anchor_dist_m.forward | 22.09 | 26.73 | **24.41** |
| attacking.anchor_dist_m.goalkeeper | 2.25 | 2.27 | **2.26** |
| attacking.anchor_dist_m.midfielder | 17.11 | 15.98 | **16.54** |
| attacking.anchor_dist_shape_m.defender | 13.49 | 14.44 | **13.97** |
| attacking.anchor_dist_shape_m.forward | 16.76 | 21.89 | **19.32** |
| attacking.anchor_dist_shape_m.midfielder | 11.70 | 9.94 | **10.82** |
| attacking.bbox_area_m2 | 1847.4 | 1789.8 | **1818.6** |
| attacking.bbox_depth_m | 41.01 | 39.23 | **40.12** |
| attacking.bbox_width_m | 43.94 | 43.90 | **43.92** |
| attacking.length_m | 41.01 | 39.23 | **40.12** |
| attacking.nearest_mate_mean_m | 12.00 | 11.55 | **11.77** |
| attacking.nearest_mate_p10_m | 5.97 | 5.57 | **5.77** |
| attacking.pct_of_open_play | 48.82 | 51.18 | **50** |
| attacking.stretch_m | 18.95 | 18.54 | **18.75** |
| attacking.width_m | 43.94 | 43.90 | **43.92** |
| defending.anchor_dist_m.defender | 16.47 | 16.83 | **16.65** |
| defending.anchor_dist_m.forward | 24.75 | 27.98 | **26.37** |
| defending.anchor_dist_m.goalkeeper | 2.48 | 2.45 | **2.46** |
| defending.anchor_dist_m.midfielder | 16.84 | 16.60 | **16.72** |
| defending.anchor_dist_shape_m.defender | 14.56 | 15.14 | **14.85** |
| defending.anchor_dist_shape_m.forward | 17.70 | 21.58 | **19.64** |
| defending.anchor_dist_shape_m.midfielder | 11.49 | 9.29 | **10.39** |
| defending.bbox_area_m2 | 1572.1 | 1345.5 | **1458.8** |
| defending.bbox_depth_m | 38.36 | 34.45 | **36.40** |
| defending.bbox_width_m | 39.23 | 37.31 | **38.27** |
| defending.length_m | 38.36 | 34.45 | **36.40** |
| defending.line_x_std_m | 5.91 | 4.70 | **5.30** |
| defending.line_x_variance_m2 | 60.11 | 41.57 | **50.84** |
| defending.nearest_mate_mean_m | 11.11 | 10.16 | **10.63** |
| defending.nearest_mate_p10_m | 5.75 | 5.55 | **5.65** |
| defending.pct_of_open_play | 51.18 | 48.82 | **50** |
| defending.pct_outfield_behind_ball | 71.20 | 73.64 | **72.42** |
| defending.stretch_m | 17.33 | 15.88 | **16.60** |
| defending.swarm2_pct | 4.69 | 0.99 | **2.84** |
| defending.swarm3_pct | 0.09 | 0 | **0.05** |
| defending.width_m | 39.23 | 37.31 | **38.27** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 20 | 32.33 | **26.17** |
| counterpress_pct | 47.96 | 45.37 | **46.67** |
| forward_recovery_speed_mps_0_5s | 7.10 | 7.19 | **7.14** |
| forward_sprint_share_0_5s | 66.60 | 68.69 | **67.64** |
| forward_sprint_share_0_5s_7mps | 59.96 | 60.97 | **60.46** |
| forwards_staying_high_mean | 1.29 | 1.60 | **1.44** |
| in_shape_at_turnover_pct | 55.98 | 53.07 | **54.53** |
| mid_recovery_speed_mps_0_5s | 6.23 | 6.75 | **6.49** |
| mid_sprint_share_0_5s | 55.41 | 64.19 | **59.80** |
| mid_sprint_share_0_5s_7mps | 47.25 | 54.19 | **50.72** |
| outfield_stamina_end_permille | 907.8 | 911.9 | **909.9** |
| pct_outfield_behind_ball_at_3s | 74.26 | 73.82 | **74.04** |
| pct_outfield_behind_ball_at_6s | 78.64 | 74.29 | **76.47** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 11.01 | 11.25 | **11.13** |
| time_to_shape_s | 1.15 | 0.96 | **1.05** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 20.81 | 21.96 | **21.39** |
| time_to_shape_static_s | 0.79 | 0.62 | **0.70** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 16.41 | 19.57 | **17.99** |
| cluster_pct | 5.44 | 4.66 | **5.05** |
| depth_m | 39.80 | 39.91 | **39.86** |
| forward_options_mean | 0.61 | 0.57 | **0.59** |
| nearest_option_dist_m | 13.17 | 12.99 | **13.08** |
| open_options_mean | 3.44 | 2.98 | **3.21** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 68.94 | 65.77 | **67.35** |
| passes_completed_tracked | 128.7 | 108 | **118.3** |
| release_pass_completed_pct | 20.56 | 50 | **35.28** |
| releases_per_10min | 5 | 1 | **3** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.67 | 0.67 | **0.67** |
| ticks_with_le1_option_pct | 24.71 | 33.47 | **29.09** |
| width_m | 43.40 | 44.51 | **43.96** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.49 | 11.37 | **11.43** |
| accel_gt10_pct | 43.10 | 42.56 | **42.83** |
| accel_mean_mps2 | 11.47 | 11.33 | **11.40** |
| class_time_pct.0 | 5.89 | 6.23 | **6.06** |
| class_time_pct.1 | 4.00 | 3.03 | **3.52** |
| class_time_pct.2 | 66.96 | 69.57 | **68.27** |
| class_time_pct.3 | 23.14 | 21.18 | **22.16** |
| dspeed_max_mps_per_tick | 6.93 | 6.46 | **6.70** |
| heading_change_p95_deg_per_tick_gt3mps | 4.11 | 4.14 | **4.13** |
| heading_change_pct.0_10 | 98.46 | 98.53 | **98.50** |
| heading_change_pct.10_45 | 1.53 | 1.46 | **1.49** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.82 | 6.11 | **6.47** |
| lateral_accel_mean_mps2 | 7.15 | 7.23 | **7.19** |
| reversals_per_player_min | 0.02 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 100.4 | 87.70 | **94.07** |
| side_flips_by_class.0_share_pct | 33.27 | 33.03 | **33.15** |
| side_flips_by_class.1_per_player_min | 33.89 | 40.71 | **37.30** |
| side_flips_by_class.1_share_pct | 7.60 | 7.47 | **7.53** |
| side_flips_by_class.2_per_player_min | 12.21 | 10.93 | **11.57** |
| side_flips_by_class.2_share_pct | 45.97 | 45.91 | **45.94** |
| side_flips_by_class.3_per_player_min | 10.08 | 10.62 | **10.35** |
| side_flips_by_class.3_share_pct | 13.17 | 13.59 | **13.38** |
| side_flips_cause.desired_per_player_min | 6.07 | 5.63 | **5.85** |
| side_flips_cause.filter_per_player_min | 9.65 | 9.35 | **9.50** |
| side_flips_cause.limiter_per_player_min | 1.03 | 0.74 | **0.88** |
| side_flips_cause.sampler_per_player_min | 1.04 | 0.82 | **0.93** |
| side_flips_per_player_min | 17.78 | 16.55 | **17.16** |
| side_flips_schmitt_per_player_min | 36.20 | 35.73 | **35.96** |
| side_flips_speed_ge3_per_player_min | 20.07 | 18.16 | **19.11** |
| side_flips_speed_lt3_per_player_min | 10.23 | 10.94 | **10.58** |
| speed_oscillation_pct | 3.65 | 3.67 | **3.66** |
| turn_rate_mean_deg_per_s | 90.63 | 90.44 | **90.53** |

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
| correction_vel_corrected_p99_mps | 12.16 | 12.12 | **12.14** |
| correction_vel_corrected_pct | 0.07 | 0.07 | **0.07** |
| correction_vel_max_mps | 13.33 | 14.73 | **14.03** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.04 | 0.03 | **0.03** |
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
| cruise_over72_pct | 41.86 | 41.90 | **41.88** |
| dual_chaser_pct_of_loose | 13.86 | 16.40 | **15.13** |
| dual_chaser_ticks_per_min | 315.9 | 374.6 | **345.2** |
| engagers3_pct_of_carrier_ticks | 0.66 | 0.15 | **0.41** |
| engagers3_ticks_per_min | 4.77 | 1 | **2.88** |
| mark_steal_per_defender_min | 0.10 | 0.20 | **0.15** |
| max_simultaneous_chasers | 4.33 | 4.33 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 24.33 | 17.67 | **21** |
| headers_clear | 0.33 | 0 | **0.17** |
| headers_pass | 21.33 | 16.67 | **19** |
| headers_shot | 2.67 | 1 | **1.83** |
| jumps_gk | 1.33 | 2.67 | **2** |
| jumps_outfield | 49.33 | 43.33 | **46.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.12 | 36.40 | 31-46 |
| width_m | 43.92 | 38.27 | 35-48 |
| stretch_m | 18.75 (outside) | 16.60 (outside) | 7-16 |
| nearest_mate_mean_m | 11.77 | 10.63 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.77 | 5.65 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 amateur vs legendary (10 min x 3 seeds from 4)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 4 --minutes 10 --home-difficulty amateur --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 4 | `84ac595b65a1d018` | |
| 5 | `e28229a2d0858db2` | |
| 6 | `1e037faf3e7cf494` | |

Match meta (mean over seeds): goals_total = 3, open_play_minutes = 10, open_play_pct_of_ticks = 95.67, shots_total = 10.67, ticks_simulated = 37640

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 2 | 1.67 | **1.83** |
| goals | 1 | 2 | **1.50** |
| offsides | 0.33 | 0.67 | **0.50** |
| passes_completed_pct | 85.21 | 76.94 | **81.08** |
| possession_pct | 55.89 | 44.11 | **50** |
| shots | 4 | 6.67 | **5.33** |
| shots_on_target | 1 | 2.67 | **1.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 4 | 6.67 | **5.33** |
| goals_per_shot | 0.17 | 0.30 | **0.23** |
| mean_distance_m | 12.52 | 11.23 | **11.87** |
| outside_box_pct | 12.22 | 5.56 | **8.89** |
| penalties | 1 | 0.33 | **0.67** |
| per_10min | 4 | 6.67 | **5.33** |
| sot_pct | 17.78 | 42.22 | **30** |
| xg | 1.15 | 1.46 | **1.31** |
| xg_per_10min | 1.15 | 1.46 | **1.31** |
| xg_per_shot | 0.29 | 0.23 | **0.26** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 131.7 | 159.3 | **145.5** |
| clearances_per_10min | 2.67 | 6.33 | **4.50** |
| completion.ground_pct | 86.22 | 87.74 | **86.98** |
| completion.lofted_pct | 35.46 | 36.20 | **35.83** |
| completion.switch_pct | 100 | 0 | **50** |
| completion.through_pct | 90.11 | 90.86 | **90.49** |
| completion_pct | 80.29 | 72.78 | **76.54** |
| forward_share_pct | 70.34 | 59.52 | **64.93** |
| ground_share_pct | 60.99 | 42.51 | **51.75** |
| intercepted_pct | 17.95 | 18.19 | **18.07** |
| lofted_share_pct | 13.38 | 31.51 | **22.45** |
| mean_length_m | 14.93 | 15.88 | **15.40** |
| restart_passes_per_10min | 10.33 | 7 | **8.67** |
| switch_share_pct | 0.27 | 0.21 | **0.24** |
| through_share_pct | 25.63 | 25.98 | **25.81** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 25.67 | 16.67 | **21.17** |
| interceptions_per_10min | 29 | 23.33 | **26.17** |
| tackle_attempts_per_10min | 5.67 | 33.67 | **19.67** |
| tackle_success_pct | 75.24 | 73.21 | **74.23** |
| tackles_won_per_10min | 4.33 | 24.33 | **14.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.33 | **0.32** |
| closing_down_median_s | 0 | 0.13 | **0.07** |
| closing_down_unpressed_pct | 53.38 | 49.08 | **51.23** |
| pressure_share_pct | 33.65 | 31.26 | **32.46** |
| receptions_per_10min | 168.3 | 153.7 | **161** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 8.33 | 13.19 | **10.76** |
| goals_within_10s_per_10min | 0.33 | 1 | **0.67** |
| high_turnovers_won_per_10min | 5.33 | 12.33 | **8.83** |
| shot_pct_of_high_turnovers | 8.33 | 33.06 | **20.69** |
| shots_within_10s_per_10min | 0.33 | 3 | **1.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.33 | 1 | **1.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 2 | 1.67 | **1.83** |
| fouls.challenge_per_10min | 1.67 | 1.67 | **1.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 2 | 1.67 | **1.83** |
| fouls_per_yellow | 2 | NaN | **2** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 1 | 0.33 | **0.67** |
| penalties_conceded | 0.33 | 1 | **0.67** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.33 | 0 | **0.17** |
| yellow_cards_per_10min | 0.33 | 0 | **0.17** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 19 | 17 | **18** |
| controlled_player_episodes_per_10min | 108.7 | 107 | **107.8** |
| episodes_per_10min | 150.7 | 150.7 | **150.7** |
| initiated_per_10min | 63 | 87.67 | **75.33** |
| off_ball_episodes_per_10min | 114.7 | 114.7 | **114.7** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 83.33 | 0 | **41.67** |
| catches | 1 | 0 | **0.50** |
| claims_non_save | 0.67 | 0.33 | **0.50** |
| dive.count | 3.33 | 1.33 | **2.33** |
| dive.down_max_ticks | 39 | 13.67 | **26.33** |
| dive.down_mean_ticks | 21.20 | 17.17 | **19.18** |
| dive.duration_max_ticks | 47.33 | 17 | **32.17** |
| dive.duration_mean_ticks | 32.97 | 23.83 | **28.40** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 41.11 | 33.33 | **37.22** |
| dive.live_ball_down.airborne_ticks_per_10min | 25.33 | 13.33 | **19.33** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 28.67 | 13.67 | **21.17** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0.33 | 0 | **0.17** |
| dive.live_ball_down.scramble_ticks_per_10min | 0.33 | 0 | **0.17** |
| dive.live_ball_down_ticks | 29.33 | 13.67 | **21.50** |
| dive.live_ball_down_ticks_per_10min | 29.33 | 13.67 | **21.50** |
| dive.per_10min | 3.33 | 1.33 | **2.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 68.79 | 41.83 | **55.31** |
| excursion_mean_s | 1.24 | 0.81 | **1.02** |
| excursions_gt1s_per_10min | 2.33 | 1.33 | **1.83** |
| gathers | 1.67 | 0.33 | **1** |
| goals_conceded | 2 | 1 | **1.50** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 1 | **0.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.76 | 0.16 | **0.96** |
| hands.hold_mean_s | 1.54 | 0.48 | **1.01** |
| hands.holds | 1.67 | 0.33 | **1** |
| line_dist_at_conceded_shot_mean_m | 3.25 | 1.70 | **2.48** |
| line_dist_max_m | 8.08 | 7.32 | **7.70** |
| line_dist_mean_m | 4.49 | 4.59 | **4.54** |
| parries | 0.33 | 0.33 | **0.33** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.67 | 0.55 | **0.61** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 3 | 4 | **3.50** |
| rush_per_10min | 3 | 4 | **3.50** |
| saves | 1.33 | 0.33 | **0.83** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 16.94 | 22.30 | **19.62** |
| attacking.anchor_dist_m.forward | 25.92 | 22.12 | **24.02** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.23 | **2.24** |
| attacking.anchor_dist_m.midfielder | 17.95 | 18.81 | **18.38** |
| attacking.anchor_dist_shape_m.defender | 14.34 | 16.58 | **15.46** |
| attacking.anchor_dist_shape_m.forward | 19.73 | 17.65 | **18.69** |
| attacking.anchor_dist_shape_m.midfielder | 11.77 | 13.24 | **12.50** |
| attacking.bbox_area_m2 | 1747.6 | 1976.0 | **1861.8** |
| attacking.bbox_depth_m | 39.58 | 41.65 | **40.62** |
| attacking.bbox_width_m | 42.96 | 46.07 | **44.51** |
| attacking.length_m | 39.58 | 41.65 | **40.62** |
| attacking.nearest_mate_mean_m | 11.33 | 12.35 | **11.84** |
| attacking.nearest_mate_p10_m | 5.49 | 5.95 | **5.72** |
| attacking.pct_of_open_play | 50.48 | 49.52 | **50** |
| attacking.stretch_m | 18.59 | 19.62 | **19.10** |
| attacking.width_m | 42.96 | 46.07 | **44.51** |
| defending.anchor_dist_m.defender | 15.42 | 20.91 | **18.17** |
| defending.anchor_dist_m.forward | 28.57 | 24.61 | **26.59** |
| defending.anchor_dist_m.goalkeeper | 2.51 | 2.54 | **2.52** |
| defending.anchor_dist_m.midfielder | 18.28 | 18.83 | **18.56** |
| defending.anchor_dist_shape_m.defender | 15.10 | 17.16 | **16.13** |
| defending.anchor_dist_shape_m.forward | 20.17 | 19.08 | **19.63** |
| defending.anchor_dist_shape_m.midfielder | 10.66 | 13.05 | **11.85** |
| defending.bbox_area_m2 | 1364.1 | 1611.9 | **1488.0** |
| defending.bbox_depth_m | 35.54 | 38.02 | **36.78** |
| defending.bbox_width_m | 36.99 | 40.20 | **38.59** |
| defending.length_m | 35.54 | 38.02 | **36.78** |
| defending.line_x_std_m | 4.77 | 6.15 | **5.46** |
| defending.line_x_variance_m2 | 42.74 | 64.14 | **53.44** |
| defending.nearest_mate_mean_m | 10.11 | 11.12 | **10.61** |
| defending.nearest_mate_p10_m | 5.72 | 5.42 | **5.57** |
| defending.pct_of_open_play | 49.52 | 50.48 | **50** |
| defending.pct_outfield_behind_ball | 72.91 | 67.86 | **70.39** |
| defending.stretch_m | 16.24 | 17.41 | **16.83** |
| defending.swarm2_pct | 1.02 | 3.91 | **2.46** |
| defending.swarm3_pct | 0 | 0.01 | **0.00** |
| defending.width_m | 36.99 | 40.20 | **38.59** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 34.67 | 13.67 | **24.17** |
| counterpress_pct | 45.71 | 50.56 | **48.13** |
| forward_recovery_speed_mps_0_5s | 7.07 | 7.22 | **7.14** |
| forward_sprint_share_0_5s | 66.72 | 68.94 | **67.83** |
| forward_sprint_share_0_5s_7mps | 58.68 | 62.80 | **60.74** |
| forwards_staying_high_mean | 1.61 | 1.00 | **1.31** |
| in_shape_at_turnover_pct | 60.01 | 59.81 | **59.91** |
| mid_recovery_speed_mps_0_5s | 6.71 | 6.43 | **6.57** |
| mid_sprint_share_0_5s | 63.64 | 57.77 | **60.70** |
| mid_sprint_share_0_5s_7mps | 53.82 | 49.55 | **51.69** |
| outfield_stamina_end_permille | 908.1 | 907.6 | **907.8** |
| pct_outfield_behind_ball_at_3s | 76.16 | 70.04 | **73.10** |
| pct_outfield_behind_ball_at_6s | 76.65 | 82.54 | **79.60** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 7.45 | 24.21 | **15.83** |
| time_to_shape_s | 0.89 | 1.24 | **1.07** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 12.78 | 43.17 | **27.98** |
| time_to_shape_static_s | 1.00 | 1.00 | **1.00** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.87 | 15.07 | **16.97** |
| cluster_pct | 4.58 | 4.22 | **4.40** |
| depth_m | 40.29 | 40.03 | **40.16** |
| forward_options_mean | 0.53 | 0.62 | **0.57** |
| nearest_option_dist_m | 12.89 | 13.44 | **13.17** |
| open_options_mean | 3.00 | 3.16 | **3.08** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 63.94 | 64.05 | **63.99** |
| passes_completed_tracked | 106 | 117 | **111.5** |
| release_pass_completed_pct | 33.33 | 36.67 | **35** |
| releases_per_10min | 2.33 | 4 | **3.17** |
| run_abandon_per_10min | 0 | 1 | **0.50** |
| runs_in_behind_per_10min | 0 | 1.67 | **0.83** |
| ticks_with_le1_option_pct | 28.92 | 29.65 | **29.29** |
| width_m | 43.83 | 44.87 | **44.35** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 11.39 | 11.24 | **11.32** |
| accel_gt10_pct | 42.66 | 41.97 | **42.31** |
| accel_mean_mps2 | 11.34 | 11.23 | **11.29** |
| class_time_pct.0 | 6.38 | 5.94 | **6.16** |
| class_time_pct.1 | 2.89 | 3.79 | **3.34** |
| class_time_pct.2 | 69.67 | 67.46 | **68.57** |
| class_time_pct.3 | 21.06 | 22.81 | **21.93** |
| dspeed_max_mps_per_tick | 6.71 | 6.47 | **6.59** |
| heading_change_p95_deg_per_tick_gt3mps | 4.09 | 4.07 | **4.08** |
| heading_change_pct.0_10 | 98.56 | 98.47 | **98.52** |
| heading_change_pct.10_45 | 1.43 | 1.52 | **1.48** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.03 | 6.59 | **6.31** |
| lateral_accel_mean_mps2 | 7.16 | 6.95 | **7.05** |
| reversals_per_player_min | 0.00 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 82.46 | 104.3 | **93.36** |
| side_flips_by_class.0_share_pct | 32.59 | 36.09 | **34.34** |
| side_flips_by_class.1_per_player_min | 36.24 | 29.24 | **32.74** |
| side_flips_by_class.1_share_pct | 6.48 | 6.44 | **6.46** |
| side_flips_by_class.2_per_player_min | 10.68 | 11.28 | **10.98** |
| side_flips_by_class.2_share_pct | 46.12 | 44.33 | **45.22** |
| side_flips_by_class.3_per_player_min | 11.34 | 9.90 | **10.62** |
| side_flips_by_class.3_share_pct | 14.81 | 13.14 | **13.97** |
| side_flips_cause.desired_per_player_min | 5.45 | 6.19 | **5.82** |
| side_flips_cause.filter_per_player_min | 9.13 | 9.07 | **9.10** |
| side_flips_cause.limiter_per_player_min | 0.79 | 0.95 | **0.87** |
| side_flips_cause.sampler_per_player_min | 0.78 | 0.96 | **0.87** |
| side_flips_per_player_min | 16.14 | 17.17 | **16.65** |
| side_flips_schmitt_per_player_min | 35.80 | 35.93 | **35.87** |
| side_flips_speed_ge3_per_player_min | 17.61 | 19.10 | **18.36** |
| side_flips_speed_lt3_per_player_min | 10.86 | 10.59 | **10.72** |
| speed_oscillation_pct | 3.51 | 3.73 | **3.62** |
| turn_rate_mean_deg_per_s | 89.20 | 87.84 | **88.52** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.03 | 0.03 | **0.03** |
| any.events_per_min | 0.17 | 0.17 | **0.17** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.13 | 0.13 | **0.13** |
| any.ticks_per_min | 0.17 | 0.17 | **0.17** |
| correction_vel_corrected_p50_mps | 0.37 | 0.36 | **0.36** |
| correction_vel_corrected_p99_mps | 12.42 | 10.98 | **11.70** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 13.58 | 12.46 | **13.02** |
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
| opponent.ticks_per_min | 0.03 | 0.03 | **0.03** |
| teammate.depth_max_m | 0.07 | 0.00 | **0.04** |
| teammate.depth_mean_m | 0.03 | 0.00 | **0.02** |
| teammate.events_per_min | 0.10 | 0.03 | **0.07** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.13 | 0 | **0.07** |
| teammate.ticks_per_min | 0.13 | 0.03 | **0.08** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.36 | 7.36 | **7.36** |
| depth.mean_cm | 5.02 | 5.02 | **5.02** |
| depth.onset_closing_speed_mean_mps | 3.44 | 3.44 | **3.44** |
| depth.onset_closing_speed_shallow_mean_mps | 3.44 | 3.44 | **3.44** |
| depth.restart_onset_episodes_per_10min | 1 | 1 | **1** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.67 | 0.67 | **0.67** |
| depth.ticks_gt5cm_per_10min | 1 | 1 | **1** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 42.32 | 43.50 | **42.91** |
| dual_chaser_pct_of_loose | 16.79 | 14.72 | **15.76** |
| dual_chaser_ticks_per_min | 397 | 347.6 | **372.3** |
| engagers3_pct_of_carrier_ticks | 0.14 | 0.37 | **0.25** |
| engagers3_ticks_per_min | 0.73 | 2.57 | **1.65** |
| mark_steal_per_defender_min | 0.22 | 0.15 | **0.18** |
| max_simultaneous_chasers | 3.33 | 4.33 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 15 | 22.67 | **18.83** |
| headers_clear | 0.33 | 0.33 | **0.33** |
| headers_pass | 14.33 | 20.67 | **17.50** |
| headers_shot | 0.33 | 1.67 | **1** |
| jumps_gk | 2.33 | 0.67 | **1.50** |
| jumps_outfield | 39 | 46.67 | **42.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.62 | 36.78 | 31-46 |
| width_m | 44.51 | 38.59 | 35-48 |
| stretch_m | 19.10 (outside) | 16.83 (outside) | 7-16 |
| nearest_mate_mean_m | 11.84 | 10.61 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.72 | 5.57 | none published (in-possession mean near 9-10 m, estimate) |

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

