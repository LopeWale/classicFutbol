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
| 5v5 | semi_pro vs amateur | 6 | 5-0-1 | +3.33 (3.27) | +1.00 / +5.67 | 54.93 | 62.26 |
| 5v5 | professional vs semi_pro | 6 | 3-1-2 | +0.67 (1.86) | +0.00 / +1.33 | 59.23 | 54.64 |
| 5v5 | world_class vs professional | 6 | 3-1-2 | +1.33 (3.20) | +1.00 / +1.67 | 60.80 | 62.24 |
| 5v5 | legendary vs world_class | 6 | 4-0-2 | -0.17 (6.08) | -4.33 / +4.00 | 51.58 | 53.25 |
| 5v5 | legendary vs amateur | 6 | 6-0-0 | +6.83 (2.14) | +7.00 / +6.67 | 60.94 | 68.68 |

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
| 5v5 | semi_pro vs amateur | 1 | H | 3-5 | 20-20 | 4.26-3.17 | 50 | 57.33 |
| 5v5 | semi_pro vs amateur | 2 | H | 4-3 | 18-22 | 4.01-3.79 | 45 | 51.40 |
| 5v5 | semi_pro vs amateur | 3 | H | 6-2 | 22-19 | 4.53-3.17 | 53.66 | 58.84 |
| 5v5 | semi_pro vs amateur | 1 | A | 7-0 | 25-15 | 6.13-2.37 | 62.50 | 72.08 |
| 5v5 | semi_pro vs amateur | 2 | A | 7-2 | 24-18 | 5.49-3.63 | 57.14 | 60.23 |
| 5v5 | semi_pro vs amateur | 3 | A | 5-0 | 19-12 | 4.13-1.48 | 61.29 | 73.68 |
| 5v5 | professional vs semi_pro | 1 | H | 4-5 | 23-20 | 4.65-4.16 | 53.49 | 52.77 |
| 5v5 | professional vs semi_pro | 2 | H | 4-3 | 25-15 | 5.95-4.87 | 62.50 | 54.96 |
| 5v5 | professional vs semi_pro | 3 | H | 1-1 | 16-13 | 3.21-3.70 | 55.17 | 46.43 |
| 5v5 | professional vs semi_pro | 1 | A | 4-3 | 22-19 | 4.62-4.43 | 53.66 | 51.03 |
| 5v5 | professional vs semi_pro | 2 | A | 4-5 | 24-13 | 4.44-3.43 | 64.86 | 56.46 |
| 5v5 | professional vs semi_pro | 3 | A | 5-1 | 23-12 | 4.33-2.21 | 65.71 | 66.19 |
| 5v5 | world_class vs professional | 1 | H | 3-3 | 15-14 | 3.77-2.72 | 51.72 | 58.07 |
| 5v5 | world_class vs professional | 2 | H | 5-0 | 25-7 | 5.87-1.26 | 78.12 | 82.35 |
| 5v5 | world_class vs professional | 3 | H | 1-3 | 13-11 | 3.01-2.69 | 54.17 | 52.85 |
| 5v5 | world_class vs professional | 1 | A | 3-5 | 12-17 | 2.33-3.88 | 41.38 | 37.51 |
| 5v5 | world_class vs professional | 2 | A | 6-1 | 25-7 | 4.74-1.39 | 78.12 | 77.34 |
| 5v5 | world_class vs professional | 3 | A | 4-2 | 19-12 | 4.11-2.18 | 61.29 | 65.34 |
| 5v5 | legendary vs world_class | 1 | H | 5-8 | 15-13 | 3.55-3.23 | 53.57 | 52.41 |
| 5v5 | legendary vs world_class | 2 | H | 1-12 | 8-25 | 2.26-5.18 | 24.24 | 30.42 |
| 5v5 | legendary vs world_class | 3 | H | 3-2 | 14-8 | 3.44-2.28 | 63.64 | 60.08 |
| 5v5 | legendary vs world_class | 1 | A | 5-0 | 14-6 | 2.97-1.22 | 70 | 70.77 |
| 5v5 | legendary vs world_class | 2 | A | 5-3 | 12-13 | 2.94-3.02 | 48 | 49.32 |
| 5v5 | legendary vs world_class | 3 | A | 5-0 | 6-6 | 1.37-1.06 | 50 | 56.48 |
| 5v5 | legendary vs amateur | 1 | H | 8-0 | 21-8 | 4.74-1.13 | 72.41 | 80.77 |
| 5v5 | legendary vs amateur | 2 | H | 11-4 | 16-19 | 3.60-3.91 | 45.71 | 47.93 |
| 5v5 | legendary vs amateur | 3 | H | 8-2 | 18-11 | 4.16-1.21 | 62.07 | 77.50 |
| 5v5 | legendary vs amateur | 1 | A | 5-2 | 18-12 | 4.56-2.75 | 60 | 62.39 |
| 5v5 | legendary vs amateur | 2 | A | 10-2 | 17-11 | 4.18-2.11 | 60.71 | 66.43 |
| 5v5 | legendary vs amateur | 3 | A | 9-0 | 22-12 | 5.44-1.62 | 64.71 | 77.06 |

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
| 5v5_semi_pro_vs_amateur_10min_3x1 | 20 **high** / 20.33 **high** | 48.45 / 44.12 | 0 **low** / 0.67 | 0 **low** / 0 **low** | 0 / 0 | 84.58 / 86.28 |
| 5v5_amateur_vs_semi_pro_10min_3x1 | 15 **high** / 22.67 **high** | 35.74 **low** / 51.96 **high** | 0.67 / 0.33 | 0 **low** / 0 **low** | 0 / 0 | 85.05 / 88.98 |
| 5v5_professional_vs_semi_pro_10min_3x1 | 21.33 **high** / 16 **high** | 52.96 **high** / 57.95 **high** | 1 / 0 **low** | 0.33 / 0 **low** | 0 / 0 | 86.89 / 87.16 |
| 5v5_semi_pro_vs_professional_10min_3x1 | 14.67 **high** / 23 **high** | 48.36 / 49.46 | 0.67 / 1.33 | 0 **low** / 0.33 | 0 / 0 | 85.94 / 89.40 |
| 5v5_world_class_vs_professional_10min_3x1 | 17.67 **high** / 10.67 | 46.60 / 56.28 **high** | 1.67 / 0.33 | 0.67 **high** / 0 **low** | 0 / 0 | 88.96 / 87.89 |
| 5v5_professional_vs_world_class_10min_3x1 | 12 / 18.67 **high** | 60.39 **high** / 58.21 **high** | 1 / 2 | 0 **low** / 0 **low** | 0 / 0 | 86.84 / 87.17 |
| 5v5_legendary_vs_world_class_10min_3x1 | 12.33 **high** / 15.33 **high** | 55.99 **high** / 73.04 **high** | 3.67 **high** / 2.33 **high** | 0 **low** / 0.33 | 0 / 0 | 87.94 / 86.21 |
| 5v5_world_class_vs_legendary_10min_3x1 | 8.33 / 10.67 | 59.40 **high** / 76.19 **high** | 1 / 0.67 | 0.67 **high** / 0 **low** | 0 / 0 | 87.41 / 86.44 |
| 5v5_legendary_vs_amateur_10min_3x1 | 18.33 **high** / 12.67 **high** | 64.19 **high** / 32.87 **low** | 1.67 / 1.33 | 0 **low** / 0.33 | 0 / 0 | 84.75 / 83.85 |
| 5v5_amateur_vs_legendary_10min_3x1 | 11.67 / 19 **high** | 34.34 **low** / 57.82 **high** | 0.67 / 2.33 **high** | 0 **low** / 0.33 | 0 / 0 | 84.66 / 87.66 |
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
| 1 | `00eec3bf9133f7d6` | |
| 2 | `4ee0ef46a67042c0` | |
| 3 | `5b793f49b763b8be` | |

