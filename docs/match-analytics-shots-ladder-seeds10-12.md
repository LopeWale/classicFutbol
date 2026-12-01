# Match analytics

Preset: `ladder`

## Difficulty ladder: CPU vs CPU at different levels, higher level's point of view

Both orientations (higher level at home and away) are pooled, so home advantage cancels.

| format | higher vs lower | matches | W-D-L (higher) | goal diff mean (SD) | GD higher at home / away | shot share % | xG share % |
|---|---|---:|---|---:|---|---:|---:|
| 11v11 | semi_pro vs amateur | 6 | 4-2-0 | +1.17 (0.98) | +0.67 / +1.67 | 58.79 | 62.78 |
| 11v11 | professional vs semi_pro | 6 | 2-2-2 | +0.33 (1.86) | +1.67 / -1.00 | 48.63 | 53.27 |
| 11v11 | world_class vs professional | 6 | 4-2-0 | +1.00 (1.10) | +1.33 / +0.67 | 63.57 | 68.98 |
| 11v11 | legendary vs world_class | 6 | 4-2-0 | +1.00 (0.89) | +0.67 / +1.33 | 70.33 | 71.77 |
| 11v11 | legendary vs amateur | 6 | 6-0-0 | +2.17 (1.60) | +2.67 / +1.67 | 71.65 | 63.21 |
| 5v5 | semi_pro vs amateur | 6 | 4-2-0 | +1.67 (1.37) | +1.33 / +2.00 | 61.99 | 72.05 |
| 5v5 | professional vs semi_pro | 6 | 3-1-2 | +0.83 (1.72) | +1.00 / +0.67 | 55.50 | 55.46 |
| 5v5 | world_class vs professional | 6 | 2-2-2 | +0.17 (1.17) | +1.00 / -0.67 | 62.29 | 61.29 |
| 5v5 | legendary vs world_class | 6 | 1-0-5 | -0.83 (0.98) | -0.33 / -1.33 | 48.60 | 44.07 |
| 5v5 | legendary vs amateur | 6 | 6-0-0 | +3.67 (2.66) | +4.00 / +3.33 | 75.31 | 75.72 |

Per seed (higher level first; H = higher level at home):

| format | pairing | seed | higher at | score (higher-lower) | shots | xG | shot share % | xG share % |
|---|---|---:|---|---|---|---|---:|---:|
| 11v11 | semi_pro vs amateur | 10 | H | 2-0 | 6-2 | 1.40-0.30 | 75 | 82.16 |
| 11v11 | semi_pro vs amateur | 11 | H | 0-0 | 6-9 | 1.23-1.03 | 40 | 54.51 |
| 11v11 | semi_pro vs amateur | 12 | H | 1-1 | 3-4 | 0.56-0.91 | 42.86 | 38.33 |
| 11v11 | semi_pro vs amateur | 10 | A | 3-1 | 7-4 | 1.95-1.45 | 63.64 | 57.28 |
| 11v11 | semi_pro vs amateur | 11 | A | 3-2 | 9-7 | 2.31-1.34 | 56.25 | 63.35 |
| 11v11 | semi_pro vs amateur | 12 | A | 3-1 | 12-4 | 3.19-0.75 | 75 | 81.04 |
| 11v11 | professional vs semi_pro | 10 | H | 2-0 | 6-2 | 2.51-0.20 | 75 | 92.75 |
| 11v11 | professional vs semi_pro | 11 | H | 3-0 | 7-3 | 2.24-0.33 | 70 | 87.17 |
| 11v11 | professional vs semi_pro | 12 | H | 1-1 | 2-5 | 0.72-1.40 | 28.57 | 34.07 |
| 11v11 | professional vs semi_pro | 10 | A | 1-2 | 5-4 | 1.20-1.15 | 55.56 | 51.13 |
| 11v11 | professional vs semi_pro | 11 | A | 0-2 | 2-9 | 0.05-1.72 | 18.18 | 2.86 |
| 11v11 | professional vs semi_pro | 12 | A | 0-0 | 4-5 | 0.76-0.71 | 44.44 | 51.67 |
| 11v11 | world_class vs professional | 10 | H | 1-0 | 8-2 | 1.13-0.48 | 80 | 70.24 |
| 11v11 | world_class vs professional | 11 | H | 1-1 | 1-11 | 0.40-1.93 | 8.33 | 17.20 |
| 11v11 | world_class vs professional | 12 | H | 3-0 | 5-2 | 1.49-0.08 | 71.43 | 95.13 |
| 11v11 | world_class vs professional | 10 | A | 1-1 | 4-2 | 1.42-0.46 | 66.67 | 75.62 |
| 11v11 | world_class vs professional | 11 | A | 1-0 | 3-1 | 0.55-0.37 | 75 | 59.77 |
| 11v11 | world_class vs professional | 12 | A | 1-0 | 4-1 | 1.20-0.05 | 80 | 95.92 |
| 11v11 | legendary vs world_class | 10 | H | 0-0 | 2-0 | 0.15-0.00 | 100 | 100 |
| 11v11 | legendary vs world_class | 11 | H | 3-1 | 11-5 | 2.45-1.10 | 68.75 | 69.10 |
| 11v11 | legendary vs world_class | 12 | H | 0-0 | 3-1 | 0.56-0.12 | 75 | 81.88 |
| 11v11 | legendary vs world_class | 10 | A | 1-0 | 3-4 | 0.39-1.11 | 42.86 | 26.00 |
| 11v11 | legendary vs world_class | 11 | A | 2-0 | 4-5 | 0.83-0.65 | 44.44 | 56.03 |
| 11v11 | legendary vs world_class | 12 | A | 1-0 | 10-1 | 1.32-0.03 | 90.91 | 97.63 |
| 11v11 | legendary vs amateur | 10 | H | 1-0 | 4-3 | 0.54-1.40 | 57.14 | 27.84 |
| 11v11 | legendary vs amateur | 11 | H | 2-0 | 12-1 | 1.93-0.06 | 92.31 | 97.22 |
| 11v11 | legendary vs amateur | 12 | H | 5-0 | 11-3 | 2.79-0.24 | 78.57 | 92.05 |
| 11v11 | legendary vs amateur | 10 | A | 3-0 | 10-5 | 1.66-1.34 | 66.67 | 55.28 |
| 11v11 | legendary vs amateur | 11 | A | 1-0 | 8-3 | 1.58-1.46 | 72.73 | 51.92 |
| 11v11 | legendary vs amateur | 12 | A | 1-0 | 5-3 | 1.08-0.89 | 62.50 | 54.96 |
| 5v5 | semi_pro vs amateur | 10 | H | 2-0 | 18-5 | 4.42-0.63 | 78.26 | 87.57 |
| 5v5 | semi_pro vs amateur | 11 | H | 0-0 | 7-6 | 1.93-0.83 | 53.85 | 70.02 |
| 5v5 | semi_pro vs amateur | 12 | H | 2-0 | 16-6 | 5.10-0.63 | 72.73 | 88.98 |
| 5v5 | semi_pro vs amateur | 10 | A | 3-0 | 11-7 | 2.49-1.54 | 61.11 | 61.79 |
| 5v5 | semi_pro vs amateur | 11 | A | 0-0 | 1-1 | 0.16-0.14 | 50 | 53.85 |
| 5v5 | semi_pro vs amateur | 12 | A | 4-1 | 14-11 | 3.14-1.34 | 56 | 70.12 |
| 5v5 | professional vs semi_pro | 10 | H | 2-0 | 12-12 | 2.81-1.85 | 50 | 60.29 |
| 5v5 | professional vs semi_pro | 11 | H | 4-2 | 16-6 | 3.13-1.73 | 72.73 | 64.42 |
| 5v5 | professional vs semi_pro | 12 | H | 1-2 | 16-11 | 3.68-2.87 | 59.26 | 56.20 |
| 5v5 | professional vs semi_pro | 10 | A | 4-1 | 13-10 | 3.97-2.54 | 56.52 | 61.04 |
| 5v5 | professional vs semi_pro | 11 | A | 2-2 | 11-10 | 2.01-2.09 | 52.38 | 49.00 |
| 5v5 | professional vs semi_pro | 12 | A | 1-2 | 8-11 | 1.45-2.01 | 42.11 | 41.83 |
| 5v5 | world_class vs professional | 10 | H | 2-1 | 17-9 | 3.99-1.89 | 65.38 | 67.90 |
| 5v5 | world_class vs professional | 11 | H | 2-0 | 11-6 | 2.42-1.73 | 64.71 | 58.29 |
| 5v5 | world_class vs professional | 12 | H | 3-3 | 16-6 | 3.64-2.30 | 72.73 | 61.29 |
| 5v5 | world_class vs professional | 10 | A | 2-2 | 9-7 | 2.53-1.44 | 56.25 | 63.65 |
| 5v5 | world_class vs professional | 11 | A | 0-1 | 10-8 | 1.97-1.93 | 55.56 | 50.50 |
| 5v5 | world_class vs professional | 12 | A | 2-3 | 13-9 | 3.04-1.56 | 59.09 | 66.11 |
| 5v5 | legendary vs world_class | 10 | H | 2-3 | 6-8 | 1.63-2.98 | 42.86 | 35.41 |
| 5v5 | legendary vs world_class | 11 | H | 2-3 | 8-9 | 2.42-2.87 | 47.06 | 45.72 |
| 5v5 | legendary vs world_class | 12 | H | 2-1 | 10-10 | 2.03-2.39 | 50 | 45.91 |
| 5v5 | legendary vs world_class | 10 | A | 2-3 | 7-13 | 1.59-3.25 | 35 | 32.87 |
| 5v5 | legendary vs world_class | 11 | A | 2-3 | 9-9 | 1.72-2.61 | 50 | 39.76 |
| 5v5 | legendary vs world_class | 12 | A | 0-2 | 12-6 | 2.71-1.47 | 66.67 | 64.79 |
| 5v5 | legendary vs amateur | 10 | H | 7-0 | 20-7 | 4.16-1.64 | 74.07 | 71.69 |
| 5v5 | legendary vs amateur | 11 | H | 6-3 | 17-6 | 4.12-1.06 | 73.91 | 79.46 |
| 5v5 | legendary vs amateur | 12 | H | 3-1 | 19-3 | 3.47-0.67 | 86.36 | 83.84 |
| 5v5 | legendary vs amateur | 10 | A | 3-1 | 11-4 | 2.60-0.82 | 73.33 | 76.11 |
| 5v5 | legendary vs amateur | 11 | A | 7-0 | 22-8 | 5.83-1.67 | 73.33 | 77.70 |
| 5v5 | legendary vs amateur | 12 | A | 2-1 | 17-7 | 3.23-1.70 | 70.83 | 65.49 |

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
| 5v5_semi_pro_vs_amateur_10min_3x10 | 13.67 **high** / 5.67 **low** | 53.41 **high** / 16.67 **low** | 0.33 / 1.33 | 0 **low** / 0.33 | 0 / 0 | 84.57 / 81.35 |
| 5v5_amateur_vs_semi_pro_10min_3x10 | 6.33 **low** / 8.67 | 53.68 **high** / 69.91 **high** | 1 / 0.33 | 0.33 / 0 **low** | 0 / 0 | 82.78 / 87.64 |
| 5v5_professional_vs_semi_pro_10min_3x10 | 14.67 **high** / 9.67 | 47.92 / 65.91 **high** | 0.67 / 0.33 | 0.33 / 0 **low** | 0 / 0 | 86.74 / 87.26 |
| 5v5_semi_pro_vs_professional_10min_3x10 | 10.33 / 10.67 | 32.42 **low** / 52.80 **high** | 1 / 2 | 0 **low** / 0 **low** | 0 / 0 | 87.96 / 86.30 |
| 5v5_world_class_vs_professional_10min_3x10 | 14.67 **high** / 7 **low** | 43.53 / 62.96 **high** | 0.33 / 0.33 | 0 **low** / 0 **low** | 0 / 0 | 86.93 / 86.50 |
| 5v5_professional_vs_world_class_10min_3x10 | 8 / 10.67 | 45.90 / 40.97 | 0 **low** / 0.67 | 0 **low** / 0.33 | 0 / 0 | 86.95 / 86.32 |
| 5v5_legendary_vs_world_class_10min_3x10 | 8 / 9 | 55 **high** / 71.39 **high** | 4 **high** / 3 **high** | 1 **high** / 1 **high** | 0 / 0 | 87.36 / 86.82 |
| 5v5_world_class_vs_legendary_10min_3x10 | 9.33 / 9.33 | 54.27 **high** / 41.93 | 0.67 / 1 | 0.33 / 0 **low** | 0 / 0 | 88.05 / 88.13 |
| 5v5_legendary_vs_amateur_10min_3x10 | 18.67 **high** / 5.33 **low** | 49.69 / 57.94 **high** | 1 / 1 | 0.33 / 0 **low** | 0 / 0 | 87.38 / 83.62 |
| 5v5_amateur_vs_legendary_10min_3x10 | 6.33 **low** / 16.67 **high** | 44.05 / 51.60 **high** | 1 / 1.67 | 0 **low** / 0.33 | 0 / 0 | 81.38 / 86.80 |
| 11v11_semi_pro_vs_amateur_10min_3x10 | 5 / 5 | 27.78 **low** / 35.19 **low** | 0.67 / 0.67 | 0 **low** / 0 **low** | 0 / 0 | 76.21 **low** / 77.08 **low** |
| 11v11_amateur_vs_semi_pro_10min_3x10 | 5 / 9.33 **high** | 47.62 / 46.83 | 1 / 0.33 | 0 **low** / 0 **low** | 0 / 0 | 78.93 / 75.55 **low** |
| 11v11_professional_vs_semi_pro_10min_3x10 | 5 / 3.33 **low** | 52.38 / 13.33 **low** | 1.33 / 1 | 0.33 / 0 **low** | 0 / 0 | 78.02 / 74.48 **low** |
| 11v11_semi_pro_vs_professional_10min_3x10 | 6 / 3.67 **low** | 56.85 **high** / 21.67 **low** | 0.67 / 1 | 0.33 / 0 **low** | 0 / 0 | 75.90 **low** / 77.92 **low** |
| 11v11_world_class_vs_professional_10min_3x10 | 4.67 / 5 | 76.67 **high** / 12.12 **low** | 2 / 1.33 | 1.33 **high** / 0 **low** | 0.33 **high** / 0 | 73.70 **low** / 76.67 **low** |
| 11v11_professional_vs_world_class_10min_3x10 | 1.33 **low** / 3.67 **low** | 16.67 **low** / 27.78 **low** | 1.33 / 1.67 | 0 **low** / 0.67 **high** | 0 / 0 | 75.16 **low** / 73.52 **low** |
| 11v11_legendary_vs_world_class_10min_3x10 | 5.33 / 2 **low** | 59.09 **high** / 50 | 3.33 **high** / 2 | 1 **high** / 0 **low** | 0 / 0 | 77.19 **low** / 75.81 **low** |
| 11v11_world_class_vs_legendary_10min_3x10 | 3.33 **low** / 5.67 | 35 **low** / 42.78 **low** | 1.33 / 3 **high** | 0 **low** / 0.67 **high** | 0 / 0 | 78.43 / 75.22 **low** |
| 11v11_legendary_vs_amateur_10min_3x10 | 9 **high** / 2.33 **low** | 54.29 / 22.22 **low** | 1.33 / 0.67 | 0 **low** / 0.33 | 0 / 0 | 78.46 / 77.09 **low** |
| 11v11_amateur_vs_legendary_10min_3x10 | 3.67 **low** / 7.67 **high** | 24.44 **low** / 62.50 **high** | 1 / 3.67 **high** | 0.33 / 0 **low** | 0 / 0 | 80.12 / 76.80 **low** |

## 5v5 semi_pro vs amateur (10 min x 3 seeds from 10)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 10 --minutes 10 --home-difficulty semi_pro --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 10 | `42c9cf1a42c4b2a6` | |
| 11 | `ccea6844b379dee9` | |
| 12 | `97797e6618745c8a` | |

Match meta (mean over seeds): goals_total = 1.33, open_play_minutes = 10, open_play_pct_of_ticks = 97.15, shots_total = 19.33, ticks_simulated = 37061.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 1.33 | **0.83** |
| goals | 1.33 | 0 | **0.67** |
| offsides | 1 | 1.33 | **1.17** |
| passes_completed_pct | 83.03 | 85.99 | **84.51** |
| possession_pct | 53.66 | 46.34 | **50** |
| shots | 13.67 | 5.67 | **9.67** |
| shots_on_target | 7.67 | 1 | **4.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 13.67 | 5.67 | **9.67** |
| goals_per_shot | 0.08 | 0 | **0.04** |
| mean_distance_m | 8.97 | 14.28 | **11.63** |
| outside_box_pct | 28.97 | 82.22 | **55.60** |
| penalties | 0 | 0 | **0** |
| per_10min | 13.67 | 5.67 | **9.67** |
| sot_pct | 53.41 | 16.67 | **35.04** |
| xg | 3.82 | 0.70 | **2.26** |
| xg_per_10min | 3.82 | 0.70 | **2.26** |
| xg_per_shot | 0.28 | 0.12 | **0.20** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 138.7 | 118.3 | **128.5** |
| clearances_per_10min | 2 | 3 | **2.50** |
| completion.ground_pct | 88.26 | 83.23 | **85.74** |
| completion.lofted_pct | 66.11 | 27.78 | **46.94** |
| completion.switch_pct | 45.56 | 100 | **72.78** |
| completion.through_pct | 81.78 | 88.14 | **84.96** |
| completion_pct | 84.57 | 81.35 | **82.96** |
| forward_share_pct | 46.36 | 54.14 | **50.25** |
| ground_share_pct | 61.91 | 77.78 | **69.84** |
| intercepted_pct | 11.14 | 15.95 | **13.54** |
| lofted_share_pct | 5.99 | 3.67 | **4.83** |
| mean_length_m | 13.19 | 12.53 | **12.86** |
| restart_passes_per_10min | 10 | 7 | **8.50** |
| switch_share_pct | 2.92 | 0.46 | **1.69** |
| through_share_pct | 32.10 | 18.55 | **25.33** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 14 | 18 | **16** |
| interceptions_per_10min | 18 | 16.67 | **17.33** |
| tackle_attempts_per_10min | 20.67 | 8 | **14.33** |
| tackle_success_pct | 45.60 | 88.10 | **66.85** |
| tackles_won_per_10min | 10.33 | 6.33 | **8.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.37 | 0.30 | **0.34** |
| closing_down_median_s | 0.13 | 0.07 | **0.10** |
| closing_down_unpressed_pct | 44.47 | 44.21 | **44.34** |
| pressure_share_pct | 34.17 | 45.22 | **39.69** |
| receptions_per_10min | 130 | 152 | **141** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 4.95 | 0 | **2.47** |
| goals_within_10s_per_10min | 0.67 | 0 | **0.33** |
| high_turnovers_won_per_10min | 10 | 6 | **8** |
| shot_pct_of_high_turnovers | 38.03 | 23.61 | **30.82** |
| shots_within_10s_per_10min | 4.67 | 1.33 | **3** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 0 | **0.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.33 | 1.33 | **0.83** |
| fouls.challenge_per_10min | 0.33 | 1 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0.33 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 1.33 | **0.83** |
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
| carrier_episodes_per_10min | 12 | 10 | **11** |
| controlled_player_episodes_per_10min | 69 | 65.67 | **67.33** |
| episodes_per_10min | 87.33 | 87.33 | **87.33** |
| initiated_per_10min | 47.67 | 39.67 | **43.67** |
| off_ball_episodes_per_10min | 65.33 | 65.33 | **65.33** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 25 | 51.00 | **38.00** |
| catches | 0.67 | 3.67 | **2.17** |
| claims_non_save | 1.33 | 2 | **1.67** |
| dive.count | 2 | 8 | **5** |
| dive.down_max_ticks | 21.33 | 55.33 | **38.33** |
| dive.down_mean_ticks | 12.33 | 23.92 | **18.12** |
| dive.duration_max_ticks | 29.33 | 87 | **58.17** |
| dive.duration_mean_ticks | 25.39 | 38.36 | **31.87** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.67 | **0.33** |
| dive.in_goal_scored_pct | 0 | 0 | **0** |
| dive.live_ball_down.airborne_ticks_per_10min | 19 | 115.7 | **67.33** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 21.33 | 130.3 | **75.83** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 1.33 | 16 | **8.67** |
| dive.live_ball_down_ticks | 22.67 | 146.3 | **84.50** |
| dive.live_ball_down_ticks_per_10min | 22.67 | 146.3 | **84.50** |
| dive.per_10min | 2 | 8 | **5** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 47.61 | 76.35 | **61.98** |
| excursion_mean_s | 0 | 0.36 | **0.18** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 2 | 5.67 | **3.83** |
| goals_conceded | 0 | 1.33 | **0.67** |
| goals_conceded_gk_gt3m_off_line | 0 | 0 | **0** |
| goals_conceded_no_shot_found | 0 | 0.33 | **0.17** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.93 | 2.41 | **1.67** |
| hands.hold_mean_s | 0.74 | 1.74 | **1.24** |
| hands.holds | 1.33 | 4 | **2.67** |
| line_dist_at_conceded_shot_mean_m | 0 | 0.65 | **0.33** |
| line_dist_max_m | 4.98 | 5.44 | **5.21** |
| line_dist_mean_m | 3.07 | 3.00 | **3.04** |
| parries | 1 | 4 | **2.50** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0 | 0.08 | **0.04** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0 | 0.67 | **0.33** |
| rush_per_10min | 0 | 0.67 | **0.33** |
| saves | 1.67 | 8.33 | **5** |
| tips_over | 0 | 0.67 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.32 | 10.06 | **9.69** |
| attacking.anchor_dist_m.forward | 12.13 | 13.83 | **12.98** |
| attacking.anchor_dist_m.goalkeeper | 1.25 | 1.21 | **1.23** |
| attacking.anchor_dist_m.midfielder | 18.60 | 15.76 | **17.18** |
| attacking.anchor_dist_shape_m.defender | 5.79 | 5.83 | **5.81** |
| attacking.anchor_dist_shape_m.forward | 9.77 | 9.29 | **9.53** |
| attacking.anchor_dist_shape_m.midfielder | 13.40 | 9.90 | **11.65** |
| attacking.bbox_area_m2 | 398.8 | 345.3 | **372.1** |
| attacking.bbox_depth_m | 20.68 | 19.16 | **19.92** |
| attacking.bbox_width_m | 19.29 | 18.02 | **18.65** |
| attacking.length_m | 20.68 | 19.16 | **19.92** |
| attacking.nearest_mate_mean_m | 11.90 | 10.90 | **11.40** |
| attacking.nearest_mate_p10_m | 5.91 | 4.43 | **5.17** |
| attacking.pct_of_open_play | 60.39 | 39.61 | **50** |
| attacking.stretch_m | 10.39 | 9.73 | **10.06** |
| attacking.width_m | 19.29 | 18.02 | **18.65** |
| defending.anchor_dist_m.defender | 9.12 | 8.26 | **8.69** |
| defending.anchor_dist_m.forward | 14.36 | 18.04 | **16.20** |
| defending.anchor_dist_m.goalkeeper | 1.30 | 1.46 | **1.38** |
| defending.anchor_dist_m.midfielder | 14.69 | 15.46 | **15.08** |
| defending.anchor_dist_shape_m.defender | 7.41 | 7.32 | **7.37** |
| defending.anchor_dist_shape_m.forward | 8.78 | 12.70 | **10.74** |
| defending.anchor_dist_shape_m.midfielder | 8.12 | 9.64 | **8.88** |
| defending.bbox_area_m2 | 321.9 | 360.2 | **341.1** |
| defending.bbox_depth_m | 17.52 | 16.59 | **17.06** |
| defending.bbox_width_m | 17.60 | 20.36 | **18.98** |
| defending.length_m | 17.52 | 16.59 | **17.06** |
| defending.line_x_std_m | 5.33 | 5.71 | **5.52** |
| defending.line_x_variance_m2 | 42.85 | 46.39 | **44.62** |
| defending.nearest_mate_mean_m | 10.62 | 11.05 | **10.83** |
| defending.nearest_mate_p10_m | 5.18 | 5.50 | **5.34** |
| defending.pct_of_open_play | 39.61 | 60.39 | **50** |
| defending.pct_outfield_behind_ball | 67.15 | 52.40 | **59.77** |
| defending.stretch_m | 9.11 | 9.80 | **9.45** |
| defending.swarm2_pct | 0.13 | 0.48 | **0.30** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 17.60 | 20.36 | **18.98** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 24 | 27 | **25.50** |
| counterpress_pct | 49.05 | 45.59 | **47.32** |
| forward_recovery_speed_mps_0_5s | 6.19 | 6.02 | **6.10** |
| forward_sprint_share_0_5s | 56.25 | 52.03 | **54.14** |
| forward_sprint_share_0_5s_7mps | 44.96 | 39.65 | **42.31** |
| forwards_staying_high_mean | 0.74 | 0.91 | **0.83** |
| in_shape_at_turnover_pct | 42.13 | 33.92 | **38.03** |
| mid_recovery_speed_mps_0_5s | 6.08 | 6.02 | **6.05** |
| mid_sprint_share_0_5s | 52.89 | 51.78 | **52.34** |
| mid_sprint_share_0_5s_7mps | 43.69 | 41.32 | **42.51** |
| outfield_stamina_end_permille | 953.9 | 957.9 | **955.9** |
| pct_outfield_behind_ball_at_3s | 71.25 | 58.26 | **64.76** |
| pct_outfield_behind_ball_at_6s | 71.82 | 54.17 | **62.99** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 16.28 | 17.01 | **16.65** |
| time_to_shape_s | 1.08 | 1.47 | **1.28** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 25.67 | 46.17 | **35.92** |
| time_to_shape_static_s | 1.44 | 1.09 | **1.27** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.00 | 15.73 | **17.87** |
| cluster_pct | 3.61 | 1.62 | **2.61** |
| depth_m | 20.87 | 18.93 | **19.90** |
| forward_options_mean | 0.16 | 0.20 | **0.18** |
| nearest_option_dist_m | 13.07 | 12.65 | **12.86** |
| open_options_mean | 1.06 | 1.29 | **1.17** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 59.87 | 66.68 | **63.27** |
| passes_completed_tracked | 113 | 94.67 | **103.8** |
| release_pass_completed_pct | 49.60 | 68.52 | **59.06** |
| releases_per_10min | 14 | 5.67 | **9.83** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 6.33 | 3.33 | **4.83** |
| ticks_with_le1_option_pct | 64.78 | 54.23 | **59.50** |
| width_m | 18.61 | 18.31 | **18.46** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.55 | 11.06 | **10.81** |
| accel_gt10_pct | 39.07 | 40.72 | **39.90** |
| accel_mean_mps2 | 10.50 | 10.99 | **10.75** |
| class_time_pct.0 | 14.04 | 13.50 | **13.77** |
| class_time_pct.1 | 5.64 | 6.59 | **6.11** |
| class_time_pct.2 | 56.86 | 60.95 | **58.90** |
| class_time_pct.3 | 23.46 | 18.97 | **21.21** |
| dspeed_max_mps_per_tick | 6.50 | 6.54 | **6.52** |
| heading_change_p95_deg_per_tick_gt3mps | 4.52 | 4.50 | **4.51** |
| heading_change_pct.0_10 | 98.31 | 98.18 | **98.24** |
| heading_change_pct.10_45 | 1.68 | 1.81 | **1.75** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 9.47 | 8.80 | **9.14** |
| lateral_accel_mean_mps2 | 9.57 | 9.57 | **9.57** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 77.45 | 63.33 | **70.39** |
| side_flips_by_class.0_share_pct | 43.88 | 37.91 | **40.89** |
| side_flips_by_class.1_per_player_min | 22.32 | 25.35 | **23.84** |
| side_flips_by_class.1_share_pct | 5.90 | 8.12 | **7.01** |
| side_flips_by_class.2_per_player_min | 15.07 | 15.41 | **15.24** |
| side_flips_by_class.2_share_pct | 40.69 | 44.36 | **42.53** |
| side_flips_by_class.3_per_player_min | 10.29 | 10.40 | **10.34** |
| side_flips_by_class.3_share_pct | 9.53 | 9.61 | **9.57** |
| side_flips_cause.desired_per_player_min | 10.06 | 8.83 | **9.45** |
| side_flips_cause.filter_per_player_min | 9.97 | 9.76 | **9.87** |
| side_flips_cause.limiter_per_player_min | 0.93 | 1.15 | **1.04** |
| side_flips_cause.sampler_per_player_min | 1.34 | 1.27 | **1.31** |
| side_flips_per_player_min | 22.31 | 21.01 | **21.66** |
| side_flips_schmitt_per_player_min | 32.09 | 32.55 | **32.32** |
| side_flips_speed_ge3_per_player_min | 33.53 | 30.33 | **31.93** |
| side_flips_speed_lt3_per_player_min | 7.28 | 8.20 | **7.74** |
| speed_oscillation_pct | 4.78 | 5.03 | **4.90** |
| turn_rate_mean_deg_per_s | 117.6 | 118.2 | **117.9** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.05 | 0.05 | **0.05** |
| any.events_per_min | 0.07 | 0.07 | **0.07** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.07 | 0.07 | **0.07** |
| any.ticks_per_min | 0.10 | 0.10 | **0.10** |
| correction_vel_corrected_p50_mps | 0.39 | 0.39 | **0.39** |
| correction_vel_corrected_p99_mps | 8.82 | 10.35 | **9.58** |
| correction_vel_corrected_pct | 0.35 | 0.35 | **0.35** |
| correction_vel_max_mps | 12.39 | 13.07 | **12.73** |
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
| depth.max_cm | 7.33 | 7.33 | **7.33** |
| depth.mean_cm | 14.78 | 14.78 | **14.78** |
| depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.67 | 0.67 | **0.67** |
| depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 23.52 | 23.76 | **23.64** |
| dual_chaser_pct_of_loose | 11.08 | 12.07 | **11.57** |
| dual_chaser_ticks_per_min | 229.5 | 248.8 | **239.1** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0 | 0.10 | **0.05** |
| max_simultaneous_chasers | 4 | 3.67 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4.67 | 3.33 | **4** |
| headers_clear | 0.67 | 1.67 | **1.17** |
| headers_pass | 1 | 1.33 | **1.17** |
| headers_shot | 3 | 0.33 | **1.67** |
| jumps_gk | 2 | 8.67 | **5.33** |
| jumps_outfield | 10.33 | 11 | **10.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.92 | 17.06 | 31-46 |
| width_m | 18.65 | 18.98 | 35-48 |
| stretch_m | 10.06 | 9.45 | 7-16 |
| nearest_mate_mean_m | 11.40 | 10.83 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.17 | 5.34 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 amateur vs semi_pro (10 min x 3 seeds from 10)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 10 --minutes 10 --home-difficulty amateur --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 10 | `1cd124258168c0ee` | |
| 11 | `6410b2eb15355bb2` | |
| 12 | `20079891a0e8839a` | |

Match meta (mean over seeds): goals_total = 2.67, open_play_minutes = 10.00, open_play_pct_of_ticks = 96.79, shots_total = 15, ticks_simulated = 37217

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 0.33 | **0.67** |
| goals | 0.33 | 2.33 | **1.33** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 86.99 | 87.01 | **87.00** |
| possession_pct | 47.20 | 52.80 | **50** |
| shots | 6.33 | 8.67 | **7.50** |
| shots_on_target | 2 | 5 | **3.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 6.33 | 8.67 | **7.50** |
| goals_per_shot | 0.03 | 0.19 | **0.11** |
| mean_distance_m | 13.20 | 10.66 | **11.93** |
| outside_box_pct | 92.21 | 26.41 | **59.31** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 6.33 | 8.67 | **7.50** |
| sot_pct | 53.68 | 69.91 | **61.80** |
| xg | 1.00 | 1.93 | **1.47** |
| xg_per_10min | 1.00 | 1.93 | **1.47** |
| xg_per_shot | 0.16 | 0.20 | **0.18** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 107.3 | 141.3 | **124.3** |
| clearances_per_10min | 2.00 | 1.00 | **1.50** |
| completion.ground_pct | 82.73 | 89.78 | **86.25** |
| completion.lofted_pct | 51.43 | 41.67 | **46.55** |
| completion.switch_pct | 75 | 50 | **62.50** |
| completion.through_pct | 92.03 | 86.62 | **89.32** |
| completion_pct | 82.78 | 87.64 | **85.21** |
| forward_share_pct | 56.47 | 48.89 | **52.68** |
| ground_share_pct | 82.68 | 62.96 | **72.82** |
| intercepted_pct | 12.66 | 10.16 | **11.41** |
| lofted_share_pct | 2.65 | 2.10 | **2.37** |
| mean_length_m | 12.69 | 11.91 | **12.30** |
| restart_passes_per_10min | 5.67 | 5.33 | **5.50** |
| switch_share_pct | 0.66 | 0.52 | **0.59** |
| through_share_pct | 14.67 | 34.95 | **24.81** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 18.00 | 12.67 | **15.33** |
| interceptions_per_10min | 14.67 | 15.00 | **14.83** |
| tackle_attempts_per_10min | 6.67 | 16.67 | **11.67** |
| tackle_success_pct | 75.54 | 55.08 | **65.31** |
| tackles_won_per_10min | 5.67 | 8.00 | **6.83** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.43 | **0.37** |
| closing_down_median_s | 0.09 | 0.14 | **0.12** |
| closing_down_unpressed_pct | 46.67 | 45.32 | **46.00** |
| pressure_share_pct | 37.24 | 36.88 | **37.06** |
| receptions_per_10min | 151.3 | 118.3 | **134.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 3.92 | **1.96** |
| goals_within_10s_per_10min | 0 | 0.67 | **0.33** |
| high_turnovers_won_per_10min | 3.67 | 8.67 | **6.17** |
| shot_pct_of_high_turnovers | 47.22 | 37.96 | **42.59** |
| shots_within_10s_per_10min | 1.00 | 3.00 | **2.00** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0 | **0** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 0.33 | **0.67** |
| fouls.challenge_per_10min | 1.00 | 0.33 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.00 | 0.33 | **0.67** |
| fouls_per_yellow | 2 | NaN | **2** |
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
| carrier_episodes_per_10min | 7.00 | 12.67 | **9.83** |
| controlled_player_episodes_per_10min | 59.00 | 58.66 | **58.83** |
| episodes_per_10min | 75.33 | 75.33 | **75.33** |
| initiated_per_10min | 40.33 | 35.00 | **37.66** |
| off_ball_episodes_per_10min | 55.66 | 55.66 | **55.66** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 33.33 | 50 | **41.67** |
| catches | 2 | 1.67 | **1.83** |
| claims_non_save | 0.67 | 0.33 | **0.50** |
| dive.count | 4.67 | 2.67 | **3.67** |
| dive.down_max_ticks | 36.33 | 31 | **33.67** |
| dive.down_mean_ticks | 23.64 | 20.61 | **22.13** |
| dive.duration_max_ticks | 56.33 | 41.67 | **49** |
| dive.duration_mean_ticks | 39.14 | 30.94 | **35.04** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 4.76 | 0 | **2.38** |
| dive.live_ball_down.airborne_ticks_per_10min | 55.66 | 21.33 | **38.50** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 67.00 | 23.00 | **45.00** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 2 | 2.33 | **2.17** |
| dive.live_ball_down_ticks | 69 | 25.33 | **47.17** |
| dive.live_ball_down_ticks_per_10min | 69.00 | 25.33 | **47.16** |
| dive.per_10min | 4.67 | 2.67 | **3.67** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 79.07 | 63.28 | **71.17** |
| excursion_mean_s | 0.08 | 0.07 | **0.08** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 2.67 | 2 | **2.33** |
| goals_conceded | 2.33 | 0.33 | **1.33** |
| goals_conceded_gk_gt3m_off_line | 1 | 0.33 | **0.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.79 | 1.06 | **1.43** |
| hands.hold_mean_s | 1.91 | 1.32 | **1.61** |
| hands.holds | 2 | 1.67 | **1.83** |
| line_dist_at_conceded_shot_mean_m | 1.63 | 1.08 | **1.35** |
| line_dist_max_m | 5.34 | 5.39 | **5.37** |
| line_dist_mean_m | 3.10 | 3.16 | **3.13** |
| parries | 2 | 0.67 | **1.33** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.01 | 0.01 | **0.01** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.67 | 0 | **0.33** |
| rush_count | 0.33 | 0.67 | **0.50** |
| rush_per_10min | 0.33 | 0.67 | **0.50** |
| saves | 4.33 | 2.33 | **3.33** |
| tips_over | 0.33 | 0 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.19 | 8.81 | **8.50** |
| attacking.anchor_dist_m.forward | 14.08 | 15.99 | **15.04** |
| attacking.anchor_dist_m.goalkeeper | 1.15 | 1.12 | **1.14** |
| attacking.anchor_dist_m.midfielder | 13.64 | 15.23 | **14.44** |
| attacking.anchor_dist_shape_m.defender | 4.90 | 5.85 | **5.38** |
| attacking.anchor_dist_shape_m.forward | 8.59 | 10.07 | **9.33** |
| attacking.anchor_dist_shape_m.midfielder | 8.07 | 7.66 | **7.86** |
| attacking.bbox_area_m2 | 346.1 | 315.4 | **330.8** |
| attacking.bbox_depth_m | 19.90 | 17.11 | **18.50** |
| attacking.bbox_width_m | 17.12 | 19.04 | **18.08** |
| attacking.length_m | 19.90 | 17.11 | **18.50** |
| attacking.nearest_mate_mean_m | 10.92 | 10.98 | **10.95** |
| attacking.nearest_mate_p10_m | 4.65 | 5.71 | **5.18** |
| attacking.pct_of_open_play | 35.54 | 64.46 | **50** |
| attacking.stretch_m | 9.66 | 9.42 | **9.54** |
| attacking.width_m | 17.12 | 19.04 | **18.08** |
| defending.anchor_dist_m.defender | 8.86 | 9.02 | **8.94** |
| defending.anchor_dist_m.forward | 14.92 | 13.42 | **14.17** |
| defending.anchor_dist_m.goalkeeper | 1.24 | 1.25 | **1.24** |
| defending.anchor_dist_m.midfielder | 16.27 | 13.37 | **14.82** |
| defending.anchor_dist_shape_m.defender | 6.65 | 7.44 | **7.05** |
| defending.anchor_dist_shape_m.forward | 7.38 | 8.68 | **8.03** |
| defending.anchor_dist_shape_m.midfielder | 8.22 | 7.41 | **7.81** |
| defending.bbox_area_m2 | 318.8 | 315.6 | **317.2** |
| defending.bbox_depth_m | 19.18 | 16.86 | **18.02** |
| defending.bbox_width_m | 16.48 | 18.11 | **17.29** |
| defending.length_m | 19.18 | 16.86 | **18.02** |
| defending.line_x_std_m | 6.32 | 4.78 | **5.55** |
| defending.line_x_variance_m2 | 55.83 | 33.88 | **44.86** |
| defending.nearest_mate_mean_m | 10.64 | 10.73 | **10.68** |
| defending.nearest_mate_p10_m | 5.91 | 5.54 | **5.72** |
| defending.pct_of_open_play | 64.46 | 35.54 | **50** |
| defending.pct_outfield_behind_ball | 52.58 | 66.55 | **59.57** |
| defending.stretch_m | 9.15 | 8.98 | **9.06** |
| defending.swarm2_pct | 0.26 | 0.02 | **0.14** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.48 | 18.11 | **17.29** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 22.00 | 21.33 | **21.67** |
| counterpress_pct | 30.69 | 45.08 | **37.89** |
| forward_recovery_speed_mps_0_5s | 5.52 | 5.99 | **5.76** |
| forward_sprint_share_0_5s | 43.97 | 51.91 | **47.94** |
| forward_sprint_share_0_5s_7mps | 33.38 | 39.04 | **36.21** |
| forwards_staying_high_mean | 0.92 | 0.67 | **0.79** |
| in_shape_at_turnover_pct | 40.11 | 41.88 | **40.99** |
| mid_recovery_speed_mps_0_5s | 5.83 | 6.23 | **6.03** |
| mid_sprint_share_0_5s | 49.56 | 56.52 | **53.04** |
| mid_sprint_share_0_5s_7mps | 38.34 | 46.37 | **42.35** |
| outfield_stamina_end_permille | 954.5 | 957.8 | **956.1** |
| pct_outfield_behind_ball_at_3s | 56.25 | 62.27 | **59.26** |
| pct_outfield_behind_ball_at_6s | 56.41 | 72.13 | **64.27** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 5.35 | 6.83 | **6.09** |
| time_to_shape_s | 1.09 | 1.42 | **1.25** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 34.31 | 29.60 | **31.95** |
| time_to_shape_static_s | 2.53 | 0.83 | **1.68** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 15.41 | 18.10 | **16.75** |
| cluster_pct | 1.62 | 2.54 | **2.08** |
| depth_m | 20.43 | 20.61 | **20.52** |
| forward_options_mean | 0.25 | 0.12 | **0.19** |
| nearest_option_dist_m | 12.81 | 13.53 | **13.17** |
| open_options_mean | 1.26 | 1.11 | **1.18** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 66.57 | 61.29 | **63.93** |
| passes_completed_tracked | 87.33 | 121.3 | **104.3** |
| release_pass_completed_pct | 49.74 | 56.80 | **53.27** |
| releases_per_10min | 5.33 | 15.00 | **10.17** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 3.67 | 3.00 | **3.33** |
| ticks_with_le1_option_pct | 54.95 | 62.80 | **58.88** |
| width_m | 17.36 | 18.12 | **17.74** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.27 | 10.14 | **10.21** |
| accel_gt10_pct | 38.24 | 37.03 | **37.63** |
| accel_mean_mps2 | 10.20 | 10.10 | **10.15** |
| class_time_pct.0 | 14.14 | 14.32 | **14.23** |
| class_time_pct.1 | 5.96 | 5.33 | **5.64** |
| class_time_pct.2 | 59.84 | 59.92 | **59.88** |
| class_time_pct.3 | 20.06 | 20.43 | **20.25** |
| dspeed_max_mps_per_tick | 6.38 | 6.67 | **6.53** |
| heading_change_p95_deg_per_tick_gt3mps | 4.53 | 4.51 | **4.52** |
| heading_change_pct.0_10 | 98.32 | 98.41 | **98.37** |
| heading_change_pct.10_45 | 1.66 | 1.58 | **1.62** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 8.06 | 8.78 | **8.42** |
| lateral_accel_mean_mps2 | 11.49 | 12.09 | **11.79** |
| reversals_per_player_min | 0.01 | 0.02 | **0.02** |
| side_flips_by_class.0_per_player_min | 56.39 | 75.12 | **65.75** |
| side_flips_by_class.0_share_pct | 34.60 | 44.55 | **39.57** |
| side_flips_by_class.1_per_player_min | 28.72 | 21.88 | **25.30** |
| side_flips_by_class.1_share_pct | 9.11 | 5.77 | **7.44** |
| side_flips_by_class.2_per_player_min | 14.55 | 13.10 | **13.83** |
| side_flips_by_class.2_share_pct | 45.56 | 38.59 | **42.08** |
| side_flips_by_class.3_per_player_min | 10.09 | 11.64 | **10.86** |
| side_flips_by_class.3_share_pct | 10.73 | 11.09 | **10.91** |
| side_flips_cause.desired_per_player_min | 7.78 | 9.54 | **8.66** |
| side_flips_cause.filter_per_player_min | 9.32 | 8.86 | **9.09** |
| side_flips_cause.limiter_per_player_min | 0.83 | 0.92 | **0.87** |
| side_flips_cause.sampler_per_player_min | 1.20 | 1.39 | **1.30** |
| side_flips_per_player_min | 19.13 | 20.71 | **19.92** |
| side_flips_schmitt_per_player_min | 29.90 | 29.72 | **29.81** |
| side_flips_speed_ge3_per_player_min | 27.46 | 31.30 | **29.38** |
| side_flips_speed_lt3_per_player_min | 8.32 | 7.20 | **7.76** |
| speed_oscillation_pct | 5.04 | 4.90 | **4.97** |
| turn_rate_mean_deg_per_s | 137.2 | 136.8 | **137.0** |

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
| correction_vel_corrected_p50_mps | 0.32 | 0.38 | **0.35** |
| correction_vel_corrected_p99_mps | 8.47 | 8.21 | **8.34** |
| correction_vel_corrected_pct | 0.42 | 0.42 | **0.42** |
| correction_vel_max_mps | 12.37 | 11.66 | **12.02** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.07 | 0.07 | **0.07** |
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
| cruise_over72_pct | 20.69 | 21.56 | **21.13** |
| dual_chaser_pct_of_loose | 11.59 | 9.94 | **10.77** |
| dual_chaser_ticks_per_min | 223.4 | 193.8 | **208.6** |
| engagers3_pct_of_carrier_ticks | 0 | 0.02 | **0.01** |
| engagers3_ticks_per_min | 0 | 0.17 | **0.08** |
| mark_steal_per_defender_min | 0.30 | 0 | **0.15** |
| max_simultaneous_chasers | 3 | 3.33 | **3.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 2 | 3.67 | **2.83** |
| headers_clear | 0.33 | 1 | **0.67** |
| headers_pass | 1.67 | 0.67 | **1.17** |
| headers_shot | 0 | 2 | **1** |
| jumps_gk | 3.33 | 3 | **3.17** |
| jumps_outfield | 6 | 7 | **6.50** |
| max_airborne_outfield | 0.67 | 0.67 | **0.67** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 18.50 | 18.02 | 31-46 |
| width_m | 18.08 | 17.29 | 35-48 |
| stretch_m | 9.54 | 9.06 | 7-16 |
| nearest_mate_mean_m | 10.95 | 10.68 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.18 | 5.72 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs semi_pro (10 min x 3 seeds from 10)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 10 --minutes 10 --home-difficulty professional --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 10 | `62fd4181aaa3ec28` | |
| 11 | `d0ac033be807500e` | |
| 12 | `f0abfcbf1830958d` | |

Match meta (mean over seeds): goals_total = 3.67, open_play_minutes = 10, open_play_pct_of_ticks = 95.33, shots_total = 24.33, ticks_simulated = 37771.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 0.33 | **0.50** |
| goals | 2.33 | 1.33 | **1.83** |
| offsides | 0.33 | 0.67 | **0.50** |
| passes_completed_pct | 87.30 | 87.85 | **87.57** |
| possession_pct | 45.38 | 54.62 | **50** |
| shots | 14.67 | 9.67 | **12.17** |
| shots_on_target | 7 | 6 | **6.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 14.67 | 9.67 | **12.17** |
| goals_per_shot | 0.16 | 0.17 | **0.17** |
| mean_distance_m | 10.47 | 10.21 | **10.34** |
| outside_box_pct | 49.31 | 39.90 | **44.60** |
| penalties | 0 | 0 | **0** |
| per_10min | 14.67 | 9.67 | **12.17** |
| sot_pct | 47.92 | 65.91 | **56.91** |
| xg | 3.21 | 2.15 | **2.68** |
| xg_per_10min | 3.21 | 2.15 | **2.68** |
| xg_per_shot | 0.22 | 0.23 | **0.23** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 170.7 | 208.3 | **189.5** |
| clearances_per_10min | 3.33 | 0.67 | **2** |
| completion.ground_pct | 92.83 | 89.90 | **91.37** |
| completion.lofted_pct | 45.56 | 43.52 | **44.54** |
| completion.switch_pct | 75 | 0 | **37.50** |
| completion.through_pct | 80.53 | 85.73 | **83.13** |
| completion_pct | 86.74 | 87.26 | **87.00** |
| forward_share_pct | 52.73 | 51.10 | **51.92** |
| ground_share_pct | 59.99 | 64.65 | **62.32** |
| intercepted_pct | 12.10 | 10.99 | **11.54** |
| lofted_share_pct | 3.32 | 3.02 | **3.17** |
| mean_length_m | 12.29 | 12.46 | **12.37** |
| restart_passes_per_10min | 7.67 | 10.33 | **9** |
| switch_share_pct | 1.35 | 0.32 | **0.84** |
| through_share_pct | 36.69 | 32.33 | **34.51** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 22 | 20.67 | **21.33** |
| interceptions_per_10min | 23 | 20.67 | **21.83** |
| tackle_attempts_per_10min | 29.33 | 21.33 | **25.33** |
| tackle_success_pct | 52.78 | 51.75 | **52.27** |
| tackles_won_per_10min | 15.67 | 11 | **13.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.30 | 0.34 | **0.32** |
| closing_down_median_s | 0.10 | 0.05 | **0.08** |
| closing_down_unpressed_pct | 45.48 | 48.03 | **46.75** |
| pressure_share_pct | 36.13 | 35.00 | **35.57** |
| receptions_per_10min | 225.3 | 194.3 | **209.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 3.33 | 0 | **1.67** |
| goals_within_10s_per_10min | 0.33 | 0 | **0.17** |
| high_turnovers_won_per_10min | 12 | 9 | **10.50** |
| shot_pct_of_high_turnovers | 36.51 | 9.52 | **23.02** |
| shots_within_10s_per_10min | 4.33 | 1 | **2.67** |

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
| carrier_episodes_per_10min | 14 | 23.33 | **18.67** |
| controlled_player_episodes_per_10min | 65.67 | 66.33 | **66** |
| episodes_per_10min | 92.67 | 92.67 | **92.67** |
| initiated_per_10min | 51 | 41.67 | **46.33** |
| off_ball_episodes_per_10min | 55.33 | 55.33 | **55.33** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 33.33 | 66.14 | **49.74** |
| catches | 2 | 4.33 | **3.17** |
| claims_non_save | 0 | 0.67 | **0.33** |
| dive.count | 4.67 | 8 | **6.33** |
| dive.down_max_ticks | 37.33 | 46.67 | **42** |
| dive.down_mean_ticks | 19.44 | 22.44 | **20.94** |
| dive.duration_max_ticks | 51 | 68.67 | **59.83** |
| dive.duration_mean_ticks | 30.33 | 34.99 | **32.66** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 0 | 3.33 | **1.67** |
| dive.live_ball_down.airborne_ticks_per_10min | 61 | 65 | **63** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 64.67 | 77 | **70.83** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 4.33 | **2.17** |
| dive.live_ball_down.scramble_ticks_per_10min | 10.67 | 24 | **17.33** |
| dive.live_ball_down_ticks | 75.33 | 105.3 | **90.33** |
| dive.live_ball_down_ticks_per_10min | 75.33 | 105.3 | **90.33** |
| dive.per_10min | 4.67 | 8 | **6.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 62.59 | 68.46 | **65.53** |
| excursion_mean_s | 0.04 | 0 | **0.02** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 2 | 5 | **3.50** |
| goals_conceded | 1.33 | 2.33 | **1.83** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 1.67 | **1** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.51 | 1.69 | **1.60** |
| hands.hold_mean_s | 1.38 | 1.28 | **1.33** |
| hands.holds | 2 | 4.67 | **3.33** |
| line_dist_at_conceded_shot_mean_m | 1.04 | 3.30 | **2.17** |
| line_dist_max_m | 5.36 | 5.06 | **5.21** |
| line_dist_mean_m | 3.10 | 3.11 | **3.11** |
| parries | 2.67 | 2 | **2.33** |
| parry_central_rest_pct | 0 | 16.67 | **8.33** |
| pct_outside_6yd | 0.01 | 0 | **0.00** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 0.33 | 0 | **0.17** |
| rush_per_10min | 0.33 | 0 | **0.17** |
| saves | 6 | 7 | **6.50** |
| tips_over | 1.33 | 0.67 | **1** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.63 | 9.46 | **9.04** |
| attacking.anchor_dist_m.forward | 12.02 | 12.50 | **12.26** |
| attacking.anchor_dist_m.goalkeeper | 1.10 | 1.11 | **1.10** |
| attacking.anchor_dist_m.midfielder | 15.20 | 15.20 | **15.20** |
| attacking.anchor_dist_shape_m.defender | 4.66 | 4.93 | **4.80** |
| attacking.anchor_dist_shape_m.forward | 8.87 | 9.10 | **8.98** |
| attacking.anchor_dist_shape_m.midfielder | 9.24 | 8.80 | **9.02** |
| attacking.bbox_area_m2 | 352.2 | 352.3 | **352.2** |
| attacking.bbox_depth_m | 20.68 | 20.30 | **20.49** |
| attacking.bbox_width_m | 16.93 | 17.35 | **17.14** |
| attacking.length_m | 20.68 | 20.30 | **20.49** |
| attacking.nearest_mate_mean_m | 11.13 | 11.11 | **11.12** |
| attacking.nearest_mate_p10_m | 4.68 | 4.57 | **4.62** |
| attacking.pct_of_open_play | 45.26 | 54.74 | **50** |
| attacking.stretch_m | 9.86 | 9.84 | **9.85** |
| attacking.width_m | 16.93 | 17.35 | **17.14** |
| defending.anchor_dist_m.defender | 7.87 | 8.31 | **8.09** |
| defending.anchor_dist_m.forward | 15.51 | 15.00 | **15.25** |
| defending.anchor_dist_m.goalkeeper | 1.27 | 1.31 | **1.29** |
| defending.anchor_dist_m.midfielder | 14.16 | 13.80 | **13.98** |
| defending.anchor_dist_shape_m.defender | 7.30 | 7.54 | **7.42** |
| defending.anchor_dist_shape_m.forward | 8.91 | 8.69 | **8.80** |
| defending.anchor_dist_shape_m.midfielder | 7.96 | 7.76 | **7.86** |
| defending.bbox_area_m2 | 266.4 | 255.1 | **260.7** |
| defending.bbox_depth_m | 16.16 | 15.80 | **15.98** |
| defending.bbox_width_m | 16.10 | 15.90 | **16.00** |
| defending.length_m | 16.16 | 15.80 | **15.98** |
| defending.line_x_std_m | 4.70 | 4.38 | **4.54** |
| defending.line_x_variance_m2 | 32.43 | 28.65 | **30.54** |
| defending.nearest_mate_mean_m | 9.82 | 9.67 | **9.74** |
| defending.nearest_mate_p10_m | 4.99 | 4.95 | **4.97** |
| defending.pct_of_open_play | 54.74 | 45.26 | **50** |
| defending.pct_outfield_behind_ball | 65.41 | 62.12 | **63.76** |
| defending.stretch_m | 8.33 | 8.18 | **8.25** |
| defending.swarm2_pct | 0.09 | 0.26 | **0.17** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.10 | 15.90 | **16.00** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 33.33 | 39.33 | **36.33** |
| counterpress_pct | 50.07 | 44.20 | **47.13** |
| forward_recovery_speed_mps_0_5s | 5.88 | 6.04 | **5.96** |
| forward_sprint_share_0_5s | 48.97 | 52.91 | **50.94** |
| forward_sprint_share_0_5s_7mps | 37.12 | 42.01 | **39.57** |
| forwards_staying_high_mean | 0.79 | 0.85 | **0.82** |
| in_shape_at_turnover_pct | 51.56 | 35.82 | **43.69** |
| mid_recovery_speed_mps_0_5s | 5.82 | 6.04 | **5.93** |
| mid_sprint_share_0_5s | 49.37 | 51.79 | **50.58** |
| mid_sprint_share_0_5s_7mps | 37.94 | 40.50 | **39.22** |
| outfield_stamina_end_permille | 974.8 | 983.8 | **979.2** |
| pct_outfield_behind_ball_at_3s | 69.28 | 62.48 | **65.88** |
| pct_outfield_behind_ball_at_6s | 65.06 | 61.10 | **63.08** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 10.84 | 16.68 | **13.76** |
| time_to_shape_s | 0.93 | 1.00 | **0.96** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 20.14 | 34.84 | **27.49** |
| time_to_shape_static_s | 0.96 | 1.00 | **0.98** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.92 | 25.91 | **23.91** |
| cluster_pct | 0.66 | 1.64 | **1.15** |
| depth_m | 20.52 | 20.25 | **20.39** |
| forward_options_mean | 0.21 | 0.20 | **0.20** |
| nearest_option_dist_m | 12.86 | 12.70 | **12.78** |
| open_options_mean | 1.23 | 1.23 | **1.23** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 61.95 | 62.15 | **62.05** |
| passes_completed_tracked | 145 | 177 | **161** |
| release_pass_completed_pct | 67.47 | 69.82 | **68.65** |
| releases_per_10min | 26.67 | 17.67 | **22.17** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 3.67 | 4 | **3.83** |
| ticks_with_le1_option_pct | 56.82 | 56.85 | **56.83** |
| width_m | 16.80 | 17.53 | **17.16** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.20 | 12.33 | **12.27** |
| accel_gt10_pct | 45.86 | 45.78 | **45.82** |
| accel_mean_mps2 | 12.13 | 12.24 | **12.19** |
| class_time_pct.0 | 11.48 | 12.97 | **12.22** |
| class_time_pct.1 | 8.29 | 7.22 | **7.75** |
| class_time_pct.2 | 61.67 | 60.34 | **61.00** |
| class_time_pct.3 | 18.57 | 19.48 | **19.02** |
| dspeed_max_mps_per_tick | 7.19 | 6.60 | **6.90** |
| heading_change_p95_deg_per_tick_gt3mps | 4.58 | 4.59 | **4.59** |
| heading_change_pct.0_10 | 97.98 | 98.02 | **98.00** |
| heading_change_pct.10_45 | 2.01 | 1.97 | **1.99** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 12.25 | 13.47 | **12.86** |
| lateral_accel_mean_mps2 | 8.18 | 8.39 | **8.29** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 100.1 | 105.4 | **102.7** |
| side_flips_by_class.0_share_pct | 40.07 | 43.91 | **41.99** |
| side_flips_by_class.1_per_player_min | 26.10 | 28.24 | **27.17** |
| side_flips_by_class.1_share_pct | 7.53 | 6.54 | **7.03** |
| side_flips_by_class.2_per_player_min | 20.11 | 21.14 | **20.63** |
| side_flips_by_class.2_share_pct | 43.23 | 40.98 | **42.11** |
| side_flips_by_class.3_per_player_min | 14.10 | 13.70 | **13.90** |
| side_flips_by_class.3_share_pct | 9.16 | 8.57 | **8.87** |
| side_flips_cause.desired_per_player_min | 12.96 | 15.32 | **14.14** |
| side_flips_cause.filter_per_player_min | 12.77 | 13.33 | **13.05** |
| side_flips_cause.limiter_per_player_min | 1.16 | 1.03 | **1.10** |
| side_flips_cause.sampler_per_player_min | 1.79 | 1.43 | **1.61** |
| side_flips_per_player_min | 28.68 | 31.12 | **29.90** |
| side_flips_schmitt_per_player_min | 42.73 | 43.08 | **42.91** |
| side_flips_speed_ge3_per_player_min | 37.08 | 40.95 | **39.01** |
| side_flips_speed_lt3_per_player_min | 12.58 | 11.68 | **12.13** |
| speed_oscillation_pct | 5.11 | 5.05 | **5.08** |
| turn_rate_mean_deg_per_s | 108.9 | 108.5 | **108.7** |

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
| correction_vel_corrected_p50_mps | 0.48 | 0.47 | **0.47** |
| correction_vel_corrected_p99_mps | 12.94 | 12.66 | **12.80** |
| correction_vel_corrected_pct | 0.08 | 0.08 | **0.08** |
| correction_vel_max_mps | 13.55 | 13.12 | **13.34** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.05 | 0.06 | **0.05** |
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
| cruise_over72_pct | 28.84 | 31.29 | **30.07** |
| dual_chaser_pct_of_loose | 16.75 | 16.88 | **16.81** |
| dual_chaser_ticks_per_min | 305.6 | 308.3 | **306.9** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.16 | 0.08 | **0.12** |
| max_simultaneous_chasers | 4 | 3.67 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 5.33 | 4.33 | **4.83** |
| headers_clear | 0.33 | 1 | **0.67** |
| headers_pass | 2.67 | 1.33 | **2** |
| headers_shot | 2.33 | 2 | **2.17** |
| jumps_gk | 5.33 | 7.67 | **6.50** |
| jumps_outfield | 11.67 | 10 | **10.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.49 | 15.98 | 31-46 |
| width_m | 17.14 | 16.00 | 35-48 |
| stretch_m | 9.85 | 8.25 | 7-16 |
| nearest_mate_mean_m | 11.12 | 9.74 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.62 | 4.97 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 semi_pro vs professional (10 min x 3 seeds from 10)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 10 --minutes 10 --home-difficulty semi_pro --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 10 | `1df2d289166519b9` | |
| 11 | `8e576991c66d3709` | |
| 12 | `8baccab79f7e31db` | |

Match meta (mean over seeds): goals_total = 4, open_play_minutes = 10, open_play_pct_of_ticks = 95.27, shots_total = 21, ticks_simulated = 37788.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 2 | **1.50** |
| goals | 1.67 | 2.33 | **2** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 88.57 | 86.14 | **87.36** |
| possession_pct | 51.71 | 48.29 | **50** |
| shots | 10.33 | 10.67 | **10.50** |
| shots_on_target | 3.33 | 5.67 | **4.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 10.33 | 10.67 | **10.50** |
| goals_per_shot | 0.16 | 0.20 | **0.18** |
| mean_distance_m | 11.08 | 10.46 | **10.77** |
| outside_box_pct | 45.45 | 38.08 | **41.77** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 10.33 | 10.67 | **10.50** |
| sot_pct | 32.42 | 52.80 | **42.61** |
| xg | 2.21 | 2.48 | **2.35** |
| xg_per_10min | 2.21 | 2.48 | **2.35** |
| xg_per_shot | 0.22 | 0.22 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 197.3 | 202.7 | **200** |
| clearances_per_10min | 2.33 | 3.67 | **3** |
| completion.ground_pct | 91.26 | 93.32 | **92.29** |
| completion.lofted_pct | 46.30 | 44.98 | **45.64** |
| completion.switch_pct | 44.44 | 24.44 | **34.44** |
| completion.through_pct | 85.51 | 79.44 | **82.48** |
| completion_pct | 87.96 | 86.30 | **87.13** |
| forward_share_pct | 52.08 | 51.67 | **51.87** |
| ground_share_pct | 64.33 | 60.82 | **62.57** |
| intercepted_pct | 10.85 | 11.06 | **10.96** |
| lofted_share_pct | 3.24 | 3.94 | **3.59** |
| mean_length_m | 11.58 | 12.34 | **11.96** |
| restart_passes_per_10min | 9.33 | 6.67 | **8** |
| switch_share_pct | 1.01 | 1.97 | **1.49** |
| through_share_pct | 32.43 | 35.24 | **33.84** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 23.33 | 21.67 | **22.50** |
| interceptions_per_10min | 22.33 | 21.33 | **21.83** |
| tackle_attempts_per_10min | 23 | 26.33 | **24.67** |
| tackle_success_pct | 55.71 | 60.20 | **57.96** |
| tackles_won_per_10min | 13 | 15.67 | **14.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.33 | **0.32** |
| closing_down_median_s | 0.06 | 0.11 | **0.09** |
| closing_down_unpressed_pct | 47.42 | 46.35 | **46.89** |
| pressure_share_pct | 35.19 | 33.28 | **34.23** |
| receptions_per_10min | 220.7 | 220.3 | **220.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 6.94 | 15.56 | **11.25** |
| goals_within_10s_per_10min | 0.67 | 1.67 | **1.17** |
| high_turnovers_won_per_10min | 9.33 | 11.67 | **10.50** |
| shot_pct_of_high_turnovers | 23.61 | 30.56 | **27.08** |
| shots_within_10s_per_10min | 2.33 | 3.67 | **3** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 1 | **1** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 2 | **1.50** |
| fouls.challenge_per_10min | 1 | 1.33 | **1.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0.67 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1 | 2 | **1.50** |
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
| carrier_episodes_per_10min | 21 | 17.67 | **19.33** |
| controlled_player_episodes_per_10min | 69.67 | 75.33 | **72.50** |
| episodes_per_10min | 98 | 98 | **98** |
| initiated_per_10min | 45 | 53 | **49** |
| off_ball_episodes_per_10min | 59.33 | 59.33 | **59.33** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 43.33 | 50 | **46.67** |
| catches | 2 | 2 | **2** |
| claims_non_save | 0 | 0.67 | **0.33** |
| dive.count | 6 | 5 | **5.50** |
| dive.down_max_ticks | 43 | 43 | **43** |
| dive.down_mean_ticks | 19.61 | 24.11 | **21.86** |
| dive.duration_max_ticks | 62 | 62.33 | **62.17** |
| dive.duration_mean_ticks | 30.86 | 41.58 | **36.22** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 10.32 | 4.17 | **7.24** |
| dive.live_ball_down.airborne_ticks_per_10min | 64.67 | 68 | **66.33** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 78.67 | 82 | **80.33** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 21.33 | 2.67 | **12** |
| dive.live_ball_down_ticks | 100 | 84.67 | **92.33** |
| dive.live_ball_down_ticks_per_10min | 100 | 84.67 | **92.33** |
| dive.per_10min | 6 | 5 | **5.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 62.55 | 80.79 | **71.67** |
| excursion_mean_s | 0.06 | 0.08 | **0.07** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 2 | 2.67 | **2.33** |
| goals_conceded | 2.33 | 1.67 | **2** |
| goals_conceded_gk_gt3m_off_line | 1.67 | 0.67 | **1.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.99 | 2.23 | **2.11** |
| hands.hold_mean_s | 1.79 | 1.55 | **1.67** |
| hands.holds | 2 | 2.33 | **2.17** |
| line_dist_at_conceded_shot_mean_m | 3.35 | 2.07 | **2.71** |
| line_dist_max_m | 5.40 | 5.11 | **5.25** |
| line_dist_mean_m | 3.08 | 3.10 | **3.09** |
| parries | 2.33 | 1.67 | **2** |
| parry_central_rest_pct | 0 | 16.67 | **8.33** |
| pct_outside_6yd | 0.01 | 0.01 | **0.01** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.33 | 0.33 | **0.33** |
| rush_per_10min | 0.33 | 0.33 | **0.33** |
| saves | 4.67 | 4.33 | **4.50** |
| tips_over | 0.33 | 0.67 | **0.50** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.20 | 9.60 | **9.40** |
| attacking.anchor_dist_m.forward | 12.48 | 13.05 | **12.76** |
| attacking.anchor_dist_m.goalkeeper | 1.09 | 1.09 | **1.09** |
| attacking.anchor_dist_m.midfielder | 16.11 | 16.47 | **16.29** |
| attacking.anchor_dist_shape_m.defender | 4.84 | 5.13 | **4.98** |
| attacking.anchor_dist_shape_m.forward | 9.38 | 9.38 | **9.38** |
| attacking.anchor_dist_shape_m.midfielder | 9.94 | 10.12 | **10.03** |
| attacking.bbox_area_m2 | 340.3 | 357.8 | **349.0** |
| attacking.bbox_depth_m | 20.00 | 20.32 | **20.16** |
| attacking.bbox_width_m | 16.95 | 17.38 | **17.17** |
| attacking.length_m | 20.00 | 20.32 | **20.16** |
| attacking.nearest_mate_mean_m | 10.78 | 11.08 | **10.93** |
| attacking.nearest_mate_p10_m | 4.23 | 4.36 | **4.30** |
| attacking.pct_of_open_play | 51.25 | 48.75 | **50** |
| attacking.stretch_m | 9.69 | 9.90 | **9.79** |
| attacking.width_m | 16.95 | 17.38 | **17.17** |
| defending.anchor_dist_m.defender | 8.60 | 7.95 | **8.27** |
| defending.anchor_dist_m.forward | 15.99 | 15.17 | **15.58** |
| defending.anchor_dist_m.goalkeeper | 1.32 | 1.29 | **1.30** |
| defending.anchor_dist_m.midfielder | 14.57 | 14.27 | **14.42** |
| defending.anchor_dist_shape_m.defender | 7.75 | 7.29 | **7.52** |
| defending.anchor_dist_shape_m.forward | 9.04 | 8.88 | **8.96** |
| defending.anchor_dist_shape_m.midfielder | 7.97 | 8.12 | **8.04** |
| defending.bbox_area_m2 | 250.4 | 273.2 | **261.8** |
| defending.bbox_depth_m | 15.46 | 16.36 | **15.91** |
| defending.bbox_width_m | 15.96 | 16.36 | **16.16** |
| defending.length_m | 15.46 | 16.36 | **15.91** |
| defending.line_x_std_m | 4.39 | 4.66 | **4.52** |
| defending.line_x_variance_m2 | 28.57 | 31.53 | **30.05** |
| defending.nearest_mate_mean_m | 9.54 | 10.02 | **9.78** |
| defending.nearest_mate_p10_m | 4.81 | 5.30 | **5.05** |
| defending.pct_of_open_play | 48.75 | 51.25 | **50** |
| defending.pct_outfield_behind_ball | 62.77 | 64.27 | **63.52** |
| defending.stretch_m | 8.11 | 8.46 | **8.28** |
| defending.swarm2_pct | 0.09 | 0.04 | **0.06** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.96 | 16.36 | **16.16** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 38.67 | 34 | **36.33** |
| counterpress_pct | 48.89 | 52.71 | **50.80** |
| forward_recovery_speed_mps_0_5s | 5.94 | 5.94 | **5.94** |
| forward_sprint_share_0_5s | 50.15 | 50.33 | **50.24** |
| forward_sprint_share_0_5s_7mps | 38.32 | 38.17 | **38.24** |
| forwards_staying_high_mean | 0.83 | 0.87 | **0.85** |
| in_shape_at_turnover_pct | 31.65 | 37.40 | **34.53** |
| mid_recovery_speed_mps_0_5s | 6.08 | 6.29 | **6.18** |
| mid_sprint_share_0_5s | 53.37 | 56.95 | **55.16** |
| mid_sprint_share_0_5s_7mps | 42.26 | 45.92 | **44.09** |
| outfield_stamina_end_permille | 987.2 | 983.1 | **985.1** |
| pct_outfield_behind_ball_at_3s | 62.94 | 64.09 | **63.52** |
| pct_outfield_behind_ball_at_6s | 66.22 | 58.60 | **62.41** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 14.35 | 9.90 | **12.13** |
| time_to_shape_s | 1.09 | 1.02 | **1.05** |
| time_to_shape_static_capped_pct | 2.67 | 0 | **1.33** |
| time_to_shape_static_excluded_pct | 35.19 | 25.73 | **30.46** |
| time_to_shape_static_s | 1.35 | 0.72 | **1.03** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 24.15 | 22.52 | **23.34** |
| cluster_pct | 2.05 | 3.12 | **2.59** |
| depth_m | 19.97 | 20.02 | **20.00** |
| forward_options_mean | 0.22 | 0.22 | **0.22** |
| nearest_option_dist_m | 12.70 | 13.01 | **12.85** |
| open_options_mean | 1.24 | 1.22 | **1.23** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 62.76 | 62.99 | **62.88** |
| passes_completed_tracked | 171.7 | 173.7 | **172.7** |
| release_pass_completed_pct | 57.73 | 55.62 | **56.67** |
| releases_per_10min | 19.67 | 31 | **25.33** |
| run_abandon_per_10min | 0.33 | 0.33 | **0.33** |
| runs_in_behind_per_10min | 4.33 | 7 | **5.67** |
| ticks_with_le1_option_pct | 57.70 | 58.47 | **58.09** |
| width_m | 17.13 | 17.15 | **17.14** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.34 | 12.53 | **12.43** |
| accel_gt10_pct | 46.23 | 46.63 | **46.43** |
| accel_mean_mps2 | 12.25 | 12.45 | **12.35** |
| class_time_pct.0 | 12.55 | 12.28 | **12.41** |
| class_time_pct.1 | 7.81 | 7.58 | **7.70** |
| class_time_pct.2 | 60.08 | 60.58 | **60.33** |
| class_time_pct.3 | 19.56 | 19.57 | **19.56** |
| dspeed_max_mps_per_tick | 6.38 | 7.20 | **6.79** |
| heading_change_p95_deg_per_tick_gt3mps | 4.64 | 4.62 | **4.63** |
| heading_change_pct.0_10 | 97.99 | 97.82 | **97.90** |
| heading_change_pct.10_45 | 2.00 | 2.18 | **2.09** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 13.65 | 13.42 | **13.53** |
| lateral_accel_mean_mps2 | 8.31 | 8.46 | **8.39** |
| reversals_per_player_min | 0.02 | 0.02 | **0.02** |
| side_flips_by_class.0_per_player_min | 103.4 | 108.8 | **106.1** |
| side_flips_by_class.0_share_pct | 42.19 | 42.75 | **42.47** |
| side_flips_by_class.1_per_player_min | 27.53 | 26.55 | **27.04** |
| side_flips_by_class.1_share_pct | 7.00 | 6.47 | **6.73** |
| side_flips_by_class.2_per_player_min | 20.33 | 21.01 | **20.67** |
| side_flips_by_class.2_share_pct | 39.74 | 40.74 | **40.24** |
| side_flips_by_class.3_per_player_min | 17.35 | 16.01 | **16.68** |
| side_flips_by_class.3_share_pct | 11.07 | 10.04 | **10.55** |
| side_flips_cause.desired_per_player_min | 14.01 | 14.07 | **14.04** |
| side_flips_cause.filter_per_player_min | 13.74 | 13.82 | **13.78** |
| side_flips_cause.limiter_per_player_min | 1.12 | 1.35 | **1.24** |
| side_flips_cause.sampler_per_player_min | 1.87 | 1.99 | **1.93** |
| side_flips_per_player_min | 30.74 | 31.24 | **30.99** |
| side_flips_schmitt_per_player_min | 43.91 | 43.83 | **43.87** |
| side_flips_speed_ge3_per_player_min | 40.56 | 40.45 | **40.51** |
| side_flips_speed_lt3_per_player_min | 12.48 | 13.85 | **13.16** |
| speed_oscillation_pct | 5.12 | 5.09 | **5.10** |
| turn_rate_mean_deg_per_s | 110.3 | 112.1 | **111.2** |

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
| correction_vel_corrected_p50_mps | 0.43 | 0.41 | **0.42** |
| correction_vel_corrected_p99_mps | 12.74 | 12.88 | **12.81** |
| correction_vel_corrected_pct | 0.09 | 0.09 | **0.09** |
| correction_vel_max_mps | 13.88 | 13.81 | **13.85** |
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
| depth.mean_cm | 18.46 | 18.46 | **18.46** |
| depth.restart_onset_episodes_per_10min | 1 | 1 | **1** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1 | 1 | **1** |
| depth.ticks_gt5cm_per_10min | 1 | 1 | **1** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 28.86 | 28.92 | **28.89** |
| dual_chaser_pct_of_loose | 18.15 | 17.13 | **17.64** |
| dual_chaser_ticks_per_min | 341.1 | 321.7 | **331.4** |
| engagers3_pct_of_carrier_ticks | 0 | 0.02 | **0.01** |
| engagers3_ticks_per_min | 0 | 0.13 | **0.07** |
| mark_steal_per_defender_min | 0.14 | 0.13 | **0.14** |
| max_simultaneous_chasers | 3.67 | 3.67 | **3.67** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 5.33 | 4.33 | **4.83** |
| headers_clear | 1.33 | 0.67 | **1** |
| headers_pass | 2 | 2 | **2** |
| headers_shot | 2 | 1.67 | **1.83** |
| jumps_gk | 6 | 5.67 | **5.83** |
| jumps_outfield | 12.33 | 12 | **12.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.16 | 15.91 | 31-46 |
| width_m | 17.17 | 16.16 | 35-48 |
| stretch_m | 9.79 | 8.28 | 7-16 |
| nearest_mate_mean_m | 10.93 | 9.78 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.30 | 5.05 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 world_class vs professional (10 min x 3 seeds from 10)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 10 --minutes 10 --home-difficulty world_class --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 10 | `efe7a7c6a782c92e` | |
| 11 | `296fed3b4126aa9c` | |
| 12 | `d784586271532014` | |

Match meta (mean over seeds): goals_total = 3.67, open_play_minutes = 10.00, open_play_pct_of_ticks = 94.89, shots_total = 21.67, ticks_simulated = 37955.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.33 | 0.33 | **0.33** |
| goals | 2.33 | 1.33 | **1.83** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 87.18 | 87.08 | **87.13** |
| possession_pct | 50.46 | 49.54 | **50** |
| shots | 14.67 | 7 | **10.83** |
| shots_on_target | 6.67 | 4.33 | **5.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 14.67 | 7 | **10.83** |
| goals_per_shot | 0.16 | 0.20 | **0.18** |
| mean_distance_m | 9.85 | 9.15 | **9.50** |
| outside_box_pct | 35.25 | 20.37 | **27.81** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 14.66 | 7.00 | **10.83** |
| sot_pct | 43.53 | 62.96 | **53.25** |
| xg | 3.35 | 1.97 | **2.66** |
| xg_per_10min | 3.35 | 1.97 | **2.66** |
| xg_per_shot | 0.23 | 0.29 | **0.26** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 216.3 | 195.3 | **205.8** |
| clearances_per_10min | 3.00 | 1.67 | **2.33** |
| completion.ground_pct | 91.38 | 91.38 | **91.38** |
| completion.lofted_pct | 49.05 | 32.78 | **40.91** |
| completion.switch_pct | 36.11 | 58.33 | **47.22** |
| completion.through_pct | 82.49 | 82.91 | **82.70** |
| completion_pct | 86.93 | 86.50 | **86.71** |
| forward_share_pct | 48.87 | 51.52 | **50.20** |
| ground_share_pct | 62.05 | 57.39 | **59.72** |
| intercepted_pct | 9.35 | 11.63 | **10.49** |
| lofted_share_pct | 3.10 | 2.59 | **2.84** |
| mean_length_m | 12.27 | 12.67 | **12.47** |
| restart_passes_per_10min | 9.00 | 13.33 | **11.16** |
| switch_share_pct | 1.37 | 1.73 | **1.55** |
| through_share_pct | 34.85 | 40.02 | **37.43** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 22.66 | 17.00 | **19.83** |
| interceptions_per_10min | 22.66 | 20.33 | **21.50** |
| tackle_attempts_per_10min | 36.66 | 27.99 | **32.33** |
| tackle_success_pct | 66.62 | 52.07 | **59.35** |
| tackles_won_per_10min | 24.00 | 14.66 | **19.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.28 | **0.30** |
| closing_down_median_s | 0.12 | 0.06 | **0.09** |
| closing_down_unpressed_pct | 42.75 | 50.88 | **46.82** |
| pressure_share_pct | 34.34 | 35.90 | **35.12** |
| receptions_per_10min | 217.6 | 236.3 | **227.0** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 7.52 | 0 | **3.76** |
| goals_within_10s_per_10min | 0.67 | 0 | **0.33** |
| high_turnovers_won_per_10min | 10.33 | 8.66 | **9.50** |
| shot_pct_of_high_turnovers | 36.76 | 19.17 | **27.97** |
| shots_within_10s_per_10min | 3.67 | 2.00 | **2.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.33 | **0.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.33 | 0.33 | **0.33** |
| fouls.challenge_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.33 | 0.33 | **0.33** |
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
| carrier_episodes_per_10min | 16.33 | 24.00 | **20.16** |
| controlled_player_episodes_per_10min | 71.32 | 77.98 | **74.65** |
| episodes_per_10min | 113.6 | 113.6 | **113.6** |
| initiated_per_10min | 60.99 | 52.65 | **56.82** |
| off_ball_episodes_per_10min | 73.32 | 73.32 | **73.32** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 69.44 | 43.33 | **56.39** |
| catches | 3 | 3 | **3** |
| claims_non_save | 1.33 | 0 | **0.67** |
| dive.count | 5.33 | 7.33 | **6.33** |
| dive.down_max_ticks | 39.33 | 34.67 | **37** |
| dive.down_mean_ticks | 23.33 | 21.38 | **22.35** |
| dive.duration_max_ticks | 55.67 | 54.67 | **55.17** |
| dive.duration_mean_ticks | 33.64 | 31.79 | **32.72** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 13.10 | 16.67 | **14.88** |
| dive.live_ball_down.airborne_ticks_per_10min | 48.66 | 75.66 | **62.16** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 51.66 | 95.32 | **73.49** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 15.66 | 9.33 | **12.50** |
| dive.live_ball_down_ticks | 67.33 | 104.7 | **86** |
| dive.live_ball_down_ticks_per_10min | 67.32 | 104.7 | **85.99** |
| dive.per_10min | 5.33 | 7.33 | **6.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 69.70 | 59.43 | **64.57** |
| excursion_mean_s | 0.16 | 0.31 | **0.24** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 4.33 | 3 | **3.67** |
| goals_conceded | 1.33 | 2.33 | **1.83** |
| goals_conceded_gk_gt3m_off_line | 1.33 | 1 | **1.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.03 | 1.29 | **1.66** |
| hands.hold_mean_s | 1.74 | 1.59 | **1.67** |
| hands.holds | 3 | 3 | **3** |
| line_dist_at_conceded_shot_mean_m | 2.81 | 2.81 | **2.81** |
| line_dist_max_m | 5.71 | 5.58 | **5.64** |
| line_dist_mean_m | 3.11 | 3.07 | **3.09** |
| parries | 1.33 | 1.33 | **1.33** |
| parry_central_rest_pct | 0 | 16.67 | **8.33** |
| pct_outside_6yd | 0.04 | 0.10 | **0.07** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 1 | 1.67 | **1.33** |
| rush_per_10min | 1.00 | 1.67 | **1.33** |
| saves | 4.33 | 5.67 | **5** |
| tips_over | 0 | 1.33 | **0.67** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.02 | 9.28 | **9.15** |
| attacking.anchor_dist_m.forward | 12.83 | 12.57 | **12.70** |
| attacking.anchor_dist_m.goalkeeper | 1.12 | 1.12 | **1.12** |
| attacking.anchor_dist_m.midfielder | 16.75 | 15.63 | **16.19** |
| attacking.anchor_dist_shape_m.defender | 5.34 | 5.65 | **5.50** |
| attacking.anchor_dist_shape_m.forward | 9.91 | 9.74 | **9.83** |
| attacking.anchor_dist_shape_m.midfielder | 11.46 | 10.63 | **11.04** |
| attacking.bbox_area_m2 | 325.0 | 337.2 | **331.1** |
| attacking.bbox_depth_m | 19.63 | 19.53 | **19.58** |
| attacking.bbox_width_m | 16.24 | 16.98 | **16.61** |
| attacking.length_m | 19.63 | 19.53 | **19.58** |
| attacking.nearest_mate_mean_m | 10.50 | 10.84 | **10.67** |
| attacking.nearest_mate_p10_m | 3.97 | 4.49 | **4.23** |
| attacking.pct_of_open_play | 52.02 | 47.98 | **50** |
| attacking.stretch_m | 9.41 | 9.57 | **9.49** |
| attacking.width_m | 16.24 | 16.98 | **16.61** |
| defending.anchor_dist_m.defender | 8.25 | 8.17 | **8.21** |
| defending.anchor_dist_m.forward | 14.93 | 14.87 | **14.90** |
| defending.anchor_dist_m.goalkeeper | 1.35 | 1.30 | **1.32** |
| defending.anchor_dist_m.midfielder | 14.67 | 14.69 | **14.68** |
| defending.anchor_dist_shape_m.defender | 8.04 | 7.51 | **7.77** |
| defending.anchor_dist_shape_m.forward | 9.64 | 9.37 | **9.51** |
| defending.anchor_dist_shape_m.midfielder | 9.70 | 9.29 | **9.50** |
| defending.bbox_area_m2 | 254.4 | 249.3 | **251.8** |
| defending.bbox_depth_m | 15.77 | 15.87 | **15.82** |
| defending.bbox_width_m | 15.36 | 15.56 | **15.46** |
| defending.length_m | 15.77 | 15.87 | **15.82** |
| defending.line_x_std_m | 4.59 | 4.71 | **4.65** |
| defending.line_x_variance_m2 | 31.77 | 32.53 | **32.15** |
| defending.nearest_mate_mean_m | 9.32 | 9.49 | **9.41** |
| defending.nearest_mate_p10_m | 3.69 | 4.66 | **4.18** |
| defending.pct_of_open_play | 47.98 | 52.02 | **50** |
| defending.pct_outfield_behind_ball | 63.54 | 64.34 | **63.94** |
| defending.stretch_m | 8.10 | 8.12 | **8.11** |
| defending.swarm2_pct | 1.89 | 0.02 | **0.95** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.36 | 15.56 | **15.46** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 32.66 | 44.66 | **38.66** |
| counterpress_pct | 56.81 | 36.60 | **46.71** |
| forward_recovery_speed_mps_0_5s | 5.93 | 5.90 | **5.92** |
| forward_sprint_share_0_5s | 49.79 | 49.72 | **49.75** |
| forward_sprint_share_0_5s_7mps | 39.23 | 37.23 | **38.23** |
| forwards_staying_high_mean | 0.95 | 0.85 | **0.90** |
| in_shape_at_turnover_pct | 39.20 | 43.52 | **41.36** |
| mid_recovery_speed_mps_0_5s | 6.36 | 6.05 | **6.21** |
| mid_sprint_share_0_5s | 57.96 | 52.32 | **55.14** |
| mid_sprint_share_0_5s_7mps | 47.01 | 40.59 | **43.80** |
| outfield_stamina_end_permille | 953.8 | 989.8 | **971.8** |
| pct_outfield_behind_ball_at_3s | 55.39 | 64.67 | **60.03** |
| pct_outfield_behind_ball_at_6s | 59.46 | 61.67 | **60.57** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 14.18 | 10.48 | **12.33** |
| time_to_shape_s | 1.02 | 0.88 | **0.95** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 31.89 | 23.21 | **27.55** |
| time_to_shape_static_s | 0.79 | 0.99 | **0.89** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.54 | 22.24 | **22.39** |
| cluster_pct | 4.28 | 2.81 | **3.55** |
| depth_m | 19.92 | 19.42 | **19.67** |
| forward_options_mean | 0.21 | 0.18 | **0.20** |
| nearest_option_dist_m | 12.52 | 12.79 | **12.65** |
| open_options_mean | 1.17 | 1.21 | **1.19** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 64.85 | 58.64 | **61.74** |
| passes_completed_tracked | 184.3 | 166 | **175.2** |
| release_pass_completed_pct | 61.66 | 67.22 | **64.44** |
| releases_per_10min | 30.99 | 39.33 | **35.16** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 5.33 | 4.67 | **5.00** |
| ticks_with_le1_option_pct | 60.20 | 58.78 | **59.49** |
| width_m | 16.15 | 17.00 | **16.57** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.91 | 12.75 | **12.83** |
| accel_gt10_pct | 48.79 | 47.51 | **48.15** |
| accel_mean_mps2 | 12.82 | 12.64 | **12.73** |
| class_time_pct.0 | 12.88 | 12.63 | **12.75** |
| class_time_pct.1 | 8.68 | 7.71 | **8.19** |
| class_time_pct.2 | 60.96 | 60.99 | **60.98** |
| class_time_pct.3 | 17.48 | 18.67 | **18.08** |
| dspeed_max_mps_per_tick | 7.27 | 6.31 | **6.79** |
| heading_change_p95_deg_per_tick_gt3mps | 4.68 | 4.55 | **4.62** |
| heading_change_pct.0_10 | 98.02 | 97.91 | **97.97** |
| heading_change_pct.10_45 | 1.97 | 2.08 | **2.02** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 15.09 | 14.78 | **14.94** |
| lateral_accel_mean_mps2 | 8.64 | 8.46 | **8.55** |
| reversals_per_player_min | 0.02 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 107.1 | 113.4 | **110.3** |
| side_flips_by_class.0_share_pct | 40.14 | 42.89 | **41.52** |
| side_flips_by_class.1_per_player_min | 33.43 | 27.32 | **30.37** |
| side_flips_by_class.1_share_pct | 8.47 | 6.31 | **7.39** |
| side_flips_by_class.2_per_player_min | 23.80 | 22.12 | **22.96** |
| side_flips_by_class.2_share_pct | 42.21 | 40.49 | **41.35** |
| side_flips_by_class.3_per_player_min | 17.99 | 18.50 | **18.24** |
| side_flips_by_class.3_share_pct | 9.17 | 10.31 | **9.74** |
| side_flips_cause.desired_per_player_min | 15.41 | 15.89 | **15.65** |
| side_flips_cause.filter_per_player_min | 15.56 | 14.33 | **14.94** |
| side_flips_cause.limiter_per_player_min | 1.15 | 1.15 | **1.15** |
| side_flips_cause.sampler_per_player_min | 2.23 | 1.97 | **2.10** |
| side_flips_per_player_min | 34.35 | 33.34 | **33.84** |
| side_flips_schmitt_per_player_min | 46.45 | 44.88 | **45.66** |
| side_flips_speed_ge3_per_player_min | 44.17 | 43.07 | **43.62** |
| side_flips_speed_lt3_per_player_min | 14.11 | 13.72 | **13.92** |
| speed_oscillation_pct | 5.23 | 5.23 | **5.23** |
| turn_rate_mean_deg_per_s | 111.4 | 110.2 | **110.8** |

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
| correction_vel_corrected_p50_mps | 0.38 | 0.41 | **0.39** |
| correction_vel_corrected_p99_mps | 12.37 | 13.00 | **12.68** |
| correction_vel_corrected_pct | 0.09 | 0.09 | **0.09** |
| correction_vel_max_mps | 13.03 | 13.74 | **13.38** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.05 | 0.06 | **0.06** |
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
| cruise_over72_pct | 33.99 | 30.77 | **32.38** |
| dual_chaser_pct_of_loose | 21.02 | 17.66 | **19.34** |
| dual_chaser_ticks_per_min | 404.9 | 340.5 | **372.7** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.08 | 0.11 | **0.09** |
| max_simultaneous_chasers | 4 | 3.67 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 6.67 | 1.33 | **4** |
| headers_clear | 1.67 | 0.33 | **1** |
| headers_pass | 2 | 0.33 | **1.17** |
| headers_shot | 3 | 0.67 | **1.83** |
| jumps_gk | 5 | 6.67 | **5.83** |
| jumps_outfield | 10.33 | 7.67 | **9** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.58 | 15.82 | 31-46 |
| width_m | 16.61 | 15.46 | 35-48 |
| stretch_m | 9.49 | 8.11 | 7-16 |
| nearest_mate_mean_m | 10.67 | 9.41 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.23 | 4.18 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs world_class (10 min x 3 seeds from 10)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 10 --minutes 10 --home-difficulty professional --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 10 | `1d771436b41fcb28` | |
| 11 | `16470aa3d4e95c7b` | |
| 12 | `d011bf4d60c29366` | |

Match meta (mean over seeds): goals_total = 3.33, open_play_minutes = 10.01, open_play_pct_of_ticks = 95.24, shots_total = 18.67, ticks_simulated = 37826

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0 | 0.67 | **0.33** |
| goals | 2 | 1.33 | **1.67** |
| offsides | 1 | 0.33 | **0.67** |
| passes_completed_pct | 86.72 | 85.31 | **86.01** |
| possession_pct | 52.57 | 47.43 | **50** |
| shots | 8 | 10.67 | **9.33** |
| shots_on_target | 3.67 | 4.33 | **4** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 8 | 10.67 | **9.33** |
| goals_per_shot | 0.25 | 0.13 | **0.19** |
| mean_distance_m | 10.96 | 10.02 | **10.49** |
| outside_box_pct | 50.07 | 45.36 | **47.71** |
| penalties | 0 | 0 | **0** |
| per_10min | 8.00 | 10.66 | **9.33** |
| sot_pct | 45.90 | 40.97 | **43.43** |
| xg | 1.64 | 2.51 | **2.08** |
| xg_per_10min | 1.64 | 2.51 | **2.08** |
| xg_per_shot | 0.21 | 0.24 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 183.2 | 222.5 | **202.9** |
| clearances_per_10min | 2.33 | 3.33 | **2.83** |
| completion.ground_pct | 90.01 | 91.94 | **90.97** |
| completion.lofted_pct | 53.33 | 42.50 | **47.92** |
| completion.switch_pct | 22.22 | 63.33 | **42.78** |
| completion.through_pct | 85.40 | 80.04 | **82.72** |
| completion_pct | 86.95 | 86.32 | **86.64** |
| forward_share_pct | 50.54 | 50.65 | **50.59** |
| ground_share_pct | 55.69 | 62.18 | **58.93** |
| intercepted_pct | 10.68 | 10.61 | **10.64** |
| lofted_share_pct | 3.34 | 3.11 | **3.23** |
| mean_length_m | 12.72 | 12.21 | **12.47** |
| restart_passes_per_10min | 13.66 | 8.33 | **10.99** |
| switch_share_pct | 1.47 | 1.71 | **1.59** |
| through_share_pct | 40.97 | 34.71 | **37.84** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 21.99 | 20.99 | **21.49** |
| interceptions_per_10min | 23.32 | 19.66 | **21.49** |
| tackle_attempts_per_10min | 24.99 | 45.31 | **35.15** |
| tackle_success_pct | 59.05 | 70.68 | **64.86** |
| tackles_won_per_10min | 14.99 | 32.32 | **23.66** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.35 | **0.34** |
| closing_down_median_s | 0.04 | 0.13 | **0.08** |
| closing_down_unpressed_pct | 47.77 | 39.83 | **43.80** |
| pressure_share_pct | 29.42 | 32.87 | **31.15** |
| receptions_per_10min | 246.9 | 214.6 | **230.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 5.83 | 5.56 | **5.69** |
| goals_within_10s_per_10min | 0.67 | 0.67 | **0.67** |
| high_turnovers_won_per_10min | 10.33 | 12.99 | **11.66** |
| shot_pct_of_high_turnovers | 19.17 | 26.19 | **22.68** |
| shots_within_10s_per_10min | 2.33 | 4.00 | **3.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 0 | **0.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0 | 0.67 | **0.33** |
| fouls.challenge_per_10min | 0 | 0.67 | **0.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0 | 0.67 | **0.33** |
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
| carrier_episodes_per_10min | 23.99 | 16.00 | **19.99** |
| controlled_player_episodes_per_10min | 78.30 | 74.30 | **76.30** |
| episodes_per_10min | 117.0 | 117.0 | **117.0** |
| initiated_per_10min | 48.65 | 68.30 | **58.48** |
| off_ball_episodes_per_10min | 76.97 | 76.97 | **76.97** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 33.33 | 30 | **31.67** |
| catches | 1.33 | 1.33 | **1.33** |
| claims_non_save | 1.33 | 1.67 | **1.50** |
| dive.count | 6 | 4.67 | **5.33** |
| dive.down_max_ticks | 41 | 34.67 | **37.83** |
| dive.down_mean_ticks | 21.68 | 15.63 | **18.66** |
| dive.duration_max_ticks | 57.33 | 54 | **55.67** |
| dive.duration_mean_ticks | 32.00 | 31.38 | **31.69** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 12.22 | 11.11 | **11.67** |
| dive.live_ball_down.airborne_ticks_per_10min | 64.62 | 54.65 | **59.64** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 73.95 | 66.65 | **70.30** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 24.31 | 4.33 | **14.32** |
| dive.live_ball_down_ticks | 98.33 | 71 | **84.67** |
| dive.live_ball_down_ticks_per_10min | 98.26 | 70.99 | **84.62** |
| dive.per_10min | 6.00 | 4.67 | **5.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 62.09 | 56.58 | **59.34** |
| excursion_mean_s | 0.11 | 0.24 | **0.18** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 2.67 | 3 | **2.83** |
| goals_conceded | 1.33 | 2 | **1.67** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 1 | **0.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.33 | 1.35 | **1.34** |
| hands.hold_mean_s | 1.09 | 1.60 | **1.35** |
| hands.holds | 2.33 | 1.67 | **2** |
| line_dist_at_conceded_shot_mean_m | 1.88 | 3.05 | **2.46** |
| line_dist_max_m | 5.36 | 5.91 | **5.64** |
| line_dist_mean_m | 3.07 | 3.13 | **3.10** |
| parries | 2.33 | 1.33 | **1.83** |
| parry_central_rest_pct | 8.33 | 0 | **4.17** |
| pct_outside_6yd | 0.02 | 0.10 | **0.06** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.67 | 2.33 | **1.50** |
| rush_per_10min | 0.67 | 2.33 | **1.50** |
| saves | 4 | 3.33 | **3.67** |
| tips_over | 0.33 | 0.67 | **0.50** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.47 | 8.78 | **9.13** |
| attacking.anchor_dist_m.forward | 12.49 | 12.65 | **12.57** |
| attacking.anchor_dist_m.goalkeeper | 1.12 | 1.12 | **1.12** |
| attacking.anchor_dist_m.midfielder | 16.17 | 15.76 | **15.96** |
| attacking.anchor_dist_shape_m.defender | 5.54 | 5.48 | **5.51** |
| attacking.anchor_dist_shape_m.forward | 9.79 | 9.43 | **9.61** |
| attacking.anchor_dist_shape_m.midfielder | 10.93 | 10.21 | **10.57** |
| attacking.bbox_area_m2 | 331.5 | 327.8 | **329.6** |
| attacking.bbox_depth_m | 19.26 | 19.48 | **19.37** |
| attacking.bbox_width_m | 16.78 | 16.64 | **16.71** |
| attacking.length_m | 19.26 | 19.48 | **19.37** |
| attacking.nearest_mate_mean_m | 10.65 | 10.50 | **10.57** |
| attacking.nearest_mate_p10_m | 4.25 | 3.83 | **4.04** |
| attacking.pct_of_open_play | 48.89 | 51.11 | **50** |
| attacking.stretch_m | 9.43 | 9.48 | **9.46** |
| attacking.width_m | 16.78 | 16.64 | **16.71** |
| defending.anchor_dist_m.defender | 8.54 | 7.98 | **8.26** |
| defending.anchor_dist_m.forward | 14.29 | 15.75 | **15.02** |
| defending.anchor_dist_m.goalkeeper | 1.29 | 1.34 | **1.32** |
| defending.anchor_dist_m.midfielder | 14.55 | 14.95 | **14.75** |
| defending.anchor_dist_shape_m.defender | 7.52 | 8.29 | **7.90** |
| defending.anchor_dist_shape_m.forward | 9.30 | 10.03 | **9.67** |
| defending.anchor_dist_shape_m.midfielder | 9.32 | 9.75 | **9.53** |
| defending.bbox_area_m2 | 257.1 | 252.0 | **254.5** |
| defending.bbox_depth_m | 15.51 | 15.45 | **15.48** |
| defending.bbox_width_m | 16.22 | 15.73 | **15.98** |
| defending.length_m | 15.51 | 15.45 | **15.48** |
| defending.line_x_std_m | 4.46 | 4.58 | **4.52** |
| defending.line_x_variance_m2 | 27.70 | 32.99 | **30.35** |
| defending.nearest_mate_mean_m | 9.68 | 9.27 | **9.48** |
| defending.nearest_mate_p10_m | 4.97 | 3.40 | **4.19** |
| defending.pct_of_open_play | 51.11 | 48.89 | **50** |
| defending.pct_outfield_behind_ball | 67.50 | 64.85 | **66.17** |
| defending.stretch_m | 8.17 | 8.11 | **8.14** |
| defending.swarm2_pct | 0.09 | 2.31 | **1.20** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.22 | 15.73 | **15.98** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 47.31 | 39.98 | **43.65** |
| counterpress_pct | 49.14 | 53.27 | **51.20** |
| forward_recovery_speed_mps_0_5s | 5.81 | 6.08 | **5.94** |
| forward_sprint_share_0_5s | 48.42 | 53.07 | **50.74** |
| forward_sprint_share_0_5s_7mps | 36.20 | 41.24 | **38.72** |
| forwards_staying_high_mean | 0.81 | 0.77 | **0.79** |
| in_shape_at_turnover_pct | 47.29 | 39.05 | **43.17** |
| mid_recovery_speed_mps_0_5s | 5.91 | 6.20 | **6.06** |
| mid_sprint_share_0_5s | 49.55 | 55.30 | **52.42** |
| mid_sprint_share_0_5s_7mps | 38.51 | 44.61 | **41.56** |
| outfield_stamina_end_permille | 987 | 965.9 | **976.5** |
| pct_outfield_behind_ball_at_3s | 67.36 | 62.14 | **64.75** |
| pct_outfield_behind_ball_at_6s | 66.60 | 67.14 | **66.87** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 16.68 | 15.71 | **16.19** |
| time_to_shape_s | 0.70 | 0.92 | **0.81** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 31.64 | 33.20 | **32.42** |
| time_to_shape_static_s | 0.70 | 0.77 | **0.73** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 24.62 | 22.10 | **23.36** |
| cluster_pct | 4.15 | 3.88 | **4.02** |
| depth_m | 19.32 | 19.67 | **19.50** |
| forward_options_mean | 0.20 | 0.23 | **0.21** |
| nearest_option_dist_m | 12.86 | 12.36 | **12.61** |
| open_options_mean | 1.28 | 1.33 | **1.31** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 58.63 | 64.16 | **61.40** |
| passes_completed_tracked | 157 | 190.7 | **173.8** |
| release_pass_completed_pct | 70.02 | 55.98 | **63.00** |
| releases_per_10min | 40.32 | 35.31 | **37.81** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 5.00 | 7.00 | **6.00** |
| ticks_with_le1_option_pct | 54.93 | 53.04 | **53.99** |
| width_m | 16.66 | 16.70 | **16.68** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.80 | 13.12 | **12.96** |
| accel_gt10_pct | 48.02 | 49.07 | **48.55** |
| accel_mean_mps2 | 12.66 | 13.03 | **12.84** |
| class_time_pct.0 | 12.58 | 12.48 | **12.53** |
| class_time_pct.1 | 7.71 | 9.31 | **8.51** |
| class_time_pct.2 | 60.34 | 60.11 | **60.22** |
| class_time_pct.3 | 19.37 | 18.11 | **18.74** |
| dspeed_max_mps_per_tick | 6.16 | 6.92 | **6.54** |
| heading_change_p95_deg_per_tick_gt3mps | 4.54 | 4.66 | **4.60** |
| heading_change_pct.0_10 | 97.89 | 97.81 | **97.85** |
| heading_change_pct.10_45 | 2.10 | 2.18 | **2.14** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 14.59 | 15.42 | **15.00** |
| lateral_accel_mean_mps2 | 8.46 | 8.79 | **8.63** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 105.1 | 117.2 | **111.2** |
| side_flips_by_class.0_share_pct | 40.42 | 40.97 | **40.69** |
| side_flips_by_class.1_per_player_min | 34.82 | 32.71 | **33.77** |
| side_flips_by_class.1_share_pct | 8.17 | 8.52 | **8.35** |
| side_flips_by_class.2_per_player_min | 22.01 | 24.01 | **23.01** |
| side_flips_by_class.2_share_pct | 40.67 | 40.38 | **40.52** |
| side_flips_by_class.3_per_player_min | 18.20 | 20.00 | **19.10** |
| side_flips_by_class.3_share_pct | 10.74 | 10.13 | **10.44** |
| side_flips_cause.desired_per_player_min | 14.75 | 16.45 | **15.60** |
| side_flips_cause.filter_per_player_min | 15.00 | 15.61 | **15.30** |
| side_flips_cause.limiter_per_player_min | 0.98 | 1.38 | **1.18** |
| side_flips_cause.sampler_per_player_min | 1.98 | 2.29 | **2.13** |
| side_flips_per_player_min | 32.71 | 35.73 | **34.22** |
| side_flips_schmitt_per_player_min | 45.67 | 46.72 | **46.19** |
| side_flips_speed_ge3_per_player_min | 42.06 | 46.09 | **44.08** |
| side_flips_speed_lt3_per_player_min | 14.12 | 14.32 | **14.22** |
| speed_oscillation_pct | 5.15 | 5.25 | **5.20** |
| turn_rate_mean_deg_per_s | 111.4 | 113.9 | **112.7** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.08 | 0.08 | **0.08** |
| any.depth_mean_m | 0.03 | 0.03 | **0.03** |
| any.events_per_min | 0.13 | 0.13 | **0.13** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.03 | 0.03 | **0.03** |
| any.ticks_per_min | 0.10 | 0.10 | **0.10** |
| correction_vel_corrected_p50_mps | 0.45 | 0.42 | **0.44** |
| correction_vel_corrected_p99_mps | 12.67 | 12.20 | **12.43** |
| correction_vel_corrected_pct | 0.10 | 0.09 | **0.10** |
| correction_vel_max_mps | 13.22 | 13.24 | **13.23** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.06 | 0.06 | **0.06** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.07 | 0.07 | **0.07** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.03 | 0.03 | **0.03** |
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
| depth.carrier_episode_mean_ticks | 1 | 1 | **1** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.67 | 7.67 | **7.67** |
| depth.mean_cm | 4.17 | 4.17 | **4.17** |
| depth.onset_closing_speed_mean_mps | 6.32 | 6.32 | **6.32** |
| depth.onset_closing_speed_shallow_mean_mps | 6.32 | 6.32 | **6.32** |
| depth.restart_onset_episodes_per_10min | 0.33 | 0.33 | **0.33** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 30.35 | 31.73 | **31.04** |
| dual_chaser_pct_of_loose | 17.91 | 20.72 | **19.31** |
| dual_chaser_ticks_per_min | 338.8 | 390.1 | **364.4** |
| engagers3_pct_of_carrier_ticks | 0.04 | 0.18 | **0.11** |
| engagers3_ticks_per_min | 0.30 | 1.66 | **0.98** |
| mark_steal_per_defender_min | 0.15 | 0.07 | **0.11** |
| max_simultaneous_chasers | 3.67 | 4 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 3 | 3 | **3** |
| headers_clear | 1.33 | 0.33 | **0.83** |
| headers_pass | 1 | 1.33 | **1.17** |
| headers_shot | 0.67 | 1.33 | **1** |
| jumps_gk | 6.33 | 4.67 | **5.50** |
| jumps_outfield | 8.67 | 9 | **8.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.37 | 15.48 | 31-46 |
| width_m | 16.71 | 15.98 | 35-48 |
| stretch_m | 9.46 | 8.14 | 7-16 |
| nearest_mate_mean_m | 10.57 | 9.48 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.04 | 4.19 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 legendary vs world_class (10 min x 3 seeds from 10)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 10 --minutes 10 --home-difficulty legendary --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 10 | `056bbebabb000fe6` | |
| 11 | `ef3f8dd21c3412ac` | |
| 12 | `d96c3ab8eed85e78` | |

Match meta (mean over seeds): goals_total = 4.33, open_play_minutes = 10.01, open_play_pct_of_ticks = 94.01, shots_total = 17, ticks_simulated = 38315.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 4 | 3 | **3.50** |
| goals | 2 | 2.33 | **2.17** |
| offsides | 1 | 0.33 | **0.67** |
| passes_completed_pct | 87.27 | 86.91 | **87.09** |
| possession_pct | 50.34 | 49.66 | **50** |
| shots | 8 | 9 | **8.50** |
| shots_on_target | 4.33 | 6.33 | **5.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 8 | 9 | **8.50** |
| goals_per_shot | 0.26 | 0.27 | **0.27** |
| mean_distance_m | 10.38 | 9.78 | **10.08** |
| outside_box_pct | 28.61 | 25.37 | **26.99** |
| penalties | 0.67 | 1 | **0.83** |
| per_10min | 8.00 | 9.00 | **8.50** |
| sot_pct | 55 | 71.39 | **63.19** |
| xg | 2.03 | 2.75 | **2.39** |
| xg_per_10min | 2.03 | 2.75 | **2.39** |
| xg_per_shot | 0.26 | 0.31 | **0.28** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 221.9 | 204.2 | **213.1** |
| clearances_per_10min | 2.67 | 2.66 | **2.67** |
| completion.ground_pct | 92.20 | 89.85 | **91.02** |
| completion.lofted_pct | 59.26 | 60.85 | **60.05** |
| completion.switch_pct | 75 | 80 | **77.50** |
| completion.through_pct | 82.80 | 85.05 | **83.93** |
| completion_pct | 87.36 | 86.82 | **87.09** |
| forward_share_pct | 49.99 | 52.21 | **51.10** |
| ground_share_pct | 58.06 | 56.12 | **57.09** |
| intercepted_pct | 9.80 | 8.76 | **9.28** |
| lofted_share_pct | 3.34 | 3.60 | **3.47** |
| mean_length_m | 12.16 | 12.89 | **12.52** |
| restart_passes_per_10min | 13.66 | 11.33 | **12.49** |
| switch_share_pct | 1.08 | 1.46 | **1.27** |
| through_share_pct | 38.59 | 40.28 | **39.44** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 17.99 | 17.99 | **17.99** |
| interceptions_per_10min | 17.99 | 21.66 | **19.82** |
| tackle_attempts_per_10min | 47.31 | 42.65 | **44.98** |
| tackle_success_pct | 66.46 | 66.97 | **66.72** |
| tackles_won_per_10min | 31.65 | 28.65 | **30.15** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.28 | 0.27 | **0.28** |
| closing_down_median_s | 0.04 | 0.03 | **0.04** |
| closing_down_unpressed_pct | 46.18 | 47.74 | **46.96** |
| pressure_share_pct | 34.64 | 34.29 | **34.47** |
| receptions_per_10min | 234.6 | 251.9 | **243.2** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 1.85 | 3.51 | **2.68** |
| goals_within_10s_per_10min | 0.33 | 0.67 | **0.50** |
| high_turnovers_won_per_10min | 13.33 | 14.66 | **13.99** |
| shot_pct_of_high_turnovers | 11.82 | 13.17 | **12.50** |
| shots_within_10s_per_10min | 1.67 | 2.33 | **2.00** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 2 | 3.33 | **2.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 4 | 3 | **3.50** |
| fouls.challenge_per_10min | 3.66 | 2.66 | **3.16** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0 | **0.17** |
| fouls.impeding_per_10min | 0 | 0.33 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 4.00 | 3.00 | **3.50** |
| fouls_per_yellow | 2.50 | 2.50 | **2.50** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.67 | 1 | **0.83** |
| penalties_conceded | 1 | 0.67 | **0.83** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 1 | 1 | **1** |
| yellow_cards_per_10min | 1.00 | 1.00 | **1.00** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 28.32 | 28.65 | **28.49** |
| controlled_player_episodes_per_10min | 96.62 | 105.0 | **100.8** |
| episodes_per_10min | 145.3 | 145.3 | **145.3** |
| initiated_per_10min | 77.30 | 67.97 | **72.63** |
| off_ball_episodes_per_10min | 88.29 | 88.29 | **88.29** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 34.76 | 52.22 | **43.49** |
| catches | 1.33 | 1.67 | **1.50** |
| claims_non_save | 0 | 0.67 | **0.33** |
| dive.count | 5.33 | 4.67 | **5** |
| dive.down_max_ticks | 38 | 40 | **39** |
| dive.down_mean_ticks | 27.23 | 20.77 | **24** |
| dive.duration_max_ticks | 60.67 | 56.33 | **58.50** |
| dive.duration_mean_ticks | 42.83 | 35.58 | **39.21** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 6.67 | 0 | **3.33** |
| dive.live_ball_down.airborne_ticks_per_10min | 80.63 | 51.32 | **65.98** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 88.63 | 53.32 | **70.98** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 11.66 | 6 | **8.83** |
| dive.live_ball_down_ticks | 100.3 | 59.33 | **79.83** |
| dive.live_ball_down_ticks_per_10min | 100.3 | 59.32 | **79.81** |
| dive.per_10min | 5.33 | 4.67 | **5.00** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 80.80 | 69.30 | **75.05** |
| excursion_mean_s | 0.09 | 0.43 | **0.26** |
| excursions_gt1s_per_10min | 0 | 0.33 | **0.17** |
| gathers | 1.33 | 2.33 | **1.83** |
| goals_conceded | 2.33 | 2 | **2.17** |
| goals_conceded_gk_gt3m_off_line | 1 | 1.67 | **1.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.85 | 1.82 | **1.83** |
| hands.hold_mean_s | 1.83 | 1.50 | **1.66** |
| hands.holds | 1.33 | 2 | **1.67** |
| line_dist_at_conceded_shot_mean_m | 2.09 | 4.01 | **3.05** |
| line_dist_max_m | 5.45 | 6.83 | **6.14** |
| line_dist_mean_m | 3.10 | 3.10 | **3.10** |
| parries | 3 | 1.67 | **2.33** |
| parry_central_rest_pct | 6.67 | 0 | **3.33** |
| pct_outside_6yd | 0.03 | 0.14 | **0.09** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 0.67 | 2 | **1.33** |
| rush_per_10min | 0.67 | 2.00 | **1.33** |
| saves | 4.67 | 3.33 | **4** |
| tips_over | 0.33 | 0 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.32 | 8.78 | **9.05** |
| attacking.anchor_dist_m.forward | 12.24 | 12.81 | **12.53** |
| attacking.anchor_dist_m.goalkeeper | 1.10 | 1.14 | **1.12** |
| attacking.anchor_dist_m.midfielder | 17.01 | 16.03 | **16.52** |
| attacking.anchor_dist_shape_m.defender | 5.94 | 5.45 | **5.69** |
| attacking.anchor_dist_shape_m.forward | 10.19 | 9.94 | **10.06** |
| attacking.anchor_dist_shape_m.midfielder | 12.14 | 10.82 | **11.48** |
| attacking.bbox_area_m2 | 308.9 | 324.6 | **316.7** |
| attacking.bbox_depth_m | 18.83 | 18.89 | **18.86** |
| attacking.bbox_width_m | 15.80 | 16.90 | **16.35** |
| attacking.length_m | 18.83 | 18.89 | **18.86** |
| attacking.nearest_mate_mean_m | 10.15 | 10.48 | **10.31** |
| attacking.nearest_mate_p10_m | 3.71 | 3.90 | **3.80** |
| attacking.pct_of_open_play | 50.23 | 49.77 | **50** |
| attacking.stretch_m | 9.09 | 9.36 | **9.23** |
| attacking.width_m | 15.80 | 16.90 | **16.35** |
| defending.anchor_dist_m.defender | 7.98 | 8.33 | **8.15** |
| defending.anchor_dist_m.forward | 14.41 | 15.15 | **14.78** |
| defending.anchor_dist_m.goalkeeper | 1.31 | 1.41 | **1.36** |
| defending.anchor_dist_m.midfielder | 15.79 | 14.87 | **15.33** |
| defending.anchor_dist_shape_m.defender | 7.76 | 8.39 | **8.08** |
| defending.anchor_dist_shape_m.forward | 9.68 | 10.01 | **9.85** |
| defending.anchor_dist_shape_m.midfielder | 11.10 | 10.38 | **10.74** |
| defending.bbox_area_m2 | 248.8 | 241.6 | **245.2** |
| defending.bbox_depth_m | 15.57 | 15.07 | **15.32** |
| defending.bbox_width_m | 15.10 | 15.53 | **15.32** |
| defending.length_m | 15.57 | 15.07 | **15.32** |
| defending.line_x_std_m | 4.65 | 4.54 | **4.60** |
| defending.line_x_variance_m2 | 32.78 | 30.97 | **31.87** |
| defending.nearest_mate_mean_m | 9.09 | 9.10 | **9.10** |
| defending.nearest_mate_p10_m | 3.12 | 3.60 | **3.36** |
| defending.pct_of_open_play | 49.77 | 50.23 | **50** |
| defending.pct_outfield_behind_ball | 63.88 | 63.19 | **63.53** |
| defending.stretch_m | 7.99 | 7.94 | **7.97** |
| defending.swarm2_pct | 3.55 | 1.90 | **2.73** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.10 | 15.53 | **15.32** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 46.65 | 43.32 | **44.98** |
| counterpress_pct | 56.46 | 59.79 | **58.13** |
| forward_recovery_speed_mps_0_5s | 6.11 | 5.86 | **5.98** |
| forward_sprint_share_0_5s | 53.82 | 46.90 | **50.36** |
| forward_sprint_share_0_5s_7mps | 43.00 | 36.49 | **39.75** |
| forwards_staying_high_mean | 0.83 | 0.89 | **0.86** |
| in_shape_at_turnover_pct | 45.00 | 48.20 | **46.60** |
| mid_recovery_speed_mps_0_5s | 6.17 | 6.07 | **6.12** |
| mid_sprint_share_0_5s | 54.88 | 52.52 | **53.70** |
| mid_sprint_share_0_5s_7mps | 44.62 | 41.80 | **43.21** |
| outfield_stamina_end_permille | 937.2 | 971.3 | **954.3** |
| pct_outfield_behind_ball_at_3s | 60.97 | 58.29 | **59.63** |
| pct_outfield_behind_ball_at_6s | 61.73 | 54.19 | **57.96** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 20.63 | 16.60 | **18.62** |
| time_to_shape_s | 0.76 | 0.84 | **0.80** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 30.61 | 28.40 | **29.51** |
| time_to_shape_static_s | 0.75 | 0.90 | **0.83** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.03 | 21.63 | **21.83** |
| cluster_pct | 6.43 | 4.00 | **5.22** |
| depth_m | 19.18 | 19.13 | **19.15** |
| forward_options_mean | 0.21 | 0.22 | **0.22** |
| nearest_option_dist_m | 12.30 | 12.41 | **12.35** |
| open_options_mean | 1.16 | 1.16 | **1.16** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 64.85 | 61.05 | **62.95** |
| passes_completed_tracked | 191.7 | 173.7 | **182.7** |
| release_pass_completed_pct | 60.59 | 68.34 | **64.46** |
| releases_per_10min | 37.31 | 37.65 | **37.48** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 6.00 | 6.66 | **6.33** |
| ticks_with_le1_option_pct | 60.88 | 61.93 | **61.40** |
| width_m | 15.60 | 16.80 | **16.20** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.40 | 13.61 | **13.50** |
| accel_gt10_pct | 50.62 | 51.16 | **50.89** |
| accel_mean_mps2 | 13.25 | 13.47 | **13.36** |
| class_time_pct.0 | 12.80 | 12.74 | **12.77** |
| class_time_pct.1 | 9.81 | 8.93 | **9.37** |
| class_time_pct.2 | 60.32 | 60.29 | **60.31** |
| class_time_pct.3 | 17.07 | 18.04 | **17.56** |
| dspeed_max_mps_per_tick | 6.10 | 6.65 | **6.38** |
| heading_change_p95_deg_per_tick_gt3mps | 4.67 | 4.63 | **4.65** |
| heading_change_pct.0_10 | 97.91 | 97.79 | **97.85** |
| heading_change_pct.10_45 | 2.07 | 2.20 | **2.14** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 17.04 | 15.84 | **16.44** |
| lateral_accel_mean_mps2 | 8.97 | 8.91 | **8.94** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 119.1 | 116.9 | **118.0** |
| side_flips_by_class.0_share_pct | 40.69 | 41.61 | **41.15** |
| side_flips_by_class.1_per_player_min | 33.92 | 34.80 | **34.36** |
| side_flips_by_class.1_share_pct | 8.88 | 8.66 | **8.77** |
| side_flips_by_class.2_per_player_min | 25.04 | 24.06 | **24.55** |
| side_flips_by_class.2_share_pct | 40.34 | 40.54 | **40.44** |
| side_flips_by_class.3_per_player_min | 22.15 | 18.25 | **20.20** |
| side_flips_by_class.3_share_pct | 10.09 | 9.18 | **9.64** |
| side_flips_cause.desired_per_player_min | 17.20 | 16.15 | **16.68** |
| side_flips_cause.filter_per_player_min | 15.78 | 15.44 | **15.61** |
| side_flips_cause.limiter_per_player_min | 1.67 | 1.71 | **1.69** |
| side_flips_cause.sampler_per_player_min | 2.81 | 2.47 | **2.64** |
| side_flips_per_player_min | 37.46 | 35.78 | **36.62** |
| side_flips_schmitt_per_player_min | 47.67 | 48.34 | **48.00** |
| side_flips_speed_ge3_per_player_min | 47.29 | 45.25 | **46.27** |
| side_flips_speed_lt3_per_player_min | 16.72 | 15.78 | **16.25** |
| speed_oscillation_pct | 5.31 | 5.33 | **5.32** |
| turn_rate_mean_deg_per_s | 114.7 | 115.0 | **114.9** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.15 | 0.15 | **0.15** |
| any.depth_mean_m | 0.15 | 0.15 | **0.15** |
| any.events_per_min | 0.17 | 0.17 | **0.17** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.17 | 0.17 | **0.17** |
| any.ticks_per_min | 0.17 | 0.17 | **0.17** |
| correction_vel_corrected_p50_mps | 0.37 | 0.34 | **0.35** |
| correction_vel_corrected_p99_mps | 12.63 | 12.47 | **12.55** |
| correction_vel_corrected_pct | 0.14 | 0.13 | **0.13** |
| correction_vel_max_mps | 13.99 | 13.14 | **13.56** |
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
| teammate.depth_max_m | 0.15 | 0.07 | **0.11** |
| teammate.depth_mean_m | 0.15 | 0.07 | **0.11** |
| teammate.events_per_min | 0.13 | 0.03 | **0.08** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.13 | 0.03 | **0.08** |
| teammate.ticks_per_min | 0.13 | 0.03 | **0.08** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 14.67 | 14.67 | **14.67** |
| depth.mean_cm | 22.00 | 22.00 | **22.00** |
| depth.restart_onset_episodes_per_10min | 1.66 | 1.66 | **1.66** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1.66 | 1.66 | **1.66** |
| depth.ticks_gt5cm_per_10min | 1.66 | 1.66 | **1.66** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 33.39 | 33.09 | **33.24** |
| dual_chaser_pct_of_loose | 20.71 | 19.97 | **20.34** |
| dual_chaser_ticks_per_min | 413.6 | 398.8 | **406.2** |
| engagers3_pct_of_carrier_ticks | 0.11 | 0.07 | **0.09** |
| engagers3_ticks_per_min | 0.80 | 0.53 | **0.67** |
| mark_steal_per_defender_min | 0.16 | 0.11 | **0.14** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 3.67 | 5 | **4.33** |
| headers_clear | 0.67 | 1.33 | **1** |
| headers_pass | 1.33 | 0.67 | **1** |
| headers_shot | 1.67 | 3 | **2.33** |
| jumps_gk | 4.67 | 4.67 | **4.67** |
| jumps_outfield | 8.33 | 10 | **9.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 18.86 | 15.32 | 31-46 |
| width_m | 16.35 | 15.32 | 35-48 |
| stretch_m | 9.23 | 7.97 | 7-16 |
| nearest_mate_mean_m | 10.31 | 9.10 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.80 | 3.36 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 world_class vs legendary (10 min x 3 seeds from 10)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 10 --minutes 10 --home-difficulty world_class --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 10 | `b91b5b7661d970e6` | |
| 11 | `5f125ee628f0ccbc` | |
| 12 | `fe007200253f5820` | |

Match meta (mean over seeds): goals_total = 4, open_play_minutes = 10, open_play_pct_of_ticks = 94.71, shots_total = 18.67, ticks_simulated = 38015.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 1 | **0.83** |
| goals | 2.67 | 1.33 | **2** |
| offsides | 0.33 | 1.67 | **1** |
| passes_completed_pct | 88.71 | 88.57 | **88.64** |
| possession_pct | 51.45 | 48.55 | **50** |
| shots | 9.33 | 9.33 | **9.33** |
| shots_on_target | 5 | 4 | **4.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 9.33 | 9.33 | **9.33** |
| goals_per_shot | 0.30 | 0.17 | **0.23** |
| mean_distance_m | 9.23 | 10.14 | **9.68** |
| outside_box_pct | 28.77 | 28.97 | **28.87** |
| penalties | 0 | 0 | **0** |
| per_10min | 9.33 | 9.33 | **9.33** |
| sot_pct | 54.27 | 41.93 | **48.10** |
| xg | 2.44 | 2.01 | **2.23** |
| xg_per_10min | 2.44 | 2.01 | **2.23** |
| xg_per_shot | 0.26 | 0.21 | **0.24** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 200.3 | 227.7 | **214** |
| clearances_per_10min | 3 | 1.67 | **2.33** |
| completion.ground_pct | 92.89 | 91.15 | **92.02** |
| completion.lofted_pct | 24.44 | 57.54 | **40.99** |
| completion.switch_pct | 29.17 | 42.06 | **35.62** |
| completion.through_pct | 85.73 | 86.33 | **86.03** |
| completion_pct | 88.05 | 88.13 | **88.09** |
| forward_share_pct | 50.91 | 50.16 | **50.54** |
| ground_share_pct | 61.11 | 58.22 | **59.66** |
| intercepted_pct | 8.75 | 8.67 | **8.71** |
| lofted_share_pct | 3.42 | 3.86 | **3.64** |
| mean_length_m | 12.33 | 12.28 | **12.30** |
| restart_passes_per_10min | 10.67 | 11.33 | **11** |
| switch_share_pct | 1.12 | 1.79 | **1.45** |
| through_share_pct | 35.47 | 37.92 | **36.70** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 17 | 13.67 | **15.33** |
| interceptions_per_10min | 19.67 | 17.67 | **18.67** |
| tackle_attempts_per_10min | 37 | 47 | **42** |
| tackle_success_pct | 62.24 | 65.59 | **63.92** |
| tackles_won_per_10min | 23 | 30.67 | **26.83** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.33 | **0.33** |
| closing_down_median_s | 0.05 | 0.06 | **0.05** |
| closing_down_unpressed_pct | 51.28 | 44.08 | **47.68** |
| pressure_share_pct | 30.91 | 34.57 | **32.74** |
| receptions_per_10min | 251.7 | 228 | **239.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 6.06 | 5.66 | **5.86** |
| goals_within_10s_per_10min | 0.67 | 0.67 | **0.67** |
| high_turnovers_won_per_10min | 7.33 | 12.33 | **9.83** |
| shot_pct_of_high_turnovers | 14.65 | 18.68 | **16.66** |
| shots_within_10s_per_10min | 1.33 | 2.33 | **1.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 0.33 | **0.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 1 | **0.83** |
| fouls.challenge_per_10min | 0.67 | 0.67 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.33 | **0.17** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 1 | **0.83** |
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
| carrier_episodes_per_10min | 28 | 23 | **25.50** |
| controlled_player_episodes_per_10min | 94.67 | 89.67 | **92.17** |
| episodes_per_10min | 141 | 141 | **141** |
| initiated_per_10min | 59.33 | 81.67 | **70.50** |
| off_ball_episodes_per_10min | 90 | 90 | **90** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 50 | 51.67 | **50.83** |
| catches | 2.67 | 2.33 | **2.50** |
| claims_non_save | 1.33 | 1 | **1.17** |
| dive.count | 7.33 | 5 | **6.17** |
| dive.down_max_ticks | 54.33 | 44.33 | **49.33** |
| dive.down_mean_ticks | 28.88 | 28.90 | **28.89** |
| dive.duration_max_ticks | 85 | 64.33 | **74.67** |
| dive.duration_mean_ticks | 46.19 | 44.29 | **45.24** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0.67 | **0.50** |
| dive.in_goal_scored_pct | 0 | 19.44 | **9.72** |
| dive.live_ball_down.airborne_ticks_per_10min | 85.33 | 51.33 | **68.33** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 104.3 | 55 | **79.67** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 15.33 | 8.33 | **11.83** |
| dive.live_ball_down_ticks | 119.7 | 63.33 | **91.50** |
| dive.live_ball_down_ticks_per_10min | 119.7 | 63.33 | **91.50** |
| dive.per_10min | 7.33 | 5 | **6.17** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 82.97 | 92.60 | **87.78** |
| excursion_mean_s | 0.26 | 0.18 | **0.22** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 4 | 3.33 | **3.67** |
| goals_conceded | 1.33 | 2.67 | **2** |
| goals_conceded_gk_gt3m_off_line | 1 | 2 | **1.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.12 | 1.47 | **1.80** |
| hands.hold_mean_s | 1.53 | 1.43 | **1.48** |
| hands.holds | 3 | 2.67 | **2.83** |
| line_dist_at_conceded_shot_mean_m | 2.64 | 3.75 | **3.19** |
| line_dist_max_m | 5.72 | 5.64 | **5.68** |
| line_dist_mean_m | 3.09 | 3.13 | **3.11** |
| parries | 2.33 | 1.33 | **1.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.07 | 0.04 | **0.06** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.67 | 1.33 | **1** |
| rush_per_10min | 0.67 | 1.33 | **1** |
| saves | 5.67 | 3.67 | **4.67** |
| tips_over | 0.67 | 0 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.29 | 8.74 | **8.51** |
| attacking.anchor_dist_m.forward | 12.59 | 12.50 | **12.54** |
| attacking.anchor_dist_m.goalkeeper | 1.12 | 1.11 | **1.11** |
| attacking.anchor_dist_m.midfielder | 16.99 | 15.28 | **16.14** |
| attacking.anchor_dist_shape_m.defender | 5.27 | 5.50 | **5.38** |
| attacking.anchor_dist_shape_m.forward | 9.61 | 10.30 | **9.96** |
| attacking.anchor_dist_shape_m.midfielder | 12.55 | 9.96 | **11.26** |
| attacking.bbox_area_m2 | 311.8 | 326.6 | **319.2** |
| attacking.bbox_depth_m | 19.40 | 18.73 | **19.06** |
| attacking.bbox_width_m | 15.77 | 17.02 | **16.40** |
| attacking.length_m | 19.40 | 18.73 | **19.06** |
| attacking.nearest_mate_mean_m | 10.31 | 10.49 | **10.40** |
| attacking.nearest_mate_p10_m | 3.92 | 4.04 | **3.98** |
| attacking.pct_of_open_play | 48.49 | 51.51 | **50** |
| attacking.stretch_m | 9.22 | 9.37 | **9.30** |
| attacking.width_m | 15.77 | 17.02 | **16.40** |
| defending.anchor_dist_m.defender | 7.80 | 8.08 | **7.94** |
| defending.anchor_dist_m.forward | 14.86 | 14.36 | **14.61** |
| defending.anchor_dist_m.goalkeeper | 1.34 | 1.28 | **1.31** |
| defending.anchor_dist_m.midfielder | 15.25 | 13.47 | **14.36** |
| defending.anchor_dist_shape_m.defender | 7.82 | 7.69 | **7.76** |
| defending.anchor_dist_shape_m.forward | 9.54 | 9.70 | **9.62** |
| defending.anchor_dist_shape_m.midfielder | 10.73 | 8.67 | **9.70** |
| defending.bbox_area_m2 | 253.5 | 245.3 | **249.4** |
| defending.bbox_depth_m | 15.48 | 15.41 | **15.44** |
| defending.bbox_width_m | 15.69 | 15.15 | **15.42** |
| defending.length_m | 15.48 | 15.41 | **15.44** |
| defending.line_x_std_m | 4.41 | 4.70 | **4.55** |
| defending.line_x_variance_m2 | 28.65 | 32.29 | **30.47** |
| defending.nearest_mate_mean_m | 9.39 | 9.07 | **9.23** |
| defending.nearest_mate_p10_m | 4.01 | 2.81 | **3.41** |
| defending.pct_of_open_play | 51.51 | 48.49 | **50** |
| defending.pct_outfield_behind_ball | 63.66 | 65.67 | **64.66** |
| defending.stretch_m | 8.07 | 7.99 | **8.03** |
| defending.swarm2_pct | 1.98 | 4.13 | **3.05** |
| defending.swarm3_pct | 0.01 | 0 | **0.01** |
| defending.width_m | 15.69 | 15.15 | **15.42** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 39.67 | 41.33 | **40.50** |
| counterpress_pct | 49.58 | 49.86 | **49.72** |
| forward_recovery_speed_mps_0_5s | 6.14 | 6.19 | **6.17** |
| forward_sprint_share_0_5s | 52.69 | 54.60 | **53.64** |
| forward_sprint_share_0_5s_7mps | 41.74 | 43.43 | **42.59** |
| forwards_staying_high_mean | 0.87 | 0.86 | **0.86** |
| in_shape_at_turnover_pct | 31.54 | 48.13 | **39.83** |
| mid_recovery_speed_mps_0_5s | 6.15 | 6.22 | **6.18** |
| mid_sprint_share_0_5s | 54.60 | 55.52 | **55.06** |
| mid_sprint_share_0_5s_7mps | 43.31 | 44.29 | **43.80** |
| outfield_stamina_end_permille | 973.5 | 967.5 | **970.5** |
| pct_outfield_behind_ball_at_3s | 61.26 | 65.72 | **63.49** |
| pct_outfield_behind_ball_at_6s | 64.58 | 57.34 | **60.96** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 13.11 | 16.28 | **14.70** |
| time_to_shape_s | 0.94 | 0.56 | **0.75** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 22.86 | 21.69 | **22.27** |
| time_to_shape_static_s | 1.10 | 0.62 | **0.86** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.34 | 21.31 | **21.82** |
| cluster_pct | 4.57 | 3.67 | **4.12** |
| depth_m | 19.54 | 18.96 | **19.25** |
| forward_options_mean | 0.24 | 0.18 | **0.21** |
| nearest_option_dist_m | 12.72 | 12.62 | **12.67** |
| open_options_mean | 1.13 | 1.24 | **1.19** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 62.05 | 67.29 | **64.67** |
| passes_completed_tracked | 173.3 | 197 | **185.2** |
| release_pass_completed_pct | 69.83 | 67.63 | **68.73** |
| releases_per_10min | 32.33 | 35 | **33.67** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 5.67 | 3.67 | **4.67** |
| ticks_with_le1_option_pct | 61.83 | 57.81 | **59.82** |
| width_m | 15.63 | 16.91 | **16.27** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.35 | 13.40 | **13.37** |
| accel_gt10_pct | 50.45 | 50.23 | **50.34** |
| accel_mean_mps2 | 13.23 | 13.28 | **13.25** |
| class_time_pct.0 | 12.80 | 12.76 | **12.78** |
| class_time_pct.1 | 8.86 | 10.00 | **9.43** |
| class_time_pct.2 | 60.14 | 59.75 | **59.95** |
| class_time_pct.3 | 18.20 | 17.49 | **17.85** |
| dspeed_max_mps_per_tick | 6.08 | 6.22 | **6.15** |
| heading_change_p95_deg_per_tick_gt3mps | 4.61 | 4.75 | **4.68** |
| heading_change_pct.0_10 | 97.83 | 97.80 | **97.82** |
| heading_change_pct.10_45 | 2.16 | 2.19 | **2.17** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 15.64 | 16.22 | **15.93** |
| lateral_accel_mean_mps2 | 8.85 | 9.14 | **9.00** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 115.3 | 118.2 | **116.8** |
| side_flips_by_class.0_share_pct | 41.34 | 40.60 | **40.97** |
| side_flips_by_class.1_per_player_min | 33.76 | 37.02 | **35.39** |
| side_flips_by_class.1_share_pct | 8.44 | 9.98 | **9.21** |
| side_flips_by_class.2_per_player_min | 23.68 | 24.51 | **24.10** |
| side_flips_by_class.2_share_pct | 39.94 | 39.47 | **39.70** |
| side_flips_by_class.3_per_player_min | 20.10 | 21.08 | **20.59** |
| side_flips_by_class.3_share_pct | 10.29 | 9.95 | **10.12** |
| side_flips_cause.desired_per_player_min | 16.04 | 16.46 | **16.25** |
| side_flips_cause.filter_per_player_min | 16.00 | 16.00 | **16.00** |
| side_flips_cause.limiter_per_player_min | 1.40 | 1.91 | **1.66** |
| side_flips_cause.sampler_per_player_min | 2.22 | 2.76 | **2.49** |
| side_flips_per_player_min | 35.66 | 37.13 | **36.39** |
| side_flips_schmitt_per_player_min | 47.46 | 48.80 | **48.13** |
| side_flips_speed_ge3_per_player_min | 45.19 | 48.16 | **46.68** |
| side_flips_speed_lt3_per_player_min | 15.45 | 14.08 | **14.76** |
| speed_oscillation_pct | 5.34 | 5.34 | **5.34** |
| turn_rate_mean_deg_per_s | 114.8 | 117.1 | **115.9** |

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
| correction_vel_corrected_p50_mps | 0.39 | 0.38 | **0.38** |
| correction_vel_corrected_p99_mps | 13.13 | 12.34 | **12.74** |
| correction_vel_corrected_pct | 0.14 | 0.14 | **0.14** |
| correction_vel_max_mps | 13.86 | 13.31 | **13.58** |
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
| cruise_over72_pct | 32.90 | 31.98 | **32.44** |
| dual_chaser_pct_of_loose | 19.72 | 20.89 | **20.31** |
| dual_chaser_ticks_per_min | 388.5 | 411.7 | **400.1** |
| engagers3_pct_of_carrier_ticks | 0.16 | 0.18 | **0.17** |
| engagers3_ticks_per_min | 1.17 | 1.47 | **1.32** |
| mark_steal_per_defender_min | 0.10 | 0.04 | **0.07** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4.33 | 6 | **5.17** |
| headers_clear | 1.33 | 1 | **1.17** |
| headers_pass | 1.67 | 2.33 | **2** |
| headers_shot | 1.33 | 2.67 | **2** |
| jumps_gk | 7.67 | 3.33 | **5.50** |
| jumps_outfield | 9.33 | 10.67 | **10** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.06 | 15.44 | 31-46 |
| width_m | 16.40 | 15.42 | 35-48 |
| stretch_m | 9.30 | 8.03 | 7-16 |
| nearest_mate_mean_m | 10.40 | 9.23 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.98 | 3.41 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 legendary vs amateur (10 min x 3 seeds from 10)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 10 --minutes 10 --home-difficulty legendary --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 10 | `8f36f9c2702a56fb` | |
| 11 | `13731f9a08dda722` | |
| 12 | `9a5f11302bf3833a` | |

Match meta (mean over seeds): goals_total = 6.67, open_play_minutes = 10.00, open_play_pct_of_ticks = 92.64, shots_total = 24, ticks_simulated = 38888

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 1 | **1** |
| goals | 5.33 | 1.33 | **3.33** |
| offsides | 0.67 | 0 | **0.33** |
| passes_completed_pct | 87.33 | 86.90 | **87.12** |
| possession_pct | 52.40 | 47.60 | **50** |
| shots | 18.67 | 5.33 | **12** |
| shots_on_target | 9.33 | 3 | **6.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 18.67 | 5.33 | **12** |
| goals_per_shot | 0.29 | 0.28 | **0.28** |
| mean_distance_m | 10.48 | 12.11 | **11.29** |
| outside_box_pct | 40.09 | 57.94 | **49.01** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 18.66 | 5.33 | **12.00** |
| sot_pct | 49.69 | 57.94 | **53.81** |
| xg | 3.92 | 1.13 | **2.52** |
| xg_per_10min | 3.92 | 1.13 | **2.52** |
| xg_per_shot | 0.21 | 0.21 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 229.6 | 128.6 | **179.1** |
| clearances_per_10min | 4.33 | 1.67 | **3.00** |
| completion.ground_pct | 93.94 | 85.78 | **89.86** |
| completion.lofted_pct | 71.11 | 63.33 | **67.22** |
| completion.switch_pct | 83.33 | 66.67 | **75** |
| completion.through_pct | 78.64 | 79.37 | **79.01** |
| completion_pct | 87.38 | 83.62 | **85.50** |
| forward_share_pct | 49.17 | 54.04 | **51.60** |
| ground_share_pct | 59.24 | 72.19 | **65.71** |
| intercepted_pct | 10.01 | 14.60 | **12.31** |
| lofted_share_pct | 3.33 | 3.45 | **3.39** |
| mean_length_m | 12.36 | 12.13 | **12.24** |
| restart_passes_per_10min | 9.00 | 15.33 | **12.16** |
| switch_share_pct | 0.72 | 1.32 | **1.02** |
| through_share_pct | 37.43 | 24.37 | **30.90** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 15.99 | 22.66 | **19.33** |
| interceptions_per_10min | 18.66 | 22.99 | **20.83** |
| tackle_attempts_per_10min | 37.32 | 8.00 | **22.66** |
| tackle_success_pct | 71.33 | 88.89 | **80.11** |
| tackles_won_per_10min | 26.66 | 7.00 | **16.83** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.45 | 0.28 | **0.37** |
| closing_down_median_s | 0.17 | 0 | **0.09** |
| closing_down_unpressed_pct | 41.13 | 55.83 | **48.48** |
| pressure_share_pct | 29.45 | 30.19 | **29.82** |
| receptions_per_10min | 154.3 | 252.9 | **203.6** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 21.66 | 0 | **10.83** |
| goals_within_10s_per_10min | 2.33 | 0 | **1.17** |
| high_turnovers_won_per_10min | 11.33 | 8.33 | **9.83** |
| shot_pct_of_high_turnovers | 55.83 | 7.41 | **31.62** |
| shots_within_10s_per_10min | 6.66 | 0.67 | **3.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 1 | **0.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 1 | **1** |
| fouls.challenge_per_10min | 1 | 0.67 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0.33 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1 | 1.00 | **1.00** |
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
| carrier_episodes_per_10min | 14.99 | 16.99 | **15.99** |
| controlled_player_episodes_per_10min | 69.31 | 72.31 | **70.81** |
| episodes_per_10min | 108.0 | 108.0 | **108.0** |
| initiated_per_10min | 57.65 | 50.31 | **53.98** |
| off_ball_episodes_per_10min | 75.97 | 75.97 | **75.97** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 33.33 | 35 | **34.17** |
| catches | 0.33 | 2.67 | **1.50** |
| claims_non_save | 0.67 | 0.67 | **0.67** |
| dive.count | 3 | 9.67 | **6.33** |
| dive.down_max_ticks | 30 | 47.33 | **38.67** |
| dive.down_mean_ticks | 24.58 | 18.56 | **21.57** |
| dive.duration_max_ticks | 42 | 69.33 | **55.67** |
| dive.duration_mean_ticks | 35.31 | 31.68 | **33.50** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 0 | 15.06 | **7.53** |
| dive.live_ball_down.airborne_ticks_per_10min | 38.33 | 116.9 | **77.64** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 43.66 | 131.9 | **87.80** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0.67 | **0.33** |
| dive.live_ball_down.scramble_ticks_per_10min | 4.67 | 19.99 | **12.33** |
| dive.live_ball_down_ticks | 48.33 | 152.7 | **100.5** |
| dive.live_ball_down_ticks_per_10min | 48.33 | 152.6 | **100.5** |
| dive.per_10min | 3.00 | 9.66 | **6.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 68.16 | 62.76 | **65.46** |
| excursion_mean_s | 0.21 | 0 | **0.10** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 1 | 3.33 | **2.17** |
| goals_conceded | 1.33 | 5.33 | **3.33** |
| goals_conceded_gk_gt3m_off_line | 1 | 3.67 | **2.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.70 | 1.63 | **1.17** |
| hands.hold_mean_s | 2.10 | 1.34 | **1.72** |
| hands.holds | 0.33 | 3 | **1.67** |
| line_dist_at_conceded_shot_mean_m | 2.03 | 3.16 | **2.60** |
| line_dist_max_m | 5.69 | 5.22 | **5.45** |
| line_dist_mean_m | 3.11 | 3.07 | **3.09** |
| parries | 2 | 3.33 | **2.67** |
| parry_central_rest_pct | 0 | 11.11 | **5.56** |
| pct_outside_6yd | 0.04 | 0 | **0.02** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 1 | 0 | **0.50** |
| rush_per_10min | 1.00 | 0 | **0.50** |
| saves | 2.33 | 6.33 | **4.33** |
| tips_over | 0 | 0.33 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.87 | 9.44 | **9.15** |
| attacking.anchor_dist_m.forward | 11.96 | 13.25 | **12.61** |
| attacking.anchor_dist_m.goalkeeper | 1.12 | 1.15 | **1.13** |
| attacking.anchor_dist_m.midfielder | 13.87 | 17.54 | **15.71** |
| attacking.anchor_dist_shape_m.defender | 5.27 | 6.05 | **5.66** |
| attacking.anchor_dist_shape_m.forward | 9.06 | 9.87 | **9.47** |
| attacking.anchor_dist_shape_m.midfielder | 7.81 | 12.56 | **10.19** |
| attacking.bbox_area_m2 | 352.4 | 322.1 | **337.3** |
| attacking.bbox_depth_m | 20.03 | 18.94 | **19.48** |
| attacking.bbox_width_m | 17.27 | 16.74 | **17.00** |
| attacking.length_m | 20.03 | 18.94 | **19.48** |
| attacking.nearest_mate_mean_m | 10.96 | 10.47 | **10.71** |
| attacking.nearest_mate_p10_m | 4.08 | 4.15 | **4.11** |
| attacking.pct_of_open_play | 53.55 | 46.45 | **50** |
| attacking.stretch_m | 9.77 | 9.35 | **9.56** |
| attacking.width_m | 17.27 | 16.74 | **17.00** |
| defending.anchor_dist_m.defender | 8.02 | 8.37 | **8.20** |
| defending.anchor_dist_m.forward | 14.23 | 14.47 | **14.35** |
| defending.anchor_dist_m.goalkeeper | 1.33 | 1.33 | **1.33** |
| defending.anchor_dist_m.midfielder | 12.53 | 15.61 | **14.07** |
| defending.anchor_dist_shape_m.defender | 7.56 | 7.87 | **7.72** |
| defending.anchor_dist_shape_m.forward | 9.17 | 8.77 | **8.97** |
| defending.anchor_dist_shape_m.midfielder | 6.73 | 10.64 | **8.68** |
| defending.bbox_area_m2 | 325.1 | 245.4 | **285.2** |
| defending.bbox_depth_m | 17.32 | 15.12 | **16.22** |
| defending.bbox_width_m | 17.44 | 16.09 | **16.77** |
| defending.length_m | 17.32 | 15.12 | **16.22** |
| defending.line_x_std_m | 5.48 | 3.99 | **4.73** |
| defending.line_x_variance_m2 | 43.52 | 23.03 | **33.27** |
| defending.nearest_mate_mean_m | 10.41 | 9.60 | **10.00** |
| defending.nearest_mate_p10_m | 3.65 | 5.13 | **4.39** |
| defending.pct_of_open_play | 46.45 | 53.55 | **50** |
| defending.pct_outfield_behind_ball | 61.60 | 66.71 | **64.15** |
| defending.stretch_m | 9.02 | 8.03 | **8.52** |
| defending.swarm2_pct | 3.23 | 0.17 | **1.70** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 17.44 | 16.09 | **16.77** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 28.66 | 40.98 | **34.82** |
| counterpress_pct | 57.14 | 36.64 | **46.89** |
| forward_recovery_speed_mps_0_5s | 6.56 | 5.48 | **6.02** |
| forward_sprint_share_0_5s | 61.21 | 41.47 | **51.34** |
| forward_sprint_share_0_5s_7mps | 50.33 | 30.90 | **40.61** |
| forwards_staying_high_mean | 0.80 | 0.86 | **0.83** |
| in_shape_at_turnover_pct | 56.88 | 43.66 | **50.27** |
| mid_recovery_speed_mps_0_5s | 6.56 | 5.72 | **6.14** |
| mid_sprint_share_0_5s | 61.96 | 47.09 | **54.53** |
| mid_sprint_share_0_5s_7mps | 52.32 | 35.77 | **44.05** |
| outfield_stamina_end_permille | 929.9 | 980.4 | **955.2** |
| pct_outfield_behind_ball_at_3s | 50.12 | 67.79 | **58.96** |
| pct_outfield_behind_ball_at_6s | 61.57 | 67.34 | **64.45** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 23.25 | 10.55 | **16.90** |
| time_to_shape_s | 1.33 | 0.70 | **1.02** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 37.22 | 21.87 | **29.55** |
| time_to_shape_static_s | 1.13 | 0.86 | **0.99** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 23.39 | 20.68 | **22.04** |
| cluster_pct | 3.16 | 3.57 | **3.36** |
| depth_m | 19.94 | 19.47 | **19.70** |
| forward_options_mean | 0.24 | 0.19 | **0.21** |
| nearest_option_dist_m | 12.54 | 12.92 | **12.73** |
| open_options_mean | 1.33 | 1.21 | **1.27** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 68.28 | 63.85 | **66.07** |
| passes_completed_tracked | 198.7 | 104.7 | **151.7** |
| release_pass_completed_pct | 56.94 | 65.49 | **61.21** |
| releases_per_10min | 37.99 | 10.00 | **23.99** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 6.66 | 5.66 | **6.16** |
| ticks_with_le1_option_pct | 52.26 | 60.16 | **56.21** |
| width_m | 17.17 | 16.80 | **16.99** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.47 | 12.36 | **12.42** |
| accel_gt10_pct | 47.03 | 45.83 | **46.43** |
| accel_mean_mps2 | 12.43 | 12.23 | **12.33** |
| class_time_pct.0 | 12.72 | 11.73 | **12.23** |
| class_time_pct.1 | 8.90 | 8.61 | **8.75** |
| class_time_pct.2 | 61.32 | 59.36 | **60.34** |
| class_time_pct.3 | 17.06 | 20.29 | **18.67** |
| dspeed_max_mps_per_tick | 6.68 | 6.04 | **6.36** |
| heading_change_p95_deg_per_tick_gt3mps | 4.55 | 4.47 | **4.51** |
| heading_change_pct.0_10 | 98.00 | 97.97 | **97.99** |
| heading_change_pct.10_45 | 1.98 | 2.02 | **2.00** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 13.99 | 10.93 | **12.46** |
| lateral_accel_mean_mps2 | 8.47 | 7.94 | **8.21** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 116.9 | 79.79 | **98.35** |
| side_flips_by_class.0_share_pct | 45.07 | 35.25 | **40.16** |
| side_flips_by_class.1_per_player_min | 26.69 | 29.83 | **28.26** |
| side_flips_by_class.1_share_pct | 7.16 | 9.68 | **8.42** |
| side_flips_by_class.2_per_player_min | 20.53 | 19.19 | **19.86** |
| side_flips_by_class.2_share_pct | 38.19 | 42.95 | **40.57** |
| side_flips_by_class.3_per_player_min | 18.58 | 15.86 | **17.22** |
| side_flips_by_class.3_share_pct | 9.58 | 12.12 | **10.85** |
| side_flips_cause.desired_per_player_min | 16.03 | 10.26 | **13.15** |
| side_flips_cause.filter_per_player_min | 13.70 | 13.37 | **13.53** |
| side_flips_cause.limiter_per_player_min | 1.29 | 1.28 | **1.29** |
| side_flips_cause.sampler_per_player_min | 1.98 | 1.63 | **1.81** |
| side_flips_per_player_min | 33.00 | 26.55 | **29.78** |
| side_flips_schmitt_per_player_min | 43.40 | 41.47 | **42.43** |
| side_flips_speed_ge3_per_player_min | 43.53 | 33.56 | **38.55** |
| side_flips_speed_lt3_per_player_min | 11.61 | 12.68 | **12.15** |
| speed_oscillation_pct | 5.01 | 5.06 | **5.03** |
| turn_rate_mean_deg_per_s | 108.3 | 106.3 | **107.3** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.22 | 0.22 | **0.22** |
| any.depth_mean_m | 0.13 | 0.13 | **0.13** |
| any.events_per_min | 0.13 | 0.13 | **0.13** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.17 | 0.17 | **0.17** |
| any.ticks_per_min | 0.27 | 0.27 | **0.27** |
| correction_vel_corrected_p50_mps | 0.37 | 0.38 | **0.38** |
| correction_vel_corrected_p99_mps | 11.81 | 12.85 | **12.33** |
| correction_vel_corrected_pct | 0.09 | 0.10 | **0.09** |
| correction_vel_max_mps | 12.41 | 13.58 | **13.00** |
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
| opponent.ticks_per_min | 0.10 | 0.10 | **0.10** |
| teammate.depth_max_m | 0.07 | 0.15 | **0.11** |
| teammate.depth_mean_m | 0.07 | 0.09 | **0.08** |
| teammate.events_per_min | 0.03 | 0.07 | **0.05** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.03 | 0.13 | **0.08** |
| teammate.ticks_per_min | 0.03 | 0.13 | **0.08** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 3 | 3 | **3** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 22.00 | 22.00 | **22.00** |
| depth.mean_cm | 13.26 | 13.26 | **13.26** |
| depth.onset_closing_speed_mean_mps | 5.98 | 5.98 | **5.98** |
| depth.onset_closing_speed_shallow_mean_mps | 5.98 | 5.98 | **5.98** |
| depth.restart_onset_episodes_per_10min | 1.00 | 1.00 | **1.00** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1.00 | 1.00 | **1.00** |
| depth.ticks_gt5cm_per_10min | 1.33 | 1.33 | **1.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 34.16 | 29.21 | **31.68** |
| dual_chaser_pct_of_loose | 18.48 | 15.78 | **17.13** |
| dual_chaser_ticks_per_min | 366.5 | 313.1 | **339.8** |
| engagers3_pct_of_carrier_ticks | 0.16 | 0 | **0.08** |
| engagers3_ticks_per_min | 1.20 | 0 | **0.60** |
| mark_steal_per_defender_min | 0.12 | 0.11 | **0.11** |
| max_simultaneous_chasers | 4 | 3.67 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 7 | 3 | **5** |
| headers_clear | 0.67 | 0.33 | **0.50** |
| headers_pass | 3.33 | 2.33 | **2.83** |
| headers_shot | 3 | 0.33 | **1.67** |
| jumps_gk | 2.67 | 9 | **5.83** |
| jumps_outfield | 10.33 | 7.33 | **8.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.48 | 16.22 | 31-46 |
| width_m | 17.00 | 16.77 | 35-48 |
| stretch_m | 9.56 | 8.52 | 7-16 |
| nearest_mate_mean_m | 10.71 | 10.00 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.11 | 4.39 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 amateur vs legendary (10 min x 3 seeds from 10)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 10 --minutes 10 --home-difficulty amateur --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 10 | `6a97c4b84995957f` | |
| 11 | `68dcbb16e98b2133` | |
| 12 | `29e695d2eb7aadba` | |

Match meta (mean over seeds): goals_total = 4.67, open_play_minutes = 10, open_play_pct_of_ticks = 93.90, shots_total = 23, ticks_simulated = 38349.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 1.67 | **1.33** |
| goals | 0.67 | 4 | **2.33** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 86.25 | 85.39 | **85.82** |
| possession_pct | 46.92 | 53.08 | **50** |
| shots | 6.33 | 16.67 | **11.50** |
| shots_on_target | 2.67 | 8.33 | **5.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 6.33 | 16.67 | **11.50** |
| goals_per_shot | 0.13 | 0.24 | **0.18** |
| mean_distance_m | 12.21 | 10.20 | **11.21** |
| outside_box_pct | 64.29 | 42.96 | **53.62** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 6.33 | 16.67 | **11.50** |
| sot_pct | 44.05 | 51.60 | **47.83** |
| xg | 1.40 | 3.88 | **2.64** |
| xg_per_10min | 1.40 | 3.88 | **2.64** |
| xg_per_shot | 0.22 | 0.23 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 130.7 | 237.7 | **184.2** |
| clearances_per_10min | 0.67 | 2 | **1.33** |
| completion.ground_pct | 82.14 | 90.17 | **86.16** |
| completion.lofted_pct | 25 | 57.58 | **41.29** |
| completion.switch_pct | 66.67 | 56.67 | **61.67** |
| completion.through_pct | 85.25 | 82.88 | **84.06** |
| completion_pct | 81.38 | 86.80 | **84.09** |
| forward_share_pct | 58.64 | 46.19 | **52.42** |
| ground_share_pct | 75.10 | 66.73 | **70.91** |
| intercepted_pct | 16.81 | 8.86 | **12.84** |
| lofted_share_pct | 2.53 | 3.80 | **3.17** |
| mean_length_m | 11.93 | 12.36 | **12.14** |
| restart_passes_per_10min | 17 | 8.33 | **12.67** |
| switch_share_pct | 1.07 | 1.69 | **1.38** |
| through_share_pct | 22.37 | 29.47 | **25.92** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 21 | 17.67 | **19.33** |
| interceptions_per_10min | 21 | 22 | **21.50** |
| tackle_attempts_per_10min | 9.67 | 41.67 | **25.67** |
| tackle_success_pct | 95.83 | 71.01 | **83.42** |
| tackles_won_per_10min | 9.33 | 29.33 | **19.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.25 | 0.36 | **0.30** |
| closing_down_median_s | 0.01 | 0.16 | **0.08** |
| closing_down_unpressed_pct | 56.02 | 35.24 | **45.63** |
| pressure_share_pct | 29.80 | 38.77 | **34.29** |
| receptions_per_10min | 258.7 | 156.3 | **207.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 8.33 | **4.17** |
| goals_within_10s_per_10min | 0 | 1.33 | **0.67** |
| high_turnovers_won_per_10min | 8.33 | 14.33 | **11.33** |
| shot_pct_of_high_turnovers | 16.43 | 25.95 | **21.19** |
| shots_within_10s_per_10min | 1.33 | 4 | **2.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.33 | 0.67 | **1** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 1.67 | **1.33** |
| fouls.challenge_per_10min | 0.67 | 1 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0.67 | **0.50** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1 | 1.67 | **1.33** |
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
| carrier_episodes_per_10min | 23.33 | 19 | **21.17** |
| controlled_player_episodes_per_10min | 83.67 | 77 | **80.33** |
| episodes_per_10min | 121.7 | 121.7 | **121.7** |
| initiated_per_10min | 48 | 73.67 | **60.83** |
| off_ball_episodes_per_10min | 79.33 | 79.33 | **79.33** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 58.33 | 16.67 | **37.50** |
| catches | 3 | 0.33 | **1.67** |
| claims_non_save | 0.67 | 1 | **0.83** |
| dive.count | 8.33 | 1.67 | **5** |
| dive.down_max_ticks | 46 | 22.33 | **34.17** |
| dive.down_mean_ticks | 25.43 | 16.50 | **20.97** |
| dive.duration_max_ticks | 69 | 30.33 | **49.67** |
| dive.duration_mean_ticks | 41.82 | 25 | **33.41** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 0 | 0 | **0** |
| dive.live_ball_down.airborne_ticks_per_10min | 76.67 | 24 | **50.33** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 91.67 | 25 | **58.33** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 13 | 9.33 | **11.17** |
| dive.live_ball_down_ticks | 104.7 | 34.33 | **69.50** |
| dive.live_ball_down_ticks_per_10min | 104.7 | 34.33 | **69.50** |
| dive.per_10min | 8.33 | 1.67 | **5** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 80.75 | 47.33 | **64.04** |
| excursion_mean_s | 0.10 | 0.19 | **0.15** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 3.67 | 1.33 | **2.50** |
| goals_conceded | 4 | 0.67 | **2.33** |
| goals_conceded_gk_gt3m_off_line | 2.67 | 0 | **1.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.90 | 0.40 | **1.15** |
| hands.hold_mean_s | 1.70 | 0.60 | **1.15** |
| hands.holds | 3 | 0.67 | **1.83** |
| line_dist_at_conceded_shot_mean_m | 2.99 | 1.24 | **2.12** |
| line_dist_max_m | 5.54 | 5.72 | **5.63** |
| line_dist_mean_m | 3.04 | 3.12 | **3.08** |
| parries | 2 | 1.67 | **1.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.02 | 0.03 | **0.02** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.67 | 0.33 | **0.50** |
| rush_per_10min | 0.67 | 0.33 | **0.50** |
| saves | 6 | 2 | **4** |
| tips_over | 1 | 0 | **0.50** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.04 | 9.77 | **9.41** |
| attacking.anchor_dist_m.forward | 13.33 | 12.38 | **12.85** |
| attacking.anchor_dist_m.goalkeeper | 1.15 | 1.10 | **1.13** |
| attacking.anchor_dist_m.midfielder | 14.80 | 16.70 | **15.75** |
| attacking.anchor_dist_shape_m.defender | 5.91 | 5.55 | **5.73** |
| attacking.anchor_dist_shape_m.forward | 9.70 | 9.64 | **9.67** |
| attacking.anchor_dist_shape_m.midfielder | 9.75 | 10.57 | **10.16** |
| attacking.bbox_area_m2 | 314.3 | 359.2 | **336.8** |
| attacking.bbox_depth_m | 18.98 | 19.92 | **19.45** |
| attacking.bbox_width_m | 16.32 | 17.84 | **17.08** |
| attacking.length_m | 18.98 | 19.92 | **19.45** |
| attacking.nearest_mate_mean_m | 10.39 | 11.02 | **10.70** |
| attacking.nearest_mate_p10_m | 4.30 | 3.82 | **4.06** |
| attacking.pct_of_open_play | 45.21 | 54.79 | **50** |
| attacking.stretch_m | 9.27 | 9.88 | **9.58** |
| attacking.width_m | 16.32 | 17.84 | **17.08** |
| defending.anchor_dist_m.defender | 8.41 | 8.82 | **8.61** |
| defending.anchor_dist_m.forward | 15.93 | 14.11 | **15.02** |
| defending.anchor_dist_m.goalkeeper | 1.36 | 1.32 | **1.34** |
| defending.anchor_dist_m.midfielder | 13.94 | 14.38 | **14.16** |
| defending.anchor_dist_shape_m.defender | 8.18 | 7.76 | **7.97** |
| defending.anchor_dist_shape_m.forward | 9.44 | 9.54 | **9.49** |
| defending.anchor_dist_shape_m.midfielder | 8.02 | 9.46 | **8.74** |
| defending.bbox_area_m2 | 240.6 | 305.8 | **273.2** |
| defending.bbox_depth_m | 14.45 | 17.07 | **15.76** |
| defending.bbox_width_m | 16.30 | 16.79 | **16.55** |
| defending.length_m | 14.45 | 17.07 | **15.76** |
| defending.line_x_std_m | 3.99 | 5.23 | **4.61** |
| defending.line_x_variance_m2 | 23.47 | 40.70 | **32.09** |
| defending.nearest_mate_mean_m | 9.41 | 10.09 | **9.75** |
| defending.nearest_mate_p10_m | 4.68 | 3.32 | **4.00** |
| defending.pct_of_open_play | 54.79 | 45.21 | **50** |
| defending.pct_outfield_behind_ball | 66.19 | 63.46 | **64.82** |
| defending.stretch_m | 7.92 | 8.81 | **8.36** |
| defending.swarm2_pct | 0.34 | 5.28 | **2.81** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.30 | 16.79 | **16.55** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 43.67 | 29.33 | **36.50** |
| counterpress_pct | 35.13 | 55.66 | **45.39** |
| forward_recovery_speed_mps_0_5s | 5.46 | 6.42 | **5.94** |
| forward_sprint_share_0_5s | 42.72 | 59.84 | **51.28** |
| forward_sprint_share_0_5s_7mps | 30.96 | 48.88 | **39.92** |
| forwards_staying_high_mean | 0.82 | 0.79 | **0.81** |
| in_shape_at_turnover_pct | 35.48 | 41.54 | **38.51** |
| mid_recovery_speed_mps_0_5s | 5.69 | 6.33 | **6.01** |
| mid_sprint_share_0_5s | 45.49 | 56.87 | **51.18** |
| mid_sprint_share_0_5s_7mps | 33.85 | 47.03 | **40.44** |
| outfield_stamina_end_permille | 991.2 | 936.9 | **964.0** |
| pct_outfield_behind_ball_at_3s | 70.16 | 56.35 | **63.25** |
| pct_outfield_behind_ball_at_6s | 67.05 | 63.77 | **65.41** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 9.73 | 24.85 | **17.29** |
| time_to_shape_s | 0.86 | 1.11 | **0.98** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 22.67 | 36.67 | **29.67** |
| time_to_shape_static_s | 0.85 | 1.24 | **1.04** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.32 | 23.92 | **22.12** |
| cluster_pct | 3.43 | 4.03 | **3.73** |
| depth_m | 19.44 | 19.83 | **19.63** |
| forward_options_mean | 0.20 | 0.23 | **0.21** |
| nearest_option_dist_m | 12.39 | 12.82 | **12.61** |
| open_options_mean | 1.10 | 1.34 | **1.22** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 63.16 | 72.09 | **67.63** |
| passes_completed_tracked | 103.7 | 204.3 | **154** |
| release_pass_completed_pct | 81.11 | 68.07 | **74.59** |
| releases_per_10min | 10.67 | 37.33 | **24** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 4.33 | 7.33 | **5.83** |
| ticks_with_le1_option_pct | 63.89 | 52.04 | **57.97** |
| width_m | 16.27 | 18.01 | **17.14** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.56 | 12.77 | **12.67** |
| accel_gt10_pct | 47.22 | 47.70 | **47.46** |
| accel_mean_mps2 | 12.46 | 12.71 | **12.59** |
| class_time_pct.0 | 11.43 | 12.99 | **12.21** |
| class_time_pct.1 | 9.11 | 8.51 | **8.81** |
| class_time_pct.2 | 59.10 | 60.61 | **59.86** |
| class_time_pct.3 | 20.35 | 17.89 | **19.12** |
| dspeed_max_mps_per_tick | 6.41 | 6.73 | **6.57** |
| heading_change_p95_deg_per_tick_gt3mps | 4.53 | 4.63 | **4.58** |
| heading_change_pct.0_10 | 97.96 | 97.95 | **97.95** |
| heading_change_pct.10_45 | 2.03 | 2.04 | **2.04** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 11.67 | 14.52 | **13.10** |
| lateral_accel_mean_mps2 | 8.08 | 8.59 | **8.34** |
| reversals_per_player_min | 0.01 | 0.02 | **0.01** |
| side_flips_by_class.0_per_player_min | 84.48 | 115.0 | **99.74** |
| side_flips_by_class.0_share_pct | 34.75 | 44.10 | **39.42** |
| side_flips_by_class.1_per_player_min | 29.70 | 29.82 | **29.76** |
| side_flips_by_class.1_share_pct | 9.73 | 7.46 | **8.60** |
| side_flips_by_class.2_per_player_min | 20.48 | 21.77 | **21.13** |
| side_flips_by_class.2_share_pct | 43.58 | 38.92 | **41.25** |
| side_flips_by_class.3_per_player_min | 16.29 | 18.01 | **17.15** |
| side_flips_by_class.3_share_pct | 11.94 | 9.51 | **10.73** |
| side_flips_cause.desired_per_player_min | 11.07 | 15.76 | **13.42** |
| side_flips_cause.filter_per_player_min | 13.95 | 14.27 | **14.11** |
| side_flips_cause.limiter_per_player_min | 1.09 | 1.70 | **1.39** |
| side_flips_cause.sampler_per_player_min | 1.66 | 2.13 | **1.90** |
| side_flips_per_player_min | 27.77 | 33.87 | **30.82** |
| side_flips_schmitt_per_player_min | 43.49 | 43.72 | **43.61** |
| side_flips_speed_ge3_per_player_min | 35.36 | 44.81 | **40.08** |
| side_flips_speed_lt3_per_player_min | 12.80 | 12.28 | **12.54** |
| speed_oscillation_pct | 5.19 | 5.09 | **5.14** |
| turn_rate_mean_deg_per_s | 109.1 | 109.1 | **109.1** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.06 | 0.06 | **0.06** |
| any.events_per_min | 0.07 | 0.07 | **0.07** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.10 | 0.10 | **0.10** |
| any.ticks_per_min | 0.10 | 0.10 | **0.10** |
| correction_vel_corrected_p50_mps | 0.37 | 0.36 | **0.36** |
| correction_vel_corrected_p99_mps | 12.74 | 12.60 | **12.67** |
| correction_vel_corrected_pct | 0.09 | 0.10 | **0.10** |
| correction_vel_max_mps | 14.34 | 12.93 | **13.64** |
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
| teammate.depth_mean_m | 0 | 0.06 | **0.03** |
| teammate.events_per_min | 0 | 0.07 | **0.03** |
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
| depth.max_cm | 7.33 | 7.33 | **7.33** |
| depth.mean_cm | 16.75 | 16.75 | **16.75** |
| depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.67 | 0.67 | **0.67** |
| depth.ticks_gt5cm_per_10min | 1 | 1 | **1** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 28.68 | 33.17 | **30.93** |
| dual_chaser_pct_of_loose | 15.95 | 17.65 | **16.80** |
| dual_chaser_ticks_per_min | 313.7 | 347.6 | **330.7** |
| engagers3_pct_of_carrier_ticks | 0.05 | 0.16 | **0.11** |
| engagers3_ticks_per_min | 0.50 | 1.20 | **0.85** |
| mark_steal_per_defender_min | 0.22 | 0.08 | **0.15** |
| max_simultaneous_chasers | 3.67 | 4 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 3.33 | 4.33 | **3.83** |
| headers_clear | 1.33 | 0.33 | **0.83** |
| headers_pass | 2 | 1.33 | **1.67** |
| headers_shot | 0 | 2.67 | **1.33** |
| jumps_gk | 8.67 | 1.33 | **5** |
| jumps_outfield | 8.33 | 7.67 | **8** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.45 | 15.76 | 31-46 |
| width_m | 17.08 | 16.55 | 35-48 |
| stretch_m | 9.58 | 8.36 | 7-16 |
| nearest_mate_mean_m | 10.70 | 9.75 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.06 | 4.00 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 11v11 semi_pro vs amateur (10 min x 3 seeds from 10)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 10 --minutes 10 --home-difficulty semi_pro --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 10 | `2c381956fd216e49` | |
| 11 | `f99a1526d4db0773` | |
| 12 | `e66af3b4b4f46c02` | |

Match meta (mean over seeds): goals_total = 1.33, open_play_minutes = 10.01, open_play_pct_of_ticks = 97.75, shots_total = 10, ticks_simulated = 36882.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 0.67 | **0.67** |
| goals | 1 | 0.33 | **0.67** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 78.35 | 84.70 | **81.53** |
| possession_pct | 46.56 | 53.44 | **50** |
| shots | 5 | 5 | **5** |
| shots_on_target | 1.33 | 2.33 | **1.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5 | 5 | **5** |
| goals_per_shot | 0.22 | 0.08 | **0.15** |
| mean_distance_m | 12.27 | 12.72 | **12.49** |
| outside_box_pct | 0 | 12.04 | **6.02** |
| penalties | 0 | 0 | **0** |
| per_10min | 4.99 | 4.99 | **4.99** |
| sot_pct | 27.78 | 35.19 | **31.48** |
| xg | 1.06 | 0.75 | **0.91** |
| xg_per_10min | 1.06 | 0.74 | **0.90** |
| xg_per_shot | 0.21 | 0.16 | **0.19** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 145.1 | 127.8 | **136.5** |
| clearances_per_10min | 6.32 | 2.66 | **4.49** |
| completion.ground_pct | 91.28 | 88.33 | **89.81** |
| completion.lofted_pct | 43.68 | 23.55 | **33.61** |
| completion.switch_pct | 33.33 | 0 | **16.67** |
| completion.through_pct | 83.67 | 81.40 | **82.53** |
| completion_pct | 76.21 | 77.08 | **76.65** |
| forward_share_pct | 69.48 | 70.02 | **69.75** |
| ground_share_pct | 36.07 | 56.88 | **46.48** |
| intercepted_pct | 18.55 | 20.35 | **19.45** |
| lofted_share_pct | 25.87 | 14.76 | **20.31** |
| mean_length_m | 16.20 | 15.78 | **15.99** |
| restart_passes_per_10min | 4.33 | 5.99 | **5.16** |
| switch_share_pct | 0.61 | 0.28 | **0.45** |
| through_share_pct | 38.06 | 28.36 | **33.21** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 16.31 | 26.29 | **21.30** |
| interceptions_per_10min | 25.97 | 26.63 | **26.30** |
| tackle_attempts_per_10min | 14.30 | 5.33 | **9.82** |
| tackle_success_pct | 43.51 | 71.90 | **57.71** |
| tackles_won_per_10min | 6.32 | 4.00 | **5.16** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.48 | 0.37 | **0.42** |
| closing_down_median_s | 0.13 | 0 | **0.07** |
| closing_down_unpressed_pct | 49.07 | 50.43 | **49.75** |
| pressure_share_pct | 32.53 | 31.41 | **31.97** |
| receptions_per_10min | 137.5 | 151.5 | **144.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 5.56 | 0 | **2.78** |
| goals_within_10s_per_10min | 0.67 | 0 | **0.33** |
| high_turnovers_won_per_10min | 7.00 | 4.99 | **5.99** |
| shot_pct_of_high_turnovers | 22.22 | 6.67 | **14.44** |
| shots_within_10s_per_10min | 1.67 | 0.66 | **1.16** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0.33 | **0.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 0.67 | **0.67** |
| fouls.challenge_per_10min | 0.33 | 0.67 | **0.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0 | **0.17** |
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
| carrier_episodes_per_10min | 11.32 | 7.65 | **9.49** |
| controlled_player_episodes_per_10min | 101.8 | 100.5 | **101.2** |
| episodes_per_10min | 133.1 | 133.1 | **133.1** |
| initiated_per_10min | 67.23 | 65.91 | **66.57** |
| off_ball_episodes_per_10min | 114.2 | 114.2 | **114.2** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 25 | 50 | **37.50** |
| catches | 1 | 0.33 | **0.67** |
| claims_non_save | 0.67 | 0.67 | **0.67** |
| dive.count | 1.33 | 1 | **1.17** |
| dive.down_max_ticks | 22 | 5 | **13.50** |
| dive.down_mean_ticks | 22.67 | 13.33 | **18** |
| dive.duration_max_ticks | 33 | 7.67 | **20.33** |
| dive.duration_mean_ticks | 32.17 | 18.67 | **25.42** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 0 | 0 | **0** |
| dive.live_ball_down.airborne_ticks_per_10min | 15.96 | 12.33 | **14.15** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 16.62 | 13.33 | **14.98** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 2.33 | 17.33 | **9.83** |
| dive.live_ball_down_ticks | 19 | 30.67 | **24.83** |
| dive.live_ball_down_ticks_per_10min | 18.95 | 30.67 | **24.81** |
| dive.per_10min | 1.33 | 1 | **1.16** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 63.50 | 38.67 | **51.08** |
| excursion_mean_s | 1.02 | 0.95 | **0.98** |
| excursions_gt1s_per_10min | 1.00 | 1.67 | **1.33** |
| gathers | 1.67 | 1 | **1.33** |
| goals_conceded | 0.33 | 1 | **0.67** |
| goals_conceded_gk_gt3m_off_line | 0 | 0.67 | **0.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.78 | 0.16 | **0.47** |
| hands.hold_mean_s | 1.24 | 0.48 | **0.86** |
| hands.holds | 1.33 | 0.33 | **0.83** |
| line_dist_at_conceded_shot_mean_m | 0.65 | 2.15 | **1.40** |
| line_dist_max_m | 7.14 | 7.72 | **7.43** |
| line_dist_mean_m | 4.52 | 4.56 | **4.54** |
| parries | 1.33 | 0.33 | **0.83** |
| parry_central_rest_pct | 0 | 100 | **50** |
| pct_outside_6yd | 0.59 | 0.81 | **0.70** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 4 | 5 | **4.50** |
| rush_per_10min | 3.99 | 5.00 | **4.49** |
| saves | 2.33 | 0.67 | **1.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.53 | 20.00 | **19.76** |
| attacking.anchor_dist_m.forward | 22.71 | 24.95 | **23.83** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.23 | **2.23** |
| attacking.anchor_dist_m.midfielder | 17.45 | 17.99 | **17.72** |
| attacking.anchor_dist_shape_m.defender | 15.41 | 15.51 | **15.46** |
| attacking.anchor_dist_shape_m.forward | 16.48 | 18.91 | **17.69** |
| attacking.anchor_dist_shape_m.midfielder | 10.75 | 11.21 | **10.98** |
| attacking.bbox_area_m2 | 1891.3 | 1853.6 | **1872.4** |
| attacking.bbox_depth_m | 41.50 | 40.53 | **41.01** |
| attacking.bbox_width_m | 44.32 | 44.23 | **44.28** |
| attacking.length_m | 41.50 | 40.53 | **41.01** |
| attacking.nearest_mate_mean_m | 12.20 | 11.78 | **11.99** |
| attacking.nearest_mate_p10_m | 6.23 | 5.73 | **5.98** |
| attacking.pct_of_open_play | 48.77 | 51.23 | **50** |
| attacking.stretch_m | 19.24 | 18.85 | **19.04** |
| attacking.width_m | 44.32 | 44.23 | **44.28** |
| defending.anchor_dist_m.defender | 18.42 | 18.83 | **18.63** |
| defending.anchor_dist_m.forward | 25.50 | 26.58 | **26.04** |
| defending.anchor_dist_m.goalkeeper | 2.49 | 2.50 | **2.50** |
| defending.anchor_dist_m.midfielder | 17.79 | 17.82 | **17.80** |
| defending.anchor_dist_shape_m.defender | 16.36 | 16.03 | **16.20** |
| defending.anchor_dist_shape_m.forward | 17.33 | 19.65 | **18.49** |
| defending.anchor_dist_shape_m.midfielder | 10.26 | 10.32 | **10.29** |
| defending.bbox_area_m2 | 1526.8 | 1419.7 | **1473.2** |
| defending.bbox_depth_m | 38.19 | 35.67 | **36.93** |
| defending.bbox_width_m | 38.25 | 37.85 | **38.05** |
| defending.length_m | 38.19 | 35.67 | **36.93** |
| defending.line_x_std_m | 5.70 | 4.89 | **5.30** |
| defending.line_x_variance_m2 | 58.77 | 44.70 | **51.74** |
| defending.nearest_mate_mean_m | 11.10 | 10.62 | **10.86** |
| defending.nearest_mate_p10_m | 5.96 | 5.81 | **5.89** |
| defending.pct_of_open_play | 51.23 | 48.77 | **50** |
| defending.pct_outfield_behind_ball | 70.71 | 71.58 | **71.15** |
| defending.stretch_m | 17.13 | 16.31 | **16.72** |
| defending.swarm2_pct | 0.03 | 0.22 | **0.12** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 38.25 | 37.85 | **38.05** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 15.31 | 20.64 | **17.97** |
| counterpress_pct | 38.92 | 39.00 | **38.96** |
| forward_recovery_speed_mps_0_5s | 7.24 | 7.29 | **7.26** |
| forward_sprint_share_0_5s | 70.63 | 70.95 | **70.79** |
| forward_sprint_share_0_5s_7mps | 62.85 | 62.61 | **62.73** |
| forwards_staying_high_mean | 0.97 | 1.36 | **1.16** |
| in_shape_at_turnover_pct | 58.47 | 39.75 | **49.11** |
| mid_recovery_speed_mps_0_5s | 6.01 | 6.38 | **6.20** |
| mid_sprint_share_0_5s | 53.73 | 58.48 | **56.11** |
| mid_sprint_share_0_5s_7mps | 44.00 | 47.04 | **45.52** |
| outfield_stamina_end_permille | 917.5 | 908.0 | **912.8** |
| pct_outfield_behind_ball_at_3s | 81.47 | 73.54 | **77.51** |
| pct_outfield_behind_ball_at_6s | 86.25 | 79 | **82.62** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 6.73 | 11.54 | **9.14** |
| time_to_shape_s | 0.93 | 1.54 | **1.23** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 14.82 | 20.32 | **17.57** |
| time_to_shape_static_s | 1.06 | 1.33 | **1.20** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 17.29 | 20.05 | **18.67** |
| cluster_pct | 2.99 | 2.63 | **2.81** |
| depth_m | 40.89 | 41.17 | **41.03** |
| forward_options_mean | 0.56 | 0.57 | **0.57** |
| nearest_option_dist_m | 13.15 | 13.19 | **13.17** |
| open_options_mean | 3.07 | 3.02 | **3.05** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 65.94 | 61.34 | **63.64** |
| passes_completed_tracked | 113 | 99 | **106** |
| release_pass_completed_pct | 33.33 | 25 | **29.17** |
| releases_per_10min | 3.67 | 4.33 | **4.00** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 0 | 0.66 | **0.33** |
| ticks_with_le1_option_pct | 28.43 | 29.79 | **29.11** |
| width_m | 44.05 | 45.57 | **44.81** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.58 | 9.54 | **9.56** |
| accel_gt10_pct | 33.11 | 32.92 | **33.01** |
| accel_mean_mps2 | 9.57 | 9.53 | **9.55** |
| class_time_pct.0 | 5.72 | 6.13 | **5.92** |
| class_time_pct.1 | 3.14 | 2.93 | **3.03** |
| class_time_pct.2 | 69.24 | 70.69 | **69.96** |
| class_time_pct.3 | 21.90 | 20.26 | **21.08** |
| dspeed_max_mps_per_tick | 7.01 | 6.57 | **6.79** |
| heading_change_p95_deg_per_tick_gt3mps | 3.71 | 3.64 | **3.67** |
| heading_change_pct.0_10 | 98.73 | 98.73 | **98.73** |
| heading_change_pct.10_45 | 1.26 | 1.26 | **1.26** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 5.68 | 4.85 | **5.27** |
| lateral_accel_mean_mps2 | 5.73 | 5.79 | **5.76** |
| reversals_per_player_min | 0.00 | 0.01 | **0.00** |
| side_flips_by_class.0_per_player_min | 100.0 | 79.45 | **89.74** |
| side_flips_by_class.0_share_pct | 40.75 | 37.25 | **39.00** |
| side_flips_by_class.1_per_player_min | 21.88 | 27.79 | **24.83** |
| side_flips_by_class.1_share_pct | 4.89 | 6.13 | **5.51** |
| side_flips_by_class.2_per_player_min | 8.81 | 8.50 | **8.66** |
| side_flips_by_class.2_share_pct | 43.41 | 45.88 | **44.65** |
| side_flips_by_class.3_per_player_min | 7.03 | 6.91 | **6.97** |
| side_flips_by_class.3_share_pct | 10.95 | 10.73 | **10.84** |
| side_flips_cause.desired_per_player_min | 5.60 | 4.79 | **5.20** |
| side_flips_cause.filter_per_player_min | 6.95 | 6.79 | **6.87** |
| side_flips_cause.limiter_per_player_min | 0.85 | 0.88 | **0.87** |
| side_flips_cause.sampler_per_player_min | 0.63 | 0.62 | **0.62** |
| side_flips_per_player_min | 14.04 | 13.08 | **13.56** |
| side_flips_schmitt_per_player_min | 32.18 | 32.23 | **32.21** |
| side_flips_speed_ge3_per_player_min | 16.67 | 15.11 | **15.89** |
| side_flips_speed_lt3_per_player_min | 7.13 | 7.34 | **7.23** |
| speed_oscillation_pct | 3.48 | 3.53 | **3.50** |
| turn_rate_mean_deg_per_s | 77.79 | 77.85 | **77.82** |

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
| correction_vel_corrected_p99_mps | 9.42 | 10.86 | **10.14** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 12.38 | 12.52 | **12.45** |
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
| cruise_over72_pct | 35.84 | 36.68 | **36.26** |
| dual_chaser_pct_of_loose | 13.94 | 17.47 | **15.71** |
| dual_chaser_ticks_per_min | 313.4 | 391.9 | **352.6** |
| engagers3_pct_of_carrier_ticks | 0.02 | 0.05 | **0.03** |
| engagers3_ticks_per_min | 0.13 | 0.33 | **0.23** |
| mark_steal_per_defender_min | 0.13 | 0.04 | **0.09** |
| max_simultaneous_chasers | 4.33 | 4.67 | **4.50** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 21 | 16 | **18.50** |
| headers_clear | 1 | 0.67 | **0.83** |
| headers_pass | 19 | 14 | **16.50** |
| headers_shot | 1 | 1.33 | **1.17** |
| jumps_gk | 2 | 1.67 | **1.83** |
| jumps_outfield | 37.67 | 36.67 | **37.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.01 | 36.93 | 31-46 |
| width_m | 44.28 | 38.05 | 35-48 |
| stretch_m | 19.04 (outside) | 16.72 (outside) | 7-16 |
| nearest_mate_mean_m | 11.99 | 10.86 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.98 | 5.89 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 amateur vs semi_pro (10 min x 3 seeds from 10)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 10 --minutes 10 --home-difficulty amateur --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 10 | `420a9aa86400b550` | |
| 11 | `a7bb6fc2decedab1` | |
| 12 | `d382f98dfb4e0074` | |

Match meta (mean over seeds): goals_total = 4.33, open_play_minutes = 10, open_play_pct_of_ticks = 95.12, shots_total = 14.33, ticks_simulated = 37849.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 0.33 | **0.67** |
| goals | 1.33 | 3 | **2.17** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 84.41 | 75.70 | **80.06** |
| possession_pct | 50.64 | 49.36 | **50** |
| shots | 5 | 9.33 | **7.17** |
| shots_on_target | 2.33 | 4.33 | **3.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5 | 9.33 | **7.17** |
| goals_per_shot | 0.26 | 0.34 | **0.30** |
| mean_distance_m | 13.09 | 11.44 | **12.27** |
| outside_box_pct | 26.19 | 7.41 | **16.80** |
| penalties | 0 | 0 | **0** |
| per_10min | 5 | 9.33 | **7.17** |
| sot_pct | 47.62 | 46.83 | **47.22** |
| xg | 1.18 | 2.48 | **1.83** |
| xg_per_10min | 1.18 | 2.48 | **1.83** |
| xg_per_shot | 0.25 | 0.27 | **0.26** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 130.7 | 131 | **130.8** |
| clearances_per_10min | 4 | 5.33 | **4.67** |
| completion.ground_pct | 88.35 | 81.81 | **85.08** |
| completion.lofted_pct | 39.99 | 47.67 | **43.83** |
| completion.switch_pct | NaN | 0 | **0** |
| completion.through_pct | 80.33 | 91.01 | **85.67** |
| completion_pct | 78.93 | 75.55 | **77.24** |
| forward_share_pct | 71.97 | 63.13 | **67.55** |
| ground_share_pct | 65.58 | 42.04 | **53.81** |
| intercepted_pct | 18.98 | 18.83 | **18.91** |
| lofted_share_pct | 16.03 | 26.73 | **21.38** |
| mean_length_m | 15.18 | 16.08 | **15.63** |
| restart_passes_per_10min | 7.67 | 7 | **7.33** |
| switch_share_pct | 0 | 0.25 | **0.13** |
| through_share_pct | 18.39 | 31.23 | **24.81** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 25.67 | 17.33 | **21.50** |
| interceptions_per_10min | 24.67 | 24.67 | **24.67** |
| tackle_attempts_per_10min | 5 | 11 | **8** |
| tackle_success_pct | 75 | 59.78 | **67.39** |
| tackles_won_per_10min | 4 | 6.67 | **5.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.45 | 0.43 | **0.44** |
| closing_down_median_s | 0.04 | 0.07 | **0.06** |
| closing_down_unpressed_pct | 49.25 | 57.47 | **53.36** |
| pressure_share_pct | 37.29 | 28.95 | **33.12** |
| receptions_per_10min | 139.3 | 141.7 | **140.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 10.32 | 11.22 | **10.77** |
| goals_within_10s_per_10min | 0.67 | 1.33 | **1** |
| high_turnovers_won_per_10min | 5 | 12.33 | **8.67** |
| shot_pct_of_high_turnovers | 37.30 | 21.39 | **29.35** |
| shots_within_10s_per_10min | 1.67 | 3 | **2.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.67 | **0.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 0.33 | **0.67** |
| fouls.challenge_per_10min | 0.67 | 0.33 | **0.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0 | **0.17** |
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
| carrier_episodes_per_10min | 8 | 13 | **10.50** |
| controlled_player_episodes_per_10min | 78 | 78.67 | **78.33** |
| episodes_per_10min | 104.7 | 104.7 | **104.7** |
| initiated_per_10min | 55 | 49.67 | **52.33** |
| off_ball_episodes_per_10min | 83.67 | 83.67 | **83.67** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 75 | 50 | **62.50** |
| catches | 1.33 | 0.33 | **0.83** |
| claims_non_save | 1 | 1 | **1** |
| dive.count | 2.33 | 1.33 | **1.83** |
| dive.down_max_ticks | 47.67 | 32.67 | **40.17** |
| dive.down_mean_ticks | 38.42 | 28.17 | **33.29** |
| dive.duration_max_ticks | 71 | 52.67 | **61.83** |
| dive.duration_mean_ticks | 54 | 52.67 | **53.33** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.67 | 0.33 | **0.50** |
| dive.in_goal_scored_pct | 33.33 | 33.33 | **33.33** |
| dive.live_ball_down.airborne_ticks_per_10min | 42 | 15.67 | **28.83** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 42.67 | 17.67 | **30.17** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 11 | 0 | **5.50** |
| dive.live_ball_down_ticks | 53.67 | 17.67 | **35.67** |
| dive.live_ball_down_ticks_per_10min | 53.67 | 17.67 | **35.67** |
| dive.per_10min | 2.33 | 1.33 | **1.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 106.7 | 106.7 | **106.7** |
| excursion_mean_s | 0.91 | 0.86 | **0.89** |
| excursions_gt1s_per_10min | 1.67 | 0.67 | **1.17** |
| gathers | 2.33 | 1.33 | **1.83** |
| goals_conceded | 3 | 1.33 | **2.17** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 1 | **0.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.03 | 1.54 | **1.79** |
| hands.hold_mean_s | 1.45 | 1.54 | **1.50** |
| hands.holds | 2 | 1 | **1.50** |
| line_dist_at_conceded_shot_mean_m | 1.87 | 2.80 | **2.34** |
| line_dist_max_m | 7.86 | 7.22 | **7.54** |
| line_dist_mean_m | 4.36 | 4.57 | **4.47** |
| parries | 0.67 | 0.67 | **0.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.86 | 0.38 | **0.62** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 5.67 | 2.67 | **4.17** |
| rush_per_10min | 5.67 | 2.67 | **4.17** |
| saves | 2 | 1 | **1.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.93 | 21.99 | **20.46** |
| attacking.anchor_dist_m.forward | 24.66 | 22.82 | **23.74** |
| attacking.anchor_dist_m.goalkeeper | 2.22 | 2.26 | **2.24** |
| attacking.anchor_dist_m.midfielder | 18.29 | 17.27 | **17.78** |
| attacking.anchor_dist_shape_m.defender | 15.99 | 14.44 | **15.22** |
| attacking.anchor_dist_shape_m.forward | 17.11 | 17.36 | **17.23** |
| attacking.anchor_dist_shape_m.midfielder | 10.68 | 9.40 | **10.04** |
| attacking.bbox_area_m2 | 1845.2 | 1947.8 | **1896.5** |
| attacking.bbox_depth_m | 40.88 | 41.28 | **41.08** |
| attacking.bbox_width_m | 43.64 | 45.71 | **44.68** |
| attacking.length_m | 40.88 | 41.28 | **41.08** |
| attacking.nearest_mate_mean_m | 11.86 | 12.24 | **12.05** |
| attacking.nearest_mate_p10_m | 5.77 | 6.33 | **6.05** |
| attacking.pct_of_open_play | 52.83 | 47.17 | **50** |
| attacking.stretch_m | 18.84 | 19.62 | **19.23** |
| attacking.width_m | 43.64 | 45.71 | **44.68** |
| defending.anchor_dist_m.defender | 16.92 | 20.08 | **18.50** |
| defending.anchor_dist_m.forward | 29.10 | 25.42 | **27.26** |
| defending.anchor_dist_m.goalkeeper | 2.50 | 2.46 | **2.48** |
| defending.anchor_dist_m.midfielder | 19.30 | 17.11 | **18.21** |
| defending.anchor_dist_shape_m.defender | 16.43 | 15.78 | **16.11** |
| defending.anchor_dist_shape_m.forward | 18.62 | 18.36 | **18.49** |
| defending.anchor_dist_shape_m.midfielder | 9.92 | 8.79 | **9.35** |
| defending.bbox_area_m2 | 1436.2 | 1461.8 | **1449.0** |
| defending.bbox_depth_m | 36.49 | 36.23 | **36.36** |
| defending.bbox_width_m | 37.66 | 38.12 | **37.89** |
| defending.length_m | 36.49 | 36.23 | **36.36** |
| defending.line_x_std_m | 5.32 | 5.07 | **5.19** |
| defending.line_x_variance_m2 | 51.65 | 50.73 | **51.19** |
| defending.nearest_mate_mean_m | 10.57 | 10.88 | **10.72** |
| defending.nearest_mate_p10_m | 5.58 | 6.10 | **5.84** |
| defending.pct_of_open_play | 47.17 | 52.83 | **50** |
| defending.pct_outfield_behind_ball | 65.24 | 73.94 | **69.59** |
| defending.stretch_m | 16.44 | 16.66 | **16.55** |
| defending.swarm2_pct | 0.05 | 0.24 | **0.15** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.66 | 38.12 | **37.89** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 22.67 | 17 | **19.83** |
| counterpress_pct | 35.66 | 50.52 | **43.09** |
| forward_recovery_speed_mps_0_5s | 6.71 | 7.03 | **6.87** |
| forward_sprint_share_0_5s | 63.09 | 67.74 | **65.41** |
| forward_sprint_share_0_5s_7mps | 54.64 | 60.81 | **57.73** |
| forwards_staying_high_mean | 1.68 | 1.32 | **1.50** |
| in_shape_at_turnover_pct | 33.72 | 45.29 | **39.50** |
| mid_recovery_speed_mps_0_5s | 5.92 | 6.07 | **6.00** |
| mid_sprint_share_0_5s | 51.33 | 53.00 | **52.16** |
| mid_sprint_share_0_5s_7mps | 39.58 | 43.46 | **41.52** |
| outfield_stamina_end_permille | 923.1 | 918.6 | **920.8** |
| pct_outfield_behind_ball_at_3s | 65.12 | 77.09 | **71.10** |
| pct_outfield_behind_ball_at_6s | 71.18 | 78.59 | **74.89** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 4.37 | 5.79 | **5.08** |
| time_to_shape_s | 1.64 | 1.45 | **1.54** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 23.58 | 15.62 | **19.60** |
| time_to_shape_static_s | 1.48 | 1.36 | **1.42** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.74 | 19.45 | **19.60** |
| cluster_pct | 4.58 | 2.63 | **3.61** |
| depth_m | 41.35 | 40.86 | **41.11** |
| forward_options_mean | 0.63 | 0.45 | **0.54** |
| nearest_option_dist_m | 13.39 | 14.03 | **13.71** |
| open_options_mean | 3.20 | 2.74 | **2.97** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 74.63 | 60.64 | **67.64** |
| passes_completed_tracked | 101.3 | 97.33 | **99.33** |
| release_pass_completed_pct | 0 | 44.44 | **22.22** |
| releases_per_10min | 1.33 | 3 | **2.17** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.67 | 0.33 | **0.50** |
| ticks_with_le1_option_pct | 28.76 | 36.47 | **32.61** |
| width_m | 44.55 | 45.54 | **45.05** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.61 | 9.52 | **9.56** |
| accel_gt10_pct | 33.29 | 33.07 | **33.18** |
| accel_mean_mps2 | 9.59 | 9.51 | **9.55** |
| class_time_pct.0 | 6.06 | 5.56 | **5.81** |
| class_time_pct.1 | 3.00 | 3.18 | **3.09** |
| class_time_pct.2 | 69.76 | 69.46 | **69.61** |
| class_time_pct.3 | 21.18 | 21.79 | **21.48** |
| dspeed_max_mps_per_tick | 6.38 | 6.50 | **6.44** |
| heading_change_p95_deg_per_tick_gt3mps | 3.71 | 3.70 | **3.70** |
| heading_change_pct.0_10 | 98.66 | 98.69 | **98.68** |
| heading_change_pct.10_45 | 1.34 | 1.30 | **1.32** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 5.11 | 5.36 | **5.23** |
| lateral_accel_mean_mps2 | 5.65 | 5.77 | **5.71** |
| reversals_per_player_min | 0.01 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 80.67 | 94.68 | **87.67** |
| side_flips_by_class.0_share_pct | 37.05 | 39.53 | **38.29** |
| side_flips_by_class.1_per_player_min | 24.42 | 21.51 | **22.97** |
| side_flips_by_class.1_share_pct | 5.52 | 5.12 | **5.32** |
| side_flips_by_class.2_per_player_min | 8.79 | 8.56 | **8.67** |
| side_flips_by_class.2_share_pct | 46.40 | 44.55 | **45.48** |
| side_flips_by_class.3_per_player_min | 6.87 | 6.58 | **6.72** |
| side_flips_by_class.3_share_pct | 11.02 | 10.79 | **10.91** |
| side_flips_cause.desired_per_player_min | 5.13 | 5.28 | **5.20** |
| side_flips_cause.filter_per_player_min | 6.72 | 6.86 | **6.79** |
| side_flips_cause.limiter_per_player_min | 0.71 | 0.57 | **0.64** |
| side_flips_cause.sampler_per_player_min | 0.65 | 0.61 | **0.63** |
| side_flips_per_player_min | 13.21 | 13.32 | **13.26** |
| side_flips_schmitt_per_player_min | 31.36 | 30.83 | **31.10** |
| side_flips_speed_ge3_per_player_min | 15.23 | 15.83 | **15.53** |
| side_flips_speed_lt3_per_player_min | 7.87 | 6.97 | **7.42** |
| speed_oscillation_pct | 3.56 | 3.39 | **3.48** |
| turn_rate_mean_deg_per_s | 77.71 | 78.78 | **78.24** |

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
| correction_vel_corrected_p50_mps | 0.36 | 0.35 | **0.36** |
| correction_vel_corrected_p99_mps | 12.34 | 11.50 | **11.92** |
| correction_vel_corrected_pct | 0.04 | 0.04 | **0.04** |
| correction_vel_max_mps | 12.88 | 12.18 | **12.53** |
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
| cruise_over72_pct | 35.70 | 35.94 | **35.82** |
| dual_chaser_pct_of_loose | 17.84 | 12.75 | **15.29** |
| dual_chaser_ticks_per_min | 386.8 | 273.3 | **330.1** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.17 | 0.08 | **0.13** |
| max_simultaneous_chasers | 4.33 | 3.67 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 16 | 19.33 | **17.67** |
| headers_clear | 1 | 1.33 | **1.17** |
| headers_pass | 13.33 | 14.33 | **13.83** |
| headers_shot | 1.67 | 3.67 | **2.67** |
| jumps_gk | 3.33 | 1.67 | **2.50** |
| jumps_outfield | 36.67 | 36.67 | **36.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.08 | 36.36 | 31-46 |
| width_m | 44.68 | 37.89 | 35-48 |
| stretch_m | 19.23 (outside) | 16.55 (outside) | 7-16 |
| nearest_mate_mean_m | 12.05 | 10.72 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.05 | 5.84 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 professional vs semi_pro (10 min x 3 seeds from 10)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 10 --minutes 10 --home-difficulty professional --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 10 | `6d5308da38861543` | |
| 11 | `91a508ea568a37d1` | |
| 12 | `abe48bc3856c5bb9` | |

Match meta (mean over seeds): goals_total = 2.33, open_play_minutes = 10, open_play_pct_of_ticks = 97.08, shots_total = 8.33, ticks_simulated = 37083.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 1 | **1.17** |
| goals | 2 | 0.33 | **1.17** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 80.30 | 77.62 | **78.96** |
| possession_pct | 48.31 | 51.69 | **50** |
| shots | 5 | 3.33 | **4.17** |
| shots_on_target | 2.67 | 0.67 | **1.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5 | 3.33 | **4.17** |
| goals_per_shot | 0.42 | 0.07 | **0.24** |
| mean_distance_m | 7.96 | 15.83 | **11.89** |
| outside_box_pct | 0 | 16.67 | **8.33** |
| penalties | 0 | 0 | **0** |
| per_10min | 5 | 3.33 | **4.17** |
| sot_pct | 52.38 | 13.33 | **32.86** |
| xg | 1.82 | 0.64 | **1.23** |
| xg_per_10min | 1.82 | 0.64 | **1.23** |
| xg_per_shot | 0.37 | 0.16 | **0.26** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 155.3 | 150.3 | **152.8** |
| clearances_per_10min | 4 | 5.33 | **4.67** |
| completion.ground_pct | 92.83 | 88.83 | **90.83** |
| completion.lofted_pct | 41.54 | 40.00 | **40.77** |
| completion.through_pct | 89.69 | 82.15 | **85.92** |
| completion_pct | 78.02 | 74.48 | **76.25** |
| forward_share_pct | 64.04 | 68.16 | **66.10** |
| ground_share_pct | 36.22 | 37.34 | **36.78** |
| intercepted_pct | 18.96 | 21.48 | **20.22** |
| lofted_share_pct | 26.41 | 23.93 | **25.17** |
| mean_length_m | 16.63 | 16.26 | **16.45** |
| restart_passes_per_10min | 3.67 | 6 | **4.83** |
| switch_share_pct | 0 | 0 | **0** |
| through_share_pct | 37.37 | 38.73 | **38.05** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 26.67 | 26 | **26.33** |
| interceptions_per_10min | 32.33 | 29.33 | **30.83** |
| tackle_attempts_per_10min | 13.67 | 17 | **15.33** |
| tackle_success_pct | 53.33 | 52.83 | **53.08** |
| tackles_won_per_10min | 7.33 | 9 | **8.17** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.45 | 0.34 | **0.39** |
| closing_down_median_s | 0.12 | 0.08 | **0.10** |
| closing_down_unpressed_pct | 50.64 | 52.28 | **51.46** |
| pressure_share_pct | 30.16 | 30.47 | **30.31** |
| receptions_per_10min | 160.3 | 168.3 | **164.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 4.76 | 0 | **2.38** |
| goals_within_10s_per_10min | 0.67 | 0 | **0.33** |
| high_turnovers_won_per_10min | 10.33 | 8 | **9.17** |
| shot_pct_of_high_turnovers | 22.38 | 20.41 | **21.39** |
| shots_within_10s_per_10min | 2.67 | 1.67 | **2.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 0.33 | **0.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 1 | **1.17** |
| fouls.challenge_per_10min | 0.67 | 0.67 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.67 | 0.33 | **0.50** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 1 | **1.17** |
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
| carrier_episodes_per_10min | 11.33 | 10.33 | **10.83** |
| controlled_player_episodes_per_10min | 97.67 | 96.33 | **97** |
| episodes_per_10min | 130.7 | 130.7 | **130.7** |
| initiated_per_10min | 61.33 | 69.33 | **65.33** |
| off_ball_episodes_per_10min | 109 | 109 | **109** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 100 | 50 | **75** |
| catches | 0.67 | 0.33 | **0.50** |
| claims_non_save | 0 | 0.33 | **0.17** |
| dive.count | 1 | 1.33 | **1.17** |
| dive.down_max_ticks | 48 | 30.33 | **39.17** |
| dive.down_mean_ticks | 48 | 31.25 | **39.62** |
| dive.duration_max_ticks | 73.33 | 44.67 | **59** |
| dive.duration_mean_ticks | 73.33 | 44 | **58.67** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0.33 | **0.33** |
| dive.in_goal_scored_pct | 0 | 16.67 | **8.33** |
| dive.live_ball_down.airborne_ticks_per_10min | 14.33 | 22 | **18.17** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 14.33 | 22.33 | **18.33** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 0 | 0.33 | **0.17** |
| dive.live_ball_down_ticks | 14.33 | 22.67 | **18.50** |
| dive.live_ball_down_ticks_per_10min | 14.33 | 22.67 | **18.50** |
| dive.per_10min | 1 | 1.33 | **1.17** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 145.3 | 89.50 | **117.4** |
| excursion_mean_s | 0.65 | 0.89 | **0.77** |
| excursions_gt1s_per_10min | 0.33 | 1.67 | **1** |
| gathers | 0.67 | 0.67 | **0.67** |
| goals_conceded | 0.33 | 2 | **1.17** |
| goals_conceded_gk_gt3m_off_line | 0 | 0.33 | **0.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.53 | 0.63 | **1.08** |
| hands.hold_mean_s | 2.29 | 0.95 | **1.62** |
| hands.holds | 0.67 | 0.67 | **0.67** |
| line_dist_at_conceded_shot_mean_m | 0.12 | 2.02 | **1.07** |
| line_dist_max_m | 7.20 | 7.89 | **7.55** |
| line_dist_mean_m | 4.57 | 4.59 | **4.58** |
| parries | 0 | 0.67 | **0.33** |
| parry_central_rest_pct | NaN | 0 | **0** |
| pct_outside_6yd | 0.38 | 0.79 | **0.59** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 3.33 | 5.33 | **4.33** |
| rush_per_10min | 3.33 | 5.33 | **4.33** |
| saves | 0.67 | 1 | **0.83** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.68 | 19.83 | **18.75** |
| attacking.anchor_dist_m.forward | 23.85 | 24.11 | **23.98** |
| attacking.anchor_dist_m.goalkeeper | 2.22 | 2.25 | **2.24** |
| attacking.anchor_dist_m.midfielder | 16.17 | 17.02 | **16.59** |
| attacking.anchor_dist_shape_m.defender | 13.75 | 14.76 | **14.25** |
| attacking.anchor_dist_shape_m.forward | 17.83 | 19.34 | **18.59** |
| attacking.anchor_dist_shape_m.midfielder | 9.51 | 10.80 | **10.15** |
| attacking.bbox_area_m2 | 1816.0 | 1848.0 | **1832.0** |
| attacking.bbox_depth_m | 40.19 | 39.60 | **39.89** |
| attacking.bbox_width_m | 43.97 | 45.06 | **44.52** |
| attacking.length_m | 40.19 | 39.60 | **39.89** |
| attacking.nearest_mate_mean_m | 12.04 | 11.83 | **11.93** |
| attacking.nearest_mate_p10_m | 6.18 | 5.79 | **5.98** |
| attacking.pct_of_open_play | 48.79 | 51.21 | **50** |
| attacking.stretch_m | 18.87 | 18.90 | **18.88** |
| attacking.width_m | 43.97 | 45.06 | **44.52** |
| defending.anchor_dist_m.defender | 15.80 | 17.99 | **16.89** |
| defending.anchor_dist_m.forward | 27.29 | 26.68 | **26.99** |
| defending.anchor_dist_m.goalkeeper | 2.50 | 2.44 | **2.47** |
| defending.anchor_dist_m.midfielder | 16.76 | 17.60 | **17.18** |
| defending.anchor_dist_shape_m.defender | 14.83 | 15.21 | **15.02** |
| defending.anchor_dist_shape_m.forward | 18.74 | 19.92 | **19.33** |
| defending.anchor_dist_shape_m.midfielder | 9.45 | 10.04 | **9.75** |
| defending.bbox_area_m2 | 1393.9 | 1361.6 | **1377.7** |
| defending.bbox_depth_m | 35.95 | 34.81 | **35.38** |
| defending.bbox_width_m | 37.18 | 37.32 | **37.25** |
| defending.length_m | 35.95 | 34.81 | **35.38** |
| defending.line_x_std_m | 4.86 | 5.10 | **4.98** |
| defending.line_x_variance_m2 | 44.69 | 48.53 | **46.61** |
| defending.nearest_mate_mean_m | 10.62 | 10.24 | **10.43** |
| defending.nearest_mate_p10_m | 5.91 | 5.66 | **5.78** |
| defending.pct_of_open_play | 51.21 | 48.79 | **50** |
| defending.pct_outfield_behind_ball | 71.78 | 70.17 | **70.97** |
| defending.stretch_m | 16.48 | 16.03 | **16.26** |
| defending.swarm2_pct | 0.04 | 0.32 | **0.18** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.18 | 37.32 | **37.25** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 21.67 | 26.33 | **24** |
| counterpress_pct | 55.62 | 56.98 | **56.30** |
| forward_recovery_speed_mps_0_5s | 6.87 | 6.81 | **6.84** |
| forward_sprint_share_0_5s | 64.69 | 64.13 | **64.41** |
| forward_sprint_share_0_5s_7mps | 55.55 | 55.80 | **55.68** |
| forwards_staying_high_mean | 1.69 | 1.73 | **1.71** |
| in_shape_at_turnover_pct | 53.54 | 42.58 | **48.06** |
| mid_recovery_speed_mps_0_5s | 6.03 | 6.05 | **6.04** |
| mid_sprint_share_0_5s | 52.87 | 53.20 | **53.03** |
| mid_sprint_share_0_5s_7mps | 41.00 | 41.20 | **41.10** |
| outfield_stamina_end_permille | 899.3 | 899.2 | **899.3** |
| pct_outfield_behind_ball_at_3s | 75.57 | 68.63 | **72.10** |
| pct_outfield_behind_ball_at_6s | 73.13 | 70.32 | **71.73** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 1.67 | 17.81 | **9.74** |
| time_to_shape_s | 1.04 | 1.28 | **1.16** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 10.37 | 30.44 | **20.40** |
| time_to_shape_static_s | 0.82 | 0.88 | **0.85** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.07 | 19.53 | **18.80** |
| cluster_pct | 4.77 | 4.32 | **4.54** |
| depth_m | 39.95 | 38.98 | **39.47** |
| forward_options_mean | 0.56 | 0.53 | **0.55** |
| nearest_option_dist_m | 13.11 | 13.08 | **13.10** |
| open_options_mean | 3.40 | 3.23 | **3.32** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 65.17 | 63.76 | **64.46** |
| passes_completed_tracked | 122.7 | 114.3 | **118.5** |
| release_pass_completed_pct | 13.89 | 19.44 | **16.67** |
| releases_per_10min | 5.33 | 4.33 | **4.83** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0 | 0 | **0** |
| ticks_with_le1_option_pct | 26.90 | 29.12 | **28.01** |
| width_m | 43.91 | 45.44 | **44.67** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.95 | 9.69 | **9.82** |
| accel_gt10_pct | 34.88 | 33.62 | **34.25** |
| accel_mean_mps2 | 9.92 | 9.67 | **9.79** |
| class_time_pct.0 | 6.03 | 6.21 | **6.12** |
| class_time_pct.1 | 2.96 | 3.00 | **2.98** |
| class_time_pct.2 | 69.97 | 70.14 | **70.06** |
| class_time_pct.3 | 21.05 | 20.66 | **20.85** |
| dspeed_max_mps_per_tick | 6.82 | 6.86 | **6.84** |
| heading_change_p95_deg_per_tick_gt3mps | 3.82 | 3.71 | **3.76** |
| heading_change_pct.0_10 | 98.63 | 98.73 | **98.68** |
| heading_change_pct.10_45 | 1.36 | 1.26 | **1.31** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.11 | 5.75 | **5.93** |
| lateral_accel_mean_mps2 | 6.02 | 5.93 | **5.98** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 95.35 | 93.67 | **94.51** |
| side_flips_by_class.0_share_pct | 39.28 | 38.82 | **39.05** |
| side_flips_by_class.1_per_player_min | 23.36 | 31.17 | **27.26** |
| side_flips_by_class.1_share_pct | 4.72 | 6.25 | **5.49** |
| side_flips_by_class.2_per_player_min | 9.56 | 9.46 | **9.51** |
| side_flips_by_class.2_share_pct | 45.67 | 44.32 | **45.00** |
| side_flips_by_class.3_per_player_min | 7.18 | 7.67 | **7.43** |
| side_flips_by_class.3_share_pct | 10.32 | 10.61 | **10.47** |
| side_flips_cause.desired_per_player_min | 5.72 | 5.94 | **5.83** |
| side_flips_cause.filter_per_player_min | 7.44 | 7.72 | **7.58** |
| side_flips_cause.limiter_per_player_min | 0.73 | 0.76 | **0.74** |
| side_flips_cause.sampler_per_player_min | 0.75 | 0.55 | **0.65** |
| side_flips_per_player_min | 14.65 | 14.97 | **14.81** |
| side_flips_schmitt_per_player_min | 34.02 | 33.58 | **33.80** |
| side_flips_speed_ge3_per_player_min | 16.64 | 17.02 | **16.83** |
| side_flips_speed_lt3_per_player_min | 8.74 | 8.80 | **8.77** |
| speed_oscillation_pct | 3.48 | 3.53 | **3.51** |
| turn_rate_mean_deg_per_s | 80.99 | 78.32 | **79.65** |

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
| correction_vel_corrected_p50_mps | 0.34 | 0.37 | **0.35** |
| correction_vel_corrected_p99_mps | 12.23 | 11.92 | **12.07** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 13.34 | 12.84 | **13.09** |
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
| depth.mean_cm | 0.85 | 0.85 | **0.85** |
| depth.onset_closing_speed_mean_mps | 6.44 | 6.44 | **6.44** |
| depth.onset_closing_speed_shallow_mean_mps | 6.44 | 6.44 | **6.44** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 36.11 | 37.31 | **36.71** |
| dual_chaser_pct_of_loose | 14.35 | 16.97 | **15.66** |
| dual_chaser_ticks_per_min | 320.1 | 379.3 | **349.7** |
| engagers3_pct_of_carrier_ticks | 0.01 | 0 | **0.00** |
| engagers3_ticks_per_min | 0.07 | 0 | **0.03** |
| mark_steal_per_defender_min | 0.15 | 0.20 | **0.17** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 25.33 | 22.67 | **24** |
| headers_clear | 0.67 | 1 | **0.83** |
| headers_pass | 23.67 | 20.33 | **22** |
| headers_shot | 1 | 1.33 | **1.17** |
| jumps_gk | 1.33 | 1.67 | **1.50** |
| jumps_outfield | 52 | 48.33 | **50.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.89 | 35.38 | 31-46 |
| width_m | 44.52 | 37.25 | 35-48 |
| stretch_m | 18.88 (outside) | 16.26 (outside) | 7-16 |
| nearest_mate_mean_m | 11.93 | 10.43 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.98 | 5.78 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 semi_pro vs professional (10 min x 3 seeds from 10)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 10 --minutes 10 --home-difficulty semi_pro --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 10 | `6ba0351dbbe354ce` | |
| 11 | `c69b59ae398104b2` | |
| 12 | `a61443a4bf489c99` | |

Match meta (mean over seeds): goals_total = 1.67, open_play_minutes = 10.00, open_play_pct_of_ticks = 97.63, shots_total = 9.67, ticks_simulated = 36880.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 1 | **0.83** |
| goals | 1.33 | 0.33 | **0.83** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 80.57 | 79.68 | **80.12** |
| possession_pct | 54.90 | 45.10 | **50** |
| shots | 6 | 3.67 | **4.83** |
| shots_on_target | 3.33 | 1 | **2.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 6 | 3.67 | **4.83** |
| goals_per_shot | 0.24 | 0.07 | **0.15** |
| mean_distance_m | 12.65 | 18.06 | **15.36** |
| outside_box_pct | 0 | 16.67 | **8.33** |
| penalties | 0 | 0 | **0** |
| per_10min | 6.00 | 3.67 | **4.83** |
| sot_pct | 56.85 | 21.67 | **39.26** |
| xg | 1.19 | 0.67 | **0.93** |
| xg_per_10min | 1.19 | 0.67 | **0.93** |
| xg_per_shot | 0.21 | 0.15 | **0.18** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 143.7 | 169.3 | **156.5** |
| clearances_per_10min | 2.67 | 6.00 | **4.33** |
| completion.ground_pct | 88.52 | 95.89 | **92.20** |
| completion.lofted_pct | 40.29 | 36.75 | **38.52** |
| completion.switch_pct | 50 | 50 | **50** |
| completion.through_pct | 87.93 | 88.65 | **88.29** |
| completion_pct | 75.90 | 77.92 | **76.91** |
| forward_share_pct | 60.58 | 62.49 | **61.53** |
| ground_share_pct | 39.19 | 36.50 | **37.84** |
| intercepted_pct | 20.63 | 18.10 | **19.37** |
| lofted_share_pct | 26.20 | 25.42 | **25.81** |
| mean_length_m | 16.05 | 15.86 | **15.95** |
| restart_passes_per_10min | 5.33 | 4.00 | **4.67** |
| switch_share_pct | 0.69 | 0.40 | **0.54** |
| through_share_pct | 34.61 | 38.08 | **36.35** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 30.33 | 23.66 | **27.00** |
| interceptions_per_10min | 30.66 | 29.66 | **30.16** |
| tackle_attempts_per_10min | 16.33 | 22.33 | **19.33** |
| tackle_success_pct | 64.52 | 59.58 | **62.05** |
| tackles_won_per_10min | 10.33 | 13.67 | **12.00** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.39 | 0.40 | **0.39** |
| closing_down_median_s | 0.04 | 0.08 | **0.06** |
| closing_down_unpressed_pct | 55.31 | 43.49 | **49.40** |
| pressure_share_pct | 22.72 | 32.33 | **27.53** |
| receptions_per_10min | 179.3 | 157.6 | **168.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 5.59 | 3.70 | **4.65** |
| goals_within_10s_per_10min | 0.67 | 0.33 | **0.50** |
| high_turnovers_won_per_10min | 12.33 | 8.33 | **10.33** |
| shot_pct_of_high_turnovers | 24.94 | 12.96 | **18.95** |
| shots_within_10s_per_10min | 3.00 | 1.00 | **2.00** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0 | **0.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 1 | **0.83** |
| fouls.challenge_per_10min | 0.33 | 1.00 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 1.00 | **0.83** |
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
| carrier_episodes_per_10min | 11.33 | 18.00 | **14.67** |
| controlled_player_episodes_per_10min | 101.0 | 96.66 | **98.82** |
| episodes_per_10min | 131.0 | 131.0 | **131.0** |
| initiated_per_10min | 63.66 | 67.33 | **65.49** |
| off_ball_episodes_per_10min | 101.7 | 101.7 | **101.7** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 50 | 66.67 | **58.33** |
| catches | 0.33 | 1 | **0.67** |
| claims_non_save | 0 | 2 | **1** |
| dive.count | 1 | 2 | **1.50** |
| dive.down_max_ticks | 26.67 | 36 | **31.33** |
| dive.down_mean_ticks | 37 | 40.62 | **38.81** |
| dive.duration_max_ticks | 37.33 | 56 | **46.67** |
| dive.duration_mean_ticks | 49 | 61.25 | **55.12** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 0 | 0 | **0** |
| dive.live_ball_down.airborne_ticks_per_10min | 6.33 | 28.99 | **17.66** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 6.33 | 29.33 | **17.83** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 0 | 2 | **1** |
| dive.live_ball_down_ticks | 6.33 | 31.33 | **18.83** |
| dive.live_ball_down_ticks_per_10min | 6.33 | 31.33 | **18.83** |
| dive.per_10min | 1 | 2.00 | **1.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 98.50 | 115.8 | **107.1** |
| excursion_mean_s | 0.78 | 0.94 | **0.86** |
| excursions_gt1s_per_10min | 0.67 | 2.67 | **1.67** |
| gathers | 0.33 | 3 | **1.67** |
| goals_conceded | 0.33 | 1.33 | **0.83** |
| goals_conceded_gk_gt3m_off_line | 0 | 0 | **0** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.48 | 1.86 | **1.17** |
| hands.hold_mean_s | 1.43 | 1.17 | **1.30** |
| hands.holds | 0.33 | 2.67 | **1.50** |
| line_dist_at_conceded_shot_mean_m | 0.56 | 0.98 | **0.77** |
| line_dist_max_m | 7.64 | 8.01 | **7.82** |
| line_dist_mean_m | 4.60 | 4.48 | **4.54** |
| parries | 0.33 | 0.33 | **0.33** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.34 | 1.30 | **0.82** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 2.67 | 8.33 | **5.50** |
| rush_per_10min | 2.67 | 8.33 | **5.50** |
| saves | 0.67 | 1.33 | **1** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.85 | 17.81 | **18.83** |
| attacking.anchor_dist_m.forward | 19.58 | 25.02 | **22.30** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.20 | **2.22** |
| attacking.anchor_dist_m.midfielder | 16.64 | 18.77 | **17.71** |
| attacking.anchor_dist_shape_m.defender | 13.98 | 13.76 | **13.87** |
| attacking.anchor_dist_shape_m.forward | 14.06 | 19.07 | **16.57** |
| attacking.anchor_dist_shape_m.midfielder | 9.91 | 12.45 | **11.18** |
| attacking.bbox_area_m2 | 1871.2 | 1874.5 | **1872.9** |
| attacking.bbox_depth_m | 41.45 | 40.36 | **40.90** |
| attacking.bbox_width_m | 44.04 | 44.96 | **44.50** |
| attacking.length_m | 41.45 | 40.36 | **40.90** |
| attacking.nearest_mate_mean_m | 12.13 | 12.06 | **12.10** |
| attacking.nearest_mate_p10_m | 6.40 | 5.77 | **6.08** |
| attacking.pct_of_open_play | 50.70 | 49.30 | **50** |
| attacking.stretch_m | 19.27 | 18.90 | **19.08** |
| attacking.width_m | 44.04 | 44.96 | **44.50** |
| defending.anchor_dist_m.defender | 17.32 | 16.42 | **16.87** |
| defending.anchor_dist_m.forward | 23.47 | 27.68 | **25.58** |
| defending.anchor_dist_m.goalkeeper | 2.43 | 2.54 | **2.48** |
| defending.anchor_dist_m.midfielder | 17.18 | 19.06 | **18.12** |
| defending.anchor_dist_shape_m.defender | 14.70 | 14.95 | **14.83** |
| defending.anchor_dist_shape_m.forward | 15.86 | 19.39 | **17.63** |
| defending.anchor_dist_shape_m.midfielder | 9.36 | 11.43 | **10.39** |
| defending.bbox_area_m2 | 1462.2 | 1448.5 | **1455.4** |
| defending.bbox_depth_m | 37.52 | 35.78 | **36.65** |
| defending.bbox_width_m | 37.44 | 38.54 | **37.99** |
| defending.length_m | 37.52 | 35.78 | **36.65** |
| defending.line_x_std_m | 5.29 | 5.29 | **5.29** |
| defending.line_x_variance_m2 | 51.65 | 48.63 | **50.14** |
| defending.nearest_mate_mean_m | 10.76 | 10.66 | **10.71** |
| defending.nearest_mate_p10_m | 6.18 | 5.52 | **5.85** |
| defending.pct_of_open_play | 49.30 | 50.70 | **50** |
| defending.pct_outfield_behind_ball | 74.59 | 63.69 | **69.14** |
| defending.stretch_m | 16.76 | 16.37 | **16.57** |
| defending.swarm2_pct | 0.12 | 0.29 | **0.20** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.44 | 38.54 | **37.99** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 29.00 | 25.00 | **27.00** |
| counterpress_pct | 52.08 | 65.88 | **58.98** |
| forward_recovery_speed_mps_0_5s | 7.01 | 6.72 | **6.86** |
| forward_sprint_share_0_5s | 66.98 | 62.37 | **64.67** |
| forward_sprint_share_0_5s_7mps | 58.68 | 53.79 | **56.24** |
| forwards_staying_high_mean | 1.20 | 1.73 | **1.46** |
| in_shape_at_turnover_pct | 60.01 | 37.78 | **48.89** |
| mid_recovery_speed_mps_0_5s | 6.39 | 5.93 | **6.16** |
| mid_sprint_share_0_5s | 58.92 | 50.11 | **54.52** |
| mid_sprint_share_0_5s_7mps | 48.78 | 38.71 | **43.74** |
| outfield_stamina_end_permille | 899.1 | 892.6 | **895.8** |
| pct_outfield_behind_ball_at_3s | 76.95 | 62.90 | **69.93** |
| pct_outfield_behind_ball_at_6s | 83.74 | 74.45 | **79.10** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 8.62 | 19.62 | **14.12** |
| time_to_shape_s | 0.84 | 1.59 | **1.21** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 14.20 | 43.40 | **28.80** |
| time_to_shape_static_s | 0.39 | 1.01 | **0.70** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.79 | 16.55 | **18.67** |
| cluster_pct | 2.87 | 4.12 | **3.50** |
| depth_m | 40.89 | 38.99 | **39.94** |
| forward_options_mean | 0.37 | 0.74 | **0.56** |
| nearest_option_dist_m | 13.86 | 13.01 | **13.43** |
| open_options_mean | 2.90 | 3.70 | **3.30** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 58.94 | 65.73 | **62.33** |
| passes_completed_tracked | 108 | 131 | **119.5** |
| release_pass_completed_pct | 25 | 48.33 | **36.67** |
| releases_per_10min | 3.00 | 5.33 | **4.17** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0 | 0.67 | **0.33** |
| ticks_with_le1_option_pct | 31.57 | 20.35 | **25.96** |
| width_m | 43.55 | 44.61 | **44.08** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.76 | 10.05 | **9.91** |
| accel_gt10_pct | 33.94 | 35.17 | **34.56** |
| accel_mean_mps2 | 9.73 | 10.01 | **9.87** |
| class_time_pct.0 | 6.12 | 6.06 | **6.09** |
| class_time_pct.1 | 3.05 | 3.00 | **3.02** |
| class_time_pct.2 | 69.97 | 71.42 | **70.69** |
| class_time_pct.3 | 20.87 | 19.52 | **20.20** |
| dspeed_max_mps_per_tick | 6.89 | 6.90 | **6.90** |
| heading_change_p95_deg_per_tick_gt3mps | 3.74 | 3.74 | **3.74** |
| heading_change_pct.0_10 | 98.67 | 98.63 | **98.65** |
| heading_change_pct.10_45 | 1.32 | 1.37 | **1.35** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 5.86 | 6.56 | **6.21** |
| lateral_accel_mean_mps2 | 5.94 | 6.00 | **5.97** |
| reversals_per_player_min | 0.01 | 0.02 | **0.01** |
| side_flips_by_class.0_per_player_min | 89.81 | 101.3 | **95.55** |
| side_flips_by_class.0_share_pct | 37.49 | 38.49 | **37.99** |
| side_flips_by_class.1_per_player_min | 30.45 | 30.41 | **30.43** |
| side_flips_by_class.1_share_pct | 6.33 | 5.70 | **6.02** |
| side_flips_by_class.2_per_player_min | 9.46 | 10.28 | **9.87** |
| side_flips_by_class.2_share_pct | 45.11 | 46.15 | **45.63** |
| side_flips_by_class.3_per_player_min | 7.78 | 7.89 | **7.84** |
| side_flips_by_class.3_share_pct | 11.07 | 9.65 | **10.36** |
| side_flips_cause.desired_per_player_min | 5.47 | 6.51 | **5.99** |
| side_flips_cause.filter_per_player_min | 7.71 | 7.81 | **7.76** |
| side_flips_cause.limiter_per_player_min | 0.80 | 0.77 | **0.78** |
| side_flips_cause.sampler_per_player_min | 0.69 | 0.85 | **0.77** |
| side_flips_per_player_min | 14.67 | 15.93 | **15.30** |
| side_flips_schmitt_per_player_min | 34.00 | 33.95 | **33.98** |
| side_flips_speed_ge3_per_player_min | 16.69 | 17.56 | **17.13** |
| side_flips_speed_lt3_per_player_min | 8.85 | 10.81 | **9.83** |
| speed_oscillation_pct | 3.53 | 3.69 | **3.61** |
| turn_rate_mean_deg_per_s | 79.73 | 79.28 | **79.50** |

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
| correction_vel_corrected_p99_mps | 12.33 | 12.56 | **12.45** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 13.24 | 12.96 | **13.10** |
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
| cruise_over72_pct | 36.99 | 39.82 | **38.40** |
| dual_chaser_pct_of_loose | 15.00 | 18.46 | **16.73** |
| dual_chaser_ticks_per_min | 334.8 | 412.1 | **373.4** |
| engagers3_pct_of_carrier_ticks | 0 | 0.03 | **0.02** |
| engagers3_ticks_per_min | 0 | 0.23 | **0.12** |
| mark_steal_per_defender_min | 0.21 | 0.16 | **0.19** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 25 | 23.33 | **24.17** |
| headers_clear | 1 | 2 | **1.50** |
| headers_pass | 21 | 19 | **20** |
| headers_shot | 3 | 2.33 | **2.67** |
| jumps_gk | 1.33 | 2 | **1.67** |
| jumps_outfield | 51.33 | 53 | **52.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.90 | 36.65 | 31-46 |
| width_m | 44.50 | 37.99 | 35-48 |
| stretch_m | 19.08 (outside) | 16.57 (outside) | 7-16 |
| nearest_mate_mean_m | 12.10 | 10.71 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.08 | 5.85 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 world_class vs professional (10 min x 3 seeds from 10)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 10 --minutes 10 --home-difficulty world_class --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 10 | `369a2c3fea539d05` | |
| 11 | `c3928794fd3d6316` | |
| 12 | `6821aeeb577b78b6` | |

Match meta (mean over seeds): goals_total = 2, open_play_minutes = 10, open_play_pct_of_ticks = 96.78, shots_total = 9.67, ticks_simulated = 37201

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 2 | 1.33 | **1.67** |
| goals | 1.67 | 0.33 | **1** |
| offsides | 0.33 | 0.67 | **0.50** |
| passes_completed_pct | 76.91 | 79.59 | **78.25** |
| possession_pct | 46.02 | 53.98 | **50** |
| shots | 4.67 | 5 | **4.83** |
| shots_on_target | 3 | 1.33 | **2.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 4.67 | 5 | **4.83** |
| goals_per_shot | 0.58 | 0.03 | **0.30** |
| mean_distance_m | 10.71 | 15.14 | **12.93** |
| outside_box_pct | 0 | 22.73 | **11.36** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 4.67 | 5 | **4.83** |
| sot_pct | 76.67 | 12.12 | **44.39** |
| xg | 1.01 | 0.83 | **0.92** |
| xg_per_10min | 1.01 | 0.83 | **0.92** |
| xg_per_shot | 0.28 | 0.15 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 161 | 162 | **161.5** |
| clearances_per_10min | 6 | 3.67 | **4.83** |
| completion.ground_pct | 86.51 | 90.93 | **88.72** |
| completion.lofted_pct | 34.81 | 40.33 | **37.57** |
| completion.switch_pct | 50 | 66.67 | **58.33** |
| completion.through_pct | 84.63 | 89.48 | **87.05** |
| completion_pct | 73.70 | 76.67 | **75.18** |
| forward_share_pct | 58.76 | 59.52 | **59.14** |
| ground_share_pct | 44.55 | 38.28 | **41.41** |
| intercepted_pct | 22.19 | 20.24 | **21.21** |
| lofted_share_pct | 23.73 | 27.20 | **25.47** |
| mean_length_m | 15.76 | 16.17 | **15.97** |
| restart_passes_per_10min | 5.67 | 9 | **7.33** |
| switch_share_pct | 0.40 | 0.62 | **0.51** |
| through_share_pct | 31.72 | 34.52 | **33.12** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 28 | 28 | **28** |
| interceptions_per_10min | 32.67 | 35.67 | **34.17** |
| tackle_attempts_per_10min | 31.33 | 14.67 | **23** |
| tackle_success_pct | 63.70 | 58.66 | **61.18** |
| tackles_won_per_10min | 20 | 8.67 | **14.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.29 | **0.31** |
| closing_down_median_s | 0.07 | 0.01 | **0.04** |
| closing_down_unpressed_pct | 48.49 | 53.56 | **51.02** |
| pressure_share_pct | 33.11 | 30.29 | **31.70** |
| receptions_per_10min | 179.7 | 176 | **177.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 4.76 | 0 | **2.38** |
| goals_within_10s_per_10min | 0.33 | 0 | **0.17** |
| high_turnovers_won_per_10min | 8 | 16 | **12** |
| shot_pct_of_high_turnovers | 20.63 | 12.56 | **16.60** |
| shots_within_10s_per_10min | 2.33 | 2 | **2.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 1 | **0.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 2 | 1.33 | **1.67** |
| fouls.challenge_per_10min | 1.67 | 1 | **1.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.33 | **0.17** |
| fouls.impeding_per_10min | 0.33 | 0 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 2 | 1.33 | **1.67** |
| fouls_per_yellow | 1.50 | NaN | **1.50** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.33 | 0 | **0.17** |
| penalties_conceded | 0 | 0.33 | **0.17** |
| red_cards | 0.33 | 0 | **0.17** |
| red_cards_per_10min | 0.33 | 0 | **0.17** |
| yellow_cards | 1.33 | 0 | **0.67** |
| yellow_cards_per_10min | 1.33 | 0 | **0.67** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 10.33 | 21.67 | **16** |
| controlled_player_episodes_per_10min | 97 | 101 | **99** |
| episodes_per_10min | 139.7 | 139.7 | **139.7** |
| initiated_per_10min | 77.67 | 62 | **69.83** |
| off_ball_episodes_per_10min | 107.7 | 107.7 | **107.7** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 12.50 | 60 | **36.25** |
| catches | 0.33 | 1 | **0.67** |
| claims_non_save | 0 | 0.33 | **0.17** |
| dive.count | 2.33 | 2.67 | **2.50** |
| dive.down_max_ticks | 27 | 33.33 | **30.17** |
| dive.down_mean_ticks | 20.07 | 30.33 | **25.20** |
| dive.duration_max_ticks | 40.33 | 50.33 | **45.33** |
| dive.duration_mean_ticks | 32.47 | 47.50 | **39.98** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.67 | **0.33** |
| dive.in_goal_scored_pct | 0 | 22.22 | **11.11** |
| dive.live_ball_down.airborne_ticks_per_10min | 22.67 | 39 | **30.83** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 25.33 | 40.67 | **33** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 4.33 | 6.33 | **5.33** |
| dive.live_ball_down_ticks | 29.67 | 47 | **38.33** |
| dive.live_ball_down_ticks_per_10min | 29.67 | 47 | **38.33** |
| dive.per_10min | 2.33 | 2.67 | **2.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 50.53 | 88.67 | **69.60** |
| excursion_mean_s | 0.85 | 1.21 | **1.03** |
| excursions_gt1s_per_10min | 1.33 | 2.33 | **1.83** |
| gathers | 0.33 | 1.33 | **0.83** |
| goals_conceded | 0.33 | 1.67 | **1** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 0.67 | **0.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.47 | 1.54 | **1.01** |
| hands.hold_mean_s | 1.42 | 1.69 | **1.55** |
| hands.holds | 0.33 | 1.33 | **0.83** |
| line_dist_at_conceded_shot_mean_m | 1.45 | 2.15 | **1.80** |
| line_dist_max_m | 7.64 | 7.70 | **7.67** |
| line_dist_mean_m | 4.48 | 4.64 | **4.56** |
| parries | 1.33 | 0.67 | **1** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.78 | 0.65 | **0.72** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 5.33 | 3.33 | **4.33** |
| rush_per_10min | 5.33 | 3.33 | **4.33** |
| saves | 1.67 | 1.67 | **1.67** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.14 | 21.48 | **19.81** |
| attacking.anchor_dist_m.forward | 26.79 | 23.10 | **24.94** |
| attacking.anchor_dist_m.goalkeeper | 2.23 | 2.24 | **2.24** |
| attacking.anchor_dist_m.midfielder | 17.04 | 17.38 | **17.21** |
| attacking.anchor_dist_shape_m.defender | 15.54 | 15.30 | **15.42** |
| attacking.anchor_dist_shape_m.forward | 20.06 | 18.84 | **19.45** |
| attacking.anchor_dist_shape_m.midfielder | 10.36 | 10.73 | **10.55** |
| attacking.bbox_area_m2 | 1709.1 | 1901.1 | **1805.1** |
| attacking.bbox_depth_m | 38.75 | 40.53 | **39.64** |
| attacking.bbox_width_m | 42.86 | 45.51 | **44.18** |
| attacking.length_m | 38.75 | 40.53 | **39.64** |
| attacking.nearest_mate_mean_m | 11.73 | 12.13 | **11.93** |
| attacking.nearest_mate_p10_m | 5.73 | 6.15 | **5.94** |
| attacking.pct_of_open_play | 49.58 | 50.42 | **50** |
| attacking.stretch_m | 18.25 | 19.19 | **18.72** |
| attacking.width_m | 42.86 | 45.51 | **44.18** |
| defending.anchor_dist_m.defender | 16.41 | 19.63 | **18.02** |
| defending.anchor_dist_m.forward | 29.48 | 24.99 | **27.23** |
| defending.anchor_dist_m.goalkeeper | 2.51 | 2.45 | **2.48** |
| defending.anchor_dist_m.midfielder | 17.39 | 17.37 | **17.38** |
| defending.anchor_dist_shape_m.defender | 16.03 | 15.81 | **15.92** |
| defending.anchor_dist_shape_m.forward | 20.92 | 19.38 | **20.15** |
| defending.anchor_dist_shape_m.midfielder | 10.18 | 10.34 | **10.26** |
| defending.bbox_area_m2 | 1324.7 | 1444.8 | **1384.8** |
| defending.bbox_depth_m | 34.65 | 36.04 | **35.35** |
| defending.bbox_width_m | 36.69 | 38.24 | **37.46** |
| defending.length_m | 34.65 | 36.04 | **35.35** |
| defending.line_x_std_m | 4.53 | 5.35 | **4.94** |
| defending.line_x_variance_m2 | 38.87 | 50.32 | **44.60** |
| defending.nearest_mate_mean_m | 10.27 | 10.56 | **10.42** |
| defending.nearest_mate_p10_m | 5.43 | 5.85 | **5.64** |
| defending.pct_of_open_play | 50.42 | 49.58 | **50** |
| defending.pct_outfield_behind_ball | 69.93 | 71.79 | **70.86** |
| defending.stretch_m | 15.92 | 16.59 | **16.26** |
| defending.swarm2_pct | 4.34 | 0.05 | **2.20** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 36.69 | 38.24 | **37.46** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 29 | 31.67 | **30.33** |
| counterpress_pct | 55.90 | 57.67 | **56.79** |
| forward_recovery_speed_mps_0_5s | 6.69 | 6.84 | **6.76** |
| forward_sprint_share_0_5s | 61.01 | 64.77 | **62.89** |
| forward_sprint_share_0_5s_7mps | 52.46 | 54.93 | **53.70** |
| forwards_staying_high_mean | 1.65 | 1.38 | **1.52** |
| in_shape_at_turnover_pct | 54.03 | 66.37 | **60.20** |
| mid_recovery_speed_mps_0_5s | 6.06 | 6.25 | **6.15** |
| mid_sprint_share_0_5s | 53.54 | 56.05 | **54.80** |
| mid_sprint_share_0_5s_7mps | 41.64 | 45.27 | **43.45** |
| outfield_stamina_end_permille | 892.2 | 892.4 | **892.3** |
| pct_outfield_behind_ball_at_3s | 73.53 | 78.03 | **75.78** |
| pct_outfield_behind_ball_at_6s | 69.68 | 79.41 | **74.54** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 18.24 | 9.02 | **13.63** |
| time_to_shape_s | 1.19 | 0.67 | **0.93** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 24.95 | 16.06 | **20.50** |
| time_to_shape_static_s | 0.85 | 0.54 | **0.70** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 16.37 | 18.96 | **17.67** |
| cluster_pct | 4.17 | 4.35 | **4.26** |
| depth_m | 38.52 | 39.62 | **39.07** |
| forward_options_mean | 0.56 | 0.53 | **0.55** |
| nearest_option_dist_m | 13.22 | 12.62 | **12.92** |
| open_options_mean | 3.20 | 3.09 | **3.14** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 66.70 | 64.23 | **65.47** |
| passes_completed_tracked | 119.7 | 123 | **121.3** |
| release_pass_completed_pct | 37.04 | 42.06 | **39.55** |
| releases_per_10min | 6.33 | 4.67 | **5.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1.33 | 2.33 | **1.83** |
| ticks_with_le1_option_pct | 27.19 | 32.56 | **29.88** |
| width_m | 42.72 | 44.81 | **43.77** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.49 | 10.22 | **10.35** |
| accel_gt10_pct | 37.33 | 36.13 | **36.73** |
| accel_mean_mps2 | 10.47 | 10.18 | **10.32** |
| class_time_pct.0 | 6.40 | 6.39 | **6.39** |
| class_time_pct.1 | 3.54 | 2.82 | **3.18** |
| class_time_pct.2 | 71.01 | 71.14 | **71.07** |
| class_time_pct.3 | 19.06 | 19.65 | **19.36** |
| dspeed_max_mps_per_tick | 6.67 | 6.60 | **6.63** |
| heading_change_p95_deg_per_tick_gt3mps | 3.87 | 3.80 | **3.84** |
| heading_change_pct.0_10 | 98.58 | 98.61 | **98.59** |
| heading_change_pct.10_45 | 1.41 | 1.39 | **1.40** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.71 | 6.50 | **6.60** |
| lateral_accel_mean_mps2 | 6.30 | 6.23 | **6.26** |
| reversals_per_player_min | 0.00 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 94.64 | 98.29 | **96.47** |
| side_flips_by_class.0_share_pct | 37.06 | 38.17 | **37.61** |
| side_flips_by_class.1_per_player_min | 32.47 | 32.93 | **32.70** |
| side_flips_by_class.1_share_pct | 7.01 | 5.65 | **6.33** |
| side_flips_by_class.2_per_player_min | 10.66 | 10.54 | **10.60** |
| side_flips_by_class.2_share_pct | 46.20 | 45.56 | **45.88** |
| side_flips_by_class.3_per_player_min | 8.36 | 8.88 | **8.62** |
| side_flips_by_class.3_share_pct | 9.74 | 10.63 | **10.18** |
| side_flips_cause.desired_per_player_min | 6.34 | 6.14 | **6.24** |
| side_flips_cause.filter_per_player_min | 8.36 | 8.58 | **8.47** |
| side_flips_cause.limiter_per_player_min | 0.84 | 0.88 | **0.86** |
| side_flips_cause.sampler_per_player_min | 0.82 | 0.87 | **0.85** |
| side_flips_per_player_min | 16.37 | 16.46 | **16.42** |
| side_flips_schmitt_per_player_min | 35.74 | 34.34 | **35.04** |
| side_flips_speed_ge3_per_player_min | 18.37 | 18.39 | **18.38** |
| side_flips_speed_lt3_per_player_min | 10.09 | 10.18 | **10.14** |
| speed_oscillation_pct | 3.66 | 3.58 | **3.62** |
| turn_rate_mean_deg_per_s | 83.41 | 80.71 | **82.06** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.03 | 0.03 | **0.03** |
| any.events_per_min | 0.10 | 0.10 | **0.10** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.13 | 0.13 | **0.13** |
| any.ticks_per_min | 0.13 | 0.13 | **0.13** |
| correction_vel_corrected_p50_mps | 0.32 | 0.33 | **0.33** |
| correction_vel_corrected_p99_mps | 12.07 | 12.56 | **12.32** |
| correction_vel_corrected_pct | 0.07 | 0.07 | **0.07** |
| correction_vel_max_mps | 12.64 | 13.77 | **13.21** |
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
| teammate.events_per_min | 0 | 0.10 | **0.05** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.13 | **0.07** |
| teammate.ticks_per_min | 0 | 0.13 | **0.07** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.33 | 7.33 | **7.33** |
| depth.mean_cm | 9.92 | 9.92 | **9.92** |
| depth.restart_onset_episodes_per_10min | 1 | 1 | **1** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.67 | 0.67 | **0.67** |
| depth.ticks_gt5cm_per_10min | 1 | 1 | **1** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 37.79 | 40.15 | **38.97** |
| dual_chaser_pct_of_loose | 17.19 | 15.29 | **16.24** |
| dual_chaser_ticks_per_min | 397.3 | 353.4 | **375.4** |
| engagers3_pct_of_carrier_ticks | 0.12 | 0 | **0.06** |
| engagers3_ticks_per_min | 0.73 | 0 | **0.37** |
| mark_steal_per_defender_min | 0.23 | 0.10 | **0.17** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 27.67 | 22 | **24.83** |
| headers_clear | 2 | 0.33 | **1.17** |
| headers_pass | 24 | 18.67 | **21.33** |
| headers_shot | 1.67 | 3 | **2.33** |
| jumps_gk | 2.33 | 3 | **2.67** |
| jumps_outfield | 57.33 | 55 | **56.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.64 | 35.35 | 31-46 |
| width_m | 44.18 | 37.46 | 35-48 |
| stretch_m | 18.72 (outside) | 16.26 (outside) | 7-16 |
| nearest_mate_mean_m | 11.93 | 10.42 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.94 | 5.64 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 professional vs world_class (10 min x 3 seeds from 10)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 10 --minutes 10 --home-difficulty professional --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 10 | `25ecfb6221a1f1e8` | |
| 11 | `013aca5755627c23` | |
| 12 | `e4f05fc0d60af78b` | |

Match meta (mean over seeds): goals_total = 1.33, open_play_minutes = 10, open_play_pct_of_ticks = 97.71, shots_total = 5, ticks_simulated = 36845.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 1.67 | **1.50** |
| goals | 0.33 | 1 | **0.67** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 80.86 | 76.99 | **78.92** |
| possession_pct | 51.49 | 48.51 | **50** |
| shots | 1.33 | 3.67 | **2.50** |
| shots_on_target | 0.33 | 1 | **0.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 1.33 | 3.67 | **2.50** |
| goals_per_shot | 0.17 | 0.28 | **0.22** |
| mean_distance_m | 13.53 | 10.04 | **11.79** |
| outside_box_pct | 0 | 0 | **0** |
| penalties | 0 | 0 | **0** |
| per_10min | 1.33 | 3.67 | **2.50** |
| sot_pct | 16.67 | 27.78 | **22.22** |
| xg | 0.29 | 1.06 | **0.67** |
| xg_per_10min | 0.29 | 1.06 | **0.67** |
| xg_per_shot | 0.22 | 0.28 | **0.25** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 159.3 | 175 | **167.2** |
| clearances_per_10min | 4 | 3.67 | **3.83** |
| completion.ground_pct | 92.29 | 89.72 | **91.00** |
| completion.lofted_pct | 31.64 | 27.53 | **29.58** |
| completion.switch_pct | 50 | 75 | **62.50** |
| completion.through_pct | 89.23 | 90.33 | **89.78** |
| completion_pct | 75.16 | 73.52 | **74.34** |
| forward_share_pct | 60.84 | 65.58 | **63.21** |
| ground_share_pct | 39.89 | 39.03 | **39.46** |
| intercepted_pct | 22.56 | 22.48 | **22.52** |
| lofted_share_pct | 26.54 | 26.25 | **26.40** |
| mean_length_m | 16.02 | 16.12 | **16.07** |
| restart_passes_per_10min | 7.67 | 3.33 | **5.50** |
| switch_share_pct | 0.42 | 0.57 | **0.50** |
| through_share_pct | 33.58 | 34.72 | **34.15** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 31 | 26.33 | **28.67** |
| interceptions_per_10min | 39.33 | 35.67 | **37.50** |
| tackle_attempts_per_10min | 13.33 | 25 | **19.17** |
| tackle_success_pct | 53.70 | 74.65 | **64.17** |
| tackles_won_per_10min | 7.33 | 18.67 | **13** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.41 | **0.37** |
| closing_down_median_s | 0.02 | 0.10 | **0.06** |
| closing_down_unpressed_pct | 56.65 | 49.65 | **53.15** |
| pressure_share_pct | 27.22 | 25.54 | **26.38** |
| receptions_per_10min | 186.3 | 177.3 | **181.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 4.79 | **2.39** |
| goals_within_10s_per_10min | 0 | 0.67 | **0.33** |
| high_turnovers_won_per_10min | 8.67 | 11.67 | **10.17** |
| shot_pct_of_high_turnovers | 7.41 | 21.68 | **14.55** |
| shots_within_10s_per_10min | 0.67 | 2.67 | **1.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.33 | 0.67 | **1** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 1.67 | **1.50** |
| fouls.challenge_per_10min | 1 | 0.67 | **0.83** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 1 | **0.67** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 1.67 | **1.50** |
| fouls_per_yellow | NaN | 2 | **2** |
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
| carrier_episodes_per_10min | 15 | 10.33 | **12.67** |
| controlled_player_episodes_per_10min | 110.7 | 105 | **107.8** |
| episodes_per_10min | 142.7 | 142.7 | **142.7** |
| initiated_per_10min | 70.67 | 72 | **71.33** |
| off_ball_episodes_per_10min | 117.3 | 117.3 | **117.3** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 100 | NaN | **100** |
| catches | 0.33 | 0 | **0.17** |
| claims_non_save | 0.33 | 0.33 | **0.33** |
| dive.count | 1 | 0.33 | **0.67** |
| dive.down_max_ticks | 17.33 | 12.67 | **15** |
| dive.down_mean_ticks | 18.25 | 38 | **28.12** |
| dive.duration_max_ticks | 25.33 | 18 | **21.67** |
| dive.duration_mean_ticks | 26.25 | 54 | **40.12** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 0 | 0 | **0** |
| dive.live_ball_down.airborne_ticks_per_10min | 8.67 | 0 | **4.33** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 9 | 0 | **4.50** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 0.67 | 0 | **0.33** |
| dive.live_ball_down_ticks | 9.67 | 0 | **4.83** |
| dive.live_ball_down_ticks_per_10min | 9.67 | 0 | **4.83** |
| dive.per_10min | 1 | 0.33 | **0.67** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 49.75 | 108 | **78.88** |
| excursion_mean_s | 0.86 | 0.60 | **0.73** |
| excursions_gt1s_per_10min | 1 | 0.33 | **0.67** |
| gathers | 0.67 | 0.33 | **0.50** |
| goals_conceded | 1 | 0.33 | **0.67** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 0.33 | **0.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.17 | 0.09 | **0.13** |
| hands.hold_mean_s | 0.33 | 0.27 | **0.30** |
| hands.holds | 0.67 | 0.33 | **0.50** |
| line_dist_at_conceded_shot_mean_m | 2.74 | 1.45 | **2.09** |
| line_dist_max_m | 7.39 | 6.99 | **7.19** |
| line_dist_mean_m | 4.62 | 4.66 | **4.64** |
| parries | 0 | 0 | **0** |
| pct_outside_6yd | 0.47 | 0.34 | **0.40** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 3.67 | 3 | **3.33** |
| rush_per_10min | 3.67 | 3 | **3.33** |
| saves | 0.33 | 0 | **0.17** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 16.67 | 18.11 | **17.39** |
| attacking.anchor_dist_m.forward | 21.28 | 21.04 | **21.16** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.26 | **2.25** |
| attacking.anchor_dist_m.midfielder | 15.26 | 15.79 | **15.53** |
| attacking.anchor_dist_shape_m.defender | 13.96 | 14.44 | **14.20** |
| attacking.anchor_dist_shape_m.forward | 16.48 | 16.17 | **16.33** |
| attacking.anchor_dist_shape_m.midfielder | 9.97 | 10.17 | **10.07** |
| attacking.bbox_area_m2 | 1753.8 | 1761.9 | **1757.9** |
| attacking.bbox_depth_m | 39.25 | 37.97 | **38.61** |
| attacking.bbox_width_m | 43.63 | 45.04 | **44.34** |
| attacking.length_m | 39.25 | 37.97 | **38.61** |
| attacking.nearest_mate_mean_m | 11.70 | 11.83 | **11.76** |
| attacking.nearest_mate_p10_m | 5.94 | 6.00 | **5.97** |
| attacking.pct_of_open_play | 49.02 | 50.98 | **50** |
| attacking.stretch_m | 18.55 | 18.50 | **18.52** |
| attacking.width_m | 43.63 | 45.04 | **44.34** |
| defending.anchor_dist_m.defender | 15.89 | 16.52 | **16.21** |
| defending.anchor_dist_m.forward | 24.59 | 22.31 | **23.45** |
| defending.anchor_dist_m.goalkeeper | 2.43 | 2.45 | **2.44** |
| defending.anchor_dist_m.midfielder | 16.06 | 15.52 | **15.79** |
| defending.anchor_dist_shape_m.defender | 14.71 | 14.92 | **14.82** |
| defending.anchor_dist_shape_m.forward | 17.96 | 16.66 | **17.31** |
| defending.anchor_dist_shape_m.midfielder | 9.65 | 9.87 | **9.76** |
| defending.bbox_area_m2 | 1385.3 | 1440.6 | **1413.0** |
| defending.bbox_depth_m | 35.65 | 35.70 | **35.68** |
| defending.bbox_width_m | 37.53 | 38.69 | **38.11** |
| defending.length_m | 35.65 | 35.70 | **35.68** |
| defending.line_x_std_m | 4.95 | 5.15 | **5.05** |
| defending.line_x_variance_m2 | 42.94 | 45.78 | **44.36** |
| defending.nearest_mate_mean_m | 10.51 | 10.71 | **10.61** |
| defending.nearest_mate_p10_m | 6.10 | 5.87 | **5.98** |
| defending.pct_of_open_play | 50.98 | 49.02 | **50** |
| defending.pct_outfield_behind_ball | 71.71 | 69.04 | **70.38** |
| defending.stretch_m | 16.35 | 16.48 | **16.41** |
| defending.swarm2_pct | 0.06 | 2.38 | **1.22** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.53 | 38.69 | **38.11** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 33.67 | 25.33 | **29.50** |
| counterpress_pct | 58.41 | 67.14 | **62.78** |
| forward_recovery_speed_mps_0_5s | 6.84 | 6.82 | **6.83** |
| forward_sprint_share_0_5s | 65.10 | 63.79 | **64.45** |
| forward_sprint_share_0_5s_7mps | 55.64 | 55.49 | **55.56** |
| forwards_staying_high_mean | 1.41 | 1.48 | **1.44** |
| in_shape_at_turnover_pct | 69.61 | 59.38 | **64.50** |
| mid_recovery_speed_mps_0_5s | 6.22 | 6.14 | **6.18** |
| mid_sprint_share_0_5s | 56.47 | 53.71 | **55.09** |
| mid_sprint_share_0_5s_7mps | 44.66 | 42.29 | **43.47** |
| outfield_stamina_end_permille | 874.4 | 871.5 | **873.0** |
| pct_outfield_behind_ball_at_3s | 73.56 | 72.08 | **72.82** |
| pct_outfield_behind_ball_at_6s | 80.28 | 76.03 | **78.15** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 8.77 | 17.51 | **13.14** |
| time_to_shape_s | 0.56 | 0.83 | **0.70** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 17.87 | 23.54 | **20.71** |
| time_to_shape_static_s | 0.45 | 0.58 | **0.52** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.37 | 17.36 | **17.86** |
| cluster_pct | 3.01 | 5.26 | **4.13** |
| depth_m | 38.55 | 36.16 | **37.36** |
| forward_options_mean | 0.49 | 0.59 | **0.54** |
| nearest_option_dist_m | 13.18 | 12.90 | **13.04** |
| open_options_mean | 3.35 | 3.69 | **3.52** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 65.49 | 67.32 | **66.41** |
| passes_completed_tracked | 121 | 130.3 | **125.7** |
| release_pass_completed_pct | 26.67 | 16.67 | **21.67** |
| releases_per_10min | 5.67 | 4.33 | **5** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0 | 0.67 | **0.33** |
| ticks_with_le1_option_pct | 23.90 | 23.65 | **23.77** |
| width_m | 43.09 | 44.21 | **43.65** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.14 | 10.16 | **10.15** |
| accel_gt10_pct | 35.77 | 35.96 | **35.87** |
| accel_mean_mps2 | 10.10 | 10.14 | **10.12** |
| class_time_pct.0 | 6.27 | 6.46 | **6.36** |
| class_time_pct.1 | 2.93 | 3.09 | **3.01** |
| class_time_pct.2 | 71.60 | 71.75 | **71.68** |
| class_time_pct.3 | 19.20 | 18.70 | **18.95** |
| dspeed_max_mps_per_tick | 6.51 | 6.68 | **6.59** |
| heading_change_p95_deg_per_tick_gt3mps | 3.82 | 3.83 | **3.83** |
| heading_change_pct.0_10 | 98.68 | 98.63 | **98.66** |
| heading_change_pct.10_45 | 1.31 | 1.36 | **1.34** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.30 | 6.45 | **6.38** |
| lateral_accel_mean_mps2 | 6.21 | 6.22 | **6.21** |
| reversals_per_player_min | 0.02 | 0.00 | **0.01** |
| side_flips_by_class.0_per_player_min | 96.94 | 100.6 | **98.77** |
| side_flips_by_class.0_share_pct | 38.55 | 39.72 | **39.13** |
| side_flips_by_class.1_per_player_min | 32.11 | 30.82 | **31.46** |
| side_flips_by_class.1_share_pct | 6.00 | 5.80 | **5.90** |
| side_flips_by_class.2_per_player_min | 9.97 | 10.00 | **9.98** |
| side_flips_by_class.2_share_pct | 45.35 | 43.81 | **44.58** |
| side_flips_by_class.3_per_player_min | 8.29 | 9.34 | **8.81** |
| side_flips_by_class.3_share_pct | 10.10 | 10.67 | **10.39** |
| side_flips_cause.desired_per_player_min | 6.11 | 6.27 | **6.19** |
| side_flips_cause.filter_per_player_min | 8.05 | 8.39 | **8.22** |
| side_flips_cause.limiter_per_player_min | 0.86 | 0.91 | **0.89** |
| side_flips_cause.sampler_per_player_min | 0.74 | 0.81 | **0.77** |
| side_flips_per_player_min | 15.77 | 16.37 | **16.07** |
| side_flips_schmitt_per_player_min | 35.61 | 35.22 | **35.42** |
| side_flips_speed_ge3_per_player_min | 17.32 | 18.20 | **17.76** |
| side_flips_speed_lt3_per_player_min | 10.39 | 9.96 | **10.17** |
| speed_oscillation_pct | 3.51 | 3.63 | **3.57** |
| turn_rate_mean_deg_per_s | 80.95 | 80.50 | **80.72** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.15 | 0.15 | **0.15** |
| any.depth_mean_m | 0.07 | 0.07 | **0.07** |
| any.events_per_min | 0.17 | 0.17 | **0.17** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.20 | 0.20 | **0.20** |
| any.ticks_per_min | 0.23 | 0.23 | **0.23** |
| correction_vel_corrected_p50_mps | 0.30 | 0.32 | **0.31** |
| correction_vel_corrected_p99_mps | 12.36 | 11.53 | **11.95** |
| correction_vel_corrected_pct | 0.07 | 0.07 | **0.07** |
| correction_vel_max_mps | 13.45 | 13.27 | **13.36** |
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
| teammate.depth_max_m | 0 | 0.15 | **0.07** |
| teammate.depth_mean_m | 0 | 0.07 | **0.03** |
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
| depth.max_cm | 14.67 | 14.67 | **14.67** |
| depth.mean_cm | 9.75 | 9.75 | **9.75** |
| depth.restart_onset_episodes_per_10min | 1.67 | 1.67 | **1.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1 | 1 | **1** |
| depth.ticks_gt5cm_per_10min | 1.67 | 1.67 | **1.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 39.24 | 41.80 | **40.52** |
| dual_chaser_pct_of_loose | 14.20 | 16.51 | **15.35** |
| dual_chaser_ticks_per_min | 328.3 | 381.9 | **355.1** |
| engagers3_pct_of_carrier_ticks | 0.02 | 0.08 | **0.05** |
| engagers3_ticks_per_min | 0.10 | 0.53 | **0.32** |
| mark_steal_per_defender_min | 0.11 | 0.26 | **0.18** |
| max_simultaneous_chasers | 3.67 | 4 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 31 | 23.67 | **27.33** |
| headers_clear | 0.67 | 0.67 | **0.67** |
| headers_pass | 29.67 | 22 | **25.83** |
| headers_shot | 0.67 | 1 | **0.83** |
| jumps_gk | 1 | 0.67 | **0.83** |
| jumps_outfield | 59 | 61.33 | **60.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 38.61 | 35.68 | 31-46 |
| width_m | 44.34 | 38.11 | 35-48 |
| stretch_m | 18.52 (outside) | 16.41 (outside) | 7-16 |
| nearest_mate_mean_m | 11.76 | 10.61 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.97 | 5.98 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 legendary vs world_class (10 min x 3 seeds from 10)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 10 --minutes 10 --home-difficulty legendary --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 10 | `d2e811f8cb833671` | |
| 11 | `8eebeae7960ca25f` | |
| 12 | `73d71075e3086858` | |

Match meta (mean over seeds): goals_total = 1.33, open_play_minutes = 10, open_play_pct_of_ticks = 97.53, shots_total = 7.33, ticks_simulated = 36927

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 3.33 | 2 | **2.67** |
| goals | 1 | 0.33 | **0.67** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 80.86 | 80.52 | **80.69** |
| possession_pct | 52.35 | 47.65 | **50** |
| shots | 5.33 | 2 | **3.67** |
| shots_on_target | 2.33 | 1.67 | **2** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5.33 | 2 | **3.67** |
| goals_per_shot | 0.09 | 0.10 | **0.10** |
| mean_distance_m | 14.12 | 11.70 | **12.91** |
| outside_box_pct | 0 | 0 | **0** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 5.33 | 2 | **3.67** |
| sot_pct | 59.09 | 50 | **54.55** |
| xg | 1.05 | 0.41 | **0.73** |
| xg_per_10min | 1.05 | 0.41 | **0.73** |
| xg_per_shot | 0.16 | 0.17 | **0.17** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 139 | 136.7 | **137.8** |
| clearances_per_10min | 2.33 | 1.67 | **2** |
| completion.ground_pct | 92.08 | 86.47 | **89.27** |
| completion.lofted_pct | 34.80 | 31.19 | **32.99** |
| completion.switch_pct | 100 | 33.33 | **66.67** |
| completion.through_pct | 93.25 | 90.17 | **91.71** |
| completion_pct | 77.19 | 75.81 | **76.50** |
| forward_share_pct | 59.02 | 61.56 | **60.29** |
| ground_share_pct | 42.44 | 42.50 | **42.47** |
| intercepted_pct | 17.27 | 18.73 | **18.00** |
| lofted_share_pct | 26.32 | 21.62 | **23.97** |
| mean_length_m | 16.56 | 16.58 | **16.57** |
| restart_passes_per_10min | 5 | 7.67 | **6.33** |
| switch_share_pct | 0.47 | 1.65 | **1.06** |
| through_share_pct | 31.23 | 35.88 | **33.56** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 17.67 | 17 | **17.33** |
| interceptions_per_10min | 26 | 23.67 | **24.83** |
| tackle_attempts_per_10min | 17 | 19 | **18** |
| tackle_success_pct | 73.06 | 62.24 | **67.65** |
| tackles_won_per_10min | 12.33 | 11.33 | **11.83** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.35 | 0.33 | **0.34** |
| closing_down_median_s | 0.11 | 0.03 | **0.07** |
| closing_down_unpressed_pct | 57.66 | 56.91 | **57.29** |
| pressure_share_pct | 23.61 | 29.21 | **26.41** |
| receptions_per_10min | 146 | 147.7 | **146.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 4.76 | 0 | **2.38** |
| goals_within_10s_per_10min | 0.33 | 0 | **0.17** |
| high_turnovers_won_per_10min | 5 | 9.33 | **7.17** |
| shot_pct_of_high_turnovers | 35.71 | 11.11 | **23.41** |
| shots_within_10s_per_10min | 2 | 1 | **1.50** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.67 | 3 | **2.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 3.33 | 2 | **2.67** |
| fouls.challenge_per_10min | 1.33 | 2 | **1.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0 | **0.17** |
| fouls.impeding_per_10min | 1.67 | 0 | **0.83** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 3.33 | 2 | **2.67** |
| fouls_per_yellow | 3.33 | NaN | **3.33** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0.33 | 0 | **0.17** |
| penalties_conceded | 0 | 0.33 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 1 | 0 | **0.50** |
| yellow_cards_per_10min | 1 | 0 | **0.50** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 13.33 | 15 | **14.17** |
| controlled_player_episodes_per_10min | 94.33 | 94.67 | **94.50** |
| episodes_per_10min | 126.3 | 126.3 | **126.3** |
| initiated_per_10min | 68 | 58.33 | **63.17** |
| off_ball_episodes_per_10min | 98 | 98 | **98** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 40 | 44.44 | **42.22** |
| catches | 0.67 | 0.67 | **0.67** |
| claims_non_save | 0.33 | 0 | **0.17** |
| dive.count | 2 | 3.33 | **2.67** |
| dive.down_max_ticks | 13.67 | 43.33 | **28.50** |
| dive.down_mean_ticks | 12 | 21.56 | **16.78** |
| dive.duration_max_ticks | 28.33 | 75 | **51.67** |
| dive.duration_mean_ticks | 29.20 | 45.22 | **37.21** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.67 | **0.33** |
| dive.in_goal_scored_pct | 6.67 | 0 | **3.33** |
| dive.live_ball_down.airborne_ticks_per_10min | 25 | 47.33 | **36.17** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 30.33 | 55.67 | **43** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 3 | 28.33 | **15.67** |
| dive.live_ball_down_ticks | 33.33 | 84 | **58.67** |
| dive.live_ball_down_ticks_per_10min | 33.33 | 84 | **58.67** |
| dive.per_10min | 2 | 3.33 | **2.67** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 63.80 | 84.44 | **74.12** |
| excursion_mean_s | 1.25 | 1.75 | **1.50** |
| excursions_gt1s_per_10min | 0.67 | 1.67 | **1.17** |
| gathers | 1 | 0.67 | **0.83** |
| goals_conceded | 0.33 | 1 | **0.67** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 0.33 | **0.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.67 | 1.48 | **1.07** |
| hands.hold_mean_s | 1.85 | 2.22 | **2.03** |
| hands.holds | 0.67 | 0.67 | **0.67** |
| line_dist_at_conceded_shot_mean_m | 1.73 | 0.82 | **1.27** |
| line_dist_max_m | 7.83 | 7.83 | **7.83** |
| line_dist_mean_m | 4.66 | 4.62 | **4.64** |
| parries | 1 | 1 | **1** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.37 | 0.50 | **0.44** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 2 | 2 | **2** |
| rush_per_10min | 2 | 2 | **2** |
| saves | 1.67 | 1.67 | **1.67** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.00 | 17.71 | **17.86** |
| attacking.anchor_dist_m.forward | 22.23 | 17.83 | **20.03** |
| attacking.anchor_dist_m.goalkeeper | 2.25 | 2.25 | **2.25** |
| attacking.anchor_dist_m.midfielder | 15.88 | 14.48 | **15.18** |
| attacking.anchor_dist_shape_m.defender | 14.98 | 14.64 | **14.81** |
| attacking.anchor_dist_shape_m.forward | 16.60 | 14.74 | **15.67** |
| attacking.anchor_dist_shape_m.midfielder | 10.50 | 10.44 | **10.47** |
| attacking.bbox_area_m2 | 1745.9 | 2106.3 | **1926.1** |
| attacking.bbox_depth_m | 39.49 | 43.02 | **41.25** |
| attacking.bbox_width_m | 43.13 | 47.03 | **45.08** |
| attacking.length_m | 39.49 | 43.02 | **41.25** |
| attacking.nearest_mate_mean_m | 11.60 | 12.71 | **12.16** |
| attacking.nearest_mate_p10_m | 5.10 | 5.75 | **5.43** |
| attacking.pct_of_open_play | 45.82 | 54.18 | **50** |
| attacking.stretch_m | 18.53 | 20.62 | **19.57** |
| attacking.width_m | 43.13 | 47.03 | **45.08** |
| defending.anchor_dist_m.defender | 14.94 | 19.03 | **16.99** |
| defending.anchor_dist_m.forward | 24.14 | 24.71 | **24.42** |
| defending.anchor_dist_m.goalkeeper | 2.46 | 2.51 | **2.48** |
| defending.anchor_dist_m.midfielder | 13.35 | 15.64 | **14.50** |
| defending.anchor_dist_shape_m.defender | 14.36 | 16.90 | **15.63** |
| defending.anchor_dist_shape_m.forward | 19.04 | 18.78 | **18.91** |
| defending.anchor_dist_shape_m.midfielder | 8.89 | 10.16 | **9.52** |
| defending.bbox_area_m2 | 1347.6 | 1537.6 | **1442.6** |
| defending.bbox_depth_m | 36.18 | 36.77 | **36.47** |
| defending.bbox_width_m | 36.20 | 39.51 | **37.85** |
| defending.length_m | 36.18 | 36.77 | **36.47** |
| defending.line_x_std_m | 4.73 | 6.22 | **5.47** |
| defending.line_x_variance_m2 | 39.48 | 68.22 | **53.85** |
| defending.nearest_mate_mean_m | 10.43 | 11.06 | **10.75** |
| defending.nearest_mate_p10_m | 5.33 | 5.83 | **5.58** |
| defending.pct_of_open_play | 54.18 | 45.82 | **50** |
| defending.pct_outfield_behind_ball | 76.84 | 68.28 | **72.56** |
| defending.stretch_m | 15.84 | 17.05 | **16.45** |
| defending.swarm2_pct | 2.85 | 2.17 | **2.51** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 36.20 | 39.51 | **37.85** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 20.67 | 22 | **21.33** |
| counterpress_pct | 64.60 | 50.47 | **57.54** |
| forward_recovery_speed_mps_0_5s | 6.99 | 7.15 | **7.07** |
| forward_sprint_share_0_5s | 66.67 | 68.79 | **67.73** |
| forward_sprint_share_0_5s_7mps | 58.15 | 60.24 | **59.19** |
| forwards_staying_high_mean | 1.13 | 1.80 | **1.47** |
| in_shape_at_turnover_pct | 54.40 | 61.63 | **58.02** |
| mid_recovery_speed_mps_0_5s | 6.09 | 6.38 | **6.24** |
| mid_sprint_share_0_5s | 54.63 | 59.28 | **56.96** |
| mid_sprint_share_0_5s_7mps | 43.25 | 48.17 | **45.71** |
| outfield_stamina_end_permille | 921.4 | 930.5 | **925.9** |
| pct_outfield_behind_ball_at_3s | 73.76 | 68.15 | **70.96** |
| pct_outfield_behind_ball_at_6s | 84.14 | 66.94 | **75.54** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 13.28 | 11.37 | **12.32** |
| time_to_shape_s | 0.85 | 1.16 | **1.00** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 21.16 | 22.59 | **21.88** |
| time_to_shape_static_s | 0.66 | 0.39 | **0.53** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 12.99 | 11.78 | **12.38** |
| cluster_pct | 7.67 | 7.24 | **7.46** |
| depth_m | 38.04 | 37.91 | **37.97** |
| forward_options_mean | 0.47 | 0.60 | **0.54** |
| nearest_option_dist_m | 13.14 | 12.68 | **12.91** |
| open_options_mean | 3.16 | 3.49 | **3.33** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 73.21 | 72.82 | **73.01** |
| passes_completed_tracked | 106 | 104 | **105** |
| release_pass_completed_pct | 69.44 | 28.33 | **48.89** |
| releases_per_10min | 3 | 5 | **4** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.67 | 0 | **0.33** |
| ticks_with_le1_option_pct | 27.66 | 24.95 | **26.30** |
| width_m | 43.10 | 43.76 | **43.43** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 8.90 | 8.76 | **8.83** |
| accel_gt10_pct | 31.71 | 31.11 | **31.41** |
| accel_mean_mps2 | 8.87 | 8.74 | **8.80** |
| class_time_pct.0 | 5.00 | 7.02 | **6.01** |
| class_time_pct.1 | 4.68 | 2.48 | **3.58** |
| class_time_pct.2 | 68.97 | 63.90 | **66.44** |
| class_time_pct.3 | 21.36 | 26.60 | **23.98** |
| dspeed_max_mps_per_tick | 6.54 | 6.37 | **6.45** |
| heading_change_p95_deg_per_tick_gt3mps | 3.72 | 4.15 | **3.94** |
| heading_change_pct.0_10 | 98.76 | 98.65 | **98.71** |
| heading_change_pct.10_45 | 1.23 | 1.34 | **1.28** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0 | **0** |
| heading_sign_flips_per_player_min | 5.12 | 5.43 | **5.28** |
| lateral_accel_mean_mps2 | 5.87 | 7.14 | **6.50** |
| reversals_per_player_min | 0 | 0 | **0** |
| side_flips_by_class.0_per_player_min | 98.59 | 76.19 | **87.39** |
| side_flips_by_class.0_share_pct | 37.40 | 39.61 | **38.50** |
| side_flips_by_class.1_per_player_min | 26.08 | 36.79 | **31.43** |
| side_flips_by_class.1_share_pct | 8.30 | 6.77 | **7.54** |
| side_flips_by_class.2_per_player_min | 8.19 | 8.71 | **8.45** |
| side_flips_by_class.2_share_pct | 43.25 | 42.97 | **43.11** |
| side_flips_by_class.3_per_player_min | 7.08 | 5.88 | **6.48** |
| side_flips_by_class.3_share_pct | 11.05 | 10.65 | **10.85** |
| side_flips_cause.desired_per_player_min | 4.95 | 5.21 | **5.08** |
| side_flips_cause.filter_per_player_min | 6.82 | 6.47 | **6.64** |
| side_flips_cause.limiter_per_player_min | 0.79 | 0.78 | **0.78** |
| side_flips_cause.sampler_per_player_min | 0.65 | 0.71 | **0.68** |
| side_flips_per_player_min | 13.21 | 13.16 | **13.19** |
| side_flips_schmitt_per_player_min | 28.40 | 28.03 | **28.21** |
| side_flips_speed_ge3_per_player_min | 17.25 | 17.81 | **17.53** |
| side_flips_speed_lt3_per_player_min | 6.36 | 6.46 | **6.41** |
| speed_oscillation_pct | 3.64 | 3.87 | **3.75** |
| turn_rate_mean_deg_per_s | 75.61 | 88.28 | **81.94** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.03 | 0.03 | **0.03** |
| any.events_per_min | 0.17 | 0.17 | **0.17** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.27 | 0.27 | **0.27** |
| any.ticks_per_min | 0.30 | 0.30 | **0.30** |
| correction_vel_corrected_p50_mps | 0.33 | 0.32 | **0.32** |
| correction_vel_corrected_p99_mps | 11.69 | 12.21 | **11.95** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 12.53 | 14.18 | **13.35** |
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
| teammate.events_per_min | 0.10 | 0.07 | **0.08** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.17 | 0.10 | **0.13** |
| teammate.ticks_per_min | 0.20 | 0.10 | **0.15** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.33 | 7.33 | **7.33** |
| depth.mean_cm | 8.84 | 8.84 | **8.84** |
| depth.restart_onset_episodes_per_10min | 1.67 | 1.67 | **1.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1.33 | 1.33 | **1.33** |
| depth.ticks_gt5cm_per_10min | 1.67 | 1.67 | **1.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 33.86 | 31.42 | **32.64** |
| dual_chaser_pct_of_loose | 12.41 | 10.82 | **11.61** |
| dual_chaser_ticks_per_min | 322.4 | 280.5 | **301.4** |
| engagers3_pct_of_carrier_ticks | 0.02 | 0 | **0.01** |
| engagers3_ticks_per_min | 0.10 | 0 | **0.05** |
| mark_steal_per_defender_min | 0.28 | 0.23 | **0.26** |
| max_simultaneous_chasers | 4.33 | 4.33 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 20.33 | 16.67 | **18.50** |
| headers_clear | 0.33 | 0.33 | **0.33** |
| headers_pass | 17.67 | 16 | **16.83** |
| headers_shot | 2.33 | 0.33 | **1.33** |
| jumps_gk | 1.33 | 3.33 | **2.33** |
| jumps_outfield | 45.33 | 42 | **43.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.25 | 36.47 | 31-46 |
| width_m | 45.08 | 37.85 | 35-48 |
| stretch_m | 19.57 (outside) | 16.45 (outside) | 7-16 |
| nearest_mate_mean_m | 12.16 | 10.75 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.43 | 5.58 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 world_class vs legendary (10 min x 3 seeds from 10)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 10 --minutes 10 --home-difficulty world_class --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 10 | `8af8cf6836f6649e` | |
| 11 | `38a9b806033ea391` | |
| 12 | `8d31978358f4840b` | |

Match meta (mean over seeds): goals_total = 1.33, open_play_minutes = 10, open_play_pct_of_ticks = 97.05, shots_total = 9, ticks_simulated = 37096

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 3 | **2.17** |
| goals | 0 | 1.33 | **0.67** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 79.20 | 79.50 | **79.35** |
| possession_pct | 50.06 | 49.94 | **50** |
| shots | 3.33 | 5.67 | **4.50** |
| shots_on_target | 1.67 | 2 | **1.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 3.33 | 5.67 | **4.50** |
| goals_per_shot | 0 | 0.31 | **0.16** |
| mean_distance_m | 17.79 | 13.81 | **15.80** |
| outside_box_pct | 33.33 | 3.33 | **18.33** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 3.33 | 5.67 | **4.50** |
| sot_pct | 35 | 42.78 | **38.89** |
| xg | 0.60 | 0.85 | **0.72** |
| xg_per_10min | 0.60 | 0.85 | **0.72** |
| xg_per_shot | 0.15 | 0.16 | **0.15** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 184.7 | 171.7 | **178.2** |
| clearances_per_10min | 2.67 | 3.33 | **3** |
| completion.ground_pct | 92.18 | 90.05 | **91.12** |
| completion.lofted_pct | 36.27 | 27.11 | **31.69** |
| completion.switch_pct | 0 | 100 | **50** |
| completion.through_pct | 90.53 | 94.84 | **92.68** |
| completion_pct | 78.43 | 75.22 | **76.82** |
| forward_share_pct | 60.73 | 57.92 | **59.32** |
| ground_share_pct | 40.95 | 45.42 | **43.18** |
| intercepted_pct | 17.15 | 19.55 | **18.35** |
| lofted_share_pct | 23.45 | 26.33 | **24.89** |
| mean_length_m | 15.71 | 16.25 | **15.98** |
| restart_passes_per_10min | 9.67 | 7 | **8.33** |
| switch_share_pct | 0.16 | 0.18 | **0.17** |
| through_share_pct | 35.60 | 28.26 | **31.93** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 25 | 28.67 | **26.83** |
| interceptions_per_10min | 33.67 | 31.33 | **32.50** |
| tackle_attempts_per_10min | 19.33 | 30 | **24.67** |
| tackle_success_pct | 64.40 | 70.64 | **67.52** |
| tackles_won_per_10min | 12.67 | 21.33 | **17** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.32 | **0.32** |
| closing_down_median_s | 0.01 | 0.06 | **0.03** |
| closing_down_unpressed_pct | 55.26 | 54.07 | **54.67** |
| pressure_share_pct | 29.07 | 27.06 | **28.07** |
| receptions_per_10min | 186.3 | 203.3 | **194.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 2.78 | **1.39** |
| goals_within_10s_per_10min | 0 | 0.33 | **0.17** |
| high_turnovers_won_per_10min | 11 | 14 | **12.50** |
| shot_pct_of_high_turnovers | 5.88 | 15.85 | **10.87** |
| shots_within_10s_per_10min | 1 | 2 | **1.50** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 2.33 | 0.67 | **1.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 3 | **2.17** |
| fouls.challenge_per_10min | 0.33 | 2.67 | **1.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.impeding_per_10min | 0.67 | 0 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 3 | **2.17** |
| fouls_per_yellow | NaN | 3 | **3** |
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
| carrier_episodes_per_10min | 20.67 | 16.67 | **18.67** |
| controlled_player_episodes_per_10min | 113.7 | 114.7 | **114.2** |
| episodes_per_10min | 155 | 155 | **155** |
| initiated_per_10min | 74.67 | 80.33 | **77.50** |
| off_ball_episodes_per_10min | 117.7 | 117.7 | **117.7** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 25 | 30 | **27.50** |
| catches | 0.33 | 1 | **0.67** |
| claims_non_save | 0.33 | 0 | **0.17** |
| dive.count | 2.67 | 2.33 | **2.50** |
| dive.down_max_ticks | 61 | 46.67 | **53.83** |
| dive.down_mean_ticks | 39.08 | 33.75 | **36.42** |
| dive.duration_max_ticks | 96 | 68.67 | **82.33** |
| dive.duration_mean_ticks | 62.58 | 57 | **59.79** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 1 | 0 | **0.50** |
| dive.in_goal_scored_pct | 0 | 0 | **0** |
| dive.live_ball_down.airborne_ticks_per_10min | 32.33 | 34 | **33.17** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 34.67 | 38.67 | **36.67** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 0 | 1.33 | **0.67** |
| dive.live_ball_down_ticks | 34.67 | 40 | **37.33** |
| dive.live_ball_down_ticks_per_10min | 34.67 | 40 | **37.33** |
| dive.per_10min | 2.67 | 2.33 | **2.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 115.2 | 107 | **111.1** |
| excursion_mean_s | 1.15 | 0.96 | **1.06** |
| excursions_gt1s_per_10min | 1.67 | 1.33 | **1.50** |
| gathers | 0.67 | 1 | **0.83** |
| goals_conceded | 1.33 | 0 | **0.67** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 0 | **0.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.19 | 0.69 | **0.44** |
| hands.hold_mean_s | 0.57 | 1.73 | **1.15** |
| hands.holds | 0.67 | 1 | **0.83** |
| line_dist_at_conceded_shot_mean_m | 2.90 | 0 | **1.45** |
| line_dist_max_m | 7.56 | 6.96 | **7.26** |
| line_dist_mean_m | 4.56 | 4.57 | **4.56** |
| parries | 0.67 | 0.67 | **0.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.61 | 0.42 | **0.51** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 3.67 | 1.67 | **2.67** |
| rush_per_10min | 3.67 | 1.67 | **2.67** |
| saves | 1 | 2 | **1.50** |
| tips_over | 0 | 0.33 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.95 | 20.23 | **19.59** |
| attacking.anchor_dist_m.forward | 24.08 | 24.16 | **24.12** |
| attacking.anchor_dist_m.goalkeeper | 2.22 | 2.26 | **2.24** |
| attacking.anchor_dist_m.midfielder | 16.85 | 16.98 | **16.92** |
| attacking.anchor_dist_shape_m.defender | 15.50 | 15.85 | **15.67** |
| attacking.anchor_dist_shape_m.forward | 18.59 | 19.39 | **18.99** |
| attacking.anchor_dist_shape_m.midfielder | 11.15 | 11.24 | **11.19** |
| attacking.bbox_area_m2 | 1759.8 | 1772.4 | **1766.1** |
| attacking.bbox_depth_m | 39.47 | 38.59 | **39.03** |
| attacking.bbox_width_m | 43.50 | 44.64 | **44.07** |
| attacking.length_m | 39.47 | 38.59 | **39.03** |
| attacking.nearest_mate_mean_m | 11.67 | 11.74 | **11.70** |
| attacking.nearest_mate_p10_m | 5.72 | 5.70 | **5.71** |
| attacking.pct_of_open_play | 49.64 | 50.36 | **50** |
| attacking.stretch_m | 18.65 | 18.65 | **18.65** |
| attacking.width_m | 43.50 | 44.64 | **44.07** |
| defending.anchor_dist_m.defender | 17.64 | 18.81 | **18.23** |
| defending.anchor_dist_m.forward | 26.93 | 26.47 | **26.70** |
| defending.anchor_dist_m.goalkeeper | 2.50 | 2.51 | **2.51** |
| defending.anchor_dist_m.midfielder | 17.14 | 17.15 | **17.15** |
| defending.anchor_dist_shape_m.defender | 16.33 | 16.96 | **16.64** |
| defending.anchor_dist_shape_m.forward | 19.90 | 20.33 | **20.12** |
| defending.anchor_dist_shape_m.midfielder | 10.85 | 11.44 | **11.15** |
| defending.bbox_area_m2 | 1403.3 | 1389.7 | **1396.5** |
| defending.bbox_depth_m | 36.01 | 34.87 | **35.44** |
| defending.bbox_width_m | 37.66 | 38.04 | **37.85** |
| defending.length_m | 36.01 | 34.87 | **35.44** |
| defending.line_x_std_m | 5.25 | 5.32 | **5.28** |
| defending.line_x_variance_m2 | 48.22 | 48.86 | **48.54** |
| defending.nearest_mate_mean_m | 10.52 | 10.29 | **10.40** |
| defending.nearest_mate_p10_m | 5.67 | 5.15 | **5.41** |
| defending.pct_of_open_play | 50.36 | 49.64 | **50** |
| defending.pct_outfield_behind_ball | 70.36 | 69.79 | **70.07** |
| defending.stretch_m | 16.44 | 16.21 | **16.32** |
| defending.swarm2_pct | 3.36 | 2.61 | **2.99** |
| defending.swarm3_pct | 0.03 | 0 | **0.02** |
| defending.width_m | 37.66 | 38.04 | **37.85** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 34.67 | 27 | **30.83** |
| counterpress_pct | 59.04 | 61.47 | **60.25** |
| forward_recovery_speed_mps_0_5s | 6.70 | 6.89 | **6.80** |
| forward_sprint_share_0_5s | 61.41 | 65.10 | **63.25** |
| forward_sprint_share_0_5s_7mps | 52.24 | 56.08 | **54.16** |
| forwards_staying_high_mean | 1.67 | 1.10 | **1.38** |
| in_shape_at_turnover_pct | 69.43 | 50.56 | **60.00** |
| mid_recovery_speed_mps_0_5s | 6.26 | 6.09 | **6.18** |
| mid_sprint_share_0_5s | 57.29 | 53.51 | **55.40** |
| mid_sprint_share_0_5s_7mps | 44.73 | 42.45 | **43.59** |
| outfield_stamina_end_permille | 874 | 874.7 | **874.3** |
| pct_outfield_behind_ball_at_3s | 73.81 | 74.75 | **74.28** |
| pct_outfield_behind_ball_at_6s | 69.73 | 83.60 | **76.66** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 9.76 | 22.67 | **16.21** |
| time_to_shape_s | 0.82 | 0.98 | **0.90** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 17.31 | 31.80 | **24.55** |
| time_to_shape_static_s | 0.77 | 0.67 | **0.72** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 16.53 | 16.31 | **16.42** |
| cluster_pct | 8.57 | 5.65 | **7.11** |
| depth_m | 38.73 | 37.60 | **38.17** |
| forward_options_mean | 0.52 | 0.49 | **0.51** |
| nearest_option_dist_m | 12.63 | 12.94 | **12.79** |
| open_options_mean | 3.27 | 3.22 | **3.24** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 68.92 | 69.88 | **69.40** |
| passes_completed_tracked | 145.3 | 128 | **136.7** |
| release_pass_completed_pct | 44.44 | 46.67 | **45.56** |
| releases_per_10min | 6.67 | 4.33 | **5.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1.67 | 0.33 | **1** |
| ticks_with_le1_option_pct | 26.27 | 28.37 | **27.32** |
| width_m | 42.95 | 44.21 | **43.58** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.59 | 10.57 | **10.58** |
| accel_gt10_pct | 37.71 | 37.72 | **37.71** |
| accel_mean_mps2 | 10.55 | 10.54 | **10.54** |
| class_time_pct.0 | 6.53 | 6.43 | **6.48** |
| class_time_pct.1 | 3.10 | 3.46 | **3.28** |
| class_time_pct.2 | 71.07 | 71.26 | **71.17** |
| class_time_pct.3 | 19.30 | 18.85 | **19.07** |
| dspeed_max_mps_per_tick | 6.84 | 6.48 | **6.66** |
| heading_change_p95_deg_per_tick_gt3mps | 3.85 | 3.81 | **3.83** |
| heading_change_pct.0_10 | 98.59 | 98.57 | **98.58** |
| heading_change_pct.10_45 | 1.40 | 1.42 | **1.41** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 7.06 | 6.84 | **6.95** |
| lateral_accel_mean_mps2 | 6.40 | 6.34 | **6.37** |
| reversals_per_player_min | 0.01 | 0.00 | **0.01** |
| side_flips_by_class.0_per_player_min | 106.1 | 100.3 | **103.2** |
| side_flips_by_class.0_share_pct | 39.19 | 37.74 | **38.47** |
| side_flips_by_class.1_per_player_min | 34.75 | 37.11 | **35.93** |
| side_flips_by_class.1_share_pct | 6.20 | 7.49 | **6.84** |
| side_flips_by_class.2_per_player_min | 10.93 | 10.51 | **10.72** |
| side_flips_by_class.2_share_pct | 43.95 | 43.80 | **43.88** |
| side_flips_by_class.3_per_player_min | 9.74 | 9.96 | **9.85** |
| side_flips_by_class.3_share_pct | 10.66 | 10.97 | **10.81** |
| side_flips_cause.desired_per_player_min | 7.25 | 6.53 | **6.89** |
| side_flips_cause.filter_per_player_min | 8.67 | 8.80 | **8.73** |
| side_flips_cause.limiter_per_player_min | 0.83 | 0.85 | **0.84** |
| side_flips_cause.sampler_per_player_min | 0.90 | 0.93 | **0.92** |
| side_flips_per_player_min | 17.65 | 17.11 | **17.38** |
| side_flips_schmitt_per_player_min | 37.63 | 36.69 | **37.16** |
| side_flips_speed_ge3_per_player_min | 19.64 | 18.91 | **19.27** |
| side_flips_speed_lt3_per_player_min | 10.80 | 10.94 | **10.87** |
| speed_oscillation_pct | 3.62 | 3.81 | **3.71** |
| turn_rate_mean_deg_per_s | 83.35 | 82.53 | **82.94** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.04 | 0.04 | **0.04** |
| any.events_per_min | 0.17 | 0.17 | **0.17** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.20 | 0.20 | **0.20** |
| any.ticks_per_min | 0.23 | 0.23 | **0.23** |
| correction_vel_corrected_p50_mps | 0.35 | 0.38 | **0.37** |
| correction_vel_corrected_p99_mps | 12.48 | 11.43 | **11.95** |
| correction_vel_corrected_pct | 0.07 | 0.07 | **0.07** |
| correction_vel_max_mps | 13.82 | 13.40 | **13.61** |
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
| teammate.depth_mean_m | 0 | 0.04 | **0.02** |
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
| depth.mean_cm | 11.19 | 11.19 | **11.19** |
| depth.restart_onset_episodes_per_10min | 1.67 | 1.67 | **1.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1 | 1 | **1** |
| depth.ticks_gt5cm_per_10min | 1.67 | 1.67 | **1.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 39.89 | 40.86 | **40.37** |
| dual_chaser_pct_of_loose | 15.69 | 17.13 | **16.41** |
| dual_chaser_ticks_per_min | 377.4 | 412.4 | **394.9** |
| engagers3_pct_of_carrier_ticks | 0.23 | 0.12 | **0.17** |
| engagers3_ticks_per_min | 1.33 | 0.73 | **1.03** |
| mark_steal_per_defender_min | 0.16 | 0.24 | **0.20** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 24 | 24.67 | **24.33** |
| headers_clear | 1.33 | 1 | **1.17** |
| headers_pass | 21.33 | 21 | **21.17** |
| headers_shot | 1.33 | 2.67 | **2** |
| jumps_gk | 3 | 2.67 | **2.83** |
| jumps_outfield | 59 | 56 | **57.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.03 | 35.44 | 31-46 |
| width_m | 44.07 | 37.85 | 35-48 |
| stretch_m | 18.65 (outside) | 16.32 (outside) | 7-16 |
| nearest_mate_mean_m | 11.70 | 10.40 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.71 | 5.41 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 legendary vs amateur (10 min x 3 seeds from 10)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 10 --minutes 10 --home-difficulty legendary --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 10 | `e2f2521aa57dec06` | |
| 11 | `601bf0c8c7ac5806` | |
| 12 | `c94ccc3e94fe9637` | |

Match meta (mean over seeds): goals_total = 2.67, open_play_minutes = 10, open_play_pct_of_ticks = 96.60, shots_total = 11.33, ticks_simulated = 37274.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 0.67 | **1** |
| goals | 2.67 | 0 | **1.33** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 79.68 | 84.74 | **82.21** |
| possession_pct | 50.60 | 49.40 | **50** |
| shots | 9 | 2.33 | **5.67** |
| shots_on_target | 4.33 | 0.67 | **2.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 9 | 2.33 | **5.67** |
| goals_per_shot | 0.29 | 0 | **0.15** |
| mean_distance_m | 12.76 | 16.08 | **14.42** |
| outside_box_pct | 11.11 | 22.22 | **16.67** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 9 | 2.33 | **5.67** |
| sot_pct | 54.29 | 22.22 | **38.26** |
| xg | 1.75 | 0.57 | **1.16** |
| xg_per_10min | 1.75 | 0.57 | **1.16** |
| xg_per_shot | 0.18 | 0.20 | **0.19** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 161.7 | 144 | **152.8** |
| clearances_per_10min | 8.33 | 3 | **5.67** |
| completion.ground_pct | 88.83 | 85.02 | **86.93** |
| completion.lofted_pct | 40.08 | 33.91 | **37.00** |
| completion.switch_pct | NaN | 100 | **100** |
| completion.through_pct | 96.36 | 81.75 | **89.05** |
| completion_pct | 78.46 | 77.09 | **77.77** |
| forward_share_pct | 53.88 | 67.74 | **60.81** |
| ground_share_pct | 47.26 | 58.07 | **52.66** |
| intercepted_pct | 16.78 | 20.92 | **18.85** |
| lofted_share_pct | 25.06 | 13.62 | **19.34** |
| mean_length_m | 15.88 | 15.13 | **15.50** |
| restart_passes_per_10min | 4 | 6.67 | **5.33** |
| switch_share_pct | 0 | 0.27 | **0.14** |
| through_share_pct | 27.68 | 28.32 | **28.00** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 18.33 | 24.33 | **21.33** |
| interceptions_per_10min | 30 | 27 | **28.50** |
| tackle_attempts_per_10min | 23 | 7.67 | **15.33** |
| tackle_success_pct | 71.99 | 92.22 | **82.10** |
| tackles_won_per_10min | 16 | 7 | **11.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.29 | 0.35 | **0.32** |
| closing_down_median_s | 0.11 | 0 | **0.06** |
| closing_down_unpressed_pct | 51.34 | 56.90 | **54.12** |
| pressure_share_pct | 29.02 | 29.36 | **29.19** |
| receptions_per_10min | 156.3 | 177.7 | **167** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 16.15 | 0 | **8.08** |
| goals_within_10s_per_10min | 2.33 | 0 | **1.17** |
| high_turnovers_won_per_10min | 15.67 | 5.33 | **10.50** |
| shot_pct_of_high_turnovers | 31.81 | 0 | **15.91** |
| shots_within_10s_per_10min | 5 | 0 | **2.50** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 1 | **0.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 0.67 | **1** |
| fouls.challenge_per_10min | 0.67 | 0.67 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.67 | 0 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 0.67 | **1** |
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
| carrier_episodes_per_10min | 15.33 | 15.67 | **15.50** |
| controlled_player_episodes_per_10min | 97 | 99 | **98** |
| episodes_per_10min | 139.3 | 139.3 | **139.3** |
| initiated_per_10min | 79 | 60.33 | **69.67** |
| off_ball_episodes_per_10min | 108.3 | 108.3 | **108.3** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 100 | 75 | **87.50** |
| catches | 1 | 2 | **1.50** |
| claims_non_save | 0.33 | 1.33 | **0.83** |
| dive.count | 1.33 | 4.67 | **3** |
| dive.down_max_ticks | 42.67 | 40 | **41.33** |
| dive.down_mean_ticks | 38.83 | 22.65 | **30.74** |
| dive.duration_max_ticks | 65 | 56 | **60.50** |
| dive.duration_mean_ticks | 58 | 36.60 | **47.30** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 0 | 15.87 | **7.94** |
| dive.live_ball_down.airborne_ticks_per_10min | 9.67 | 34 | **21.83** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 10 | 34.67 | **22.33** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 7 | 2 | **4.50** |
| dive.live_ball_down_ticks | 17 | 36.67 | **26.83** |
| dive.live_ball_down_ticks_per_10min | 17 | 36.67 | **26.83** |
| dive.per_10min | 1.33 | 4.67 | **3** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 106.7 | 72.30 | **89.48** |
| excursion_mean_s | 0.82 | 1.35 | **1.08** |
| excursions_gt1s_per_10min | 0.33 | 4.33 | **2.33** |
| gathers | 1.33 | 3 | **2.17** |
| goals_conceded | 0 | 2.67 | **1.33** |
| goals_conceded_gk_gt3m_off_line | 0 | 1 | **0.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.03 | 1.71 | **1.37** |
| hands.hold_mean_s | 1.00 | 1.37 | **1.19** |
| hands.holds | 1.33 | 2 | **1.67** |
| line_dist_at_conceded_shot_mean_m | 0 | 3.08 | **1.54** |
| line_dist_max_m | 7.12 | 10.06 | **8.59** |
| line_dist_mean_m | 4.61 | 4.47 | **4.54** |
| parries | 0 | 0.67 | **0.33** |
| parry_central_rest_pct | NaN | 0 | **0** |
| pct_outside_6yd | 0.40 | 1.49 | **0.94** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 3 | 5.67 | **4.33** |
| rush_per_10min | 3 | 5.67 | **4.33** |
| saves | 1 | 2.67 | **1.83** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 21.17 | 19.94 | **20.55** |
| attacking.anchor_dist_m.forward | 21.11 | 25.40 | **23.25** |
| attacking.anchor_dist_m.goalkeeper | 2.22 | 2.25 | **2.23** |
| attacking.anchor_dist_m.midfielder | 18.24 | 17.96 | **18.10** |
| attacking.anchor_dist_shape_m.defender | 16.14 | 17.14 | **16.64** |
| attacking.anchor_dist_shape_m.forward | 16.01 | 18.92 | **17.47** |
| attacking.anchor_dist_shape_m.midfielder | 12.26 | 10.99 | **11.62** |
| attacking.bbox_area_m2 | 1922.9 | 1805.7 | **1864.3** |
| attacking.bbox_depth_m | 42.49 | 39.27 | **40.88** |
| attacking.bbox_width_m | 44.36 | 44.20 | **44.28** |
| attacking.length_m | 42.49 | 39.27 | **40.88** |
| attacking.nearest_mate_mean_m | 12.35 | 11.67 | **12.01** |
| attacking.nearest_mate_p10_m | 6.47 | 5.55 | **6.01** |
| attacking.pct_of_open_play | 49.88 | 50.12 | **50** |
| attacking.stretch_m | 19.54 | 18.61 | **19.07** |
| attacking.width_m | 44.36 | 44.20 | **44.28** |
| defending.anchor_dist_m.defender | 19.14 | 18.19 | **18.66** |
| defending.anchor_dist_m.forward | 24.17 | 27.91 | **26.04** |
| defending.anchor_dist_m.goalkeeper | 2.45 | 2.52 | **2.49** |
| defending.anchor_dist_m.midfielder | 17.83 | 19.00 | **18.42** |
| defending.anchor_dist_shape_m.defender | 16.57 | 17.06 | **16.82** |
| defending.anchor_dist_shape_m.forward | 17.35 | 19.87 | **18.61** |
| defending.anchor_dist_shape_m.midfielder | 11.85 | 10.84 | **11.34** |
| defending.bbox_area_m2 | 1546.2 | 1304.7 | **1425.5** |
| defending.bbox_depth_m | 38.57 | 34.24 | **36.40** |
| defending.bbox_width_m | 38.35 | 36.51 | **37.43** |
| defending.length_m | 38.57 | 34.24 | **36.40** |
| defending.line_x_std_m | 5.65 | 4.50 | **5.07** |
| defending.line_x_variance_m2 | 58.45 | 38.01 | **48.23** |
| defending.nearest_mate_mean_m | 11.14 | 9.83 | **10.49** |
| defending.nearest_mate_p10_m | 5.98 | 5.11 | **5.54** |
| defending.pct_of_open_play | 50.12 | 49.88 | **50** |
| defending.pct_outfield_behind_ball | 73.71 | 67.87 | **70.79** |
| defending.stretch_m | 17.31 | 15.61 | **16.46** |
| defending.swarm2_pct | 3.13 | 0.34 | **1.73** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 38.35 | 36.51 | **37.43** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 18.33 | 32 | **25.17** |
| counterpress_pct | 71.97 | 41.16 | **56.56** |
| forward_recovery_speed_mps_0_5s | 7.22 | 6.81 | **7.01** |
| forward_sprint_share_0_5s | 69.59 | 64.10 | **66.85** |
| forward_sprint_share_0_5s_7mps | 61.94 | 54.11 | **58.02** |
| forwards_staying_high_mean | 1.33 | 1.53 | **1.43** |
| in_shape_at_turnover_pct | 62.88 | 46.69 | **54.79** |
| mid_recovery_speed_mps_0_5s | 6.29 | 6.21 | **6.25** |
| mid_sprint_share_0_5s | 58.89 | 55.38 | **57.13** |
| mid_sprint_share_0_5s_7mps | 48.65 | 44.15 | **46.40** |
| outfield_stamina_end_permille | 911.3 | 907.3 | **909.3** |
| pct_outfield_behind_ball_at_3s | 72.74 | 72.31 | **72.53** |
| pct_outfield_behind_ball_at_6s | 82.59 | 73.29 | **77.94** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 15.16 | 13.26 | **14.21** |
| time_to_shape_s | 1.17 | 1.23 | **1.20** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 23.74 | 22.55 | **23.14** |
| time_to_shape_static_s | 0.57 | 1.02 | **0.79** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.01 | 17.29 | **17.65** |
| cluster_pct | 2.58 | 3.46 | **3.02** |
| depth_m | 41.27 | 39.08 | **40.17** |
| forward_options_mean | 0.49 | 0.66 | **0.57** |
| nearest_option_dist_m | 13.81 | 12.53 | **13.17** |
| open_options_mean | 2.92 | 3.26 | **3.09** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 70.54 | 65.02 | **67.78** |
| passes_completed_tracked | 129.7 | 110.3 | **120** |
| release_pass_completed_pct | 40 | 16.67 | **28.33** |
| releases_per_10min | 4.67 | 1.33 | **3** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1 | 0.33 | **0.67** |
| ticks_with_le1_option_pct | 29.68 | 27.78 | **28.73** |
| width_m | 43.58 | 44.90 | **44.24** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.05 | 10.04 | **10.05** |
| accel_gt10_pct | 35.17 | 35.18 | **35.18** |
| accel_mean_mps2 | 10.03 | 10.01 | **10.02** |
| class_time_pct.0 | 6.11 | 6.04 | **6.07** |
| class_time_pct.1 | 3.48 | 3.26 | **3.37** |
| class_time_pct.2 | 68.27 | 71.80 | **70.04** |
| class_time_pct.3 | 22.14 | 18.91 | **20.52** |
| dspeed_max_mps_per_tick | 6.69 | 6.27 | **6.48** |
| heading_change_p95_deg_per_tick_gt3mps | 3.75 | 3.77 | **3.76** |
| heading_change_pct.0_10 | 98.56 | 98.65 | **98.61** |
| heading_change_pct.10_45 | 1.43 | 1.35 | **1.39** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.07 | 5.73 | **5.90** |
| lateral_accel_mean_mps2 | 6.03 | 6.05 | **6.04** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 99.05 | 88.52 | **93.78** |
| side_flips_by_class.0_share_pct | 39.23 | 35.19 | **37.21** |
| side_flips_by_class.1_per_player_min | 27.95 | 32.79 | **30.37** |
| side_flips_by_class.1_share_pct | 6.28 | 7.07 | **6.68** |
| side_flips_by_class.2_per_player_min | 9.77 | 9.73 | **9.75** |
| side_flips_by_class.2_share_pct | 43.21 | 46.05 | **44.63** |
| side_flips_by_class.3_per_player_min | 7.86 | 9.39 | **8.63** |
| side_flips_by_class.3_share_pct | 11.28 | 11.68 | **11.48** |
| side_flips_cause.desired_per_player_min | 5.96 | 5.74 | **5.85** |
| side_flips_cause.filter_per_player_min | 7.77 | 8.00 | **7.88** |
| side_flips_cause.limiter_per_player_min | 0.91 | 0.71 | **0.81** |
| side_flips_cause.sampler_per_player_min | 0.80 | 0.70 | **0.75** |
| side_flips_per_player_min | 15.44 | 15.15 | **15.29** |
| side_flips_schmitt_per_player_min | 34.20 | 34.51 | **34.35** |
| side_flips_speed_ge3_per_player_min | 17.95 | 17.11 | **17.53** |
| side_flips_speed_lt3_per_player_min | 8.68 | 9.29 | **8.99** |
| speed_oscillation_pct | 3.58 | 3.69 | **3.64** |
| turn_rate_mean_deg_per_s | 81.19 | 80.77 | **80.98** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.15 | 0.15 | **0.15** |
| any.depth_mean_m | 0.07 | 0.07 | **0.07** |
| any.events_per_min | 0.20 | 0.20 | **0.20** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.27 | 0.27 | **0.27** |
| any.ticks_per_min | 0.33 | 0.33 | **0.33** |
| correction_vel_corrected_p50_mps | 0.36 | 0.36 | **0.36** |
| correction_vel_corrected_p99_mps | 12.15 | 12.01 | **12.08** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 12.69 | 15.20 | **13.95** |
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
| teammate.depth_mean_m | 0.04 | 0.03 | **0.03** |
| teammate.events_per_min | 0.10 | 0.10 | **0.10** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.13 | 0.13 | **0.13** |
| teammate.ticks_per_min | 0.17 | 0.17 | **0.17** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 14.67 | 14.67 | **14.67** |
| depth.mean_cm | 10.09 | 10.09 | **10.09** |
| depth.restart_onset_episodes_per_10min | 2 | 2 | **2** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1.67 | 1.67 | **1.67** |
| depth.ticks_gt5cm_per_10min | 2 | 2 | **2** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 36.92 | 37.29 | **37.10** |
| dual_chaser_pct_of_loose | 14.53 | 19.58 | **17.05** |
| dual_chaser_ticks_per_min | 334.3 | 451.4 | **392.8** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.11 | 0.19 | **0.15** |
| max_simultaneous_chasers | 3.67 | 4.33 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 22.33 | 18.67 | **20.50** |
| headers_clear | 0.67 | 1.33 | **1** |
| headers_pass | 18.33 | 16.67 | **17.50** |
| headers_shot | 3.33 | 0.67 | **2** |
| jumps_gk | 1.67 | 4.67 | **3.17** |
| jumps_outfield | 45.67 | 39.33 | **42.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.88 | 36.40 | 31-46 |
| width_m | 44.28 | 37.43 | 35-48 |
| stretch_m | 19.07 (outside) | 16.46 (outside) | 7-16 |
| nearest_mate_mean_m | 12.01 | 10.49 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.01 | 5.54 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 amateur vs legendary (10 min x 3 seeds from 10)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 10 --minutes 10 --home-difficulty amateur --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 10 | `bfe2f53aab1bb6a4` | |
| 11 | `a369daea8ca4038c` | |
| 12 | `f1c0d76795a0d10c` | |

Match meta (mean over seeds): goals_total = 1.67, open_play_minutes = 10, open_play_pct_of_ticks = 96.72, shots_total = 11.33, ticks_simulated = 37221.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 3.67 | **2.33** |
| goals | 0 | 1.67 | **0.83** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 84.96 | 78.65 | **81.81** |
| possession_pct | 55.70 | 44.30 | **50** |
| shots | 3.67 | 7.67 | **5.67** |
| shots_on_target | 1 | 4.67 | **2.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 3.67 | 7.67 | **5.67** |
| goals_per_shot | 0 | 0.21 | **0.10** |
| mean_distance_m | 12.21 | 12.24 | **12.23** |
| outside_box_pct | 17.78 | 3.33 | **10.56** |
| penalties | 0.67 | 0 | **0.33** |
| per_10min | 3.67 | 7.67 | **5.67** |
| sot_pct | 24.44 | 62.50 | **43.47** |
| xg | 1.23 | 1.44 | **1.33** |
| xg_per_10min | 1.23 | 1.44 | **1.33** |
| xg_per_shot | 0.35 | 0.19 | **0.27** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 129.3 | 167.3 | **148.3** |
| clearances_per_10min | 3.33 | 6.33 | **4.83** |
| completion.ground_pct | 89.54 | 91.12 | **90.33** |
| completion.lofted_pct | 33.33 | 39.44 | **36.39** |
| completion.switch_pct | 0 | 100 | **50** |
| completion.through_pct | 85.76 | 90.61 | **88.19** |
| completion_pct | 80.12 | 76.80 | **78.46** |
| forward_share_pct | 69.14 | 57.13 | **63.13** |
| ground_share_pct | 61.61 | 43.09 | **52.35** |
| intercepted_pct | 18.07 | 17.03 | **17.55** |
| lofted_share_pct | 15.26 | 27.52 | **21.39** |
| mean_length_m | 14.96 | 16.50 | **15.73** |
| restart_passes_per_10min | 9.67 | 7.33 | **8.50** |
| switch_share_pct | 0.51 | 0.81 | **0.66** |
| through_share_pct | 23.14 | 29.39 | **26.27** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 26.33 | 17.33 | **21.83** |
| interceptions_per_10min | 28.33 | 23.33 | **25.83** |
| tackle_attempts_per_10min | 6.33 | 30.33 | **18.33** |
| tackle_success_pct | 82.22 | 66.15 | **74.19** |
| tackles_won_per_10min | 5 | 20 | **12.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.33 | 0.40 | **0.37** |
| closing_down_median_s | 0 | 0.13 | **0.07** |
| closing_down_unpressed_pct | 56.77 | 48.45 | **52.61** |
| pressure_share_pct | 27.11 | 31.95 | **29.53** |
| receptions_per_10min | 178.7 | 149.7 | **164.2** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 9.44 | **4.72** |
| goals_within_10s_per_10min | 0 | 1 | **0.50** |
| high_turnovers_won_per_10min | 4 | 11 | **7.50** |
| shot_pct_of_high_turnovers | 8.33 | 30.51 | **19.42** |
| shots_within_10s_per_10min | 0.33 | 4.33 | **2.33** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 3 | 0.67 | **1.83** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 3.67 | **2.33** |
| fouls.challenge_per_10min | 0.33 | 3 | **1.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.33 | **0.17** |
| fouls.impeding_per_10min | 0.67 | 0.33 | **0.50** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1 | 3.67 | **2.33** |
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
| carrier_episodes_per_10min | 18.33 | 12 | **15.17** |
| controlled_player_episodes_per_10min | 99 | 96.67 | **97.83** |
| episodes_per_10min | 135.3 | 135.3 | **135.3** |
| initiated_per_10min | 59.67 | 75.67 | **67.67** |
| off_ball_episodes_per_10min | 105 | 105 | **105** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 64.44 | 0 | **32.22** |
| catches | 2.33 | 0 | **1.17** |
| claims_non_save | 0.67 | 0.33 | **0.50** |
| dive.count | 3.33 | 0 | **1.67** |
| dive.down_max_ticks | 38.67 | 0 | **19.33** |
| dive.down_mean_ticks | 24.26 | NaN | **24.26** |
| dive.duration_max_ticks | 52.33 | 0 | **26.17** |
| dive.duration_mean_ticks | 30.54 | NaN | **30.54** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 0 | 0 | **0** |
| dive.live_ball_down.airborne_ticks_per_10min | 41.67 | 0 | **20.83** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 43.33 | 0 | **21.67** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 4 | 0 | **2** |
| dive.live_ball_down_ticks | 47.33 | 0 | **23.67** |
| dive.live_ball_down_ticks_per_10min | 47.33 | 0 | **23.67** |
| dive.per_10min | 3.33 | 0 | **1.67** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 63.30 | NaN | **63.30** |
| excursion_mean_s | 0.66 | 1.06 | **0.86** |
| excursions_gt1s_per_10min | 1.33 | 3.67 | **2.50** |
| gathers | 3 | 0.33 | **1.67** |
| goals_conceded | 1.67 | 0 | **0.83** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 0 | **0.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.07 | 0.06 | **1.07** |
| hands.hold_mean_s | 1.16 | 0.18 | **0.67** |
| hands.holds | 3 | 0.33 | **1.67** |
| line_dist_at_conceded_shot_mean_m | 1.89 | 0 | **0.95** |
| line_dist_max_m | 7.04 | 7.76 | **7.40** |
| line_dist_mean_m | 4.44 | 4.62 | **4.53** |
| parries | 1.33 | 1 | **1.17** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.35 | 0.82 | **0.59** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 2.67 | 4.67 | **3.67** |
| rush_per_10min | 2.67 | 4.67 | **3.67** |
| saves | 3.67 | 1 | **2.33** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 16.33 | 21.26 | **18.79** |
| attacking.anchor_dist_m.forward | 24.47 | 19.51 | **21.99** |
| attacking.anchor_dist_m.goalkeeper | 2.25 | 2.23 | **2.24** |
| attacking.anchor_dist_m.midfielder | 15.93 | 17.74 | **16.83** |
| attacking.anchor_dist_shape_m.defender | 14.42 | 15.88 | **15.15** |
| attacking.anchor_dist_shape_m.forward | 18.45 | 15.26 | **16.85** |
| attacking.anchor_dist_shape_m.midfielder | 9.70 | 12.49 | **11.10** |
| attacking.bbox_area_m2 | 1773.2 | 1958.4 | **1865.8** |
| attacking.bbox_depth_m | 40.03 | 41.53 | **40.78** |
| attacking.bbox_width_m | 43.05 | 45.98 | **44.51** |
| attacking.length_m | 40.03 | 41.53 | **40.78** |
| attacking.nearest_mate_mean_m | 11.59 | 12.47 | **12.03** |
| attacking.nearest_mate_p10_m | 5.90 | 5.90 | **5.90** |
| attacking.pct_of_open_play | 51.00 | 49.00 | **50** |
| attacking.stretch_m | 18.56 | 19.63 | **19.10** |
| attacking.width_m | 43.05 | 45.98 | **44.51** |
| defending.anchor_dist_m.defender | 15.51 | 20.36 | **17.93** |
| defending.anchor_dist_m.forward | 26.40 | 21.26 | **23.83** |
| defending.anchor_dist_m.goalkeeper | 2.52 | 2.54 | **2.53** |
| defending.anchor_dist_m.midfielder | 16.42 | 17.32 | **16.87** |
| defending.anchor_dist_shape_m.defender | 15.22 | 16.60 | **15.91** |
| defending.anchor_dist_shape_m.forward | 18.61 | 16.18 | **17.40** |
| defending.anchor_dist_shape_m.midfielder | 8.92 | 12.17 | **10.54** |
| defending.bbox_area_m2 | 1349.2 | 1572.4 | **1460.8** |
| defending.bbox_depth_m | 35.44 | 37.67 | **36.55** |
| defending.bbox_width_m | 36.73 | 39.73 | **38.23** |
| defending.length_m | 35.44 | 37.67 | **36.55** |
| defending.line_x_std_m | 4.64 | 6.11 | **5.37** |
| defending.line_x_variance_m2 | 40.49 | 62.28 | **51.39** |
| defending.nearest_mate_mean_m | 10.20 | 11.03 | **10.61** |
| defending.nearest_mate_p10_m | 5.78 | 5.50 | **5.64** |
| defending.pct_of_open_play | 49.00 | 51.00 | **50** |
| defending.pct_outfield_behind_ball | 73.12 | 69.93 | **71.52** |
| defending.stretch_m | 16.09 | 17.30 | **16.70** |
| defending.swarm2_pct | 0.62 | 4.08 | **2.35** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 36.73 | 39.73 | **38.23** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 31.33 | 14.33 | **22.83** |
| counterpress_pct | 37.41 | 56.49 | **46.95** |
| forward_recovery_speed_mps_0_5s | 6.70 | 6.94 | **6.82** |
| forward_sprint_share_0_5s | 62.30 | 65.30 | **63.80** |
| forward_sprint_share_0_5s_7mps | 53.04 | 58.24 | **55.64** |
| forwards_staying_high_mean | 1.62 | 0.97 | **1.30** |
| in_shape_at_turnover_pct | 51.38 | 75.42 | **63.40** |
| mid_recovery_speed_mps_0_5s | 6.29 | 6.01 | **6.15** |
| mid_sprint_share_0_5s | 58.20 | 51.94 | **55.07** |
| mid_sprint_share_0_5s_7mps | 45.08 | 42.12 | **43.60** |
| outfield_stamina_end_permille | 905.3 | 898.0 | **901.7** |
| pct_outfield_behind_ball_at_3s | 75.21 | 73.81 | **74.51** |
| pct_outfield_behind_ball_at_6s | 72.58 | 85.61 | **79.10** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 4.17 | 19.40 | **11.78** |
| time_to_shape_s | 0.98 | 0.65 | **0.82** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 12.06 | 27.66 | **19.86** |
| time_to_shape_static_s | 0.73 | 0.74 | **0.73** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.20 | 14.91 | **16.55** |
| cluster_pct | 3.29 | 6.40 | **4.84** |
| depth_m | 41.06 | 39.87 | **40.46** |
| forward_options_mean | 0.59 | 0.57 | **0.58** |
| nearest_option_dist_m | 12.87 | 13.03 | **12.95** |
| open_options_mean | 3.04 | 3.33 | **3.19** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 68.87 | 73.09 | **70.98** |
| passes_completed_tracked | 102.3 | 130 | **116.2** |
| release_pass_completed_pct | 46.67 | 46.03 | **46.35** |
| releases_per_10min | 3 | 4.33 | **3.67** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0 | 1.33 | **0.67** |
| ticks_with_le1_option_pct | 31.12 | 25.00 | **28.06** |
| width_m | 43.28 | 45.66 | **44.47** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.13 | 10.22 | **10.17** |
| accel_gt10_pct | 35.61 | 35.97 | **35.79** |
| accel_mean_mps2 | 10.10 | 10.21 | **10.16** |
| class_time_pct.0 | 6.25 | 5.86 | **6.06** |
| class_time_pct.1 | 2.94 | 3.81 | **3.37** |
| class_time_pct.2 | 70.90 | 68.75 | **69.82** |
| class_time_pct.3 | 19.91 | 21.59 | **20.75** |
| dspeed_max_mps_per_tick | 6.61 | 6.62 | **6.62** |
| heading_change_p95_deg_per_tick_gt3mps | 3.81 | 3.78 | **3.80** |
| heading_change_pct.0_10 | 98.71 | 98.57 | **98.64** |
| heading_change_pct.10_45 | 1.28 | 1.42 | **1.35** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 5.27 | 6.07 | **5.67** |
| lateral_accel_mean_mps2 | 6.09 | 6.09 | **6.09** |
| reversals_per_player_min | 0.00 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 80.43 | 106.3 | **93.38** |
| side_flips_by_class.0_share_pct | 35.88 | 39.36 | **37.62** |
| side_flips_by_class.1_per_player_min | 28.43 | 30.69 | **29.56** |
| side_flips_by_class.1_share_pct | 5.95 | 7.38 | **6.66** |
| side_flips_by_class.2_per_player_min | 9.08 | 9.73 | **9.41** |
| side_flips_by_class.2_share_pct | 45.95 | 42.27 | **44.11** |
| side_flips_by_class.3_per_player_min | 8.62 | 8.04 | **8.33** |
| side_flips_by_class.3_share_pct | 12.22 | 10.99 | **11.61** |
| side_flips_cause.desired_per_player_min | 5.12 | 6.32 | **5.72** |
| side_flips_cause.filter_per_player_min | 7.55 | 7.77 | **7.66** |
| side_flips_cause.limiter_per_player_min | 0.72 | 0.78 | **0.75** |
| side_flips_cause.sampler_per_player_min | 0.62 | 0.93 | **0.77** |
| side_flips_per_player_min | 14.01 | 15.81 | **14.91** |
| side_flips_schmitt_per_player_min | 33.87 | 34.35 | **34.11** |
| side_flips_speed_ge3_per_player_min | 15.81 | 18.24 | **17.03** |
| side_flips_speed_lt3_per_player_min | 8.61 | 9.01 | **8.81** |
| speed_oscillation_pct | 3.50 | 3.56 | **3.53** |
| turn_rate_mean_deg_per_s | 80.93 | 81.66 | **81.30** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.03 | 0.03 | **0.03** |
| any.events_per_min | 0.10 | 0.10 | **0.10** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.13 | 0.13 | **0.13** |
| any.ticks_per_min | 0.13 | 0.13 | **0.13** |
| correction_vel_corrected_p50_mps | 0.35 | 0.36 | **0.35** |
| correction_vel_corrected_p99_mps | 11.46 | 10.88 | **11.17** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 12.78 | 13.14 | **12.96** |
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
| teammate.events_per_min | 0 | 0.10 | **0.05** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.13 | **0.07** |
| teammate.ticks_per_min | 0 | 0.13 | **0.07** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.33 | 7.33 | **7.33** |
| depth.mean_cm | 10.16 | 10.16 | **10.16** |
| depth.restart_onset_episodes_per_10min | 1 | 1 | **1** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.67 | 0.67 | **0.67** |
| depth.ticks_gt5cm_per_10min | 1 | 1 | **1** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 36.47 | 38.48 | **37.48** |
| dual_chaser_pct_of_loose | 15.47 | 14.41 | **14.94** |
| dual_chaser_ticks_per_min | 369.5 | 343.7 | **356.6** |
| engagers3_pct_of_carrier_ticks | 0 | 0.07 | **0.04** |
| engagers3_ticks_per_min | 0 | 0.47 | **0.23** |
| mark_steal_per_defender_min | 0.22 | 0.11 | **0.16** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 15 | 21.33 | **18.17** |
| headers_clear | 0.33 | 0.33 | **0.33** |
| headers_pass | 14.33 | 17.67 | **16** |
| headers_shot | 0.33 | 3.33 | **1.83** |
| jumps_gk | 2 | 0.33 | **1.17** |
| jumps_outfield | 44.67 | 45 | **44.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.78 | 36.55 | 31-46 |
| width_m | 44.51 | 38.23 | 35-48 |
| stretch_m | 19.10 (outside) | 16.70 (outside) | 7-16 |
| nearest_mate_mean_m | 12.03 | 10.61 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.90 | 5.64 | none published (in-possession mean near 9-10 m, estimate) |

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

