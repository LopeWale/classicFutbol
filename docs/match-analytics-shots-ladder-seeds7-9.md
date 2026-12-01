# Match analytics

Preset: `ladder`

## Difficulty ladder: CPU vs CPU at different levels, higher level's point of view

Both orientations (higher level at home and away) are pooled, so home advantage cancels.

| format | higher vs lower | matches | W-D-L (higher) | goal diff mean (SD) | GD higher at home / away | shot share % | xG share % |
|---|---|---:|---|---:|---|---:|---:|
| 11v11 | semi_pro vs amateur | 6 | 4-1-1 | +0.83 (1.60) | +0.00 / +1.67 | 55.31 | 62.79 |
| 11v11 | professional vs semi_pro | 6 | 1-3-2 | +0.00 (1.10) | -0.33 / +0.33 | 45.05 | 43.83 |
| 11v11 | world_class vs professional | 6 | 3-1-2 | +0.67 (1.86) | +1.33 / +0.00 | 74.84 | 64.06 |
| 11v11 | legendary vs world_class | 6 | 3-3-0 | +0.67 (0.82) | +0.33 / +1.00 | 61.54 | 74.06 |
| 11v11 | legendary vs amateur | 6 | 5-0-1 | +2.33 (2.66) | +4.00 / +0.67 | 69.46 | 69.06 |
| 5v5 | semi_pro vs amateur | 6 | 3-1-2 | +1.33 (2.80) | +0.00 / +2.67 | 52.90 | 58.65 |
| 5v5 | professional vs semi_pro | 6 | 3-1-2 | +0.00 (1.67) | -1.00 / +1.00 | 47.15 | 47.73 |
| 5v5 | world_class vs professional | 6 | 5-0-1 | +3.00 (2.83) | +2.67 / +3.33 | 67.12 | 66.41 |
| 5v5 | legendary vs world_class | 6 | 3-0-3 | -0.17 (2.32) | -1.00 / +0.67 | 58.24 | 54.69 |
| 5v5 | legendary vs amateur | 6 | 6-0-0 | +5.17 (2.56) | +3.33 / +7.00 | 68.06 | 71.70 |

Per seed (higher level first; H = higher level at home):

| format | pairing | seed | higher at | score (higher-lower) | shots | xG | shot share % | xG share % |
|---|---|---:|---|---|---|---|---:|---:|
| 11v11 | semi_pro vs amateur | 7 | H | 1-1 | 8-4 | 1.89-0.82 | 66.67 | 69.78 |
| 11v11 | semi_pro vs amateur | 8 | H | 3-1 | 7-8 | 1.94-1.83 | 46.67 | 51.45 |
| 11v11 | semi_pro vs amateur | 9 | H | 1-3 | 5-11 | 1.28-2.73 | 31.25 | 31.87 |
| 11v11 | semi_pro vs amateur | 7 | A | 1-0 | 9-4 | 2.01-0.45 | 69.23 | 81.77 |
| 11v11 | semi_pro vs amateur | 8 | A | 4-2 | 10-6 | 3.89-1.38 | 62.50 | 73.84 |
| 11v11 | semi_pro vs amateur | 9 | A | 3-1 | 5-4 | 1.87-0.88 | 55.56 | 68.01 |
| 11v11 | professional vs semi_pro | 7 | H | 2-3 | 8-9 | 3.28-3.00 | 47.06 | 52.20 |
| 11v11 | professional vs semi_pro | 8 | H | 1-1 | 4-5 | 1.09-1.51 | 44.44 | 42.08 |
| 11v11 | professional vs semi_pro | 9 | H | 1-1 | 3-5 | 0.86-1.69 | 37.50 | 33.91 |
| 11v11 | professional vs semi_pro | 7 | A | 2-0 | 2-5 | 0.75-0.56 | 28.57 | 57.44 |
| 11v11 | professional vs semi_pro | 8 | A | 0-1 | 5-4 | 0.75-2.00 | 55.56 | 27.27 |
| 11v11 | professional vs semi_pro | 9 | A | 1-1 | 4-3 | 0.91-0.91 | 57.14 | 50.09 |
| 11v11 | world_class vs professional | 7 | H | 1-0 | 5-0 | 1.07-0.00 | 100 | 100 |
| 11v11 | world_class vs professional | 8 | H | 4-0 | 8-2 | 2.72-0.09 | 80 | 96.69 |
| 11v11 | world_class vs professional | 9 | H | 1-2 | 3-7 | 0.85-1.52 | 30 | 35.79 |
| 11v11 | world_class vs professional | 7 | A | 0-1 | 7-3 | 0.77-2.15 | 70 | 26.27 |
| 11v11 | world_class vs professional | 8 | A | 2-1 | 5-1 | 0.86-0.34 | 83.33 | 71.49 |
| 11v11 | world_class vs professional | 9 | A | 0-0 | 6-1 | 0.94-0.80 | 85.71 | 54.14 |
| 11v11 | legendary vs world_class | 7 | H | 0-0 | 1-0 | 0.49-0.00 | 100 | 100.0 |
| 11v11 | legendary vs world_class | 8 | H | 0-0 | 4-4 | 1.41-0.31 | 50 | 81.80 |
| 11v11 | legendary vs world_class | 9 | H | 2-1 | 5-6 | 1.37-0.69 | 45.45 | 66.68 |
| 11v11 | legendary vs world_class | 7 | A | 2-0 | 4-3 | 0.96-0.48 | 57.14 | 66.49 |
| 11v11 | legendary vs world_class | 8 | A | 0-0 | 1-1 | 0.17-0.12 | 50 | 58.85 |
| 11v11 | legendary vs world_class | 9 | A | 1-0 | 2-1 | 0.70-0.29 | 66.67 | 70.54 |
| 11v11 | legendary vs amateur | 7 | H | 7-0 | 13-3 | 3.56-0.24 | 81.25 | 93.70 |
| 11v11 | legendary vs amateur | 8 | H | 3-0 | 4-8 | 1.25-1.01 | 33.33 | 55.22 |
| 11v11 | legendary vs amateur | 9 | H | 3-1 | 10-5 | 2.81-0.64 | 66.67 | 81.46 |
| 11v11 | legendary vs amateur | 7 | A | 3-1 | 8-2 | 1.15-0.72 | 80 | 61.62 |
| 11v11 | legendary vs amateur | 8 | A | 2-1 | 11-3 | 1.32-1.04 | 78.57 | 55.75 |
| 11v11 | legendary vs amateur | 9 | A | 0-1 | 10-3 | 1.69-0.84 | 76.92 | 66.62 |
| 5v5 | semi_pro vs amateur | 7 | H | 2-2 | 6-18 | 1.58-3.71 | 25 | 29.82 |
| 5v5 | semi_pro vs amateur | 8 | H | 4-2 | 15-12 | 5.18-2.14 | 55.56 | 70.74 |
| 5v5 | semi_pro vs amateur | 9 | H | 1-3 | 15-17 | 3.18-3.56 | 46.88 | 47.16 |
| 5v5 | semi_pro vs amateur | 7 | A | 5-0 | 21-6 | 4.84-1.03 | 77.78 | 82.50 |
| 5v5 | semi_pro vs amateur | 8 | A | 6-2 | 12-17 | 2.54-3.39 | 41.38 | 42.84 |
| 5v5 | semi_pro vs amateur | 9 | A | 0-1 | 17-7 | 3.27-0.88 | 70.83 | 78.85 |
| 5v5 | professional vs semi_pro | 7 | H | 2-4 | 15-15 | 3.64-3.17 | 50 | 53.43 |
| 5v5 | professional vs semi_pro | 8 | H | 2-1 | 10-13 | 2.56-2.22 | 43.48 | 53.63 |
| 5v5 | professional vs semi_pro | 9 | H | 1-3 | 9-14 | 1.79-3.67 | 39.13 | 32.80 |
| 5v5 | professional vs semi_pro | 7 | A | 2-0 | 13-15 | 3.31-3.55 | 46.43 | 48.25 |
| 5v5 | professional vs semi_pro | 8 | A | 2-2 | 9-10 | 2.63-2.19 | 47.37 | 54.54 |
| 5v5 | professional vs semi_pro | 9 | A | 5-4 | 13-10 | 2.40-3.09 | 56.52 | 43.73 |
| 5v5 | world_class vs professional | 7 | H | 6-0 | 17-4 | 3.86-0.65 | 80.95 | 85.52 |
| 5v5 | world_class vs professional | 8 | H | 0-2 | 9-10 | 1.84-2.38 | 47.37 | 43.64 |
| 5v5 | world_class vs professional | 9 | H | 6-2 | 13-9 | 3.33-2.06 | 59.09 | 61.78 |
| 5v5 | world_class vs professional | 7 | A | 5-0 | 14-10 | 3.10-1.70 | 58.33 | 64.53 |
| 5v5 | world_class vs professional | 8 | A | 4-2 | 11-5 | 2.42-2.35 | 68.75 | 50.73 |
| 5v5 | world_class vs professional | 9 | A | 3-0 | 15-2 | 3.59-0.30 | 88.24 | 92.24 |
| 5v5 | legendary vs world_class | 7 | H | 0-1 | 4-1 | 0.54-0.24 | 80 | 68.99 |
| 5v5 | legendary vs world_class | 8 | H | 2-0 | 11-9 | 2.64-1.37 | 55 | 65.85 |
| 5v5 | legendary vs world_class | 9 | H | 1-5 | 9-11 | 1.74-2.58 | 45 | 40.19 |
| 5v5 | legendary vs world_class | 7 | A | 2-3 | 7-7 | 0.96-2.16 | 50 | 30.83 |
| 5v5 | legendary vs world_class | 8 | A | 2-1 | 8-10 | 1.63-2.43 | 44.44 | 40.15 |
| 5v5 | legendary vs world_class | 9 | A | 2-0 | 12-4 | 2.22-0.48 | 75 | 82.11 |
| 5v5 | legendary vs amateur | 7 | H | 4-1 | 16-9 | 2.93-1.73 | 64 | 62.94 |
| 5v5 | legendary vs amateur | 8 | H | 5-0 | 22-4 | 5.45-0.48 | 84.62 | 91.91 |
| 5v5 | legendary vs amateur | 9 | H | 3-1 | 16-12 | 3.77-1.91 | 57.14 | 66.41 |
| 5v5 | legendary vs amateur | 7 | A | 7-2 | 14-8 | 3.75-2.86 | 63.64 | 56.74 |
| 5v5 | legendary vs amateur | 8 | A | 9-0 | 20-6 | 4.05-0.95 | 76.92 | 81.04 |
| 5v5 | legendary vs amateur | 9 | A | 7-0 | 18-11 | 3.74-1.52 | 62.07 | 71.18 |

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
| 5v5_semi_pro_vs_amateur_10min_3x7 | 12 / 15.67 **high** | 52.22 **high** / 47.17 | 1.33 / 1 | 0 **low** / 0 **low** | 0 / 0 | 85.77 / 86.03 |
| 5v5_amateur_vs_semi_pro_10min_3x7 | 10 / 16.67 **high** | 30.77 **low** / 55.02 **high** | 0.67 / 0.67 | 0 **low** / 0 **low** | 0 / 0 | 85.26 / 86.03 |
| 5v5_professional_vs_semi_pro_10min_3x7 | 11.33 / 14 **high** | 30 **low** / 45.18 | 0.67 / 1.67 | 0.33 / 0 **low** | 0 / 0 | 84.04 / 86.57 |
| 5v5_semi_pro_vs_professional_10min_3x7 | 11.67 / 11.67 | 48.89 / 40.74 | 1 / 1 | 0.33 / 0.67 **high** | 0 / 0 | 86.48 / 86.68 |
| 5v5_world_class_vs_professional_10min_3x7 | 13 **high** / 7.67 **low** | 64.30 **high** / 79.26 **high** | 0.67 / 0.67 | 0 **low** / 0 **low** | 0 / 0 | 84.33 / 84.44 |
| 5v5_professional_vs_world_class_10min_3x7 | 5.67 **low** / 13.33 **high** | 50 / 57.71 **high** | 0.67 / 2 | 0 **low** / 0 **low** | 0 / 0 | 86.71 / 86.90 |
| 5v5_legendary_vs_world_class_10min_3x7 | 8 / 7 **low** | 50.34 **high** / 75.42 **high** | 1 / 1.33 | 0 **low** / 0.33 | 0 / 0 | 86.33 / 88.81 |
| 5v5_world_class_vs_legendary_10min_3x7 | 7 **low** / 9 | 53.57 **high** / 51.19 **high** | 0.67 / 2 | 0 **low** / 0.33 | 0 / 0 | 89.06 / 86.98 |
| 5v5_legendary_vs_amateur_10min_3x7 | 18 **high** / 8.33 | 56.25 **high** / 50 | 1.33 / 0.33 | 0.33 / 0 **low** | 0 / 0 | 86.96 / 85.71 |
| 5v5_amateur_vs_legendary_10min_3x7 | 8.33 / 17.33 **high** | 46.59 / 52.38 **high** | 0.33 / 3 **high** | 0 **low** / 0 **low** | 0 / 0 | 84.72 / 85.35 |
| 11v11_semi_pro_vs_amateur_10min_3x7 | 6.67 / 7.67 **high** | 56.31 **high** / 25.76 **low** | 0 **low** / 0.33 | 0 **low** / 0.33 | 0 / 0 | 75.84 **low** / 81.19 |
| 11v11_amateur_vs_semi_pro_10min_3x7 | 4.67 / 8 **high** | 50 / 50.37 | 0.33 / 0.67 | 0 **low** / 0.67 **high** | 0 / 0 | 79.50 / 77.87 **low** |
| 11v11_professional_vs_semi_pro_10min_3x7 | 5 / 6.33 | 44.44 **low** / 34.81 **low** | 0.67 / 2.33 **high** | 0 **low** / 0.67 **high** | 0 / 0 | 75.35 **low** / 76.00 **low** |
| 11v11_semi_pro_vs_professional_10min_3x7 | 4 / 3.67 **low** | 43.89 **low** / 63.33 **high** | 1.33 / 2 | 0.33 / 0.67 **high** | 0 / 0 | 75.08 **low** / 74.11 **low** |
| 11v11_world_class_vs_professional_10min_3x7 | 5.33 / 3 **low** | 47.78 / 60.71 **high** | 1.33 / 0 **low** | 0.33 / 0 **low** | 0 / 0 | 75.26 **low** / 77.88 **low** |
| 11v11_professional_vs_world_class_10min_3x7 | 1.67 **low** / 6 | 77.78 **high** / 45.40 | 0.67 / 3 **high** | 0 **low** / 1 **high** | 0 / 0.33 **high** | 75.92 **low** / 75.09 **low** |
| 11v11_legendary_vs_world_class_10min_3x7 | 3.33 **low** / 3.33 **low** | 61.67 **high** / 66.67 **high** | 2 / 1.33 | 0.33 / 0.33 | 0 / 0 | 74.15 **low** / 77.51 **low** |
| 11v11_world_class_vs_legendary_10min_3x7 | 1.67 **low** / 2.33 **low** | 77.78 **high** / 83.33 **high** | 1.67 / 1.67 | 0.33 / 0.67 **high** | 0 / 0 | 75.41 **low** / 77.23 **low** |
| 11v11_legendary_vs_amateur_10min_3x7 | 9 **high** / 5.33 | 63.85 **high** / 28.33 **low** | 2 / 1.33 | 0 **low** / 0 **low** | 0 / 0 | 77.35 **low** / 79.24 |
| 11v11_amateur_vs_legendary_10min_3x7 | 2.67 **low** / 9.67 **high** | 66.67 **high** / 51.21 | 0.67 / 1 | 0 **low** / 0 **low** | 0 / 0 | 76.63 **low** / 75.72 **low** |

## 5v5 semi_pro vs amateur (10 min x 3 seeds from 7)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 7 --minutes 10 --home-difficulty semi_pro --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 7 | `9309435f465f1747` | |
| 8 | `09f30d483287f997` | |
| 9 | `bc5b8832b7238825` | |

Match meta (mean over seeds): goals_total = 4.67, open_play_minutes = 10.00, open_play_pct_of_ticks = 94.04, shots_total = 27.67, ticks_simulated = 38301.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 1 | **1.17** |
| goals | 2.33 | 2.33 | **2.33** |
| offsides | 0.67 | 0.67 | **0.67** |
| passes_completed_pct | 86.87 | 88.51 | **87.69** |
| possession_pct | 55.54 | 44.46 | **50** |
| shots | 12 | 15.67 | **13.83** |
| shots_on_target | 6.33 | 7.67 | **7** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 12 | 15.67 | **13.83** |
| goals_per_shot | 0.22 | 0.15 | **0.19** |
| mean_distance_m | 9.70 | 11.43 | **10.56** |
| outside_box_pct | 33.33 | 50.76 | **42.05** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 12.00 | 15.66 | **13.83** |
| sot_pct | 52.22 | 47.17 | **49.69** |
| xg | 3.31 | 3.14 | **3.23** |
| xg_per_10min | 3.31 | 3.14 | **3.23** |
| xg_per_shot | 0.27 | 0.20 | **0.24** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 199.2 | 141.3 | **170.3** |
| clearances_per_10min | 2.00 | 1.67 | **1.83** |
| completion.ground_pct | 90.94 | 88.21 | **89.58** |
| completion.lofted_pct | 30.56 | 33.33 | **31.94** |
| completion.switch_pct | 44.44 | 50 | **47.22** |
| completion.through_pct | 80.32 | 82.33 | **81.33** |
| completion_pct | 85.77 | 86.03 | **85.90** |
| forward_share_pct | 48.48 | 52.70 | **50.59** |
| ground_share_pct | 67.66 | 78.88 | **73.27** |
| intercepted_pct | 11.10 | 13.47 | **12.28** |
| lofted_share_pct | 3.37 | 1.89 | **2.63** |
| mean_length_m | 12.12 | 11.72 | **11.92** |
| restart_passes_per_10min | 13.66 | 9.33 | **11.49** |
| switch_share_pct | 0.87 | 1.33 | **1.10** |
| through_share_pct | 28.97 | 19.22 | **24.10** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 15.66 | 23.66 | **19.66** |
| interceptions_per_10min | 18.66 | 21.99 | **20.32** |
| tackle_attempts_per_10min | 15.33 | 9.66 | **12.49** |
| tackle_success_pct | 64.92 | 94.44 | **79.68** |
| tackles_won_per_10min | 10.00 | 8.99 | **9.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.34 | 0.33 | **0.34** |
| closing_down_median_s | 0.09 | 0.10 | **0.09** |
| closing_down_unpressed_pct | 43.30 | 47.35 | **45.33** |
| pressure_share_pct | 34.52 | 36.14 | **35.33** |
| receptions_per_10min | 160.6 | 213.6 | **187.1** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 12.73 | 16.59 | **14.66** |
| goals_within_10s_per_10min | 1.00 | 1.67 | **1.33** |
| high_turnovers_won_per_10min | 9.00 | 9.66 | **9.33** |
| shot_pct_of_high_turnovers | 27.88 | 36.52 | **32.20** |
| shots_within_10s_per_10min | 2.67 | 4.00 | **3.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 1.33 | **1** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 1 | **1.17** |
| fouls.challenge_per_10min | 0.33 | 1 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0 | **0.17** |
| fouls.impeding_per_10min | 0.67 | 0 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 1 | **1.17** |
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
| carrier_episodes_per_10min | 19.00 | 10.66 | **14.83** |
| controlled_player_episodes_per_10min | 80.64 | 76.64 | **78.64** |
| episodes_per_10min | 107.3 | 107.3 | **107.3** |
| initiated_per_10min | 50.64 | 56.65 | **53.65** |
| off_ball_episodes_per_10min | 77.63 | 77.63 | **77.63** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 16.67 | 31.94 | **24.31** |
| catches | 0.33 | 2 | **1.17** |
| claims_non_save | 2 | 2.67 | **2.33** |
| dive.count | 7.33 | 7 | **7.17** |
| dive.down_max_ticks | 36 | 37.67 | **36.83** |
| dive.down_mean_ticks | 17.36 | 15.82 | **16.59** |
| dive.duration_max_ticks | 49.67 | 61 | **55.33** |
| dive.duration_mean_ticks | 27.80 | 27.99 | **27.89** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 14.44 | 3.70 | **9.07** |
| dive.live_ball_down.airborne_ticks_per_10min | 92.92 | 81.98 | **87.45** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 104.6 | 104.0 | **104.3** |
| dive.live_ball_down.gather_ticks_per_10min | 6.33 | 0 | **3.17** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 18.65 | 18.33 | **18.49** |
| dive.live_ball_down_ticks | 129.7 | 122.3 | **126** |
| dive.live_ball_down_ticks_per_10min | 129.6 | 122.3 | **125.9** |
| dive.per_10min | 7.33 | 7.00 | **7.16** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 60.10 | 51.74 | **55.92** |
| excursion_mean_s | 0.02 | 0.24 | **0.13** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 2.33 | 4.67 | **3.50** |
| goals_conceded | 2.33 | 2.33 | **2.33** |
| goals_conceded_gk_gt3m_off_line | 1.33 | 1 | **1.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.48 | 0.84 | **0.66** |
| hands.hold_mean_s | 1.24 | 0.65 | **0.95** |
| hands.holds | 0.67 | 2.67 | **1.67** |
| line_dist_at_conceded_shot_mean_m | 2.89 | 2.61 | **2.75** |
| line_dist_max_m | 5.11 | 5.90 | **5.50** |
| line_dist_mean_m | 3.08 | 3.06 | **3.07** |
| parries | 5 | 2 | **3.50** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.00 | 0.04 | **0.02** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 0.33 | 0.67 | **0.50** |
| rush_per_10min | 0.33 | 0.67 | **0.50** |
| saves | 6 | 6 | **6** |
| tips_over | 0.67 | 2 | **1.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 10.46 | 9.77 | **10.12** |
| attacking.anchor_dist_m.forward | 11.82 | 13.51 | **12.66** |
| attacking.anchor_dist_m.goalkeeper | 1.13 | 1.13 | **1.13** |
| attacking.anchor_dist_m.midfielder | 18.18 | 17.26 | **17.72** |
| attacking.anchor_dist_shape_m.defender | 5.19 | 5.28 | **5.24** |
| attacking.anchor_dist_shape_m.forward | 8.76 | 9.66 | **9.21** |
| attacking.anchor_dist_shape_m.midfielder | 11.51 | 11.36 | **11.43** |
| attacking.bbox_area_m2 | 364.2 | 319.3 | **341.7** |
| attacking.bbox_depth_m | 20.99 | 19.76 | **20.37** |
| attacking.bbox_width_m | 17.65 | 16.18 | **16.91** |
| attacking.length_m | 20.99 | 19.76 | **20.37** |
| attacking.nearest_mate_mean_m | 11.32 | 10.43 | **10.88** |
| attacking.nearest_mate_p10_m | 4.45 | 4.07 | **4.26** |
| attacking.pct_of_open_play | 53.36 | 46.64 | **50** |
| attacking.stretch_m | 10.14 | 9.44 | **9.79** |
| attacking.width_m | 17.65 | 16.18 | **16.91** |
| defending.anchor_dist_m.defender | 8.78 | 8.81 | **8.80** |
| defending.anchor_dist_m.forward | 14.82 | 16.95 | **15.89** |
| defending.anchor_dist_m.goalkeeper | 1.35 | 1.37 | **1.36** |
| defending.anchor_dist_m.midfielder | 15.72 | 16.04 | **15.88** |
| defending.anchor_dist_shape_m.defender | 7.33 | 8.35 | **7.84** |
| defending.anchor_dist_shape_m.forward | 8.62 | 9.03 | **8.82** |
| defending.anchor_dist_shape_m.midfielder | 9.86 | 9.67 | **9.76** |
| defending.bbox_area_m2 | 292.6 | 256.5 | **274.6** |
| defending.bbox_depth_m | 16.57 | 14.98 | **15.77** |
| defending.bbox_width_m | 17.13 | 16.66 | **16.90** |
| defending.length_m | 16.57 | 14.98 | **15.77** |
| defending.line_x_std_m | 4.75 | 3.96 | **4.35** |
| defending.line_x_variance_m2 | 32.88 | 24.60 | **28.74** |
| defending.nearest_mate_mean_m | 10.30 | 9.71 | **10.01** |
| defending.nearest_mate_p10_m | 5.27 | 4.98 | **5.12** |
| defending.pct_of_open_play | 46.64 | 53.36 | **50** |
| defending.pct_outfield_behind_ball | 63.11 | 65.72 | **64.42** |
| defending.stretch_m | 8.70 | 8.12 | **8.41** |
| defending.swarm2_pct | 0.23 | 0.06 | **0.14** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 17.13 | 16.66 | **16.90** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 30.32 | 26.99 | **28.65** |
| counterpress_pct | 40.13 | 36.97 | **38.55** |
| forward_recovery_speed_mps_0_5s | 6.09 | 5.81 | **5.95** |
| forward_sprint_share_0_5s | 53.75 | 48.90 | **51.33** |
| forward_sprint_share_0_5s_7mps | 41.74 | 35.26 | **38.50** |
| forwards_staying_high_mean | 0.84 | 0.74 | **0.79** |
| in_shape_at_turnover_pct | 38.05 | 33.73 | **35.89** |
| mid_recovery_speed_mps_0_5s | 6.08 | 6.00 | **6.04** |
| mid_sprint_share_0_5s | 52.15 | 52.26 | **52.20** |
| mid_sprint_share_0_5s_7mps | 42.02 | 40.97 | **41.50** |
| outfield_stamina_end_permille | 989.1 | 985.8 | **987.4** |
| pct_outfield_behind_ball_at_3s | 65.80 | 61.77 | **63.78** |
| pct_outfield_behind_ball_at_6s | 65.14 | 63.52 | **64.33** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 14.88 | 17.30 | **16.09** |
| time_to_shape_s | 1.15 | 1.03 | **1.09** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 30.79 | 26.57 | **28.68** |
| time_to_shape_static_s | 1.81 | 1.20 | **1.51** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 25.62 | 20.23 | **22.93** |
| cluster_pct | 1.30 | 2.01 | **1.66** |
| depth_m | 21.27 | 20.24 | **20.75** |
| forward_options_mean | 0.22 | 0.18 | **0.20** |
| nearest_option_dist_m | 12.89 | 12.55 | **12.72** |
| open_options_mean | 1.28 | 1.20 | **1.24** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 63.95 | 60.31 | **62.13** |
| passes_completed_tracked | 169 | 119.7 | **144.3** |
| release_pass_completed_pct | 62.86 | 40.63 | **51.75** |
| releases_per_10min | 20.66 | 8.66 | **14.66** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 9.33 | 6.33 | **7.83** |
| ticks_with_le1_option_pct | 54.27 | 60.43 | **57.35** |
| width_m | 17.83 | 16.26 | **17.04** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.09 | 12.35 | **12.22** |
| accel_gt10_pct | 45.05 | 45.96 | **45.51** |
| accel_mean_mps2 | 12.03 | 12.29 | **12.16** |
| class_time_pct.0 | 13.01 | 11.38 | **12.19** |
| class_time_pct.1 | 6.69 | 8.58 | **7.63** |
| class_time_pct.2 | 60.91 | 60.34 | **60.62** |
| class_time_pct.3 | 19.39 | 19.71 | **19.55** |
| dspeed_max_mps_per_tick | 6.26 | 6.74 | **6.50** |
| heading_change_p95_deg_per_tick_gt3mps | 4.60 | 4.57 | **4.59** |
| heading_change_pct.0_10 | 97.91 | 97.88 | **97.90** |
| heading_change_pct.10_45 | 2.08 | 2.11 | **2.09** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 13.04 | 10.69 | **11.86** |
| lateral_accel_mean_mps2 | 8.24 | 8.05 | **8.14** |
| reversals_per_player_min | 0 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 104.7 | 93.91 | **99.31** |
| side_flips_by_class.0_share_pct | 45.72 | 39.13 | **42.43** |
| side_flips_by_class.1_per_player_min | 22.39 | 26.25 | **24.32** |
| side_flips_by_class.1_share_pct | 5.09 | 8.21 | **6.65** |
| side_flips_by_class.2_per_player_min | 19.14 | 18.84 | **18.99** |
| side_flips_by_class.2_share_pct | 39.21 | 41.58 | **40.40** |
| side_flips_by_class.3_per_player_min | 15.34 | 15.33 | **15.33** |
| side_flips_by_class.3_share_pct | 9.97 | 11.07 | **10.52** |
| side_flips_cause.desired_per_player_min | 13.98 | 11.74 | **12.86** |
| side_flips_cause.filter_per_player_min | 13.07 | 12.97 | **13.02** |
| side_flips_cause.limiter_per_player_min | 1.28 | 1.17 | **1.22** |
| side_flips_cause.sampler_per_player_min | 1.45 | 1.48 | **1.47** |
| side_flips_per_player_min | 29.78 | 27.36 | **28.57** |
| side_flips_schmitt_per_player_min | 41.54 | 40.49 | **41.02** |
| side_flips_speed_ge3_per_player_min | 40.01 | 35.98 | **37.99** |
| side_flips_speed_lt3_per_player_min | 11.05 | 11.61 | **11.33** |
| speed_oscillation_pct | 4.93 | 5.19 | **5.06** |
| turn_rate_mean_deg_per_s | 109.4 | 108.8 | **109.1** |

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
| correction_vel_corrected_p50_mps | 0.35 | 0.38 | **0.36** |
| correction_vel_corrected_p99_mps | 12.56 | 12.80 | **12.68** |
| correction_vel_corrected_pct | 0.09 | 0.08 | **0.08** |
| correction_vel_max_mps | 13.00 | 20.52 | **16.76** |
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
| cruise_over72_pct | 29.76 | 29.14 | **29.45** |
| dual_chaser_pct_of_loose | 16.43 | 16.10 | **16.27** |
| dual_chaser_ticks_per_min | 315.4 | 308.7 | **312.0** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.08 | 0.15 | **0.11** |
| max_simultaneous_chasers | 4 | 3.67 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4.33 | 5.33 | **4.83** |
| headers_clear | 0.33 | 0.67 | **0.50** |
| headers_pass | 1.33 | 3 | **2.17** |
| headers_shot | 2.67 | 1.67 | **2.17** |
| jumps_gk | 6.67 | 5.67 | **6.17** |
| jumps_outfield | 11 | 12 | **11.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.37 | 15.77 | 31-46 |
| width_m | 16.91 | 16.90 | 35-48 |
| stretch_m | 9.79 | 8.41 | 7-16 |
| nearest_mate_mean_m | 10.88 | 10.01 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.26 | 5.12 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 amateur vs semi_pro (10 min x 3 seeds from 7)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 7 --minutes 10 --home-difficulty amateur --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 7 | `7880fcba2c063abc` | |
| 8 | `3b0e3164bcd5324f` | |
| 9 | `9545dab96148223e` | |

Match meta (mean over seeds): goals_total = 4.67, open_play_minutes = 10.00, open_play_pct_of_ticks = 94.32, shots_total = 26.67, ticks_simulated = 38198.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 0.67 | **0.67** |
| goals | 1 | 3.67 | **2.33** |
| offsides | 0 | 1 | **0.50** |
| passes_completed_pct | 88.05 | 86.26 | **87.15** |
| possession_pct | 44.08 | 55.92 | **50** |
| shots | 10 | 16.67 | **13.33** |
| shots_on_target | 3.67 | 9.33 | **6.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 10 | 16.67 | **13.33** |
| goals_per_shot | 0.09 | 0.25 | **0.17** |
| mean_distance_m | 12.58 | 10.81 | **11.69** |
| outside_box_pct | 71.20 | 47.41 | **59.30** |
| penalties | 0 | 0 | **0** |
| per_10min | 10.00 | 16.66 | **13.33** |
| sot_pct | 30.77 | 55.02 | **42.89** |
| xg | 1.77 | 3.55 | **2.66** |
| xg_per_10min | 1.77 | 3.55 | **2.66** |
| xg_per_shot | 0.17 | 0.21 | **0.19** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 139.7 | 192.0 | **165.8** |
| clearances_per_10min | 2.67 | 1.33 | **2.00** |
| completion.ground_pct | 86.10 | 89.83 | **87.96** |
| completion.lofted_pct | 22.22 | 46.76 | **34.49** |
| completion.switch_pct | 0 | 44.44 | **22.22** |
| completion.through_pct | 88.36 | 84.09 | **86.22** |
| completion_pct | 85.26 | 86.03 | **85.65** |
| forward_share_pct | 53.23 | 44.39 | **48.81** |
| ground_share_pct | 77.35 | 65.63 | **71.49** |
| intercepted_pct | 13.80 | 10.27 | **12.04** |
| lofted_share_pct | 2.08 | 4.54 | **3.31** |
| mean_length_m | 11.88 | 12.27 | **12.07** |
| restart_passes_per_10min | 11.67 | 10.00 | **10.83** |
| switch_share_pct | 0.22 | 1.58 | **0.90** |
| through_share_pct | 20.57 | 29.83 | **25.20** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 24.00 | 16.00 | **20.00** |
| interceptions_per_10min | 19.66 | 19.33 | **19.50** |
| tackle_attempts_per_10min | 6.33 | 18.00 | **12.17** |
| tackle_success_pct | 73.81 | 45.88 | **59.85** |
| tackles_won_per_10min | 4.67 | 8.33 | **6.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.39 | 0.40 | **0.40** |
| closing_down_median_s | 0.13 | 0.16 | **0.14** |
| closing_down_unpressed_pct | 46.15 | 45.35 | **45.75** |
| pressure_share_pct | 35.57 | 31.45 | **33.51** |
| receptions_per_10min | 204.6 | 157.0 | **180.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 10.83 | 8.33 | **9.58** |
| goals_within_10s_per_10min | 0.67 | 0.67 | **0.67** |
| high_turnovers_won_per_10min | 6.00 | 11.00 | **8.50** |
| shot_pct_of_high_turnovers | 43.33 | 23.32 | **33.33** |
| shots_within_10s_per_10min | 2.67 | 2.33 | **2.50** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0 | **0** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 0.67 | **0.67** |
| fouls.challenge_per_10min | 0.67 | 0.67 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 0.67 | **0.67** |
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
| carrier_episodes_per_10min | 11.33 | 13.00 | **12.17** |
| controlled_player_episodes_per_10min | 62.99 | 62.99 | **62.99** |
| episodes_per_10min | 91.99 | 91.99 | **91.99** |
| initiated_per_10min | 52.66 | 39.33 | **46.00** |
| off_ball_episodes_per_10min | 67.66 | 67.66 | **67.66** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 49.87 | 46.83 | **48.35** |
| catches | 3.33 | 2 | **2.67** |
| claims_non_save | 2 | 1 | **1.50** |
| dive.count | 8.67 | 3.33 | **6** |
| dive.down_max_ticks | 53.67 | 20.67 | **37.17** |
| dive.down_mean_ticks | 23.12 | 14.33 | **18.73** |
| dive.duration_max_ticks | 82 | 35.33 | **58.67** |
| dive.duration_mean_ticks | 36.66 | 26.82 | **31.74** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 12.78 | 0 | **6.39** |
| dive.live_ball_down.airborne_ticks_per_10min | 78.99 | 41.00 | **59.99** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 87.32 | 48.66 | **67.99** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 13.00 | 6.67 | **9.83** |
| dive.live_ball_down_ticks | 100.3 | 55.33 | **77.83** |
| dive.live_ball_down_ticks_per_10min | 100.3 | 55.33 | **77.82** |
| dive.per_10min | 8.67 | 3.33 | **6.00** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 75.29 | 52.27 | **63.78** |
| excursion_mean_s | 0.73 | 0.20 | **0.47** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 5.33 | 3 | **4.17** |
| goals_conceded | 3.67 | 1 | **2.33** |
| goals_conceded_gk_gt3m_off_line | 2.33 | 0.67 | **1.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.56 | 1.16 | **1.36** |
| hands.hold_mean_s | 1.23 | 0.88 | **1.05** |
| hands.holds | 3.33 | 2.33 | **2.83** |
| line_dist_at_conceded_shot_mean_m | 2.05 | 1.90 | **1.98** |
| line_dist_max_m | 7.00 | 5.52 | **6.26** |
| line_dist_mean_m | 3.03 | 3.12 | **3.08** |
| parries | 3.67 | 1.67 | **2.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.15 | 0.07 | **0.11** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 1.33 | 0.67 | **1** |
| rush_per_10min | 1.33 | 0.67 | **1.00** |
| saves | 7.33 | 4 | **5.67** |
| tips_over | 0.33 | 0.33 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.07 | 10.73 | **9.90** |
| attacking.anchor_dist_m.forward | 13.28 | 11.63 | **12.45** |
| attacking.anchor_dist_m.goalkeeper | 1.18 | 1.11 | **1.15** |
| attacking.anchor_dist_m.midfielder | 16.45 | 17.50 | **16.98** |
| attacking.anchor_dist_shape_m.defender | 5.24 | 5.25 | **5.25** |
| attacking.anchor_dist_shape_m.forward | 9.21 | 9.13 | **9.17** |
| attacking.anchor_dist_shape_m.midfielder | 11.00 | 10.38 | **10.69** |
| attacking.bbox_area_m2 | 326.4 | 368.8 | **347.6** |
| attacking.bbox_depth_m | 19.94 | 20.94 | **20.44** |
| attacking.bbox_width_m | 16.48 | 17.86 | **17.17** |
| attacking.length_m | 19.94 | 20.94 | **20.44** |
| attacking.nearest_mate_mean_m | 10.65 | 11.36 | **11.00** |
| attacking.nearest_mate_p10_m | 4.24 | 4.52 | **4.38** |
| attacking.pct_of_open_play | 47.17 | 52.83 | **50** |
| attacking.stretch_m | 9.55 | 10.22 | **9.88** |
| attacking.width_m | 16.48 | 17.86 | **17.17** |
| defending.anchor_dist_m.defender | 8.15 | 9.07 | **8.61** |
| defending.anchor_dist_m.forward | 17.46 | 13.83 | **15.65** |
| defending.anchor_dist_m.goalkeeper | 1.39 | 1.32 | **1.35** |
| defending.anchor_dist_m.midfielder | 15.46 | 15.21 | **15.34** |
| defending.anchor_dist_shape_m.defender | 8.08 | 7.47 | **7.77** |
| defending.anchor_dist_shape_m.forward | 9.10 | 8.44 | **8.77** |
| defending.anchor_dist_shape_m.midfielder | 8.83 | 9.29 | **9.06** |
| defending.bbox_area_m2 | 248.2 | 318.7 | **283.4** |
| defending.bbox_depth_m | 14.81 | 17.44 | **16.12** |
| defending.bbox_width_m | 16.25 | 17.66 | **16.96** |
| defending.length_m | 14.81 | 17.44 | **16.12** |
| defending.line_x_std_m | 3.99 | 5.02 | **4.50** |
| defending.line_x_variance_m2 | 24.38 | 37.56 | **30.97** |
| defending.nearest_mate_mean_m | 9.52 | 10.73 | **10.13** |
| defending.nearest_mate_p10_m | 4.92 | 5.38 | **5.15** |
| defending.pct_of_open_play | 52.83 | 47.17 | **50** |
| defending.pct_outfield_behind_ball | 60.26 | 65.09 | **62.68** |
| defending.stretch_m | 7.99 | 9.07 | **8.53** |
| defending.swarm2_pct | 0.13 | 0.05 | **0.09** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.25 | 17.66 | **16.96** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 29.00 | 24.33 | **26.66** |
| counterpress_pct | 26.61 | 45.09 | **35.85** |
| forward_recovery_speed_mps_0_5s | 5.72 | 6.37 | **6.04** |
| forward_sprint_share_0_5s | 47.63 | 57.62 | **52.63** |
| forward_sprint_share_0_5s_7mps | 36.17 | 46.83 | **41.50** |
| forwards_staying_high_mean | 0.81 | 0.85 | **0.83** |
| in_shape_at_turnover_pct | 38.66 | 40.62 | **39.64** |
| mid_recovery_speed_mps_0_5s | 5.96 | 6.27 | **6.12** |
| mid_sprint_share_0_5s | 51.54 | 56.67 | **54.11** |
| mid_sprint_share_0_5s_7mps | 39.45 | 46.70 | **43.07** |
| outfield_stamina_end_permille | 992 | 986.2 | **989.1** |
| pct_outfield_behind_ball_at_3s | 57.05 | 60.82 | **58.93** |
| pct_outfield_behind_ball_at_6s | 64.04 | 63.14 | **63.59** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 7.97 | 9.52 | **8.75** |
| time_to_shape_s | 1.45 | 1.32 | **1.39** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 35.63 | 29.07 | **32.35** |
| time_to_shape_static_s | 1.53 | 1.39 | **1.46** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.33 | 26.48 | **23.40** |
| cluster_pct | 2.75 | 1.30 | **2.02** |
| depth_m | 20.65 | 20.77 | **20.71** |
| forward_options_mean | 0.22 | 0.17 | **0.20** |
| nearest_option_dist_m | 12.75 | 13.37 | **13.06** |
| open_options_mean | 1.23 | 1.24 | **1.23** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 66.75 | 63.91 | **65.33** |
| passes_completed_tracked | 115 | 161.7 | **138.3** |
| release_pass_completed_pct | 81.85 | 62.75 | **72.30** |
| releases_per_10min | 10.00 | 23.33 | **16.67** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 5.33 | 5.67 | **5.50** |
| ticks_with_le1_option_pct | 58.14 | 57.15 | **57.64** |
| width_m | 16.60 | 17.92 | **17.26** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.15 | 11.90 | **12.03** |
| accel_gt10_pct | 45.46 | 44.11 | **44.78** |
| accel_mean_mps2 | 12.11 | 11.87 | **11.99** |
| class_time_pct.0 | 11.44 | 12.64 | **12.04** |
| class_time_pct.1 | 8.75 | 6.81 | **7.78** |
| class_time_pct.2 | 60.62 | 60.99 | **60.81** |
| class_time_pct.3 | 19.19 | 19.55 | **19.37** |
| dspeed_max_mps_per_tick | 6.62 | 6.47 | **6.55** |
| heading_change_p95_deg_per_tick_gt3mps | 4.53 | 4.49 | **4.51** |
| heading_change_pct.0_10 | 97.95 | 98.02 | **97.99** |
| heading_change_pct.10_45 | 2.03 | 1.97 | **2.00** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 10.95 | 12.39 | **11.67** |
| lateral_accel_mean_mps2 | 7.87 | 8.19 | **8.03** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 79.84 | 103.3 | **91.58** |
| side_flips_by_class.0_share_pct | 34.58 | 44.80 | **39.69** |
| side_flips_by_class.1_per_player_min | 27.29 | 25.95 | **26.62** |
| side_flips_by_class.1_share_pct | 9.04 | 6.06 | **7.55** |
| side_flips_by_class.2_per_player_min | 19.84 | 19.14 | **19.49** |
| side_flips_by_class.2_share_pct | 45.51 | 40.02 | **42.77** |
| side_flips_by_class.3_per_player_min | 14.99 | 13.61 | **14.30** |
| side_flips_by_class.3_share_pct | 10.87 | 9.12 | **10.00** |
| side_flips_cause.desired_per_player_min | 10.81 | 13.99 | **12.40** |
| side_flips_cause.filter_per_player_min | 12.95 | 12.79 | **12.87** |
| side_flips_cause.limiter_per_player_min | 1.30 | 0.98 | **1.14** |
| side_flips_cause.sampler_per_player_min | 1.36 | 1.39 | **1.38** |
| side_flips_per_player_min | 26.42 | 29.16 | **27.79** |
| side_flips_schmitt_per_player_min | 41.16 | 42.03 | **41.60** |
| side_flips_speed_ge3_per_player_min | 34.12 | 39.60 | **36.86** |
| side_flips_speed_lt3_per_player_min | 12.03 | 9.89 | **10.96** |
| speed_oscillation_pct | 5.06 | 4.90 | **4.98** |
| turn_rate_mean_deg_per_s | 107.0 | 105.8 | **106.4** |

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
| correction_vel_corrected_p50_mps | 0.46 | 0.46 | **0.46** |
| correction_vel_corrected_p99_mps | 11.84 | 11.42 | **11.63** |
| correction_vel_corrected_pct | 0.09 | 0.08 | **0.08** |
| correction_vel_max_mps | 12.63 | 13.32 | **12.98** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.06 | 0.05 | **0.06** |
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
| cruise_over72_pct | 28.99 | 30.75 | **29.87** |
| dual_chaser_pct_of_loose | 17.58 | 14.60 | **16.09** |
| dual_chaser_ticks_per_min | 329.4 | 273.8 | **301.6** |
| engagers3_pct_of_carrier_ticks | 0 | 0.04 | **0.02** |
| engagers3_ticks_per_min | 0 | 0.33 | **0.17** |
| mark_steal_per_defender_min | 0.13 | 0.12 | **0.12** |
| max_simultaneous_chasers | 4 | 3.33 | **3.67** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4.67 | 4.67 | **4.67** |
| headers_clear | 2 | 0 | **1** |
| headers_pass | 2.67 | 0.67 | **1.67** |
| headers_shot | 0 | 4 | **2** |
| jumps_gk | 8.33 | 3 | **5.67** |
| jumps_outfield | 9.67 | 8.67 | **9.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.44 | 16.12 | 31-46 |
| width_m | 17.17 | 16.96 | 35-48 |
| stretch_m | 9.88 | 8.53 | 7-16 |
| nearest_mate_mean_m | 11.00 | 10.13 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.38 | 5.15 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs semi_pro (10 min x 3 seeds from 7)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 7 --minutes 10 --home-difficulty professional --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 7 | `d0fba5d9e3480b31` | |
| 8 | `1f788fe4dfb7d314` | |
| 9 | `7c3d820f8cae7c6d` | |

Match meta (mean over seeds): goals_total = 4.33, open_play_minutes = 10.00, open_play_pct_of_ticks = 95.00, shots_total = 25.33, ticks_simulated = 37922.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 1.67 | **1.17** |
| goals | 1.67 | 2.67 | **2.17** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 83.57 | 87.29 | **85.43** |
| possession_pct | 50.56 | 49.44 | **50** |
| shots | 11.33 | 14 | **12.67** |
| shots_on_target | 3.33 | 6.33 | **4.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 11.33 | 14 | **12.67** |
| goals_per_shot | 0.15 | 0.19 | **0.17** |
| mean_distance_m | 9.81 | 10.94 | **10.38** |
| outside_box_pct | 35.19 | 50.35 | **42.77** |
| penalties | 0 | 0 | **0** |
| per_10min | 11.33 | 13.99 | **12.66** |
| sot_pct | 30 | 45.18 | **37.59** |
| xg | 2.66 | 3.02 | **2.84** |
| xg_per_10min | 2.66 | 3.02 | **2.84** |
| xg_per_shot | 0.23 | 0.21 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 195.6 | 176.9 | **186.2** |
| clearances_per_10min | 2.00 | 1.33 | **1.67** |
| completion.ground_pct | 90.97 | 91.36 | **91.17** |
| completion.lofted_pct | 31.48 | 40 | **35.74** |
| completion.switch_pct | 50 | 50 | **50** |
| completion.through_pct | 77.04 | 83.79 | **80.41** |
| completion_pct | 84.04 | 86.57 | **85.30** |
| forward_share_pct | 52.65 | 52.90 | **52.78** |
| ground_share_pct | 61.15 | 59.95 | **60.55** |
| intercepted_pct | 13.59 | 12.89 | **13.24** |
| lofted_share_pct | 3.63 | 3.74 | **3.68** |
| mean_length_m | 12.47 | 12.66 | **12.56** |
| restart_passes_per_10min | 9.33 | 7.33 | **8.33** |
| switch_share_pct | 0.70 | 1.13 | **0.92** |
| through_share_pct | 35.22 | 36.31 | **35.77** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 20.99 | 28.98 | **24.99** |
| interceptions_per_10min | 22.66 | 26.65 | **24.65** |
| tackle_attempts_per_10min | 26.99 | 25.32 | **26.15** |
| tackle_success_pct | 61.39 | 55.44 | **58.41** |
| tackles_won_per_10min | 16.66 | 13.99 | **15.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.28 | 0.39 | **0.33** |
| closing_down_median_s | 0.04 | 0.08 | **0.06** |
| closing_down_unpressed_pct | 44.67 | 48.88 | **46.77** |
| pressure_share_pct | 35.47 | 32.66 | **34.07** |
| receptions_per_10min | 201.6 | 212.6 | **207.1** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 5.83 | 10.32 | **8.08** |
| goals_within_10s_per_10min | 0.67 | 1.33 | **1.00** |
| high_turnovers_won_per_10min | 12.33 | 14.00 | **13.16** |
| shot_pct_of_high_turnovers | 26.20 | 39.29 | **32.74** |
| shots_within_10s_per_10min | 3.33 | 5.66 | **4.50** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.33 | 0.67 | **1** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 1.67 | **1.17** |
| fouls.challenge_per_10min | 0.67 | 1.00 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0.67 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 1.67 | **1.17** |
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
| carrier_episodes_per_10min | 16.33 | 17.99 | **17.16** |
| controlled_player_episodes_per_10min | 64.64 | 70.96 | **67.80** |
| episodes_per_10min | 94.62 | 94.62 | **94.62** |
| initiated_per_10min | 46.98 | 47.64 | **47.31** |
| off_ball_episodes_per_10min | 60.30 | 60.30 | **60.30** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 57.14 | 47.62 | **52.38** |
| catches | 4 | 2 | **3** |
| claims_non_save | 1.33 | 0.67 | **1** |
| dive.count | 7 | 5.67 | **6.33** |
| dive.down_max_ticks | 44 | 32.33 | **38.17** |
| dive.down_mean_ticks | 20.07 | 17.64 | **18.86** |
| dive.duration_max_ticks | 63.33 | 48.67 | **56** |
| dive.duration_mean_ticks | 35.64 | 29.86 | **32.75** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 11.11 | 5.56 | **8.33** |
| dive.live_ball_down.airborne_ticks_per_10min | 77.96 | 64.63 | **71.30** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 82.63 | 75.63 | **79.13** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 18.99 | 2.67 | **10.83** |
| dive.live_ball_down_ticks | 101.7 | 78.33 | **90** |
| dive.live_ball_down_ticks_per_10min | 101.6 | 78.29 | **89.96** |
| dive.per_10min | 7.00 | 5.66 | **6.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 70.56 | 52.68 | **61.62** |
| excursion_mean_s | 0.06 | 0.07 | **0.06** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 5.33 | 2.67 | **4** |
| goals_conceded | 2.67 | 1.67 | **2.17** |
| goals_conceded_gk_gt3m_off_line | 1.33 | 0.33 | **0.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.18 | 1.15 | **1.66** |
| hands.hold_mean_s | 1.37 | 1.46 | **1.41** |
| hands.holds | 5 | 2 | **3.50** |
| line_dist_at_conceded_shot_mean_m | 2.97 | 3.01 | **2.99** |
| line_dist_max_m | 5.34 | 5.35 | **5.34** |
| line_dist_mean_m | 3.12 | 3.12 | **3.12** |
| parries | 2 | 1.33 | **1.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.01 | 0.01 | **0.01** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.33 | 0.67 | **0.50** |
| rush_per_10min | 0.33 | 0.67 | **0.50** |
| saves | 6.33 | 4.33 | **5.33** |
| tips_over | 0.33 | 1 | **0.67** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.10 | 9.46 | **9.28** |
| attacking.anchor_dist_m.forward | 11.88 | 12.13 | **12.00** |
| attacking.anchor_dist_m.goalkeeper | 1.10 | 1.10 | **1.10** |
| attacking.anchor_dist_m.midfielder | 14.86 | 17.06 | **15.96** |
| attacking.anchor_dist_shape_m.defender | 4.73 | 5.03 | **4.88** |
| attacking.anchor_dist_shape_m.forward | 8.31 | 9.04 | **8.67** |
| attacking.anchor_dist_shape_m.midfielder | 8.80 | 11.19 | **9.99** |
| attacking.bbox_area_m2 | 350.3 | 352.6 | **351.5** |
| attacking.bbox_depth_m | 20.68 | 20.22 | **20.45** |
| attacking.bbox_width_m | 16.84 | 17.44 | **17.14** |
| attacking.length_m | 20.68 | 20.22 | **20.45** |
| attacking.nearest_mate_mean_m | 11.05 | 11.12 | **11.09** |
| attacking.nearest_mate_p10_m | 4.42 | 4.52 | **4.47** |
| attacking.pct_of_open_play | 49.37 | 50.63 | **50** |
| attacking.stretch_m | 9.83 | 9.85 | **9.84** |
| attacking.width_m | 16.84 | 17.44 | **17.14** |
| defending.anchor_dist_m.defender | 7.52 | 8.33 | **7.92** |
| defending.anchor_dist_m.forward | 15.24 | 15.56 | **15.40** |
| defending.anchor_dist_m.goalkeeper | 1.28 | 1.27 | **1.28** |
| defending.anchor_dist_m.midfielder | 13.64 | 15.94 | **14.79** |
| defending.anchor_dist_shape_m.defender | 7.01 | 7.68 | **7.34** |
| defending.anchor_dist_shape_m.forward | 8.87 | 9.03 | **8.95** |
| defending.anchor_dist_shape_m.midfielder | 7.41 | 10.33 | **8.87** |
| defending.bbox_area_m2 | 283.1 | 252.2 | **267.7** |
| defending.bbox_depth_m | 16.44 | 15.44 | **15.94** |
| defending.bbox_width_m | 16.57 | 16.16 | **16.36** |
| defending.length_m | 16.44 | 15.44 | **15.94** |
| defending.line_x_std_m | 4.90 | 4.43 | **4.67** |
| defending.line_x_variance_m2 | 34.70 | 29.22 | **31.96** |
| defending.nearest_mate_mean_m | 10.05 | 9.66 | **9.86** |
| defending.nearest_mate_p10_m | 5.03 | 4.79 | **4.91** |
| defending.pct_of_open_play | 50.63 | 49.37 | **50** |
| defending.pct_outfield_behind_ball | 61.20 | 66.79 | **64.00** |
| defending.stretch_m | 8.51 | 8.16 | **8.33** |
| defending.swarm2_pct | 0.06 | 0.17 | **0.11** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.57 | 16.16 | **16.36** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 41.31 | 40.98 | **41.15** |
| counterpress_pct | 49.46 | 47.89 | **48.68** |
| forward_recovery_speed_mps_0_5s | 5.99 | 5.96 | **5.97** |
| forward_sprint_share_0_5s | 50.77 | 51.13 | **50.95** |
| forward_sprint_share_0_5s_7mps | 39.56 | 39.15 | **39.35** |
| forwards_staying_high_mean | 0.79 | 0.81 | **0.80** |
| in_shape_at_turnover_pct | 36.66 | 40.84 | **38.75** |
| mid_recovery_speed_mps_0_5s | 6.06 | 5.93 | **5.99** |
| mid_sprint_share_0_5s | 53.35 | 50.42 | **51.88** |
| mid_sprint_share_0_5s_7mps | 42.57 | 38.36 | **40.47** |
| outfield_stamina_end_permille | 990.6 | 995.8 | **993.2** |
| pct_outfield_behind_ball_at_3s | 67.25 | 67.68 | **67.47** |
| pct_outfield_behind_ball_at_6s | 66.75 | 61.40 | **64.08** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 19.47 | 10.36 | **14.92** |
| time_to_shape_s | 1.30 | 0.75 | **1.02** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 36.52 | 22.56 | **29.54** |
| time_to_shape_static_s | 1.73 | 0.61 | **1.17** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 24.13 | 24.28 | **24.20** |
| cluster_pct | 1.95 | 1.31 | **1.63** |
| depth_m | 20.61 | 20.27 | **20.44** |
| forward_options_mean | 0.27 | 0.17 | **0.22** |
| nearest_option_dist_m | 12.91 | 12.96 | **12.93** |
| open_options_mean | 1.26 | 1.26 | **1.26** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 61.32 | 65.04 | **63.18** |
| passes_completed_tracked | 161 | 150.7 | **155.8** |
| release_pass_completed_pct | 56.47 | 60.35 | **58.41** |
| releases_per_10min | 36.31 | 17.99 | **27.15** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 7.33 | 4.67 | **6.00** |
| ticks_with_le1_option_pct | 55.84 | 54.87 | **55.36** |
| width_m | 17.03 | 17.58 | **17.30** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.32 | 12.10 | **12.21** |
| accel_gt10_pct | 46.12 | 44.77 | **45.45** |
| accel_mean_mps2 | 12.23 | 12.00 | **12.12** |
| class_time_pct.0 | 12.42 | 12.02 | **12.22** |
| class_time_pct.1 | 7.48 | 8.27 | **7.87** |
| class_time_pct.2 | 61.70 | 60.23 | **60.97** |
| class_time_pct.3 | 18.40 | 19.49 | **18.94** |
| dspeed_max_mps_per_tick | 6.66 | 7.10 | **6.88** |
| heading_change_p95_deg_per_tick_gt3mps | 4.60 | 4.53 | **4.57** |
| heading_change_pct.0_10 | 97.92 | 97.98 | **97.95** |
| heading_change_pct.10_45 | 2.07 | 2.01 | **2.04** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 13.27 | 12.76 | **13.02** |
| lateral_accel_mean_mps2 | 8.31 | 8.27 | **8.29** |
| reversals_per_player_min | 0 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 103.9 | 103.5 | **103.7** |
| side_flips_by_class.0_share_pct | 42.58 | 41.68 | **42.13** |
| side_flips_by_class.1_per_player_min | 24.83 | 27.08 | **25.96** |
| side_flips_by_class.1_share_pct | 6.15 | 7.49 | **6.82** |
| side_flips_by_class.2_per_player_min | 20.38 | 19.89 | **20.13** |
| side_flips_by_class.2_share_pct | 41.49 | 40.09 | **40.79** |
| side_flips_by_class.3_per_player_min | 16.02 | 16.48 | **16.25** |
| side_flips_by_class.3_share_pct | 9.78 | 10.73 | **10.26** |
| side_flips_cause.desired_per_player_min | 14.07 | 13.51 | **13.79** |
| side_flips_cause.filter_per_player_min | 13.52 | 13.77 | **13.65** |
| side_flips_cause.limiter_per_player_min | 1.19 | 1.03 | **1.11** |
| side_flips_cause.sampler_per_player_min | 1.51 | 1.56 | **1.54** |
| side_flips_per_player_min | 30.29 | 29.88 | **30.09** |
| side_flips_schmitt_per_player_min | 42.30 | 42.71 | **42.51** |
| side_flips_speed_ge3_per_player_min | 39.34 | 39.10 | **39.22** |
| side_flips_speed_lt3_per_player_min | 13.04 | 12.43 | **12.73** |
| speed_oscillation_pct | 5.11 | 5.06 | **5.09** |
| turn_rate_mean_deg_per_s | 110.4 | 108.4 | **109.4** |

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
| correction_vel_corrected_p50_mps | 0.42 | 0.43 | **0.43** |
| correction_vel_corrected_p99_mps | 12.71 | 13.18 | **12.94** |
| correction_vel_corrected_pct | 0.07 | 0.07 | **0.07** |
| correction_vel_max_mps | 18.22 | 13.47 | **15.85** |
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
| cruise_over72_pct | 30.98 | 28.65 | **29.81** |
| dual_chaser_pct_of_loose | 17.52 | 17.50 | **17.51** |
| dual_chaser_ticks_per_min | 314.4 | 313.9 | **314.2** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.03 | 0.06 | **0.05** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4.33 | 5.33 | **4.83** |
| headers_clear | 1.67 | 0.67 | **1.17** |
| headers_pass | 1 | 2 | **1.50** |
| headers_shot | 1.67 | 2.67 | **2.17** |
| jumps_gk | 9 | 5.67 | **7.33** |
| jumps_outfield | 11.67 | 9.33 | **10.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.45 | 15.94 | 31-46 |
| width_m | 17.14 | 16.36 | 35-48 |
| stretch_m | 9.84 | 8.33 | 7-16 |
| nearest_mate_mean_m | 11.09 | 9.86 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.47 | 4.91 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 semi_pro vs professional (10 min x 3 seeds from 7)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 7 --minutes 10 --home-difficulty semi_pro --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 7 | `f5d04f226a342477` | |
| 8 | `84bdc459ff8a5442` | |
| 9 | `c88b27a845af1621` | |

Match meta (mean over seeds): goals_total = 5, open_play_minutes = 10.00, open_play_pct_of_ticks = 94.50, shots_total = 23.33, ticks_simulated = 38121.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 1 | **1** |
| goals | 2 | 3 | **2.50** |
| offsides | 0.33 | 0.67 | **0.50** |
| passes_completed_pct | 87.46 | 86.45 | **86.95** |
| possession_pct | 51.93 | 48.07 | **50** |
| shots | 11.67 | 11.67 | **11.67** |
| shots_on_target | 5.67 | 5 | **5.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 11.67 | 11.67 | **11.67** |
| goals_per_shot | 0.20 | 0.25 | **0.23** |
| mean_distance_m | 10.00 | 9.81 | **9.90** |
| outside_box_pct | 40 | 34.19 | **37.09** |
| penalties | 0.33 | 0.33 | **0.33** |
| per_10min | 11.66 | 11.66 | **11.66** |
| sot_pct | 48.89 | 40.74 | **44.81** |
| xg | 2.94 | 2.78 | **2.86** |
| xg_per_10min | 2.94 | 2.78 | **2.86** |
| xg_per_shot | 0.25 | 0.24 | **0.25** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 177.0 | 199.3 | **188.1** |
| clearances_per_10min | 1.67 | 2.67 | **2.17** |
| completion.ground_pct | 89.18 | 91.21 | **90.19** |
| completion.lofted_pct | 56.35 | 73.85 | **65.10** |
| completion.switch_pct | 55.56 | 33.33 | **44.44** |
| completion.through_pct | 84.68 | 81.28 | **82.98** |
| completion_pct | 86.48 | 86.68 | **86.58** |
| forward_share_pct | 52.81 | 51.48 | **52.15** |
| ground_share_pct | 60.57 | 59.61 | **60.09** |
| intercepted_pct | 12.22 | 10.52 | **11.37** |
| lofted_share_pct | 3.83 | 4.26 | **4.05** |
| mean_length_m | 12.62 | 12.36 | **12.49** |
| restart_passes_per_10min | 10.66 | 5.67 | **8.16** |
| switch_share_pct | 1.71 | 0.98 | **1.35** |
| through_share_pct | 35.59 | 36.14 | **35.86** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 22.99 | 20.33 | **21.66** |
| interceptions_per_10min | 20.99 | 21.66 | **21.33** |
| tackle_attempts_per_10min | 29.99 | 29.66 | **29.83** |
| tackle_success_pct | 57.64 | 56.67 | **57.15** |
| tackles_won_per_10min | 16.99 | 16.66 | **16.83** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.30 | 0.32 | **0.31** |
| closing_down_median_s | 0.02 | 0.07 | **0.04** |
| closing_down_unpressed_pct | 46.05 | 43.80 | **44.92** |
| pressure_share_pct | 36.07 | 37.45 | **36.76** |
| receptions_per_10min | 218.3 | 198.6 | **208.4** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 11.57 | 13.06 | **12.31** |
| goals_within_10s_per_10min | 1.33 | 1.33 | **1.33** |
| high_turnovers_won_per_10min | 13.00 | 10.00 | **11.50** |
| shot_pct_of_high_turnovers | 38.76 | 38.33 | **38.54** |
| shots_within_10s_per_10min | 4.67 | 4.00 | **4.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 0.33 | **0.50** |
| blue_cards | 0 | 0.33 | **0.17** |
| fouls | 1 | 1 | **1** |
| fouls.challenge_per_10min | 1.00 | 0.67 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0.33 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.00 | 1.00 | **1.00** |
| fouls_per_yellow | 2 | 1 | **1.50** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.33 | 0.33 | **0.33** |
| penalties_conceded | 0.33 | 0.33 | **0.33** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.33 | 0.67 | **0.50** |
| yellow_cards_per_10min | 0.33 | 0.67 | **0.50** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 18.00 | 22.66 | **20.33** |
| controlled_player_episodes_per_10min | 78.31 | 76.98 | **77.64** |
| episodes_per_10min | 107.6 | 107.6 | **107.6** |
| initiated_per_10min | 54.65 | 52.98 | **53.82** |
| off_ball_episodes_per_10min | 66.98 | 66.98 | **66.98** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 46.67 | 43.52 | **45.09** |
| catches | 1.67 | 2.67 | **2.17** |
| claims_non_save | 1.33 | 0.67 | **1** |
| dive.count | 5.33 | 7.33 | **6.33** |
| dive.down_max_ticks | 44 | 43 | **43.50** |
| dive.down_mean_ticks | 28.54 | 24.85 | **26.70** |
| dive.duration_max_ticks | 63.33 | 61 | **62.17** |
| dive.duration_mean_ticks | 44.96 | 36.05 | **40.50** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 4.76 | 17.78 | **11.27** |
| dive.live_ball_down.airborne_ticks_per_10min | 68.97 | 88.62 | **78.80** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 74.30 | 100.6 | **87.46** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 2.00 | 5.33 | **3.67** |
| dive.live_ball_down_ticks | 76.33 | 106 | **91.17** |
| dive.live_ball_down_ticks_per_10min | 76.30 | 105.9 | **91.12** |
| dive.per_10min | 5.33 | 7.33 | **6.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 88.26 | 74.69 | **81.47** |
| excursion_mean_s | 0.32 | 0.11 | **0.22** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 3 | 3.33 | **3.17** |
| goals_conceded | 3 | 2 | **2.50** |
| goals_conceded_gk_gt3m_off_line | 1.67 | 0.33 | **1** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.71 | 1.93 | **1.82** |
| hands.hold_mean_s | 1.62 | 1.50 | **1.56** |
| hands.holds | 2.33 | 3 | **2.67** |
| line_dist_at_conceded_shot_mean_m | 3.24 | 1.42 | **2.33** |
| line_dist_max_m | 6.10 | 5.43 | **5.77** |
| line_dist_mean_m | 3.10 | 3.09 | **3.09** |
| parries | 1.33 | 2 | **1.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.16 | 0.02 | **0.09** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 1.33 | 1 | **1.17** |
| rush_per_10min | 1.33 | 1.00 | **1.17** |
| saves | 3 | 5.33 | **4.17** |
| tips_over | 0 | 0.67 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.14 | 8.83 | **8.99** |
| attacking.anchor_dist_m.forward | 12.47 | 12.66 | **12.56** |
| attacking.anchor_dist_m.goalkeeper | 1.10 | 1.10 | **1.10** |
| attacking.anchor_dist_m.midfielder | 16.42 | 15.61 | **16.01** |
| attacking.anchor_dist_shape_m.defender | 5.17 | 4.89 | **5.03** |
| attacking.anchor_dist_shape_m.forward | 9.22 | 9.15 | **9.18** |
| attacking.anchor_dist_shape_m.midfielder | 10.61 | 9.45 | **10.03** |
| attacking.bbox_area_m2 | 356.6 | 355.8 | **356.2** |
| attacking.bbox_depth_m | 20.34 | 20.57 | **20.45** |
| attacking.bbox_width_m | 17.34 | 17.20 | **17.27** |
| attacking.length_m | 20.34 | 20.57 | **20.45** |
| attacking.nearest_mate_mean_m | 11.06 | 11.18 | **11.12** |
| attacking.nearest_mate_p10_m | 4.61 | 4.43 | **4.52** |
| attacking.pct_of_open_play | 51.04 | 48.96 | **50** |
| attacking.stretch_m | 9.85 | 9.95 | **9.90** |
| attacking.width_m | 17.34 | 17.20 | **17.27** |
| defending.anchor_dist_m.defender | 8.45 | 7.88 | **8.17** |
| defending.anchor_dist_m.forward | 15.48 | 15.37 | **15.43** |
| defending.anchor_dist_m.goalkeeper | 1.31 | 1.27 | **1.29** |
| defending.anchor_dist_m.midfielder | 15.27 | 13.62 | **14.44** |
| defending.anchor_dist_shape_m.defender | 7.59 | 7.45 | **7.52** |
| defending.anchor_dist_shape_m.forward | 8.98 | 8.99 | **8.98** |
| defending.anchor_dist_shape_m.midfielder | 9.10 | 7.35 | **8.22** |
| defending.bbox_area_m2 | 262.0 | 274.9 | **268.4** |
| defending.bbox_depth_m | 15.82 | 15.99 | **15.91** |
| defending.bbox_width_m | 16.45 | 16.72 | **16.59** |
| defending.length_m | 15.82 | 15.99 | **15.91** |
| defending.line_x_std_m | 4.62 | 4.70 | **4.66** |
| defending.line_x_variance_m2 | 32.66 | 32.16 | **32.41** |
| defending.nearest_mate_mean_m | 9.77 | 10.10 | **9.93** |
| defending.nearest_mate_p10_m | 4.92 | 5.18 | **5.05** |
| defending.pct_of_open_play | 48.96 | 51.04 | **50** |
| defending.pct_outfield_behind_ball | 62.68 | 64.16 | **63.42** |
| defending.stretch_m | 8.37 | 8.48 | **8.42** |
| defending.swarm2_pct | 0.12 | 0.13 | **0.12** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.45 | 16.72 | **16.59** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 38.99 | 36.66 | **37.82** |
| counterpress_pct | 46.21 | 51.54 | **48.88** |
| forward_recovery_speed_mps_0_5s | 5.81 | 6.00 | **5.91** |
| forward_sprint_share_0_5s | 49.17 | 51.91 | **50.54** |
| forward_sprint_share_0_5s_7mps | 37.43 | 40.40 | **38.91** |
| forwards_staying_high_mean | 0.82 | 0.73 | **0.78** |
| in_shape_at_turnover_pct | 38.19 | 32.69 | **35.44** |
| mid_recovery_speed_mps_0_5s | 6.08 | 6.01 | **6.05** |
| mid_sprint_share_0_5s | 53.98 | 50.62 | **52.30** |
| mid_sprint_share_0_5s_7mps | 42.93 | 39.42 | **41.18** |
| outfield_stamina_end_permille | 993.7 | 994 | **993.8** |
| pct_outfield_behind_ball_at_3s | 60.26 | 60.80 | **60.53** |
| pct_outfield_behind_ball_at_6s | 68.71 | 62.16 | **65.44** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 10.27 | 16.20 | **13.24** |
| time_to_shape_s | 0.89 | 1.25 | **1.07** |
| time_to_shape_static_capped_pct | 1.19 | 0 | **0.60** |
| time_to_shape_static_excluded_pct | 27.33 | 31.84 | **29.59** |
| time_to_shape_static_s | 1.11 | 1.14 | **1.13** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 25.04 | 22.84 | **23.94** |
| cluster_pct | 2.22 | 1.00 | **1.61** |
| depth_m | 20.27 | 20.19 | **20.23** |
| forward_options_mean | 0.21 | 0.20 | **0.21** |
| nearest_option_dist_m | 12.46 | 12.98 | **12.72** |
| open_options_mean | 1.22 | 1.18 | **1.20** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 58.74 | 58.26 | **58.50** |
| passes_completed_tracked | 148.7 | 167.3 | **158** |
| release_pass_completed_pct | 65.33 | 62.75 | **64.04** |
| releases_per_10min | 20.33 | 31.33 | **25.83** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 5.33 | 7.00 | **6.16** |
| ticks_with_le1_option_pct | 55.80 | 59.50 | **57.65** |
| width_m | 17.35 | 17.26 | **17.31** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.13 | 12.30 | **12.22** |
| accel_gt10_pct | 45.18 | 45.52 | **45.35** |
| accel_mean_mps2 | 12.03 | 12.20 | **12.12** |
| class_time_pct.0 | 12.50 | 12.01 | **12.25** |
| class_time_pct.1 | 7.73 | 7.82 | **7.78** |
| class_time_pct.2 | 61.09 | 61.28 | **61.19** |
| class_time_pct.3 | 18.68 | 18.88 | **18.78** |
| dspeed_max_mps_per_tick | 6.86 | 6.91 | **6.88** |
| heading_change_p95_deg_per_tick_gt3mps | 4.52 | 4.59 | **4.56** |
| heading_change_pct.0_10 | 97.99 | 97.86 | **97.92** |
| heading_change_pct.10_45 | 2.00 | 2.13 | **2.06** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 13.22 | 13.55 | **13.38** |
| lateral_accel_mean_mps2 | 8.09 | 8.28 | **8.19** |
| reversals_per_player_min | 0.02 | 0.03 | **0.03** |
| side_flips_by_class.0_per_player_min | 105.0 | 111.6 | **108.3** |
| side_flips_by_class.0_share_pct | 42.55 | 43.08 | **42.82** |
| side_flips_by_class.1_per_player_min | 27.58 | 25.45 | **26.51** |
| side_flips_by_class.1_share_pct | 6.94 | 6.37 | **6.66** |
| side_flips_by_class.2_per_player_min | 20.60 | 20.43 | **20.52** |
| side_flips_by_class.2_share_pct | 40.79 | 40.31 | **40.55** |
| side_flips_by_class.3_per_player_min | 16.02 | 16.79 | **16.41** |
| side_flips_by_class.3_share_pct | 9.73 | 10.23 | **9.98** |
| side_flips_cause.desired_per_player_min | 14.74 | 14.79 | **14.77** |
| side_flips_cause.filter_per_player_min | 13.41 | 13.05 | **13.23** |
| side_flips_cause.limiter_per_player_min | 1.11 | 1.51 | **1.31** |
| side_flips_cause.sampler_per_player_min | 1.58 | 1.71 | **1.65** |
| side_flips_per_player_min | 30.85 | 31.07 | **30.96** |
| side_flips_schmitt_per_player_min | 43.63 | 42.60 | **43.12** |
| side_flips_speed_ge3_per_player_min | 40.36 | 40.69 | **40.53** |
| side_flips_speed_lt3_per_player_min | 12.96 | 12.86 | **12.91** |
| speed_oscillation_pct | 5.10 | 5.09 | **5.09** |
| turn_rate_mean_deg_per_s | 107.7 | 109.4 | **108.5** |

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
| correction_vel_corrected_p50_mps | 0.45 | 0.45 | **0.45** |
| correction_vel_corrected_p99_mps | 12.52 | 12.47 | **12.50** |
| correction_vel_corrected_pct | 0.10 | 0.10 | **0.10** |
| correction_vel_max_mps | 13.06 | 13.38 | **13.22** |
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
| cruise_over72_pct | 29.69 | 29.98 | **29.83** |
| dual_chaser_pct_of_loose | 17.10 | 17.00 | **17.05** |
| dual_chaser_ticks_per_min | 311.1 | 309.0 | **310.1** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.03 | 0.03 | **0.03** |
| max_simultaneous_chasers | 3.33 | 3.67 | **3.50** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4 | 8.67 | **6.33** |
| headers_clear | 0.33 | 1.33 | **0.83** |
| headers_pass | 0.67 | 3.67 | **2.17** |
| headers_shot | 3 | 3.67 | **3.33** |
| jumps_gk | 6.33 | 6.67 | **6.50** |
| jumps_outfield | 12.67 | 15 | **13.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.45 | 15.91 | 31-46 |
| width_m | 17.27 | 16.59 | 35-48 |
| stretch_m | 9.90 | 8.42 | 7-16 |
| nearest_mate_mean_m | 11.12 | 9.93 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.52 | 5.05 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 world_class vs professional (10 min x 3 seeds from 7)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 7 --minutes 10 --home-difficulty world_class --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 7 | `05a0b3144ceedb7b` | |
| 8 | `b9a248d82fcbc70d` | |
| 9 | `7113f78bf99fd489` | |

Match meta (mean over seeds): goals_total = 5.33, open_play_minutes = 10.01, open_play_pct_of_ticks = 93.58, shots_total = 20.67, ticks_simulated = 38544.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 0.67 | **0.67** |
| goals | 4 | 1.33 | **2.67** |
| offsides | 0.33 | 0.67 | **0.50** |
| passes_completed_pct | 84.81 | 84.93 | **84.87** |
| possession_pct | 48.79 | 51.21 | **50** |
| shots | 13 | 7.67 | **10.33** |
| shots_on_target | 8.33 | 5.67 | **7** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 13 | 7.67 | **10.33** |
| goals_per_shot | 0.27 | 0.14 | **0.21** |
| mean_distance_m | 9.95 | 11.00 | **10.48** |
| outside_box_pct | 35.70 | 53.52 | **44.61** |
| penalties | 0 | 0 | **0** |
| per_10min | 12.99 | 7.65 | **10.32** |
| sot_pct | 64.30 | 79.26 | **71.78** |
| xg | 3.01 | 1.70 | **2.35** |
| xg_per_10min | 3.01 | 1.69 | **2.35** |
| xg_per_shot | 0.23 | 0.21 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 207.7 | 183.0 | **195.4** |
| clearances_per_10min | 4.99 | 2.33 | **3.66** |
| completion.ground_pct | 89.14 | 89.13 | **89.14** |
| completion.lofted_pct | 22.22 | 42.22 | **32.22** |
| completion.switch_pct | 29.17 | 66.67 | **47.92** |
| completion.through_pct | 82.84 | 83.18 | **83.01** |
| completion_pct | 84.33 | 84.44 | **84.39** |
| forward_share_pct | 49.07 | 48.68 | **48.88** |
| ground_share_pct | 60.58 | 53.93 | **57.25** |
| intercepted_pct | 11.52 | 13.53 | **12.53** |
| lofted_share_pct | 4.26 | 4.87 | **4.56** |
| mean_length_m | 12.24 | 12.40 | **12.32** |
| restart_passes_per_10min | 7.65 | 17.32 | **12.49** |
| switch_share_pct | 2.36 | 1.07 | **1.72** |
| through_share_pct | 35.17 | 41.21 | **38.19** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 26.30 | 20.29 | **23.29** |
| interceptions_per_10min | 24.63 | 23.62 | **24.13** |
| tackle_attempts_per_10min | 40.27 | 24.30 | **32.28** |
| tackle_success_pct | 67.60 | 63.93 | **65.77** |
| tackles_won_per_10min | 27.28 | 15.31 | **21.30** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.35 | 0.26 | **0.30** |
| closing_down_median_s | 0.13 | 0.04 | **0.09** |
| closing_down_unpressed_pct | 42.59 | 47.99 | **45.29** |
| pressure_share_pct | 34.27 | 31.37 | **32.82** |
| receptions_per_10min | 212.0 | 234.7 | **223.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 8.28 | 6.83 | **7.55** |
| goals_within_10s_per_10min | 1.00 | 1.00 | **1.00** |
| high_turnovers_won_per_10min | 13.31 | 13.31 | **13.31** |
| shot_pct_of_high_turnovers | 32.91 | 19.06 | **25.99** |
| shots_within_10s_per_10min | 4.66 | 2.66 | **3.66** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 0.33 | **0.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 0.67 | **0.67** |
| fouls.challenge_per_10min | 0.67 | 0.33 | **0.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.33 | **0.17** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 0.67 | **0.67** |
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
| carrier_episodes_per_10min | 17.97 | 24.62 | **21.30** |
| controlled_player_episodes_per_10min | 76.87 | 81.20 | **79.03** |
| episodes_per_10min | 111.8 | 111.8 | **111.8** |
| initiated_per_10min | 61.89 | 49.92 | **55.91** |
| off_ball_episodes_per_10min | 69.21 | 69.21 | **69.21** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 56.67 | 50 | **53.33** |
| catches | 3 | 3 | **3** |
| claims_non_save | 0.33 | 0 | **0.17** |
| dive.count | 5 | 7.33 | **6.17** |
| dive.down_max_ticks | 41 | 53.67 | **47.33** |
| dive.down_mean_ticks | 21.43 | 24.95 | **23.19** |
| dive.duration_max_ticks | 57.33 | 82 | **69.67** |
| dive.duration_mean_ticks | 35.32 | 36.64 | **35.98** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 0 | 15 | **7.50** |
| dive.live_ball_down.airborne_ticks_per_10min | 60.57 | 69.54 | **65.06** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 66.88 | 74.86 | **70.87** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 14.99 | 18.60 | **16.80** |
| dive.live_ball_down_ticks | 82 | 93.67 | **87.83** |
| dive.live_ball_down_ticks_per_10min | 81.87 | 93.46 | **87.67** |
| dive.per_10min | 4.99 | 7.32 | **6.16** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 68.88 | 76.41 | **72.65** |
| excursion_mean_s | 0.19 | 0.07 | **0.13** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 3.33 | 3 | **3.17** |
| goals_conceded | 1.33 | 4 | **2.67** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 1 | **0.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.84 | 2.09 | **1.97** |
| hands.hold_mean_s | 1.55 | 1.66 | **1.60** |
| hands.holds | 3 | 3 | **3** |
| line_dist_at_conceded_shot_mean_m | 1.95 | 1.86 | **1.91** |
| line_dist_max_m | 5.81 | 5.39 | **5.60** |
| line_dist_mean_m | 3.08 | 3.09 | **3.09** |
| parries | 2 | 3 | **2.50** |
| parry_central_rest_pct | 0 | 6.67 | **3.33** |
| pct_outside_6yd | 0.06 | 0.01 | **0.03** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 1 | 0.33 | **0.67** |
| rush_per_10min | 1.00 | 0.33 | **0.67** |
| saves | 5.33 | 6 | **5.67** |
| tips_over | 0.33 | 0 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.43 | 10.00 | **9.21** |
| attacking.anchor_dist_m.forward | 13.14 | 12.59 | **12.87** |
| attacking.anchor_dist_m.goalkeeper | 1.12 | 1.14 | **1.13** |
| attacking.anchor_dist_m.midfielder | 15.06 | 16.56 | **15.81** |
| attacking.anchor_dist_shape_m.defender | 5.22 | 6.22 | **5.72** |
| attacking.anchor_dist_shape_m.forward | 9.47 | 9.96 | **9.71** |
| attacking.anchor_dist_shape_m.midfielder | 9.64 | 11.06 | **10.35** |
| attacking.bbox_area_m2 | 336.6 | 328.5 | **332.6** |
| attacking.bbox_depth_m | 19.64 | 19.00 | **19.32** |
| attacking.bbox_width_m | 16.73 | 16.72 | **16.73** |
| attacking.length_m | 19.64 | 19.00 | **19.32** |
| attacking.nearest_mate_mean_m | 10.66 | 10.61 | **10.64** |
| attacking.nearest_mate_p10_m | 4.03 | 4.26 | **4.14** |
| attacking.pct_of_open_play | 52.03 | 47.97 | **50** |
| attacking.stretch_m | 9.51 | 9.35 | **9.43** |
| attacking.width_m | 16.73 | 16.72 | **16.73** |
| defending.anchor_dist_m.defender | 8.34 | 8.82 | **8.58** |
| defending.anchor_dist_m.forward | 16.48 | 13.88 | **15.18** |
| defending.anchor_dist_m.goalkeeper | 1.41 | 1.32 | **1.37** |
| defending.anchor_dist_m.midfielder | 14.20 | 15.17 | **14.69** |
| defending.anchor_dist_shape_m.defender | 8.66 | 7.44 | **8.05** |
| defending.anchor_dist_shape_m.forward | 10.09 | 9.08 | **9.59** |
| defending.anchor_dist_shape_m.midfielder | 8.60 | 10.12 | **9.36** |
| defending.bbox_area_m2 | 259.5 | 266.4 | **263.0** |
| defending.bbox_depth_m | 15.23 | 16.43 | **15.83** |
| defending.bbox_width_m | 16.19 | 16.06 | **16.13** |
| defending.length_m | 15.23 | 16.43 | **15.83** |
| defending.line_x_std_m | 4.53 | 4.85 | **4.69** |
| defending.line_x_variance_m2 | 32.45 | 32.86 | **32.65** |
| defending.nearest_mate_mean_m | 9.29 | 9.82 | **9.55** |
| defending.nearest_mate_p10_m | 3.35 | 5.06 | **4.21** |
| defending.pct_of_open_play | 47.97 | 52.03 | **50** |
| defending.pct_outfield_behind_ball | 62.78 | 65.52 | **64.15** |
| defending.stretch_m | 8.17 | 8.40 | **8.28** |
| defending.swarm2_pct | 2.54 | 0.24 | **1.39** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.19 | 16.06 | **16.13** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 37.93 | 51.58 | **44.76** |
| counterpress_pct | 65.15 | 44.70 | **54.92** |
| forward_recovery_speed_mps_0_5s | 6.09 | 5.96 | **6.03** |
| forward_sprint_share_0_5s | 53.29 | 50.58 | **51.93** |
| forward_sprint_share_0_5s_7mps | 41.15 | 38.22 | **39.69** |
| forwards_staying_high_mean | 0.85 | 0.83 | **0.84** |
| in_shape_at_turnover_pct | 43.87 | 40.10 | **41.98** |
| mid_recovery_speed_mps_0_5s | 6.18 | 6.09 | **6.14** |
| mid_sprint_share_0_5s | 55.52 | 53.32 | **54.42** |
| mid_sprint_share_0_5s_7mps | 44.80 | 42.70 | **43.75** |
| outfield_stamina_end_permille | 961.4 | 981.3 | **971.4** |
| pct_outfield_behind_ball_at_3s | 65.08 | 65.73 | **65.40** |
| pct_outfield_behind_ball_at_6s | 61.72 | 61.45 | **61.59** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 21.40 | 14.71 | **18.06** |
| time_to_shape_s | 0.95 | 0.90 | **0.93** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 37.38 | 29.52 | **33.45** |
| time_to_shape_static_s | 0.89 | 0.74 | **0.82** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.16 | 23.18 | **22.67** |
| cluster_pct | 4.00 | 3.90 | **3.95** |
| depth_m | 19.90 | 18.92 | **19.41** |
| forward_options_mean | 0.25 | 0.14 | **0.20** |
| nearest_option_dist_m | 12.67 | 12.62 | **12.64** |
| open_options_mean | 1.24 | 1.27 | **1.26** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 59.19 | 63.31 | **61.25** |
| passes_completed_tracked | 173.7 | 151.3 | **162.5** |
| release_pass_completed_pct | 62.09 | 67.20 | **64.65** |
| releases_per_10min | 31.62 | 31.30 | **31.46** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 5.32 | 1.66 | **3.49** |
| ticks_with_le1_option_pct | 56.47 | 55.60 | **56.03** |
| width_m | 16.47 | 16.81 | **16.64** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.91 | 12.65 | **12.78** |
| accel_gt10_pct | 48.75 | 47.11 | **47.93** |
| accel_mean_mps2 | 12.83 | 12.51 | **12.67** |
| class_time_pct.0 | 12.68 | 12.75 | **12.71** |
| class_time_pct.1 | 9.03 | 7.36 | **8.19** |
| class_time_pct.2 | 60.93 | 61.47 | **61.20** |
| class_time_pct.3 | 17.37 | 18.42 | **17.90** |
| dspeed_max_mps_per_tick | 6.50 | 6.53 | **6.52** |
| heading_change_p95_deg_per_tick_gt3mps | 4.59 | 4.52 | **4.56** |
| heading_change_pct.0_10 | 97.96 | 98.06 | **98.01** |
| heading_change_pct.10_45 | 2.03 | 1.93 | **1.98** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 14.81 | 13.22 | **14.01** |
| lateral_accel_mean_mps2 | 8.51 | 8.37 | **8.44** |
| reversals_per_player_min | 0.01 | 0.02 | **0.02** |
| side_flips_by_class.0_per_player_min | 109.7 | 102.1 | **105.9** |
| side_flips_by_class.0_share_pct | 40.54 | 41.72 | **41.13** |
| side_flips_by_class.1_per_player_min | 31.98 | 27.58 | **29.78** |
| side_flips_by_class.1_share_pct | 8.45 | 6.49 | **7.47** |
| side_flips_by_class.2_per_player_min | 23.61 | 21.07 | **22.34** |
| side_flips_by_class.2_share_pct | 42.06 | 41.59 | **41.83** |
| side_flips_by_class.3_per_player_min | 17.60 | 17.33 | **17.47** |
| side_flips_by_class.3_share_pct | 8.95 | 10.20 | **9.57** |
| side_flips_cause.desired_per_player_min | 15.37 | 14.02 | **14.70** |
| side_flips_cause.filter_per_player_min | 15.39 | 13.90 | **14.65** |
| side_flips_cause.limiter_per_player_min | 1.51 | 1.25 | **1.38** |
| side_flips_cause.sampler_per_player_min | 1.96 | 1.98 | **1.97** |
| side_flips_per_player_min | 34.23 | 31.15 | **32.69** |
| side_flips_schmitt_per_player_min | 45.77 | 44.51 | **45.14** |
| side_flips_speed_ge3_per_player_min | 44.08 | 39.88 | **41.98** |
| side_flips_speed_lt3_per_player_min | 13.68 | 13.33 | **13.51** |
| speed_oscillation_pct | 5.19 | 5.16 | **5.18** |
| turn_rate_mean_deg_per_s | 109.7 | 107.8 | **108.8** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.15 | 0.15 | **0.15** |
| any.depth_mean_m | 0.12 | 0.12 | **0.12** |
| any.events_per_min | 0.07 | 0.07 | **0.07** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.10 | 0.10 | **0.10** |
| any.ticks_per_min | 0.10 | 0.10 | **0.10** |
| correction_vel_corrected_p50_mps | 0.41 | 0.44 | **0.42** |
| correction_vel_corrected_p99_mps | 12.52 | 13.33 | **12.92** |
| correction_vel_corrected_pct | 0.09 | 0.09 | **0.09** |
| correction_vel_max_mps | 12.76 | 13.60 | **13.18** |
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
| teammate.depth_mean_m | 0.07 | 0.05 | **0.06** |
| teammate.events_per_min | 0.03 | 0.03 | **0.03** |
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
| depth.max_cm | 14.67 | 14.67 | **14.67** |
| depth.mean_cm | 17.98 | 17.98 | **17.98** |
| depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.67 | 0.67 | **0.67** |
| depth.ticks_gt5cm_per_10min | 1.00 | 1.00 | **1.00** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 33.99 | 31.92 | **32.96** |
| dual_chaser_pct_of_loose | 19.95 | 17.24 | **18.60** |
| dual_chaser_ticks_per_min | 380.7 | 329.4 | **355.1** |
| engagers3_pct_of_carrier_ticks | 0.09 | 0 | **0.05** |
| engagers3_ticks_per_min | 0.80 | 0 | **0.40** |
| mark_steal_per_defender_min | 0.04 | 0.11 | **0.07** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 6 | 4.33 | **5.17** |
| headers_clear | 2 | 0.67 | **1.33** |
| headers_pass | 2.67 | 1.67 | **2.17** |
| headers_shot | 1.33 | 2 | **1.67** |
| jumps_gk | 5.33 | 5.67 | **5.50** |
| jumps_outfield | 12.67 | 11.33 | **12** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.32 | 15.83 | 31-46 |
| width_m | 16.73 | 16.13 | 35-48 |
| stretch_m | 9.43 | 8.28 | 7-16 |
| nearest_mate_mean_m | 10.64 | 9.55 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.14 | 4.21 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs world_class (10 min x 3 seeds from 7)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 7 --minutes 10 --home-difficulty professional --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 7 | `81ff027c497b076c` | |
| 8 | `9139f3ff58f95e48` | |
| 9 | `62471ec6074126ab` | |

Match meta (mean over seeds): goals_total = 4.67, open_play_minutes = 10.01, open_play_pct_of_ticks = 94.56, shots_total = 19, ticks_simulated = 38127.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 2 | **1.33** |
| goals | 0.67 | 4 | **2.33** |
| offsides | 1 | 1 | **1** |
| passes_completed_pct | 87.89 | 86.48 | **87.18** |
| possession_pct | 50.43 | 49.57 | **50** |
| shots | 5.67 | 13.33 | **9.50** |
| shots_on_target | 3.67 | 7.67 | **5.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5.67 | 13.33 | **9.50** |
| goals_per_shot | 0.13 | 0.31 | **0.22** |
| mean_distance_m | 10.14 | 10.24 | **10.19** |
| outside_box_pct | 36.67 | 34.16 | **35.41** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 5.66 | 13.31 | **9.49** |
| sot_pct | 50 | 57.71 | **53.85** |
| xg | 1.45 | 3.03 | **2.24** |
| xg_per_10min | 1.45 | 3.03 | **2.24** |
| xg_per_shot | 0.26 | 0.23 | **0.25** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 208.4 | 222.7 | **215.5** |
| clearances_per_10min | 2.00 | 2.00 | **2.00** |
| completion.ground_pct | 90.45 | 91.64 | **91.04** |
| completion.lofted_pct | 23.33 | 45.45 | **34.39** |
| completion.switch_pct | 41.67 | 88.89 | **65.28** |
| completion.through_pct | 86.69 | 83.23 | **84.96** |
| completion_pct | 86.71 | 86.90 | **86.80** |
| forward_share_pct | 51.30 | 49.59 | **50.45** |
| ground_share_pct | 56.01 | 62.28 | **59.15** |
| intercepted_pct | 11.27 | 10.35 | **10.81** |
| lofted_share_pct | 3.52 | 4.36 | **3.94** |
| mean_length_m | 12.38 | 12.25 | **12.31** |
| restart_passes_per_10min | 13.32 | 5.32 | **9.32** |
| switch_share_pct | 1.31 | 1.06 | **1.18** |
| through_share_pct | 40.46 | 33.35 | **36.91** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 20.63 | 21.31 | **20.97** |
| interceptions_per_10min | 23.29 | 23.30 | **23.29** |
| tackle_attempts_per_10min | 22.31 | 42.28 | **32.29** |
| tackle_success_pct | 63.39 | 71.65 | **67.52** |
| tackles_won_per_10min | 14.32 | 29.96 | **22.14** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.22 | 0.31 | **0.27** |
| closing_down_median_s | 0.01 | 0.12 | **0.06** |
| closing_down_unpressed_pct | 49.98 | 43.14 | **46.56** |
| pressure_share_pct | 35.24 | 34.40 | **34.82** |
| receptions_per_10min | 246.0 | 235.4 | **240.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 17.46 | **8.73** |
| goals_within_10s_per_10min | 0 | 2.33 | **1.17** |
| high_turnovers_won_per_10min | 9.66 | 14.31 | **11.98** |
| shot_pct_of_high_turnovers | 16.06 | 35.26 | **25.66** |
| shots_within_10s_per_10min | 2 | 5.66 | **3.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.67 | 0.67 | **1.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 2 | **1.33** |
| fouls.challenge_per_10min | 0.67 | 2.00 | **1.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 2.00 | **1.33** |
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
| carrier_episodes_per_10min | 29.29 | 16.98 | **23.14** |
| controlled_player_episodes_per_10min | 80.56 | 73.91 | **77.23** |
| episodes_per_10min | 116.5 | 116.5 | **116.5** |
| initiated_per_10min | 45.61 | 70.89 | **58.25** |
| off_ball_episodes_per_10min | 70.24 | 70.24 | **70.24** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 30.56 | 21.43 | **25.99** |
| catches | 1.33 | 1 | **1.17** |
| claims_non_save | 0.67 | 0.67 | **0.67** |
| dive.count | 8.67 | 3 | **5.83** |
| dive.down_max_ticks | 39.67 | 20 | **29.83** |
| dive.down_mean_ticks | 20.88 | 17.57 | **19.23** |
| dive.duration_max_ticks | 53.33 | 31 | **42.17** |
| dive.duration_mean_ticks | 30.52 | 27.43 | **28.97** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 18.47 | 0 | **9.23** |
| dive.live_ball_down.airborne_ticks_per_10min | 94.85 | 53 | **73.93** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 107.8 | 55.33 | **81.57** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 26.28 | 25 | **25.64** |
| dive.live_ball_down_ticks | 134.3 | 80.33 | **107.3** |
| dive.live_ball_down_ticks_per_10min | 134.1 | 80.33 | **107.2** |
| dive.per_10min | 8.65 | 3 | **5.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 61.90 | 54.86 | **58.38** |
| excursion_mean_s | 0.20 | 0.25 | **0.22** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 2 | 1.67 | **1.83** |
| goals_conceded | 4 | 0.67 | **2.33** |
| goals_conceded_gk_gt3m_off_line | 1.67 | 0.33 | **1** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.70 | 0.87 | **1.29** |
| hands.hold_mean_s | 1.43 | 1.82 | **1.63** |
| hands.holds | 1.67 | 1 | **1.33** |
| line_dist_at_conceded_shot_mean_m | 2.91 | 0.78 | **1.84** |
| line_dist_max_m | 5.46 | 5.94 | **5.70** |
| line_dist_mean_m | 3.10 | 3.12 | **3.11** |
| parries | 3 | 2 | **2.50** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.07 | 0.06 | **0.06** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0.33 | **0.33** |
| rush_count | 1.33 | 1 | **1.17** |
| rush_per_10min | 1.33 | 1 | **1.17** |
| saves | 4.33 | 3 | **3.67** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.06 | 8.73 | **8.89** |
| attacking.anchor_dist_m.forward | 11.92 | 12.84 | **12.38** |
| attacking.anchor_dist_m.goalkeeper | 1.11 | 1.11 | **1.11** |
| attacking.anchor_dist_m.midfielder | 15.68 | 16.05 | **15.87** |
| attacking.anchor_dist_shape_m.defender | 5.05 | 5.08 | **5.07** |
| attacking.anchor_dist_shape_m.forward | 9.41 | 9.10 | **9.25** |
| attacking.anchor_dist_shape_m.midfielder | 10.24 | 10.53 | **10.39** |
| attacking.bbox_area_m2 | 328.7 | 330.1 | **329.4** |
| attacking.bbox_depth_m | 19.49 | 19.81 | **19.65** |
| attacking.bbox_width_m | 16.58 | 16.22 | **16.40** |
| attacking.length_m | 19.49 | 19.81 | **19.65** |
| attacking.nearest_mate_mean_m | 10.59 | 10.61 | **10.60** |
| attacking.nearest_mate_p10_m | 4.17 | 4.07 | **4.12** |
| attacking.pct_of_open_play | 49.13 | 50.87 | **50** |
| attacking.stretch_m | 9.45 | 9.42 | **9.43** |
| attacking.width_m | 16.58 | 16.22 | **16.40** |
| defending.anchor_dist_m.defender | 8.18 | 7.40 | **7.79** |
| defending.anchor_dist_m.forward | 14.90 | 15.96 | **15.43** |
| defending.anchor_dist_m.goalkeeper | 1.29 | 1.34 | **1.31** |
| defending.anchor_dist_m.midfielder | 14.74 | 14.03 | **14.39** |
| defending.anchor_dist_shape_m.defender | 7.38 | 8.04 | **7.71** |
| defending.anchor_dist_shape_m.forward | 9.42 | 9.85 | **9.63** |
| defending.anchor_dist_shape_m.midfielder | 9.11 | 8.51 | **8.81** |
| defending.bbox_area_m2 | 254.2 | 252.3 | **253.2** |
| defending.bbox_depth_m | 15.48 | 15.18 | **15.33** |
| defending.bbox_width_m | 16.18 | 15.86 | **16.02** |
| defending.length_m | 15.48 | 15.18 | **15.33** |
| defending.line_x_std_m | 4.79 | 4.48 | **4.63** |
| defending.line_x_variance_m2 | 33.27 | 31.22 | **32.25** |
| defending.nearest_mate_mean_m | 9.59 | 9.32 | **9.46** |
| defending.nearest_mate_p10_m | 4.99 | 3.57 | **4.28** |
| defending.pct_of_open_play | 50.87 | 49.13 | **50** |
| defending.pct_outfield_behind_ball | 64.38 | 65.94 | **65.16** |
| defending.stretch_m | 8.16 | 8.03 | **8.10** |
| defending.swarm2_pct | 0.21 | 3.26 | **1.73** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.18 | 15.86 | **16.02** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 46.93 | 36.94 | **41.94** |
| counterpress_pct | 46.10 | 54.42 | **50.26** |
| forward_recovery_speed_mps_0_5s | 5.82 | 5.99 | **5.90** |
| forward_sprint_share_0_5s | 47.75 | 50.20 | **48.97** |
| forward_sprint_share_0_5s_7mps | 36.00 | 38.60 | **37.30** |
| forwards_staying_high_mean | 0.83 | 0.75 | **0.79** |
| in_shape_at_turnover_pct | 41.31 | 48.41 | **44.86** |
| mid_recovery_speed_mps_0_5s | 5.91 | 6.14 | **6.03** |
| mid_sprint_share_0_5s | 50.13 | 54.39 | **52.26** |
| mid_sprint_share_0_5s_7mps | 39.21 | 42.99 | **41.10** |
| outfield_stamina_end_permille | 976.8 | 958 | **967.4** |
| pct_outfield_behind_ball_at_3s | 66.56 | 59.53 | **63.05** |
| pct_outfield_behind_ball_at_6s | 61.79 | 61.69 | **61.74** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 16.38 | 14.36 | **15.37** |
| time_to_shape_s | 0.91 | 0.80 | **0.86** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 29.90 | 29.47 | **29.69** |
| time_to_shape_static_s | 0.95 | 0.96 | **0.95** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.92 | 22.56 | **22.74** |
| cluster_pct | 3.16 | 3.14 | **3.15** |
| depth_m | 19.66 | 19.93 | **19.80** |
| forward_options_mean | 0.21 | 0.22 | **0.22** |
| nearest_option_dist_m | 12.77 | 12.53 | **12.65** |
| open_options_mean | 1.21 | 1.23 | **1.22** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 58.35 | 66.67 | **62.51** |
| passes_completed_tracked | 178.3 | 190 | **184.2** |
| release_pass_completed_pct | 72.75 | 63.40 | **68.07** |
| releases_per_10min | 40.95 | 31.62 | **36.29** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 5.99 | 5.66 | **5.83** |
| ticks_with_le1_option_pct | 57.43 | 58.38 | **57.91** |
| width_m | 16.59 | 16.09 | **16.34** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.85 | 13.30 | **13.08** |
| accel_gt10_pct | 48.24 | 49.85 | **49.04** |
| accel_mean_mps2 | 12.71 | 13.21 | **12.96** |
| class_time_pct.0 | 12.61 | 12.71 | **12.66** |
| class_time_pct.1 | 7.75 | 8.93 | **8.34** |
| class_time_pct.2 | 60.36 | 60.39 | **60.37** |
| class_time_pct.3 | 19.29 | 17.97 | **18.63** |
| dspeed_max_mps_per_tick | 6.41 | 7.24 | **6.82** |
| heading_change_p95_deg_per_tick_gt3mps | 4.63 | 4.73 | **4.68** |
| heading_change_pct.0_10 | 97.91 | 97.79 | **97.85** |
| heading_change_pct.10_45 | 2.08 | 2.19 | **2.14** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 15.64 | 15.87 | **15.76** |
| lateral_accel_mean_mps2 | 8.57 | 8.83 | **8.70** |
| reversals_per_player_min | 0 | 0.03 | **0.01** |
| side_flips_by_class.0_per_player_min | 117.3 | 114.4 | **115.8** |
| side_flips_by_class.0_share_pct | 42.79 | 41.19 | **41.99** |
| side_flips_by_class.1_per_player_min | 28.40 | 34.63 | **31.51** |
| side_flips_by_class.1_share_pct | 6.37 | 8.74 | **7.56** |
| side_flips_by_class.2_per_player_min | 22.94 | 23.87 | **23.40** |
| side_flips_by_class.2_share_pct | 40.02 | 40.83 | **40.42** |
| side_flips_by_class.3_per_player_min | 19.40 | 18.15 | **18.78** |
| side_flips_by_class.3_share_pct | 10.82 | 9.24 | **10.03** |
| side_flips_cause.desired_per_player_min | 16.43 | 15.82 | **16.13** |
| side_flips_cause.filter_per_player_min | 15.04 | 15.29 | **15.16** |
| side_flips_cause.limiter_per_player_min | 1.12 | 1.75 | **1.43** |
| side_flips_cause.sampler_per_player_min | 1.99 | 2.47 | **2.23** |
| side_flips_per_player_min | 34.58 | 35.32 | **34.95** |
| side_flips_schmitt_per_player_min | 46.44 | 45.79 | **46.12** |
| side_flips_speed_ge3_per_player_min | 44.84 | 45.17 | **45.01** |
| side_flips_speed_lt3_per_player_min | 14.53 | 15.47 | **15.00** |
| speed_oscillation_pct | 5.18 | 5.42 | **5.30** |
| turn_rate_mean_deg_per_s | 113.2 | 114.7 | **114.0** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.15 | 0.15 | **0.15** |
| any.depth_mean_m | 0.12 | 0.12 | **0.12** |
| any.events_per_min | 0.10 | 0.10 | **0.10** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.10 | 0.10 | **0.10** |
| any.ticks_per_min | 0.13 | 0.13 | **0.13** |
| correction_vel_corrected_p50_mps | 0.41 | 0.39 | **0.40** |
| correction_vel_corrected_p99_mps | 12.79 | 12.63 | **12.71** |
| correction_vel_corrected_pct | 0.09 | 0.09 | **0.09** |
| correction_vel_max_mps | 13.58 | 12.74 | **13.16** |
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
| teammate.depth_max_m | 0.07 | 0.15 | **0.11** |
| teammate.depth_mean_m | 0.07 | 0.11 | **0.09** |
| teammate.events_per_min | 0.03 | 0.07 | **0.05** |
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
| depth.max_cm | 14.67 | 14.67 | **14.67** |
| depth.mean_cm | 18.47 | 18.47 | **18.47** |
| depth.restart_onset_episodes_per_10min | 1 | 1 | **1** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1 | 1 | **1** |
| depth.ticks_gt5cm_per_10min | 1 | 1 | **1** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 29.98 | 32.01 | **30.99** |
| dual_chaser_pct_of_loose | 17.62 | 20.42 | **19.02** |
| dual_chaser_ticks_per_min | 341.2 | 395.3 | **368.3** |
| engagers3_pct_of_carrier_ticks | 0.09 | 0.13 | **0.11** |
| engagers3_ticks_per_min | 0.70 | 1.03 | **0.87** |
| mark_steal_per_defender_min | 0.14 | 0.14 | **0.14** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4.67 | 4.33 | **4.50** |
| headers_clear | 2 | 0.33 | **1.17** |
| headers_pass | 1.33 | 1.33 | **1.33** |
| headers_shot | 1.33 | 2.67 | **2** |
| jumps_gk | 6.67 | 2.67 | **4.67** |
| jumps_outfield | 10.67 | 11 | **10.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.65 | 15.33 | 31-46 |
| width_m | 16.40 | 16.02 | 35-48 |
| stretch_m | 9.43 | 8.10 | 7-16 |
| nearest_mate_mean_m | 10.60 | 9.46 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.12 | 4.28 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 legendary vs world_class (10 min x 3 seeds from 7)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 7 --minutes 10 --home-difficulty legendary --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 7 | `04ad3858f4e7684d` | |
| 8 | `7a6c5ce5843e05dc` | |
| 9 | `48c2c005b76dcb85` | |

Match meta (mean over seeds): goals_total = 3, open_play_minutes = 10.01, open_play_pct_of_ticks = 95.48, shots_total = 15, ticks_simulated = 37752.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 1.33 | **1.17** |
| goals | 1 | 2 | **1.50** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 86.48 | 89.31 | **87.90** |
| possession_pct | 49.61 | 50.39 | **50** |
| shots | 8 | 7 | **7.50** |
| shots_on_target | 4 | 4.67 | **4.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 8 | 7 | **7.50** |
| goals_per_shot | 0.10 | 0.48 | **0.29** |
| mean_distance_m | 11.55 | 10.29 | **10.92** |
| outside_box_pct | 55.89 | 30.64 | **43.27** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 7.99 | 6.99 | **7.49** |
| sot_pct | 50.34 | 75.42 | **62.88** |
| xg | 1.64 | 1.40 | **1.52** |
| xg_per_10min | 1.64 | 1.40 | **1.52** |
| xg_per_shot | 0.19 | 0.21 | **0.20** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 236.1 | 208.1 | **222.1** |
| clearances_per_10min | 1.66 | 1.33 | **1.50** |
| completion.ground_pct | 89.76 | 92.84 | **91.30** |
| completion.lofted_pct | 58.57 | 13.33 | **35.95** |
| completion.switch_pct | 23.33 | 64.29 | **43.81** |
| completion.through_pct | 81.55 | 84.74 | **83.15** |
| completion_pct | 86.33 | 88.81 | **87.57** |
| forward_share_pct | 47.71 | 51.10 | **49.41** |
| ground_share_pct | 63.77 | 59.17 | **61.47** |
| intercepted_pct | 9.59 | 8.48 | **9.04** |
| lofted_share_pct | 2.54 | 1.30 | **1.92** |
| mean_length_m | 12.11 | 12.47 | **12.29** |
| restart_passes_per_10min | 9.99 | 11.65 | **10.82** |
| switch_share_pct | 1.12 | 1.44 | **1.28** |
| through_share_pct | 33.68 | 39.53 | **36.61** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 13.66 | 19.31 | **16.48** |
| interceptions_per_10min | 17.65 | 22.64 | **20.15** |
| tackle_attempts_per_10min | 47.28 | 34.30 | **40.79** |
| tackle_success_pct | 70.05 | 62.48 | **66.27** |
| tackles_won_per_10min | 32.97 | 21.65 | **27.31** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.31 | 0.29 | **0.30** |
| closing_down_median_s | 0.08 | 0.02 | **0.05** |
| closing_down_unpressed_pct | 48.36 | 52.69 | **50.53** |
| pressure_share_pct | 29.99 | 30.51 | **30.25** |
| receptions_per_10min | 237.8 | 258.4 | **248.1** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 4.17 | **2.08** |
| goals_within_10s_per_10min | 0 | 0.67 | **0.33** |
| high_turnovers_won_per_10min | 11.99 | 13.98 | **12.98** |
| shot_pct_of_high_turnovers | 20.79 | 12.38 | **16.59** |
| shots_within_10s_per_10min | 2.66 | 2.33 | **2.50** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 0.67 | **0.67** |
| blue_cards | 0 | 0.33 | **0.17** |
| fouls | 1 | 1.33 | **1.17** |
| fouls.challenge_per_10min | 0.67 | 1.33 | **1.00** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0 | **0.17** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.00 | 1.33 | **1.16** |
| fouls_per_yellow | NaN | 3 | **3** |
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
| carrier_episodes_per_10min | 23.31 | 24.31 | **23.81** |
| controlled_player_episodes_per_10min | 86.24 | 81.58 | **83.91** |
| episodes_per_10min | 120.2 | 120.2 | **120.2** |
| initiated_per_10min | 56.95 | 63.27 | **60.11** |
| off_ball_episodes_per_10min | 72.59 | 72.59 | **72.59** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 45 | 71.67 | **58.33** |
| catches | 1.67 | 3.33 | **2.50** |
| claims_non_save | 0.67 | 1.33 | **1** |
| dive.count | 4.33 | 4.33 | **4.33** |
| dive.down_max_ticks | 22.33 | 38.33 | **30.33** |
| dive.down_mean_ticks | 20.99 | 25.51 | **23.25** |
| dive.duration_max_ticks | 30 | 52 | **41** |
| dive.duration_mean_ticks | 31.56 | 34.08 | **32.82** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 19.05 | 0 | **9.52** |
| dive.live_ball_down.airborne_ticks_per_10min | 45.92 | 50.93 | **48.42** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 55.89 | 53.59 | **54.74** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 4.99 | 5.65 | **5.32** |
| dive.live_ball_down_ticks | 61 | 59.33 | **60.17** |
| dive.live_ball_down_ticks_per_10min | 60.88 | 59.24 | **60.06** |
| dive.per_10min | 4.33 | 4.33 | **4.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 60.92 | 69.86 | **65.39** |
| excursion_mean_s | 0.09 | 0.24 | **0.16** |
| excursions_gt1s_per_10min | 0 | 0.33 | **0.17** |
| gathers | 2.33 | 4.67 | **3.50** |
| goals_conceded | 2 | 1 | **1.50** |
| goals_conceded_gk_gt3m_off_line | 1 | 0.67 | **0.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.14 | 1.66 | **1.40** |
| hands.hold_mean_s | 1.36 | 1.14 | **1.25** |
| hands.holds | 2 | 4 | **3** |
| line_dist_at_conceded_shot_mean_m | 2.16 | 2.39 | **2.28** |
| line_dist_max_m | 5.32 | 5.94 | **5.63** |
| line_dist_mean_m | 3.13 | 3.10 | **3.11** |
| parries | 1.33 | 1.33 | **1.33** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.01 | 0.10 | **0.06** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.33 | 1.33 | **0.83** |
| rush_per_10min | 0.33 | 1.33 | **0.83** |
| saves | 3.67 | 4.67 | **4.17** |
| tips_over | 0.67 | 0 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.84 | 8.92 | **8.88** |
| attacking.anchor_dist_m.forward | 12.14 | 12.90 | **12.52** |
| attacking.anchor_dist_m.goalkeeper | 1.09 | 1.14 | **1.12** |
| attacking.anchor_dist_m.midfielder | 14.98 | 16.14 | **15.56** |
| attacking.anchor_dist_shape_m.defender | 5.55 | 5.89 | **5.72** |
| attacking.anchor_dist_shape_m.forward | 9.97 | 10.23 | **10.10** |
| attacking.anchor_dist_shape_m.midfielder | 9.60 | 11.41 | **10.51** |
| attacking.bbox_area_m2 | 325.7 | 300.4 | **313.0** |
| attacking.bbox_depth_m | 18.70 | 18.98 | **18.84** |
| attacking.bbox_width_m | 16.85 | 15.50 | **16.17** |
| attacking.length_m | 18.70 | 18.98 | **18.84** |
| attacking.nearest_mate_mean_m | 10.47 | 10.18 | **10.32** |
| attacking.nearest_mate_p10_m | 3.69 | 3.98 | **3.83** |
| attacking.pct_of_open_play | 52.10 | 47.90 | **50** |
| attacking.stretch_m | 9.28 | 9.10 | **9.19** |
| attacking.width_m | 16.85 | 15.50 | **16.17** |
| defending.anchor_dist_m.defender | 8.47 | 7.61 | **8.04** |
| defending.anchor_dist_m.forward | 14.31 | 15.14 | **14.72** |
| defending.anchor_dist_m.goalkeeper | 1.31 | 1.35 | **1.33** |
| defending.anchor_dist_m.midfielder | 13.06 | 14.74 | **13.90** |
| defending.anchor_dist_shape_m.defender | 7.91 | 8.03 | **7.97** |
| defending.anchor_dist_shape_m.forward | 10.02 | 9.74 | **9.88** |
| defending.anchor_dist_shape_m.midfielder | 8.45 | 10.24 | **9.35** |
| defending.bbox_area_m2 | 255.1 | 240.4 | **247.8** |
| defending.bbox_depth_m | 15.61 | 14.93 | **15.27** |
| defending.bbox_width_m | 15.67 | 15.51 | **15.59** |
| defending.length_m | 15.61 | 14.93 | **15.27** |
| defending.line_x_std_m | 4.54 | 4.29 | **4.41** |
| defending.line_x_variance_m2 | 30.13 | 27.67 | **28.90** |
| defending.nearest_mate_mean_m | 9.29 | 9.33 | **9.31** |
| defending.nearest_mate_p10_m | 3.31 | 4.11 | **3.71** |
| defending.pct_of_open_play | 47.90 | 52.10 | **50** |
| defending.pct_outfield_behind_ball | 67.66 | 67.53 | **67.59** |
| defending.stretch_m | 8.15 | 7.90 | **8.03** |
| defending.swarm2_pct | 2.27 | 1.84 | **2.05** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.67 | 15.51 | **15.59** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 42.62 | 45.95 | **44.29** |
| counterpress_pct | 61.40 | 54.18 | **57.79** |
| forward_recovery_speed_mps_0_5s | 6.02 | 5.99 | **6.01** |
| forward_sprint_share_0_5s | 51.51 | 50.63 | **51.07** |
| forward_sprint_share_0_5s_7mps | 39.89 | 38.54 | **39.21** |
| forwards_staying_high_mean | 0.81 | 0.74 | **0.77** |
| in_shape_at_turnover_pct | 50.97 | 51.14 | **51.06** |
| mid_recovery_speed_mps_0_5s | 6.19 | 6.08 | **6.14** |
| mid_sprint_share_0_5s | 55.62 | 53.53 | **54.57** |
| mid_sprint_share_0_5s_7mps | 44.29 | 42.71 | **43.50** |
| outfield_stamina_end_permille | 959.4 | 967.7 | **963.5** |
| pct_outfield_behind_ball_at_3s | 68.63 | 65.00 | **66.81** |
| pct_outfield_behind_ball_at_6s | 64.06 | 73.09 | **68.58** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 18.85 | 17.94 | **18.40** |
| time_to_shape_s | 0.73 | 0.71 | **0.72** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 28.20 | 28.58 | **28.39** |
| time_to_shape_static_s | 0.70 | 0.70 | **0.70** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.93 | 22.02 | **21.97** |
| cluster_pct | 5.31 | 3.80 | **4.56** |
| depth_m | 18.64 | 19.15 | **18.89** |
| forward_options_mean | 0.22 | 0.25 | **0.24** |
| nearest_option_dist_m | 12.57 | 12.23 | **12.40** |
| open_options_mean | 1.29 | 1.24 | **1.27** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 63.33 | 63.66 | **63.50** |
| passes_completed_tracked | 201.7 | 181.3 | **191.5** |
| release_pass_completed_pct | 60.29 | 60.48 | **60.39** |
| releases_per_10min | 40.29 | 35.63 | **37.96** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 8.66 | 8.32 | **8.49** |
| ticks_with_le1_option_pct | 55.14 | 58.28 | **56.71** |
| width_m | 17.23 | 15.17 | **16.20** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.30 | 13.68 | **13.49** |
| accel_gt10_pct | 50.44 | 51.35 | **50.89** |
| accel_mean_mps2 | 13.20 | 13.52 | **13.36** |
| class_time_pct.0 | 12.75 | 12.67 | **12.71** |
| class_time_pct.1 | 9.74 | 9.16 | **9.45** |
| class_time_pct.2 | 59.68 | 60.15 | **59.91** |
| class_time_pct.3 | 17.83 | 18.03 | **17.93** |
| dspeed_max_mps_per_tick | 6.30 | 6.48 | **6.39** |
| heading_change_p95_deg_per_tick_gt3mps | 4.68 | 4.69 | **4.69** |
| heading_change_pct.0_10 | 97.86 | 97.77 | **97.82** |
| heading_change_pct.10_45 | 2.13 | 2.22 | **2.18** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 15.68 | 15.88 | **15.78** |
| lateral_accel_mean_mps2 | 8.99 | 8.98 | **8.98** |
| reversals_per_player_min | 0.01 | 0.02 | **0.02** |
| side_flips_by_class.0_per_player_min | 109.1 | 115.1 | **112.1** |
| side_flips_by_class.0_share_pct | 38.73 | 40.42 | **39.58** |
| side_flips_by_class.1_per_player_min | 35.30 | 32.35 | **33.83** |
| side_flips_by_class.1_share_pct | 9.54 | 8.22 | **8.88** |
| side_flips_by_class.2_per_player_min | 24.62 | 24.57 | **24.59** |
| side_flips_by_class.2_share_pct | 40.92 | 40.98 | **40.95** |
| side_flips_by_class.3_per_player_min | 21.76 | 20.77 | **21.27** |
| side_flips_by_class.3_share_pct | 10.80 | 10.38 | **10.59** |
| side_flips_cause.desired_per_player_min | 15.64 | 16.15 | **15.89** |
| side_flips_cause.filter_per_player_min | 16.24 | 15.87 | **16.05** |
| side_flips_cause.limiter_per_player_min | 1.57 | 1.31 | **1.44** |
| side_flips_cause.sampler_per_player_min | 2.46 | 2.74 | **2.60** |
| side_flips_per_player_min | 35.91 | 36.06 | **35.98** |
| side_flips_schmitt_per_player_min | 47.77 | 48.37 | **48.07** |
| side_flips_speed_ge3_per_player_min | 46.00 | 45.47 | **45.74** |
| side_flips_speed_lt3_per_player_min | 15.27 | 15.81 | **15.54** |
| speed_oscillation_pct | 5.18 | 5.36 | **5.27** |
| turn_rate_mean_deg_per_s | 115.5 | 116.3 | **115.9** |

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
| correction_vel_corrected_p50_mps | 0.38 | 0.45 | **0.42** |
| correction_vel_corrected_p99_mps | 12.38 | 12.88 | **12.63** |
| correction_vel_corrected_pct | 0.11 | 0.11 | **0.11** |
| correction_vel_max_mps | 13.62 | 14.90 | **14.26** |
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
| cruise_over72_pct | 32.63 | 32.63 | **32.63** |
| dual_chaser_pct_of_loose | 20.26 | 19.43 | **19.84** |
| dual_chaser_ticks_per_min | 400.2 | 383.9 | **392.0** |
| engagers3_pct_of_carrier_ticks | 0.35 | 0.06 | **0.20** |
| engagers3_ticks_per_min | 2.90 | 0.50 | **1.70** |
| mark_steal_per_defender_min | 0.07 | 0.15 | **0.11** |
| max_simultaneous_chasers | 4.67 | 4 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 3.67 | 2.67 | **3.17** |
| headers_clear | 0.33 | 0.67 | **0.50** |
| headers_pass | 1.33 | 1 | **1.17** |
| headers_shot | 2 | 1 | **1.50** |
| jumps_gk | 3.67 | 4.33 | **4** |
| jumps_outfield | 6 | 7.33 | **6.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 18.84 | 15.27 | 31-46 |
| width_m | 16.17 | 15.59 | 35-48 |
| stretch_m | 9.19 | 8.03 | 7-16 |
| nearest_mate_mean_m | 10.32 | 9.31 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.83 | 3.71 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 world_class vs legendary (10 min x 3 seeds from 7)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 7 --minutes 10 --home-difficulty world_class --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 7 | `f1b758edb2b438d4` | |
| 8 | `b9dd60d884a101fc` | |
| 9 | `85ab752487241634` | |

Match meta (mean over seeds): goals_total = 3.33, open_play_minutes = 10.01, open_play_pct_of_ticks = 94.88, shots_total = 16, ticks_simulated = 37997.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 2 | **1.33** |
| goals | 1.33 | 2 | **1.67** |
| offsides | 0.33 | 1.67 | **1** |
| passes_completed_pct | 88.25 | 87.19 | **87.72** |
| possession_pct | 50.48 | 49.52 | **50** |
| shots | 7 | 9 | **8** |
| shots_on_target | 4 | 4.67 | **4.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 7 | 9 | **8** |
| goals_per_shot | 0.18 | 0.23 | **0.21** |
| mean_distance_m | 11.11 | 11.62 | **11.36** |
| outside_box_pct | 41.19 | 54.37 | **47.78** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 6.99 | 8.98 | **7.99** |
| sot_pct | 53.57 | 51.19 | **52.38** |
| xg | 1.69 | 1.60 | **1.65** |
| xg_per_10min | 1.69 | 1.60 | **1.65** |
| xg_per_shot | 0.22 | 0.18 | **0.20** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 203.0 | 225.7 | **214.4** |
| clearances_per_10min | 1.67 | 3.66 | **2.66** |
| completion.ground_pct | 93.42 | 92.11 | **92.77** |
| completion.lofted_pct | 54.29 | 39.09 | **46.69** |
| completion.switch_pct | 77.78 | 85 | **81.39** |
| completion.through_pct | 86.49 | 83.31 | **84.90** |
| completion_pct | 89.06 | 86.98 | **88.02** |
| forward_share_pct | 52.89 | 46.45 | **49.67** |
| ground_share_pct | 54.75 | 62.61 | **58.68** |
| intercepted_pct | 7.73 | 8.61 | **8.17** |
| lofted_share_pct | 4.11 | 3.85 | **3.98** |
| mean_length_m | 12.61 | 11.37 | **11.99** |
| restart_passes_per_10min | 15.31 | 9.98 | **12.65** |
| switch_share_pct | 1.18 | 1.45 | **1.31** |
| through_share_pct | 41.14 | 33.54 | **37.34** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 17.30 | 16.63 | **16.97** |
| interceptions_per_10min | 19.30 | 15.64 | **17.47** |
| tackle_attempts_per_10min | 34.62 | 47.60 | **41.11** |
| tackle_success_pct | 66.16 | 68.51 | **67.34** |
| tackles_won_per_10min | 22.63 | 32.28 | **27.46** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.34 | 0.27 | **0.30** |
| closing_down_median_s | 0.06 | 0.08 | **0.07** |
| closing_down_unpressed_pct | 50.96 | 46.74 | **48.85** |
| pressure_share_pct | 29.02 | 34.69 | **31.85** |
| receptions_per_10min | 252.3 | 233.3 | **242.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 3.33 | 5.56 | **4.44** |
| goals_within_10s_per_10min | 0.33 | 0.67 | **0.50** |
| high_turnovers_won_per_10min | 7.99 | 11.32 | **9.65** |
| shot_pct_of_high_turnovers | 23.33 | 13.89 | **18.61** |
| shots_within_10s_per_10min | 1.33 | 1.66 | **1.50** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.33 | 0.33 | **0.83** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 2 | **1.33** |
| fouls.challenge_per_10min | 0.33 | 1.33 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0.67 | **0.50** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 2.00 | **1.33** |
| fouls_per_yellow | NaN | 3 | **3** |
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
| carrier_episodes_per_10min | 27.29 | 19.31 | **23.30** |
| controlled_player_episodes_per_10min | 93.86 | 87.55 | **90.70** |
| episodes_per_10min | 141.8 | 141.8 | **141.8** |
| initiated_per_10min | 64.23 | 77.55 | **70.89** |
| off_ball_episodes_per_10min | 95.18 | 95.18 | **95.18** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 53.33 | 27.78 | **40.56** |
| catches | 1.67 | 1 | **1.33** |
| claims_non_save | 0.33 | 0 | **0.17** |
| dive.count | 5.67 | 3.67 | **4.67** |
| dive.down_max_ticks | 45.67 | 52.33 | **49** |
| dive.down_mean_ticks | 22.20 | 28.60 | **25.40** |
| dive.duration_max_ticks | 68 | 80.67 | **74.33** |
| dive.duration_mean_ticks | 38.57 | 41.62 | **40.09** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0.33 | **0.33** |
| dive.in_goal_scored_pct | 21.43 | 15 | **18.21** |
| dive.live_ball_down.airborne_ticks_per_10min | 55.25 | 60.62 | **57.93** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 59.90 | 62.28 | **61.09** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 9.96 | 10.99 | **10.48** |
| dive.live_ball_down_ticks | 70 | 73.33 | **71.67** |
| dive.live_ball_down_ticks_per_10min | 69.87 | 73.28 | **71.57** |
| dive.per_10min | 5.66 | 3.66 | **4.66** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 77.15 | 83.05 | **80.10** |
| excursion_mean_s | 0.19 | 0.12 | **0.15** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 2 | 1 | **1.50** |
| goals_conceded | 2 | 1.33 | **1.67** |
| goals_conceded_gk_gt3m_off_line | 1.33 | 0.67 | **1** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.40 | 1.44 | **1.42** |
| hands.hold_mean_s | 1.76 | 1.87 | **1.82** |
| hands.holds | 1.67 | 1 | **1.33** |
| line_dist_at_conceded_shot_mean_m | 3.56 | 2.09 | **2.82** |
| line_dist_max_m | 5.59 | 5.51 | **5.55** |
| line_dist_mean_m | 3.08 | 3.09 | **3.09** |
| parries | 2 | 1.67 | **1.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.07 | 0.03 | **0.05** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 1.33 | 1 | **1.17** |
| rush_per_10min | 1.33 | 1 | **1.16** |
| saves | 3.67 | 2.67 | **3.17** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.77 | 9.67 | **9.22** |
| attacking.anchor_dist_m.forward | 12.61 | 13.13 | **12.87** |
| attacking.anchor_dist_m.goalkeeper | 1.14 | 1.11 | **1.13** |
| attacking.anchor_dist_m.midfielder | 15.56 | 15.21 | **15.38** |
| attacking.anchor_dist_shape_m.defender | 5.90 | 6.43 | **6.16** |
| attacking.anchor_dist_shape_m.forward | 10.08 | 10.45 | **10.26** |
| attacking.anchor_dist_shape_m.midfielder | 11.01 | 9.71 | **10.36** |
| attacking.bbox_area_m2 | 307.6 | 308.1 | **307.8** |
| attacking.bbox_depth_m | 18.47 | 18.28 | **18.38** |
| attacking.bbox_width_m | 16.18 | 16.25 | **16.21** |
| attacking.length_m | 18.47 | 18.28 | **18.38** |
| attacking.nearest_mate_mean_m | 10.14 | 10.10 | **10.12** |
| attacking.nearest_mate_p10_m | 4.02 | 3.53 | **3.78** |
| attacking.pct_of_open_play | 48.82 | 51.18 | **50** |
| attacking.stretch_m | 9.03 | 9.05 | **9.04** |
| attacking.width_m | 16.18 | 16.25 | **16.21** |
| defending.anchor_dist_m.defender | 8.36 | 8.21 | **8.29** |
| defending.anchor_dist_m.forward | 15.23 | 14.43 | **14.83** |
| defending.anchor_dist_m.goalkeeper | 1.41 | 1.33 | **1.37** |
| defending.anchor_dist_m.midfielder | 14.83 | 13.56 | **14.20** |
| defending.anchor_dist_shape_m.defender | 8.22 | 8.09 | **8.15** |
| defending.anchor_dist_shape_m.forward | 10.07 | 10.00 | **10.03** |
| defending.anchor_dist_shape_m.midfielder | 10.14 | 8.87 | **9.50** |
| defending.bbox_area_m2 | 249.5 | 254.1 | **251.8** |
| defending.bbox_depth_m | 15.22 | 15.49 | **15.35** |
| defending.bbox_width_m | 15.78 | 15.72 | **15.75** |
| defending.length_m | 15.22 | 15.49 | **15.35** |
| defending.line_x_std_m | 4.52 | 4.55 | **4.53** |
| defending.line_x_variance_m2 | 30.17 | 30.36 | **30.26** |
| defending.nearest_mate_mean_m | 9.21 | 9.27 | **9.24** |
| defending.nearest_mate_p10_m | 3.67 | 3.25 | **3.46** |
| defending.pct_of_open_play | 51.18 | 48.82 | **50** |
| defending.pct_outfield_behind_ball | 64.23 | 64.78 | **64.51** |
| defending.stretch_m | 8.06 | 8.12 | **8.09** |
| defending.swarm2_pct | 1.39 | 3.97 | **2.68** |
| defending.swarm3_pct | 0.00 | 0 | **0.00** |
| defending.width_m | 15.78 | 15.72 | **15.75** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 41.93 | 37.27 | **39.60** |
| counterpress_pct | 49.31 | 51.60 | **50.45** |
| forward_recovery_speed_mps_0_5s | 5.81 | 6.07 | **5.94** |
| forward_sprint_share_0_5s | 47.38 | 52.10 | **49.74** |
| forward_sprint_share_0_5s_7mps | 36.84 | 41.21 | **39.02** |
| forwards_staying_high_mean | 0.84 | 0.87 | **0.85** |
| in_shape_at_turnover_pct | 47.75 | 40.07 | **43.91** |
| mid_recovery_speed_mps_0_5s | 6.14 | 6.11 | **6.13** |
| mid_sprint_share_0_5s | 54.90 | 53.79 | **54.35** |
| mid_sprint_share_0_5s_7mps | 43.48 | 43.16 | **43.32** |
| outfield_stamina_end_permille | 986.1 | 981.7 | **983.9** |
| pct_outfield_behind_ball_at_3s | 57.57 | 64.04 | **60.81** |
| pct_outfield_behind_ball_at_6s | 61.68 | 60.51 | **61.10** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 12.57 | 24.55 | **18.56** |
| time_to_shape_s | 0.90 | 0.84 | **0.87** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 23.14 | 37.60 | **30.37** |
| time_to_shape_static_s | 0.97 | 0.80 | **0.89** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.77 | 21.51 | **21.64** |
| cluster_pct | 4.22 | 6.48 | **5.35** |
| depth_m | 18.80 | 18.38 | **18.59** |
| forward_options_mean | 0.23 | 0.18 | **0.20** |
| nearest_option_dist_m | 12.35 | 12.74 | **12.55** |
| open_options_mean | 1.14 | 1.23 | **1.19** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 60.65 | 67.52 | **64.09** |
| passes_completed_tracked | 177.3 | 195 | **186.2** |
| release_pass_completed_pct | 68.36 | 63.33 | **65.85** |
| releases_per_10min | 32.62 | 33.61 | **33.12** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 4.33 | 4.66 | **4.49** |
| ticks_with_le1_option_pct | 61.65 | 59.36 | **60.51** |
| width_m | 15.92 | 16.14 | **16.03** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.30 | 13.46 | **13.38** |
| accel_gt10_pct | 50.14 | 50.53 | **50.33** |
| accel_mean_mps2 | 13.16 | 13.35 | **13.25** |
| class_time_pct.0 | 12.82 | 12.94 | **12.88** |
| class_time_pct.1 | 8.98 | 9.55 | **9.27** |
| class_time_pct.2 | 60.23 | 59.52 | **59.87** |
| class_time_pct.3 | 17.97 | 17.99 | **17.98** |
| dspeed_max_mps_per_tick | 6.38 | 6.41 | **6.39** |
| heading_change_p95_deg_per_tick_gt3mps | 4.63 | 4.70 | **4.66** |
| heading_change_pct.0_10 | 97.84 | 97.84 | **97.84** |
| heading_change_pct.10_45 | 2.15 | 2.14 | **2.15** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0 | **0.00** |
| heading_sign_flips_per_player_min | 16.32 | 16.28 | **16.30** |
| lateral_accel_mean_mps2 | 8.73 | 8.97 | **8.85** |
| reversals_per_player_min | 0.03 | 0 | **0.02** |
| side_flips_by_class.0_per_player_min | 114.1 | 115.7 | **114.9** |
| side_flips_by_class.0_share_pct | 40.19 | 40.17 | **40.18** |
| side_flips_by_class.1_per_player_min | 36.75 | 34.83 | **35.79** |
| side_flips_by_class.1_share_pct | 9.12 | 8.90 | **9.01** |
| side_flips_by_class.2_per_player_min | 24.40 | 25.03 | **24.71** |
| side_flips_by_class.2_share_pct | 40.50 | 39.80 | **40.15** |
| side_flips_by_class.3_per_player_min | 20.43 | 23.12 | **21.77** |
| side_flips_by_class.3_share_pct | 10.18 | 11.13 | **10.66** |
| side_flips_cause.desired_per_player_min | 15.90 | 16.35 | **16.12** |
| side_flips_cause.filter_per_player_min | 16.08 | 16.38 | **16.23** |
| side_flips_cause.limiter_per_player_min | 1.71 | 1.75 | **1.73** |
| side_flips_cause.sampler_per_player_min | 2.58 | 2.88 | **2.73** |
| side_flips_per_player_min | 36.27 | 37.36 | **36.81** |
| side_flips_schmitt_per_player_min | 47.53 | 48.83 | **48.18** |
| side_flips_speed_ge3_per_player_min | 45.82 | 47.58 | **46.70** |
| side_flips_speed_lt3_per_player_min | 16.24 | 16.00 | **16.12** |
| speed_oscillation_pct | 5.32 | 5.36 | **5.34** |
| turn_rate_mean_deg_per_s | 114.1 | 115.1 | **114.6** |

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
| correction_vel_corrected_p50_mps | 0.33 | 0.36 | **0.34** |
| correction_vel_corrected_p99_mps | 12.44 | 12.59 | **12.51** |
| correction_vel_corrected_pct | 0.12 | 0.12 | **0.12** |
| correction_vel_max_mps | 12.80 | 13.33 | **13.06** |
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
| cruise_over72_pct | 31.72 | 31.56 | **31.64** |
| dual_chaser_pct_of_loose | 20.47 | 21.55 | **21.01** |
| dual_chaser_ticks_per_min | 411.9 | 433.7 | **422.8** |
| engagers3_pct_of_carrier_ticks | 0.25 | 0.25 | **0.25** |
| engagers3_ticks_per_min | 1.93 | 2.03 | **1.98** |
| mark_steal_per_defender_min | 0.27 | 0.19 | **0.23** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 5 | 4.33 | **4.67** |
| headers_clear | 0.67 | 0.67 | **0.67** |
| headers_pass | 2.33 | 2 | **2.17** |
| headers_shot | 2 | 1.67 | **1.83** |
| jumps_gk | 5 | 4 | **4.50** |
| jumps_outfield | 9.67 | 11 | **10.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 18.38 | 15.35 | 31-46 |
| width_m | 16.21 | 15.75 | 35-48 |
| stretch_m | 9.04 | 8.09 | 7-16 |
| nearest_mate_mean_m | 10.12 | 9.24 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.78 | 3.46 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 legendary vs amateur (10 min x 3 seeds from 7)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 7 --minutes 10 --home-difficulty legendary --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 7 | `1c2149de0e9198cb` | |
| 8 | `85fd04ebf5784d9a` | |
| 9 | `e80f914564c5d53e` | |

Match meta (mean over seeds): goals_total = 4.67, open_play_minutes = 10.00, open_play_pct_of_ticks = 93.55, shots_total = 26.33, ticks_simulated = 38492.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 0.33 | **0.83** |
| goals | 4 | 0.67 | **2.33** |
| offsides | 1 | 0.33 | **0.67** |
| passes_completed_pct | 86.57 | 90.04 | **88.31** |
| possession_pct | 50.89 | 49.11 | **50** |
| shots | 18 | 8.33 | **13.17** |
| shots_on_target | 10 | 4.67 | **7.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 18 | 8.33 | **13.17** |
| goals_per_shot | 0.22 | 0.06 | **0.14** |
| mean_distance_m | 10.19 | 12.67 | **11.43** |
| outside_box_pct | 38.26 | 74.07 | **56.17** |
| penalties | 0 | 0 | **0** |
| per_10min | 17.99 | 8.33 | **13.16** |
| sot_pct | 56.25 | 50 | **53.12** |
| xg | 4.05 | 1.37 | **2.71** |
| xg_per_10min | 4.05 | 1.37 | **2.71** |
| xg_per_shot | 0.22 | 0.16 | **0.19** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 212.6 | 145.0 | **178.8** |
| clearances_per_10min | 6.33 | 1.00 | **3.67** |
| completion.ground_pct | 92.86 | 86.38 | **89.62** |
| completion.lofted_pct | 44.44 | 38.89 | **41.67** |
| completion.switch_pct | 53.33 | 50 | **51.67** |
| completion.through_pct | 80.73 | 86.51 | **83.62** |
| completion_pct | 86.96 | 85.71 | **86.33** |
| forward_share_pct | 44.08 | 53.89 | **48.99** |
| ground_share_pct | 63.59 | 68.76 | **66.17** |
| intercepted_pct | 9.76 | 12.64 | **11.20** |
| lofted_share_pct | 3.78 | 2.22 | **3.00** |
| mean_length_m | 12.62 | 11.88 | **12.25** |
| restart_passes_per_10min | 12.00 | 16.66 | **14.33** |
| switch_share_pct | 2.03 | 0.72 | **1.38** |
| through_share_pct | 32.64 | 29.03 | **30.83** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 13.33 | 19.66 | **16.49** |
| interceptions_per_10min | 18.33 | 20.66 | **19.49** |
| tackle_attempts_per_10min | 36.65 | 9.00 | **22.83** |
| tackle_success_pct | 68.06 | 77.01 | **72.53** |
| tackles_won_per_10min | 24.99 | 7.00 | **15.99** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.38 | 0.29 | **0.33** |
| closing_down_median_s | 0.12 | 0.01 | **0.06** |
| closing_down_unpressed_pct | 42.92 | 53.58 | **48.25** |
| pressure_share_pct | 33.93 | 32.44 | **33.19** |
| receptions_per_10min | 171.3 | 238.9 | **205.1** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 7.31 | 0 | **3.65** |
| goals_within_10s_per_10min | 1.33 | 0 | **0.67** |
| high_turnovers_won_per_10min | 15.66 | 6.33 | **11.00** |
| shot_pct_of_high_turnovers | 30.16 | 19.84 | **25.00** |
| shots_within_10s_per_10min | 5.33 | 1.33 | **3.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 1 | **0.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 0.33 | **0.83** |
| fouls.challenge_per_10min | 1.00 | 0.33 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0 | **0.17** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 0.33 | **0.83** |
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
| carrier_episodes_per_10min | 17.66 | 22.99 | **20.33** |
| controlled_player_episodes_per_10min | 73.64 | 77.64 | **75.64** |
| episodes_per_10min | 114.3 | 114.3 | **114.3** |
| initiated_per_10min | 61.65 | 52.65 | **57.15** |
| off_ball_episodes_per_10min | 73.64 | 73.64 | **73.64** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 0 | 39.88 | **19.94** |
| catches | 0 | 3 | **1.50** |
| claims_non_save | 0.67 | 0.33 | **0.50** |
| dive.count | 4.33 | 8.67 | **6.50** |
| dive.down_max_ticks | 19.67 | 31.33 | **25.50** |
| dive.down_mean_ticks | 13.15 | 18.43 | **15.79** |
| dive.duration_max_ticks | 28.33 | 42.67 | **35.50** |
| dive.duration_mean_ticks | 24.44 | 25.83 | **25.14** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 4.76 | 4.17 | **4.46** |
| dive.live_ball_down.airborne_ticks_per_10min | 59.98 | 96.31 | **78.15** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 69.97 | 112.3 | **91.14** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 23.66 | 26.66 | **25.16** |
| dive.live_ball_down_ticks | 93.67 | 139 | **116.3** |
| dive.live_ball_down_ticks_per_10min | 93.63 | 139.0 | **116.3** |
| dive.per_10min | 4.33 | 8.66 | **6.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 48.10 | 48.85 | **48.47** |
| excursion_mean_s | 0.08 | 0.38 | **0.23** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 0.67 | 3.33 | **2** |
| goals_conceded | 0.67 | 4 | **2.33** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 2.67 | **1.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.48 | 1.56 | **1.02** |
| hands.hold_mean_s | 1.43 | 1.17 | **1.30** |
| hands.holds | 0.33 | 3.33 | **1.83** |
| line_dist_at_conceded_shot_mean_m | 1.85 | 3.12 | **2.49** |
| line_dist_max_m | 5.47 | 6.00 | **5.73** |
| line_dist_mean_m | 3.11 | 3.01 | **3.06** |
| parries | 4.33 | 3.33 | **3.83** |
| parry_central_rest_pct | 6.67 | 0 | **3.33** |
| pct_outside_6yd | 0.01 | 0.06 | **0.04** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 0.33 | 1 | **0.67** |
| rush_per_10min | 0.33 | 1.00 | **0.67** |
| saves | 4.33 | 7.33 | **5.83** |
| tips_over | 0 | 1 | **0.50** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.65 | 9.50 | **9.57** |
| attacking.anchor_dist_m.forward | 11.70 | 13.94 | **12.82** |
| attacking.anchor_dist_m.goalkeeper | 1.14 | 1.19 | **1.17** |
| attacking.anchor_dist_m.midfielder | 16.17 | 16.98 | **16.57** |
| attacking.anchor_dist_shape_m.defender | 5.15 | 6.01 | **5.58** |
| attacking.anchor_dist_shape_m.forward | 9.31 | 10.08 | **9.69** |
| attacking.anchor_dist_shape_m.midfielder | 10.04 | 10.90 | **10.47** |
| attacking.bbox_area_m2 | 355.2 | 309.4 | **332.3** |
| attacking.bbox_depth_m | 20.19 | 18.97 | **19.58** |
| attacking.bbox_width_m | 17.43 | 16.06 | **16.74** |
| attacking.length_m | 20.19 | 18.97 | **19.58** |
| attacking.nearest_mate_mean_m | 11.04 | 10.13 | **10.59** |
| attacking.nearest_mate_p10_m | 4.14 | 3.84 | **3.99** |
| attacking.pct_of_open_play | 51.93 | 48.07 | **50** |
| attacking.stretch_m | 9.86 | 9.20 | **9.53** |
| attacking.width_m | 17.43 | 16.06 | **16.74** |
| defending.anchor_dist_m.defender | 8.15 | 8.28 | **8.21** |
| defending.anchor_dist_m.forward | 15.11 | 16.11 | **15.61** |
| defending.anchor_dist_m.goalkeeper | 1.35 | 1.38 | **1.36** |
| defending.anchor_dist_m.midfielder | 15.14 | 15.19 | **15.17** |
| defending.anchor_dist_shape_m.defender | 7.63 | 8.02 | **7.82** |
| defending.anchor_dist_shape_m.forward | 9.88 | 9.42 | **9.65** |
| defending.anchor_dist_shape_m.midfielder | 8.99 | 9.74 | **9.37** |
| defending.bbox_area_m2 | 312.1 | 247.5 | **279.8** |
| defending.bbox_depth_m | 17.38 | 14.69 | **16.04** |
| defending.bbox_width_m | 16.77 | 16.49 | **16.63** |
| defending.length_m | 17.38 | 14.69 | **16.04** |
| defending.line_x_std_m | 5.87 | 4.06 | **4.96** |
| defending.line_x_variance_m2 | 52.15 | 23.69 | **37.92** |
| defending.nearest_mate_mean_m | 10.13 | 9.57 | **9.85** |
| defending.nearest_mate_p10_m | 3.63 | 4.82 | **4.22** |
| defending.pct_of_open_play | 48.07 | 51.93 | **50** |
| defending.pct_outfield_behind_ball | 61.09 | 66.01 | **63.55** |
| defending.stretch_m | 8.89 | 7.99 | **8.44** |
| defending.swarm2_pct | 3.88 | 0.06 | **1.97** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.77 | 16.49 | **16.63** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 25.66 | 40.32 | **32.99** |
| counterpress_pct | 62.02 | 30.62 | **46.32** |
| forward_recovery_speed_mps_0_5s | 6.46 | 5.71 | **6.08** |
| forward_sprint_share_0_5s | 59.27 | 45.00 | **52.13** |
| forward_sprint_share_0_5s_7mps | 49.85 | 34.27 | **42.06** |
| forwards_staying_high_mean | 0.72 | 0.78 | **0.75** |
| in_shape_at_turnover_pct | 39.17 | 40.98 | **40.07** |
| mid_recovery_speed_mps_0_5s | 6.56 | 5.67 | **6.12** |
| mid_sprint_share_0_5s | 63.17 | 45.20 | **54.19** |
| mid_sprint_share_0_5s_7mps | 52.92 | 34.28 | **43.60** |
| outfield_stamina_end_permille | 923.2 | 981.2 | **952.2** |
| pct_outfield_behind_ball_at_3s | 53.49 | 68.42 | **60.96** |
| pct_outfield_behind_ball_at_6s | 65.05 | 67.67 | **66.36** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 12.76 | 13.35 | **13.05** |
| time_to_shape_s | 1.54 | 0.79 | **1.17** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 29.04 | 19.77 | **24.41** |
| time_to_shape_static_s | 1.61 | 1.00 | **1.31** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.15 | 20.78 | **21.47** |
| cluster_pct | 2.12 | 3.43 | **2.77** |
| depth_m | 20.36 | 19.31 | **19.83** |
| forward_options_mean | 0.26 | 0.16 | **0.21** |
| nearest_option_dist_m | 12.62 | 12.34 | **12.48** |
| open_options_mean | 1.29 | 1.18 | **1.23** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 68.52 | 66.85 | **67.68** |
| passes_completed_tracked | 184.3 | 121 | **152.7** |
| release_pass_completed_pct | 62.56 | 80.77 | **71.66** |
| releases_per_10min | 38.65 | 9.33 | **23.99** |
| run_abandon_per_10min | 0.67 | 0 | **0.33** |
| runs_in_behind_per_10min | 6.66 | 3.00 | **4.83** |
| ticks_with_le1_option_pct | 54.15 | 60.92 | **57.53** |
| width_m | 17.29 | 16.19 | **16.74** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.62 | 12.51 | **12.57** |
| accel_gt10_pct | 47.55 | 46.38 | **46.96** |
| accel_mean_mps2 | 12.58 | 12.40 | **12.49** |
| class_time_pct.0 | 12.42 | 12.25 | **12.33** |
| class_time_pct.1 | 9.00 | 8.06 | **8.53** |
| class_time_pct.2 | 62.15 | 60.31 | **61.23** |
| class_time_pct.3 | 16.43 | 19.37 | **17.90** |
| dspeed_max_mps_per_tick | 6.57 | 6.47 | **6.52** |
| heading_change_p95_deg_per_tick_gt3mps | 4.60 | 4.49 | **4.55** |
| heading_change_pct.0_10 | 97.91 | 98.01 | **97.96** |
| heading_change_pct.10_45 | 2.08 | 1.98 | **2.03** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 14.55 | 11.47 | **13.01** |
| lateral_accel_mean_mps2 | 8.49 | 7.95 | **8.22** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 114.4 | 85.31 | **99.87** |
| side_flips_by_class.0_share_pct | 43.03 | 37.21 | **40.12** |
| side_flips_by_class.1_per_player_min | 29.64 | 30.77 | **30.21** |
| side_flips_by_class.1_share_pct | 8.12 | 8.87 | **8.49** |
| side_flips_by_class.2_per_player_min | 21.04 | 19.92 | **20.48** |
| side_flips_by_class.2_share_pct | 39.68 | 42.93 | **41.31** |
| side_flips_by_class.3_per_player_min | 18.37 | 15.91 | **17.14** |
| side_flips_by_class.3_share_pct | 9.17 | 10.99 | **10.08** |
| side_flips_cause.desired_per_player_min | 15.50 | 11.48 | **13.49** |
| side_flips_cause.filter_per_player_min | 14.07 | 13.37 | **13.72** |
| side_flips_cause.limiter_per_player_min | 1.31 | 1.31 | **1.31** |
| side_flips_cause.sampler_per_player_min | 2.07 | 1.87 | **1.97** |
| side_flips_per_player_min | 32.95 | 28.03 | **30.49** |
| side_flips_schmitt_per_player_min | 43.27 | 42.99 | **43.13** |
| side_flips_speed_ge3_per_player_min | 42.75 | 35.89 | **39.32** |
| side_flips_speed_lt3_per_player_min | 13.48 | 12.43 | **12.96** |
| speed_oscillation_pct | 5.07 | 5.19 | **5.13** |
| turn_rate_mean_deg_per_s | 110.8 | 105.9 | **108.4** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.08 | 0.08 | **0.08** |
| any.depth_mean_m | 0.08 | 0.08 | **0.08** |
| any.events_per_min | 0.10 | 0.10 | **0.10** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.03 | 0.03 | **0.03** |
| any.ticks_per_min | 0.10 | 0.10 | **0.10** |
| correction_vel_corrected_p50_mps | 0.36 | 0.39 | **0.38** |
| correction_vel_corrected_p99_mps | 12.10 | 12.94 | **12.52** |
| correction_vel_corrected_pct | 0.10 | 0.10 | **0.10** |
| correction_vel_max_mps | 12.58 | 13.33 | **12.96** |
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
| teammate.depth_max_m | 0 | 0.08 | **0.04** |
| teammate.depth_mean_m | 0 | 0.08 | **0.04** |
| teammate.events_per_min | 0 | 0.10 | **0.05** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.03 | **0.02** |
| teammate.ticks_per_min | 0 | 0.10 | **0.05** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.67 | 7.67 | **7.67** |
| depth.mean_cm | 11.32 | 11.32 | **11.32** |
| depth.onset_closing_speed_mean_mps | 7.27 | 7.27 | **7.27** |
| depth.onset_closing_speed_shallow_mean_mps | 7.27 | 7.27 | **7.27** |
| depth.restart_onset_episodes_per_10min | 0.33 | 0.33 | **0.33** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 33.95 | 30.07 | **32.01** |
| dual_chaser_pct_of_loose | 17.36 | 17.67 | **17.51** |
| dual_chaser_ticks_per_min | 352.2 | 357.9 | **355.1** |
| engagers3_pct_of_carrier_ticks | 0.15 | 0.04 | **0.09** |
| engagers3_ticks_per_min | 1.20 | 0.27 | **0.73** |
| mark_steal_per_defender_min | 0.04 | 0.03 | **0.04** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 6 | 3 | **4.50** |
| headers_clear | 0 | 1 | **0.50** |
| headers_pass | 2.67 | 1 | **1.83** |
| headers_shot | 3.33 | 1 | **2.17** |
| jumps_gk | 5 | 6.33 | **5.67** |
| jumps_outfield | 11.33 | 10.33 | **10.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.58 | 16.04 | 31-46 |
| width_m | 16.74 | 16.63 | 35-48 |
| stretch_m | 9.53 | 8.44 | 7-16 |
| nearest_mate_mean_m | 10.59 | 9.85 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.99 | 4.22 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 amateur vs legendary (10 min x 3 seeds from 7)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 7 --minutes 10 --home-difficulty amateur --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 7 | `93f668c8150c81ec` | |
| 8 | `152b7c36a006606f` | |
| 9 | `a5a83bed2e43c363` | |

Match meta (mean over seeds): goals_total = 8.33, open_play_minutes = 10.02, open_play_pct_of_ticks = 91.15, shots_total = 25.67, ticks_simulated = 39559.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 3 | **1.67** |
| goals | 0.67 | 7.67 | **4.17** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 88.36 | 85.16 | **86.76** |
| possession_pct | 45.92 | 54.08 | **50** |
| shots | 8.33 | 17.33 | **12.83** |
| shots_on_target | 3.67 | 9 | **6.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 8.33 | 17.33 | **12.83** |
| goals_per_shot | 0.08 | 0.45 | **0.26** |
| mean_distance_m | 11.41 | 9.86 | **10.63** |
| outside_box_pct | 53.66 | 28.49 | **41.08** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 8.32 | 17.30 | **12.81** |
| sot_pct | 46.59 | 52.38 | **49.49** |
| xg | 1.77 | 3.85 | **2.81** |
| xg_per_10min | 1.77 | 3.84 | **2.81** |
| xg_per_shot | 0.22 | 0.23 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 129.1 | 224.0 | **176.5** |
| clearances_per_10min | 1.33 | 2.00 | **1.66** |
| completion.ground_pct | 85.01 | 90.97 | **87.99** |
| completion.lofted_pct | 57.78 | 43.09 | **50.44** |
| completion.switch_pct | 50 | 55.56 | **52.78** |
| completion.through_pct | 87.52 | 79.85 | **83.69** |
| completion_pct | 84.72 | 85.35 | **85.04** |
| forward_share_pct | 57.65 | 49.02 | **53.34** |
| ground_share_pct | 72.85 | 64.94 | **68.90** |
| intercepted_pct | 14.26 | 9.74 | **12.00** |
| lofted_share_pct | 3.32 | 4.60 | **3.96** |
| mean_length_m | 12.14 | 12.18 | **12.16** |
| restart_passes_per_10min | 20.63 | 7.32 | **13.98** |
| switch_share_pct | 1.02 | 1.32 | **1.17** |
| through_share_pct | 23.83 | 30.46 | **27.14** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 21.63 | 13.31 | **17.47** |
| interceptions_per_10min | 21.63 | 18.30 | **19.97** |
| tackle_attempts_per_10min | 7.66 | 43.94 | **25.80** |
| tackle_success_pct | 92.59 | 66.84 | **79.71** |
| tackles_won_per_10min | 6.99 | 29.29 | **18.14** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.29 | 0.40 | **0.35** |
| closing_down_median_s | 0 | 0.17 | **0.08** |
| closing_down_unpressed_pct | 56.18 | 40.55 | **48.37** |
| pressure_share_pct | 31.29 | 38.16 | **34.73** |
| receptions_per_10min | 243.9 | 159.4 | **201.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 25.05 | **12.53** |
| goals_within_10s_per_10min | 0 | 3.66 | **1.83** |
| high_turnovers_won_per_10min | 4.66 | 14.64 | **9.65** |
| shot_pct_of_high_turnovers | 27.78 | 37.97 | **32.87** |
| shots_within_10s_per_10min | 1.67 | 5.99 | **3.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.33 | 0.33 | **0.83** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.33 | 3 | **1.67** |
| fouls.challenge_per_10min | 0.33 | 2.33 | **1.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.33 | **0.17** |
| fouls.impeding_per_10min | 0 | 0.33 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 3.00 | **1.66** |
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
| carrier_episodes_per_10min | 23.63 | 14.64 | **19.14** |
| controlled_player_episodes_per_10min | 85.89 | 78.89 | **82.39** |
| episodes_per_10min | 119.2 | 119.2 | **119.2** |
| initiated_per_10min | 49.60 | 69.56 | **59.58** |
| off_ball_episodes_per_10min | 80.89 | 80.89 | **80.89** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 58.33 | 11.11 | **34.72** |
| catches | 1.33 | 0.33 | **0.83** |
| claims_non_save | 1.67 | 1.33 | **1.50** |
| dive.count | 7.67 | 2.33 | **5** |
| dive.down_max_ticks | 44 | 30.67 | **37.33** |
| dive.down_mean_ticks | 22.65 | 19.67 | **21.16** |
| dive.duration_max_ticks | 63 | 50 | **56.50** |
| dive.duration_mean_ticks | 30.21 | 37.11 | **33.66** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 28.31 | 0 | **14.16** |
| dive.live_ball_down.airborne_ticks_per_10min | 70.15 | 27.65 | **48.90** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 77.12 | 33.31 | **55.22** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 13.64 | 4.67 | **9.15** |
| dive.live_ball_down_ticks | 91 | 38 | **64.50** |
| dive.live_ball_down_ticks_per_10min | 90.76 | 37.98 | **64.37** |
| dive.per_10min | 7.65 | 2.33 | **4.99** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 60.41 | 67.89 | **64.15** |
| excursion_mean_s | 0.05 | 0 | **0.02** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 3 | 1.67 | **2.33** |
| goals_conceded | 7.67 | 0.67 | **4.17** |
| goals_conceded_gk_gt3m_off_line | 3.67 | 0.33 | **2** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.47 | 0.67 | **1.07** |
| hands.hold_mean_s | 1.41 | 1.00 | **1.20** |
| hands.holds | 1.67 | 1 | **1.33** |
| line_dist_at_conceded_shot_mean_m | 3.06 | 0.81 | **1.94** |
| line_dist_max_m | 5.50 | 5.24 | **5.37** |
| line_dist_mean_m | 3.06 | 3.10 | **3.08** |
| parries | 1 | 2.33 | **1.67** |
| parry_central_rest_pct | 0 | 11.11 | **5.56** |
| pct_outside_6yd | 0.02 | 0 | **0.01** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.67 | 0 | **0.33** |
| rush_per_10min | 0.66 | 0 | **0.33** |
| saves | 2.67 | 3 | **2.83** |
| tips_over | 0.33 | 0.33 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.29 | 9.49 | **9.39** |
| attacking.anchor_dist_m.forward | 13.64 | 12.15 | **12.89** |
| attacking.anchor_dist_m.goalkeeper | 1.15 | 1.12 | **1.13** |
| attacking.anchor_dist_m.midfielder | 14.88 | 14.93 | **14.90** |
| attacking.anchor_dist_shape_m.defender | 5.89 | 5.55 | **5.72** |
| attacking.anchor_dist_shape_m.forward | 9.77 | 9.45 | **9.61** |
| attacking.anchor_dist_shape_m.midfielder | 9.63 | 8.78 | **9.20** |
| attacking.bbox_area_m2 | 310.7 | 360.7 | **335.7** |
| attacking.bbox_depth_m | 18.98 | 19.88 | **19.43** |
| attacking.bbox_width_m | 16.28 | 17.87 | **17.08** |
| attacking.length_m | 18.98 | 19.88 | **19.43** |
| attacking.nearest_mate_mean_m | 10.27 | 11.09 | **10.68** |
| attacking.nearest_mate_p10_m | 4.00 | 3.90 | **3.95** |
| attacking.pct_of_open_play | 46.47 | 53.53 | **50** |
| attacking.stretch_m | 9.20 | 9.89 | **9.54** |
| attacking.width_m | 16.28 | 17.87 | **17.08** |
| defending.anchor_dist_m.defender | 8.93 | 8.52 | **8.73** |
| defending.anchor_dist_m.forward | 15.46 | 14.00 | **14.73** |
| defending.anchor_dist_m.goalkeeper | 1.30 | 1.30 | **1.30** |
| defending.anchor_dist_m.midfielder | 14.45 | 12.33 | **13.39** |
| defending.anchor_dist_shape_m.defender | 8.27 | 7.56 | **7.92** |
| defending.anchor_dist_shape_m.forward | 9.49 | 9.21 | **9.35** |
| defending.anchor_dist_shape_m.midfielder | 8.64 | 7.02 | **7.83** |
| defending.bbox_area_m2 | 243.5 | 329.8 | **286.7** |
| defending.bbox_depth_m | 14.80 | 17.23 | **16.01** |
| defending.bbox_width_m | 16.29 | 17.81 | **17.05** |
| defending.length_m | 14.80 | 17.23 | **16.01** |
| defending.line_x_std_m | 4.07 | 5.19 | **4.63** |
| defending.line_x_variance_m2 | 24.78 | 38.84 | **31.81** |
| defending.nearest_mate_mean_m | 9.48 | 10.56 | **10.02** |
| defending.nearest_mate_p10_m | 4.84 | 3.45 | **4.15** |
| defending.pct_of_open_play | 53.53 | 46.47 | **50** |
| defending.pct_outfield_behind_ball | 64.06 | 64.93 | **64.50** |
| defending.stretch_m | 8.00 | 9.07 | **8.53** |
| defending.swarm2_pct | 0.18 | 4.53 | **2.36** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.29 | 17.81 | **17.05** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 42.93 | 24.96 | **33.95** |
| counterpress_pct | 36.01 | 60.29 | **48.15** |
| forward_recovery_speed_mps_0_5s | 5.58 | 6.55 | **6.06** |
| forward_sprint_share_0_5s | 43.09 | 60.68 | **51.89** |
| forward_sprint_share_0_5s_7mps | 32.88 | 50.22 | **41.55** |
| forwards_staying_high_mean | 0.79 | 0.76 | **0.78** |
| in_shape_at_turnover_pct | 39.63 | 54.46 | **47.04** |
| mid_recovery_speed_mps_0_5s | 5.81 | 6.45 | **6.13** |
| mid_sprint_share_0_5s | 47.69 | 59.38 | **53.54** |
| mid_sprint_share_0_5s_7mps | 35.91 | 49.06 | **42.48** |
| outfield_stamina_end_permille | 988.1 | 939.5 | **963.8** |
| pct_outfield_behind_ball_at_3s | 65.31 | 61.40 | **63.35** |
| pct_outfield_behind_ball_at_6s | 65.82 | 64.17 | **64.99** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 14.64 | 14.86 | **14.75** |
| time_to_shape_s | 0.84 | 1.17 | **1.01** |
| time_to_shape_static_capped_pct | 1.08 | 0 | **0.54** |
| time_to_shape_static_excluded_pct | 24.92 | 32.37 | **28.64** |
| time_to_shape_static_s | 1.22 | 1.05 | **1.13** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.29 | 24.30 | **22.30** |
| cluster_pct | 3.00 | 3.76 | **3.38** |
| depth_m | 19.43 | 19.90 | **19.66** |
| forward_options_mean | 0.21 | 0.21 | **0.21** |
| nearest_option_dist_m | 12.68 | 12.59 | **12.64** |
| open_options_mean | 1.09 | 1.32 | **1.21** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 67.39 | 72.23 | **69.81** |
| passes_completed_tracked | 107 | 190.3 | **148.7** |
| release_pass_completed_pct | 79.37 | 66.03 | **72.70** |
| releases_per_10min | 6.66 | 40.94 | **23.80** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 4.00 | 4.33 | **4.16** |
| ticks_with_le1_option_pct | 64.23 | 51.99 | **58.11** |
| width_m | 16.56 | 17.94 | **17.25** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.43 | 12.67 | **12.55** |
| accel_gt10_pct | 46.47 | 47.29 | **46.88** |
| accel_mean_mps2 | 12.31 | 12.62 | **12.46** |
| class_time_pct.0 | 11.70 | 12.74 | **12.22** |
| class_time_pct.1 | 8.79 | 8.70 | **8.75** |
| class_time_pct.2 | 59.95 | 60.75 | **60.35** |
| class_time_pct.3 | 19.56 | 17.81 | **18.68** |
| dspeed_max_mps_per_tick | 6.59 | 6.39 | **6.49** |
| heading_change_p95_deg_per_tick_gt3mps | 4.50 | 4.65 | **4.58** |
| heading_change_pct.0_10 | 97.96 | 97.94 | **97.95** |
| heading_change_pct.10_45 | 2.03 | 2.05 | **2.04** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 11.50 | 14.34 | **12.92** |
| lateral_accel_mean_mps2 | 7.90 | 8.49 | **8.20** |
| reversals_per_player_min | 0 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 86.49 | 116.1 | **101.3** |
| side_flips_by_class.0_share_pct | 37.07 | 44.16 | **40.61** |
| side_flips_by_class.1_per_player_min | 30.03 | 30.39 | **30.21** |
| side_flips_by_class.1_share_pct | 9.73 | 7.85 | **8.79** |
| side_flips_by_class.2_per_player_min | 18.52 | 20.86 | **19.69** |
| side_flips_by_class.2_share_pct | 40.89 | 37.78 | **39.33** |
| side_flips_by_class.3_per_player_min | 17.12 | 19.24 | **18.18** |
| side_flips_by_class.3_share_pct | 12.31 | 10.22 | **11.26** |
| side_flips_cause.desired_per_player_min | 10.75 | 15.81 | **13.28** |
| side_flips_cause.filter_per_player_min | 13.71 | 13.60 | **13.66** |
| side_flips_cause.limiter_per_player_min | 1.21 | 1.62 | **1.41** |
| side_flips_cause.sampler_per_player_min | 1.53 | 2.52 | **2.03** |
| side_flips_per_player_min | 27.20 | 33.55 | **30.38** |
| side_flips_schmitt_per_player_min | 41.97 | 42.91 | **42.44** |
| side_flips_speed_ge3_per_player_min | 34.09 | 44.00 | **39.05** |
| side_flips_speed_lt3_per_player_min | 13.64 | 13.17 | **13.40** |
| speed_oscillation_pct | 5.16 | 5.09 | **5.12** |
| turn_rate_mean_deg_per_s | 106.9 | 109.7 | **108.3** |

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
| correction_vel_corrected_p50_mps | 0.37 | 0.37 | **0.37** |
| correction_vel_corrected_p99_mps | 12.95 | 12.46 | **12.70** |
| correction_vel_corrected_pct | 0.10 | 0.10 | **0.10** |
| correction_vel_max_mps | 13.08 | 13.31 | **13.19** |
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
| cruise_over72_pct | 31.11 | 32.18 | **31.64** |
| dual_chaser_pct_of_loose | 17.98 | 16.68 | **17.33** |
| dual_chaser_ticks_per_min | 354.8 | 328.9 | **341.9** |
| engagers3_pct_of_carrier_ticks | 0 | 0.16 | **0.08** |
| engagers3_ticks_per_min | 0 | 1.23 | **0.62** |
| mark_steal_per_defender_min | 0.10 | 0.08 | **0.09** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4.33 | 3.67 | **4** |
| headers_clear | 2.33 | 0.67 | **1.50** |
| headers_pass | 1.33 | 2 | **1.67** |
| headers_shot | 0.67 | 1 | **0.83** |
| jumps_gk | 4.67 | 3.33 | **4** |
| jumps_outfield | 10.33 | 10.67 | **10.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.43 | 16.01 | 31-46 |
| width_m | 17.08 | 17.05 | 35-48 |
| stretch_m | 9.54 | 8.53 | 7-16 |
| nearest_mate_mean_m | 10.68 | 10.02 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.95 | 4.15 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 11v11 semi_pro vs amateur (10 min x 3 seeds from 7)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 7 --minutes 10 --home-difficulty semi_pro --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 7 | `e15fb3e1eacf34e9` | |
| 8 | `5b4d419e7ad05c6a` | |
| 9 | `115a504769b0e246` | |

Match meta (mean over seeds): goals_total = 3.33, open_play_minutes = 10, open_play_pct_of_ticks = 96.03, shots_total = 14.33, ticks_simulated = 37490.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0.33 | **0.17** |
| goals | 1.67 | 1.67 | **1.67** |
| offsides | 0.67 | 0 | **0.33** |
| passes_completed_pct | 79.53 | 85.90 | **82.72** |
| possession_pct | 45.75 | 54.25 | **50** |
| shots | 6.67 | 7.67 | **7.17** |
| shots_on_target | 3.67 | 2 | **2.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 6.67 | 7.67 | **7.17** |
| goals_per_shot | 0.25 | 0.22 | **0.23** |
| mean_distance_m | 11.42 | 12.23 | **11.82** |
| outside_box_pct | 8.93 | 13.26 | **11.09** |
| penalties | 0 | 0 | **0** |
| per_10min | 6.67 | 7.67 | **7.17** |
| sot_pct | 56.31 | 25.76 | **41.03** |
| xg | 1.70 | 1.80 | **1.75** |
| xg_per_10min | 1.70 | 1.80 | **1.75** |
| xg_per_shot | 0.26 | 0.23 | **0.24** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 140 | 137 | **138.5** |
| clearances_per_10min | 5.33 | 4.67 | **5** |
| completion.ground_pct | 88.47 | 86.30 | **87.39** |
| completion.lofted_pct | 43.82 | 48.28 | **46.05** |
| completion.switch_pct | 0 | 50 | **25** |
| completion.through_pct | 88.67 | 82.92 | **85.80** |
| completion_pct | 75.84 | 81.19 | **78.51** |
| forward_share_pct | 66.81 | 68.25 | **67.53** |
| ground_share_pct | 35.95 | 65.30 | **50.62** |
| intercepted_pct | 19.66 | 16.84 | **18.25** |
| lofted_share_pct | 27.63 | 11.64 | **19.64** |
| mean_length_m | 16.17 | 15.13 | **15.65** |
| restart_passes_per_10min | 8 | 4.67 | **6.33** |
| switch_share_pct | 0.23 | 0.48 | **0.36** |
| through_share_pct | 36.42 | 23.06 | **29.74** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 15.33 | 23 | **19.17** |
| interceptions_per_10min | 23 | 27.33 | **25.17** |
| tackle_attempts_per_10min | 12 | 2.33 | **7.17** |
| tackle_success_pct | 50 | 66.67 | **58.33** |
| tackles_won_per_10min | 6 | 2 | **4** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.47 | 0.37 | **0.42** |
| closing_down_median_s | 0.16 | 0.12 | **0.14** |
| closing_down_unpressed_pct | 55.58 | 50.42 | **53.00** |
| pressure_share_pct | 28.54 | 34.44 | **31.49** |
| receptions_per_10min | 149.3 | 146 | **147.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 9.26 | 6.67 | **7.96** |
| goals_within_10s_per_10min | 0.67 | 0.33 | **0.50** |
| high_turnovers_won_per_10min | 7.33 | 4.33 | **5.83** |
| shot_pct_of_high_turnovers | 18.78 | 36.67 | **27.72** |
| shots_within_10s_per_10min | 1.67 | 1.67 | **1.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0 | **0.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0 | 0.33 | **0.17** |
| fouls.challenge_per_10min | 0 | 0 | **0** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0.33 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0 | 0.33 | **0.17** |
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
| carrier_episodes_per_10min | 14 | 8.33 | **11.17** |
| controlled_player_episodes_per_10min | 79.67 | 77.67 | **78.67** |
| episodes_per_10min | 114 | 114 | **114** |
| initiated_per_10min | 56.33 | 57.67 | **57** |
| off_ball_episodes_per_10min | 91.67 | 91.67 | **91.67** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 25 | 33.33 | **29.17** |
| catches | 0.33 | 1 | **0.67** |
| claims_non_save | 0 | 1.33 | **0.67** |
| dive.count | 0.67 | 3.33 | **2** |
| dive.down_max_ticks | 17.33 | 45 | **31.17** |
| dive.down_mean_ticks | 26 | 29.67 | **27.83** |
| dive.duration_max_ticks | 25.33 | 67 | **46.17** |
| dive.duration_mean_ticks | 38 | 46.67 | **42.33** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 0 | 0 | **0** |
| dive.live_ball_down.airborne_ticks_per_10min | 5.67 | 48.67 | **27.17** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 6 | 57.67 | **31.83** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 2.67 | **1.33** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 1 | 11.67 | **6.33** |
| dive.live_ball_down_ticks | 7 | 72 | **39.50** |
| dive.live_ball_down_ticks_per_10min | 7 | 72 | **39.50** |
| dive.per_10min | 0.67 | 3.33 | **2** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 64.50 | 86.86 | **75.68** |
| excursion_mean_s | 0.72 | 1.02 | **0.87** |
| excursions_gt1s_per_10min | 1.33 | 1 | **1.17** |
| gathers | 0.33 | 2.33 | **1.33** |
| goals_conceded | 1.67 | 1.67 | **1.67** |
| goals_conceded_gk_gt3m_off_line | 0 | 0 | **0** |
| goals_conceded_no_shot_found | 0 | 0.33 | **0.17** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.16 | 1.92 | **1.04** |
| hands.hold_mean_s | 0.47 | 1.66 | **1.06** |
| hands.holds | 0.33 | 2 | **1.17** |
| line_dist_at_conceded_shot_mean_m | 1.47 | 1.37 | **1.42** |
| line_dist_max_m | 7.44 | 7.72 | **7.58** |
| line_dist_mean_m | 4.54 | 4.45 | **4.49** |
| parries | 0.67 | 1.67 | **1.17** |
| parry_central_rest_pct | 0 | 33.33 | **16.67** |
| pct_outside_6yd | 0.88 | 0.65 | **0.76** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 7 | 4 | **5.50** |
| rush_per_10min | 7 | 4 | **5.50** |
| saves | 1 | 3 | **2** |
| tips_over | 0 | 0.33 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 20.80 | 19.72 | **20.26** |
| attacking.anchor_dist_m.forward | 21.56 | 23.69 | **22.63** |
| attacking.anchor_dist_m.goalkeeper | 2.21 | 2.24 | **2.23** |
| attacking.anchor_dist_m.midfielder | 16.12 | 17.93 | **17.03** |
| attacking.anchor_dist_shape_m.defender | 15.81 | 14.50 | **15.16** |
| attacking.anchor_dist_shape_m.forward | 15.36 | 17.28 | **16.32** |
| attacking.anchor_dist_shape_m.midfielder | 8.52 | 10.50 | **9.51** |
| attacking.bbox_area_m2 | 1920.1 | 1935.6 | **1927.8** |
| attacking.bbox_depth_m | 42.32 | 41.05 | **41.69** |
| attacking.bbox_width_m | 44.32 | 45.40 | **44.86** |
| attacking.length_m | 42.32 | 41.05 | **41.69** |
| attacking.nearest_mate_mean_m | 12.27 | 12.06 | **12.17** |
| attacking.nearest_mate_p10_m | 6.22 | 5.57 | **5.89** |
| attacking.pct_of_open_play | 48.00 | 52.00 | **50** |
| attacking.stretch_m | 19.47 | 19.25 | **19.36** |
| attacking.width_m | 44.32 | 45.40 | **44.86** |
| defending.anchor_dist_m.defender | 17.94 | 17.39 | **17.66** |
| defending.anchor_dist_m.forward | 26.58 | 27.58 | **27.08** |
| defending.anchor_dist_m.goalkeeper | 2.46 | 2.54 | **2.50** |
| defending.anchor_dist_m.midfielder | 17.17 | 18.30 | **17.73** |
| defending.anchor_dist_shape_m.defender | 16.13 | 15.62 | **15.88** |
| defending.anchor_dist_shape_m.forward | 17.47 | 18.89 | **18.18** |
| defending.anchor_dist_shape_m.midfielder | 8.40 | 10.04 | **9.22** |
| defending.bbox_area_m2 | 1436.7 | 1341.6 | **1389.2** |
| defending.bbox_depth_m | 37.13 | 34.45 | **35.79** |
| defending.bbox_width_m | 36.98 | 36.93 | **36.96** |
| defending.length_m | 37.13 | 34.45 | **35.79** |
| defending.line_x_std_m | 5.15 | 4.57 | **4.86** |
| defending.line_x_variance_m2 | 52.51 | 40.80 | **46.66** |
| defending.nearest_mate_mean_m | 10.69 | 10.18 | **10.44** |
| defending.nearest_mate_p10_m | 5.86 | 5.40 | **5.63** |
| defending.pct_of_open_play | 52.00 | 48.00 | **50** |
| defending.pct_outfield_behind_ball | 72.14 | 70.24 | **71.19** |
| defending.stretch_m | 16.54 | 15.81 | **16.17** |
| defending.swarm2_pct | 0.10 | 0.22 | **0.16** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 36.98 | 36.93 | **36.96** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 12.67 | 20.67 | **16.67** |
| counterpress_pct | 52.15 | 44.07 | **48.11** |
| forward_recovery_speed_mps_0_5s | 6.68 | 6.90 | **6.79** |
| forward_sprint_share_0_5s | 63.75 | 65.62 | **64.69** |
| forward_sprint_share_0_5s_7mps | 55.67 | 56.65 | **56.16** |
| forwards_staying_high_mean | 1.47 | 1.58 | **1.53** |
| in_shape_at_turnover_pct | 55.79 | 53.36 | **54.57** |
| mid_recovery_speed_mps_0_5s | 5.99 | 6.13 | **6.06** |
| mid_sprint_share_0_5s | 52.80 | 54.54 | **53.67** |
| mid_sprint_share_0_5s_7mps | 42.26 | 43.03 | **42.64** |
| outfield_stamina_end_permille | 930.3 | 924.0 | **927.1** |
| pct_outfield_behind_ball_at_3s | 69.53 | 70.49 | **70.01** |
| pct_outfield_behind_ball_at_6s | 75.83 | 69.72 | **72.78** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 4.76 | 5.93 | **5.35** |
| time_to_shape_s | 1.16 | 1.27 | **1.22** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 17.87 | 24.37 | **21.12** |
| time_to_shape_static_s | 1.10 | 1.13 | **1.11** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.13 | 21.05 | **19.59** |
| cluster_pct | 4.45 | 3.75 | **4.10** |
| depth_m | 41.93 | 41.07 | **41.50** |
| forward_options_mean | 0.52 | 0.60 | **0.56** |
| nearest_option_dist_m | 12.69 | 12.93 | **12.81** |
| open_options_mean | 3.03 | 3.27 | **3.15** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 66.06 | 70.57 | **68.32** |
| passes_completed_tracked | 106.7 | 112 | **109.3** |
| release_pass_completed_pct | 52.22 | 38.33 | **45.28** |
| releases_per_10min | 4.67 | 4.33 | **4.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1 | 0.67 | **0.83** |
| ticks_with_le1_option_pct | 32.00 | 25.99 | **29.00** |
| width_m | 43.78 | 46.39 | **45.09** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.72 | 9.72 | **9.72** |
| accel_gt10_pct | 33.82 | 33.73 | **33.78** |
| accel_mean_mps2 | 9.72 | 9.71 | **9.72** |
| class_time_pct.0 | 5.59 | 6.13 | **5.86** |
| class_time_pct.1 | 3.33 | 2.95 | **3.14** |
| class_time_pct.2 | 68.70 | 69.08 | **68.89** |
| class_time_pct.3 | 22.38 | 21.85 | **22.11** |
| dspeed_max_mps_per_tick | 6.40 | 6.64 | **6.52** |
| heading_change_p95_deg_per_tick_gt3mps | 3.79 | 3.74 | **3.77** |
| heading_change_pct.0_10 | 98.60 | 98.68 | **98.64** |
| heading_change_pct.10_45 | 1.39 | 1.32 | **1.36** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 5.87 | 5.34 | **5.60** |
| lateral_accel_mean_mps2 | 5.84 | 5.88 | **5.86** |
| reversals_per_player_min | 0.00 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 99.03 | 78.88 | **88.95** |
| side_flips_by_class.0_share_pct | 39.67 | 35.17 | **37.42** |
| side_flips_by_class.1_per_player_min | 22.55 | 27.19 | **24.87** |
| side_flips_by_class.1_share_pct | 5.42 | 5.82 | **5.62** |
| side_flips_by_class.2_per_player_min | 8.96 | 9.28 | **9.12** |
| side_flips_by_class.2_share_pct | 44.24 | 46.55 | **45.40** |
| side_flips_by_class.3_per_player_min | 6.62 | 7.81 | **7.21** |
| side_flips_by_class.3_share_pct | 10.67 | 12.45 | **11.56** |
| side_flips_cause.desired_per_player_min | 5.44 | 5.21 | **5.32** |
| side_flips_cause.filter_per_player_min | 7.16 | 7.34 | **7.25** |
| side_flips_cause.limiter_per_player_min | 0.67 | 0.58 | **0.62** |
| side_flips_cause.sampler_per_player_min | 0.65 | 0.62 | **0.64** |
| side_flips_per_player_min | 13.91 | 13.75 | **13.83** |
| side_flips_schmitt_per_player_min | 32.11 | 32.10 | **32.10** |
| side_flips_speed_ge3_per_player_min | 16.59 | 15.93 | **16.26** |
| side_flips_speed_lt3_per_player_min | 7.48 | 7.91 | **7.70** |
| speed_oscillation_pct | 3.55 | 3.59 | **3.57** |
| turn_rate_mean_deg_per_s | 80.76 | 79.57 | **80.16** |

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
| correction_vel_corrected_p99_mps | 6.96 | 10.62 | **8.79** |
| correction_vel_corrected_pct | 0.04 | 0.04 | **0.04** |
| correction_vel_max_mps | 8.95 | 13.09 | **11.02** |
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
| cruise_over72_pct | 34.28 | 35.29 | **34.79** |
| dual_chaser_pct_of_loose | 14.09 | 18.75 | **16.42** |
| dual_chaser_ticks_per_min | 304.7 | 407.1 | **355.9** |
| engagers3_pct_of_carrier_ticks | 0 | 0.12 | **0.06** |
| engagers3_ticks_per_min | 0 | 0.80 | **0.40** |
| mark_steal_per_defender_min | 0.15 | 0.16 | **0.16** |
| max_simultaneous_chasers | 4.67 | 4.67 | **4.67** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 18.67 | 13.33 | **16** |
| headers_clear | 0.33 | 0.67 | **0.50** |
| headers_pass | 15.67 | 11 | **13.33** |
| headers_shot | 2.67 | 1.67 | **2.17** |
| jumps_gk | 1.67 | 3 | **2.33** |
| jumps_outfield | 33.67 | 29.33 | **31.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.69 | 35.79 | 31-46 |
| width_m | 44.86 | 36.96 | 35-48 |
| stretch_m | 19.36 (outside) | 16.17 (outside) | 7-16 |
| nearest_mate_mean_m | 12.17 | 10.44 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.89 | 5.63 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 amateur vs semi_pro (10 min x 3 seeds from 7)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 7 --minutes 10 --home-difficulty amateur --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 7 | `d33b27e1433b854d` | |
| 8 | `3e53beb15c1a245f` | |
| 9 | `e475c4de7c07a3a4` | |

Match meta (mean over seeds): goals_total = 3.67, open_play_minutes = 10.01, open_play_pct_of_ticks = 95.57, shots_total = 12.67, ticks_simulated = 37724.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 0.67 | **0.50** |
| goals | 1 | 2.67 | **1.83** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 85.62 | 79.24 | **82.43** |
| possession_pct | 52.54 | 47.46 | **50** |
| shots | 4.67 | 8 | **6.33** |
| shots_on_target | 2.33 | 3.67 | **3** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 4.67 | 8 | **6.33** |
| goals_per_shot | 0.19 | 0.37 | **0.28** |
| mean_distance_m | 13.38 | 9.04 | **11.21** |
| outside_box_pct | 13.89 | 3.70 | **8.80** |
| penalties | 0 | 0 | **0** |
| per_10min | 4.66 | 7.99 | **6.33** |
| sot_pct | 50 | 50.37 | **50.19** |
| xg | 0.90 | 2.59 | **1.75** |
| xg_per_10min | 0.90 | 2.59 | **1.75** |
| xg_per_shot | 0.19 | 0.33 | **0.26** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 135.5 | 144.5 | **140.0** |
| clearances_per_10min | 3.00 | 5.33 | **4.16** |
| completion.ground_pct | 84.72 | 89.42 | **87.07** |
| completion.lofted_pct | 41.56 | 46.77 | **44.17** |
| completion.switch_pct | 0 | 33.33 | **16.67** |
| completion.through_pct | 86.71 | 88.94 | **87.83** |
| completion_pct | 79.50 | 77.87 | **78.68** |
| forward_share_pct | 65.82 | 62.07 | **63.95** |
| ground_share_pct | 62.10 | 41.45 | **51.77** |
| intercepted_pct | 18.74 | 15.46 | **17.10** |
| lofted_share_pct | 13.75 | 26.99 | **20.37** |
| mean_length_m | 14.86 | 16.49 | **15.68** |
| restart_passes_per_10min | 8.99 | 5.99 | **7.49** |
| switch_share_pct | 0.27 | 0.69 | **0.48** |
| through_share_pct | 24.15 | 31.56 | **27.85** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 25.63 | 17.31 | **21.47** |
| interceptions_per_10min | 22.30 | 25.30 | **23.80** |
| tackle_attempts_per_10min | 7.32 | 10.65 | **8.99** |
| tackle_success_pct | 87.50 | 73.11 | **80.30** |
| tackles_won_per_10min | 6.33 | 7.66 | **6.99** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.35 | 0.36 | **0.36** |
| closing_down_median_s | 0.03 | 0.06 | **0.04** |
| closing_down_unpressed_pct | 49.92 | 49.05 | **49.49** |
| pressure_share_pct | 31.14 | 32.23 | **31.68** |
| receptions_per_10min | 154.8 | 147.1 | **151.0** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 6.67 | 15.76 | **11.21** |
| goals_within_10s_per_10min | 0.33 | 1.33 | **0.83** |
| high_turnovers_won_per_10min | 3.99 | 7.99 | **5.99** |
| shot_pct_of_high_turnovers | 24.44 | 39.62 | **32.03** |
| shots_within_10s_per_10min | 1.33 | 3.33 | **2.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0 | **0.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.33 | 0.67 | **0.50** |
| fouls.challenge_per_10min | 0 | 0.33 | **0.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 0.67 | **0.50** |
| fouls_per_yellow | NaN | 1 | **1** |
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
| carrier_episodes_per_10min | 10.32 | 12.66 | **11.49** |
| controlled_player_episodes_per_10min | 87.57 | 94.56 | **91.06** |
| episodes_per_10min | 126.2 | 126.2 | **126.2** |
| initiated_per_10min | 64.27 | 61.92 | **63.09** |
| off_ball_episodes_per_10min | 103.2 | 103.2 | **103.2** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 22.22 | 16.67 | **19.44** |
| catches | 0.67 | 0.33 | **0.50** |
| claims_non_save | 1.33 | 1.67 | **1.50** |
| dive.count | 2.67 | 1.67 | **2.17** |
| dive.down_max_ticks | 32 | 20.33 | **26.17** |
| dive.down_mean_ticks | 19.78 | 18.67 | **19.22** |
| dive.duration_max_ticks | 47 | 25.67 | **36.33** |
| dive.duration_mean_ticks | 29.44 | 31.42 | **30.43** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 11.11 | 0 | **5.56** |
| dive.live_ball_down.airborne_ticks_per_10min | 28.31 | 16 | **22.15** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 30.64 | 16.67 | **23.65** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 9.99 | 1.33 | **5.66** |
| dive.live_ball_down_ticks | 40.67 | 18 | **29.33** |
| dive.live_ball_down_ticks_per_10min | 40.63 | 18 | **29.31** |
| dive.per_10min | 2.66 | 1.67 | **2.17** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 59 | 62.08 | **60.54** |
| excursion_mean_s | 0.82 | 1.16 | **0.99** |
| excursions_gt1s_per_10min | 2.67 | 2.00 | **2.33** |
| gathers | 2 | 2 | **2** |
| goals_conceded | 2.67 | 1 | **1.83** |
| goals_conceded_gk_gt3m_off_line | 0 | 0.67 | **0.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.83 | 0.97 | **0.90** |
| hands.hold_mean_s | 1.97 | 0.91 | **1.44** |
| hands.holds | 0.67 | 1.33 | **1** |
| line_dist_at_conceded_shot_mean_m | 1.94 | 1.85 | **1.90** |
| line_dist_max_m | 8.01 | 7.47 | **7.74** |
| line_dist_mean_m | 4.46 | 4.57 | **4.51** |
| parries | 1 | 1 | **1** |
| parry_central_rest_pct | 33.33 | 50 | **41.67** |
| pct_outside_6yd | 0.83 | 0.83 | **0.83** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 5.67 | 5.33 | **5.50** |
| rush_per_10min | 5.66 | 5.32 | **5.49** |
| saves | 1.67 | 1.33 | **1.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.65 | 20.78 | **20.21** |
| attacking.anchor_dist_m.forward | 24.13 | 21.19 | **22.66** |
| attacking.anchor_dist_m.goalkeeper | 2.23 | 2.24 | **2.24** |
| attacking.anchor_dist_m.midfielder | 17.11 | 17.13 | **17.12** |
| attacking.anchor_dist_shape_m.defender | 15.53 | 15.30 | **15.42** |
| attacking.anchor_dist_shape_m.forward | 17.62 | 15.49 | **16.55** |
| attacking.anchor_dist_shape_m.midfielder | 9.77 | 10.05 | **9.91** |
| attacking.bbox_area_m2 | 1839.0 | 1956.6 | **1897.8** |
| attacking.bbox_depth_m | 40.90 | 41.44 | **41.17** |
| attacking.bbox_width_m | 43.71 | 45.82 | **44.76** |
| attacking.length_m | 40.90 | 41.44 | **41.17** |
| attacking.nearest_mate_mean_m | 11.88 | 12.32 | **12.10** |
| attacking.nearest_mate_p10_m | 5.95 | 5.94 | **5.94** |
| attacking.pct_of_open_play | 50.70 | 49.30 | **50** |
| attacking.stretch_m | 18.98 | 19.51 | **19.25** |
| attacking.width_m | 43.71 | 45.82 | **44.76** |
| defending.anchor_dist_m.defender | 17.53 | 18.62 | **18.08** |
| defending.anchor_dist_m.forward | 28.06 | 24.96 | **26.51** |
| defending.anchor_dist_m.goalkeeper | 2.54 | 2.49 | **2.51** |
| defending.anchor_dist_m.midfielder | 17.75 | 17.54 | **17.65** |
| defending.anchor_dist_shape_m.defender | 16.34 | 15.78 | **16.06** |
| defending.anchor_dist_shape_m.forward | 19.38 | 17.01 | **18.20** |
| defending.anchor_dist_shape_m.midfielder | 9.58 | 9.34 | **9.46** |
| defending.bbox_area_m2 | 1394.6 | 1473.2 | **1433.9** |
| defending.bbox_depth_m | 36.26 | 36.08 | **36.17** |
| defending.bbox_width_m | 36.92 | 38.61 | **37.77** |
| defending.length_m | 36.26 | 36.08 | **36.17** |
| defending.line_x_std_m | 5.15 | 5.26 | **5.20** |
| defending.line_x_variance_m2 | 50.76 | 50.86 | **50.81** |
| defending.nearest_mate_mean_m | 10.39 | 10.85 | **10.62** |
| defending.nearest_mate_p10_m | 5.58 | 5.69 | **5.64** |
| defending.pct_of_open_play | 49.30 | 50.70 | **50** |
| defending.pct_outfield_behind_ball | 71.39 | 69.11 | **70.25** |
| defending.stretch_m | 16.33 | 16.61 | **16.47** |
| defending.swarm2_pct | 0.32 | 0.09 | **0.21** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 36.92 | 38.61 | **37.77** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 24.97 | 15.98 | **20.47** |
| counterpress_pct | 37.98 | 46.26 | **42.12** |
| forward_recovery_speed_mps_0_5s | 6.96 | 7.01 | **6.99** |
| forward_sprint_share_0_5s | 66.52 | 67.80 | **67.16** |
| forward_sprint_share_0_5s_7mps | 57.84 | 58.73 | **58.28** |
| forwards_staying_high_mean | 1.39 | 1.42 | **1.41** |
| in_shape_at_turnover_pct | 51.39 | 46.67 | **49.03** |
| mid_recovery_speed_mps_0_5s | 6.17 | 6.02 | **6.10** |
| mid_sprint_share_0_5s | 55.84 | 52.43 | **54.13** |
| mid_sprint_share_0_5s_7mps | 44.53 | 41.24 | **42.89** |
| outfield_stamina_end_permille | 912.6 | 910.9 | **911.7** |
| pct_outfield_behind_ball_at_3s | 74.87 | 76.97 | **75.92** |
| pct_outfield_behind_ball_at_6s | 80.56 | 72.01 | **76.28** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 4.07 | 14.19 | **9.13** |
| time_to_shape_s | 0.96 | 1.07 | **1.01** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 11.84 | 18.12 | **14.98** |
| time_to_shape_static_s | 1.12 | 0.91 | **1.01** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.52 | 17.70 | **18.61** |
| cluster_pct | 1.91 | 3.71 | **2.81** |
| depth_m | 41.17 | 41.02 | **41.09** |
| forward_options_mean | 0.58 | 0.57 | **0.57** |
| nearest_option_dist_m | 13.54 | 13.27 | **13.41** |
| open_options_mean | 3.03 | 3.09 | **3.06** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 64.10 | 63.31 | **63.70** |
| passes_completed_tracked | 106.7 | 113.3 | **110** |
| release_pass_completed_pct | 0 | 13.33 | **6.67** |
| releases_per_10min | 2.66 | 2.67 | **2.66** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 2 | 1.33 | **1.67** |
| ticks_with_le1_option_pct | 30.06 | 30.88 | **30.47** |
| width_m | 44.57 | 45.51 | **45.04** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.82 | 9.86 | **9.84** |
| accel_gt10_pct | 34.14 | 34.31 | **34.23** |
| accel_mean_mps2 | 9.80 | 9.85 | **9.82** |
| class_time_pct.0 | 6.03 | 5.77 | **5.90** |
| class_time_pct.1 | 3.08 | 3.04 | **3.06** |
| class_time_pct.2 | 70.26 | 69.66 | **69.96** |
| class_time_pct.3 | 20.63 | 21.53 | **21.08** |
| dspeed_max_mps_per_tick | 6.70 | 7.01 | **6.85** |
| heading_change_p95_deg_per_tick_gt3mps | 3.76 | 3.78 | **3.77** |
| heading_change_pct.0_10 | 98.64 | 98.66 | **98.65** |
| heading_change_pct.10_45 | 1.35 | 1.33 | **1.34** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0 | **0** |
| heading_sign_flips_per_player_min | 5.37 | 5.53 | **5.45** |
| lateral_accel_mean_mps2 | 5.88 | 5.91 | **5.90** |
| reversals_per_player_min | 0 | 0 | **0** |
| side_flips_by_class.0_per_player_min | 85.48 | 98.74 | **92.11** |
| side_flips_by_class.0_share_pct | 36.92 | 40.93 | **38.92** |
| side_flips_by_class.1_per_player_min | 27.83 | 23.49 | **25.66** |
| side_flips_by_class.1_share_pct | 6.13 | 5.15 | **5.64** |
| side_flips_by_class.2_per_player_min | 8.96 | 8.63 | **8.79** |
| side_flips_by_class.2_share_pct | 45.07 | 43.22 | **44.15** |
| side_flips_by_class.3_per_player_min | 8.03 | 6.91 | **7.47** |
| side_flips_by_class.3_share_pct | 11.88 | 10.70 | **11.29** |
| side_flips_cause.desired_per_player_min | 5.46 | 5.65 | **5.56** |
| side_flips_cause.filter_per_player_min | 7.11 | 6.95 | **7.03** |
| side_flips_cause.limiter_per_player_min | 0.68 | 0.67 | **0.67** |
| side_flips_cause.sampler_per_player_min | 0.71 | 0.64 | **0.68** |
| side_flips_per_player_min | 13.96 | 13.91 | **13.93** |
| side_flips_schmitt_per_player_min | 33.10 | 31.98 | **32.54** |
| side_flips_speed_ge3_per_player_min | 15.95 | 16.26 | **16.11** |
| side_flips_speed_lt3_per_player_min | 8.52 | 7.58 | **8.05** |
| speed_oscillation_pct | 3.53 | 3.52 | **3.53** |
| turn_rate_mean_deg_per_s | 80.17 | 79.80 | **79.98** |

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
| correction_vel_corrected_p50_mps | 0.36 | 0.37 | **0.36** |
| correction_vel_corrected_p99_mps | 11.50 | 11.21 | **11.35** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 11.78 | 12.56 | **12.17** |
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
| cruise_over72_pct | 35.63 | 37.21 | **36.42** |
| dual_chaser_pct_of_loose | 16.92 | 15.96 | **16.44** |
| dual_chaser_ticks_per_min | 378.8 | 357.1 | **367.9** |
| engagers3_pct_of_carrier_ticks | 0 | 0.03 | **0.01** |
| engagers3_ticks_per_min | 0 | 0.20 | **0.10** |
| mark_steal_per_defender_min | 0.22 | 0.16 | **0.19** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 17.33 | 20.33 | **18.83** |
| headers_clear | 0.33 | 0.67 | **0.50** |
| headers_pass | 15.33 | 17.67 | **16.50** |
| headers_shot | 1.67 | 2 | **1.83** |
| jumps_gk | 3.67 | 1.67 | **2.67** |
| jumps_outfield | 40.33 | 43 | **41.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.17 | 36.17 | 31-46 |
| width_m | 44.76 | 37.77 | 35-48 |
| stretch_m | 19.25 (outside) | 16.47 (outside) | 7-16 |
| nearest_mate_mean_m | 12.10 | 10.62 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.94 | 5.64 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 professional vs semi_pro (10 min x 3 seeds from 7)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 7 --minutes 10 --home-difficulty professional --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 7 | `48fc995a006ec075` | |
| 8 | `a92e35e2c952a86a` | |
| 9 | `b642f8c9c9956598` | |

Match meta (mean over seeds): goals_total = 3, open_play_minutes = 10, open_play_pct_of_ticks = 95.91, shots_total = 11.33, ticks_simulated = 37541.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 2.33 | **1.50** |
| goals | 1.33 | 1.67 | **1.50** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 79.57 | 80.16 | **79.87** |
| possession_pct | 46.85 | 53.15 | **50** |
| shots | 5 | 6.33 | **5.67** |
| shots_on_target | 2 | 2.33 | **2.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5 | 6.33 | **5.67** |
| goals_per_shot | 0.28 | 0.24 | **0.26** |
| mean_distance_m | 8.80 | 9.62 | **9.21** |
| outside_box_pct | 0 | 13.33 | **6.67** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 5 | 6.33 | **5.67** |
| sot_pct | 44.44 | 34.81 | **39.63** |
| xg | 1.75 | 2.07 | **1.91** |
| xg_per_10min | 1.75 | 2.07 | **1.91** |
| xg_per_shot | 0.32 | 0.32 | **0.32** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 146 | 156 | **151** |
| clearances_per_10min | 5 | 5 | **5** |
| completion.ground_pct | 91.86 | 87.02 | **89.44** |
| completion.lofted_pct | 42.62 | 31.91 | **37.27** |
| completion.switch_pct | 75 | 100 | **87.50** |
| completion.through_pct | 85.70 | 91.98 | **88.84** |
| completion_pct | 75.35 | 76.00 | **75.67** |
| forward_share_pct | 64.55 | 66.21 | **65.38** |
| ground_share_pct | 37.85 | 36.92 | **37.39** |
| intercepted_pct | 19.27 | 20.21 | **19.74** |
| lofted_share_pct | 29.32 | 23.63 | **26.47** |
| mean_length_m | 16.14 | 15.44 | **15.79** |
| restart_passes_per_10min | 7.33 | 8.67 | **8** |
| switch_share_pct | 0.64 | 0.23 | **0.43** |
| through_share_pct | 32.84 | 39.45 | **36.14** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 25.33 | 23.67 | **24.50** |
| interceptions_per_10min | 31.33 | 28 | **29.67** |
| tackle_attempts_per_10min | 14.33 | 19.33 | **16.83** |
| tackle_success_pct | 57.68 | 63.29 | **60.48** |
| tackles_won_per_10min | 8.33 | 11.67 | **10** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.37 | 0.43 | **0.40** |
| closing_down_median_s | 0.08 | 0.03 | **0.06** |
| closing_down_unpressed_pct | 51.88 | 49.22 | **50.55** |
| pressure_share_pct | 34.00 | 29.85 | **31.93** |
| receptions_per_10min | 171.3 | 160 | **165.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 9.72 | 7.41 | **8.56** |
| goals_within_10s_per_10min | 0.67 | 1 | **0.83** |
| high_turnovers_won_per_10min | 6.33 | 10.67 | **8.50** |
| shot_pct_of_high_turnovers | 20.56 | 23.33 | **21.94** |
| shots_within_10s_per_10min | 1.33 | 2.67 | **2** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.33 | 0.33 | **0.83** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 2.33 | **1.50** |
| fouls.challenge_per_10min | 0.33 | 2.33 | **1.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 2.33 | **1.50** |
| fouls_per_yellow | NaN | 3.50 | **3.50** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.33 | 0 | **0.17** |
| penalties_conceded | 0 | 0.33 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0.67 | **0.33** |
| yellow_cards_per_10min | 0 | 0.67 | **0.33** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 11.33 | 11.67 | **11.50** |
| controlled_player_episodes_per_10min | 94 | 94 | **94** |
| episodes_per_10min | 129.7 | 129.7 | **129.7** |
| initiated_per_10min | 64.33 | 65.33 | **64.83** |
| off_ball_episodes_per_10min | 106.7 | 106.7 | **106.7** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 100 | 16.67 | **58.33** |
| catches | 0.67 | 0.33 | **0.50** |
| claims_non_save | 0 | 0.33 | **0.17** |
| dive.count | 1.33 | 1 | **1.17** |
| dive.down_max_ticks | 37.33 | 20.33 | **28.83** |
| dive.down_mean_ticks | 35.50 | 46.33 | **40.92** |
| dive.duration_max_ticks | 51 | 32 | **41.50** |
| dive.duration_mean_ticks | 46.50 | 66.33 | **56.42** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 33.33 | 11.11 | **22.22** |
| dive.live_ball_down.airborne_ticks_per_10min | 7.67 | 15.67 | **11.67** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 7.67 | 15.67 | **11.67** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down_ticks | 7.67 | 15.67 | **11.67** |
| dive.live_ball_down_ticks_per_10min | 7.67 | 15.67 | **11.67** |
| dive.per_10min | 1.33 | 1 | **1.17** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 97.50 | 132.3 | **114.9** |
| excursion_mean_s | 0.63 | 1.31 | **0.97** |
| excursions_gt1s_per_10min | 0.33 | 1 | **0.67** |
| gathers | 0.67 | 0.67 | **0.67** |
| goals_conceded | 1.67 | 1.33 | **1.50** |
| goals_conceded_gk_gt3m_off_line | 0 | 0.33 | **0.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.28 | 0.85 | **1.07** |
| hands.hold_mean_s | 1.92 | 2.55 | **2.24** |
| hands.holds | 0.67 | 0.33 | **0.50** |
| line_dist_at_conceded_shot_mean_m | 1.40 | 2.77 | **2.08** |
| line_dist_max_m | 7.52 | 7.57 | **7.54** |
| line_dist_mean_m | 4.52 | 4.55 | **4.53** |
| parries | 0 | 1 | **0.50** |
| parry_central_rest_pct | NaN | 0 | **0** |
| pct_outside_6yd | 0.45 | 0.33 | **0.39** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 4.33 | 1.67 | **3** |
| rush_per_10min | 4.33 | 1.67 | **3** |
| saves | 0.67 | 1.33 | **1** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.71 | 20.13 | **19.42** |
| attacking.anchor_dist_m.forward | 19.39 | 22.30 | **20.85** |
| attacking.anchor_dist_m.goalkeeper | 2.20 | 2.24 | **2.22** |
| attacking.anchor_dist_m.midfielder | 14.58 | 17.79 | **16.19** |
| attacking.anchor_dist_shape_m.defender | 15.32 | 15.42 | **15.37** |
| attacking.anchor_dist_shape_m.forward | 14.26 | 16.78 | **15.52** |
| attacking.anchor_dist_shape_m.midfielder | 8.56 | 11.35 | **9.95** |
| attacking.bbox_area_m2 | 1841.1 | 1878.4 | **1859.8** |
| attacking.bbox_depth_m | 40.62 | 40.09 | **40.36** |
| attacking.bbox_width_m | 44.24 | 45.24 | **44.74** |
| attacking.length_m | 40.62 | 40.09 | **40.36** |
| attacking.nearest_mate_mean_m | 12.00 | 11.99 | **11.99** |
| attacking.nearest_mate_p10_m | 6.09 | 5.79 | **5.94** |
| attacking.pct_of_open_play | 47.24 | 52.76 | **50** |
| attacking.stretch_m | 19.05 | 19.09 | **19.07** |
| attacking.width_m | 44.24 | 45.24 | **44.74** |
| defending.anchor_dist_m.defender | 17.41 | 17.83 | **17.62** |
| defending.anchor_dist_m.forward | 23.99 | 24.73 | **24.36** |
| defending.anchor_dist_m.goalkeeper | 2.45 | 2.47 | **2.46** |
| defending.anchor_dist_m.midfielder | 16.21 | 17.36 | **16.78** |
| defending.anchor_dist_shape_m.defender | 15.97 | 16.04 | **16.01** |
| defending.anchor_dist_shape_m.forward | 15.49 | 18.39 | **16.94** |
| defending.anchor_dist_shape_m.midfielder | 8.70 | 10.48 | **9.59** |
| defending.bbox_area_m2 | 1442.1 | 1391.5 | **1416.8** |
| defending.bbox_depth_m | 36.72 | 35.29 | **36.01** |
| defending.bbox_width_m | 37.69 | 37.72 | **37.70** |
| defending.length_m | 36.72 | 35.29 | **36.01** |
| defending.line_x_std_m | 5.51 | 4.96 | **5.24** |
| defending.line_x_variance_m2 | 55.39 | 45.96 | **50.67** |
| defending.nearest_mate_mean_m | 10.69 | 10.35 | **10.52** |
| defending.nearest_mate_p10_m | 5.74 | 5.71 | **5.72** |
| defending.pct_of_open_play | 52.76 | 47.24 | **50** |
| defending.pct_outfield_behind_ball | 69.25 | 70.42 | **69.84** |
| defending.stretch_m | 16.70 | 16.12 | **16.41** |
| defending.swarm2_pct | 0.27 | 0.27 | **0.27** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.69 | 37.72 | **37.70** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 24.33 | 25.33 | **24.83** |
| counterpress_pct | 55.37 | 48.72 | **52.04** |
| forward_recovery_speed_mps_0_5s | 6.61 | 7.01 | **6.81** |
| forward_sprint_share_0_5s | 60.31 | 66.64 | **63.47** |
| forward_sprint_share_0_5s_7mps | 51.00 | 57.65 | **54.33** |
| forwards_staying_high_mean | 1.45 | 1.44 | **1.44** |
| in_shape_at_turnover_pct | 50.20 | 53.63 | **51.92** |
| mid_recovery_speed_mps_0_5s | 5.85 | 6.19 | **6.02** |
| mid_sprint_share_0_5s | 49.98 | 55.52 | **52.75** |
| mid_sprint_share_0_5s_7mps | 38.77 | 43.04 | **40.91** |
| outfield_stamina_end_permille | 904.4 | 899.1 | **901.8** |
| pct_outfield_behind_ball_at_3s | 74.32 | 71.16 | **72.74** |
| pct_outfield_behind_ball_at_6s | 76.11 | 78.84 | **77.48** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 7.27 | 9.29 | **8.28** |
| time_to_shape_s | 1.01 | 1.16 | **1.09** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 23.00 | 19.76 | **21.38** |
| time_to_shape_static_s | 0.71 | 0.94 | **0.83** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 17.71 | 20.14 | **18.92** |
| cluster_pct | 3.76 | 5.66 | **4.71** |
| depth_m | 39.96 | 39.48 | **39.72** |
| forward_options_mean | 0.50 | 0.49 | **0.50** |
| nearest_option_dist_m | 13.28 | 12.77 | **13.03** |
| open_options_mean | 3.20 | 3.08 | **3.14** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 62.16 | 68.34 | **65.25** |
| passes_completed_tracked | 111.3 | 120 | **115.7** |
| release_pass_completed_pct | 19.44 | 23.33 | **21.39** |
| releases_per_10min | 4.67 | 2.67 | **3.67** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 1 | 1.33 | **1.17** |
| ticks_with_le1_option_pct | 27.37 | 29.62 | **28.49** |
| width_m | 43.84 | 45.70 | **44.77** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.04 | 10.03 | **10.03** |
| accel_gt10_pct | 35.23 | 35.26 | **35.24** |
| accel_mean_mps2 | 10.01 | 10.02 | **10.01** |
| class_time_pct.0 | 5.88 | 6.33 | **6.11** |
| class_time_pct.1 | 3.12 | 2.89 | **3.01** |
| class_time_pct.2 | 70.58 | 70.88 | **70.73** |
| class_time_pct.3 | 20.41 | 19.90 | **20.16** |
| dspeed_max_mps_per_tick | 6.56 | 6.75 | **6.65** |
| heading_change_p95_deg_per_tick_gt3mps | 3.81 | 3.75 | **3.78** |
| heading_change_pct.0_10 | 98.61 | 98.67 | **98.64** |
| heading_change_pct.10_45 | 1.38 | 1.33 | **1.35** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0 | **0.00** |
| heading_sign_flips_per_player_min | 6.25 | 6.02 | **6.13** |
| lateral_accel_mean_mps2 | 6.01 | 6.07 | **6.04** |
| reversals_per_player_min | 0.01 | 0 | **0.00** |
| side_flips_by_class.0_per_player_min | 100.9 | 94.05 | **97.46** |
| side_flips_by_class.0_share_pct | 39.24 | 39.49 | **39.37** |
| side_flips_by_class.1_per_player_min | 28.44 | 27.29 | **27.86** |
| side_flips_by_class.1_share_pct | 5.86 | 5.25 | **5.56** |
| side_flips_by_class.2_per_player_min | 9.59 | 9.35 | **9.47** |
| side_flips_by_class.2_share_pct | 44.68 | 44.07 | **44.37** |
| side_flips_by_class.3_per_player_min | 7.61 | 8.47 | **8.04** |
| side_flips_by_class.3_share_pct | 10.22 | 11.19 | **10.70** |
| side_flips_cause.desired_per_player_min | 5.90 | 6.13 | **6.02** |
| side_flips_cause.filter_per_player_min | 7.74 | 7.49 | **7.61** |
| side_flips_cause.limiter_per_player_min | 0.78 | 0.71 | **0.74** |
| side_flips_cause.sampler_per_player_min | 0.73 | 0.74 | **0.73** |
| side_flips_per_player_min | 15.15 | 15.06 | **15.11** |
| side_flips_schmitt_per_player_min | 33.28 | 33.25 | **33.26** |
| side_flips_speed_ge3_per_player_min | 17.13 | 17.05 | **17.09** |
| side_flips_speed_lt3_per_player_min | 9.31 | 8.93 | **9.12** |
| speed_oscillation_pct | 3.51 | 3.53 | **3.52** |
| turn_rate_mean_deg_per_s | 80.47 | 79.81 | **80.14** |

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
| correction_vel_corrected_p50_mps | 0.33 | 0.33 | **0.33** |
| correction_vel_corrected_p99_mps | 12.49 | 12.34 | **12.41** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 12.89 | 12.95 | **12.92** |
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
| cruise_over72_pct | 37.10 | 38.32 | **37.71** |
| dual_chaser_pct_of_loose | 15.23 | 18.21 | **16.72** |
| dual_chaser_ticks_per_min | 338.7 | 405.4 | **372.0** |
| engagers3_pct_of_carrier_ticks | 0.02 | 0 | **0.01** |
| engagers3_ticks_per_min | 0.13 | 0 | **0.07** |
| mark_steal_per_defender_min | 0.23 | 0.13 | **0.18** |
| max_simultaneous_chasers | 4.33 | 4.33 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 26.33 | 21 | **23.67** |
| headers_clear | 1 | 0.33 | **0.67** |
| headers_pass | 24.33 | 19 | **21.67** |
| headers_shot | 1 | 1.67 | **1.33** |
| jumps_gk | 2.33 | 2.67 | **2.50** |
| jumps_outfield | 52.67 | 49.33 | **51** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.36 | 36.01 | 31-46 |
| width_m | 44.74 | 37.70 | 35-48 |
| stretch_m | 19.07 (outside) | 16.41 (outside) | 7-16 |
| nearest_mate_mean_m | 11.99 | 10.52 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.94 | 5.72 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 semi_pro vs professional (10 min x 3 seeds from 7)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 7 --minutes 10 --home-difficulty semi_pro --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 7 | `fcbab4eb223fd1f0` | |
| 8 | `a7c5f0228bbb2067` | |
| 9 | `d8a40a02b03cd975` | |

Match meta (mean over seeds): goals_total = 1.67, open_play_minutes = 10.00, open_play_pct_of_ticks = 97.41, shots_total = 7.67, ticks_simulated = 36964.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 2 | **1.67** |
| goals | 0.67 | 1 | **0.83** |
| offsides | 0 | 1 | **0.50** |
| passes_completed_pct | 80.27 | 76.29 | **78.28** |
| possession_pct | 52.00 | 48.00 | **50** |
| shots | 4 | 3.67 | **3.83** |
| shots_on_target | 1.67 | 2 | **1.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 4 | 3.67 | **3.83** |
| goals_per_shot | 0.19 | 0.42 | **0.31** |
| mean_distance_m | 10.35 | 9.86 | **10.11** |
| outside_box_pct | 0 | 0 | **0** |
| penalties | 0 | 0 | **0** |
| per_10min | 4.00 | 3.67 | **3.83** |
| sot_pct | 43.89 | 63.33 | **53.61** |
| xg | 1.15 | 0.80 | **0.98** |
| xg_per_10min | 1.15 | 0.80 | **0.98** |
| xg_per_shot | 0.30 | 0.25 | **0.28** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 144.6 | 169.3 | **157.0** |
| clearances_per_10min | 3.00 | 5.00 | **4.00** |
| completion.ground_pct | 89.71 | 92.13 | **90.92** |
| completion.lofted_pct | 33.35 | 35.80 | **34.58** |
| completion.switch_pct | 0 | 50 | **25** |
| completion.through_pct | 85.55 | 86.94 | **86.24** |
| completion_pct | 75.08 | 74.11 | **74.60** |
| forward_share_pct | 64.19 | 63.09 | **63.64** |
| ground_share_pct | 40.42 | 37.11 | **38.76** |
| intercepted_pct | 22.55 | 20.51 | **21.53** |
| lofted_share_pct | 23.64 | 28.91 | **26.27** |
| mean_length_m | 15.66 | 15.93 | **15.79** |
| restart_passes_per_10min | 7.00 | 4.33 | **5.67** |
| switch_share_pct | 0.24 | 0.97 | **0.61** |
| through_share_pct | 35.94 | 33.99 | **34.96** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 33.99 | 24.33 | **29.16** |
| interceptions_per_10min | 34.66 | 32.66 | **33.66** |
| tackle_attempts_per_10min | 19.66 | 21.66 | **20.66** |
| tackle_success_pct | 52.54 | 64.90 | **58.72** |
| tackles_won_per_10min | 10.33 | 14.00 | **12.16** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.37 | 0.36 | **0.36** |
| closing_down_median_s | 0.03 | 0.05 | **0.04** |
| closing_down_unpressed_pct | 48.47 | 49.33 | **48.90** |
| pressure_share_pct | 29.92 | 30.01 | **29.97** |
| receptions_per_10min | 180.0 | 161.3 | **170.6** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 6.94 | 3.03 | **4.99** |
| goals_within_10s_per_10min | 0.67 | 0.33 | **0.50** |
| high_turnovers_won_per_10min | 10.00 | 11.33 | **10.66** |
| shot_pct_of_high_turnovers | 16.39 | 5.41 | **10.90** |
| shots_within_10s_per_10min | 1.67 | 1.00 | **1.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 1 | **1** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 2 | **1.67** |
| fouls.challenge_per_10min | 0.33 | 1.33 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.impeding_per_10min | 0.67 | 0.33 | **0.50** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 2.00 | **1.67** |
| fouls_per_yellow | 2 | 2 | **2** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.33 | 0.67 | **0.50** |
| yellow_cards_per_10min | 0.33 | 0.67 | **0.50** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 13.66 | 19.33 | **16.50** |
| controlled_player_episodes_per_10min | 105.3 | 103.0 | **104.2** |
| episodes_per_10min | 139.6 | 139.6 | **139.6** |
| initiated_per_10min | 68.66 | 70.99 | **69.82** |
| off_ball_episodes_per_10min | 106.6 | 106.6 | **106.6** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 50 | 33.33 | **41.67** |
| catches | 0.33 | 0.67 | **0.50** |
| claims_non_save | 0.67 | 0.67 | **0.67** |
| dive.count | 1.33 | 2 | **1.67** |
| dive.down_max_ticks | 27.33 | 55.33 | **41.33** |
| dive.down_mean_ticks | 29.17 | 36.17 | **32.67** |
| dive.duration_max_ticks | 38.33 | 87 | **62.67** |
| dive.duration_mean_ticks | 42 | 65.17 | **53.58** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.67 | **0.33** |
| dive.in_goal_scored_pct | 0 | 0 | **0** |
| dive.live_ball_down.airborne_ticks_per_10min | 20.33 | 35.66 | **28.00** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 20.33 | 36.99 | **28.66** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 0 | 6.33 | **3.17** |
| dive.live_ball_down_ticks | 20.33 | 43.33 | **31.83** |
| dive.live_ball_down_ticks_per_10min | 20.33 | 43.33 | **31.83** |
| dive.per_10min | 1.33 | 2.00 | **1.67** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 78 | 129.7 | **103.8** |
| excursion_mean_s | 1.05 | 0.98 | **1.01** |
| excursions_gt1s_per_10min | 1.67 | 1.33 | **1.50** |
| gathers | 1 | 1.33 | **1.17** |
| goals_conceded | 1 | 0.67 | **0.83** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 0 | **0.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.12 | 1.69 | **1.40** |
| hands.hold_mean_s | 1.12 | 1.69 | **1.40** |
| hands.holds | 1 | 1 | **1** |
| line_dist_at_conceded_shot_mean_m | 1.56 | 0.59 | **1.08** |
| line_dist_max_m | 7.78 | 7.63 | **7.70** |
| line_dist_mean_m | 4.57 | 4.59 | **4.58** |
| parries | 0.33 | 1 | **0.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.62 | 0.88 | **0.75** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 3.67 | 5.67 | **4.67** |
| rush_per_10min | 3.67 | 5.67 | **4.67** |
| saves | 0.67 | 1.67 | **1.17** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.18 | 20.01 | **18.60** |
| attacking.anchor_dist_m.forward | 23.55 | 20.33 | **21.94** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.24 | **2.24** |
| attacking.anchor_dist_m.midfielder | 14.77 | 16.34 | **15.56** |
| attacking.anchor_dist_shape_m.defender | 13.69 | 15.30 | **14.49** |
| attacking.anchor_dist_shape_m.forward | 17.62 | 15.16 | **16.39** |
| attacking.anchor_dist_shape_m.midfielder | 8.23 | 10.45 | **9.34** |
| attacking.bbox_area_m2 | 1758.7 | 1897.4 | **1828.0** |
| attacking.bbox_depth_m | 39.66 | 40.76 | **40.21** |
| attacking.bbox_width_m | 43.13 | 45.24 | **44.19** |
| attacking.length_m | 39.66 | 40.76 | **40.21** |
| attacking.nearest_mate_mean_m | 11.67 | 12.18 | **11.92** |
| attacking.nearest_mate_p10_m | 6.00 | 5.99 | **6.00** |
| attacking.pct_of_open_play | 49.43 | 50.57 | **50** |
| attacking.stretch_m | 18.52 | 19.17 | **18.84** |
| attacking.width_m | 43.13 | 45.24 | **44.19** |
| defending.anchor_dist_m.defender | 15.63 | 18.37 | **17.00** |
| defending.anchor_dist_m.forward | 25.81 | 23.40 | **24.60** |
| defending.anchor_dist_m.goalkeeper | 2.47 | 2.48 | **2.48** |
| defending.anchor_dist_m.midfielder | 16.21 | 16.76 | **16.48** |
| defending.anchor_dist_shape_m.defender | 14.35 | 16.00 | **15.17** |
| defending.anchor_dist_shape_m.forward | 18.24 | 16.31 | **17.28** |
| defending.anchor_dist_shape_m.midfielder | 8.55 | 10.08 | **9.32** |
| defending.bbox_area_m2 | 1413.1 | 1495.3 | **1454.2** |
| defending.bbox_depth_m | 36.67 | 36.43 | **36.55** |
| defending.bbox_width_m | 37.19 | 39.09 | **38.14** |
| defending.length_m | 36.67 | 36.43 | **36.55** |
| defending.line_x_std_m | 4.74 | 5.72 | **5.23** |
| defending.line_x_variance_m2 | 43.21 | 54.74 | **48.98** |
| defending.nearest_mate_mean_m | 10.59 | 10.88 | **10.74** |
| defending.nearest_mate_p10_m | 5.98 | 5.87 | **5.92** |
| defending.pct_of_open_play | 50.57 | 49.43 | **50** |
| defending.pct_outfield_behind_ball | 72.52 | 67.23 | **69.88** |
| defending.stretch_m | 16.51 | 16.75 | **16.63** |
| defending.swarm2_pct | 0.18 | 0.27 | **0.22** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.19 | 39.09 | **38.14** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 32.66 | 29.00 | **30.83** |
| counterpress_pct | 58.92 | 60.10 | **59.51** |
| forward_recovery_speed_mps_0_5s | 6.90 | 7.01 | **6.96** |
| forward_sprint_share_0_5s | 65.79 | 67.01 | **66.40** |
| forward_sprint_share_0_5s_7mps | 55.97 | 57.87 | **56.92** |
| forwards_staying_high_mean | 1.43 | 1.29 | **1.36** |
| in_shape_at_turnover_pct | 65.32 | 54.44 | **59.88** |
| mid_recovery_speed_mps_0_5s | 6.36 | 6.16 | **6.26** |
| mid_sprint_share_0_5s | 59.18 | 55.13 | **57.16** |
| mid_sprint_share_0_5s_7mps | 47.11 | 42.78 | **44.94** |
| outfield_stamina_end_permille | 890.3 | 897.4 | **893.9** |
| pct_outfield_behind_ball_at_3s | 76.42 | 71.17 | **73.79** |
| pct_outfield_behind_ball_at_6s | 77.37 | 78.00 | **77.68** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 8.57 | 19.66 | **14.12** |
| time_to_shape_s | 0.91 | 1.17 | **1.04** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 14.56 | 23.00 | **18.78** |
| time_to_shape_static_s | 0.39 | 1.17 | **0.78** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.50 | 17.87 | **18.69** |
| cluster_pct | 4.55 | 5.13 | **4.84** |
| depth_m | 39.83 | 38.94 | **39.39** |
| forward_options_mean | 0.45 | 0.56 | **0.51** |
| nearest_option_dist_m | 13.23 | 13.06 | **13.15** |
| open_options_mean | 3.14 | 3.31 | **3.22** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 65.56 | 60.28 | **62.92** |
| passes_completed_tracked | 107.7 | 127.7 | **117.7** |
| release_pass_completed_pct | 35.56 | 38.89 | **37.22** |
| releases_per_10min | 3.67 | 3.00 | **3.33** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.67 | 0.33 | **0.50** |
| ticks_with_le1_option_pct | 29.08 | 25.53 | **27.31** |
| width_m | 43.05 | 44.42 | **43.74** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.05 | 10.08 | **10.06** |
| accel_gt10_pct | 35.48 | 35.28 | **35.38** |
| accel_mean_mps2 | 10.01 | 10.05 | **10.03** |
| class_time_pct.0 | 6.18 | 6.15 | **6.17** |
| class_time_pct.1 | 2.96 | 2.91 | **2.93** |
| class_time_pct.2 | 71.46 | 71.15 | **71.31** |
| class_time_pct.3 | 19.40 | 19.79 | **19.59** |
| dspeed_max_mps_per_tick | 7.12 | 6.45 | **6.79** |
| heading_change_p95_deg_per_tick_gt3mps | 3.81 | 3.76 | **3.78** |
| heading_change_pct.0_10 | 98.65 | 98.69 | **98.67** |
| heading_change_pct.10_45 | 1.35 | 1.30 | **1.32** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 5.99 | 6.51 | **6.25** |
| lateral_accel_mean_mps2 | 6.15 | 6.05 | **6.10** |
| reversals_per_player_min | 0.00 | 0.01 | **0.00** |
| side_flips_by_class.0_per_player_min | 91.83 | 104.1 | **97.96** |
| side_flips_by_class.0_share_pct | 38.08 | 40.32 | **39.20** |
| side_flips_by_class.1_per_player_min | 29.61 | 26.98 | **28.30** |
| side_flips_by_class.1_share_pct | 5.88 | 4.93 | **5.40** |
| side_flips_by_class.2_per_player_min | 9.44 | 10.01 | **9.73** |
| side_flips_by_class.2_share_pct | 45.26 | 44.83 | **45.05** |
| side_flips_by_class.3_per_player_min | 8.31 | 7.95 | **8.13** |
| side_flips_by_class.3_share_pct | 10.78 | 9.92 | **10.35** |
| side_flips_cause.desired_per_player_min | 5.68 | 6.52 | **6.10** |
| side_flips_cause.filter_per_player_min | 7.73 | 7.76 | **7.75** |
| side_flips_cause.limiter_per_player_min | 0.81 | 0.82 | **0.81** |
| side_flips_cause.sampler_per_player_min | 0.69 | 0.78 | **0.73** |
| side_flips_per_player_min | 14.91 | 15.88 | **15.39** |
| side_flips_schmitt_per_player_min | 34.11 | 33.77 | **33.94** |
| side_flips_speed_ge3_per_player_min | 16.80 | 17.97 | **17.39** |
| side_flips_speed_lt3_per_player_min | 9.03 | 9.41 | **9.22** |
| speed_oscillation_pct | 3.45 | 3.58 | **3.52** |
| turn_rate_mean_deg_per_s | 81.23 | 78.85 | **80.04** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.03 | 0.03 | **0.03** |
| any.events_per_min | 0.10 | 0.10 | **0.10** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.07 | 0.07 | **0.07** |
| any.ticks_per_min | 0.17 | 0.17 | **0.17** |
| correction_vel_corrected_p50_mps | 0.39 | 0.38 | **0.38** |
| correction_vel_corrected_p99_mps | 12.41 | 12.27 | **12.34** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 13.75 | 13.36 | **13.56** |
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
| depth.carrier_episode_mean_ticks | 3 | 3 | **3** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.33 | 7.33 | **7.33** |
| depth.mean_cm | 8.51 | 8.51 | **8.51** |
| depth.onset_closing_speed_mean_mps | 5.50 | 5.50 | **5.50** |
| depth.onset_closing_speed_shallow_mean_mps | 5.50 | 5.50 | **5.50** |
| depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 38.14 | 39.90 | **39.02** |
| dual_chaser_pct_of_loose | 14.75 | 16.21 | **15.48** |
| dual_chaser_ticks_per_min | 329.8 | 362.8 | **346.3** |
| engagers3_pct_of_carrier_ticks | 0.02 | 0 | **0.01** |
| engagers3_ticks_per_min | 0.10 | 0 | **0.05** |
| mark_steal_per_defender_min | 0.14 | 0.17 | **0.16** |
| max_simultaneous_chasers | 3.67 | 4 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 24 | 25 | **24.50** |
| headers_clear | 0.67 | 0.67 | **0.67** |
| headers_pass | 21.67 | 23 | **22.33** |
| headers_shot | 1.67 | 1.33 | **1.50** |
| jumps_gk | 1.67 | 2.33 | **2** |
| jumps_outfield | 55.67 | 55.33 | **55.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.21 | 36.55 | 31-46 |
| width_m | 44.19 | 38.14 | 35-48 |
| stretch_m | 18.84 (outside) | 16.63 (outside) | 7-16 |
| nearest_mate_mean_m | 11.92 | 10.74 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.00 | 5.92 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 world_class vs professional (10 min x 3 seeds from 7)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 7 --minutes 10 --home-difficulty world_class --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 7 | `5f65f28bb00213c6` | |
| 8 | `c515e678404b8912` | |
| 9 | `15443f32336da40d` | |

Match meta (mean over seeds): goals_total = 2.67, open_play_minutes = 10, open_play_pct_of_ticks = 96.42, shots_total = 8.33, ticks_simulated = 37341.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 0 | **0.67** |
| goals | 2 | 0.67 | **1.33** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 77.96 | 81.06 | **79.51** |
| possession_pct | 51.16 | 48.84 | **50** |
| shots | 5.33 | 3 | **4.17** |
| shots_on_target | 2.67 | 2 | **2.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5.33 | 3 | **4.17** |
| goals_per_shot | 0.34 | 0.14 | **0.24** |
| mean_distance_m | 8.41 | 15.69 | **12.05** |
| outside_box_pct | 0 | 0 | **0** |
| penalties | 0 | 0 | **0** |
| per_10min | 5.33 | 3 | **4.17** |
| sot_pct | 47.78 | 60.71 | **54.25** |
| xg | 1.55 | 0.54 | **1.04** |
| xg_per_10min | 1.55 | 0.54 | **1.04** |
| xg_per_shot | 0.28 | 0.13 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 159 | 160.3 | **159.7** |
| clearances_per_10min | 5.67 | 6.67 | **6.17** |
| completion.ground_pct | 88.13 | 94.01 | **91.07** |
| completion.lofted_pct | 43.26 | 42.70 | **42.98** |
| completion.switch_pct | 50 | 50 | **50** |
| completion.through_pct | 89.00 | 90.73 | **89.87** |
| completion_pct | 75.26 | 77.88 | **76.57** |
| forward_share_pct | 60.17 | 61.87 | **61.02** |
| ground_share_pct | 42.35 | 32.15 | **37.25** |
| intercepted_pct | 21.17 | 20.24 | **20.71** |
| lofted_share_pct | 29.14 | 29.59 | **29.36** |
| mean_length_m | 16.50 | 16.51 | **16.50** |
| restart_passes_per_10min | 3.33 | 10.67 | **7** |
| switch_share_pct | 0.42 | 0.41 | **0.41** |
| through_share_pct | 28.51 | 38.26 | **33.39** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 26 | 26 | **26** |
| interceptions_per_10min | 32.33 | 33.67 | **33** |
| tackle_attempts_per_10min | 24.33 | 14.67 | **19.50** |
| tackle_success_pct | 67.45 | 61.43 | **64.44** |
| tackles_won_per_10min | 16.33 | 9 | **12.67** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.31 | 0.32 | **0.32** |
| closing_down_median_s | 0.07 | 0.01 | **0.04** |
| closing_down_unpressed_pct | 48.22 | 54.29 | **51.26** |
| pressure_share_pct | 29.71 | 29.47 | **29.59** |
| receptions_per_10min | 183 | 175.7 | **179.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 4.86 | 2.78 | **3.82** |
| goals_within_10s_per_10min | 0.67 | 0.33 | **0.50** |
| high_turnovers_won_per_10min | 12.67 | 11 | **11.83** |
| shot_pct_of_high_turnovers | 15.14 | 2.78 | **8.96** |
| shots_within_10s_per_10min | 2 | 0.33 | **1.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0.33 | **0.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 0 | **0.67** |
| fouls.challenge_per_10min | 1.33 | 0 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 0 | **0.67** |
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
| carrier_episodes_per_10min | 13.33 | 16.33 | **14.83** |
| controlled_player_episodes_per_10min | 99.67 | 99.33 | **99.50** |
| episodes_per_10min | 137.7 | 137.7 | **137.7** |
| initiated_per_10min | 75.33 | 62.33 | **68.83** |
| off_ball_episodes_per_10min | 108 | 108 | **108** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 66.67 | 50 | **58.33** |
| catches | 0.67 | 0.67 | **0.67** |
| claims_non_save | 0.33 | 0.67 | **0.50** |
| dive.count | 1 | 1.33 | **1.17** |
| dive.down_max_ticks | 23.33 | 12 | **17.67** |
| dive.down_mean_ticks | 30.75 | 15.75 | **23.25** |
| dive.duration_max_ticks | 37 | 23 | **30** |
| dive.duration_mean_ticks | 47 | 26.25 | **36.62** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 0 | 16.67 | **8.33** |
| dive.live_ball_down.airborne_ticks_per_10min | 22 | 11 | **16.50** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 22.67 | 15.67 | **19.17** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 0.33 | 0.33 | **0.33** |
| dive.live_ball_down_ticks | 23 | 16 | **19.50** |
| dive.live_ball_down_ticks_per_10min | 23 | 16 | **19.50** |
| dive.per_10min | 1 | 1.33 | **1.17** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 84 | 44.25 | **64.12** |
| excursion_mean_s | 0.78 | 0.74 | **0.76** |
| excursions_gt1s_per_10min | 1 | 2 | **1.50** |
| gathers | 1 | 1 | **1** |
| goals_conceded | 0.67 | 2 | **1.33** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 1 | **0.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.82 | 0.81 | **0.81** |
| hands.hold_mean_s | 1.17 | 0.88 | **1.03** |
| hands.holds | 1 | 1.33 | **1.17** |
| line_dist_at_conceded_shot_mean_m | 1.03 | 4.44 | **2.73** |
| line_dist_max_m | 7.14 | 7.56 | **7.35** |
| line_dist_mean_m | 4.56 | 4.59 | **4.57** |
| parries | 0.67 | 0.33 | **0.50** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.46 | 0.89 | **0.67** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 3.33 | 7 | **5.17** |
| rush_per_10min | 3.33 | 7 | **5.17** |
| saves | 1.33 | 1.33 | **1.33** |
| tips_over | 0 | 0.33 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.71 | 19.63 | **18.67** |
| attacking.anchor_dist_m.forward | 21.49 | 21.41 | **21.45** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.24 | **2.24** |
| attacking.anchor_dist_m.midfielder | 15.17 | 16.09 | **15.63** |
| attacking.anchor_dist_shape_m.defender | 14.32 | 15.27 | **14.80** |
| attacking.anchor_dist_shape_m.forward | 15.56 | 16.70 | **16.13** |
| attacking.anchor_dist_shape_m.midfielder | 8.86 | 9.77 | **9.32** |
| attacking.bbox_area_m2 | 1802.6 | 1821.9 | **1812.3** |
| attacking.bbox_depth_m | 40.61 | 39.59 | **40.10** |
| attacking.bbox_width_m | 43.27 | 44.77 | **44.02** |
| attacking.length_m | 40.61 | 39.59 | **40.10** |
| attacking.nearest_mate_mean_m | 11.93 | 11.82 | **11.87** |
| attacking.nearest_mate_p10_m | 6.03 | 5.71 | **5.87** |
| attacking.pct_of_open_play | 51.13 | 48.87 | **50** |
| attacking.stretch_m | 18.73 | 18.84 | **18.78** |
| attacking.width_m | 43.27 | 44.77 | **44.02** |
| defending.anchor_dist_m.defender | 16.39 | 18.03 | **17.21** |
| defending.anchor_dist_m.forward | 24.62 | 24.14 | **24.38** |
| defending.anchor_dist_m.goalkeeper | 2.52 | 2.49 | **2.51** |
| defending.anchor_dist_m.midfielder | 15.62 | 16.66 | **16.14** |
| defending.anchor_dist_shape_m.defender | 15.48 | 15.65 | **15.57** |
| defending.anchor_dist_shape_m.forward | 17.42 | 17.44 | **17.43** |
| defending.anchor_dist_shape_m.midfielder | 8.83 | 9.62 | **9.23** |
| defending.bbox_area_m2 | 1391.6 | 1417.3 | **1404.5** |
| defending.bbox_depth_m | 35.85 | 35.76 | **35.81** |
| defending.bbox_width_m | 37.38 | 37.88 | **37.63** |
| defending.length_m | 35.85 | 35.76 | **35.81** |
| defending.line_x_std_m | 5.04 | 4.93 | **4.98** |
| defending.line_x_variance_m2 | 47.65 | 43.64 | **45.64** |
| defending.nearest_mate_mean_m | 10.44 | 10.57 | **10.50** |
| defending.nearest_mate_p10_m | 5.71 | 5.67 | **5.69** |
| defending.pct_of_open_play | 48.87 | 51.13 | **50** |
| defending.pct_outfield_behind_ball | 71.97 | 69.45 | **70.71** |
| defending.stretch_m | 16.41 | 16.35 | **16.38** |
| defending.swarm2_pct | 3.20 | 0.16 | **1.68** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.38 | 37.88 | **37.63** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 29.67 | 30.67 | **30.17** |
| counterpress_pct | 63.65 | 49.02 | **56.34** |
| forward_recovery_speed_mps_0_5s | 6.97 | 6.92 | **6.94** |
| forward_sprint_share_0_5s | 66.35 | 64.80 | **65.58** |
| forward_sprint_share_0_5s_7mps | 57.44 | 55.67 | **56.56** |
| forwards_staying_high_mean | 1.29 | 1.25 | **1.27** |
| in_shape_at_turnover_pct | 54.57 | 57.78 | **56.18** |
| mid_recovery_speed_mps_0_5s | 6.17 | 6.31 | **6.24** |
| mid_sprint_share_0_5s | 55.25 | 57.95 | **56.60** |
| mid_sprint_share_0_5s_7mps | 44.46 | 45.43 | **44.94** |
| outfield_stamina_end_permille | 883.2 | 882.4 | **882.8** |
| pct_outfield_behind_ball_at_3s | 73.05 | 72.31 | **72.68** |
| pct_outfield_behind_ball_at_6s | 80.87 | 80.13 | **80.50** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 11.29 | 13.15 | **12.22** |
| time_to_shape_s | 0.91 | 0.94 | **0.92** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 21.63 | 21.53 | **21.58** |
| time_to_shape_static_s | 0.62 | 0.65 | **0.64** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 17.43 | 16.66 | **17.04** |
| cluster_pct | 6.30 | 7.03 | **6.67** |
| depth_m | 40.11 | 38.47 | **39.29** |
| forward_options_mean | 0.49 | 0.58 | **0.53** |
| nearest_option_dist_m | 13.72 | 12.66 | **13.19** |
| open_options_mean | 3.07 | 3.30 | **3.18** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 67.11 | 62.09 | **64.60** |
| passes_completed_tracked | 121.3 | 128 | **124.7** |
| release_pass_completed_pct | 43.33 | 28.33 | **35.83** |
| releases_per_10min | 5.33 | 3.67 | **4.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.67 | 0.67 | **0.67** |
| ticks_with_le1_option_pct | 32.43 | 27.91 | **30.17** |
| width_m | 42.42 | 44.27 | **43.34** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.22 | 10.26 | **10.24** |
| accel_gt10_pct | 36.10 | 36.24 | **36.17** |
| accel_mean_mps2 | 10.19 | 10.22 | **10.21** |
| class_time_pct.0 | 6.54 | 6.28 | **6.41** |
| class_time_pct.1 | 3.09 | 2.93 | **3.01** |
| class_time_pct.2 | 70.34 | 72.00 | **71.17** |
| class_time_pct.3 | 20.03 | 18.79 | **19.41** |
| dspeed_max_mps_per_tick | 6.93 | 6.60 | **6.76** |
| heading_change_p95_deg_per_tick_gt3mps | 3.80 | 3.85 | **3.82** |
| heading_change_pct.0_10 | 98.62 | 98.68 | **98.65** |
| heading_change_pct.10_45 | 1.38 | 1.31 | **1.34** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 5.88 | 6.55 | **6.21** |
| lateral_accel_mean_mps2 | 6.13 | 6.20 | **6.16** |
| reversals_per_player_min | 0.01 | 0.00 | **0.01** |
| side_flips_by_class.0_per_player_min | 90.94 | 102.0 | **96.47** |
| side_flips_by_class.0_share_pct | 38.65 | 39.09 | **38.87** |
| side_flips_by_class.1_per_player_min | 32.45 | 33.36 | **32.91** |
| side_flips_by_class.1_share_pct | 6.54 | 6.00 | **6.27** |
| side_flips_by_class.2_per_player_min | 9.77 | 10.03 | **9.90** |
| side_flips_by_class.2_share_pct | 44.62 | 44.17 | **44.39** |
| side_flips_by_class.3_per_player_min | 7.86 | 9.35 | **8.60** |
| side_flips_by_class.3_share_pct | 10.20 | 10.75 | **10.47** |
| side_flips_cause.desired_per_player_min | 6.01 | 6.73 | **6.37** |
| side_flips_cause.filter_per_player_min | 7.83 | 8.10 | **7.97** |
| side_flips_cause.limiter_per_player_min | 0.86 | 0.75 | **0.81** |
| side_flips_cause.sampler_per_player_min | 0.69 | 0.76 | **0.73** |
| side_flips_per_player_min | 15.40 | 16.35 | **15.87** |
| side_flips_schmitt_per_player_min | 35.17 | 34.83 | **35.00** |
| side_flips_speed_ge3_per_player_min | 16.99 | 17.92 | **17.45** |
| side_flips_speed_lt3_per_player_min | 10.21 | 11.05 | **10.63** |
| speed_oscillation_pct | 3.57 | 3.63 | **3.60** |
| turn_rate_mean_deg_per_s | 80.85 | 80.29 | **80.57** |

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
| correction_vel_corrected_p50_mps | 0.31 | 0.33 | **0.32** |
| correction_vel_corrected_p99_mps | 11.81 | 12.38 | **12.10** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 14.46 | 13.19 | **13.82** |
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
| cruise_over72_pct | 38.57 | 39.61 | **39.09** |
| dual_chaser_pct_of_loose | 14.53 | 16.34 | **15.44** |
| dual_chaser_ticks_per_min | 343.1 | 386.4 | **364.7** |
| engagers3_pct_of_carrier_ticks | 0.06 | 0.03 | **0.04** |
| engagers3_ticks_per_min | 0.37 | 0.17 | **0.27** |
| mark_steal_per_defender_min | 0.10 | 0.17 | **0.14** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 30 | 25 | **27.50** |
| headers_clear | 0.33 | 1 | **0.67** |
| headers_pass | 29.33 | 22.67 | **26** |
| headers_shot | 0.33 | 1.33 | **0.83** |
| jumps_gk | 1 | 2 | **1.50** |
| jumps_outfield | 62.33 | 61 | **61.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.10 | 35.81 | 31-46 |
| width_m | 44.02 | 37.63 | 35-48 |
| stretch_m | 18.78 (outside) | 16.38 (outside) | 7-16 |
| nearest_mate_mean_m | 11.87 | 10.50 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.87 | 5.69 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 professional vs world_class (10 min x 3 seeds from 7)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 7 --minutes 10 --home-difficulty professional --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 7 | `0febc367af95b7b2` | |
| 8 | `42a5516cd0a99214` | |
| 9 | `9dcf449414d7ba3a` | |

Match meta (mean over seeds): goals_total = 1.33, open_play_minutes = 10, open_play_pct_of_ticks = 97.43, shots_total = 7.67, ticks_simulated = 36952.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 3 | **1.83** |
| goals | 0.67 | 0.67 | **0.67** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 80.49 | 78.72 | **79.60** |
| possession_pct | 48.17 | 51.83 | **50** |
| shots | 1.67 | 6 | **3.83** |
| shots_on_target | 1 | 2.67 | **1.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 1.67 | 6 | **3.83** |
| goals_per_shot | 0.44 | 0.13 | **0.29** |
| mean_distance_m | 8.86 | 14.69 | **11.78** |
| outside_box_pct | 0 | 18.10 | **9.05** |
| penalties | 1 | 0 | **0.50** |
| per_10min | 1.67 | 6 | **3.83** |
| sot_pct | 77.78 | 45.40 | **61.59** |
| xg | 1.10 | 0.86 | **0.98** |
| xg_per_10min | 1.10 | 0.86 | **0.98** |
| xg_per_shot | 0.62 | 0.15 | **0.38** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 165 | 161.7 | **163.3** |
| clearances_per_10min | 7.67 | 2.33 | **5** |
| completion.ground_pct | 93.78 | 89.55 | **91.67** |
| completion.lofted_pct | 31.51 | 33.89 | **32.70** |
| completion.switch_pct | 100 | 66.67 | **83.33** |
| completion.through_pct | 89.27 | 90.36 | **89.82** |
| completion_pct | 75.92 | 75.09 | **75.51** |
| forward_share_pct | 63.73 | 56.89 | **60.31** |
| ground_share_pct | 32.74 | 40.54 | **36.64** |
| intercepted_pct | 20.41 | 21.31 | **20.86** |
| lofted_share_pct | 25.75 | 26.86 | **26.30** |
| mean_length_m | 16.32 | 15.90 | **16.11** |
| restart_passes_per_10min | 6.67 | 5.67 | **6.17** |
| switch_share_pct | 0.21 | 0.85 | **0.53** |
| through_share_pct | 41.51 | 32.61 | **37.06** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 25.33 | 24.67 | **25** |
| interceptions_per_10min | 34.33 | 33.67 | **34** |
| tackle_attempts_per_10min | 15.33 | 23.33 | **19.33** |
| tackle_success_pct | 50.15 | 68.53 | **59.34** |
| tackles_won_per_10min | 7.67 | 16 | **11.83** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.34 | 0.43 | **0.38** |
| closing_down_median_s | 0 | 0.06 | **0.03** |
| closing_down_unpressed_pct | 50.75 | 55.23 | **52.99** |
| pressure_share_pct | 31.25 | 25.07 | **28.16** |
| receptions_per_10min | 172.7 | 181.7 | **177.2** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 2.78 | 4.44 | **3.61** |
| goals_within_10s_per_10min | 0.33 | 0.67 | **0.50** |
| high_turnovers_won_per_10min | 10 | 11.33 | **10.67** |
| shot_pct_of_high_turnovers | 2.78 | 12.14 | **7.46** |
| shots_within_10s_per_10min | 0.33 | 1.67 | **1** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 2 | 0.33 | **1.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 3 | **1.83** |
| fouls.challenge_per_10min | 0.33 | 1.67 | **1** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0 | **0.17** |
| fouls.impeding_per_10min | 0 | 1.33 | **0.67** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 3 | **1.83** |
| fouls_per_yellow | NaN | 1.67 | **1.67** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 1 | 0 | **0.50** |
| penalties_conceded | 0 | 1 | **0.50** |
| red_cards | 0 | 0.33 | **0.17** |
| red_cards_per_10min | 0 | 0.33 | **0.17** |
| yellow_cards | 0 | 1 | **0.50** |
| yellow_cards_per_10min | 0 | 1 | **0.50** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 15.33 | 11.67 | **13.50** |
| controlled_player_episodes_per_10min | 91.67 | 94.67 | **93.17** |
| episodes_per_10min | 121 | 121 | **121** |
| initiated_per_10min | 56.33 | 64.67 | **60.50** |
| off_ball_episodes_per_10min | 94 | 94 | **94** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 77.78 | 0 | **38.89** |
| catches | 2 | 0 | **1** |
| claims_non_save | 1.33 | 0 | **0.67** |
| dive.count | 3 | 1 | **2** |
| dive.down_max_ticks | 55.33 | 19.67 | **37.50** |
| dive.down_mean_ticks | 32.58 | 19.67 | **26.12** |
| dive.duration_max_ticks | 87 | 23.67 | **55.33** |
| dive.duration_mean_ticks | 52.61 | 23.67 | **38.14** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.67 | 0 | **0.33** |
| dive.in_goal_scored_pct | 11.11 | 33.33 | **22.22** |
| dive.live_ball_down.airborne_ticks_per_10min | 39.67 | 10 | **24.83** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 40 | 10.33 | **25.17** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 0.67 | 1.67 | **1.17** |
| dive.live_ball_down_ticks | 40.67 | 12 | **26.33** |
| dive.live_ball_down_ticks_per_10min | 40.67 | 12 | **26.33** |
| dive.per_10min | 3 | 1 | **2** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 106.4 | 42.33 | **74.39** |
| excursion_mean_s | 0.95 | 1.38 | **1.16** |
| excursions_gt1s_per_10min | 2.67 | 0.67 | **1.67** |
| gathers | 3.33 | 0 | **1.67** |
| goals_conceded | 0.67 | 0.67 | **0.67** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 0 | **0.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.29 | 0 | **1.14** |
| hands.hold_mean_s | 1.40 | NaN | **1.40** |
| hands.holds | 2.67 | 0 | **1.33** |
| line_dist_at_conceded_shot_mean_m | 1.21 | 1.27 | **1.24** |
| line_dist_max_m | 10.22 | 7.54 | **8.88** |
| line_dist_mean_m | 4.48 | 4.66 | **4.57** |
| parries | 0.67 | 0.33 | **0.50** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 1.28 | 0.34 | **0.81** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 8.33 | 1.67 | **5** |
| rush_per_10min | 8.33 | 1.67 | **5** |
| saves | 2.67 | 0.33 | **1.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.92 | 22.69 | **20.31** |
| attacking.anchor_dist_m.forward | 23.71 | 22.30 | **23.00** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.25 | **2.24** |
| attacking.anchor_dist_m.midfielder | 16.43 | 16.34 | **16.39** |
| attacking.anchor_dist_shape_m.defender | 15.65 | 17.84 | **16.74** |
| attacking.anchor_dist_shape_m.forward | 17.19 | 18.48 | **17.84** |
| attacking.anchor_dist_shape_m.midfielder | 9.93 | 10.46 | **10.19** |
| attacking.bbox_area_m2 | 1798.6 | 1794.8 | **1796.7** |
| attacking.bbox_depth_m | 39.94 | 38.89 | **39.41** |
| attacking.bbox_width_m | 43.87 | 44.88 | **44.37** |
| attacking.length_m | 39.94 | 38.89 | **39.41** |
| attacking.nearest_mate_mean_m | 11.92 | 11.92 | **11.92** |
| attacking.nearest_mate_p10_m | 5.89 | 6.10 | **5.99** |
| attacking.pct_of_open_play | 49.83 | 50.17 | **50** |
| attacking.stretch_m | 18.68 | 18.77 | **18.73** |
| attacking.width_m | 43.87 | 44.88 | **44.37** |
| defending.anchor_dist_m.defender | 16.48 | 20.72 | **18.60** |
| defending.anchor_dist_m.forward | 26.77 | 24.93 | **25.85** |
| defending.anchor_dist_m.goalkeeper | 2.51 | 2.45 | **2.48** |
| defending.anchor_dist_m.midfielder | 17.29 | 16.59 | **16.94** |
| defending.anchor_dist_shape_m.defender | 16.23 | 17.79 | **17.01** |
| defending.anchor_dist_shape_m.forward | 18.25 | 19.64 | **18.94** |
| defending.anchor_dist_shape_m.midfielder | 9.59 | 10.17 | **9.88** |
| defending.bbox_area_m2 | 1381.4 | 1391.2 | **1386.3** |
| defending.bbox_depth_m | 35.61 | 35.08 | **35.35** |
| defending.bbox_width_m | 37.36 | 37.81 | **37.59** |
| defending.length_m | 35.61 | 35.08 | **35.35** |
| defending.line_x_std_m | 5.10 | 5.28 | **5.19** |
| defending.line_x_variance_m2 | 47.66 | 50.92 | **49.29** |
| defending.nearest_mate_mean_m | 10.45 | 10.46 | **10.45** |
| defending.nearest_mate_p10_m | 5.58 | 5.74 | **5.66** |
| defending.pct_of_open_play | 50.17 | 49.83 | **50** |
| defending.pct_outfield_behind_ball | 66.90 | 74.83 | **70.86** |
| defending.stretch_m | 16.12 | 16.16 | **16.14** |
| defending.swarm2_pct | 0.10 | 2.07 | **1.09** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.36 | 37.81 | **37.59** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 28.33 | 27.33 | **27.83** |
| counterpress_pct | 58.85 | 58.83 | **58.84** |
| forward_recovery_speed_mps_0_5s | 6.84 | 7.06 | **6.95** |
| forward_sprint_share_0_5s | 64.60 | 67.84 | **66.22** |
| forward_sprint_share_0_5s_7mps | 56.05 | 59.52 | **57.79** |
| forwards_staying_high_mean | 1.83 | 1.37 | **1.60** |
| in_shape_at_turnover_pct | 55.91 | 57.56 | **56.73** |
| mid_recovery_speed_mps_0_5s | 6.18 | 6.14 | **6.16** |
| mid_sprint_share_0_5s | 55.61 | 54.64 | **55.12** |
| mid_sprint_share_0_5s_7mps | 43.53 | 44.48 | **44.01** |
| outfield_stamina_end_permille | 890.6 | 888.2 | **889.4** |
| pct_outfield_behind_ball_at_3s | 69.72 | 73.90 | **71.81** |
| pct_outfield_behind_ball_at_6s | 67.93 | 75.38 | **71.65** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 9.25 | 19.70 | **14.47** |
| time_to_shape_s | 0.95 | 1.23 | **1.09** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 22.80 | 27.04 | **24.92** |
| time_to_shape_static_s | 0.59 | 0.85 | **0.72** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 17.35 | 19.33 | **18.34** |
| cluster_pct | 4.61 | 3.82 | **4.21** |
| depth_m | 38.89 | 37.89 | **38.39** |
| forward_options_mean | 0.65 | 0.35 | **0.50** |
| nearest_option_dist_m | 12.69 | 13.53 | **13.11** |
| open_options_mean | 3.61 | 3.08 | **3.35** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 70.21 | 66.24 | **68.22** |
| passes_completed_tracked | 128 | 120 | **124** |
| release_pass_completed_pct | 17.78 | 35.56 | **26.67** |
| releases_per_10min | 4.67 | 6 | **5.33** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.67 | 0.33 | **0.50** |
| ticks_with_le1_option_pct | 22.74 | 30.64 | **26.69** |
| width_m | 43.40 | 44.32 | **43.86** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.17 | 10.00 | **10.08** |
| accel_gt10_pct | 35.91 | 35.23 | **35.57** |
| accel_mean_mps2 | 10.13 | 9.98 | **10.06** |
| class_time_pct.0 | 6.29 | 6.42 | **6.36** |
| class_time_pct.1 | 2.94 | 3.28 | **3.11** |
| class_time_pct.2 | 71.07 | 72.05 | **71.56** |
| class_time_pct.3 | 19.69 | 18.25 | **18.97** |
| dspeed_max_mps_per_tick | 6.50 | 7.20 | **6.85** |
| heading_change_p95_deg_per_tick_gt3mps | 3.78 | 3.76 | **3.77** |
| heading_change_pct.0_10 | 98.66 | 98.73 | **98.69** |
| heading_change_pct.10_45 | 1.33 | 1.27 | **1.30** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.43 | 6.12 | **6.27** |
| lateral_accel_mean_mps2 | 6.09 | 6.13 | **6.11** |
| reversals_per_player_min | 0.01 | 0.02 | **0.01** |
| side_flips_by_class.0_per_player_min | 100.4 | 94.79 | **97.57** |
| side_flips_by_class.0_share_pct | 38.75 | 39.21 | **38.98** |
| side_flips_by_class.1_per_player_min | 29.07 | 32.02 | **30.55** |
| side_flips_by_class.1_share_pct | 5.24 | 6.76 | **6.00** |
| side_flips_by_class.2_per_player_min | 10.54 | 9.49 | **10.01** |
| side_flips_by_class.2_share_pct | 45.99 | 44.05 | **45.02** |
| side_flips_by_class.3_per_player_min | 8.27 | 8.51 | **8.39** |
| side_flips_by_class.3_share_pct | 10.02 | 9.98 | **10.00** |
| side_flips_cause.desired_per_player_min | 6.70 | 6.26 | **6.48** |
| side_flips_cause.filter_per_player_min | 8.01 | 7.88 | **7.94** |
| side_flips_cause.limiter_per_player_min | 0.74 | 0.73 | **0.74** |
| side_flips_cause.sampler_per_player_min | 0.84 | 0.66 | **0.75** |
| side_flips_per_player_min | 16.29 | 15.52 | **15.90** |
| side_flips_schmitt_per_player_min | 34.52 | 35.14 | **34.83** |
| side_flips_speed_ge3_per_player_min | 18.13 | 17.72 | **17.93** |
| side_flips_speed_lt3_per_player_min | 10.31 | 8.38 | **9.34** |
| speed_oscillation_pct | 3.54 | 3.53 | **3.54** |
| turn_rate_mean_deg_per_s | 80.10 | 78.96 | **79.53** |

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
| correction_vel_corrected_p50_mps | 0.33 | 0.32 | **0.32** |
| correction_vel_corrected_p99_mps | 12.21 | 11.68 | **11.94** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 13.00 | 12.61 | **12.80** |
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
| cruise_over72_pct | 38.59 | 40.23 | **39.41** |
| dual_chaser_pct_of_loose | 17.30 | 14.22 | **15.76** |
| dual_chaser_ticks_per_min | 390.3 | 320.6 | **355.4** |
| engagers3_pct_of_carrier_ticks | 0 | 0.01 | **0.00** |
| engagers3_ticks_per_min | 0 | 0.03 | **0.02** |
| mark_steal_per_defender_min | 0.16 | 0.13 | **0.14** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 24 | 26.67 | **25.33** |
| headers_clear | 0.67 | 0.33 | **0.50** |
| headers_pass | 23.33 | 23 | **23.17** |
| headers_shot | 0 | 3.33 | **1.67** |
| jumps_gk | 3 | 0.67 | **1.83** |
| jumps_outfield | 57.67 | 55.67 | **56.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.41 | 35.35 | 31-46 |
| width_m | 44.37 | 37.59 | 35-48 |
| stretch_m | 18.73 (outside) | 16.14 (outside) | 7-16 |
| nearest_mate_mean_m | 11.92 | 10.45 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.99 | 5.66 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 legendary vs world_class (10 min x 3 seeds from 7)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 7 --minutes 10 --home-difficulty legendary --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 7 | `4930af91cae57932` | |
| 8 | `7905fd277fc88000` | |
| 9 | `7b24c71d15e1a2e5` | |

Match meta (mean over seeds): goals_total = 1, open_play_minutes = 10, open_play_pct_of_ticks = 97.51, shots_total = 6.67, ticks_simulated = 36923.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 2 | 1.33 | **1.67** |
| goals | 0.67 | 0.33 | **0.50** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 77.92 | 79.21 | **78.56** |
| possession_pct | 50.06 | 49.94 | **50** |
| shots | 3.33 | 3.33 | **3.33** |
| shots_on_target | 1.67 | 2.33 | **2** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 3.33 | 3.33 | **3.33** |
| goals_per_shot | 0.13 | 0.08 | **0.11** |
| mean_distance_m | 8.48 | 17.28 | **12.88** |
| outside_box_pct | 0 | 20.83 | **10.42** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 3.33 | 3.33 | **3.33** |
| sot_pct | 61.67 | 66.67 | **64.17** |
| xg | 1.09 | 0.33 | **0.71** |
| xg_per_10min | 1.09 | 0.33 | **0.71** |
| xg_per_shot | 0.37 | 0.10 | **0.23** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 161 | 181.7 | **171.3** |
| clearances_per_10min | 2.67 | 6.33 | **4.50** |
| completion.ground_pct | 88.28 | 92.58 | **90.43** |
| completion.lofted_pct | 31.94 | 36.53 | **34.24** |
| completion.switch_pct | 50 | 100 | **75** |
| completion.through_pct | 91.25 | 91.79 | **91.52** |
| completion_pct | 74.15 | 77.51 | **75.83** |
| forward_share_pct | 58.46 | 61.16 | **59.81** |
| ground_share_pct | 42.64 | 41.99 | **42.31** |
| intercepted_pct | 20.99 | 17.76 | **19.38** |
| lofted_share_pct | 26.84 | 26.40 | **26.62** |
| mean_length_m | 16.57 | 16.14 | **16.35** |
| restart_passes_per_10min | 5.67 | 9.33 | **7.50** |
| switch_share_pct | 0.40 | 0.57 | **0.48** |
| through_share_pct | 30.52 | 31.61 | **31.07** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 27 | 24.67 | **25.83** |
| interceptions_per_10min | 32.33 | 33.67 | **33** |
| tackle_attempts_per_10min | 23.33 | 20.67 | **22** |
| tackle_success_pct | 56.24 | 57.69 | **56.96** |
| tackles_won_per_10min | 13 | 12.33 | **12.67** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.30 | 0.39 | **0.34** |
| closing_down_median_s | 0.06 | 0.09 | **0.08** |
| closing_down_unpressed_pct | 57.84 | 59.84 | **58.84** |
| pressure_share_pct | 24.04 | 29.21 | **26.63** |
| receptions_per_10min | 195 | 170 | **182.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 2.78 | **1.39** |
| goals_within_10s_per_10min | 0 | 0.33 | **0.17** |
| high_turnovers_won_per_10min | 8.33 | 10.67 | **9.50** |
| shot_pct_of_high_turnovers | 13.10 | 17.22 | **15.16** |
| shots_within_10s_per_10min | 1 | 2 | **1.50** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 0.67 | **0.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 2 | 1.33 | **1.67** |
| fouls.challenge_per_10min | 1 | 0.67 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.67 | 0.33 | **0.50** |
| fouls.impeding_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 2 | 1.33 | **1.67** |
| fouls_per_yellow | 3 | 2 | **2.50** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.33 | 0 | **0.17** |
| penalties_conceded | 0 | 0.33 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.33 | 0.33 | **0.33** |
| yellow_cards_per_10min | 0.33 | 0.33 | **0.33** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 16 | 18 | **17** |
| controlled_player_episodes_per_10min | 117.7 | 115 | **116.3** |
| episodes_per_10min | 162 | 162 | **162** |
| initiated_per_10min | 78 | 84 | **81** |
| off_ball_episodes_per_10min | 128 | 128 | **128** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 62.50 | 100 | **81.25** |
| catches | 1.33 | 1 | **1.17** |
| claims_non_save | 0 | 1 | **0.50** |
| dive.count | 2.33 | 1.67 | **2** |
| dive.down_max_ticks | 40 | 32.67 | **36.33** |
| dive.down_mean_ticks | 47.05 | 32.92 | **39.98** |
| dive.duration_max_ticks | 63.33 | 52.67 | **58** |
| dive.duration_mean_ticks | 69.10 | 56.50 | **62.80** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 1.33 | 0 | **0.67** |
| dive.in_goal_scored_pct | 6.67 | 0 | **3.33** |
| dive.live_ball_down.airborne_ticks_per_10min | 46.33 | 13.33 | **29.83** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 46.67 | 14 | **30.33** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 0 | 11 | **5.50** |
| dive.live_ball_down_ticks | 46.67 | 25 | **35.83** |
| dive.live_ball_down_ticks_per_10min | 46.67 | 25 | **35.83** |
| dive.per_10min | 2.33 | 1.67 | **2** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 134.8 | 86.83 | **110.8** |
| excursion_mean_s | 0.66 | 1.20 | **0.93** |
| excursions_gt1s_per_10min | 0 | 2.33 | **1.17** |
| gathers | 1.33 | 2 | **1.67** |
| goals_conceded | 0.33 | 0.67 | **0.50** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 0 | **0.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.49 | 1.43 | **1.46** |
| hands.hold_mean_s | 2.02 | 0.91 | **1.46** |
| hands.holds | 1.33 | 2 | **1.67** |
| line_dist_at_conceded_shot_mean_m | 1.05 | 0.93 | **0.99** |
| line_dist_max_m | 6.91 | 8.59 | **7.75** |
| line_dist_mean_m | 4.51 | 4.62 | **4.56** |
| parries | 0.67 | 0 | **0.33** |
| parry_central_rest_pct | 0 | NaN | **0** |
| pct_outside_6yd | 0.18 | 0.67 | **0.43** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 1.67 | 3.33 | **2.50** |
| rush_per_10min | 1.67 | 3.33 | **2.50** |
| saves | 2 | 1 | **1.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 15.72 | 20.62 | **18.17** |
| attacking.anchor_dist_m.forward | 23.77 | 22.99 | **23.38** |
| attacking.anchor_dist_m.goalkeeper | 2.23 | 2.26 | **2.24** |
| attacking.anchor_dist_m.midfielder | 14.72 | 15.61 | **15.17** |
| attacking.anchor_dist_shape_m.defender | 13.47 | 16.12 | **14.80** |
| attacking.anchor_dist_shape_m.forward | 17.96 | 19.20 | **18.58** |
| attacking.anchor_dist_shape_m.midfielder | 8.82 | 10.25 | **9.54** |
| attacking.bbox_area_m2 | 1731.3 | 1853.4 | **1792.3** |
| attacking.bbox_depth_m | 39.14 | 39.80 | **39.47** |
| attacking.bbox_width_m | 43.12 | 45.24 | **44.18** |
| attacking.length_m | 39.14 | 39.80 | **39.47** |
| attacking.nearest_mate_mean_m | 11.75 | 11.96 | **11.86** |
| attacking.nearest_mate_p10_m | 5.98 | 5.74 | **5.86** |
| attacking.pct_of_open_play | 48.47 | 51.53 | **50** |
| attacking.stretch_m | 18.36 | 19.10 | **18.73** |
| attacking.width_m | 43.12 | 45.24 | **44.18** |
| defending.anchor_dist_m.defender | 15.34 | 19.59 | **17.47** |
| defending.anchor_dist_m.forward | 26.32 | 24.65 | **25.49** |
| defending.anchor_dist_m.goalkeeper | 2.51 | 2.47 | **2.49** |
| defending.anchor_dist_m.midfielder | 14.92 | 16.03 | **15.48** |
| defending.anchor_dist_shape_m.defender | 14.82 | 16.65 | **15.74** |
| defending.anchor_dist_shape_m.forward | 19.52 | 20.09 | **19.81** |
| defending.anchor_dist_shape_m.midfielder | 9.24 | 10.32 | **9.78** |
| defending.bbox_area_m2 | 1376.3 | 1448.5 | **1412.4** |
| defending.bbox_depth_m | 35.67 | 35.98 | **35.82** |
| defending.bbox_width_m | 37.23 | 38.57 | **37.90** |
| defending.length_m | 35.67 | 35.98 | **35.82** |
| defending.line_x_std_m | 5.01 | 5.49 | **5.25** |
| defending.line_x_variance_m2 | 45.34 | 50.33 | **47.83** |
| defending.nearest_mate_mean_m | 10.25 | 10.59 | **10.42** |
| defending.nearest_mate_p10_m | 5.30 | 5.60 | **5.45** |
| defending.pct_of_open_play | 51.53 | 48.47 | **50** |
| defending.pct_outfield_behind_ball | 71.09 | 70.48 | **70.79** |
| defending.stretch_m | 16.21 | 16.52 | **16.37** |
| defending.swarm2_pct | 2.08 | 2.86 | **2.47** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.23 | 38.57 | **37.90** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 25.33 | 24.67 | **25** |
| counterpress_pct | 49.70 | 59.44 | **54.57** |
| forward_recovery_speed_mps_0_5s | 6.92 | 6.89 | **6.91** |
| forward_sprint_share_0_5s | 65.32 | 65.27 | **65.29** |
| forward_sprint_share_0_5s_7mps | 55.92 | 56.62 | **56.27** |
| forwards_staying_high_mean | 1.52 | 1.44 | **1.48** |
| in_shape_at_turnover_pct | 55.62 | 58.64 | **57.13** |
| mid_recovery_speed_mps_0_5s | 6.06 | 6.22 | **6.14** |
| mid_sprint_share_0_5s | 53.97 | 55.63 | **54.80** |
| mid_sprint_share_0_5s_7mps | 42.04 | 44.25 | **43.15** |
| outfield_stamina_end_permille | 881.5 | 881.1 | **881.3** |
| pct_outfield_behind_ball_at_3s | 75.92 | 72.56 | **74.24** |
| pct_outfield_behind_ball_at_6s | 76.04 | 74.56 | **75.30** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 12.34 | 13.89 | **13.11** |
| time_to_shape_s | 0.95 | 0.87 | **0.91** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 21.19 | 20.56 | **20.87** |
| time_to_shape_static_s | 0.82 | 0.76 | **0.79** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 15.51 | 15.60 | **15.56** |
| cluster_pct | 5.87 | 6.06 | **5.96** |
| depth_m | 38.82 | 38.14 | **38.48** |
| forward_options_mean | 0.52 | 0.58 | **0.55** |
| nearest_option_dist_m | 12.79 | 12.37 | **12.58** |
| open_options_mean | 3.26 | 3.44 | **3.35** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 75.81 | 73.54 | **74.68** |
| passes_completed_tracked | 119.7 | 142 | **130.8** |
| release_pass_completed_pct | 73.33 | 16.67 | **45** |
| releases_per_10min | 3 | 4.67 | **3.83** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0 | 0 | **0** |
| ticks_with_le1_option_pct | 29.58 | 23.43 | **26.51** |
| width_m | 42.70 | 44.49 | **43.59** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.45 | 10.33 | **10.39** |
| accel_gt10_pct | 37.35 | 36.57 | **36.96** |
| accel_mean_mps2 | 10.43 | 10.30 | **10.36** |
| class_time_pct.0 | 6.41 | 6.56 | **6.48** |
| class_time_pct.1 | 3.53 | 3.03 | **3.28** |
| class_time_pct.2 | 71.53 | 70.53 | **71.03** |
| class_time_pct.3 | 18.53 | 19.88 | **19.21** |
| dspeed_max_mps_per_tick | 6.38 | 7.05 | **6.71** |
| heading_change_p95_deg_per_tick_gt3mps | 3.80 | 3.79 | **3.79** |
| heading_change_pct.0_10 | 98.60 | 98.63 | **98.62** |
| heading_change_pct.10_45 | 1.39 | 1.36 | **1.38** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.53 | 6.91 | **6.72** |
| lateral_accel_mean_mps2 | 6.32 | 6.23 | **6.28** |
| reversals_per_player_min | 0 | 0.01 | **0.00** |
| side_flips_by_class.0_per_player_min | 96.76 | 103.1 | **99.93** |
| side_flips_by_class.0_share_pct | 36.72 | 40.40 | **38.56** |
| side_flips_by_class.1_per_player_min | 35.27 | 34.30 | **34.78** |
| side_flips_by_class.1_share_pct | 7.40 | 6.22 | **6.81** |
| side_flips_by_class.2_per_player_min | 10.58 | 10.39 | **10.48** |
| side_flips_by_class.2_share_pct | 45.06 | 43.75 | **44.40** |
| side_flips_by_class.3_per_player_min | 9.82 | 8.11 | **8.97** |
| side_flips_by_class.3_share_pct | 10.82 | 9.63 | **10.23** |
| side_flips_cause.desired_per_player_min | 6.25 | 6.75 | **6.50** |
| side_flips_cause.filter_per_player_min | 8.90 | 8.09 | **8.49** |
| side_flips_cause.limiter_per_player_min | 0.83 | 1.06 | **0.94** |
| side_flips_cause.sampler_per_player_min | 0.83 | 0.85 | **0.84** |
| side_flips_per_player_min | 16.81 | 16.75 | **16.78** |
| side_flips_schmitt_per_player_min | 36.89 | 35.65 | **36.27** |
| side_flips_speed_ge3_per_player_min | 18.72 | 18.69 | **18.71** |
| side_flips_speed_lt3_per_player_min | 10.35 | 10.15 | **10.25** |
| speed_oscillation_pct | 3.65 | 3.65 | **3.65** |
| turn_rate_mean_deg_per_s | 82.41 | 80.78 | **81.59** |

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
| correction_vel_corrected_p50_mps | 0.30 | 0.32 | **0.31** |
| correction_vel_corrected_p99_mps | 11.74 | 12.25 | **12.00** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 14.65 | 12.99 | **13.82** |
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
| cruise_over72_pct | 39.24 | 40.52 | **39.88** |
| dual_chaser_pct_of_loose | 15.83 | 15.81 | **15.82** |
| dual_chaser_ticks_per_min | 387.8 | 387.1 | **387.5** |
| engagers3_pct_of_carrier_ticks | 0.22 | 0.01 | **0.11** |
| engagers3_ticks_per_min | 1.17 | 0.07 | **0.62** |
| mark_steal_per_defender_min | 0.25 | 0.20 | **0.22** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 30.33 | 28.33 | **29.33** |
| headers_clear | 1 | 0.33 | **0.67** |
| headers_pass | 28.33 | 25 | **26.67** |
| headers_shot | 1 | 3 | **2** |
| jumps_gk | 2 | 2.67 | **2.33** |
| jumps_outfield | 68.33 | 59.33 | **63.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.47 | 35.82 | 31-46 |
| width_m | 44.18 | 37.90 | 35-48 |
| stretch_m | 18.73 (outside) | 16.37 (outside) | 7-16 |
| nearest_mate_mean_m | 11.86 | 10.42 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.86 | 5.45 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 world_class vs legendary (10 min x 3 seeds from 7)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 7 --minutes 10 --home-difficulty world_class --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 7 | `c1e045e0b3d892df` | |
| 8 | `261046cf578cc9e1` | |
| 9 | `169fa0a31131a092` | |

Match meta (mean over seeds): goals_total = 1, open_play_minutes = 10, open_play_pct_of_ticks = 97.73, shots_total = 4, ticks_simulated = 36839.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.67 | 1.67 | **1.67** |
| goals | 0 | 1 | **0.50** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 79.43 | 81.01 | **80.22** |
| possession_pct | 52.88 | 47.12 | **50** |
| shots | 1.67 | 2.33 | **2** |
| shots_on_target | 1 | 2 | **1.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 1.67 | 2.33 | **2** |
| goals_per_shot | 0 | 0.33 | **0.17** |
| mean_distance_m | 11.37 | 8.72 | **10.05** |
| outside_box_pct | 0 | 0 | **0** |
| penalties | 0 | 0 | **0** |
| per_10min | 1.67 | 2.33 | **2** |
| sot_pct | 77.78 | 83.33 | **80.56** |
| xg | 0.30 | 0.61 | **0.45** |
| xg_per_10min | 0.30 | 0.61 | **0.45** |
| xg_per_shot | 0.19 | 0.25 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 163 | 171.3 | **167.2** |
| clearances_per_10min | 2 | 4.33 | **3.17** |
| completion.ground_pct | 90.05 | 90.78 | **90.41** |
| completion.lofted_pct | 30.79 | 27.37 | **29.08** |
| completion.switch_pct | 0 | 0 | **0** |
| completion.through_pct | 90.08 | 93.58 | **91.83** |
| completion_pct | 75.41 | 77.23 | **76.32** |
| forward_share_pct | 58.03 | 60.76 | **59.40** |
| ground_share_pct | 42.21 | 43.53 | **42.87** |
| intercepted_pct | 18.25 | 19.04 | **18.64** |
| lofted_share_pct | 24.76 | 23.03 | **23.89** |
| mean_length_m | 15.89 | 15.88 | **15.89** |
| restart_passes_per_10min | 6.67 | 6.67 | **6.67** |
| switch_share_pct | 0.45 | 0.76 | **0.61** |
| through_share_pct | 33.03 | 33.44 | **33.24** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 23.67 | 23.33 | **23.50** |
| interceptions_per_10min | 32.67 | 30 | **31.33** |
| tackle_attempts_per_10min | 22.67 | 31.33 | **27** |
| tackle_success_pct | 74.22 | 64.06 | **69.14** |
| tackles_won_per_10min | 17 | 20 | **18.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.31 | 0.29 | **0.30** |
| closing_down_median_s | 0.02 | 0.02 | **0.02** |
| closing_down_unpressed_pct | 58.06 | 53.37 | **55.72** |
| pressure_share_pct | 25.04 | 29.97 | **27.50** |
| receptions_per_10min | 189 | 177.3 | **183.2** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 5.41 | **2.71** |
| goals_within_10s_per_10min | 0 | 0.67 | **0.33** |
| high_turnovers_won_per_10min | 12.67 | 10.67 | **11.67** |
| shot_pct_of_high_turnovers | 8.35 | 10.82 | **9.59** |
| shots_within_10s_per_10min | 1 | 1.33 | **1.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 1 | **1** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.67 | 1.67 | **1.67** |
| fouls.challenge_per_10min | 1 | 0.33 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.67 | **0.33** |
| fouls.impeding_per_10min | 0.67 | 0.67 | **0.67** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.67 | 1.67 | **1.67** |
| fouls_per_yellow | 3 | 2.50 | **2.75** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.33 | 0.67 | **0.50** |
| yellow_cards_per_10min | 0.33 | 0.67 | **0.50** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 20 | 15.33 | **17.67** |
| controlled_player_episodes_per_10min | 106 | 104.3 | **105.2** |
| episodes_per_10min | 144.7 | 144.7 | **144.7** |
| initiated_per_10min | 69 | 75.67 | **72.33** |
| off_ball_episodes_per_10min | 109.3 | 109.3 | **109.3** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 75 | 33.33 | **54.17** |
| catches | 0.67 | 0.67 | **0.67** |
| claims_non_save | 0.33 | 0 | **0.17** |
| dive.count | 1.33 | 1 | **1.17** |
| dive.down_max_ticks | 24.67 | 24.33 | **24.50** |
| dive.down_mean_ticks | 37 | 21.25 | **29.12** |
| dive.duration_max_ticks | 33 | 38.67 | **35.83** |
| dive.duration_mean_ticks | 49.50 | 40.75 | **45.12** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 22.22 | 0 | **11.11** |
| dive.live_ball_down.airborne_ticks_per_10min | 8 | 19.67 | **13.83** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 8 | 20 | **14** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 0 | 1.67 | **0.83** |
| dive.live_ball_down_ticks | 8 | 21.67 | **14.83** |
| dive.live_ball_down_ticks_per_10min | 8 | 21.67 | **14.83** |
| dive.per_10min | 1.33 | 1 | **1.17** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 103.5 | 73.50 | **88.50** |
| excursion_mean_s | 1.16 | 0.78 | **0.97** |
| excursions_gt1s_per_10min | 0.67 | 0.33 | **0.50** |
| gathers | 1 | 0.67 | **0.83** |
| goals_conceded | 1 | 0 | **0.50** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 0 | **0.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.36 | 0.36 | **0.86** |
| hands.hold_mean_s | 1.36 | 0.54 | **0.95** |
| hands.holds | 1 | 0.67 | **0.83** |
| line_dist_at_conceded_shot_mean_m | 3.02 | 0 | **1.51** |
| line_dist_max_m | 8.86 | 7.46 | **8.16** |
| line_dist_mean_m | 4.55 | 4.62 | **4.59** |
| parries | 0.33 | 1 | **0.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.39 | 0.48 | **0.44** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 2 | 3.67 | **2.83** |
| rush_per_10min | 2 | 3.67 | **2.83** |
| saves | 1 | 1.67 | **1.33** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 16.95 | 20.56 | **18.76** |
| attacking.anchor_dist_m.forward | 23.05 | 20.36 | **21.71** |
| attacking.anchor_dist_m.goalkeeper | 2.22 | 2.25 | **2.23** |
| attacking.anchor_dist_m.midfielder | 15.48 | 16.72 | **16.10** |
| attacking.anchor_dist_shape_m.defender | 14.23 | 16.94 | **15.58** |
| attacking.anchor_dist_shape_m.forward | 19.44 | 15.98 | **17.71** |
| attacking.anchor_dist_shape_m.midfielder | 11.00 | 11.33 | **11.17** |
| attacking.bbox_area_m2 | 1878.1 | 1776.8 | **1827.4** |
| attacking.bbox_depth_m | 41.33 | 38.94 | **40.13** |
| attacking.bbox_width_m | 44.39 | 44.27 | **44.33** |
| attacking.length_m | 41.33 | 38.94 | **40.13** |
| attacking.nearest_mate_mean_m | 12.15 | 11.74 | **11.95** |
| attacking.nearest_mate_p10_m | 6.63 | 5.70 | **6.16** |
| attacking.pct_of_open_play | 53.58 | 46.42 | **50** |
| attacking.stretch_m | 19.22 | 18.69 | **18.96** |
| attacking.width_m | 44.39 | 44.27 | **44.33** |
| defending.anchor_dist_m.defender | 15.90 | 18.30 | **17.10** |
| defending.anchor_dist_m.forward | 25.91 | 23.67 | **24.79** |
| defending.anchor_dist_m.goalkeeper | 2.53 | 2.51 | **2.52** |
| defending.anchor_dist_m.midfielder | 15.32 | 15.88 | **15.60** |
| defending.anchor_dist_shape_m.defender | 14.80 | 17.13 | **15.96** |
| defending.anchor_dist_shape_m.forward | 20.25 | 18.57 | **19.41** |
| defending.anchor_dist_shape_m.midfielder | 9.73 | 10.97 | **10.35** |
| defending.bbox_area_m2 | 1460.8 | 1319.2 | **1390.0** |
| defending.bbox_depth_m | 36.83 | 33.95 | **35.39** |
| defending.bbox_width_m | 38.24 | 37.29 | **37.77** |
| defending.length_m | 36.83 | 33.95 | **35.39** |
| defending.line_x_std_m | 5.51 | 4.74 | **5.13** |
| defending.line_x_variance_m2 | 52.51 | 42.28 | **47.39** |
| defending.nearest_mate_mean_m | 10.77 | 9.96 | **10.37** |
| defending.nearest_mate_p10_m | 6.12 | 4.91 | **5.51** |
| defending.pct_of_open_play | 46.42 | 53.58 | **50** |
| defending.pct_outfield_behind_ball | 71.35 | 73.95 | **72.65** |
| defending.stretch_m | 16.70 | 15.70 | **16.20** |
| defending.swarm2_pct | 1.77 | 3.46 | **2.61** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 38.24 | 37.29 | **37.77** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 32 | 30.67 | **31.33** |
| counterpress_pct | 62.22 | 56.27 | **59.25** |
| forward_recovery_speed_mps_0_5s | 7.00 | 6.81 | **6.91** |
| forward_sprint_share_0_5s | 66.98 | 63.13 | **65.06** |
| forward_sprint_share_0_5s_7mps | 57.74 | 54.14 | **55.94** |
| forwards_staying_high_mean | 1.38 | 1.23 | **1.30** |
| in_shape_at_turnover_pct | 59.77 | 51.53 | **55.65** |
| mid_recovery_speed_mps_0_5s | 6.27 | 6.18 | **6.23** |
| mid_sprint_share_0_5s | 57.46 | 54.80 | **56.13** |
| mid_sprint_share_0_5s_7mps | 46.09 | 43.29 | **44.69** |
| outfield_stamina_end_permille | 895.1 | 894.3 | **894.7** |
| pct_outfield_behind_ball_at_3s | 75.41 | 73.92 | **74.67** |
| pct_outfield_behind_ball_at_6s | 79.14 | 82.24 | **80.69** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 12.78 | 10.66 | **11.72** |
| time_to_shape_s | 0.83 | 1.15 | **0.99** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 16.31 | 17.55 | **16.93** |
| time_to_shape_static_s | 0.86 | 0.75 | **0.81** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 16.13 | 14.48 | **15.30** |
| cluster_pct | 3.91 | 6.19 | **5.05** |
| depth_m | 39.39 | 38.23 | **38.81** |
| forward_options_mean | 0.50 | 0.57 | **0.54** |
| nearest_option_dist_m | 13.01 | 12.87 | **12.94** |
| open_options_mean | 3.17 | 3.37 | **3.27** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 71.04 | 74.44 | **72.74** |
| passes_completed_tracked | 121.7 | 134.3 | **128** |
| release_pass_completed_pct | 53.33 | 56.67 | **55** |
| releases_per_10min | 5.33 | 3.67 | **4.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.33 | 1 | **0.67** |
| ticks_with_le1_option_pct | 28.78 | 25.44 | **27.11** |
| width_m | 43.43 | 43.33 | **43.38** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.04 | 10.16 | **10.10** |
| accel_gt10_pct | 35.80 | 36.30 | **36.05** |
| accel_mean_mps2 | 10.01 | 10.12 | **10.06** |
| class_time_pct.0 | 6.71 | 6.51 | **6.61** |
| class_time_pct.1 | 2.77 | 3.43 | **3.10** |
| class_time_pct.2 | 67.03 | 70.98 | **69.01** |
| class_time_pct.3 | 23.49 | 19.07 | **21.28** |
| dspeed_max_mps_per_tick | 7.04 | 6.83 | **6.93** |
| heading_change_p95_deg_per_tick_gt3mps | 3.88 | 4.01 | **3.94** |
| heading_change_pct.0_10 | 98.62 | 98.58 | **98.60** |
| heading_change_pct.10_45 | 1.37 | 1.41 | **1.39** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.09 | 6.55 | **6.32** |
| lateral_accel_mean_mps2 | 6.41 | 6.76 | **6.58** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 89.74 | 97.66 | **93.70** |
| side_flips_by_class.0_share_pct | 38.12 | 38.57 | **38.35** |
| side_flips_by_class.1_per_player_min | 36.80 | 34.09 | **35.44** |
| side_flips_by_class.1_share_pct | 6.43 | 7.06 | **6.75** |
| side_flips_by_class.2_per_player_min | 10.45 | 10.22 | **10.34** |
| side_flips_by_class.2_share_pct | 44.70 | 43.85 | **44.27** |
| side_flips_by_class.3_per_player_min | 7.75 | 9.22 | **8.48** |
| side_flips_by_class.3_share_pct | 10.75 | 10.52 | **10.63** |
| side_flips_cause.desired_per_player_min | 5.98 | 6.37 | **6.17** |
| side_flips_cause.filter_per_player_min | 8.17 | 8.28 | **8.22** |
| side_flips_cause.limiter_per_player_min | 0.76 | 0.88 | **0.82** |
| side_flips_cause.sampler_per_player_min | 0.80 | 0.97 | **0.89** |
| side_flips_per_player_min | 15.71 | 16.50 | **16.10** |
| side_flips_schmitt_per_player_min | 34.53 | 33.99 | **34.26** |
| side_flips_speed_ge3_per_player_min | 18.87 | 19.34 | **19.10** |
| side_flips_speed_lt3_per_player_min | 8.35 | 9.86 | **9.11** |
| speed_oscillation_pct | 3.94 | 3.66 | **3.80** |
| turn_rate_mean_deg_per_s | 83.08 | 86.05 | **84.57** |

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
| correction_vel_corrected_p50_mps | 0.40 | 0.34 | **0.37** |
| correction_vel_corrected_p99_mps | 11.96 | 12.59 | **12.28** |
| correction_vel_corrected_pct | 0.07 | 0.06 | **0.06** |
| correction_vel_max_mps | 13.20 | 14.80 | **14.00** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.04 | 0.03 | **0.04** |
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
| cruise_over72_pct | 36.73 | 38.08 | **37.40** |
| dual_chaser_pct_of_loose | 12.77 | 15.16 | **13.97** |
| dual_chaser_ticks_per_min | 313.9 | 369.4 | **341.6** |
| engagers3_pct_of_carrier_ticks | 0.11 | 0.05 | **0.08** |
| engagers3_ticks_per_min | 0.67 | 0.23 | **0.45** |
| mark_steal_per_defender_min | 0.20 | 0.16 | **0.18** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 22.33 | 22.67 | **22.50** |
| headers_clear | 0 | 0.33 | **0.17** |
| headers_pass | 22 | 21.67 | **21.83** |
| headers_shot | 0.33 | 0.67 | **0.50** |
| jumps_gk | 0.33 | 1 | **0.67** |
| jumps_outfield | 48.67 | 50.67 | **49.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.13 | 35.39 | 31-46 |
| width_m | 44.33 | 37.77 | 35-48 |
| stretch_m | 18.96 (outside) | 16.20 (outside) | 7-16 |
| nearest_mate_mean_m | 11.95 | 10.37 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.16 | 5.51 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 legendary vs amateur (10 min x 3 seeds from 7)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 7 --minutes 10 --home-difficulty legendary --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 7 | `ec605d94c20783fc` | |
| 8 | `9188fbf9fddb34fd` | |
| 9 | `ee361424439280a3` | |

Match meta (mean over seeds): goals_total = 4.67, open_play_minutes = 10.01, open_play_pct_of_ticks = 94.37, shots_total = 14.33, ticks_simulated = 38210.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 2 | 1.33 | **1.67** |
| goals | 4.33 | 0.33 | **2.33** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 76.54 | 85.18 | **80.86** |
| possession_pct | 46.54 | 53.46 | **50** |
| shots | 9 | 5.33 | **7.17** |
| shots_on_target | 5 | 1.67 | **3.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 9 | 5.33 | **7.17** |
| goals_per_shot | 0.53 | 0.07 | **0.30** |
| mean_distance_m | 9.41 | 15.62 | **12.51** |
| outside_box_pct | 0 | 19.44 | **9.72** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 8.99 | 5.33 | **7.16** |
| sot_pct | 63.85 | 28.33 | **46.09** |
| xg | 2.54 | 0.63 | **1.58** |
| xg_per_10min | 2.53 | 0.63 | **1.58** |
| xg_per_shot | 0.29 | 0.11 | **0.20** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 170.1 | 123.8 | **146.9** |
| clearances_per_10min | 7.33 | 3.33 | **5.33** |
| completion.ground_pct | 92.17 | 87.40 | **89.78** |
| completion.lofted_pct | 39.34 | 37.32 | **38.33** |
| completion.switch_pct | 0 | NaN | **0** |
| completion.through_pct | 91.54 | 87.85 | **89.69** |
| completion_pct | 77.35 | 79.24 | **78.29** |
| forward_share_pct | 60.26 | 68.92 | **64.59** |
| ground_share_pct | 44.61 | 52.67 | **48.64** |
| intercepted_pct | 16.54 | 17.78 | **17.16** |
| lofted_share_pct | 27.35 | 15.65 | **21.50** |
| mean_length_m | 16.19 | 15.52 | **15.86** |
| restart_passes_per_10min | 5.66 | 13.65 | **9.65** |
| switch_share_pct | 0.17 | 0 | **0.08** |
| through_share_pct | 28.03 | 31.68 | **29.86** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 14.64 | 30.29 | **22.47** |
| interceptions_per_10min | 21.97 | 27.63 | **24.80** |
| tackle_attempts_per_10min | 31.30 | 4.66 | **17.98** |
| tackle_success_pct | 69.15 | 94.44 | **81.80** |
| tackles_won_per_10min | 21.98 | 4.33 | **13.15** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.47 | 0.33 | **0.40** |
| closing_down_median_s | 0.14 | 0 | **0.07** |
| closing_down_unpressed_pct | 51.65 | 59.72 | **55.68** |
| pressure_share_pct | 29.21 | 29.02 | **29.11** |
| receptions_per_10min | 146.5 | 182.0 | **164.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 35.95 | 4.76 | **20.36** |
| goals_within_10s_per_10min | 3.66 | 0.33 | **2.00** |
| high_turnovers_won_per_10min | 9.99 | 6.32 | **8.16** |
| shot_pct_of_high_turnovers | 51.87 | 25.71 | **38.79** |
| shots_within_10s_per_10min | 5.66 | 1.66 | **3.66** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 1.67 | **1.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 2 | 1.33 | **1.67** |
| fouls.challenge_per_10min | 1.67 | 0.33 | **1.00** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.33 | **0.17** |
| fouls.impeding_per_10min | 0.33 | 0.67 | **0.50** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 2.00 | 1.33 | **1.66** |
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
| carrier_episodes_per_10min | 17.31 | 15.65 | **16.48** |
| controlled_player_episodes_per_10min | 107.9 | 104.2 | **106.0** |
| episodes_per_10min | 145.5 | 145.5 | **145.5** |
| initiated_per_10min | 71.24 | 74.22 | **72.73** |
| off_ball_episodes_per_10min | 112.5 | 112.5 | **112.5** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 10 | 50 | **30** |
| catches | 0.33 | 0.33 | **0.33** |
| claims_non_save | 1 | 0 | **0.50** |
| dive.count | 3 | 3 | **3** |
| dive.down_max_ticks | 31.33 | 49 | **40.17** |
| dive.down_mean_ticks | 17.37 | 37.39 | **27.38** |
| dive.duration_max_ticks | 44.67 | 72.33 | **58.50** |
| dive.duration_mean_ticks | 32.07 | 55.33 | **43.70** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 1 | **0.50** |
| dive.in_goal_scored_pct | 0 | 27.78 | **13.89** |
| dive.live_ball_down.airborne_ticks_per_10min | 35.29 | 21.00 | **28.15** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 39.63 | 21.67 | **30.65** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 8.98 | 2.67 | **5.83** |
| dive.live_ball_down_ticks | 48.67 | 24.33 | **36.50** |
| dive.live_ball_down_ticks_per_10min | 48.61 | 24.33 | **36.47** |
| dive.per_10min | 3.00 | 3.00 | **3.00** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 63.33 | 106.2 | **84.75** |
| excursion_mean_s | 1.09 | 0.57 | **0.83** |
| excursions_gt1s_per_10min | 2.00 | 1.33 | **1.66** |
| gathers | 1.33 | 0.33 | **0.83** |
| goals_conceded | 0.33 | 4.33 | **2.33** |
| goals_conceded_gk_gt3m_off_line | 0 | 2.33 | **1.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.18 | 0.94 | **0.56** |
| hands.hold_mean_s | 0.36 | 2.82 | **1.59** |
| hands.holds | 0.67 | 0.33 | **0.50** |
| line_dist_at_conceded_shot_mean_m | 0.87 | 3.07 | **1.97** |
| line_dist_max_m | 7.20 | 7.00 | **7.10** |
| line_dist_mean_m | 4.56 | 4.50 | **4.53** |
| parries | 2.33 | 0.33 | **1.33** |
| parry_central_rest_pct | 12.50 | 0 | **6.25** |
| pct_outside_6yd | 0.82 | 0.57 | **0.69** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 4.33 | 3.67 | **4** |
| rush_per_10min | 4.33 | 3.66 | **4.00** |
| saves | 2.67 | 0.67 | **1.67** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 21.05 | 18.03 | **19.54** |
| attacking.anchor_dist_m.forward | 19.61 | 23.85 | **21.73** |
| attacking.anchor_dist_m.goalkeeper | 2.25 | 2.25 | **2.25** |
| attacking.anchor_dist_m.midfielder | 16.27 | 16.27 | **16.27** |
| attacking.anchor_dist_shape_m.defender | 16.86 | 14.39 | **15.63** |
| attacking.anchor_dist_shape_m.forward | 14.33 | 18.32 | **16.32** |
| attacking.anchor_dist_shape_m.midfielder | 10.19 | 9.27 | **9.73** |
| attacking.bbox_area_m2 | 1944.6 | 1749.3 | **1847.0** |
| attacking.bbox_depth_m | 42.56 | 38.33 | **40.44** |
| attacking.bbox_width_m | 44.66 | 43.94 | **44.30** |
| attacking.length_m | 42.56 | 38.33 | **40.44** |
| attacking.nearest_mate_mean_m | 12.50 | 11.39 | **11.95** |
| attacking.nearest_mate_p10_m | 6.11 | 5.48 | **5.79** |
| attacking.pct_of_open_play | 50.38 | 49.62 | **50** |
| attacking.stretch_m | 19.55 | 18.38 | **18.97** |
| attacking.width_m | 44.66 | 43.94 | **44.30** |
| defending.anchor_dist_m.defender | 19.00 | 16.87 | **17.93** |
| defending.anchor_dist_m.forward | 23.78 | 26.47 | **25.12** |
| defending.anchor_dist_m.goalkeeper | 2.54 | 2.49 | **2.52** |
| defending.anchor_dist_m.midfielder | 16.41 | 16.67 | **16.54** |
| defending.anchor_dist_shape_m.defender | 17.47 | 15.34 | **16.40** |
| defending.anchor_dist_shape_m.forward | 16.22 | 19.54 | **17.88** |
| defending.anchor_dist_shape_m.midfielder | 10.12 | 9.05 | **9.58** |
| defending.bbox_area_m2 | 1519.9 | 1280.6 | **1400.2** |
| defending.bbox_depth_m | 37.69 | 33.61 | **35.65** |
| defending.bbox_width_m | 38.55 | 36.48 | **37.52** |
| defending.length_m | 37.69 | 33.61 | **35.65** |
| defending.line_x_std_m | 5.80 | 4.32 | **5.06** |
| defending.line_x_variance_m2 | 60.39 | 36.18 | **48.29** |
| defending.nearest_mate_mean_m | 10.90 | 9.91 | **10.40** |
| defending.nearest_mate_p10_m | 5.38 | 5.55 | **5.47** |
| defending.pct_of_open_play | 49.62 | 50.38 | **50** |
| defending.pct_outfield_behind_ball | 71.06 | 72.62 | **71.84** |
| defending.stretch_m | 17.11 | 15.49 | **16.30** |
| defending.swarm2_pct | 3.85 | 0.08 | **1.97** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 38.55 | 36.48 | **37.52** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 12.98 | 32.30 | **22.64** |
| counterpress_pct | 61.11 | 36.59 | **48.85** |
| forward_recovery_speed_mps_0_5s | 6.90 | 6.74 | **6.82** |
| forward_sprint_share_0_5s | 65.61 | 63.01 | **64.31** |
| forward_sprint_share_0_5s_7mps | 55.63 | 53.89 | **54.76** |
| forwards_staying_high_mean | 1.20 | 1.44 | **1.32** |
| in_shape_at_turnover_pct | 50.71 | 63.93 | **57.32** |
| mid_recovery_speed_mps_0_5s | 6.04 | 6.20 | **6.12** |
| mid_sprint_share_0_5s | 52.04 | 55.55 | **53.80** |
| mid_sprint_share_0_5s_7mps | 40.95 | 43.46 | **42.20** |
| outfield_stamina_end_permille | 904.2 | 896.9 | **900.5** |
| pct_outfield_behind_ball_at_3s | 60.88 | 74.31 | **67.60** |
| pct_outfield_behind_ball_at_6s | 81.33 | 75.34 | **78.34** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 8.33 | 6.89 | **7.61** |
| time_to_shape_s | 1.28 | 0.98 | **1.13** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 31.11 | 20.15 | **25.63** |
| time_to_shape_static_s | 0.87 | 0.64 | **0.76** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 16.30 | 18.59 | **17.45** |
| cluster_pct | 3.84 | 6.08 | **4.96** |
| depth_m | 41.45 | 38.37 | **39.91** |
| forward_options_mean | 0.60 | 0.57 | **0.58** |
| nearest_option_dist_m | 13.34 | 12.69 | **13.02** |
| open_options_mean | 3.16 | 3.34 | **3.25** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 71.34 | 72.06 | **71.70** |
| passes_completed_tracked | 134 | 99.33 | **116.7** |
| release_pass_completed_pct | 35 | 0 | **17.50** |
| releases_per_10min | 3.33 | 1.00 | **2.17** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1.00 | 0.33 | **0.67** |
| ticks_with_le1_option_pct | 27.26 | 28.00 | **27.63** |
| width_m | 44.01 | 44.83 | **44.42** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.19 | 10.02 | **10.10** |
| accel_gt10_pct | 36.04 | 35.11 | **35.57** |
| accel_mean_mps2 | 10.18 | 9.99 | **10.09** |
| class_time_pct.0 | 5.99 | 6.18 | **6.09** |
| class_time_pct.1 | 3.69 | 3.07 | **3.38** |
| class_time_pct.2 | 68.35 | 71.76 | **70.06** |
| class_time_pct.3 | 21.96 | 18.99 | **20.47** |
| dspeed_max_mps_per_tick | 6.42 | 6.48 | **6.45** |
| heading_change_p95_deg_per_tick_gt3mps | 3.82 | 3.70 | **3.76** |
| heading_change_pct.0_10 | 98.62 | 98.69 | **98.66** |
| heading_change_pct.10_45 | 1.37 | 1.30 | **1.34** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0 | **0.00** |
| heading_sign_flips_per_player_min | 6.12 | 5.56 | **5.84** |
| lateral_accel_mean_mps2 | 6.08 | 5.97 | **6.02** |
| reversals_per_player_min | 0.01 | 0 | **0.00** |
| side_flips_by_class.0_per_player_min | 97.90 | 83.72 | **90.81** |
| side_flips_by_class.0_share_pct | 37.94 | 35.87 | **36.91** |
| side_flips_by_class.1_per_player_min | 27.84 | 30.79 | **29.32** |
| side_flips_by_class.1_share_pct | 6.66 | 6.57 | **6.62** |
| side_flips_by_class.2_per_player_min | 9.95 | 9.31 | **9.63** |
| side_flips_by_class.2_share_pct | 43.95 | 46.36 | **45.15** |
| side_flips_by_class.3_per_player_min | 8.05 | 8.51 | **8.28** |
| side_flips_by_class.3_share_pct | 11.45 | 11.20 | **11.33** |
| side_flips_cause.desired_per_player_min | 5.88 | 5.25 | **5.56** |
| side_flips_cause.filter_per_player_min | 7.94 | 7.60 | **7.77** |
| side_flips_cause.limiter_per_player_min | 0.81 | 0.83 | **0.82** |
| side_flips_cause.sampler_per_player_min | 0.84 | 0.73 | **0.79** |
| side_flips_per_player_min | 15.47 | 14.41 | **14.94** |
| side_flips_schmitt_per_player_min | 34.00 | 33.26 | **33.63** |
| side_flips_speed_ge3_per_player_min | 17.80 | 16.12 | **16.96** |
| side_flips_speed_lt3_per_player_min | 8.95 | 9.09 | **9.02** |
| speed_oscillation_pct | 3.53 | 3.51 | **3.52** |
| turn_rate_mean_deg_per_s | 81.32 | 79.21 | **80.26** |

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
| correction_vel_corrected_p50_mps | 0.34 | 0.31 | **0.32** |
| correction_vel_corrected_p99_mps | 11.24 | 11.68 | **11.46** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 12.50 | 12.67 | **12.59** |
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
| teammate.depth_max_m | 0.08 | 0 | **0.04** |
| teammate.depth_mean_m | 0.04 | 0 | **0.02** |
| teammate.events_per_min | 0.10 | 0 | **0.05** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.20 | 0 | **0.10** |
| teammate.ticks_per_min | 0.20 | 0 | **0.10** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.73 | 7.73 | **7.73** |
| depth.mean_cm | 11.10 | 11.10 | **11.10** |
| depth.restart_onset_episodes_per_10min | 1 | 1 | **1** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1.33 | 1.33 | **1.33** |
| depth.ticks_gt5cm_per_10min | 1.67 | 1.67 | **1.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 37.39 | 37.22 | **37.30** |
| dual_chaser_pct_of_loose | 14.35 | 17.25 | **15.80** |
| dual_chaser_ticks_per_min | 335.6 | 402.6 | **369.1** |
| engagers3_pct_of_carrier_ticks | 0.06 | 0 | **0.03** |
| engagers3_ticks_per_min | 0.40 | 0 | **0.20** |
| mark_steal_per_defender_min | 0.18 | 0.20 | **0.19** |
| max_simultaneous_chasers | 4.33 | 4.33 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 20 | 19.67 | **19.83** |
| headers_clear | 0.33 | 0.67 | **0.50** |
| headers_pass | 17.67 | 18 | **17.83** |
| headers_shot | 2 | 1 | **1.50** |
| jumps_gk | 3 | 2 | **2.50** |
| jumps_outfield | 48 | 45.33 | **46.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.44 | 35.65 | 31-46 |
| width_m | 44.30 | 37.52 | 35-48 |
| stretch_m | 18.97 (outside) | 16.30 (outside) | 7-16 |
| nearest_mate_mean_m | 11.95 | 10.40 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.79 | 5.47 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 amateur vs legendary (10 min x 3 seeds from 7)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 7 --minutes 10 --home-difficulty amateur --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 7 | `6b39110aa72f0ada` | |
| 8 | `39547b833611d5c4` | |
| 9 | `5c130b7568296319` | |

Match meta (mean over seeds): goals_total = 2.67, open_play_minutes = 10, open_play_pct_of_ticks = 96.64, shots_total = 12.33, ticks_simulated = 37254

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 1 | **0.83** |
| goals | 1 | 1.67 | **1.33** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 84.05 | 79.28 | **81.67** |
| possession_pct | 53.12 | 46.88 | **50** |
| shots | 2.67 | 9.67 | **6.17** |
| shots_on_target | 1.67 | 5 | **3.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 2.67 | 9.67 | **6.17** |
| goals_per_shot | 0.39 | 0.19 | **0.29** |
| mean_distance_m | 9.47 | 14.65 | **12.06** |
| outside_box_pct | 11.11 | 14.70 | **12.90** |
| penalties | 0 | 0 | **0** |
| per_10min | 2.67 | 9.67 | **6.17** |
| sot_pct | 66.67 | 51.21 | **58.94** |
| xg | 0.87 | 1.38 | **1.13** |
| xg_per_10min | 0.87 | 1.38 | **1.13** |
| xg_per_shot | 0.33 | 0.14 | **0.24** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 139.7 | 154.7 | **147.2** |
| clearances_per_10min | 5.67 | 2.33 | **4** |
| completion.ground_pct | 83.29 | 92.76 | **88.03** |
| completion.lofted_pct | 39.49 | 38.99 | **39.24** |
| completion.switch_pct | 100 | 50 | **75** |
| completion.through_pct | 81.33 | 91.13 | **86.23** |
| completion_pct | 76.63 | 75.72 | **76.18** |
| forward_share_pct | 69.36 | 56.56 | **62.96** |
| ground_share_pct | 61.91 | 46.36 | **54.13** |
| intercepted_pct | 20.20 | 18.40 | **19.30** |
| lofted_share_pct | 13.79 | 31.18 | **22.49** |
| mean_length_m | 15.08 | 15.90 | **15.49** |
| restart_passes_per_10min | 6 | 5.33 | **5.67** |
| switch_share_pct | 0.25 | 0.62 | **0.43** |
| through_share_pct | 24.30 | 22.46 | **23.38** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 23.67 | 17.33 | **20.50** |
| interceptions_per_10min | 28.33 | 28.33 | **28.33** |
| tackle_attempts_per_10min | 6.33 | 25 | **15.67** |
| tackle_success_pct | 100 | 62.43 | **81.21** |
| tackles_won_per_10min | 6.33 | 15.33 | **10.83** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.34 | 0.39 | **0.37** |
| closing_down_median_s | 0 | 0.10 | **0.05** |
| closing_down_unpressed_pct | 57.42 | 51.95 | **54.69** |
| pressure_share_pct | 27.96 | 28.57 | **28.27** |
| receptions_per_10min | 162 | 152.7 | **157.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 50 | 10.69 | **30.35** |
| goals_within_10s_per_10min | 0.67 | 1.67 | **1.17** |
| high_turnovers_won_per_10min | 3.33 | 15.33 | **9.33** |
| shot_pct_of_high_turnovers | 50 | 21.53 | **35.76** |
| shots_within_10s_per_10min | 0.67 | 3.33 | **2** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0.67 | **0.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 1 | **0.83** |
| fouls.challenge_per_10min | 0.67 | 1 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 1 | **0.83** |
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
| carrier_episodes_per_10min | 18 | 16.33 | **17.17** |
| controlled_player_episodes_per_10min | 105 | 106.3 | **105.7** |
| episodes_per_10min | 146 | 146 | **146** |
| initiated_per_10min | 69.33 | 76.67 | **73** |
| off_ball_episodes_per_10min | 111.7 | 111.7 | **111.7** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 38.89 | 100 | **69.44** |
| catches | 2 | 0.67 | **1.33** |
| claims_non_save | 1.67 | 0.33 | **1** |
| dive.count | 4 | 1.33 | **2.67** |
| dive.down_max_ticks | 36 | 41.67 | **38.83** |
| dive.down_mean_ticks | 24.16 | 40.33 | **32.24** |
| dive.duration_max_ticks | 53 | 61.33 | **57.17** |
| dive.duration_mean_ticks | 31.52 | 60 | **45.76** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0.33 | **0.33** |
| dive.in_goal_scored_pct | 0 | 0 | **0** |
| dive.live_ball_down.airborne_ticks_per_10min | 56.67 | 12.67 | **34.67** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 58 | 12.67 | **35.33** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 8 | 0 | **4** |
| dive.live_ball_down_ticks | 66 | 12.67 | **39.33** |
| dive.live_ball_down_ticks_per_10min | 66 | 12.67 | **39.33** |
| dive.per_10min | 4 | 1.33 | **2.67** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 64.03 | 120 | **92.02** |
| excursion_mean_s | 0.97 | 0.79 | **0.88** |
| excursions_gt1s_per_10min | 1.33 | 0.33 | **0.83** |
| gathers | 3.67 | 1 | **2.33** |
| goals_conceded | 1.67 | 1 | **1.33** |
| goals_conceded_gk_gt3m_off_line | 1.33 | 0 | **0.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.45 | 1.17 | **1.31** |
| hands.hold_mean_s | 1.21 | 1.63 | **1.42** |
| hands.holds | 2.67 | 1 | **1.83** |
| line_dist_at_conceded_shot_mean_m | 2.48 | 1.14 | **1.81** |
| line_dist_max_m | 8.06 | 7.00 | **7.53** |
| line_dist_mean_m | 4.31 | 4.69 | **4.50** |
| parries | 1.67 | 0 | **0.83** |
| parry_central_rest_pct | 0 | NaN | **0** |
| pct_outside_6yd | 0.57 | 0.44 | **0.51** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 3.67 | 3 | **3.33** |
| rush_per_10min | 3.67 | 3 | **3.33** |
| saves | 3.67 | 0.67 | **2.17** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.48 | 22.37 | **19.93** |
| attacking.anchor_dist_m.forward | 27.65 | 19.53 | **23.59** |
| attacking.anchor_dist_m.goalkeeper | 2.26 | 2.25 | **2.26** |
| attacking.anchor_dist_m.midfielder | 18.17 | 17.72 | **17.95** |
| attacking.anchor_dist_shape_m.defender | 15.81 | 14.59 | **15.20** |
| attacking.anchor_dist_shape_m.forward | 20.21 | 15.45 | **17.83** |
| attacking.anchor_dist_shape_m.midfielder | 11.28 | 11.21 | **11.24** |
| attacking.bbox_area_m2 | 1774.2 | 1961.4 | **1867.8** |
| attacking.bbox_depth_m | 40.00 | 41.49 | **40.75** |
| attacking.bbox_width_m | 42.92 | 46.23 | **44.58** |
| attacking.length_m | 40.00 | 41.49 | **40.75** |
| attacking.nearest_mate_mean_m | 11.57 | 12.55 | **12.06** |
| attacking.nearest_mate_p10_m | 5.71 | 6.26 | **5.99** |
| attacking.pct_of_open_play | 52.34 | 47.66 | **50** |
| attacking.stretch_m | 18.40 | 19.79 | **19.09** |
| attacking.width_m | 42.92 | 46.23 | **44.58** |
| defending.anchor_dist_m.defender | 15.63 | 21.18 | **18.40** |
| defending.anchor_dist_m.forward | 30.79 | 22.48 | **26.64** |
| defending.anchor_dist_m.goalkeeper | 2.52 | 2.45 | **2.48** |
| defending.anchor_dist_m.midfielder | 18.83 | 17.52 | **18.17** |
| defending.anchor_dist_shape_m.defender | 16.18 | 16.01 | **16.09** |
| defending.anchor_dist_shape_m.forward | 21.20 | 16.82 | **19.01** |
| defending.anchor_dist_shape_m.midfielder | 10.63 | 11.17 | **10.90** |
| defending.bbox_area_m2 | 1274.8 | 1549.2 | **1412.0** |
| defending.bbox_depth_m | 34.02 | 37.55 | **35.78** |
| defending.bbox_width_m | 36.25 | 39.12 | **37.69** |
| defending.length_m | 34.02 | 37.55 | **35.78** |
| defending.line_x_std_m | 4.14 | 5.74 | **4.94** |
| defending.line_x_variance_m2 | 33.75 | 59.70 | **46.73** |
| defending.nearest_mate_mean_m | 9.86 | 11.15 | **10.50** |
| defending.nearest_mate_p10_m | 5.60 | 5.81 | **5.70** |
| defending.pct_of_open_play | 47.66 | 52.34 | **50** |
| defending.pct_outfield_behind_ball | 68.96 | 74.02 | **71.49** |
| defending.stretch_m | 15.50 | 17.32 | **16.41** |
| defending.swarm2_pct | 0.14 | 3.75 | **1.94** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 36.25 | 39.12 | **37.69** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 32.33 | 14.67 | **23.50** |
| counterpress_pct | 49.30 | 59.88 | **54.59** |
| forward_recovery_speed_mps_0_5s | 6.84 | 6.68 | **6.76** |
| forward_sprint_share_0_5s | 64.15 | 60.83 | **62.49** |
| forward_sprint_share_0_5s_7mps | 55.43 | 52.68 | **54.05** |
| forwards_staying_high_mean | 1.82 | 0.88 | **1.35** |
| in_shape_at_turnover_pct | 51.63 | 65.87 | **58.75** |
| mid_recovery_speed_mps_0_5s | 6.25 | 5.98 | **6.11** |
| mid_sprint_share_0_5s | 57.85 | 51.79 | **54.82** |
| mid_sprint_share_0_5s_7mps | 44.57 | 40.32 | **42.44** |
| outfield_stamina_end_permille | 914.1 | 906.1 | **910.1** |
| pct_outfield_behind_ball_at_3s | 69.44 | 77.01 | **73.23** |
| pct_outfield_behind_ball_at_6s | 67.49 | 85 | **76.25** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 14.70 | 13.40 | **14.05** |
| time_to_shape_s | 1.09 | 0.93 | **1.01** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 24.55 | 24.71 | **24.63** |
| time_to_shape_static_s | 1.07 | 0.48 | **0.78** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.46 | 16.55 | **17.51** |
| cluster_pct | 3.35 | 4.04 | **3.70** |
| depth_m | 40.71 | 39.04 | **39.87** |
| forward_options_mean | 0.70 | 0.48 | **0.59** |
| nearest_option_dist_m | 12.93 | 13.73 | **13.33** |
| open_options_mean | 3.25 | 3.35 | **3.30** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 69.61 | 68.01 | **68.81** |
| passes_completed_tracked | 107 | 115 | **111** |
| release_pass_completed_pct | 25 | 44.44 | **34.72** |
| releases_per_10min | 1.67 | 5 | **3.33** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.67 | 2.67 | **1.67** |
| ticks_with_le1_option_pct | 26.96 | 24.77 | **25.86** |
| width_m | 43.74 | 45.43 | **44.58** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.11 | 9.92 | **10.02** |
| accel_gt10_pct | 35.58 | 34.74 | **35.16** |
| accel_mean_mps2 | 10.09 | 9.91 | **10.00** |
| class_time_pct.0 | 6.40 | 5.76 | **6.08** |
| class_time_pct.1 | 2.81 | 3.80 | **3.30** |
| class_time_pct.2 | 70.60 | 68.77 | **69.68** |
| class_time_pct.3 | 20.19 | 21.68 | **20.93** |
| dspeed_max_mps_per_tick | 6.47 | 6.55 | **6.51** |
| heading_change_p95_deg_per_tick_gt3mps | 3.80 | 3.76 | **3.78** |
| heading_change_pct.0_10 | 98.61 | 98.63 | **98.62** |
| heading_change_pct.10_45 | 1.38 | 1.36 | **1.37** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 5.94 | 6.03 | **5.99** |
| lateral_accel_mean_mps2 | 6.04 | 6.02 | **6.03** |
| reversals_per_player_min | 0.00 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 90.29 | 101.9 | **96.12** |
| side_flips_by_class.0_share_pct | 38.63 | 38.95 | **38.79** |
| side_flips_by_class.1_per_player_min | 32.15 | 30.29 | **31.22** |
| side_flips_by_class.1_share_pct | 6.04 | 7.60 | **6.82** |
| side_flips_by_class.2_per_player_min | 9.47 | 9.24 | **9.35** |
| side_flips_by_class.2_share_pct | 44.66 | 42.08 | **43.37** |
| side_flips_by_class.3_per_player_min | 7.94 | 7.90 | **7.92** |
| side_flips_by_class.3_share_pct | 10.68 | 11.37 | **11.02** |
| side_flips_cause.desired_per_player_min | 5.83 | 5.65 | **5.74** |
| side_flips_cause.filter_per_player_min | 7.59 | 7.74 | **7.66** |
| side_flips_cause.limiter_per_player_min | 0.88 | 0.92 | **0.90** |
| side_flips_cause.sampler_per_player_min | 0.67 | 0.79 | **0.73** |
| side_flips_per_player_min | 14.97 | 15.09 | **15.03** |
| side_flips_schmitt_per_player_min | 32.90 | 33.67 | **33.28** |
| side_flips_speed_ge3_per_player_min | 17.12 | 17.61 | **17.37** |
| side_flips_speed_lt3_per_player_min | 8.91 | 8.44 | **8.67** |
| speed_oscillation_pct | 3.66 | 3.63 | **3.64** |
| turn_rate_mean_deg_per_s | 81.85 | 80.90 | **81.38** |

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
| correction_vel_corrected_p99_mps | 11.59 | 12.18 | **11.88** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 12.75 | 13.06 | **12.91** |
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
| cruise_over72_pct | 35.72 | 37.38 | **36.55** |
| dual_chaser_pct_of_loose | 16.82 | 12.04 | **14.43** |
| dual_chaser_ticks_per_min | 387.2 | 275.9 | **331.6** |
| engagers3_pct_of_carrier_ticks | 0 | 0.30 | **0.15** |
| engagers3_ticks_per_min | 0 | 2.10 | **1.05** |
| mark_steal_per_defender_min | 0.33 | 0.14 | **0.24** |
| max_simultaneous_chasers | 4 | 3.67 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 19 | 25.33 | **22.17** |
| headers_clear | 2.67 | 0 | **1.33** |
| headers_pass | 15.33 | 19.67 | **17.50** |
| headers_shot | 1 | 5.67 | **3.33** |
| jumps_gk | 3 | 1.33 | **2.17** |
| jumps_outfield | 48.33 | 47.33 | **47.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.75 | 35.78 | 31-46 |
| width_m | 44.58 | 37.69 | 35-48 |
| stretch_m | 19.09 (outside) | 16.41 (outside) | 7-16 |
| nearest_mate_mean_m | 12.06 | 10.50 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.99 | 5.70 | none published (in-possession mean near 9-10 m, estimate) |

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