Match meta (mean over seeds): goals_total = 7.67, open_play_minutes = 10.01, open_play_pct_of_ticks = 91.31, shots_total = 40.33, ticks_simulated = 39452

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0.67 | **0.33** |
| goals | 4.33 | 3.33 | **3.83** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 85.06 | 88.85 | **86.96** |
| possession_pct | 51.61 | 48.39 | **50** |
| shots | 20 | 20.33 | **20.17** |
| shots_on_target | 9.67 | 9 | **9.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 20 | 20.33 | **20.17** |
| goals_per_shot | 0.21 | 0.16 | **0.19** |
| mean_distance_m | 10.42 | 12.12 | **11.27** |
| outside_box_pct | 37.42 | 60.99 | **49.21** |
| penalties | 0 | 0 | **0** |
| per_10min | 19.99 | 20.32 | **20.15** |
| sot_pct | 48.45 | 44.12 | **46.29** |
| xg | 4.27 | 3.38 | **3.82** |
| xg_per_10min | 4.26 | 3.37 | **3.82** |
| xg_per_shot | 0.21 | 0.17 | **0.19** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 155.9 | 141.6 | **148.7** |
| clearances_per_10min | 2.33 | 2.33 | **2.33** |
| completion.ground_pct | 88.91 | 91.33 | **90.12** |
| completion.lofted_pct | 54.56 | 43.45 | **49.01** |
| completion.switch_pct | 22.22 | 12.50 | **17.36** |
| completion.through_pct | 81.45 | 79.16 | **80.31** |
| completion_pct | 84.58 | 86.28 | **85.43** |
| forward_share_pct | 54.92 | 57.10 | **56.01** |
| ground_share_pct | 60.01 | 71.72 | **65.87** |
| intercepted_pct | 11.95 | 11.62 | **11.79** |
| lofted_share_pct | 4.53 | 4.96 | **4.75** |
| mean_length_m | 12.63 | 11.85 | **12.24** |
| restart_passes_per_10min | 15.99 | 14.32 | **15.16** |
| switch_share_pct | 1.52 | 1.20 | **1.36** |
| through_share_pct | 35.45 | 23.32 | **29.39** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 14.65 | 22.65 | **18.65** |
| interceptions_per_10min | 16.32 | 18.66 | **17.49** |
| tackle_attempts_per_10min | 15.65 | 9.99 | **12.82** |
| tackle_success_pct | 48.31 | 85.19 | **66.75** |
| tackles_won_per_10min | 7.99 | 7.99 | **7.99** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.36 | 0.35 | **0.35** |
| closing_down_median_s | 0.11 | 0.19 | **0.15** |
| closing_down_unpressed_pct | 46.00 | 46.42 | **46.21** |
| pressure_share_pct | 37.04 | 39.94 | **38.49** |
| receptions_per_10min | 162.6 | 176.6 | **169.6** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 15.87 | 20.37 | **18.12** |
| goals_within_10s_per_10min | 2.00 | 1.67 | **1.83** |
| high_turnovers_won_per_10min | 9.66 | 8.00 | **8.83** |
| shot_pct_of_high_turnovers | 65.08 | 64.81 | **64.95** |
| shots_within_10s_per_10min | 6.66 | 5.66 | **6.16** |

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
| carrier_episodes_per_10min | 14.65 | 11.66 | **13.16** |
| controlled_player_episodes_per_10min | 69.29 | 69.28 | **69.29** |
| episodes_per_10min | 107.6 | 107.6 | **107.6** |
| initiated_per_10min | 46.97 | 60.62 | **53.80** |
| off_ball_episodes_per_10min | 81.28 | 81.28 | **81.28** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 10.48 | 64.29 | **37.38** |
| catches | 1.33 | 5 | **3.17** |
| claims_non_save | 2.33 | 1.33 | **1.83** |
| dive.count | 9.33 | 10.33 | **9.83** |
| dive.down_max_ticks | 39 | 42.33 | **40.67** |
| dive.down_mean_ticks | 12.53 | 19.64 | **16.09** |
| dive.duration_max_ticks | 54.33 | 67.33 | **60.83** |
| dive.duration_mean_ticks | 28.54 | 32.42 | **30.48** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 0 | 11.36 | **5.68** |
| dive.live_ball_down.airborne_ticks_per_10min | 122.9 | 127.6 | **125.2** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 154.9 | 150.5 | **152.7** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 15.66 | 27.31 | **21.49** |
| dive.live_ball_down_ticks | 170.7 | 178 | **174.3** |
| dive.live_ball_down_ticks_per_10min | 170.6 | 177.9 | **174.2** |
| dive.per_10min | 9.33 | 10.33 | **9.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 55.59 | 60.50 | **58.05** |
| excursion_mean_s | 0.11 | 0 | **0.05** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 3.67 | 6.33 | **5** |
| goals_conceded | 3.33 | 4.33 | **3.83** |
| goals_conceded_gk_gt3m_off_line | 2.33 | 2.67 | **2.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.96 | 1.93 | **1.44** |
| hands.hold_mean_s | 1.27 | 1.37 | **1.32** |
| hands.holds | 1.33 | 5.33 | **3.33** |
| line_dist_at_conceded_shot_mean_m | 2.98 | 3.01 | **3.00** |
| line_dist_max_m | 5.45 | 5.28 | **5.37** |
| line_dist_mean_m | 3.05 | 3.05 | **3.05** |
| parries | 7 | 2.33 | **4.67** |
| parry_central_rest_pct | 6.67 | 0 | **3.33** |
| pct_outside_6yd | 0.02 | 0 | **0.01** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 1 | 0 | **0.50** |
| rush_count | 0.33 | 0 | **0.17** |
| rush_per_10min | 0.33 | 0 | **0.17** |
| saves | 9.67 | 8 | **8.83** |
| tips_over | 1.33 | 0.67 | **1** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.02 | 9.03 | **9.03** |
| attacking.anchor_dist_m.forward | 12.06 | 13.16 | **12.61** |
| attacking.anchor_dist_m.goalkeeper | 1.15 | 1.20 | **1.18** |
| attacking.anchor_dist_m.midfielder | 15.52 | 15.42 | **15.47** |
| attacking.anchor_dist_shape_m.defender | 5.32 | 5.37 | **5.35** |
| attacking.anchor_dist_shape_m.forward | 9.10 | 9.35 | **9.22** |
| attacking.anchor_dist_shape_m.midfielder | 9.35 | 9.95 | **9.65** |
| attacking.bbox_area_m2 | 365.8 | 358.3 | **362.1** |
| attacking.bbox_depth_m | 21.02 | 20.15 | **20.58** |
| attacking.bbox_width_m | 17.30 | 17.64 | **17.47** |
| attacking.length_m | 21.02 | 20.15 | **20.58** |
| attacking.nearest_mate_mean_m | 11.26 | 11.12 | **11.19** |
| attacking.nearest_mate_p10_m | 4.75 | 4.53 | **4.64** |
| attacking.pct_of_open_play | 49.66 | 50.34 | **50** |
| attacking.stretch_m | 10.05 | 9.91 | **9.98** |
| attacking.width_m | 17.30 | 17.64 | **17.47** |
| defending.anchor_dist_m.defender | 8.86 | 8.67 | **8.76** |
| defending.anchor_dist_m.forward | 14.16 | 15.04 | **14.60** |
| defending.anchor_dist_m.goalkeeper | 1.35 | 1.36 | **1.35** |
| defending.anchor_dist_m.midfielder | 13.11 | 14.02 | **13.57** |
| defending.anchor_dist_shape_m.defender | 7.65 | 7.61 | **7.63** |
| defending.anchor_dist_shape_m.forward | 8.63 | 8.37 | **8.50** |
| defending.anchor_dist_shape_m.midfielder | 7.05 | 7.72 | **7.38** |
| defending.bbox_area_m2 | 321.9 | 301.5 | **311.7** |
| defending.bbox_depth_m | 17.41 | 16.81 | **17.11** |
| defending.bbox_width_m | 17.88 | 17.24 | **17.56** |
| defending.length_m | 17.41 | 16.81 | **17.11** |
| defending.line_x_std_m | 4.93 | 4.57 | **4.75** |
| defending.line_x_variance_m2 | 35.92 | 31.15 | **33.53** |
| defending.nearest_mate_mean_m | 10.77 | 10.47 | **10.62** |
| defending.nearest_mate_p10_m | 5.50 | 5.27 | **5.39** |
| defending.pct_of_open_play | 50.34 | 49.66 | **50** |
| defending.pct_outfield_behind_ball | 64.55 | 63.64 | **64.10** |
| defending.stretch_m | 9.13 | 8.78 | **8.96** |
| defending.swarm2_pct | 0.25 | 0.54 | **0.40** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 17.88 | 17.24 | **17.56** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 29.31 | 24.31 | **26.81** |
| counterpress_pct | 42.14 | 32.73 | **37.44** |
| forward_recovery_speed_mps_0_5s | 6.25 | 6.03 | **6.14** |
| forward_sprint_share_0_5s | 53.65 | 50.98 | **52.32** |
| forward_sprint_share_0_5s_7mps | 43.41 | 40.34 | **41.88** |
| forwards_staying_high_mean | 0.79 | 0.94 | **0.87** |
| in_shape_at_turnover_pct | 43.32 | 37.01 | **40.17** |
| mid_recovery_speed_mps_0_5s | 6.47 | 6.33 | **6.40** |
| mid_sprint_share_0_5s | 58.91 | 55.30 | **57.11** |
| mid_sprint_share_0_5s_7mps | 50.25 | 46.87 | **48.56** |
| outfield_stamina_end_permille | 985.2 | 988.8 | **987** |
| pct_outfield_behind_ball_at_3s | 68.23 | 65.12 | **66.67** |
| pct_outfield_behind_ball_at_6s | 64.51 | 59.82 | **62.17** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 12.55 | 9.09 | **10.82** |
| time_to_shape_s | 1.02 | 1.23 | **1.13** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 31.97 | 36.94 | **34.46** |
| time_to_shape_static_s | 0.65 | 1.08 | **0.87** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 23.55 | 21.23 | **22.39** |
| cluster_pct | 1.44 | 1.59 | **1.52** |
| depth_m | 20.83 | 19.98 | **20.40** |
| forward_options_mean | 0.22 | 0.20 | **0.21** |
| nearest_option_dist_m | 13.25 | 12.63 | **12.94** |
| open_options_mean | 1.16 | 1.18 | **1.17** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 59.40 | 64.49 | **61.94** |
| passes_completed_tracked | 128.3 | 118.7 | **123.5** |
| release_pass_completed_pct | 70.32 | 66.67 | **68.49** |
| releases_per_10min | 14.66 | 6.00 | **10.33** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 7.99 | 3.66 | **5.83** |
| ticks_with_le1_option_pct | 60.33 | 59.56 | **59.95** |
| width_m | 17.41 | 17.56 | **17.48** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.51 | 12.60 | **12.55** |
| accel_gt10_pct | 48.01 | 48.00 | **48.00** |
| accel_mean_mps2 | 12.47 | 12.55 | **12.51** |
| class_time_pct.0 | 12.32 | 12.03 | **12.17** |
| class_time_pct.1 | 7.17 | 7.58 | **7.37** |
| class_time_pct.2 | 60.02 | 59.84 | **59.93** |
| class_time_pct.3 | 20.49 | 20.55 | **20.52** |
| dspeed_max_mps_per_tick | 6.55 | 6.35 | **6.45** |
| heading_change_p95_deg_per_tick_gt3mps | 4.56 | 4.50 | **4.53** |
| heading_change_pct.0_10 | 98.23 | 98.15 | **98.19** |
| heading_change_pct.10_45 | 1.76 | 1.85 | **1.80** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0 | **0** |
| heading_sign_flips_per_player_min | 12.16 | 10.24 | **11.20** |
| lateral_accel_mean_mps2 | 8.58 | 8.40 | **8.49** |
| reversals_per_player_min | 0 | 0 | **0** |
| side_flips_by_class.0_per_player_min | 102.8 | 84.49 | **93.65** |
| side_flips_by_class.0_share_pct | 43.54 | 38.95 | **41.24** |
| side_flips_by_class.1_per_player_min | 25.10 | 23.77 | **24.44** |
| side_flips_by_class.1_share_pct | 6.20 | 6.86 | **6.53** |
| side_flips_by_class.2_per_player_min | 19.42 | 19.01 | **19.22** |
| side_flips_by_class.2_share_pct | 40.23 | 43.56 | **41.90** |
| side_flips_by_class.3_per_player_min | 14.24 | 13.51 | **13.87** |
| side_flips_by_class.3_share_pct | 10.03 | 10.63 | **10.33** |
| side_flips_cause.desired_per_player_min | 13.17 | 11.34 | **12.25** |
| side_flips_cause.filter_per_player_min | 13.44 | 12.06 | **12.75** |
| side_flips_cause.limiter_per_player_min | 1.00 | 1.35 | **1.18** |
| side_flips_cause.sampler_per_player_min | 1.42 | 1.36 | **1.39** |
| side_flips_per_player_min | 29.03 | 26.11 | **27.57** |
| side_flips_schmitt_per_player_min | 42.18 | 40.43 | **41.31** |
| side_flips_speed_ge3_per_player_min | 37.79 | 33.17 | **35.48** |
| side_flips_speed_lt3_per_player_min | 10.27 | 10.69 | **10.48** |
| speed_oscillation_pct | 4.68 | 4.84 | **4.76** |
| turn_rate_mean_deg_per_s | 107.2 | 106.1 | **106.6** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.08 | 0.08 | **0.08** |
| any.depth_mean_m | 0.08 | 0.08 | **0.08** |
| any.events_per_min | 0.10 | 0.10 | **0.10** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.03 | 0.03 | **0.03** |
| any.ticks_per_min | 0.20 | 0.20 | **0.20** |
| correction_vel_corrected_p50_mps | 0.45 | 0.41 | **0.43** |
| correction_vel_corrected_p99_mps | 11.95 | 11.14 | **11.55** |
| correction_vel_corrected_pct | 0.09 | 0.08 | **0.08** |
| correction_vel_max_mps | 13.26 | 11.68 | **12.47** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.06 | 0.05 | **0.06** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.03 | 0.03 | **0.03** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.13 | 0.13 | **0.13** |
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
| depth.carrier_episode_mean_ticks | 4 | 4 | **4** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 8.00 | 8.00 | **8.00** |
| depth.mean_cm | 7.90 | 7.90 | **7.90** |
| depth.onset_closing_speed_mean_mps | 7.82 | 7.82 | **7.82** |
| depth.onset_closing_speed_shallow_mean_mps | 7.82 | 7.82 | **7.82** |
| depth.restart_onset_episodes_per_10min | 0.33 | 0.33 | **0.33** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 34.19 | 34.90 | **34.54** |
| dual_chaser_pct_of_loose | 15.99 | 15.88 | **15.93** |
| dual_chaser_ticks_per_min | 308.3 | 306.2 | **307.2** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0 | 0.07 | **0.03** |
| max_simultaneous_chasers | 3.67 | 4 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4.33 | 6 | **5.17** |
| headers_clear | 1 | 1.67 | **1.33** |
| headers_pass | 1 | 2 | **1.50** |
| headers_shot | 2.33 | 2.33 | **2.33** |
| jumps_gk | 10 | 9.67 | **9.83** |
| jumps_outfield | 13.67 | 14 | **13.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.58 | 17.11 | 31-46 |
| width_m | 17.47 | 17.56 | 35-48 |
| stretch_m | 9.98 | 8.96 | 7-16 |
| nearest_mate_mean_m | 11.19 | 10.62 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.64 | 5.39 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 amateur vs semi_pro (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `bfba80d28871c03a` | |
| 2 | `be237ee5d9ee3503` | |
| 3 | `20960668ce5d6d35` | |

Match meta (mean over seeds): goals_total = 7, open_play_minutes = 10.00, open_play_pct_of_ticks = 91.94, shots_total = 37.67, ticks_simulated = 39182.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 0.33 | **0.50** |
| goals | 0.67 | 6.33 | **3.50** |
| offsides | 0 | 0.67 | **0.33** |
| passes_completed_pct | 89.32 | 87.28 | **88.30** |
| possession_pct | 44.96 | 55.04 | **50** |
| shots | 15 | 22.67 | **18.83** |
| shots_on_target | 5.33 | 11.67 | **8.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 15 | 22.67 | **18.83** |
| goals_per_shot | 0.04 | 0.28 | **0.16** |
| mean_distance_m | 12.29 | 9.69 | **10.99** |
| outside_box_pct | 67.22 | 26.07 | **46.65** |
| penalties | 0 | 0 | **0** |
| per_10min | 14.99 | 22.66 | **18.83** |
| sot_pct | 35.74 | 51.96 | **43.85** |
| xg | 2.49 | 5.25 | **3.87** |
| xg_per_10min | 2.49 | 5.25 | **3.87** |
| xg_per_shot | 0.16 | 0.23 | **0.20** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 140.6 | 166.6 | **153.6** |
| clearances_per_10min | 2.67 | 2.67 | **2.67** |
| completion.ground_pct | 87.99 | 92.04 | **90.02** |
| completion.lofted_pct | 50 | 55.56 | **52.78** |
| completion.switch_pct | 33.33 | 50 | **41.67** |
| completion.through_pct | 79.94 | 89.19 | **84.57** |
| completion_pct | 85.05 | 88.98 | **87.01** |
| forward_share_pct | 58.95 | 48.41 | **53.68** |
| ground_share_pct | 77.48 | 61.83 | **69.65** |
| intercepted_pct | 13.80 | 9.03 | **11.41** |
| lofted_share_pct | 3.84 | 5.32 | **4.58** |
| mean_length_m | 12.71 | 11.88 | **12.29** |
| restart_passes_per_10min | 17.32 | 11.33 | **14.33** |
| switch_share_pct | 1.64 | 1.21 | **1.42** |
| through_share_pct | 18.68 | 32.85 | **25.76** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 18.33 | 15.33 | **16.83** |
| interceptions_per_10min | 14.99 | 19.32 | **17.16** |
| tackle_attempts_per_10min | 4.67 | 19.33 | **12.00** |
| tackle_success_pct | 61.11 | 44.20 | **52.66** |
| tackles_won_per_10min | 2.67 | 8.33 | **5.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.34 | 0.40 | **0.37** |
| closing_down_median_s | 0.08 | 0.18 | **0.13** |
| closing_down_unpressed_pct | 46.34 | 48.02 | **47.18** |
| pressure_share_pct | 40.07 | 27.10 | **33.58** |
| receptions_per_10min | 187.6 | 155.6 | **171.6** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 6.67 | 17.78 | **12.22** |
| goals_within_10s_per_10min | 0.33 | 2.00 | **1.17** |
| high_turnovers_won_per_10min | 4.33 | 10.00 | **7.16** |
| shot_pct_of_high_turnovers | 50 | 55.28 | **52.64** |
| shots_within_10s_per_10min | 3 | 5.66 | **4.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.67 | **0.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 0.33 | **0.50** |
| fouls.challenge_per_10min | 0.67 | 0.33 | **0.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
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
| carrier_episodes_per_10min | 10.00 | 16.66 | **13.33** |
| controlled_player_episodes_per_10min | 72.30 | 77.30 | **74.80** |
| episodes_per_10min | 106.6 | 106.6 | **106.6** |
| initiated_per_10min | 50.31 | 56.31 | **53.31** |
| off_ball_episodes_per_10min | 79.97 | 79.97 | **79.97** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 37.12 | 44.64 | **40.88** |
| catches | 3.33 | 3 | **3.17** |
| claims_non_save | 2.67 | 0 | **1.33** |
| dive.count | 11.67 | 7.33 | **9.50** |
| dive.down_max_ticks | 39.67 | 34.67 | **37.17** |
| dive.down_mean_ticks | 17.56 | 19.03 | **18.29** |
| dive.duration_max_ticks | 56.33 | 45.67 | **51** |
| dive.duration_mean_ticks | 27.34 | 29.83 | **28.59** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 13.29 | 0 | **6.64** |
| dive.live_ball_down.airborne_ticks_per_10min | 114.0 | 87.32 | **100.6** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 137.3 | 109.0 | **123.1** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 14.33 | 20.00 | **17.16** |
| dive.live_ball_down_ticks | 151.7 | 129 | **140.3** |
| dive.live_ball_down_ticks_per_10min | 151.6 | 129.0 | **140.3** |
| dive.per_10min | 11.66 | 7.33 | **9.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 54.78 | 56.69 | **55.73** |
| excursion_mean_s | 0.18 | 0 | **0.09** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 6 | 3 | **4.50** |
| goals_conceded | 6.33 | 0.67 | **3.50** |
| goals_conceded_gk_gt3m_off_line | 3 | 0.67 | **1.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.54 | 1.58 | **1.56** |
| hands.hold_mean_s | 1.29 | 1.48 | **1.38** |
| hands.holds | 3.67 | 3 | **3.33** |
| line_dist_at_conceded_shot_mean_m | 2.94 | 1.06 | **2.00** |
| line_dist_max_m | 5.46 | 4.91 | **5.18** |
| line_dist_mean_m | 3.02 | 3.09 | **3.06** |
| parries | 4.33 | 2 | **3.17** |
| parry_central_rest_pct | 6.67 | 0 | **3.33** |
| pct_outside_6yd | 0.03 | 0 | **0.02** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 1 | 0 | **0.50** |
| rush_per_10min | 1.00 | 0 | **0.50** |
| saves | 9 | 7 | **8** |
| tips_over | 1.33 | 2 | **1.67** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.80 | 10.41 | **9.60** |
| attacking.anchor_dist_m.forward | 12.43 | 11.74 | **12.08** |
| attacking.anchor_dist_m.goalkeeper | 1.18 | 1.11 | **1.15** |
| attacking.anchor_dist_m.midfielder | 15.63 | 16.81 | **16.22** |
| attacking.anchor_dist_shape_m.defender | 4.94 | 5.27 | **5.11** |
| attacking.anchor_dist_shape_m.forward | 8.77 | 9.64 | **9.20** |
| attacking.anchor_dist_shape_m.midfielder | 10.25 | 9.86 | **10.05** |
| attacking.bbox_area_m2 | 348.0 | 362.1 | **355.1** |
| attacking.bbox_depth_m | 20.29 | 20.81 | **20.55** |
| attacking.bbox_width_m | 17.15 | 17.49 | **17.32** |
| attacking.length_m | 20.29 | 20.81 | **20.55** |
| attacking.nearest_mate_mean_m | 10.94 | 11.24 | **11.09** |
| attacking.nearest_mate_p10_m | 4.60 | 4.36 | **4.48** |
| attacking.pct_of_open_play | 50.06 | 49.94 | **50** |
| attacking.stretch_m | 9.80 | 10.12 | **9.96** |
| attacking.width_m | 17.15 | 17.49 | **17.32** |
| defending.anchor_dist_m.defender | 8.53 | 8.71 | **8.62** |
| defending.anchor_dist_m.forward | 16.79 | 13.67 | **15.23** |
| defending.anchor_dist_m.goalkeeper | 1.41 | 1.28 | **1.35** |
| defending.anchor_dist_m.midfielder | 15.30 | 13.06 | **14.18** |
| defending.anchor_dist_shape_m.defender | 8.27 | 7.60 | **7.93** |
| defending.anchor_dist_shape_m.forward | 9.13 | 8.13 | **8.63** |
| defending.anchor_dist_shape_m.midfielder | 8.51 | 7.34 | **7.92** |
| defending.bbox_area_m2 | 257.1 | 322.5 | **289.8** |
| defending.bbox_depth_m | 15.11 | 17.51 | **16.31** |
| defending.bbox_width_m | 16.55 | 17.95 | **17.25** |
| defending.length_m | 15.11 | 17.51 | **16.31** |
| defending.line_x_std_m | 4.16 | 4.68 | **4.42** |
| defending.line_x_variance_m2 | 28.18 | 33.45 | **30.82** |
| defending.nearest_mate_mean_m | 9.58 | 10.96 | **10.27** |
| defending.nearest_mate_p10_m | 4.66 | 6.00 | **5.33** |
| defending.pct_of_open_play | 49.94 | 50.06 | **50** |
| defending.pct_outfield_behind_ball | 58.33 | 70.04 | **64.18** |
| defending.stretch_m | 8.18 | 9.11 | **8.65** |
| defending.swarm2_pct | 0.32 | 0.38 | **0.35** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.55 | 17.95 | **17.25** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 26.32 | 19.66 | **22.99** |
| counterpress_pct | 32.61 | 35.84 | **34.22** |
| forward_recovery_speed_mps_0_5s | 5.95 | 6.31 | **6.13** |
| forward_sprint_share_0_5s | 49.17 | 54.65 | **51.91** |
| forward_sprint_share_0_5s_7mps | 37.61 | 43.56 | **40.59** |
| forwards_staying_high_mean | 0.88 | 0.80 | **0.84** |
| in_shape_at_turnover_pct | 23.22 | 52.96 | **38.09** |
| mid_recovery_speed_mps_0_5s | 6.42 | 6.36 | **6.39** |
| mid_sprint_share_0_5s | 57.59 | 55.37 | **56.48** |
| mid_sprint_share_0_5s_7mps | 48.26 | 47.14 | **47.70** |
| outfield_stamina_end_permille | 986.2 | 983.3 | **984.8** |
| pct_outfield_behind_ball_at_3s | 54.16 | 76.27 | **65.22** |
| pct_outfield_behind_ball_at_6s | 63.94 | 67.55 | **65.75** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 10.11 | 13.03 | **11.57** |
| time_to_shape_s | 1.61 | 0.84 | **1.23** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 47.68 | 33.75 | **40.72** |
| time_to_shape_static_s | 1.88 | 0.60 | **1.24** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.86 | 25.01 | **22.43** |
| cluster_pct | 1.20 | 2.33 | **1.76** |
| depth_m | 20.67 | 20.63 | **20.65** |
| forward_options_mean | 0.32 | 0.13 | **0.22** |
| nearest_option_dist_m | 12.52 | 13.10 | **12.81** |
| open_options_mean | 1.45 | 1.15 | **1.30** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 66.65 | 63.94 | **65.29** |
| passes_completed_tracked | 115 | 146.3 | **130.7** |
| release_pass_completed_pct | 57.34 | 80.96 | **69.15** |
| releases_per_10min | 9.00 | 20.66 | **14.83** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 4.33 | 7.99 | **6.16** |
| ticks_with_le1_option_pct | 48.47 | 62.37 | **55.42** |
| width_m | 17.26 | 17.75 | **17.50** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.83 | 12.60 | **12.71** |
| accel_gt10_pct | 49.32 | 48.06 | **48.69** |
| accel_mean_mps2 | 12.78 | 12.58 | **12.68** |
| class_time_pct.0 | 11.99 | 12.18 | **12.08** |
| class_time_pct.1 | 8.13 | 7.14 | **7.63** |
| class_time_pct.2 | 59.44 | 59.02 | **59.23** |
| class_time_pct.3 | 20.45 | 21.66 | **21.05** |
| dspeed_max_mps_per_tick | 6.21 | 6.58 | **6.39** |
| heading_change_p95_deg_per_tick_gt3mps | 4.66 | 4.60 | **4.63** |
| heading_change_pct.0_10 | 98.06 | 97.98 | **98.02** |
| heading_change_pct.10_45 | 1.92 | 2.00 | **1.96** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 11.04 | 12.11 | **11.57** |
| lateral_accel_mean_mps2 | 8.48 | 8.73 | **8.61** |
| reversals_per_player_min | 0 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 87.86 | 101.5 | **94.69** |
| side_flips_by_class.0_share_pct | 38.61 | 41.97 | **40.29** |
| side_flips_by_class.1_per_player_min | 26.16 | 26.50 | **26.33** |
| side_flips_by_class.1_share_pct | 7.80 | 6.42 | **7.11** |
| side_flips_by_class.2_per_player_min | 19.34 | 20.01 | **19.68** |
| side_flips_by_class.2_share_pct | 42.16 | 40.13 | **41.14** |
| side_flips_by_class.3_per_player_min | 15.26 | 15.56 | **15.41** |
| side_flips_by_class.3_share_pct | 11.43 | 11.48 | **11.46** |
| side_flips_cause.desired_per_player_min | 11.32 | 12.73 | **12.02** |
| side_flips_cause.filter_per_player_min | 13.13 | 13.96 | **13.54** |
| side_flips_cause.limiter_per_player_min | 1.34 | 1.18 | **1.26** |
| side_flips_cause.sampler_per_player_min | 1.47 | 1.58 | **1.52** |
| side_flips_per_player_min | 27.26 | 29.45 | **28.35** |
| side_flips_schmitt_per_player_min | 41.85 | 41.70 | **41.78** |
| side_flips_speed_ge3_per_player_min | 34.17 | 38.46 | **36.32** |
| side_flips_speed_lt3_per_player_min | 12.54 | 11.17 | **11.86** |
| speed_oscillation_pct | 4.88 | 4.81 | **4.85** |
| turn_rate_mean_deg_per_s | 110.4 | 110.3 | **110.4** |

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
| correction_vel_corrected_p50_mps | 0.39 | 0.39 | **0.39** |
| correction_vel_corrected_p99_mps | 11.97 | 9.75 | **10.86** |
| correction_vel_corrected_pct | 0.09 | 0.09 | **0.09** |
| correction_vel_max_mps | 12.79 | 12.58 | **12.69** |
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
| cruise_over72_pct | 33.58 | 33.29 | **33.43** |
| dual_chaser_pct_of_loose | 17.39 | 14.88 | **16.13** |
| dual_chaser_ticks_per_min | 333.6 | 285.6 | **309.6** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.13 | 0.04 | **0.09** |
| max_simultaneous_chasers | 4 | 3.67 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 10.67 | 3.33 | **7** |
| headers_clear | 3 | 0.33 | **1.67** |
| headers_pass | 4.33 | 1.33 | **2.83** |
| headers_shot | 3.33 | 1.67 | **2.50** |
| jumps_gk | 10.33 | 6.67 | **8.50** |
| jumps_outfield | 17.33 | 14.67 | **16** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.55 | 16.31 | 31-46 |
| width_m | 17.32 | 17.25 | 35-48 |
| stretch_m | 9.96 | 8.65 | 7-16 |
| nearest_mate_mean_m | 11.09 | 10.27 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.48 | 5.33 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs semi_pro (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `63cc343c83e3a227` | |
| 2 | `794792f9f4df8d85` | |
| 3 | `ca3c4c014ef57ee5` | |

Match meta (mean over seeds): goals_total = 6, open_play_minutes = 10, open_play_pct_of_ticks = 93.06, shots_total = 37.33, ticks_simulated = 38711.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 0 | **0.50** |
| goals | 3 | 3 | **3** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 85.68 | 86.82 | **86.25** |
| possession_pct | 49.94 | 50.06 | **50** |
| shots | 21.33 | 16 | **18.67** |
| shots_on_target | 11.33 | 9.33 | **10.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 21.33 | 16 | **18.67** |
| goals_per_shot | 0.13 | 0.18 | **0.15** |
| mean_distance_m | 10.32 | 9.24 | **9.78** |
| outside_box_pct | 30.01 | 25.13 | **27.57** |
| penalties | 0 | 0 | **0** |
| per_10min | 21.33 | 16 | **18.67** |
| sot_pct | 52.96 | 57.95 | **55.45** |
| xg | 4.60 | 4.24 | **4.42** |
| xg_per_10min | 4.60 | 4.24 | **4.42** |
| xg_per_shot | 0.21 | 0.27 | **0.24** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 178 | 175.3 | **176.7** |
| clearances_per_10min | 2 | 1.67 | **1.83** |
| completion.ground_pct | 90.63 | 91.81 | **91.22** |
| completion.lofted_pct | 59.72 | 50.83 | **55.28** |
| completion.switch_pct | 52.78 | 61.11 | **56.94** |
| completion.through_pct | 82.88 | 84.59 | **83.74** |
| completion_pct | 86.89 | 87.16 | **87.03** |
| forward_share_pct | 52.44 | 52.94 | **52.69** |
| ground_share_pct | 64.04 | 56.64 | **60.34** |
| intercepted_pct | 10.86 | 12.26 | **11.56** |
| lofted_share_pct | 4.31 | 4.92 | **4.61** |
| mean_length_m | 12.06 | 12.81 | **12.43** |
| restart_passes_per_10min | 14.33 | 10.67 | **12.50** |
| switch_share_pct | 1.69 | 1.33 | **1.51** |
| through_share_pct | 31.65 | 38.45 | **35.05** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 22.67 | 21.67 | **22.17** |
| interceptions_per_10min | 21.67 | 19.33 | **20.50** |
| tackle_attempts_per_10min | 30.67 | 23.67 | **27.17** |
| tackle_success_pct | 47.48 | 52.85 | **50.16** |
| tackles_won_per_10min | 14.33 | 12.67 | **13.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.27 | 0.37 | **0.32** |
| closing_down_median_s | 0.06 | 0.12 | **0.09** |
| closing_down_unpressed_pct | 45.48 | 44.27 | **44.87** |
| pressure_share_pct | 36.36 | 35.83 | **36.10** |
| receptions_per_10min | 198 | 206 | **202** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 10.56 | 6.25 | **8.40** |
| goals_within_10s_per_10min | 1.33 | 1 | **1.17** |
| high_turnovers_won_per_10min | 13.33 | 10.67 | **12** |
| shot_pct_of_high_turnovers | 55.60 | 56.25 | **55.92** |
| shots_within_10s_per_10min | 8 | 6.67 | **7.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0.67 | **0.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 0 | **0.50** |
| fouls.challenge_per_10min | 1 | 0 | **0.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1 | 0 | **0.50** |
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
| carrier_episodes_per_10min | 17.67 | 21.67 | **19.67** |
| controlled_player_episodes_per_10min | 72.67 | 73.67 | **73.17** |
| episodes_per_10min | 110.7 | 110.7 | **110.7** |
| initiated_per_10min | 59.33 | 51.33 | **55.33** |
| off_ball_episodes_per_10min | 71.33 | 71.33 | **71.33** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 26.39 | 50.79 | **38.59** |
| catches | 2 | 6 | **4** |
| claims_non_save | 0.67 | 1 | **0.83** |
| dive.count | 7.33 | 13 | **10.17** |
| dive.down_max_ticks | 29.67 | 35.67 | **32.67** |
| dive.down_mean_ticks | 17.03 | 17.98 | **17.50** |
| dive.duration_max_ticks | 40.33 | 47 | **43.67** |
| dive.duration_mean_ticks | 26.31 | 27.06 | **26.68** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 8.33 | 5.29 | **6.81** |
| dive.live_ball_down.airborne_ticks_per_10min | 85.33 | 116 | **100.7** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 108 | 151.3 | **129.7** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 19.33 | 16.33 | **17.83** |
| dive.live_ball_down_ticks | 127.3 | 167.7 | **147.5** |
| dive.live_ball_down_ticks_per_10min | 127.3 | 167.7 | **147.5** |
| dive.per_10min | 7.33 | 13 | **10.17** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 50.31 | 53.14 | **51.72** |
| excursion_mean_s | 0 | 0.13 | **0.06** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 2.67 | 7 | **4.83** |
| goals_conceded | 3 | 3 | **3** |
| goals_conceded_gk_gt3m_off_line | 1.33 | 1.67 | **1.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.58 | 1.67 | **1.62** |
| hands.hold_mean_s | 1.31 | 1.48 | **1.40** |
| hands.holds | 2.33 | 6 | **4.17** |
| line_dist_at_conceded_shot_mean_m | 2.69 | 3.50 | **3.09** |
| line_dist_max_m | 5.25 | 5.51 | **5.38** |
| line_dist_mean_m | 3.04 | 3.08 | **3.06** |
| parries | 4.67 | 4 | **4.33** |
| parry_central_rest_pct | 0 | 16.67 | **8.33** |
| pct_outside_6yd | 0 | 0.02 | **0.01** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 0 | 0.33 | **0.17** |
| rush_per_10min | 0 | 0.33 | **0.17** |
| saves | 7.67 | 12 | **9.83** |
| tips_over | 1 | 2 | **1.50** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.56 | 9.89 | **9.72** |
| attacking.anchor_dist_m.forward | 12.93 | 12.98 | **12.96** |
| attacking.anchor_dist_m.goalkeeper | 1.14 | 1.15 | **1.15** |
| attacking.anchor_dist_m.midfielder | 16.50 | 17.18 | **16.84** |
| attacking.anchor_dist_shape_m.defender | 5.33 | 5.58 | **5.46** |
| attacking.anchor_dist_shape_m.forward | 9.80 | 9.60 | **9.70** |
| attacking.anchor_dist_shape_m.midfielder | 10.63 | 11.06 | **10.84** |
| attacking.bbox_area_m2 | 327.8 | 349.4 | **338.6** |
| attacking.bbox_depth_m | 19.82 | 19.74 | **19.78** |
| attacking.bbox_width_m | 16.42 | 17.78 | **17.10** |
| attacking.length_m | 19.82 | 19.74 | **19.78** |
| attacking.nearest_mate_mean_m | 10.65 | 11.07 | **10.86** |
| attacking.nearest_mate_p10_m | 4.21 | 4.68 | **4.44** |
| attacking.pct_of_open_play | 48.59 | 51.41 | **50** |
| attacking.stretch_m | 9.51 | 9.83 | **9.67** |
| attacking.width_m | 16.42 | 17.78 | **17.10** |
| defending.anchor_dist_m.defender | 8.75 | 8.58 | **8.67** |
| defending.anchor_dist_m.forward | 15.32 | 15.60 | **15.46** |
| defending.anchor_dist_m.goalkeeper | 1.38 | 1.32 | **1.35** |
| defending.anchor_dist_m.midfielder | 15.40 | 15.34 | **15.37** |
| defending.anchor_dist_shape_m.defender | 7.44 | 8.06 | **7.75** |
| defending.anchor_dist_shape_m.forward | 8.85 | 8.96 | **8.91** |
| defending.anchor_dist_shape_m.midfielder | 9.12 | 9.45 | **9.28** |
| defending.bbox_area_m2 | 289.7 | 260.8 | **275.2** |
| defending.bbox_depth_m | 16.96 | 16.11 | **16.53** |
| defending.bbox_width_m | 16.52 | 15.90 | **16.21** |
| defending.length_m | 16.96 | 16.11 | **16.53** |
| defending.line_x_std_m | 4.97 | 4.45 | **4.71** |
| defending.line_x_variance_m2 | 36.71 | 31.36 | **34.04** |
| defending.nearest_mate_mean_m | 10.14 | 9.69 | **9.92** |
| defending.nearest_mate_p10_m | 4.95 | 4.57 | **4.76** |
| defending.pct_of_open_play | 51.41 | 48.59 | **50** |
| defending.pct_outfield_behind_ball | 63.55 | 64.39 | **63.97** |
| defending.stretch_m | 8.68 | 8.31 | **8.50** |
| defending.swarm2_pct | 0.64 | 0.52 | **0.58** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.52 | 15.90 | **16.21** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 38.67 | 38 | **38.33** |
| counterpress_pct | 48.38 | 48.94 | **48.66** |
| forward_recovery_speed_mps_0_5s | 6.29 | 6.13 | **6.21** |
| forward_sprint_share_0_5s | 55.73 | 51.96 | **53.84** |
| forward_sprint_share_0_5s_7mps | 44.50 | 40.13 | **42.31** |
| forwards_staying_high_mean | 0.82 | 0.87 | **0.85** |
| in_shape_at_turnover_pct | 50.93 | 33.04 | **41.99** |
| mid_recovery_speed_mps_0_5s | 6.37 | 6.31 | **6.34** |
| mid_sprint_share_0_5s | 56.11 | 54.81 | **55.46** |
| mid_sprint_share_0_5s_7mps | 47.86 | 45.74 | **46.80** |
| outfield_stamina_end_permille | 980.6 | 990.8 | **985.7** |
| pct_outfield_behind_ball_at_3s | 66.49 | 66.76 | **66.63** |
| pct_outfield_behind_ball_at_6s | 65.50 | 66.46 | **65.98** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 13.77 | 9.57 | **11.67** |
| time_to_shape_s | 0.92 | 1.05 | **0.99** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 34.46 | 41.03 | **37.74** |
| time_to_shape_static_s | 0.74 | 0.75 | **0.74** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 24.04 | 23.08 | **23.56** |
| cluster_pct | 2.49 | 2.22 | **2.36** |
| depth_m | 19.88 | 19.74 | **19.81** |
| forward_options_mean | 0.24 | 0.19 | **0.22** |
| nearest_option_dist_m | 12.77 | 13.04 | **12.91** |
| open_options_mean | 1.19 | 1.23 | **1.21** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 57.30 | 60.74 | **59.02** |
| passes_completed_tracked | 150.7 | 146 | **148.3** |
| release_pass_completed_pct | 74.79 | 71.60 | **73.19** |
| releases_per_10min | 29 | 14 | **21.50** |
| run_abandon_per_10min | 0.67 | 0 | **0.33** |
| runs_in_behind_per_10min | 5.33 | 5.67 | **5.50** |
| ticks_with_le1_option_pct | 60.52 | 58.16 | **59.34** |
| width_m | 16.34 | 18.10 | **17.22** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.06 | 13.01 | **13.03** |
| accel_gt10_pct | 50.27 | 49.50 | **49.89** |
| accel_mean_mps2 | 12.98 | 12.93 | **12.95** |
| class_time_pct.0 | 12.44 | 12.27 | **12.35** |
| class_time_pct.1 | 7.37 | 7.94 | **7.66** |
| class_time_pct.2 | 60.76 | 59.40 | **60.08** |
| class_time_pct.3 | 19.44 | 20.38 | **19.91** |
| dspeed_max_mps_per_tick | 5.99 | 6.34 | **6.16** |
| heading_change_p95_deg_per_tick_gt3mps | 4.64 | 4.67 | **4.66** |
| heading_change_pct.0_10 | 98.02 | 98.02 | **98.02** |
| heading_change_pct.10_45 | 1.97 | 1.97 | **1.97** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 13.60 | 12.65 | **13.13** |
| lateral_accel_mean_mps2 | 8.99 | 8.88 | **8.94** |
| reversals_per_player_min | 0 | 0.02 | **0.01** |
| side_flips_by_class.0_per_player_min | 102.1 | 101.0 | **101.6** |
| side_flips_by_class.0_share_pct | 40.30 | 39.59 | **39.95** |
| side_flips_by_class.1_per_player_min | 28.34 | 31.52 | **29.93** |
| side_flips_by_class.1_share_pct | 6.61 | 8.04 | **7.32** |
| side_flips_by_class.2_per_player_min | 22.13 | 22.47 | **22.30** |
| side_flips_by_class.2_share_pct | 42.68 | 42.64 | **42.66** |
| side_flips_by_class.3_per_player_min | 16.80 | 14.92 | **15.86** |
| side_flips_by_class.3_share_pct | 10.41 | 9.73 | **10.07** |
| side_flips_cause.desired_per_player_min | 13.71 | 13.63 | **13.67** |
| side_flips_cause.filter_per_player_min | 14.40 | 14.65 | **14.52** |
| side_flips_cause.limiter_per_player_min | 1.37 | 1.13 | **1.25** |
| side_flips_cause.sampler_per_player_min | 2.01 | 1.87 | **1.94** |
| side_flips_per_player_min | 31.48 | 31.28 | **31.38** |
| side_flips_schmitt_per_player_min | 44.31 | 43.89 | **44.10** |
| side_flips_speed_ge3_per_player_min | 40.34 | 40.22 | **40.28** |
| side_flips_speed_lt3_per_player_min | 12.32 | 11.98 | **12.15** |
| speed_oscillation_pct | 4.93 | 5.01 | **4.97** |
| turn_rate_mean_deg_per_s | 113.2 | 111.4 | **112.3** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.00 | 0.00 | **0.00** |
| any.depth_mean_m | 0.00 | 0.00 | **0.00** |
| any.events_per_min | 0.03 | 0.03 | **0.03** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0 | 0 | **0** |
| any.ticks_per_min | 0.13 | 0.13 | **0.13** |
| correction_vel_corrected_p50_mps | 0.39 | 0.39 | **0.39** |
| correction_vel_corrected_p99_mps | 12.74 | 12.51 | **12.63** |
| correction_vel_corrected_pct | 0.10 | 0.10 | **0.10** |
| correction_vel_max_mps | 13.77 | 13.26 | **13.51** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.06 | 0.06 | **0.06** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.03 | 0.03 | **0.03** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.13 | 0.13 | **0.13** |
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
| depth.carrier_episode_mean_ticks | 4 | 4 | **4** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 0.33 | 0.33 | **0.33** |
| depth.mean_cm | 0.80 | 0.80 | **0.80** |
| depth.onset_closing_speed_mean_mps | 6.13 | 6.13 | **6.13** |
| depth.onset_closing_speed_shallow_mean_mps | 6.13 | 6.13 | **6.13** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 33.89 | 33.97 | **33.93** |
| dual_chaser_pct_of_loose | 18.15 | 17.51 | **17.83** |
| dual_chaser_ticks_per_min | 332.1 | 320.2 | **326.1** |
| engagers3_pct_of_carrier_ticks | 0 | 0.06 | **0.03** |
| engagers3_ticks_per_min | 0 | 0.50 | **0.25** |
| mark_steal_per_defender_min | 0.07 | 0.14 | **0.10** |
| max_simultaneous_chasers | 4 | 3.67 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 5.33 | 3.67 | **4.50** |
| headers_clear | 1 | 0.33 | **0.67** |
| headers_pass | 1.67 | 2.67 | **2.17** |
| headers_shot | 2.67 | 0.67 | **1.67** |
| jumps_gk | 6.33 | 7.67 | **7** |
| jumps_outfield | 12.67 | 12.33 | **12.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.78 | 16.53 | 31-46 |
| width_m | 17.10 | 16.21 | 35-48 |
| stretch_m | 9.67 | 8.50 | 7-16 |
| nearest_mate_mean_m | 10.86 | 9.92 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.44 | 4.76 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 semi_pro vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty semi_pro --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `fc290ff7bb943254` | |
| 2 | `c96e2d5b02f0d53e` | |
| 3 | `f193da0dbf81bbd6` | |

Match meta (mean over seeds): goals_total = 7.33, open_play_minutes = 10, open_play_pct_of_ticks = 92.32, shots_total = 37.67, ticks_simulated = 38997.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 1.33 | **1** |
| goals | 3 | 4.33 | **3.67** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 86.84 | 90.01 | **88.42** |
| possession_pct | 47.44 | 52.56 | **50** |
| shots | 14.67 | 23 | **18.83** |
| shots_on_target | 7.33 | 11.33 | **9.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 14.67 | 23 | **18.83** |
| goals_per_shot | 0.21 | 0.19 | **0.20** |
| mean_distance_m | 10.33 | 10.59 | **10.46** |
| outside_box_pct | 37.45 | 27.52 | **32.48** |
| penalties | 0 | 0 | **0** |
| per_10min | 14.67 | 23 | **18.83** |
| sot_pct | 48.36 | 49.46 | **48.91** |
| xg | 3.36 | 4.47 | **3.91** |
| xg_per_10min | 3.36 | 4.47 | **3.91** |
| xg_per_shot | 0.23 | 0.19 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 160.7 | 191 | **175.8** |
| clearances_per_10min | 2.33 | 1.33 | **1.83** |
| completion.ground_pct | 91.14 | 93.64 | **92.39** |
| completion.lofted_pct | 48.06 | 60.58 | **54.32** |
| completion.switch_pct | 33.33 | 50 | **41.67** |
| completion.through_pct | 83.04 | 87.36 | **85.20** |
| completion_pct | 85.94 | 89.40 | **87.67** |
| forward_share_pct | 57.67 | 52.01 | **54.84** |
| ground_share_pct | 58.12 | 58.37 | **58.24** |
| intercepted_pct | 12.63 | 9.43 | **11.03** |
| lofted_share_pct | 4.34 | 5.31 | **4.83** |
| mean_length_m | 12.90 | 12.59 | **12.74** |
| restart_passes_per_10min | 11.67 | 10.67 | **11.17** |
| switch_share_pct | 1.83 | 2.20 | **2.02** |
| through_share_pct | 37.54 | 36.32 | **36.93** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 16.67 | 19.67 | **18.17** |
| interceptions_per_10min | 18 | 20.33 | **19.17** |
| tackle_attempts_per_10min | 25.67 | 27.33 | **26.50** |
| tackle_success_pct | 53.23 | 56.43 | **54.83** |
| tackles_won_per_10min | 13.67 | 15.33 | **14.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.33 | 0.32 | **0.33** |
| closing_down_median_s | 0.08 | 0.12 | **0.10** |
| closing_down_unpressed_pct | 45.55 | 43.15 | **44.35** |
| pressure_share_pct | 35.78 | 36.63 | **36.21** |
| receptions_per_10min | 216.3 | 183.7 | **200** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 3.70 | 8.28 | **5.99** |
| goals_within_10s_per_10min | 0.33 | 1 | **0.67** |
| high_turnovers_won_per_10min | 9 | 12.33 | **10.67** |
| shot_pct_of_high_turnovers | 51.37 | 40.26 | **45.81** |
| shots_within_10s_per_10min | 5.33 | 5.33 | **5.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 0.67 | **0.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 1.33 | **1** |
| fouls.challenge_per_10min | 0 | 1.33 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.67 | 0 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 1.33 | **1** |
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
| carrier_episodes_per_10min | 18.67 | 16 | **17.33** |
| controlled_player_episodes_per_10min | 69.67 | 70.33 | **70** |
| episodes_per_10min | 103 | 103 | **103** |
| initiated_per_10min | 51.33 | 51.67 | **51.50** |
| off_ball_episodes_per_10min | 68.33 | 68.33 | **68.33** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 45.45 | 48.48 | **46.97** |
| catches | 4 | 3 | **3.50** |
| claims_non_save | 1 | 1.67 | **1.33** |
| dive.count | 12 | 8.67 | **10.33** |
| dive.down_max_ticks | 44.67 | 36.67 | **40.67** |
| dive.down_mean_ticks | 20.12 | 18.13 | **19.13** |
| dive.duration_max_ticks | 67.33 | 56 | **61.67** |
| dive.duration_mean_ticks | 28.92 | 32.71 | **30.81** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 17.41 | 5.56 | **11.48** |
| dive.live_ball_down.airborne_ticks_per_10min | 133 | 103.7 | **118.3** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 144.7 | 116.3 | **130.5** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 15.67 | 23 | **19.33** |
| dive.live_ball_down_ticks | 160.3 | 139.3 | **149.8** |
| dive.live_ball_down_ticks_per_10min | 160.3 | 139.3 | **149.8** |
| dive.per_10min | 12 | 8.67 | **10.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 58.29 | 60.67 | **59.48** |
| excursion_mean_s | 0.10 | 0.58 | **0.34** |
| excursions_gt1s_per_10min | 0 | 0.33 | **0.17** |
| gathers | 5 | 4.67 | **4.83** |
| goals_conceded | 4.33 | 3 | **3.67** |
| goals_conceded_gk_gt3m_off_line | 3.67 | 0.67 | **2.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.96 | 1.37 | **1.66** |
| hands.hold_mean_s | 1.38 | 1.51 | **1.44** |
| hands.holds | 4 | 3.67 | **3.83** |
| line_dist_at_conceded_shot_mean_m | 3.19 | 2.18 | **2.68** |
| line_dist_max_m | 5.41 | 5.81 | **5.61** |
| line_dist_mean_m | 3.05 | 3.11 | **3.08** |
| parries | 4.33 | 2.33 | **3.33** |
| parry_central_rest_pct | 4.76 | 25 | **14.88** |
| pct_outside_6yd | 0.02 | 0.13 | **0.07** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 0.33 | 1 | **0.67** |
| rush_per_10min | 0.33 | 1 | **0.67** |
| saves | 9 | 6.33 | **7.67** |
| tips_over | 0.67 | 1 | **0.83** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.62 | 9.68 | **9.15** |
| attacking.anchor_dist_m.forward | 12.38 | 11.58 | **11.98** |
| attacking.anchor_dist_m.goalkeeper | 1.15 | 1.10 | **1.12** |
| attacking.anchor_dist_m.midfielder | 15.72 | 16.28 | **16.00** |
| attacking.anchor_dist_shape_m.defender | 5.07 | 4.99 | **5.03** |
| attacking.anchor_dist_shape_m.forward | 8.47 | 9.11 | **8.79** |
| attacking.anchor_dist_shape_m.midfielder | 9.85 | 9.96 | **9.90** |
| attacking.bbox_area_m2 | 354.2 | 369.1 | **361.7** |
| attacking.bbox_depth_m | 20.52 | 20.74 | **20.63** |
| attacking.bbox_width_m | 17.33 | 17.68 | **17.50** |
| attacking.length_m | 20.52 | 20.74 | **20.63** |
| attacking.nearest_mate_mean_m | 11.20 | 11.32 | **11.26** |
| attacking.nearest_mate_p10_m | 4.78 | 4.46 | **4.62** |
| attacking.pct_of_open_play | 49.01 | 50.99 | **50** |
| attacking.stretch_m | 9.90 | 10.09 | **9.99** |
| attacking.width_m | 17.33 | 17.68 | **17.50** |
| defending.anchor_dist_m.defender | 8.23 | 8.54 | **8.38** |
| defending.anchor_dist_m.forward | 15.91 | 14.31 | **15.11** |
| defending.anchor_dist_m.goalkeeper | 1.36 | 1.27 | **1.31** |
| defending.anchor_dist_m.midfielder | 15.07 | 14.83 | **14.95** |
| defending.anchor_dist_shape_m.defender | 7.95 | 7.22 | **7.59** |
| defending.anchor_dist_shape_m.forward | 8.75 | 8.88 | **8.82** |
| defending.anchor_dist_shape_m.midfielder | 8.79 | 8.71 | **8.75** |
| defending.bbox_area_m2 | 253.7 | 302.9 | **278.3** |
| defending.bbox_depth_m | 15.69 | 17.08 | **16.39** |
| defending.bbox_width_m | 15.89 | 17.19 | **16.54** |
| defending.length_m | 15.69 | 17.08 | **16.39** |
| defending.line_x_std_m | 4.26 | 5.15 | **4.71** |
| defending.line_x_variance_m2 | 28.17 | 39.55 | **33.86** |
| defending.nearest_mate_mean_m | 9.56 | 10.47 | **10.01** |
| defending.nearest_mate_p10_m | 4.70 | 5.29 | **4.99** |
| defending.pct_of_open_play | 50.99 | 49.01 | **50** |
| defending.pct_outfield_behind_ball | 61.49 | 64.35 | **62.92** |
| defending.stretch_m | 8.17 | 8.86 | **8.52** |
| defending.swarm2_pct | 0.34 | 0.23 | **0.29** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.89 | 17.19 | **16.54** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 36.33 | 33.33 | **34.83** |
| counterpress_pct | 48.62 | 47.98 | **48.30** |
| forward_recovery_speed_mps_0_5s | 5.95 | 6.28 | **6.11** |
| forward_sprint_share_0_5s | 49.23 | 54.13 | **51.68** |
| forward_sprint_share_0_5s_7mps | 37.57 | 42.93 | **40.25** |
| forwards_staying_high_mean | 0.90 | 0.86 | **0.88** |
| in_shape_at_turnover_pct | 42.97 | 44.75 | **43.86** |
| mid_recovery_speed_mps_0_5s | 6.39 | 6.58 | **6.49** |
| mid_sprint_share_0_5s | 57.34 | 59.54 | **58.44** |
| mid_sprint_share_0_5s_7mps | 48.02 | 51.24 | **49.63** |
| outfield_stamina_end_permille | 987.9 | 988.3 | **988.1** |
| pct_outfield_behind_ball_at_3s | 60.06 | 61.92 | **60.99** |
| pct_outfield_behind_ball_at_6s | 60.92 | 65.03 | **62.98** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 17.50 | 12.16 | **14.83** |
| time_to_shape_s | 1.01 | 0.88 | **0.95** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 43.88 | 29.09 | **36.48** |
| time_to_shape_static_s | 0.64 | 0.88 | **0.76** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.67 | 24.19 | **22.93** |
| cluster_pct | 1.35 | 2.07 | **1.71** |
| depth_m | 20.82 | 20.28 | **20.55** |
| forward_options_mean | 0.27 | 0.20 | **0.23** |
| nearest_option_dist_m | 12.64 | 12.74 | **12.69** |
| open_options_mean | 1.27 | 1.23 | **1.25** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 62.32 | 60.81 | **61.56** |
| passes_completed_tracked | 133 | 164.7 | **148.8** |
| release_pass_completed_pct | 58.62 | 71.31 | **64.96** |
| releases_per_10min | 17.33 | 33.33 | **25.33** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 4.67 | 6.67 | **5.67** |
| ticks_with_le1_option_pct | 54.75 | 57.34 | **56.05** |
| width_m | 17.43 | 17.70 | **17.57** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.90 | 12.88 | **12.89** |
| accel_gt10_pct | 49.73 | 48.96 | **49.34** |
| accel_mean_mps2 | 12.82 | 12.80 | **12.81** |
| class_time_pct.0 | 11.91 | 12.78 | **12.35** |
| class_time_pct.1 | 8.25 | 6.75 | **7.50** |
| class_time_pct.2 | 59.54 | 60.33 | **59.93** |
| class_time_pct.3 | 20.30 | 20.14 | **20.22** |
| dspeed_max_mps_per_tick | 6.41 | 6.76 | **6.58** |
| heading_change_p95_deg_per_tick_gt3mps | 4.63 | 4.65 | **4.64** |
| heading_change_pct.0_10 | 98.03 | 98.01 | **98.02** |
| heading_change_pct.10_45 | 1.97 | 1.99 | **1.98** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 12.81 | 12.93 | **12.87** |
| lateral_accel_mean_mps2 | 8.70 | 8.90 | **8.80** |
| reversals_per_player_min | 0 | 0.02 | **0.01** |
| side_flips_by_class.0_per_player_min | 100.2 | 105.7 | **103.0** |
| side_flips_by_class.0_share_pct | 39.26 | 43.56 | **41.41** |
| side_flips_by_class.1_per_player_min | 27.77 | 30.09 | **28.93** |
| side_flips_by_class.1_share_pct | 7.52 | 6.57 | **7.04** |
| side_flips_by_class.2_per_player_min | 21.76 | 20.64 | **21.20** |
| side_flips_by_class.2_share_pct | 42.54 | 40.22 | **41.38** |
| side_flips_by_class.3_per_player_min | 16.05 | 14.85 | **15.45** |
| side_flips_by_class.3_share_pct | 10.68 | 9.66 | **10.17** |
| side_flips_cause.desired_per_player_min | 13.52 | 14.24 | **13.88** |
| side_flips_cause.filter_per_player_min | 14.09 | 13.41 | **13.75** |
| side_flips_cause.limiter_per_player_min | 1.18 | 1.33 | **1.25** |
| side_flips_cause.sampler_per_player_min | 1.65 | 1.99 | **1.82** |
| side_flips_per_player_min | 30.45 | 30.98 | **30.71** |
| side_flips_schmitt_per_player_min | 44.10 | 42.70 | **43.40** |
| side_flips_speed_ge3_per_player_min | 38.70 | 40.38 | **39.54** |
| side_flips_speed_lt3_per_player_min | 12.76 | 11.20 | **11.98** |
| speed_oscillation_pct | 4.98 | 4.93 | **4.96** |
| turn_rate_mean_deg_per_s | 111.6 | 111.4 | **111.5** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.07 | 0.07 | **0.07** |
| any.events_per_min | 0.10 | 0.10 | **0.10** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.10 | 0.10 | **0.10** |
| any.ticks_per_min | 0.10 | 0.10 | **0.10** |
| correction_vel_corrected_p50_mps | 0.42 | 0.42 | **0.42** |
| correction_vel_corrected_p99_mps | 11.88 | 12.57 | **12.22** |
| correction_vel_corrected_pct | 0.09 | 0.09 | **0.09** |
| correction_vel_max_mps | 14.00 | 12.78 | **13.39** |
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
| teammate.events_per_min | 0.03 | 0.07 | **0.05** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.03 | 0.07 | **0.05** |
| teammate.ticks_per_min | 0.03 | 0.07 | **0.05** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.33 | 7.33 | **7.33** |
| depth.mean_cm | 22.00 | 22.00 | **22.00** |
| depth.restart_onset_episodes_per_10min | 1 | 1 | **1** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1 | 1 | **1** |
| depth.ticks_gt5cm_per_10min | 1 | 1 | **1** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 33.48 | 34.73 | **34.11** |
| dual_chaser_pct_of_loose | 17.99 | 17.54 | **17.76** |
| dual_chaser_ticks_per_min | 338.2 | 329.4 | **333.8** |
| engagers3_pct_of_carrier_ticks | 0.07 | 0.05 | **0.06** |
| engagers3_ticks_per_min | 0.67 | 0.40 | **0.53** |
| mark_steal_per_defender_min | 0.07 | 0.04 | **0.05** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 6.67 | 9 | **7.83** |
| headers_clear | 1.67 | 1.33 | **1.50** |
| headers_pass | 2.67 | 2.33 | **2.50** |
| headers_shot | 2.33 | 5.33 | **3.83** |
| jumps_gk | 7.67 | 8.33 | **8** |
| jumps_outfield | 15.33 | 16.67 | **16** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.63 | 16.39 | 31-46 |
| width_m | 17.50 | 16.54 | 35-48 |
| stretch_m | 9.99 | 8.52 | 7-16 |
| nearest_mate_mean_m | 11.26 | 10.01 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.62 | 4.99 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 world_class vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `8cff413c3b4922bc` | |
| 2 | `963e04e1438d8a55` | |
| 3 | `55920a39f86a8728` | |

Match meta (mean over seeds): goals_total = 5, open_play_minutes = 10.00, open_play_pct_of_ticks = 93.64, shots_total = 28.33, ticks_simulated = 38457.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.67 | 0.33 | **1** |
| goals | 3 | 2 | **2.50** |
| offsides | 1.33 | 0.33 | **0.83** |
| passes_completed_pct | 88.84 | 87.99 | **88.41** |
| possession_pct | 50.93 | 49.07 | **50** |
| shots | 17.67 | 10.67 | **14.17** |
| shots_on_target | 9 | 5.67 | **7.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 17.67 | 10.67 | **14.17** |
| goals_per_shot | 0.16 | 0.16 | **0.16** |
| mean_distance_m | 9.62 | 10.32 | **9.97** |
| outside_box_pct | 19.04 | 31.60 | **25.32** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 17.66 | 10.66 | **14.16** |
| sot_pct | 46.60 | 56.28 | **51.44** |
| xg | 4.21 | 2.22 | **3.22** |
| xg_per_10min | 4.21 | 2.22 | **3.22** |
| xg_per_shot | 0.24 | 0.21 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 205.6 | 188.9 | **197.3** |
| clearances_per_10min | 4.67 | 1.67 | **3.17** |
| completion.ground_pct | 94.94 | 91.72 | **93.33** |
| completion.lofted_pct | 44.91 | 36.19 | **40.55** |
| completion.switch_pct | 66.67 | 27.78 | **47.22** |
| completion.through_pct | 83.47 | 88.04 | **85.75** |
| completion_pct | 88.96 | 87.89 | **88.42** |
| forward_share_pct | 50.10 | 52.43 | **51.26** |
| ground_share_pct | 60.89 | 54.69 | **57.79** |
| intercepted_pct | 8.13 | 9.82 | **8.97** |
| lofted_share_pct | 3.71 | 3.77 | **3.74** |
| mean_length_m | 12.55 | 12.44 | **12.49** |
| restart_passes_per_10min | 10.66 | 14.66 | **12.66** |
| switch_share_pct | 1.16 | 1.05 | **1.10** |
| through_share_pct | 35.40 | 41.54 | **38.47** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 19.33 | 14.00 | **16.66** |
| interceptions_per_10min | 18.66 | 16.66 | **17.66** |
| tackle_attempts_per_10min | 42.99 | 32.66 | **37.82** |
| tackle_success_pct | 62.67 | 55.89 | **59.28** |
| tackles_won_per_10min | 26.99 | 18.33 | **22.66** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.29 | 0.29 | **0.29** |
| closing_down_median_s | 0.08 | 0.04 | **0.06** |
| closing_down_unpressed_pct | 42.76 | 46.53 | **44.65** |
| pressure_share_pct | 33.71 | 34.43 | **34.07** |
| receptions_per_10min | 216.9 | 237.9 | **227.4** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 4.74 | **2.37** |
| goals_within_10s_per_10min | 0 | 0.67 | **0.33** |
| high_turnovers_won_per_10min | 11.33 | 12.33 | **11.83** |
| shot_pct_of_high_turnovers | 26.98 | 22.88 | **24.93** |
| shots_within_10s_per_10min | 3.33 | 3.33 | **3.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0.67 | **0.33** |
| blue_cards | 0.33 | 0 | **0.17** |
| fouls | 1.67 | 0.33 | **1** |
| fouls.challenge_per_10min | 1.33 | 0 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.67 | 0.33 | **1.00** |
| fouls_per_yellow | 1 | NaN | **1** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.33 | 0 | **0.17** |
| penalties_conceded | 0 | 0.33 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.67 | 0 | **0.33** |
| yellow_cards_per_10min | 0.67 | 0 | **0.33** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 18.00 | 25.99 | **21.99** |
| controlled_player_episodes_per_10min | 76.98 | 82.31 | **79.65** |
| episodes_per_10min | 123.3 | 123.3 | **123.3** |
| initiated_per_10min | 71.99 | 51.32 | **61.65** |
| off_ball_episodes_per_10min | 79.31 | 79.31 | **79.31** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 23.33 | 51.19 | **37.26** |
| catches | 1.33 | 3.33 | **2.33** |
| claims_non_save | 1 | 0.67 | **0.83** |
| dive.count | 6 | 9.67 | **7.83** |
| dive.down_max_ticks | 46.33 | 53 | **49.67** |
| dive.down_mean_ticks | 18.43 | 20.89 | **19.66** |
| dive.duration_max_ticks | 69 | 81.33 | **75.17** |
| dive.duration_mean_ticks | 35.12 | 31.72 | **33.42** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0.33 | **0.33** |
| dive.in_goal_scored_pct | 14.29 | 5.71 | **10** |
| dive.live_ball_down.airborne_ticks_per_10min | 71.65 | 104.6 | **88.14** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 84.31 | 121.0 | **102.6** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 10.67 | 17.33 | **14.00** |
| dive.live_ball_down_ticks | 95 | 138.3 | **116.7** |
| dive.live_ball_down_ticks_per_10min | 94.98 | 138.3 | **116.6** |
| dive.per_10min | 6.00 | 9.66 | **7.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 67.50 | 61.66 | **64.58** |
| excursion_mean_s | 0.20 | 0 | **0.10** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 2.33 | 4 | **3.17** |
| goals_conceded | 2 | 3 | **2.50** |
| goals_conceded_gk_gt3m_off_line | 1.67 | 1.33 | **1.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.82 | 1.82 | **1.82** |
| hands.hold_mean_s | 1.41 | 1.40 | **1.41** |
| hands.holds | 2 | 4 | **3** |
| line_dist_at_conceded_shot_mean_m | 2.41 | 3.10 | **2.75** |
| line_dist_max_m | 5.48 | 5.36 | **5.42** |
| line_dist_mean_m | 3.09 | 3.08 | **3.09** |
| parries | 4 | 3.67 | **3.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.03 | 0 | **0.02** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.67 | **0.33** |
| rush_count | 0.33 | 0 | **0.17** |
| rush_per_10min | 0.33 | 0 | **0.17** |
| saves | 5.67 | 8 | **6.83** |
| tips_over | 0.33 | 1 | **0.67** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.08 | 9.77 | **9.42** |
| attacking.anchor_dist_m.forward | 12.95 | 12.65 | **12.80** |
| attacking.anchor_dist_m.goalkeeper | 1.15 | 1.14 | **1.14** |
| attacking.anchor_dist_m.midfielder | 17.24 | 16.27 | **16.76** |
| attacking.anchor_dist_shape_m.defender | 5.57 | 6.04 | **5.80** |
| attacking.anchor_dist_shape_m.forward | 9.38 | 9.89 | **9.63** |
| attacking.anchor_dist_shape_m.midfielder | 11.89 | 10.91 | **11.40** |
| attacking.bbox_area_m2 | 334.0 | 322.5 | **328.2** |
| attacking.bbox_depth_m | 19.53 | 19.09 | **19.31** |
| attacking.bbox_width_m | 16.68 | 16.68 | **16.68** |
| attacking.length_m | 19.53 | 19.09 | **19.31** |
| attacking.nearest_mate_mean_m | 10.71 | 10.58 | **10.65** |
| attacking.nearest_mate_p10_m | 4.00 | 4.42 | **4.21** |
| attacking.pct_of_open_play | 51.28 | 48.72 | **50** |
| attacking.stretch_m | 9.55 | 9.37 | **9.46** |
| attacking.width_m | 16.68 | 16.68 | **16.68** |
| defending.anchor_dist_m.defender | 8.44 | 8.83 | **8.63** |
| defending.anchor_dist_m.forward | 15.10 | 14.74 | **14.92** |
| defending.anchor_dist_m.goalkeeper | 1.33 | 1.35 | **1.34** |
| defending.anchor_dist_m.midfielder | 15.57 | 16.04 | **15.81** |
| defending.anchor_dist_shape_m.defender | 8.02 | 7.85 | **7.94** |
| defending.anchor_dist_shape_m.forward | 9.47 | 9.37 | **9.42** |
| defending.anchor_dist_shape_m.midfielder | 10.64 | 10.67 | **10.66** |
| defending.bbox_area_m2 | 266.9 | 255.4 | **261.1** |
| defending.bbox_depth_m | 15.97 | 15.70 | **15.83** |
| defending.bbox_width_m | 15.90 | 16.07 | **15.99** |
| defending.length_m | 15.97 | 15.70 | **15.83** |
| defending.line_x_std_m | 4.49 | 4.40 | **4.45** |
| defending.line_x_variance_m2 | 30.49 | 30.19 | **30.34** |
| defending.nearest_mate_mean_m | 9.65 | 9.63 | **9.64** |
| defending.nearest_mate_p10_m | 3.89 | 4.66 | **4.27** |
| defending.pct_of_open_play | 48.72 | 51.28 | **50** |
| defending.pct_outfield_behind_ball | 63.97 | 65.17 | **64.57** |
| defending.stretch_m | 8.33 | 8.21 | **8.27** |
| defending.swarm2_pct | 3.26 | 0.92 | **2.09** |
| defending.swarm3_pct | 0.10 | 0 | **0.05** |
| defending.width_m | 15.90 | 16.07 | **15.99** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 37.32 | 41.99 | **39.66** |
| counterpress_pct | 57.88 | 43.82 | **50.85** |
| forward_recovery_speed_mps_0_5s | 6.36 | 6.08 | **6.22** |
| forward_sprint_share_0_5s | 57.23 | 51.12 | **54.18** |
| forward_sprint_share_0_5s_7mps | 45.92 | 39.92 | **42.92** |
| forwards_staying_high_mean | 0.84 | 0.93 | **0.88** |
| in_shape_at_turnover_pct | 36.21 | 50.42 | **43.32** |
| mid_recovery_speed_mps_0_5s | 6.49 | 6.23 | **6.36** |
| mid_sprint_share_0_5s | 58.48 | 53.93 | **56.20** |
| mid_sprint_share_0_5s_7mps | 50.23 | 44.51 | **47.37** |
| outfield_stamina_end_permille | 970.1 | 984 | **977.0** |
| pct_outfield_behind_ball_at_3s | 65.58 | 67.77 | **66.67** |
| pct_outfield_behind_ball_at_6s | 68.24 | 60.72 | **64.48** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 22.78 | 10.28 | **16.53** |
| time_to_shape_s | 0.97 | 0.70 | **0.84** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 37.85 | 26.34 | **32.09** |
| time_to_shape_static_s | 0.88 | 0.79 | **0.83** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 23.51 | 22.17 | **22.84** |
| cluster_pct | 3.34 | 3.73 | **3.53** |
| depth_m | 19.83 | 18.93 | **19.38** |
| forward_options_mean | 0.22 | 0.20 | **0.21** |
| nearest_option_dist_m | 12.54 | 12.36 | **12.45** |
| open_options_mean | 1.19 | 1.25 | **1.22** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 61.83 | 60.94 | **61.39** |
| passes_completed_tracked | 180.3 | 161.7 | **171** |
| release_pass_completed_pct | 62.68 | 72.98 | **67.83** |
| releases_per_10min | 30.99 | 27.99 | **29.49** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 6.66 | 5.67 | **6.16** |
| ticks_with_le1_option_pct | 59.40 | 57.08 | **58.24** |
| width_m | 16.45 | 16.64 | **16.54** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.57 | 13.74 | **13.65** |
| accel_gt10_pct | 52.21 | 52.62 | **52.41** |
| accel_mean_mps2 | 13.46 | 13.60 | **13.53** |
| class_time_pct.0 | 12.88 | 12.43 | **12.65** |
| class_time_pct.1 | 8.63 | 7.92 | **8.28** |
| class_time_pct.2 | 59.78 | 59.14 | **59.46** |
| class_time_pct.3 | 18.71 | 20.51 | **19.61** |
| dspeed_max_mps_per_tick | 6.31 | 6.27 | **6.29** |
| heading_change_p95_deg_per_tick_gt3mps | 4.71 | 4.73 | **4.72** |
| heading_change_pct.0_10 | 97.94 | 97.87 | **97.91** |
| heading_change_pct.10_45 | 2.05 | 2.12 | **2.08** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 15.73 | 14.95 | **15.34** |
| lateral_accel_mean_mps2 | 9.26 | 9.28 | **9.27** |
| reversals_per_player_min | 0.01 | 0.03 | **0.02** |
| side_flips_by_class.0_per_player_min | 110.3 | 114.2 | **112.2** |
| side_flips_by_class.0_share_pct | 39.85 | 40.65 | **40.25** |
| side_flips_by_class.1_per_player_min | 33.80 | 35.13 | **34.46** |
| side_flips_by_class.1_share_pct | 8.20 | 7.98 | **8.09** |
| side_flips_by_class.2_per_player_min | 25.18 | 23.29 | **24.24** |
| side_flips_by_class.2_share_pct | 42.26 | 39.47 | **40.86** |
| side_flips_by_class.3_per_player_min | 18.55 | 20.27 | **19.41** |
| side_flips_by_class.3_share_pct | 9.70 | 11.90 | **10.80** |
| side_flips_cause.desired_per_player_min | 15.88 | 15.69 | **15.78** |
| side_flips_cause.filter_per_player_min | 15.75 | 15.54 | **15.64** |
| side_flips_cause.limiter_per_player_min | 1.69 | 1.35 | **1.52** |
| side_flips_cause.sampler_per_player_min | 2.33 | 2.29 | **2.31** |
| side_flips_per_player_min | 35.64 | 34.88 | **35.26** |
| side_flips_schmitt_per_player_min | 47.12 | 46.73 | **46.92** |
| side_flips_speed_ge3_per_player_min | 45.52 | 43.96 | **44.74** |
| side_flips_speed_lt3_per_player_min | 13.58 | 14.67 | **14.13** |
| speed_oscillation_pct | 5.05 | 5.06 | **5.06** |
| turn_rate_mean_deg_per_s | 115.6 | 116.8 | **116.2** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.08 | 0.08 | **0.08** |
| any.depth_mean_m | 0.02 | 0.02 | **0.02** |
| any.events_per_min | 0.13 | 0.13 | **0.13** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.03 | 0.03 | **0.03** |
| any.ticks_per_min | 0.37 | 0.37 | **0.37** |
| correction_vel_corrected_p50_mps | 0.42 | 0.41 | **0.42** |
| correction_vel_corrected_p99_mps | 12.15 | 12.53 | **12.34** |
| correction_vel_corrected_pct | 0.12 | 0.11 | **0.11** |
| correction_vel_max_mps | 13.01 | 13.37 | **13.19** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.08 | 0.07 | **0.07** |
| opponent.depth_max_m | 0.01 | 0.01 | **0.01** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.10 | 0.10 | **0.10** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.33 | 0.33 | **0.33** |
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
| depth.carrier_episode_mean_ticks | 3.75 | 3.75 | **3.75** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.67 | 7.67 | **7.67** |
| depth.mean_cm | 2.47 | 2.47 | **2.47** |
| depth.onset_closing_speed_mean_mps | 6.14 | 6.14 | **6.14** |
| depth.onset_closing_speed_shallow_mean_mps | 6.14 | 6.14 | **6.14** |
| depth.restart_onset_episodes_per_10min | 0.33 | 0.33 | **0.33** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 35.51 | 33.38 | **34.45** |
| dual_chaser_pct_of_loose | 20.79 | 18.16 | **19.47** |
| dual_chaser_ticks_per_min | 396.0 | 346.3 | **371.2** |
| engagers3_pct_of_carrier_ticks | 1.21 | 0.04 | **0.63** |
| engagers3_ticks_per_min | 10.40 | 0.40 | **5.40** |
| mark_steal_per_defender_min | 0.14 | 0.10 | **0.12** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 6 | 4.33 | **5.17** |
| headers_clear | 0.67 | 0.67 | **0.67** |
| headers_pass | 2.33 | 2 | **2.17** |
| headers_shot | 3 | 1.67 | **2.33** |
| jumps_gk | 4 | 7.33 | **5.67** |
| jumps_outfield | 14 | 12.67 | **13.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.31 | 15.83 | 31-46 |
| width_m | 16.68 | 15.99 | 35-48 |
| stretch_m | 9.46 | 8.27 | 7-16 |
| nearest_mate_mean_m | 10.65 | 9.64 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.21 | 4.27 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `a26497d1d86deb99` | |
| 2 | `840d719fd63967c5` | |
| 3 | `dd553c37f3a82207` | |

Match meta (mean over seeds): goals_total = 7, open_play_minutes = 10.01, open_play_pct_of_ticks = 92.40, shots_total = 30.67, ticks_simulated = 38987

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 2 | **1.50** |
| goals | 2.67 | 4.33 | **3.50** |
| offsides | 0.33 | 0.67 | **0.50** |
| passes_completed_pct | 87.77 | 86.55 | **87.16** |
| possession_pct | 48.33 | 51.67 | **50** |
| shots | 12 | 18.67 | **15.33** |
| shots_on_target | 7.67 | 11.33 | **9.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 12 | 18.67 | **15.33** |
| goals_per_shot | 0.20 | 0.23 | **0.22** |
| mean_distance_m | 10.62 | 10.41 | **10.52** |
| outside_box_pct | 35.20 | 23.04 | **29.12** |
| penalties | 0 | 0 | **0** |
| per_10min | 11.99 | 18.66 | **15.32** |
| sot_pct | 60.39 | 58.21 | **59.30** |
| xg | 2.48 | 3.72 | **3.10** |
| xg_per_10min | 2.48 | 3.72 | **3.10** |
| xg_per_shot | 0.20 | 0.20 | **0.20** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 172.6 | 214.9 | **193.7** |
| clearances_per_10min | 4.00 | 2.67 | **3.33** |
| completion.ground_pct | 94.40 | 91.29 | **92.84** |
| completion.lofted_pct | 60.03 | 42.93 | **51.48** |
| completion.switch_pct | 58.33 | 27.38 | **42.86** |
| completion.through_pct | 82.03 | 86.58 | **84.30** |
| completion_pct | 86.84 | 87.17 | **87.01** |
| forward_share_pct | 55.53 | 51.95 | **53.74** |
| ground_share_pct | 49.02 | 58.80 | **53.91** |
| intercepted_pct | 11.77 | 8.46 | **10.11** |
| lofted_share_pct | 5.84 | 4.99 | **5.41** |
| mean_length_m | 12.44 | 12.55 | **12.50** |
| restart_passes_per_10min | 15.66 | 8.99 | **12.33** |
| switch_share_pct | 1.52 | 2.05 | **1.79** |
| through_share_pct | 45.14 | 36.21 | **40.67** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 16.32 | 20.65 | **18.49** |
| interceptions_per_10min | 18.32 | 20.32 | **19.32** |
| tackle_attempts_per_10min | 27.32 | 43.97 | **35.64** |
| tackle_success_pct | 57.13 | 61.81 | **59.47** |
| tackles_won_per_10min | 15.32 | 27.32 | **21.32** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.26 | 0.31 | **0.28** |
| closing_down_median_s | 0.02 | 0.11 | **0.06** |
| closing_down_unpressed_pct | 50.08 | 43.59 | **46.83** |
| pressure_share_pct | 32.39 | 33.34 | **32.87** |
| receptions_per_10min | 240.2 | 203.2 | **221.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 10.37 | 16.89 | **13.63** |
| goals_within_10s_per_10min | 1.00 | 2.67 | **1.83** |
| high_turnovers_won_per_10min | 7.99 | 15.66 | **11.83** |
| shot_pct_of_high_turnovers | 41.11 | 41.58 | **41.35** |
| shots_within_10s_per_10min | 4.00 | 8.00 | **6.00** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 0.33 | **0.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 2 | **1.50** |
| fouls.challenge_per_10min | 0.67 | 1.66 | **1.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.00 | 2.00 | **1.50** |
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
| carrier_episodes_per_10min | 25.65 | 17.32 | **21.49** |
| controlled_player_episodes_per_10min | 90.28 | 84.95 | **87.61** |
| episodes_per_10min | 132.9 | 132.9 | **132.9** |
| initiated_per_10min | 61.63 | 71.29 | **66.46** |
| off_ball_episodes_per_10min | 89.94 | 89.94 | **89.94** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 43.59 | 48.15 | **45.87** |
| catches | 3.67 | 2.67 | **3.17** |
| claims_non_save | 0.33 | 0.67 | **0.50** |
| dive.count | 11.33 | 7.67 | **9.50** |
| dive.down_max_ticks | 43.67 | 48.67 | **46.17** |
| dive.down_mean_ticks | 19.16 | 26.78 | **22.97** |
| dive.duration_max_ticks | 63 | 74 | **68.50** |
| dive.duration_mean_ticks | 30.88 | 34.33 | **32.61** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 18.15 | 20.63 | **19.39** |
| dive.live_ball_down.airborne_ticks_per_10min | 134.3 | 94.91 | **114.6** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 147.3 | 97.24 | **122.3** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 12.66 | 15.65 | **14.15** |
| dive.live_ball_down_ticks | 160 | 113 | **136.5** |
| dive.live_ball_down_ticks_per_10min | 159.9 | 112.9 | **136.4** |
| dive.per_10min | 11.33 | 7.66 | **9.49** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 63.63 | 70.34 | **66.99** |
| excursion_mean_s | 0 | 0.23 | **0.11** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 4 | 3.33 | **3.67** |
| goals_conceded | 4.33 | 2.67 | **3.50** |
| goals_conceded_gk_gt3m_off_line | 2.33 | 2 | **2.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.98 | 2.01 | **2.00** |
| hands.hold_mean_s | 1.45 | 1.64 | **1.54** |
| hands.holds | 4 | 2.67 | **3.33** |
| line_dist_at_conceded_shot_mean_m | 3.14 | 3.83 | **3.49** |
| line_dist_max_m | 5.26 | 5.79 | **5.52** |
| line_dist_mean_m | 3.07 | 3.10 | **3.08** |
| parries | 5 | 3 | **4** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0 | 0.07 | **0.03** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0 | 1.33 | **0.67** |
| rush_per_10min | 0 | 1.33 | **0.67** |
| saves | 9 | 5.67 | **7.33** |
| tips_over | 0.33 | 0 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.47 | 8.98 | **9.22** |
| attacking.anchor_dist_m.forward | 12.51 | 12.03 | **12.27** |
| attacking.anchor_dist_m.goalkeeper | 1.15 | 1.11 | **1.13** |
| attacking.anchor_dist_m.midfielder | 16.21 | 16.04 | **16.12** |
| attacking.anchor_dist_shape_m.defender | 5.98 | 5.32 | **5.65** |
| attacking.anchor_dist_shape_m.forward | 9.67 | 8.98 | **9.32** |
| attacking.anchor_dist_shape_m.midfielder | 11.23 | 10.14 | **10.69** |
| attacking.bbox_area_m2 | 328.4 | 348.6 | **338.5** |
| attacking.bbox_depth_m | 18.91 | 20.22 | **19.56** |
| attacking.bbox_width_m | 16.87 | 16.97 | **16.92** |
| attacking.length_m | 18.91 | 20.22 | **19.56** |
| attacking.nearest_mate_mean_m | 10.52 | 10.94 | **10.73** |
| attacking.nearest_mate_p10_m | 4.19 | 4.15 | **4.17** |
| attacking.pct_of_open_play | 47.66 | 52.34 | **50** |
| attacking.stretch_m | 9.38 | 9.73 | **9.55** |
| attacking.width_m | 16.87 | 16.97 | **16.92** |
| defending.anchor_dist_m.defender | 8.37 | 8.48 | **8.42** |
| defending.anchor_dist_m.forward | 15.14 | 15.12 | **15.13** |
| defending.anchor_dist_m.goalkeeper | 1.34 | 1.37 | **1.35** |
| defending.anchor_dist_m.midfielder | 15.21 | 14.03 | **14.62** |
| defending.anchor_dist_shape_m.defender | 7.72 | 8.30 | **8.01** |
| defending.anchor_dist_shape_m.forward | 9.07 | 9.54 | **9.31** |
| defending.anchor_dist_shape_m.midfielder | 9.56 | 8.51 | **9.03** |
| defending.bbox_area_m2 | 252.4 | 280.3 | **266.4** |
| defending.bbox_depth_m | 15.48 | 16.00 | **15.74** |
| defending.bbox_width_m | 16.15 | 16.97 | **16.56** |
| defending.length_m | 15.48 | 16.00 | **15.74** |
| defending.line_x_std_m | 4.30 | 4.62 | **4.46** |
| defending.line_x_variance_m2 | 27.37 | 32.98 | **30.18** |
| defending.nearest_mate_mean_m | 9.64 | 9.85 | **9.74** |
| defending.nearest_mate_p10_m | 4.68 | 3.98 | **4.33** |
| defending.pct_of_open_play | 52.34 | 47.66 | **50** |
| defending.pct_outfield_behind_ball | 63.12 | 63.91 | **63.51** |
| defending.stretch_m | 8.18 | 8.58 | **8.38** |
| defending.swarm2_pct | 0.17 | 2.63 | **1.40** |
| defending.swarm3_pct | 0 | 0.07 | **0.04** |
| defending.width_m | 16.15 | 16.97 | **16.56** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 43.64 | 33.98 | **38.81** |
| counterpress_pct | 45.39 | 54.79 | **50.09** |
| forward_recovery_speed_mps_0_5s | 6.08 | 6.26 | **6.17** |
| forward_sprint_share_0_5s | 51.53 | 55.56 | **53.54** |
| forward_sprint_share_0_5s_7mps | 41.20 | 43.59 | **42.39** |
| forwards_staying_high_mean | 0.90 | 0.90 | **0.90** |
| in_shape_at_turnover_pct | 41.86 | 41.59 | **41.72** |
| mid_recovery_speed_mps_0_5s | 6.41 | 6.65 | **6.53** |
| mid_sprint_share_0_5s | 57.56 | 61.56 | **59.56** |
| mid_sprint_share_0_5s_7mps | 48.03 | 52.26 | **50.15** |
| outfield_stamina_end_permille | 980.2 | 963.7 | **972.0** |
| pct_outfield_behind_ball_at_3s | 65.63 | 56.29 | **60.96** |
| pct_outfield_behind_ball_at_6s | 57.27 | 63.66 | **60.46** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 11.35 | 9.65 | **10.50** |
| time_to_shape_s | 0.83 | 0.81 | **0.82** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 37.60 | 28.34 | **32.97** |
| time_to_shape_static_s | 0.86 | 0.94 | **0.90** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.77 | 22.57 | **21.67** |
| cluster_pct | 3.57 | 2.90 | **3.23** |
| depth_m | 18.69 | 20.03 | **19.36** |
| forward_options_mean | 0.20 | 0.22 | **0.21** |
| nearest_option_dist_m | 12.99 | 12.83 | **12.91** |
| open_options_mean | 1.17 | 1.20 | **1.19** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 58.10 | 65.97 | **62.03** |
| passes_completed_tracked | 146 | 183.3 | **164.7** |
| release_pass_completed_pct | 57.01 | 70.17 | **63.59** |
| releases_per_10min | 27.32 | 32.65 | **29.98** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 5.66 | 4.33 | **5.00** |
| ticks_with_le1_option_pct | 60.76 | 58.91 | **59.83** |
| width_m | 16.65 | 16.99 | **16.82** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.58 | 13.66 | **13.62** |
| accel_gt10_pct | 52.61 | 52.32 | **52.46** |
| accel_mean_mps2 | 13.46 | 13.57 | **13.51** |
| class_time_pct.0 | 12.43 | 13.26 | **12.84** |
| class_time_pct.1 | 7.83 | 8.08 | **7.96** |
| class_time_pct.2 | 60.38 | 59.71 | **60.05** |
| class_time_pct.3 | 19.36 | 18.95 | **19.15** |
| dspeed_max_mps_per_tick | 6.59 | 6.88 | **6.73** |
| heading_change_p95_deg_per_tick_gt3mps | 4.63 | 4.73 | **4.68** |
| heading_change_pct.0_10 | 97.91 | 97.92 | **97.91** |
| heading_change_pct.10_45 | 2.08 | 2.07 | **2.07** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 14.18 | 15.09 | **14.64** |
| lateral_accel_mean_mps2 | 9.08 | 9.35 | **9.21** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 106.3 | 109.6 | **108.0** |
| side_flips_by_class.0_share_pct | 40.62 | 40.94 | **40.78** |
| side_flips_by_class.1_per_player_min | 29.01 | 35.23 | **32.12** |
| side_flips_by_class.1_share_pct | 7.01 | 8.02 | **7.52** |
| side_flips_by_class.2_per_player_min | 22.79 | 24.26 | **23.52** |
| side_flips_by_class.2_share_pct | 42.28 | 40.82 | **41.55** |
| side_flips_by_class.3_per_player_min | 16.98 | 19.22 | **18.10** |
| side_flips_by_class.3_share_pct | 10.09 | 10.22 | **10.15** |
| side_flips_cause.desired_per_player_min | 14.37 | 16.28 | **15.32** |
| side_flips_cause.filter_per_player_min | 14.93 | 15.39 | **15.16** |
| side_flips_cause.limiter_per_player_min | 1.31 | 1.48 | **1.40** |
| side_flips_cause.sampler_per_player_min | 1.94 | 2.35 | **2.14** |
| side_flips_per_player_min | 32.55 | 35.50 | **34.02** |
| side_flips_schmitt_per_player_min | 46.08 | 45.90 | **45.99** |
| side_flips_speed_ge3_per_player_min | 40.28 | 44.91 | **42.60** |
| side_flips_speed_lt3_per_player_min | 15.15 | 14.57 | **14.86** |
| speed_oscillation_pct | 4.95 | 5.08 | **5.01** |
| turn_rate_mean_deg_per_s | 115.2 | 115.3 | **115.3** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.03 | 0.03 | **0.03** |
| any.events_per_min | 0.07 | 0.07 | **0.07** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.03 | 0.03 | **0.03** |
| any.ticks_per_min | 0.10 | 0.10 | **0.10** |
| correction_vel_corrected_p50_mps | 0.44 | 0.50 | **0.47** |
| correction_vel_corrected_p99_mps | 12.52 | 12.10 | **12.31** |
| correction_vel_corrected_pct | 0.12 | 0.13 | **0.13** |
| correction_vel_max_mps | 13.16 | 13.36 | **13.26** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.08 | 0.09 | **0.08** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.03 | 0.03 | **0.03** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.07 | 0.07 | **0.07** |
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
| depth.carrier_episode_mean_ticks | 2 | 2 | **2** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.33 | 7.33 | **7.33** |
| depth.mean_cm | 7.52 | 7.52 | **7.52** |
| depth.onset_closing_speed_mean_mps | 5.44 | 5.44 | **5.44** |
| depth.onset_closing_speed_shallow_mean_mps | 5.44 | 5.44 | **5.44** |
| depth.restart_onset_episodes_per_10min | 0.33 | 0.33 | **0.33** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 35.58 | 36.42 | **36.00** |
| dual_chaser_pct_of_loose | 19.76 | 19.53 | **19.64** |
| dual_chaser_ticks_per_min | 390.6 | 386.4 | **388.5** |
| engagers3_pct_of_carrier_ticks | 0 | 0.66 | **0.33** |
| engagers3_ticks_per_min | 0 | 5.23 | **2.61** |
| mark_steal_per_defender_min | 0.07 | 0.15 | **0.11** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 7 | 8.33 | **7.67** |
| headers_clear | 1.33 | 1.33 | **1.33** |
| headers_pass | 2.67 | 3 | **2.83** |
| headers_shot | 3 | 4 | **3.50** |
| jumps_gk | 9 | 4 | **6.50** |
| jumps_outfield | 14.67 | 16.67 | **15.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.56 | 15.74 | 31-46 |
| width_m | 16.92 | 16.56 | 35-48 |
| stretch_m | 9.55 | 8.38 | 7-16 |
| nearest_mate_mean_m | 10.73 | 9.74 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.17 | 4.33 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 legendary vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `a38c67b3ac5fb784` | |
| 2 | `9b244c90caa5d26e` | |
| 3 | `e143088501d482b7` | |

Match meta (mean over seeds): goals_total = 10.33, open_play_minutes = 10.00, open_play_pct_of_ticks = 89.60, shots_total = 27.67, ticks_simulated = 40218.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 3.67 | 2.33 | **3** |
| goals | 3 | 7.33 | **5.17** |
| offsides | 0.33 | 0.67 | **0.50** |
| passes_completed_pct | 87.82 | 87.02 | **87.42** |
| possession_pct | 48.98 | 51.02 | **50** |
| shots | 12.33 | 15.33 | **13.83** |
| shots_on_target | 7.33 | 11.33 | **9.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 12.33 | 15.33 | **13.83** |
| goals_per_shot | 0.22 | 0.45 | **0.34** |
| mean_distance_m | 9.62 | 9.91 | **9.76** |
| outside_box_pct | 13.53 | 14.46 | **14.00** |
| penalties | 0.33 | 0.67 | **0.50** |
| per_10min | 12.33 | 15.33 | **13.83** |
| sot_pct | 55.99 | 73.04 | **64.52** |
| xg | 3.08 | 3.56 | **3.32** |
| xg_per_10min | 3.08 | 3.56 | **3.32** |
| xg_per_shot | 0.26 | 0.25 | **0.25** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 226.6 | 182.6 | **204.6** |
| clearances_per_10min | 4.33 | 1.67 | **3.00** |
| completion.ground_pct | 91.80 | 91.13 | **91.46** |
| completion.lofted_pct | 53.70 | 39.01 | **46.36** |
| completion.switch_pct | 83.33 | 50 | **66.67** |
| completion.through_pct | 84.45 | 83.86 | **84.15** |
| completion_pct | 87.94 | 86.21 | **87.08** |
| forward_share_pct | 49.36 | 50.06 | **49.71** |
| ground_share_pct | 59.65 | 59.92 | **59.78** |
| intercepted_pct | 7.79 | 9.13 | **8.46** |
| lofted_share_pct | 3.53 | 4.01 | **3.77** |
| mean_length_m | 12.31 | 12.17 | **12.24** |
| restart_passes_per_10min | 17.66 | 13.33 | **15.50** |
| switch_share_pct | 1.04 | 1.50 | **1.27** |
| through_share_pct | 36.82 | 36.07 | **36.45** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 14.33 | 17.00 | **15.66** |
| interceptions_per_10min | 16.66 | 17.66 | **17.16** |
| tackle_attempts_per_10min | 39.66 | 38.99 | **39.32** |
| tackle_success_pct | 60.30 | 65.28 | **62.79** |
| tackles_won_per_10min | 24.00 | 25.33 | **24.66** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.28 | **0.30** |
| closing_down_median_s | 0.06 | 0.07 | **0.06** |
| closing_down_unpressed_pct | 46.63 | 54.60 | **50.61** |
| pressure_share_pct | 34.23 | 28.91 | **31.57** |
| receptions_per_10min | 212.6 | 255.9 | **234.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 2.56 | 18.85 | **10.71** |
| goals_within_10s_per_10min | 0.33 | 3.33 | **1.83** |
| high_turnovers_won_per_10min | 8.00 | 16.66 | **12.33** |
| shot_pct_of_high_turnovers | 25.92 | 35.49 | **30.70** |
| shots_within_10s_per_10min | 2.67 | 6.00 | **4.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.67 | 2.33 | **2** |
| blue_cards | 0.33 | 0.33 | **0.33** |
| fouls | 3.67 | 2.33 | **3** |
| fouls.challenge_per_10min | 2.67 | 1.33 | **2.00** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.67 | **0.33** |
| fouls.impeding_per_10min | 1 | 0.33 | **0.67** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 3.67 | 2.33 | **3.00** |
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
| carrier_episodes_per_10min | 22.33 | 26.66 | **24.49** |
| controlled_player_episodes_per_10min | 92.31 | 91.98 | **92.15** |
| episodes_per_10min | 132.0 | 132.0 | **132.0** |
| initiated_per_10min | 67.65 | 64.32 | **65.99** |
| off_ball_episodes_per_10min | 82.98 | 82.98 | **82.98** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 49.17 | 33.97 | **41.57** |
| catches | 2.67 | 1.67 | **2.17** |
| claims_non_save | 0.67 | 1 | **0.83** |
| dive.count | 11.33 | 7.33 | **9.33** |
| dive.down_max_ticks | 41 | 38.33 | **39.67** |
| dive.down_mean_ticks | 23.53 | 20.17 | **21.85** |
| dive.duration_max_ticks | 57.33 | 55.33 | **56.33** |
| dive.duration_mean_ticks | 30.54 | 25.35 | **27.94** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 38.89 | 12.79 | **25.84** |
| dive.live_ball_down.airborne_ticks_per_10min | 109.3 | 74.98 | **92.15** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 120.0 | 78.64 | **99.31** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 23.00 | 14.00 | **18.50** |
| dive.live_ball_down_ticks | 143 | 92.67 | **117.8** |
| dive.live_ball_down_ticks_per_10min | 143.0 | 92.64 | **117.8** |
| dive.per_10min | 11.33 | 7.33 | **9.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 63.37 | 52.61 | **57.99** |
| excursion_mean_s | 0.66 | 0.09 | **0.38** |
| excursions_gt1s_per_10min | 0.33 | 0 | **0.17** |
| gathers | 3.33 | 2.67 | **3** |
| goals_conceded | 7.33 | 3 | **5.17** |
| goals_conceded_gk_gt3m_off_line | 6 | 1.67 | **3.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.89 | 1.66 | **1.77** |
| hands.hold_mean_s | 1.54 | 1.30 | **1.42** |
| hands.holds | 2.67 | 2 | **2.33** |
| line_dist_at_conceded_shot_mean_m | 4.29 | 2.97 | **3.63** |
| line_dist_max_m | 5.91 | 5.56 | **5.74** |
| line_dist_mean_m | 3.10 | 3.11 | **3.11** |
| parries | 2.67 | 3.33 | **3** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.11 | 0.04 | **0.08** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.67 | 2 | **1.33** |
| rush_per_10min | 0.67 | 2.00 | **1.33** |
| saves | 5.67 | 5 | **5.33** |
| tips_over | 0.33 | 0 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.59 | 9.53 | **9.06** |
| attacking.anchor_dist_m.forward | 12.57 | 12.84 | **12.70** |
| attacking.anchor_dist_m.goalkeeper | 1.12 | 1.16 | **1.14** |
| attacking.anchor_dist_m.midfielder | 16.49 | 15.92 | **16.20** |
| attacking.anchor_dist_shape_m.defender | 5.73 | 6.25 | **5.99** |
| attacking.anchor_dist_shape_m.forward | 9.66 | 9.80 | **9.73** |
| attacking.anchor_dist_shape_m.midfielder | 11.88 | 10.57 | **11.23** |
| attacking.bbox_area_m2 | 320.3 | 322.5 | **321.4** |
| attacking.bbox_depth_m | 19.07 | 19.10 | **19.09** |
| attacking.bbox_width_m | 16.25 | 16.50 | **16.37** |
| attacking.length_m | 19.07 | 19.10 | **19.09** |
| attacking.nearest_mate_mean_m | 10.53 | 10.55 | **10.54** |
| attacking.nearest_mate_p10_m | 3.95 | 4.00 | **3.98** |
| attacking.pct_of_open_play | 50.91 | 49.09 | **50** |
| attacking.stretch_m | 9.29 | 9.39 | **9.34** |
| attacking.width_m | 16.25 | 16.50 | **16.37** |
| defending.anchor_dist_m.defender | 8.17 | 8.42 | **8.30** |
| defending.anchor_dist_m.forward | 15.46 | 14.80 | **15.13** |
| defending.anchor_dist_m.goalkeeper | 1.39 | 1.37 | **1.38** |
| defending.anchor_dist_m.midfielder | 15.69 | 13.25 | **14.47** |
| defending.anchor_dist_shape_m.defender | 8.32 | 8.52 | **8.42** |
| defending.anchor_dist_shape_m.forward | 9.53 | 9.85 | **9.69** |
| defending.anchor_dist_shape_m.midfielder | 10.92 | 8.21 | **9.57** |
| defending.bbox_area_m2 | 257.0 | 247.3 | **252.2** |
| defending.bbox_depth_m | 15.51 | 14.96 | **15.23** |
| defending.bbox_width_m | 15.52 | 16.13 | **15.83** |
| defending.length_m | 15.51 | 14.96 | **15.23** |
| defending.line_x_std_m | 4.53 | 4.21 | **4.37** |
| defending.line_x_variance_m2 | 33.00 | 27.99 | **30.50** |
| defending.nearest_mate_mean_m | 9.25 | 9.53 | **9.39** |
| defending.nearest_mate_p10_m | 2.82 | 3.86 | **3.34** |
| defending.pct_of_open_play | 49.09 | 50.91 | **50** |
| defending.pct_outfield_behind_ball | 61.06 | 67.73 | **64.40** |
| defending.stretch_m | 8.15 | 8.11 | **8.13** |
| defending.swarm2_pct | 4.15 | 1.47 | **2.81** |
| defending.swarm3_pct | 0.11 | 0 | **0.05** |
| defending.width_m | 15.52 | 16.13 | **15.83** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 40.66 | 37.32 | **38.99** |
| counterpress_pct | 43.93 | 52.87 | **48.40** |
| forward_recovery_speed_mps_0_5s | 6.61 | 6.27 | **6.44** |
| forward_sprint_share_0_5s | 61.69 | 55.22 | **58.45** |
| forward_sprint_share_0_5s_7mps | 51.31 | 43.13 | **47.22** |
| forwards_staying_high_mean | 0.85 | 0.83 | **0.84** |
| in_shape_at_turnover_pct | 51.16 | 54.63 | **52.90** |
| mid_recovery_speed_mps_0_5s | 6.42 | 6.36 | **6.39** |
| mid_sprint_share_0_5s | 57.91 | 55.38 | **56.64** |
| mid_sprint_share_0_5s_7mps | 49.33 | 46.43 | **47.88** |
| outfield_stamina_end_permille | 984.2 | 978.5 | **981.4** |
| pct_outfield_behind_ball_at_3s | 56.04 | 64.14 | **60.09** |
| pct_outfield_behind_ball_at_6s | 64.72 | 63.90 | **64.31** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 16.49 | 17.51 | **17.00** |
| time_to_shape_s | 0.83 | 0.55 | **0.69** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 32.14 | 30.28 | **31.21** |
| time_to_shape_static_s | 0.90 | 1.00 | **0.95** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.89 | 21.92 | **21.40** |
| cluster_pct | 4.24 | 5.12 | **4.68** |
| depth_m | 19.34 | 19.08 | **19.21** |
| forward_options_mean | 0.28 | 0.17 | **0.23** |
| nearest_option_dist_m | 12.57 | 12.96 | **12.77** |
| open_options_mean | 1.29 | 1.12 | **1.20** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 69.36 | 62.15 | **65.75** |
| passes_completed_tracked | 196.3 | 154.3 | **175.3** |
| release_pass_completed_pct | 70.17 | 66.20 | **68.18** |
| releases_per_10min | 39.66 | 31.99 | **35.83** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 7.00 | 8.00 | **7.50** |
| ticks_with_le1_option_pct | 56.09 | 64.73 | **60.41** |
| width_m | 16.16 | 16.39 | **16.27** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 14.05 | 14.00 | **14.02** |
| accel_gt10_pct | 54.31 | 53.86 | **54.08** |
| accel_mean_mps2 | 13.93 | 13.90 | **13.91** |
| class_time_pct.0 | 13.07 | 12.68 | **12.88** |
| class_time_pct.1 | 9.88 | 9.14 | **9.51** |
| class_time_pct.2 | 58.64 | 58.98 | **58.81** |
| class_time_pct.3 | 18.41 | 19.20 | **18.81** |
| dspeed_max_mps_per_tick | 6.88 | 6.50 | **6.69** |
| heading_change_p95_deg_per_tick_gt3mps | 4.81 | 4.77 | **4.79** |
| heading_change_pct.0_10 | 97.89 | 97.84 | **97.87** |
| heading_change_pct.10_45 | 2.11 | 2.14 | **2.12** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 16.76 | 15.85 | **16.30** |
| lateral_accel_mean_mps2 | 9.48 | 9.41 | **9.45** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 123.4 | 111.1 | **117.2** |
| side_flips_by_class.0_share_pct | 41.42 | 39.06 | **40.24** |
| side_flips_by_class.1_per_player_min | 33.85 | 37.76 | **35.81** |
| side_flips_by_class.1_share_pct | 8.61 | 9.57 | **9.09** |
| side_flips_by_class.2_per_player_min | 26.31 | 25.22 | **25.77** |
| side_flips_by_class.2_share_pct | 39.61 | 41.22 | **40.41** |
| side_flips_by_class.3_per_player_min | 21.92 | 19.03 | **20.47** |
| side_flips_by_class.3_share_pct | 10.36 | 10.14 | **10.25** |
| side_flips_cause.desired_per_player_min | 17.88 | 15.60 | **16.74** |
| side_flips_cause.filter_per_player_min | 16.86 | 16.50 | **16.68** |
| side_flips_cause.limiter_per_player_min | 1.61 | 1.43 | **1.52** |
| side_flips_cause.sampler_per_player_min | 2.59 | 2.53 | **2.56** |
| side_flips_per_player_min | 38.95 | 36.07 | **37.51** |
| side_flips_schmitt_per_player_min | 48.66 | 47.73 | **48.20** |
| side_flips_speed_ge3_per_player_min | 49.31 | 44.44 | **46.87** |
| side_flips_speed_lt3_per_player_min | 15.30 | 16.38 | **15.84** |
| speed_oscillation_pct | 5.21 | 5.05 | **5.13** |
| turn_rate_mean_deg_per_s | 118.0 | 117.1 | **117.5** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.22 | 0.22 | **0.22** |
| any.depth_mean_m | 0.18 | 0.18 | **0.18** |
| any.events_per_min | 0.20 | 0.20 | **0.20** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.17 | 0.17 | **0.17** |
| any.ticks_per_min | 0.23 | 0.23 | **0.23** |
| correction_vel_corrected_p50_mps | 0.33 | 0.33 | **0.33** |
| correction_vel_corrected_p99_mps | 12.64 | 13.09 | **12.86** |
| correction_vel_corrected_pct | 0.12 | 0.11 | **0.12** |
| correction_vel_max_mps | 13.45 | 14.12 | **13.78** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.07 | 0.06 | **0.07** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.03 | 0.03 | **0.03** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.07 | 0.07 | **0.07** |
| teammate.depth_max_m | 0.15 | 0.22 | **0.18** |
| teammate.depth_mean_m | 0.15 | 0.22 | **0.18** |
| teammate.events_per_min | 0.07 | 0.10 | **0.08** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.07 | 0.10 | **0.08** |
| teammate.ticks_per_min | 0.07 | 0.10 | **0.08** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 2 | 2 | **2** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 22.00 | 22.00 | **22.00** |
| depth.mean_cm | 18.42 | 18.42 | **18.42** |
| depth.onset_closing_speed_mean_mps | 5.70 | 5.70 | **5.70** |
| depth.onset_closing_speed_shallow_mean_mps | 5.70 | 5.70 | **5.70** |
| depth.restart_onset_episodes_per_10min | 1.67 | 1.67 | **1.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1.67 | 1.67 | **1.67** |
| depth.ticks_gt5cm_per_10min | 1.67 | 1.67 | **1.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 35.84 | 36.31 | **36.08** |
| dual_chaser_pct_of_loose | 20.68 | 19.25 | **19.96** |
| dual_chaser_ticks_per_min | 417.3 | 387.8 | **402.5** |
| engagers3_pct_of_carrier_ticks | 1.31 | 0.56 | **0.94** |
| engagers3_ticks_per_min | 10.50 | 4.13 | **7.31** |
| mark_steal_per_defender_min | 0.22 | 0.07 | **0.15** |
| max_simultaneous_chasers | 4.33 | 4.33 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 3.67 | 3.67 | **3.67** |
| headers_clear | 0 | 1 | **0.50** |
| headers_pass | 1.33 | 1 | **1.17** |
| headers_shot | 2.33 | 1.67 | **2** |
| jumps_gk | 5.33 | 3.67 | **4.50** |
| jumps_outfield | 10.33 | 8.33 | **9.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.09 | 15.23 | 31-46 |
| width_m | 16.37 | 15.83 | 35-48 |
| stretch_m | 9.34 | 8.13 | 7-16 |
| nearest_mate_mean_m | 10.54 | 9.39 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.98 | 3.34 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 world_class vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `f6723250d012ccc0` | |
| 2 | `79dbecfe8aedd22d` | |
| 3 | `48526c4dd5c9e641` | |

Match meta (mean over seeds): goals_total = 6, open_play_minutes = 10.00, open_play_pct_of_ticks = 92.77, shots_total = 19, ticks_simulated = 38816.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 0.67 | **0.83** |
| goals | 1 | 5 | **3** |
| offsides | 0.33 | 1.67 | **1** |
| passes_completed_pct | 87.64 | 85.99 | **86.81** |
| possession_pct | 50.57 | 49.43 | **50** |
| shots | 8.33 | 10.67 | **9.50** |
| shots_on_target | 5 | 8 | **6.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 8.33 | 10.67 | **9.50** |
| goals_per_shot | 0.08 | 0.54 | **0.31** |
| mean_distance_m | 10.66 | 9.59 | **10.13** |
| outside_box_pct | 26.50 | 13.49 | **19.99** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 8.33 | 10.67 | **9.50** |
| sot_pct | 59.40 | 76.19 | **67.80** |
| xg | 1.77 | 2.43 | **2.10** |
| xg_per_10min | 1.77 | 2.43 | **2.10** |
| xg_per_shot | 0.20 | 0.23 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 226.3 | 214.3 | **220.3** |
| clearances_per_10min | 3.00 | 4.00 | **3.50** |
| completion.ground_pct | 91.54 | 91.19 | **91.37** |
| completion.lofted_pct | 44.34 | 52.60 | **48.47** |
| completion.switch_pct | 57.50 | 44.44 | **50.97** |
| completion.through_pct | 85.26 | 83.25 | **84.25** |
| completion_pct | 87.41 | 86.44 | **86.93** |
| forward_share_pct | 52.79 | 48.05 | **50.42** |
| ground_share_pct | 57.96 | 57.71 | **57.84** |
| intercepted_pct | 9.23 | 9.57 | **9.40** |
| lofted_share_pct | 3.13 | 4.35 | **3.74** |
| mean_length_m | 12.27 | 12.22 | **12.24** |
| restart_passes_per_10min | 18.33 | 9.33 | **13.83** |
| switch_share_pct | 1.35 | 1.50 | **1.43** |
| through_share_pct | 38.91 | 37.94 | **38.43** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 20.33 | 16.67 | **18.50** |
| interceptions_per_10min | 20.33 | 21.00 | **20.67** |
| tackle_attempts_per_10min | 31.33 | 42.33 | **36.83** |
| tackle_success_pct | 67.50 | 68.27 | **67.88** |
| tackles_won_per_10min | 21.00 | 29.00 | **25.00** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.24 | 0.31 | **0.28** |
| closing_down_median_s | 0.03 | 0.07 | **0.05** |
| closing_down_unpressed_pct | 50.79 | 49.39 | **50.09** |
| pressure_share_pct | 34.98 | 28.06 | **31.52** |
| receptions_per_10min | 242.0 | 257.0 | **249.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 15.90 | **7.95** |
| goals_within_10s_per_10min | 0 | 2.33 | **1.17** |
| high_turnovers_won_per_10min | 10.00 | 15.33 | **12.67** |
| shot_pct_of_high_turnovers | 24.56 | 32.32 | **28.44** |
| shots_within_10s_per_10min | 2.00 | 5.00 | **3.50** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0.33 | **0.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 0.67 | **0.83** |
| fouls.challenge_per_10min | 1 | 0.67 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1 | 0.67 | **0.83** |
| fouls_per_yellow | 1 | NaN | **1** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.33 | 0 | **0.17** |
| penalties_conceded | 0 | 0.33 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.67 | 0 | **0.33** |
| yellow_cards_per_10min | 0.67 | 0 | **0.33** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 20.67 | 19.00 | **19.83** |
| controlled_player_episodes_per_10min | 76.00 | 85.66 | **80.83** |
| episodes_per_10min | 128.7 | 128.7 | **128.7** |
| initiated_per_10min | 58.33 | 70.33 | **64.33** |
| off_ball_episodes_per_10min | 89.00 | 89.00 | **89.00** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 50 | 10.83 | **30.42** |
| catches | 1.67 | 0.67 | **1.17** |
| claims_non_save | 1 | 0.33 | **0.67** |
| dive.count | 8.33 | 5 | **6.67** |
| dive.down_max_ticks | 36.33 | 40.33 | **38.33** |
| dive.down_mean_ticks | 26.45 | 19.33 | **22.89** |
| dive.duration_max_ticks | 47 | 58 | **52.50** |
| dive.duration_mean_ticks | 30.03 | 29.37 | **29.70** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 51.52 | 4.17 | **27.84** |
| dive.live_ball_down.airborne_ticks_per_10min | 75.00 | 58.33 | **66.66** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 77.00 | 67.00 | **72.00** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 16.33 | 6.00 | **11.17** |
| dive.live_ball_down_ticks | 93.33 | 73 | **83.17** |
| dive.live_ball_down_ticks_per_10min | 93.33 | 73.00 | **83.16** |
| dive.per_10min | 8.33 | 5.00 | **6.67** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 65.24 | 61.92 | **63.58** |
| excursion_mean_s | 0.16 | 0.91 | **0.54** |
| excursions_gt1s_per_10min | 0 | 0.33 | **0.17** |
| gathers | 2.67 | 1 | **1.83** |
| goals_conceded | 5 | 1 | **3** |
| goals_conceded_gk_gt3m_off_line | 3 | 0.67 | **1.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.15 | 1.06 | **1.11** |
| hands.hold_mean_s | 1.28 | 1.59 | **1.43** |
| hands.holds | 2.33 | 0.67 | **1.50** |
| line_dist_at_conceded_shot_mean_m | 3.51 | 0.77 | **2.14** |
| line_dist_max_m | 5.45 | 5.96 | **5.70** |
| line_dist_mean_m | 3.09 | 3.08 | **3.09** |
| parries | 1.67 | 4 | **2.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.03 | 0.15 | **0.09** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.33 | 1 | **0.67** |
| rush_per_10min | 0.33 | 1.00 | **0.67** |
| saves | 3.33 | 5 | **4.17** |
| tips_over | 0 | 0.33 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.12 | 9.26 | **9.19** |
| attacking.anchor_dist_m.forward | 12.53 | 13.02 | **12.78** |
| attacking.anchor_dist_m.goalkeeper | 1.13 | 1.14 | **1.14** |
| attacking.anchor_dist_m.midfielder | 17.04 | 17.31 | **17.17** |
| attacking.anchor_dist_shape_m.defender | 5.96 | 6.03 | **5.99** |
| attacking.anchor_dist_shape_m.forward | 9.78 | 10.16 | **9.97** |
| attacking.anchor_dist_shape_m.midfielder | 12.15 | 12.20 | **12.18** |
| attacking.bbox_area_m2 | 312.4 | 321.4 | **316.9** |
| attacking.bbox_depth_m | 18.98 | 18.86 | **18.92** |
| attacking.bbox_width_m | 15.89 | 16.49 | **16.19** |
| attacking.length_m | 18.98 | 18.86 | **18.92** |
| attacking.nearest_mate_mean_m | 10.18 | 10.35 | **10.26** |
| attacking.nearest_mate_p10_m | 3.84 | 3.82 | **3.83** |
| attacking.pct_of_open_play | 49.90 | 50.10 | **50** |
| attacking.stretch_m | 9.17 | 9.23 | **9.20** |
| attacking.width_m | 15.89 | 16.49 | **16.19** |
| defending.anchor_dist_m.defender | 8.60 | 7.88 | **8.24** |
| defending.anchor_dist_m.forward | 14.49 | 14.45 | **14.47** |
| defending.anchor_dist_m.goalkeeper | 1.41 | 1.33 | **1.37** |
| defending.anchor_dist_m.midfielder | 15.45 | 15.70 | **15.58** |
| defending.anchor_dist_shape_m.defender | 8.21 | 7.75 | **7.98** |
| defending.anchor_dist_shape_m.forward | 9.58 | 9.62 | **9.60** |
| defending.anchor_dist_shape_m.midfielder | 10.65 | 11.66 | **11.15** |
| defending.bbox_area_m2 | 264.2 | 253.6 | **258.9** |
| defending.bbox_depth_m | 16.04 | 15.96 | **16.00** |
| defending.bbox_width_m | 15.73 | 15.19 | **15.46** |
| defending.length_m | 16.04 | 15.96 | **16.00** |
| defending.line_x_std_m | 4.73 | 4.54 | **4.63** |
| defending.line_x_variance_m2 | 33.90 | 30.84 | **32.37** |
| defending.nearest_mate_mean_m | 9.42 | 9.32 | **9.37** |
| defending.nearest_mate_p10_m | 3.57 | 3.53 | **3.55** |
| defending.pct_of_open_play | 50.10 | 49.90 | **50** |
| defending.pct_outfield_behind_ball | 61.49 | 67.06 | **64.27** |
| defending.stretch_m | 8.27 | 8.08 | **8.18** |
| defending.swarm2_pct | 2.93 | 1.77 | **2.35** |
| defending.swarm3_pct | 0.06 | 0 | **0.03** |
| defending.width_m | 15.73 | 15.19 | **15.46** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 44.33 | 38.67 | **41.50** |
| counterpress_pct | 51.57 | 52.06 | **51.82** |
| forward_recovery_speed_mps_0_5s | 6.42 | 6.30 | **6.36** |
| forward_sprint_share_0_5s | 57.19 | 55.83 | **56.51** |
| forward_sprint_share_0_5s_7mps | 45.19 | 43.59 | **44.39** |
| forwards_staying_high_mean | 0.86 | 0.90 | **0.88** |
| in_shape_at_turnover_pct | 45.67 | 37.27 | **41.47** |
| mid_recovery_speed_mps_0_5s | 6.56 | 6.49 | **6.52** |
| mid_sprint_share_0_5s | 59.16 | 58.62 | **58.89** |
| mid_sprint_share_0_5s_7mps | 50.63 | 49.12 | **49.87** |
| outfield_stamina_end_permille | 964 | 952.2 | **958.1** |
| pct_outfield_behind_ball_at_3s | 54.34 | 65.10 | **59.72** |
| pct_outfield_behind_ball_at_6s | 59.84 | 62.13 | **60.98** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 10.83 | 10.40 | **10.62** |
| time_to_shape_s | 0.76 | 0.83 | **0.79** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 29.81 | 21.60 | **25.71** |
| time_to_shape_static_s | 0.84 | 0.88 | **0.86** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.86 | 20.66 | **20.76** |
| cluster_pct | 4.49 | 5.49 | **4.99** |
| depth_m | 18.87 | 19.06 | **18.97** |
| forward_options_mean | 0.25 | 0.20 | **0.22** |
| nearest_option_dist_m | 12.33 | 12.64 | **12.48** |
| open_options_mean | 1.27 | 1.17 | **1.22** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 64.85 | 65.39 | **65.12** |
| passes_completed_tracked | 196.3 | 183.7 | **190** |
| release_pass_completed_pct | 59.10 | 68.52 | **63.81** |
| releases_per_10min | 32.67 | 37.33 | **35.00** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 6.00 | 4.33 | **5.17** |
| ticks_with_le1_option_pct | 58.29 | 60.73 | **59.51** |
| width_m | 15.72 | 16.50 | **16.11** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 14.12 | 14.27 | **14.19** |
| accel_gt10_pct | 54.87 | 55.06 | **54.96** |
| accel_mean_mps2 | 13.98 | 14.17 | **14.08** |
| class_time_pct.0 | 13.14 | 12.46 | **12.80** |
| class_time_pct.1 | 8.63 | 9.75 | **9.19** |
| class_time_pct.2 | 59.64 | 59.31 | **59.48** |
| class_time_pct.3 | 18.58 | 18.48 | **18.53** |
| dspeed_max_mps_per_tick | 6.19 | 6.97 | **6.58** |
| heading_change_p95_deg_per_tick_gt3mps | 4.76 | 4.83 | **4.79** |
| heading_change_pct.0_10 | 97.94 | 97.85 | **97.89** |
| heading_change_pct.10_45 | 2.05 | 2.14 | **2.10** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 16.32 | 16.81 | **16.56** |
| lateral_accel_mean_mps2 | 9.55 | 9.79 | **9.67** |
| reversals_per_player_min | 0 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 115.7 | 120.9 | **118.3** |
| side_flips_by_class.0_share_pct | 40.44 | 39.23 | **39.83** |
| side_flips_by_class.1_per_player_min | 38.11 | 37.99 | **38.05** |
| side_flips_by_class.1_share_pct | 8.75 | 9.65 | **9.20** |
| side_flips_by_class.2_per_player_min | 25.93 | 26.27 | **26.10** |
| side_flips_by_class.2_share_pct | 41.07 | 40.58 | **40.82** |
| side_flips_by_class.3_per_player_min | 19.69 | 21.92 | **20.81** |
| side_flips_by_class.3_share_pct | 9.75 | 10.54 | **10.14** |
| side_flips_cause.desired_per_player_min | 17.15 | 16.97 | **17.06** |
| side_flips_cause.filter_per_player_min | 16.26 | 17.25 | **16.76** |
| side_flips_cause.limiter_per_player_min | 1.83 | 1.67 | **1.75** |
| side_flips_cause.sampler_per_player_min | 2.40 | 2.53 | **2.46** |
| side_flips_per_player_min | 37.63 | 38.42 | **38.02** |
| side_flips_schmitt_per_player_min | 49.05 | 49.39 | **49.22** |
| side_flips_speed_ge3_per_player_min | 46.51 | 47.75 | **47.13** |
| side_flips_speed_lt3_per_player_min | 16.72 | 16.54 | **16.63** |
| speed_oscillation_pct | 5.21 | 5.17 | **5.19** |
| turn_rate_mean_deg_per_s | 118.4 | 119.9 | **119.2** |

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
| correction_vel_corrected_p50_mps | 0.38 | 0.36 | **0.37** |
| correction_vel_corrected_p99_mps | 12.66 | 12.73 | **12.69** |
| correction_vel_corrected_pct | 0.10 | 0.10 | **0.10** |
| correction_vel_max_mps | 13.46 | 13.41 | **13.43** |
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
| cruise_over72_pct | 37.52 | 36.09 | **36.80** |
| dual_chaser_pct_of_loose | 20.48 | 20.89 | **20.68** |
| dual_chaser_ticks_per_min | 426.1 | 434.7 | **430.4** |
| engagers3_pct_of_carrier_ticks | 1.21 | 0.71 | **0.96** |
| engagers3_ticks_per_min | 9.00 | 5.47 | **7.23** |
| mark_steal_per_defender_min | 0.12 | 0.29 | **0.20** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 3.67 | 4.33 | **4** |
| headers_clear | 0 | 1.33 | **0.67** |
| headers_pass | 2 | 1 | **1.50** |
| headers_shot | 1.67 | 2 | **1.83** |
| jumps_gk | 3.67 | 3.33 | **3.50** |
| jumps_outfield | 10 | 9.33 | **9.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 18.92 | 16.00 | 31-46 |
| width_m | 16.19 | 15.46 | 35-48 |
| stretch_m | 9.20 | 8.18 | 7-16 |
| nearest_mate_mean_m | 10.26 | 9.37 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.83 | 3.55 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 legendary vs amateur (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `316ca026e370e71c` | |
| 2 | `b9ca1ab3a580e459` | |
| 3 | `c7fd3a63fa43e8d9` | |

Match meta (mean over seeds): goals_total = 11, open_play_minutes = 10.01, open_play_pct_of_ticks = 88.49, shots_total = 31, ticks_simulated = 40735

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.67 | 1.33 | **1.50** |
| goals | 9 | 2 | **5.50** |
| offsides | 1.67 | 1 | **1.33** |
| passes_completed_pct | 84.60 | 88.35 | **86.48** |
| possession_pct | 52.04 | 47.96 | **50** |
| shots | 18.33 | 12.67 | **15.50** |
| shots_on_target | 11.67 | 4.33 | **8** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 18.33 | 12.67 | **15.50** |
| goals_per_shot | 0.50 | 0.13 | **0.32** |
| mean_distance_m | 9.55 | 13.16 | **11.36** |
| outside_box_pct | 7.61 | 73.98 | **40.79** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 18.32 | 12.66 | **15.49** |
| sot_pct | 64.19 | 32.87 | **48.53** |
| xg | 4.17 | 2.08 | **3.12** |
| xg_per_10min | 4.16 | 2.08 | **3.12** |
| xg_per_shot | 0.23 | 0.15 | **0.19** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 191.9 | 140.9 | **166.4** |
| clearances_per_10min | 5.99 | 1.67 | **3.83** |
| completion.ground_pct | 91.98 | 85.27 | **88.62** |
| completion.lofted_pct | 39.29 | 31.11 | **35.20** |
| completion.switch_pct | 58.33 | 58.33 | **58.33** |
| completion.through_pct | 78.40 | 85.97 | **82.18** |
| completion_pct | 84.75 | 83.85 | **84.30** |
| forward_share_pct | 47.16 | 59.93 | **53.54** |
| ground_share_pct | 60.83 | 73.55 | **67.19** |
| intercepted_pct | 10.38 | 12.47 | **11.43** |
| lofted_share_pct | 4.66 | 3.48 | **4.07** |
| mean_length_m | 12.44 | 11.83 | **12.14** |
| restart_passes_per_10min | 16.65 | 22.31 | **19.48** |
| switch_share_pct | 1.91 | 1.72 | **1.81** |
| through_share_pct | 34.51 | 22.98 | **28.74** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 13.99 | 21.32 | **17.65** |
| interceptions_per_10min | 17.65 | 19.99 | **18.82** |
| tackle_attempts_per_10min | 34.30 | 8.66 | **21.48** |
| tackle_success_pct | 69.78 | 97.22 | **83.50** |
| tackles_won_per_10min | 23.98 | 8.32 | **16.15** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.39 | 0.38 | **0.39** |
| closing_down_median_s | 0.17 | 0.05 | **0.11** |
| closing_down_unpressed_pct | 40.86 | 50.38 | **45.62** |
| pressure_share_pct | 32.79 | 30.95 | **31.87** |
| receptions_per_10min | 167.2 | 217.2 | **192.2** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 18.60 | 4.17 | **11.38** |
| goals_within_10s_per_10min | 2.33 | 0.33 | **1.33** |
| high_turnovers_won_per_10min | 14.32 | 6.33 | **10.32** |
| shot_pct_of_high_turnovers | 30.06 | 44.44 | **37.25** |
| shots_within_10s_per_10min | 4.33 | 3.00 | **3.66** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 1 | **0.67** |
| blue_cards | 0.33 | 0.33 | **0.33** |
| fouls | 1.67 | 1.33 | **1.50** |
| fouls.challenge_per_10min | 1.33 | 1.33 | **1.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0 | **0.17** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.67 | 1.33 | **1.50** |
| fouls_per_yellow | NaN | 2 | **2** |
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
| carrier_episodes_per_10min | 17.65 | 21.31 | **19.48** |
| controlled_player_episodes_per_10min | 80.27 | 83.60 | **81.93** |
| episodes_per_10min | 127.6 | 127.6 | **127.6** |
| initiated_per_10min | 72.61 | 54.96 | **63.78** |
| off_ball_episodes_per_10min | 88.60 | 88.60 | **88.60** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 16.67 | 23.33 | **20** |
| catches | 0.67 | 1 | **0.83** |
| claims_non_save | 0 | 2.33 | **1.17** |
| dive.count | 5 | 9 | **7** |
| dive.down_max_ticks | 39.67 | 48.67 | **44.17** |
| dive.down_mean_ticks | 20.87 | 24.99 | **22.93** |
| dive.duration_max_ticks | 53.67 | 72 | **62.83** |
| dive.duration_mean_ticks | 35.15 | 31.55 | **33.35** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.67 | **0.33** |
| dive.in_goal_scored_pct | 24.07 | 41.67 | **32.87** |
| dive.live_ball_down.airborne_ticks_per_10min | 64.97 | 73.60 | **69.29** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 80.64 | 80.26 | **80.45** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 4.66 | 15.64 | **10.15** |
| dive.live_ball_down_ticks | 85.33 | 96 | **90.67** |
| dive.live_ball_down_ticks_per_10min | 85.30 | 95.90 | **90.60** |
| dive.per_10min | 5.00 | 8.99 | **6.99** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 66.96 | 62.27 | **64.61** |
| excursion_mean_s | 0 | 0.24 | **0.12** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 0.67 | 3.33 | **2** |
| goals_conceded | 2 | 9 | **5.50** |
| goals_conceded_gk_gt3m_off_line | 1.33 | 6 | **3.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.40 | 1.52 | **1.46** |
| hands.hold_mean_s | 2.10 | 1.14 | **1.62** |
| hands.holds | 0.67 | 2.67 | **1.67** |
| line_dist_at_conceded_shot_mean_m | 2.28 | 3.46 | **2.87** |
| line_dist_max_m | 5.24 | 5.75 | **5.49** |
| line_dist_mean_m | 3.07 | 3.02 | **3.04** |
| parries | 2.33 | 2.33 | **2.33** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0 | 0.08 | **0.04** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.67 | **0.33** |
| rush_count | 0 | 1.33 | **0.67** |
| rush_per_10min | 0 | 1.33 | **0.67** |
| saves | 4.33 | 3.67 | **4** |
| tips_over | 1.33 | 0.33 | **0.83** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.41 | 9.39 | **9.40** |
| attacking.anchor_dist_m.forward | 12.34 | 13.91 | **13.13** |
| attacking.anchor_dist_m.goalkeeper | 1.14 | 1.20 | **1.17** |
| attacking.anchor_dist_m.midfielder | 15.73 | 15.22 | **15.47** |
| attacking.anchor_dist_shape_m.defender | 5.73 | 6.11 | **5.92** |
| attacking.anchor_dist_shape_m.forward | 9.33 | 10.22 | **9.77** |
| attacking.anchor_dist_shape_m.midfielder | 10.03 | 9.69 | **9.86** |
| attacking.bbox_area_m2 | 356.7 | 289.6 | **323.2** |
| attacking.bbox_depth_m | 20.27 | 18.43 | **19.35** |
| attacking.bbox_width_m | 17.10 | 15.66 | **16.38** |
| attacking.length_m | 20.27 | 18.43 | **19.35** |
| attacking.nearest_mate_mean_m | 11.10 | 9.99 | **10.54** |
| attacking.nearest_mate_p10_m | 4.10 | 3.82 | **3.96** |
| attacking.pct_of_open_play | 52.02 | 47.98 | **50** |
| attacking.stretch_m | 9.88 | 9.02 | **9.45** |
| attacking.width_m | 17.10 | 15.66 | **16.38** |
| defending.anchor_dist_m.defender | 9.13 | 8.80 | **8.96** |
| defending.anchor_dist_m.forward | 14.89 | 15.27 | **15.08** |
| defending.anchor_dist_m.goalkeeper | 1.34 | 1.41 | **1.38** |
| defending.anchor_dist_m.midfielder | 14.08 | 13.67 | **13.87** |
| defending.anchor_dist_shape_m.defender | 8.20 | 8.27 | **8.24** |
| defending.anchor_dist_shape_m.forward | 9.59 | 9.03 | **9.31** |
| defending.anchor_dist_shape_m.midfielder | 8.94 | 7.89 | **8.42** |
| defending.bbox_area_m2 | 300.3 | 256.4 | **278.4** |
| defending.bbox_depth_m | 16.58 | 15.45 | **16.02** |
| defending.bbox_width_m | 16.86 | 16.43 | **16.65** |
| defending.length_m | 16.58 | 15.45 | **16.02** |
| defending.line_x_std_m | 5.12 | 4.11 | **4.61** |
| defending.line_x_variance_m2 | 39.04 | 26.71 | **32.87** |
| defending.nearest_mate_mean_m | 10.04 | 9.78 | **9.91** |
| defending.nearest_mate_p10_m | 3.30 | 4.85 | **4.08** |
| defending.pct_of_open_play | 47.98 | 52.02 | **50** |
| defending.pct_outfield_behind_ball | 64.54 | 64.29 | **64.42** |
| defending.stretch_m | 8.73 | 8.25 | **8.49** |
| defending.swarm2_pct | 3.33 | 0.44 | **1.89** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.86 | 16.43 | **16.65** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 26.31 | 34.97 | **30.64** |
| counterpress_pct | 43.07 | 35.47 | **39.27** |
| forward_recovery_speed_mps_0_5s | 6.71 | 5.95 | **6.33** |
| forward_sprint_share_0_5s | 64.01 | 49.62 | **56.81** |
| forward_sprint_share_0_5s_7mps | 53.18 | 37.78 | **45.48** |
| forwards_staying_high_mean | 0.76 | 0.90 | **0.83** |
| in_shape_at_turnover_pct | 44.63 | 38.61 | **41.62** |
| mid_recovery_speed_mps_0_5s | 6.54 | 6.06 | **6.30** |
| mid_sprint_share_0_5s | 60.00 | 50.41 | **55.21** |
| mid_sprint_share_0_5s_7mps | 51.50 | 41.38 | **46.44** |
| outfield_stamina_end_permille | 977.2 | 989 | **983.1** |
| pct_outfield_behind_ball_at_3s | 55.75 | 64.44 | **60.09** |
| pct_outfield_behind_ball_at_6s | 66.57 | 60.23 | **63.40** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 11.40 | 17.28 | **14.34** |
| time_to_shape_s | 1.18 | 0.78 | **0.98** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 24.07 | 36.64 | **30.36** |
| time_to_shape_static_s | 1.11 | 0.65 | **0.88** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.91 | 20.73 | **21.82** |
| cluster_pct | 3.20 | 2.66 | **2.93** |
| depth_m | 20.26 | 18.68 | **19.47** |
| forward_options_mean | 0.26 | 0.19 | **0.22** |
| nearest_option_dist_m | 12.98 | 12.41 | **12.70** |
| open_options_mean | 1.24 | 1.14 | **1.19** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 69.45 | 66.36 | **67.91** |
| passes_completed_tracked | 162.7 | 115 | **138.8** |
| release_pass_completed_pct | 57.73 | 75.79 | **66.76** |
| releases_per_10min | 35.97 | 5.66 | **20.82** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 3.66 | 4.00 | **3.83** |
| ticks_with_le1_option_pct | 57.16 | 62.95 | **60.05** |
| width_m | 17.00 | 15.30 | **16.15** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.21 | 13.25 | **13.23** |
| accel_gt10_pct | 51.03 | 50.80 | **50.91** |
| accel_mean_mps2 | 13.16 | 13.16 | **13.16** |
| class_time_pct.0 | 13.05 | 12.05 | **12.55** |
| class_time_pct.1 | 8.88 | 8.16 | **8.52** |
| class_time_pct.2 | 60.61 | 59.21 | **59.91** |
| class_time_pct.3 | 17.45 | 20.58 | **19.02** |
| dspeed_max_mps_per_tick | 6.71 | 6.09 | **6.40** |
| heading_change_p95_deg_per_tick_gt3mps | 4.63 | 4.60 | **4.61** |
| heading_change_pct.0_10 | 98.03 | 98.12 | **98.07** |
| heading_change_pct.10_45 | 1.96 | 1.87 | **1.92** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 14.00 | 11.47 | **12.73** |
| lateral_accel_mean_mps2 | 9.00 | 8.60 | **8.80** |
| reversals_per_player_min | 0.02 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 108.0 | 85.09 | **96.55** |
| side_flips_by_class.0_share_pct | 42.05 | 35.74 | **38.90** |
| side_flips_by_class.1_per_player_min | 33.65 | 31.63 | **32.64** |
| side_flips_by_class.1_share_pct | 8.87 | 8.95 | **8.91** |
| side_flips_by_class.2_per_player_min | 21.86 | 20.97 | **21.41** |
| side_flips_by_class.2_share_pct | 39.50 | 43.34 | **41.42** |
| side_flips_by_class.3_per_player_min | 18.45 | 16.76 | **17.61** |
| side_flips_by_class.3_share_pct | 9.58 | 11.97 | **10.77** |
| side_flips_cause.desired_per_player_min | 15.07 | 11.61 | **13.34** |
| side_flips_cause.filter_per_player_min | 14.82 | 13.96 | **14.39** |
| side_flips_cause.limiter_per_player_min | 1.46 | 1.58 | **1.52** |
| side_flips_cause.sampler_per_player_min | 2.18 | 1.54 | **1.86** |
| side_flips_per_player_min | 33.53 | 28.69 | **31.11** |
| side_flips_schmitt_per_player_min | 44.27 | 43.21 | **43.74** |
| side_flips_speed_ge3_per_player_min | 42.56 | 35.59 | **39.08** |
| side_flips_speed_lt3_per_player_min | 13.47 | 13.25 | **13.36** |
| speed_oscillation_pct | 4.88 | 5.09 | **4.98** |
| turn_rate_mean_deg_per_s | 111.6 | 108.8 | **110.2** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.15 | 0.15 | **0.15** |
| any.depth_mean_m | 0.11 | 0.11 | **0.11** |
| any.events_per_min | 0.17 | 0.17 | **0.17** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.10 | 0.10 | **0.10** |
| any.ticks_per_min | 0.17 | 0.17 | **0.17** |
| correction_vel_corrected_p50_mps | 0.36 | 0.38 | **0.37** |
| correction_vel_corrected_p99_mps | 12.65 | 12.86 | **12.76** |
| correction_vel_corrected_pct | 0.10 | 0.10 | **0.10** |
| correction_vel_max_mps | 13.97 | 14.30 | **14.14** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.06 | 0.06 | **0.06** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.03 | 0.03 | **0.03** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.03 | 0.03 | **0.03** |
| teammate.depth_max_m | 0.07 | 0.08 | **0.08** |
| teammate.depth_mean_m | 0.07 | 0.08 | **0.08** |
| teammate.events_per_min | 0.03 | 0.10 | **0.07** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.03 | 0.07 | **0.05** |
| teammate.ticks_per_min | 0.03 | 0.10 | **0.07** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 14.79 | 14.79 | **14.79** |
| depth.mean_cm | 11.29 | 11.29 | **11.29** |
| depth.onset_closing_speed_mean_mps | 6.12 | 6.12 | **6.12** |
| depth.onset_closing_speed_shallow_mean_mps | 6.12 | 6.12 | **6.12** |
| depth.restart_onset_episodes_per_10min | 1 | 1 | **1** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1 | 1 | **1** |
| depth.ticks_gt5cm_per_10min | 1 | 1 | **1** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 38.17 | 34.32 | **36.24** |
| dual_chaser_pct_of_loose | 18.54 | 18.23 | **18.39** |
| dual_chaser_ticks_per_min | 371.0 | 365.0 | **368.0** |
| engagers3_pct_of_carrier_ticks | 0.33 | 0 | **0.16** |
| engagers3_ticks_per_min | 2.57 | 0 | **1.28** |
| mark_steal_per_defender_min | 0.08 | 0.03 | **0.05** |
| max_simultaneous_chasers | 4.33 | 3.33 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 3.67 | 3.67 | **3.67** |
| headers_clear | 0.67 | 1 | **0.83** |
| headers_pass | 0.67 | 1.67 | **1.17** |
| headers_shot | 2.33 | 1 | **1.67** |
| jumps_gk | 5.67 | 4.67 | **5.17** |
| jumps_outfield | 12.33 | 11 | **11.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.35 | 16.02 | 31-46 |
| width_m | 16.38 | 16.65 | 35-48 |
| stretch_m | 9.45 | 8.49 | 7-16 |
| nearest_mate_mean_m | 10.54 | 9.91 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.96 | 4.08 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 amateur vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `7729bc02932c8a40` | |
| 2 | `ec9226b5b33cf16d` | |
| 3 | `e522001cad27c6f8` | |

Match meta (mean over seeds): goals_total = 9.33, open_play_minutes = 10.00, open_play_pct_of_ticks = 90.16, shots_total = 30.67, ticks_simulated = 39940.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 2.33 | **1.50** |
| goals | 1.33 | 8 | **4.67** |
| offsides | 0 | 1 | **0.50** |
| passes_completed_pct | 90.19 | 86.30 | **88.24** |
| possession_pct | 45.91 | 54.09 | **50** |
| shots | 11.67 | 19 | **15.33** |
| shots_on_target | 4 | 11 | **7.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 11.67 | 19 | **15.33** |
| goals_per_shot | 0.12 | 0.43 | **0.27** |
| mean_distance_m | 12.39 | 8.97 | **10.68** |
| outside_box_pct | 56.82 | 6.84 | **31.83** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 11.67 | 19.00 | **15.33** |
| sot_pct | 34.34 | 57.82 | **46.08** |
| xg | 2.16 | 4.73 | **3.44** |
| xg_per_10min | 2.16 | 4.73 | **3.44** |
| xg_per_shot | 0.19 | 0.25 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 133.0 | 232.0 | **182.5** |
| clearances_per_10min | 1.00 | 1 | **1.00** |
| completion.ground_pct | 85.40 | 92.28 | **88.84** |
| completion.lofted_pct | 38.89 | 57.50 | **48.19** |
| completion.switch_pct | 100 | 80.56 | **90.28** |
| completion.through_pct | 86.75 | 81.15 | **83.95** |
| completion_pct | 84.66 | 87.66 | **86.16** |
| forward_share_pct | 59.10 | 45.81 | **52.46** |
| ground_share_pct | 77.30 | 66.70 | **72.00** |
| intercepted_pct | 14.51 | 8.62 | **11.57** |
| lofted_share_pct | 1.76 | 4.06 | **2.91** |
| mean_length_m | 12.20 | 11.89 | **12.04** |
| restart_passes_per_10min | 20.67 | 10.67 | **15.67** |
| switch_share_pct | 0.48 | 1.32 | **0.90** |
| through_share_pct | 20.94 | 29.24 | **25.09** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 18.67 | 12.33 | **15.50** |
| interceptions_per_10min | 20.00 | 19.33 | **19.67** |
| tackle_attempts_per_10min | 9.00 | 41.66 | **25.33** |
| tackle_success_pct | 96.30 | 66.47 | **81.38** |
| tackles_won_per_10min | 8.67 | 28.00 | **18.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.28 | 0.38 | **0.33** |
| closing_down_median_s | 0.02 | 0.14 | **0.08** |
| closing_down_unpressed_pct | 56.42 | 44.18 | **50.30** |
| pressure_share_pct | 29.73 | 34.47 | **32.10** |
| receptions_per_10min | 254.0 | 164.0 | **209.0** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 19.68 | **9.84** |
| goals_within_10s_per_10min | 0 | 3.33 | **1.67** |
| high_turnovers_won_per_10min | 6.33 | 17.33 | **11.83** |
| shot_pct_of_high_turnovers | 40.74 | 46.06 | **43.40** |
| shots_within_10s_per_10min | 2.33 | 8.00 | **5.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 2.33 | 0.33 | **1.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 2.33 | **1.50** |
| fouls.challenge_per_10min | 0.33 | 2.00 | **1.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.33 | **0.17** |
| fouls.impeding_per_10min | 0.33 | 0 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 2.33 | **1.50** |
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
| carrier_episodes_per_10min | 26.33 | 19.00 | **22.66** |
| controlled_player_episodes_per_10min | 81.33 | 79.33 | **80.33** |
| episodes_per_10min | 125.0 | 125.0 | **125.0** |
| initiated_per_10min | 50.00 | 74.99 | **62.49** |
| off_ball_episodes_per_10min | 79.66 | 79.66 | **79.66** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 39.81 | 17.78 | **28.80** |
| catches | 2.67 | 0.67 | **1.67** |
| claims_non_save | 0.33 | 1 | **0.67** |
| dive.count | 12 | 4 | **8** |
| dive.down_max_ticks | 51 | 27.67 | **39.33** |
| dive.down_mean_ticks | 27.40 | 18.42 | **22.91** |
| dive.duration_max_ticks | 76 | 40 | **58** |
| dive.duration_mean_ticks | 40.82 | 25.93 | **33.37** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 22.94 | 17.78 | **20.36** |
| dive.live_ball_down.airborne_ticks_per_10min | 108.3 | 48.00 | **78.16** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 122.7 | 54.66 | **88.66** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 18.67 | 10.33 | **14.50** |
| dive.live_ball_down_ticks | 141.3 | 65 | **103.2** |
| dive.live_ball_down_ticks_per_10min | 141.3 | 64.99 | **103.2** |
| dive.per_10min | 12.00 | 4.00 | **8.00** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 78.21 | 48.71 | **63.46** |
| excursion_mean_s | 0.23 | 0.39 | **0.31** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 3 | 1.67 | **2.33** |
| goals_conceded | 8 | 1.33 | **4.67** |
| goals_conceded_gk_gt3m_off_line | 4.67 | 0.33 | **2.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.75 | 1.06 | **1.41** |
| hands.hold_mean_s | 1.48 | 1.32 | **1.40** |
| hands.holds | 2.67 | 1 | **1.83** |
| line_dist_at_conceded_shot_mean_m | 3.42 | 1.69 | **2.56** |
| line_dist_max_m | 5.79 | 5.97 | **5.88** |
| line_dist_mean_m | 3.05 | 3.13 | **3.09** |
| parries | 2.33 | 2.33 | **2.33** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.12 | 0.07 | **0.10** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 1 | 0.33 | **0.67** |
| rush_count | 1.67 | 1.33 | **1.50** |
| rush_per_10min | 1.67 | 1.33 | **1.50** |
| saves | 6.33 | 3.67 | **5** |
| tips_over | 1.33 | 0.67 | **1** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.41 | 9.58 | **9.50** |
| attacking.anchor_dist_m.forward | 12.93 | 11.60 | **12.27** |
| attacking.anchor_dist_m.goalkeeper | 1.15 | 1.08 | **1.11** |
| attacking.anchor_dist_m.midfielder | 14.19 | 14.76 | **14.48** |
| attacking.anchor_dist_shape_m.defender | 6.03 | 5.30 | **5.66** |
| attacking.anchor_dist_shape_m.forward | 9.60 | 9.19 | **9.39** |
| attacking.anchor_dist_shape_m.midfielder | 9.07 | 8.13 | **8.60** |
| attacking.bbox_area_m2 | 307.8 | 372.6 | **340.2** |
| attacking.bbox_depth_m | 18.91 | 20.58 | **19.75** |
| attacking.bbox_width_m | 16.04 | 17.96 | **17.00** |
| attacking.length_m | 18.91 | 20.58 | **19.75** |
| attacking.nearest_mate_mean_m | 10.24 | 11.30 | **10.77** |
| attacking.nearest_mate_p10_m | 4.21 | 4.13 | **4.17** |
| attacking.pct_of_open_play | 46.13 | 53.87 | **50** |
| attacking.stretch_m | 9.16 | 10.10 | **9.63** |
| attacking.width_m | 16.04 | 17.96 | **17.00** |
| defending.anchor_dist_m.defender | 8.28 | 8.35 | **8.31** |
| defending.anchor_dist_m.forward | 16.04 | 14.40 | **15.22** |
| defending.anchor_dist_m.goalkeeper | 1.37 | 1.30 | **1.33** |
| defending.anchor_dist_m.midfielder | 13.40 | 11.69 | **12.54** |
| defending.anchor_dist_shape_m.defender | 8.13 | 7.90 | **8.02** |
| defending.anchor_dist_shape_m.forward | 8.95 | 9.29 | **9.12** |
| defending.anchor_dist_shape_m.midfielder | 6.97 | 6.34 | **6.66** |
| defending.bbox_area_m2 | 244.7 | 315.7 | **280.2** |
| defending.bbox_depth_m | 14.48 | 16.93 | **15.70** |
| defending.bbox_width_m | 16.53 | 17.64 | **17.09** |
| defending.length_m | 14.48 | 16.93 | **15.70** |
| defending.line_x_std_m | 3.62 | 5.11 | **4.36** |
| defending.line_x_variance_m2 | 19.68 | 38.32 | **29.00** |
| defending.nearest_mate_mean_m | 9.54 | 10.36 | **9.95** |
| defending.nearest_mate_p10_m | 4.99 | 3.62 | **4.30** |
| defending.pct_of_open_play | 53.87 | 46.13 | **50** |
| defending.pct_outfield_behind_ball | 63.76 | 68.38 | **66.07** |
| defending.stretch_m | 7.94 | 8.98 | **8.46** |
| defending.swarm2_pct | 0.47 | 4.87 | **2.67** |
| defending.swarm3_pct | 0 | 0.26 | **0.13** |
| defending.width_m | 16.53 | 17.64 | **17.09** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 40.66 | 25.33 | **33.00** |
| counterpress_pct | 31.41 | 61.74 | **46.58** |
| forward_recovery_speed_mps_0_5s | 5.80 | 6.56 | **6.18** |
| forward_sprint_share_0_5s | 45.78 | 60.14 | **52.96** |
| forward_sprint_share_0_5s_7mps | 35.68 | 49.19 | **42.43** |
| forwards_staying_high_mean | 0.95 | 0.78 | **0.86** |
| in_shape_at_turnover_pct | 36.86 | 59.97 | **48.42** |
| mid_recovery_speed_mps_0_5s | 6.08 | 6.59 | **6.34** |
| mid_sprint_share_0_5s | 51.60 | 60.09 | **55.84** |
| mid_sprint_share_0_5s_7mps | 42.37 | 52.38 | **47.37** |
| outfield_stamina_end_permille | 998.1 | 983.8 | **990.9** |
| pct_outfield_behind_ball_at_3s | 61.39 | 66.54 | **63.96** |
| pct_outfield_behind_ball_at_6s | 64.58 | 67.05 | **65.82** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 13.19 | 13.03 | **13.11** |
| time_to_shape_s | 0.99 | 0.68 | **0.84** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 32.07 | 28.87 | **30.47** |
| time_to_shape_static_s | 1.15 | 0.77 | **0.96** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.92 | 23.98 | **21.95** |
| cluster_pct | 3.19 | 2.90 | **3.05** |
| depth_m | 19.21 | 20.08 | **19.65** |
| forward_options_mean | 0.23 | 0.18 | **0.20** |
| nearest_option_dist_m | 12.38 | 12.92 | **12.65** |
| open_options_mean | 1.20 | 1.32 | **1.26** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 61.80 | 71.70 | **66.75** |
| passes_completed_tracked | 111 | 200.3 | **155.7** |
| release_pass_completed_pct | 66.84 | 66.76 | **66.80** |
| releases_per_10min | 8.00 | 36.33 | **22.16** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 4.00 | 6.00 | **5.00** |
| ticks_with_le1_option_pct | 59.29 | 51.94 | **55.62** |
| width_m | 16.12 | 18.19 | **17.15** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.63 | 13.53 | **13.58** |
| accel_gt10_pct | 52.96 | 51.78 | **52.37** |
| accel_mean_mps2 | 13.51 | 13.47 | **13.49** |
| class_time_pct.0 | 11.53 | 13.08 | **12.31** |
| class_time_pct.1 | 8.95 | 8.50 | **8.73** |
| class_time_pct.2 | 58.67 | 58.52 | **58.60** |
| class_time_pct.3 | 20.85 | 19.89 | **20.37** |
| dspeed_max_mps_per_tick | 6.15 | 7.14 | **6.65** |
| heading_change_p95_deg_per_tick_gt3mps | 4.75 | 4.75 | **4.75** |
| heading_change_pct.0_10 | 97.83 | 97.91 | **97.87** |
| heading_change_pct.10_45 | 2.16 | 2.08 | **2.12** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 12.94 | 14.03 | **13.48** |
| lateral_accel_mean_mps2 | 8.94 | 9.33 | **9.13** |
| reversals_per_player_min | 0.01 | 0.03 | **0.02** |
| side_flips_by_class.0_per_player_min | 87.65 | 116.7 | **102.2** |
| side_flips_by_class.0_share_pct | 33.02 | 43.96 | **38.49** |
| side_flips_by_class.1_per_player_min | 31.55 | 32.91 | **32.23** |
| side_flips_by_class.1_share_pct | 9.28 | 8.08 | **8.68** |
| side_flips_by_class.2_per_player_min | 23.39 | 22.41 | **22.90** |
| side_flips_by_class.2_share_pct | 44.83 | 37.80 | **41.32** |
| side_flips_by_class.3_per_player_min | 18.81 | 17.72 | **18.26** |
| side_flips_by_class.3_share_pct | 12.87 | 10.15 | **11.51** |
| side_flips_cause.desired_per_player_min | 11.64 | 16.17 | **13.90** |
| side_flips_cause.filter_per_player_min | 15.91 | 14.73 | **15.32** |
| side_flips_cause.limiter_per_player_min | 1.31 | 1.61 | **1.46** |
| side_flips_cause.sampler_per_player_min | 1.73 | 2.18 | **1.95** |
| side_flips_per_player_min | 30.58 | 34.70 | **32.64** |
| side_flips_schmitt_per_player_min | 44.95 | 44.00 | **44.48** |
| side_flips_speed_ge3_per_player_min | 37.53 | 45.56 | **41.54** |
| side_flips_speed_lt3_per_player_min | 15.34 | 12.17 | **13.75** |
| speed_oscillation_pct | 5.04 | 4.93 | **4.99** |
| turn_rate_mean_deg_per_s | 117.1 | 115.5 | **116.3** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.07 | 0.07 | **0.07** |
| any.events_per_min | 0.07 | 0.07 | **0.07** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.07 | 0.07 | **0.07** |
| any.ticks_per_min | 0.07 | 0.07 | **0.07** |
| correction_vel_corrected_p50_mps | 0.36 | 0.37 | **0.36** |
| correction_vel_corrected_p99_mps | 13.02 | 11.96 | **12.49** |
| correction_vel_corrected_pct | 0.10 | 0.10 | **0.10** |
| correction_vel_max_mps | 14.51 | 13.54 | **14.03** |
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
| depth.max_cm | 7.33 | 7.33 | **7.33** |
| depth.mean_cm | 22.00 | 22.00 | **22.00** |
| depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.67 | 0.67 | **0.67** |
| depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 34.31 | 34.36 | **34.33** |
| dual_chaser_pct_of_loose | 18.17 | 18.63 | **18.40** |
| dual_chaser_ticks_per_min | 361.1 | 370.2 | **365.6** |
| engagers3_pct_of_carrier_ticks | 0 | 0.98 | **0.49** |
| engagers3_ticks_per_min | 0 | 7.23 | **3.62** |
| mark_steal_per_defender_min | 0.17 | 0.04 | **0.11** |
| max_simultaneous_chasers | 3.67 | 4 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4 | 4.67 | **4.33** |
| headers_clear | 0.67 | 0 | **0.33** |
| headers_pass | 2.33 | 1.33 | **1.83** |
| headers_shot | 1 | 3.33 | **2.17** |
| jumps_gk | 9.33 | 4 | **6.67** |
| jumps_outfield | 11 | 11.67 | **11.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.75 | 15.70 | 31-46 |
| width_m | 17.00 | 17.09 | 35-48 |
| stretch_m | 9.63 | 8.46 | 7-16 |
| nearest_mate_mean_m | 10.77 | 9.95 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.17 | 4.30 | none published (in-possession mean near 9-10 m, estimate) |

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

