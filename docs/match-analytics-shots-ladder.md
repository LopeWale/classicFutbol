# Match analytics

Preset: `ladder`

## Difficulty ladder: CPU vs CPU at different levels, higher level's point of view

Both orientations (higher level at home and away) are pooled, so home advantage cancels.

| format | higher vs lower | matches | W-D-L (higher) | goal diff mean (SD) | GD higher at home / away | shot share % | xG share % |
|---|---|---:|---|---:|---|---:|---:|
| 11v11 | semi_pro vs amateur | 6 | 3-1-2 | +0.67 (1.97) | +2.33 / -1.00 | 64.85 | 68.55 |
| 11v11 | professional vs semi_pro | 6 | 1-3-2 | +0.17 (1.47) | +0.67 / -0.33 | 43.88 | 49.51 |
| 11v11 | world_class vs professional | 6 | 4-1-1 | +0.83 (1.17) | +1.00 / +0.67 | 69.66 | 72.06 |
| 11v11 | legendary vs world_class | 6 | 3-3-0 | +0.83 (0.98) | +0.33 / +1.33 | 58.83 | 58.44 |
| 11v11 | legendary vs amateur | 6 | 3-2-1 | +1.33 (2.34) | +1.33 / +1.33 | 72.12 | 69.17 |
| 5v5 | semi_pro vs amateur | 6 | 4-2-0 | +1.83 (1.72) | +1.00 / +2.67 | 54.28 | 66.00 |
| 5v5 | professional vs semi_pro | 6 | 4-1-1 | +0.83 (1.60) | +0.33 / +1.33 | 62.12 | 60.74 |
| 5v5 | world_class vs professional | 6 | 4-2-0 | +2.50 (2.35) | +1.67 / +3.33 | 74.44 | 77.22 |
| 5v5 | legendary vs world_class | 6 | 4-0-2 | +1.83 (3.06) | +3.00 / +0.67 | 61.15 | 61.72 |
| 5v5 | legendary vs amateur | 6 | 6-0-0 | +3.67 (1.03) | +3.67 / +3.67 | 72.81 | 75.32 |

Per seed (higher level first; H = higher level at home):

| format | pairing | seed | higher at | score (higher-lower) | shots | xG | shot share % | xG share % |
|---|---|---:|---|---|---|---|---:|---:|
| 11v11 | semi_pro vs amateur | 1 | H | 2-0 | 5-6 | 1.22-0.53 | 45.45 | 69.63 |
| 11v11 | semi_pro vs amateur | 2 | H | 3-0 | 12-0 | 4.49-0.00 | 100 | 100 |
| 11v11 | semi_pro vs amateur | 3 | H | 2-0 | 14-3 | 3.02-0.42 | 82.35 | 87.90 |
| 11v11 | semi_pro vs amateur | 1 | A | 0-1 | 6-3 | 0.74-0.47 | 66.67 | 61.17 |
| 11v11 | semi_pro vs amateur | 2 | A | 2-4 | 9-15 | 1.46-2.43 | 37.50 | 37.44 |
| 11v11 | semi_pro vs amateur | 3 | A | 1-1 | 4-3 | 0.95-0.77 | 57.14 | 55.15 |
| 11v11 | professional vs semi_pro | 1 | H | 0-1 | 3-7 | 0.80-1.30 | 30 | 38.12 |
| 11v11 | professional vs semi_pro | 2 | H | 1-1 | 6-6 | 1.60-0.67 | 50 | 70.53 |
| 11v11 | professional vs semi_pro | 3 | H | 4-1 | 5-6 | 2.29-1.71 | 45.45 | 57.28 |
| 11v11 | professional vs semi_pro | 1 | A | 2-3 | 6-9 | 1.10-2.56 | 40 | 30.11 |
| 11v11 | professional vs semi_pro | 2 | A | 1-1 | 2-5 | 0.39-1.23 | 28.57 | 24.18 |
| 11v11 | professional vs semi_pro | 3 | A | 1-1 | 9-4 | 1.88-0.57 | 69.23 | 76.83 |
| 11v11 | world_class vs professional | 1 | H | 2-2 | 7-5 | 2.12-1.34 | 58.33 | 61.34 |
| 11v11 | world_class vs professional | 2 | H | 3-1 | 8-4 | 1.91-0.86 | 66.67 | 68.90 |
| 11v11 | world_class vs professional | 3 | H | 1-0 | 12-5 | 2.80-0.64 | 70.59 | 81.34 |
| 11v11 | world_class vs professional | 1 | A | 0-1 | 6-3 | 0.45-0.79 | 66.67 | 36.38 |
| 11v11 | world_class vs professional | 2 | A | 1-0 | 6-1 | 1.75-0.12 | 85.71 | 93.64 |
| 11v11 | world_class vs professional | 3 | A | 2-0 | 7-3 | 1.92-0.20 | 70 | 90.75 |
| 11v11 | legendary vs world_class | 1 | H | 0-0 | 2-2 | 0.44-0.92 | 50 | 32.25 |
| 11v11 | legendary vs world_class | 2 | H | 0-0 | 0-5 | 0.00-0.72 | 0 | 0 |
| 11v11 | legendary vs world_class | 3 | H | 1-0 | 3-0 | 0.81-0.00 | 100 | 100 |
| 11v11 | legendary vs world_class | 1 | A | 2-0 | 7-1 | 1.10-0.10 | 87.50 | 91.68 |
| 11v11 | legendary vs world_class | 2 | A | 0-0 | 4-3 | 0.60-0.40 | 57.14 | 60.12 |
| 11v11 | legendary vs world_class | 3 | A | 3-1 | 7-5 | 1.51-0.76 | 58.33 | 66.58 |
| 11v11 | legendary vs amateur | 1 | H | 3-0 | 5-3 | 0.87-0.29 | 62.50 | 75.06 |
| 11v11 | legendary vs amateur | 2 | H | 0-2 | 6-5 | 0.68-1.47 | 54.55 | 31.70 |
| 11v11 | legendary vs amateur | 3 | H | 3-0 | 8-3 | 1.92-0.89 | 72.73 | 68.21 |
| 11v11 | legendary vs amateur | 1 | A | 0-0 | 2-0 | 0.52-0.00 | 100 | 100 |
| 11v11 | legendary vs amateur | 2 | A | 0-0 | 7-5 | 0.81-0.72 | 58.33 | 52.94 |
| 11v11 | legendary vs amateur | 3 | A | 4-0 | 11-2 | 2.23-0.33 | 84.62 | 87.12 |
| 5v5 | semi_pro vs amateur | 1 | H | 2-2 | 8-9 | 1.59-1.87 | 47.06 | 45.99 |
| 5v5 | semi_pro vs amateur | 2 | H | 4-1 | 13-13 | 3.02-1.74 | 50 | 63.52 |
| 5v5 | semi_pro vs amateur | 3 | H | 1-1 | 11-13 | 2.68-3.70 | 45.83 | 41.95 |
| 5v5 | semi_pro vs amateur | 1 | A | 4-0 | 11-8 | 4.16-0.87 | 57.89 | 82.70 |
| 5v5 | semi_pro vs amateur | 2 | A | 4-3 | 19-8 | 5.95-1.09 | 70.37 | 84.53 |
| 5v5 | semi_pro vs amateur | 3 | A | 3-0 | 12-10 | 3.39-0.99 | 54.55 | 77.32 |
| 5v5 | professional vs semi_pro | 1 | H | 4-2 | 10-6 | 2.61-2.42 | 62.50 | 51.87 |
| 5v5 | professional vs semi_pro | 2 | H | 5-4 | 14-13 | 3.15-3.37 | 51.85 | 48.35 |
| 5v5 | professional vs semi_pro | 3 | H | 3-5 | 12-11 | 3.67-3.91 | 52.17 | 48.41 |
| 5v5 | professional vs semi_pro | 1 | A | 2-0 | 18-12 | 4.37-2.28 | 60 | 65.70 |
| 5v5 | professional vs semi_pro | 2 | A | 2-2 | 16-5 | 4.40-1.42 | 76.19 | 75.64 |
| 5v5 | professional vs semi_pro | 3 | A | 2-0 | 14-6 | 2.69-0.92 | 70 | 74.49 |
| 5v5 | world_class vs professional | 1 | H | 4-2 | 14-4 | 3.41-0.87 | 77.78 | 79.61 |
| 5v5 | world_class vs professional | 2 | H | 4-1 | 15-7 | 3.40-1.41 | 68.18 | 70.60 |
| 5v5 | world_class vs professional | 3 | H | 1-1 | 10-2 | 2.00-0.26 | 83.33 | 88.61 |
| 5v5 | world_class vs professional | 1 | A | 7-1 | 17-7 | 3.68-1.21 | 70.83 | 75.27 |
| 5v5 | world_class vs professional | 2 | A | 2-2 | 12-7 | 3.20-1.74 | 63.16 | 64.79 |
| 5v5 | world_class vs professional | 3 | A | 5-1 | 20-4 | 4.57-0.84 | 83.33 | 84.43 |
| 5v5 | legendary vs world_class | 1 | H | 6-2 | 16-8 | 3.91-2.26 | 66.67 | 63.42 |
| 5v5 | legendary vs world_class | 2 | H | 1-2 | 4-12 | 0.85-2.61 | 25 | 24.50 |
| 5v5 | legendary vs world_class | 3 | H | 6-0 | 12-4 | 2.66-0.49 | 75 | 84.46 |
| 5v5 | legendary vs world_class | 1 | A | 3-0 | 14-10 | 2.73-1.65 | 58.33 | 62.34 |
| 5v5 | legendary vs world_class | 2 | A | 2-1 | 10-3 | 2.29-0.86 | 76.92 | 72.62 |
| 5v5 | legendary vs world_class | 3 | A | 1-3 | 13-7 | 2.49-1.47 | 65 | 62.96 |
| 5v5 | legendary vs amateur | 1 | H | 6-3 | 20-11 | 4.57-3.47 | 64.52 | 56.85 |
| 5v5 | legendary vs amateur | 2 | H | 4-0 | 21-7 | 4.29-1.13 | 75 | 79.16 |
| 5v5 | legendary vs amateur | 3 | H | 5-1 | 19-8 | 5.16-1.20 | 70.37 | 81.08 |
| 5v5 | legendary vs amateur | 1 | A | 6-1 | 22-6 | 5.52-1.08 | 78.57 | 83.61 |
| 5v5 | legendary vs amateur | 2 | A | 2-0 | 13-5 | 2.79-0.84 | 72.22 | 76.78 |
| 5v5 | legendary vs amateur | 3 | A | 5-1 | 16-5 | 4.03-1.38 | 76.19 | 74.44 |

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
| 5v5_semi_pro_vs_amateur_10min_3x1 | 10.67 / 11.67 | 52.33 **high** / 43.30 | 0.67 / 0.33 | 0 **low** / 0 **low** | 0 / 0 | 81.74 / 83.98 |
| 5v5_amateur_vs_semi_pro_10min_3x1 | 8.67 / 14 **high** | 24.17 **low** / 48.09 | 0.67 / 0.67 | 0 **low** / 0.33 | 0 / 0 | 86.58 / 89.21 |
| 5v5_professional_vs_semi_pro_10min_3x1 | 12 / 10 | 33.41 **low** / 72.53 **high** | 1.33 / 0.67 | 0.33 / 0 **low** | 0 / 0 | 86.77 / 85.70 |
| 5v5_semi_pro_vs_professional_10min_3x1 | 7.67 **low** / 16 **high** | 40 / 40.05 | 0.67 / 0.33 | 0 **low** / 0 **low** | 0 / 0 | 86.16 / 87.77 |
| 5v5_world_class_vs_professional_10min_3x1 | 13 **high** / 4.33 **low** | 51.43 **high** / 80.95 **high** | 1 / 0 **low** | 0 **low** / 0 **low** | 0 / 0 | 87.55 / 85.90 |
| 5v5_professional_vs_world_class_10min_3x1 | 6 **low** / 16.33 **high** | 54.76 **high** / 57.12 **high** | 0.67 / 1.67 | 0 **low** / 0.67 **high** | 0 / 0 | 83.73 / 86.57 |
| 5v5_legendary_vs_world_class_10min_3x1 | 10.67 / 8 | 46.53 / 58.33 **high** | 1 / 1.33 | 0.33 / 0.33 | 0 / 0 | 86.33 / 88.19 |
| 5v5_world_class_vs_legendary_10min_3x1 | 6.67 **low** / 12.33 **high** | 66.03 **high** / 36.74 **low** | 1 / 2 | 0.33 / 0 **low** | 0 / 0 | 85.61 / 86.63 |
| 5v5_legendary_vs_amateur_10min_3x1 | 20 **high** / 8.67 | 54.92 **high** / 43.07 | 1.67 / 0.67 | 0.67 **high** / 0.33 | 0 / 0 | 86.06 / 83.40 |
| 5v5_amateur_vs_legendary_10min_3x1 | 5.33 **low** / 17 **high** | 62.22 **high** / 43.58 | 1.33 / 0.67 | 0.33 / 0 **low** | 0 / 0 | 82.44 / 85.33 |
| 11v11_semi_pro_vs_amateur_10min_3x1 | 10.33 **high** / 3 **low** | 45.79 / 33.33 **low** | 1 / 0.67 | 0 **low** / 0.33 | 0 / 0 | 75.21 **low** / 76.10 **low** |
| 11v11_amateur_vs_semi_pro_10min_3x1 | 7 / 6.33 | 37.78 **low** / 56.48 **high** | 0.67 / 0.67 | 0 **low** / 0 **low** | 0 / 0 | 78.09 / 77.16 **low** |
| 11v11_professional_vs_semi_pro_10min_3x1 | 4.67 / 6.33 | 43.33 **low** / 10.32 **low** | 1 / 1.33 | 0.67 **high** / 0 **low** | 0 / 0 | 76.41 **low** / 77.65 **low** |
| 11v11_semi_pro_vs_professional_10min_3x1 | 6 / 5.67 | 59.81 **high** / 59.26 **high** | 1.33 / 0.33 | 0.33 / 0 **low** | 0 / 0 | 78.12 / 78.09 |
| 11v11_world_class_vs_professional_10min_3x1 | 9 **high** / 4.67 | 53.17 / 71.67 **high** | 3 **high** / 1.67 | 0 **low** / 0.33 | 0 / 0 | 75.93 **low** / 76.57 **low** |
| 11v11_professional_vs_world_class_10min_3x1 | 2.33 **low** / 6.33 | 44.44 **low** / 42.06 **low** | 1 / 1.33 | 0 **low** / 0 **low** | 0 / 0 | 76.20 **low** / 77.74 **low** |
| 11v11_legendary_vs_world_class_10min_3x1 | 1.67 **low** / 2.33 **low** | 16.67 **low** / 30 **low** | 1.67 / 1.67 | 0.33 / 0 **low** | 0 / 0 | 72.59 **low** / 77.28 **low** |
| 11v11_world_class_vs_legendary_10min_3x1 | 3 **low** / 6 | 64.44 **high** / 51.19 | 1 / 1.33 | 0.33 / 0.33 | 0 / 0 | 76.71 **low** / 75.79 **low** |
| 11v11_legendary_vs_amateur_10min_3x1 | 6.33 / 3.67 **low** | 53.33 / 42.22 **low** | 1.67 / 0.67 | 0.33 / 0 **low** | 0 / 0 | 76.95 **low** / 80.61 |
| 11v11_amateur_vs_legendary_10min_3x1 | 2.33 **low** / 6.67 | 20 **low** / 32.47 **low** | 1.33 / 1.67 | 0 **low** / 0.33 | 0 / 0 | 79.30 / 79.17 |

## 5v5 semi_pro vs amateur (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty semi_pro --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `c9c42423e3650972` | |
| 2 | `8dcd34c489b0812d` | |
| 3 | `ae4a99ea66d1ad28` | |

Match meta (mean over seeds): goals_total = 3.67, open_play_minutes = 10.01, open_play_pct_of_ticks = 95.39, shots_total = 22.33, ticks_simulated = 37791.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 0.33 | **0.50** |
| goals | 2.33 | 1.33 | **1.83** |
| offsides | 0.33 | 0.33 | **0.33** |
| passes_completed_pct | 82.21 | 86.45 | **84.33** |
| possession_pct | 49.22 | 50.78 | **50** |
| shots | 10.67 | 11.67 | **11.17** |
| shots_on_target | 5.67 | 5.33 | **5.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 10.67 | 11.67 | **11.17** |
| goals_per_shot | 0.22 | 0.13 | **0.17** |
| mean_distance_m | 10.61 | 11.07 | **10.84** |
| outside_box_pct | 45.78 | 48.15 | **46.96** |
| penalties | 0 | 0 | **0** |
| per_10min | 10.65 | 11.65 | **11.15** |
| sot_pct | 52.33 | 43.30 | **47.82** |
| xg | 2.43 | 2.44 | **2.43** |
| xg_per_10min | 2.43 | 2.43 | **2.43** |
| xg_per_shot | 0.22 | 0.21 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 170.1 | 166.8 | **168.4** |
| clearances_per_10min | 2.33 | 1.67 | **2.00** |
| completion.ground_pct | 86.36 | 85.90 | **86.13** |
| completion.lofted_pct | 36.31 | 55.56 | **45.93** |
| completion.switch_pct | 0 | 41.67 | **20.83** |
| completion.through_pct | 79.39 | 78.54 | **78.96** |
| completion_pct | 81.74 | 83.98 | **82.86** |
| forward_share_pct | 47.26 | 46.41 | **46.83** |
| ground_share_pct | 62.05 | 81.00 | **71.52** |
| intercepted_pct | 15.82 | 13.83 | **14.82** |
| lofted_share_pct | 4.37 | 2.82 | **3.60** |
| mean_length_m | 12.46 | 11.83 | **12.14** |
| restart_passes_per_10min | 9.65 | 7.99 | **8.82** |
| switch_share_pct | 0.77 | 0.97 | **0.87** |
| through_share_pct | 33.58 | 16.18 | **24.88** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 18.98 | 27.96 | **23.47** |
| interceptions_per_10min | 22.97 | 26.97 | **24.97** |
| tackle_attempts_per_10min | 12.99 | 7.33 | **10.16** |
| tackle_success_pct | 59.18 | 76.67 | **67.92** |
| tackles_won_per_10min | 7.66 | 5.66 | **6.66** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.41 | 0.37 | **0.39** |
| closing_down_median_s | 0.12 | 0.09 | **0.10** |
| closing_down_unpressed_pct | 48.99 | 44.43 | **46.71** |
| pressure_share_pct | 30.75 | 36.17 | **33.46** |
| receptions_per_10min | 182.1 | 181.1 | **181.6** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 3.70 | 6.36 | **5.03** |
| goals_within_10s_per_10min | 0.33 | 0.67 | **0.50** |
| high_turnovers_won_per_10min | 9.32 | 9.32 | **9.32** |
| shot_pct_of_high_turnovers | 29.67 | 48.96 | **39.32** |
| shots_within_10s_per_10min | 2.66 | 4.33 | **3.49** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.33 | **0.33** |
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
| carrier_episodes_per_10min | 12.98 | 12.66 | **12.82** |
| controlled_player_episodes_per_10min | 67.92 | 67.58 | **67.75** |
| episodes_per_10min | 92.88 | 92.88 | **92.88** |
| initiated_per_10min | 46.28 | 46.60 | **46.44** |
| off_ball_episodes_per_10min | 67.24 | 67.24 | **67.24** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 19.44 | 33.10 | **26.27** |
| catches | 1.67 | 1.67 | **1.67** |
| claims_non_save | 2.33 | 0.67 | **1.50** |
| dive.count | 5.67 | 4.33 | **5** |
| dive.down_max_ticks | 47.67 | 34.33 | **41** |
| dive.down_mean_ticks | 21.98 | 16.81 | **19.40** |
| dive.duration_max_ticks | 70.33 | 48 | **59.17** |
| dive.duration_mean_ticks | 36.89 | 30.69 | **33.79** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0 | **0.17** |
| dive.in_goal_scored_pct | 15.87 | 0 | **7.94** |
| dive.live_ball_down.airborne_ticks_per_10min | 75.19 | 60.85 | **68.02** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 84.51 | 72.17 | **78.34** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 14.64 | 20.61 | **17.63** |
| dive.live_ball_down_ticks | 99.33 | 93 | **96.17** |
| dive.live_ball_down_ticks_per_10min | 99.15 | 92.77 | **95.96** |
| dive.per_10min | 5.66 | 4.32 | **4.99** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 73.30 | 63.21 | **68.26** |
| excursion_mean_s | 0.03 | 0.32 | **0.18** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 4 | 2.33 | **3.17** |
| goals_conceded | 1.33 | 2.33 | **1.83** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 1.33 | **1** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.24 | 1.53 | **1.39** |
| hands.hold_mean_s | 1.27 | 0.99 | **1.13** |
| hands.holds | 2 | 2 | **2** |
| line_dist_at_conceded_shot_mean_m | 2.82 | 2.72 | **2.77** |
| line_dist_max_m | 5.18 | 5.92 | **5.55** |
| line_dist_mean_m | 3.09 | 3.05 | **3.07** |
| parries | 4 | 3 | **3.50** |
| parry_central_rest_pct | 11.11 | 0 | **5.56** |
| pct_outside_6yd | 0.01 | 0.05 | **0.03** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 0.33 | 0.67 | **0.50** |
| rush_per_10min | 0.33 | 0.67 | **0.50** |
| saves | 6 | 5.33 | **5.67** |
| tips_over | 0.33 | 0.67 | **0.50** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 10.21 | 10.26 | **10.23** |
| attacking.anchor_dist_m.forward | 12.66 | 12.99 | **12.82** |
| attacking.anchor_dist_m.goalkeeper | 1.14 | 1.15 | **1.14** |
| attacking.anchor_dist_m.midfielder | 17.38 | 16.68 | **17.03** |
| attacking.anchor_dist_shape_m.defender | 5.39 | 5.51 | **5.45** |
| attacking.anchor_dist_shape_m.forward | 9.50 | 9.60 | **9.55** |
| attacking.anchor_dist_shape_m.midfielder | 10.56 | 10.44 | **10.50** |
| attacking.bbox_area_m2 | 361.4 | 333.7 | **347.6** |
| attacking.bbox_depth_m | 20.41 | 19.68 | **20.04** |
| attacking.bbox_width_m | 17.58 | 17.10 | **17.34** |
| attacking.length_m | 20.41 | 19.68 | **20.04** |
| attacking.nearest_mate_mean_m | 11.13 | 10.75 | **10.94** |
| attacking.nearest_mate_p10_m | 4.43 | 4.16 | **4.29** |
| attacking.pct_of_open_play | 47.68 | 52.32 | **50** |
| attacking.stretch_m | 9.97 | 9.63 | **9.80** |
| attacking.width_m | 17.58 | 17.10 | **17.34** |
| defending.anchor_dist_m.defender | 8.42 | 8.68 | **8.55** |
| defending.anchor_dist_m.forward | 15.49 | 16.57 | **16.03** |
| defending.anchor_dist_m.goalkeeper | 1.35 | 1.39 | **1.37** |
| defending.anchor_dist_m.midfielder | 15.26 | 15.43 | **15.35** |
| defending.anchor_dist_shape_m.defender | 7.68 | 7.79 | **7.73** |
| defending.anchor_dist_shape_m.forward | 8.72 | 9.10 | **8.91** |
| defending.anchor_dist_shape_m.midfielder | 8.91 | 8.81 | **8.86** |
| defending.bbox_area_m2 | 300.6 | 273.4 | **287.0** |
| defending.bbox_depth_m | 16.53 | 15.60 | **16.06** |
| defending.bbox_width_m | 17.49 | 16.99 | **17.24** |
| defending.length_m | 16.53 | 15.60 | **16.06** |
| defending.line_x_std_m | 4.79 | 4.41 | **4.60** |
| defending.line_x_variance_m2 | 33.95 | 29.44 | **31.70** |
| defending.nearest_mate_mean_m | 10.44 | 9.96 | **10.20** |
| defending.nearest_mate_p10_m | 5.54 | 4.96 | **5.25** |
| defending.pct_of_open_play | 52.32 | 47.68 | **50** |
| defending.pct_outfield_behind_ball | 62.35 | 60.93 | **61.64** |
| defending.stretch_m | 8.76 | 8.38 | **8.57** |
| defending.swarm2_pct | 0 | 0.19 | **0.10** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 17.49 | 16.99 | **17.24** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 29.97 | 29.63 | **29.80** |
| counterpress_pct | 40.40 | 42.61 | **41.51** |
| forward_recovery_speed_mps_0_5s | 6.22 | 5.77 | **6.00** |
| forward_sprint_share_0_5s | 55.45 | 46.93 | **51.19** |
| forward_sprint_share_0_5s_7mps | 44.02 | 36.25 | **40.14** |
| forwards_staying_high_mean | 0.82 | 0.79 | **0.81** |
| in_shape_at_turnover_pct | 31.44 | 30.51 | **30.98** |
| mid_recovery_speed_mps_0_5s | 6.20 | 6.15 | **6.17** |
| mid_sprint_share_0_5s | 55.38 | 54.38 | **54.88** |
| mid_sprint_share_0_5s_7mps | 44.59 | 43.66 | **44.12** |
| outfield_stamina_end_permille | 987.9 | 987.2 | **987.6** |
| pct_outfield_behind_ball_at_3s | 63.01 | 57.48 | **60.24** |
| pct_outfield_behind_ball_at_6s | 65.71 | 59.68 | **62.70** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 9.19 | 7.53 | **8.36** |
| time_to_shape_s | 1.51 | 1.39 | **1.45** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 30.98 | 27.52 | **29.25** |
| time_to_shape_static_s | 1.77 | 1.47 | **1.62** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.27 | 23.33 | **22.80** |
| cluster_pct | 2.90 | 2.31 | **2.61** |
| depth_m | 20.49 | 20.01 | **20.25** |
| forward_options_mean | 0.17 | 0.16 | **0.16** |
| nearest_option_dist_m | 12.85 | 12.78 | **12.81** |
| open_options_mean | 1.25 | 1.28 | **1.27** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 57.59 | 68.53 | **63.06** |
| passes_completed_tracked | 136.3 | 138 | **137.2** |
| release_pass_completed_pct | 61.45 | 68.38 | **64.91** |
| releases_per_10min | 23.64 | 10.98 | **17.31** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 5.99 | 4.33 | **5.16** |
| ticks_with_le1_option_pct | 54.07 | 55.81 | **54.94** |
| width_m | 17.51 | 16.96 | **17.23** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.00 | 12.03 | **12.01** |
| accel_gt10_pct | 44.90 | 44.51 | **44.70** |
| accel_mean_mps2 | 11.96 | 11.99 | **11.98** |
| class_time_pct.0 | 11.81 | 12.54 | **12.17** |
| class_time_pct.1 | 7.80 | 7.33 | **7.56** |
| class_time_pct.2 | 61.61 | 60.79 | **61.20** |
| class_time_pct.3 | 18.78 | 19.35 | **19.07** |
| dspeed_max_mps_per_tick | 6.52 | 6.65 | **6.58** |
| heading_change_p95_deg_per_tick_gt3mps | 4.59 | 4.54 | **4.56** |
| heading_change_pct.0_10 | 98.01 | 97.96 | **97.99** |
| heading_change_pct.10_45 | 1.98 | 2.02 | **2.00** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 12.48 | 11.12 | **11.80** |
| lateral_accel_mean_mps2 | 8.13 | 8.01 | **8.07** |
| reversals_per_player_min | 0 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 102.3 | 85.00 | **93.66** |
| side_flips_by_class.0_share_pct | 42.37 | 38.89 | **40.63** |
| side_flips_by_class.1_per_player_min | 26.14 | 24.24 | **25.19** |
| side_flips_by_class.1_share_pct | 7.13 | 6.51 | **6.82** |
| side_flips_by_class.2_per_player_min | 18.94 | 19.54 | **19.24** |
| side_flips_by_class.2_share_pct | 40.92 | 43.39 | **42.15** |
| side_flips_by_class.3_per_player_min | 14.55 | 15.89 | **15.22** |
| side_flips_by_class.3_share_pct | 9.59 | 11.21 | **10.40** |
| side_flips_cause.desired_per_player_min | 12.39 | 11.87 | **12.13** |
| side_flips_cause.filter_per_player_min | 13.39 | 13.06 | **13.22** |
| side_flips_cause.limiter_per_player_min | 1.25 | 1.13 | **1.19** |
| side_flips_cause.sampler_per_player_min | 1.49 | 1.34 | **1.42** |
| side_flips_per_player_min | 28.52 | 27.39 | **27.96** |
| side_flips_schmitt_per_player_min | 41.78 | 41.19 | **41.49** |
| side_flips_speed_ge3_per_player_min | 37.90 | 36.24 | **37.07** |
| side_flips_speed_lt3_per_player_min | 11.25 | 10.85 | **11.05** |
| speed_oscillation_pct | 4.89 | 5.01 | **4.95** |
| turn_rate_mean_deg_per_s | 108.1 | 106.5 | **107.3** |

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
| correction_vel_corrected_p50_mps | 0.46 | 0.45 | **0.46** |
| correction_vel_corrected_p99_mps | 11.35 | 11.03 | **11.19** |
| correction_vel_corrected_pct | 0.08 | 0.08 | **0.08** |
| correction_vel_max_mps | 12.38 | 12.02 | **12.20** |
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
| cruise_over72_pct | 30.34 | 29.81 | **30.07** |
| dual_chaser_pct_of_loose | 15.16 | 16.72 | **15.94** |
| dual_chaser_ticks_per_min | 291.0 | 320.6 | **305.8** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.20 | 0.22 | **0.21** |
| max_simultaneous_chasers | 4 | 3.67 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4 | 5.33 | **4.67** |
| headers_clear | 1 | 1.67 | **1.33** |
| headers_pass | 1.67 | 2 | **1.83** |
| headers_shot | 1.33 | 1.67 | **1.50** |
| jumps_gk | 6.33 | 4.33 | **5.33** |
| jumps_outfield | 9.67 | 10 | **9.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.04 | 16.06 | 31-46 |
| width_m | 17.34 | 17.24 | 35-48 |
| stretch_m | 9.80 | 8.57 | 7-16 |
| nearest_mate_mean_m | 10.94 | 10.20 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.29 | 5.25 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 amateur vs semi_pro (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `8aadd7c1ad739826` | |
| 2 | `a33d870bb57cbcf9` | |
| 3 | `20d73c60702631ce` | |

Match meta (mean over seeds): goals_total = 4.67, open_play_minutes = 10, open_play_pct_of_ticks = 94.73, shots_total = 22.67, ticks_simulated = 38012.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 0.67 | **0.67** |
| goals | 1 | 3.67 | **2.33** |
| offsides | 0.67 | 1.33 | **1** |
| passes_completed_pct | 89.68 | 88.22 | **88.95** |
| possession_pct | 48.31 | 51.69 | **50** |
| shots | 8.67 | 14 | **11.33** |
| shots_on_target | 2 | 7 | **4.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 8.67 | 14 | **11.33** |
| goals_per_shot | 0.12 | 0.27 | **0.20** |
| mean_distance_m | 14.54 | 8.45 | **11.49** |
| outside_box_pct | 87.50 | 33.25 | **60.38** |
| penalties | 0 | 0 | **0** |
| per_10min | 8.67 | 14 | **11.33** |
| sot_pct | 24.17 | 48.09 | **36.13** |
| xg | 0.98 | 4.50 | **2.74** |
| xg_per_10min | 0.98 | 4.50 | **2.74** |
| xg_per_shot | 0.11 | 0.32 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 160.3 | 181.3 | **170.8** |
| clearances_per_10min | 0.33 | 2.33 | **1.33** |
| completion.ground_pct | 87.08 | 93.40 | **90.24** |
| completion.lofted_pct | 0 | 49.44 | **24.72** |
| completion.switch_pct | 100 | 75 | **87.50** |
| completion.through_pct | 88.76 | 82.57 | **85.67** |
| completion_pct | 86.58 | 89.21 | **87.89** |
| forward_share_pct | 52.32 | 45.14 | **48.73** |
| ground_share_pct | 77.98 | 69.83 | **73.91** |
| intercepted_pct | 12.35 | 8.99 | **10.67** |
| lofted_share_pct | 0.88 | 2.90 | **1.89** |
| mean_length_m | 12.05 | 11.91 | **11.98** |
| restart_passes_per_10min | 10.67 | 6.33 | **8.50** |
| switch_share_pct | 0.20 | 0.55 | **0.38** |
| through_share_pct | 21.14 | 27.27 | **24.20** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 19.67 | 13.67 | **16.67** |
| interceptions_per_10min | 16.33 | 19 | **17.67** |
| tackle_attempts_per_10min | 10 | 17 | **13.50** |
| tackle_success_pct | 82.41 | 66.76 | **74.58** |
| tackles_won_per_10min | 8.33 | 11 | **9.67** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.34 | 0.37 | **0.35** |
| closing_down_median_s | 0.02 | 0.08 | **0.05** |
| closing_down_unpressed_pct | 45.33 | 47.97 | **46.65** |
| pressure_share_pct | 38.16 | 34.10 | **36.13** |
| receptions_per_10min | 200.7 | 178 | **189.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 23.25 | **11.63** |
| goals_within_10s_per_10min | 0 | 2 | **1** |
| high_turnovers_won_per_10min | 3.67 | 10.33 | **7** |
| shot_pct_of_high_turnovers | 42.22 | 38.33 | **40.28** |
| shots_within_10s_per_10min | 1.67 | 4.33 | **3** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0 | **0** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 0.67 | **0.67** |
| fouls.challenge_per_10min | 0.67 | 0.33 | **0.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0.33 | **0.17** |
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
| carrier_episodes_per_10min | 11 | 14.67 | **12.83** |
| controlled_player_episodes_per_10min | 62 | 64 | **63** |
| episodes_per_10min | 87.33 | 87.33 | **87.33** |
| initiated_per_10min | 44.33 | 43 | **43.67** |
| off_ball_episodes_per_10min | 61.67 | 61.67 | **61.67** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 54.76 | 50 | **52.38** |
| catches | 1.67 | 0.67 | **1.17** |
| claims_non_save | 1 | 1 | **1** |
| dive.count | 5.33 | 2.67 | **4** |
| dive.down_max_ticks | 50 | 24.67 | **37.33** |
| dive.down_mean_ticks | 28.81 | 19.33 | **24.07** |
| dive.duration_max_ticks | 75 | 43.67 | **59.33** |
| dive.duration_mean_ticks | 41.31 | 35 | **38.15** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 11.11 | 0 | **5.56** |
| dive.live_ball_down.airborne_ticks_per_10min | 71 | 46.33 | **58.67** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 77 | 53 | **65** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 6.67 | 4.33 | **5.50** |
| dive.live_ball_down_ticks | 83.67 | 57.33 | **70.50** |
| dive.live_ball_down_ticks_per_10min | 83.67 | 57.33 | **70.50** |
| dive.per_10min | 5.33 | 2.67 | **4** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 81.39 | 63.78 | **72.58** |
| excursion_mean_s | 0.17 | 0 | **0.09** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 2.67 | 1.67 | **2.17** |
| goals_conceded | 3.67 | 1 | **2.33** |
| goals_conceded_gk_gt3m_off_line | 1 | 1 | **1** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.90 | 1.24 | **1.07** |
| hands.hold_mean_s | 0.88 | 1.42 | **1.15** |
| hands.holds | 1.67 | 1 | **1.33** |
| line_dist_at_conceded_shot_mean_m | 1.60 | 1.04 | **1.32** |
| line_dist_max_m | 5.77 | 4.84 | **5.31** |
| line_dist_mean_m | 3.06 | 3.15 | **3.10** |
| parries | 3 | 0.67 | **1.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.06 | 0 | **0.03** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 1.67 | 0 | **0.83** |
| rush_per_10min | 1.67 | 0 | **0.83** |
| saves | 4.67 | 1.33 | **3** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.05 | 9.77 | **9.41** |
| attacking.anchor_dist_m.forward | 12.53 | 11.72 | **12.12** |
| attacking.anchor_dist_m.goalkeeper | 1.13 | 1.08 | **1.10** |
| attacking.anchor_dist_m.midfielder | 15.01 | 16.49 | **15.75** |
| attacking.anchor_dist_shape_m.defender | 5.09 | 4.88 | **4.99** |
| attacking.anchor_dist_shape_m.forward | 9.09 | 8.29 | **8.69** |
| attacking.anchor_dist_shape_m.midfielder | 8.73 | 9.32 | **9.02** |
| attacking.bbox_area_m2 | 325.8 | 381.0 | **353.4** |
| attacking.bbox_depth_m | 19.64 | 21.79 | **20.72** |
| attacking.bbox_width_m | 16.71 | 17.60 | **17.15** |
| attacking.length_m | 19.64 | 21.79 | **20.72** |
| attacking.nearest_mate_mean_m | 10.66 | 11.58 | **11.12** |
| attacking.nearest_mate_p10_m | 4.34 | 4.57 | **4.46** |
| attacking.pct_of_open_play | 50.43 | 49.57 | **50** |
| attacking.stretch_m | 9.53 | 10.37 | **9.95** |
| attacking.width_m | 16.71 | 17.60 | **17.15** |
| defending.anchor_dist_m.defender | 8.37 | 7.84 | **8.11** |
| defending.anchor_dist_m.forward | 16.91 | 14.78 | **15.84** |
| defending.anchor_dist_m.goalkeeper | 1.37 | 1.23 | **1.30** |
| defending.anchor_dist_m.midfielder | 14.40 | 13.45 | **13.92** |
| defending.anchor_dist_shape_m.defender | 7.93 | 7.41 | **7.67** |
| defending.anchor_dist_shape_m.forward | 8.72 | 8.49 | **8.61** |
| defending.anchor_dist_shape_m.midfielder | 6.94 | 7.30 | **7.12** |
| defending.bbox_area_m2 | 254.5 | 297.3 | **275.9** |
| defending.bbox_depth_m | 14.95 | 16.50 | **15.72** |
| defending.bbox_width_m | 16.56 | 17.45 | **17.01** |
| defending.length_m | 14.95 | 16.50 | **15.72** |
| defending.line_x_std_m | 4.04 | 4.77 | **4.40** |
| defending.line_x_variance_m2 | 24.91 | 33.39 | **29.15** |
| defending.nearest_mate_mean_m | 9.61 | 10.47 | **10.04** |
| defending.nearest_mate_p10_m | 4.98 | 5.46 | **5.22** |
| defending.pct_of_open_play | 49.57 | 50.43 | **50** |
| defending.pct_outfield_behind_ball | 58.72 | 67.78 | **63.25** |
| defending.stretch_m | 8.10 | 8.74 | **8.42** |
| defending.swarm2_pct | 0.09 | 0 | **0.04** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.56 | 17.45 | **17.01** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 30.33 | 23.67 | **27** |
| counterpress_pct | 33.81 | 31.18 | **32.50** |
| forward_recovery_speed_mps_0_5s | 5.78 | 6.15 | **5.96** |
| forward_sprint_share_0_5s | 47.22 | 54.11 | **50.67** |
| forward_sprint_share_0_5s_7mps | 37.29 | 41.94 | **39.62** |
| forwards_staying_high_mean | 0.85 | 0.84 | **0.85** |
| in_shape_at_turnover_pct | 30.03 | 38.48 | **34.25** |
| mid_recovery_speed_mps_0_5s | 6.18 | 6.17 | **6.18** |
| mid_sprint_share_0_5s | 55.91 | 55.20 | **55.55** |
| mid_sprint_share_0_5s_7mps | 43.63 | 43.40 | **43.52** |
| outfield_stamina_end_permille | 985.2 | 989.1 | **987.2** |
| pct_outfield_behind_ball_at_3s | 53.08 | 64.51 | **58.79** |
| pct_outfield_behind_ball_at_6s | 59.90 | 70.99 | **65.44** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 20.71 | 1.28 | **11.00** |
| time_to_shape_s | 1.52 | 1.56 | **1.54** |
| time_to_shape_static_capped_pct | 5.25 | 1.75 | **3.50** |
| time_to_shape_static_excluded_pct | 42.14 | 16.32 | **29.23** |
| time_to_shape_static_s | 1.60 | 1.44 | **1.52** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 23.44 | 25.23 | **24.33** |
| cluster_pct | 0.97 | 1.79 | **1.38** |
| depth_m | 19.54 | 21.54 | **20.54** |
| forward_options_mean | 0.20 | 0.14 | **0.17** |
| nearest_option_dist_m | 12.45 | 13.21 | **12.83** |
| open_options_mean | 1.26 | 1.19 | **1.23** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 66.99 | 66.38 | **66.68** |
| passes_completed_tracked | 138 | 160 | **149** |
| release_pass_completed_pct | 73.98 | 60.46 | **67.22** |
| releases_per_10min | 9 | 16.67 | **12.83** |
| run_abandon_per_10min | 0 | 0.33 | **0.17** |
| runs_in_behind_per_10min | 3.33 | 3.33 | **3.33** |
| ticks_with_le1_option_pct | 56.52 | 58.17 | **57.35** |
| width_m | 16.98 | 17.75 | **17.37** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.05 | 11.84 | **11.95** |
| accel_gt10_pct | 45.00 | 43.84 | **44.42** |
| accel_mean_mps2 | 11.99 | 11.79 | **11.89** |
| class_time_pct.0 | 12.03 | 11.80 | **11.91** |
| class_time_pct.1 | 8.05 | 7.78 | **7.91** |
| class_time_pct.2 | 60.10 | 60.36 | **60.23** |
| class_time_pct.3 | 19.82 | 20.06 | **19.94** |
| dspeed_max_mps_per_tick | 6.48 | 6.77 | **6.63** |
| heading_change_p95_deg_per_tick_gt3mps | 4.54 | 4.56 | **4.55** |
| heading_change_pct.0_10 | 97.91 | 98.03 | **97.97** |
| heading_change_pct.10_45 | 2.08 | 1.96 | **2.02** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 11.44 | 12.00 | **11.72** |
| lateral_accel_mean_mps2 | 7.85 | 8.16 | **8.00** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 86.41 | 103.9 | **95.17** |
| side_flips_by_class.0_share_pct | 38.06 | 44.13 | **41.10** |
| side_flips_by_class.1_per_player_min | 25.80 | 25.45 | **25.62** |
| side_flips_by_class.1_share_pct | 7.58 | 7.16 | **7.37** |
| side_flips_by_class.2_per_player_min | 19.75 | 17.65 | **18.70** |
| side_flips_by_class.2_share_pct | 43.45 | 38.36 | **40.90** |
| side_flips_by_class.3_per_player_min | 15.07 | 14.33 | **14.70** |
| side_flips_by_class.3_share_pct | 10.91 | 10.35 | **10.63** |
| side_flips_cause.desired_per_player_min | 12.25 | 12.43 | **12.34** |
| side_flips_cause.filter_per_player_min | 12.77 | 12.53 | **12.65** |
| side_flips_cause.limiter_per_player_min | 0.89 | 1.25 | **1.07** |
| side_flips_cause.sampler_per_player_min | 1.43 | 1.59 | **1.51** |
| side_flips_per_player_min | 27.33 | 27.80 | **27.57** |
| side_flips_schmitt_per_player_min | 41.16 | 39.87 | **40.51** |
| side_flips_speed_ge3_per_player_min | 35.90 | 37.75 | **36.82** |
| side_flips_speed_lt3_per_player_min | 11.67 | 10.11 | **10.89** |
| speed_oscillation_pct | 5.18 | 4.99 | **5.08** |
| turn_rate_mean_deg_per_s | 107.3 | 107.0 | **107.2** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.07 | 0.07 | **0.07** |
| any.events_per_min | 0.10 | 0.10 | **0.10** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.03 | 0.03 | **0.03** |
| any.ticks_per_min | 0.10 | 0.10 | **0.10** |
| correction_vel_corrected_p50_mps | 0.42 | 0.38 | **0.40** |
| correction_vel_corrected_p99_mps | 12.03 | 11.83 | **11.93** |
| correction_vel_corrected_pct | 0.07 | 0.07 | **0.07** |
| correction_vel_max_mps | 13.20 | 12.96 | **13.08** |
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
| teammate.depth_max_m | 0 | 0.07 | **0.04** |
| teammate.depth_mean_m | 0 | 0.07 | **0.04** |
| teammate.events_per_min | 0 | 0.07 | **0.03** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0 | 0.03 | **0.02** |
| teammate.ticks_per_min | 0 | 0.10 | **0.05** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 2 | 2 | **2** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.44 | 7.44 | **7.44** |
| depth.mean_cm | 11.13 | 11.13 | **11.13** |
| depth.onset_closing_speed_mean_mps | 3.81 | 3.81 | **3.81** |
| depth.onset_closing_speed_shallow_mean_mps | 3.81 | 3.81 | **3.81** |
| depth.restart_onset_episodes_per_10min | 0.33 | 0.33 | **0.33** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 28.72 | 28.44 | **28.58** |
| dual_chaser_pct_of_loose | 17.32 | 14.89 | **16.11** |
| dual_chaser_ticks_per_min | 316.2 | 272.2 | **294.2** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.13 | 0.10 | **0.11** |
| max_simultaneous_chasers | 3.33 | 3.33 | **3.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 1.67 | 2.67 | **2.17** |
| headers_clear | 0.67 | 0.67 | **0.67** |
| headers_pass | 1 | 0.33 | **0.67** |
| headers_shot | 0 | 1.67 | **0.83** |
| jumps_gk | 6.67 | 3 | **4.83** |
| jumps_outfield | 5.67 | 6.67 | **6.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.72 | 15.72 | 31-46 |
| width_m | 17.15 | 17.01 | 35-48 |
| stretch_m | 9.95 | 8.42 | 7-16 |
| nearest_mate_mean_m | 11.12 | 10.04 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.46 | 5.22 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs semi_pro (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `bc42aa595b436218` | |
| 2 | `aff46c4e16d96297` | |
| 3 | `0225dec8a25cc8a4` | |

Match meta (mean over seeds): goals_total = 7.67, open_play_minutes = 10.01, open_play_pct_of_ticks = 92.25, shots_total = 22, ticks_simulated = 39074

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 0.67 | **1** |
| goals | 4 | 3.67 | **3.83** |
| offsides | 1 | 0.67 | **0.83** |
| passes_completed_pct | 87.20 | 85.61 | **86.40** |
| possession_pct | 47.56 | 52.44 | **50** |
| shots | 12 | 10 | **11** |
| shots_on_target | 4 | 7 | **5.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 12 | 10 | **11** |
| goals_per_shot | 0.34 | 0.37 | **0.35** |
| mean_distance_m | 9.63 | 7.99 | **8.81** |
| outside_box_pct | 34.52 | 27.43 | **30.98** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 11.99 | 9.99 | **10.99** |
| sot_pct | 33.41 | 72.53 | **52.97** |
| xg | 3.14 | 3.23 | **3.19** |
| xg_per_10min | 3.14 | 3.23 | **3.18** |
| xg_per_shot | 0.26 | 0.34 | **0.30** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 205.1 | 196.8 | **200.9** |
| clearances_per_10min | 3.33 | 1.00 | **2.16** |
| completion.ground_pct | 92.45 | 89.92 | **91.18** |
| completion.lofted_pct | 50 | 38.89 | **44.44** |
| completion.switch_pct | 75 | 46.67 | **60.83** |
| completion.through_pct | 79.78 | 82.39 | **81.08** |
| completion_pct | 86.77 | 85.70 | **86.24** |
| forward_share_pct | 49.94 | 49.97 | **49.96** |
| ground_share_pct | 61.15 | 63.14 | **62.14** |
| intercepted_pct | 12.15 | 12.78 | **12.47** |
| lofted_share_pct | 2.55 | 3.08 | **2.82** |
| mean_length_m | 11.61 | 12.14 | **11.88** |
| restart_passes_per_10min | 8.99 | 11.65 | **10.32** |
| switch_share_pct | 0.48 | 1.13 | **0.80** |
| through_share_pct | 36.30 | 33.77 | **35.04** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 24.64 | 24.64 | **24.64** |
| interceptions_per_10min | 24.97 | 24.64 | **24.80** |
| tackle_attempts_per_10min | 28.97 | 22.97 | **25.97** |
| tackle_success_pct | 55.62 | 55.08 | **55.35** |
| tackles_won_per_10min | 15.98 | 12.98 | **14.48** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.29 | 0.29 | **0.29** |
| closing_down_median_s | 0.07 | 0.07 | **0.07** |
| closing_down_unpressed_pct | 49.27 | 47.61 | **48.44** |
| pressure_share_pct | 34.43 | 33.31 | **33.87** |
| receptions_per_10min | 218.4 | 226.7 | **222.6** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 19.63 | 8.12 | **13.87** |
| goals_within_10s_per_10min | 2.00 | 1.00 | **1.50** |
| high_turnovers_won_per_10min | 9.98 | 12.65 | **11.32** |
| shot_pct_of_high_turnovers | 37.04 | 28.85 | **32.94** |
| shots_within_10s_per_10min | 3.66 | 3.66 | **3.66** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 1 | **0.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 0.67 | **1** |
| fouls.challenge_per_10min | 1.33 | 0.67 | **1.00** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 0.67 | **1.00** |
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
| carrier_episodes_per_10min | 16.32 | 13.32 | **14.82** |
| controlled_player_episodes_per_10min | 54.93 | 60.25 | **57.59** |
| episodes_per_10min | 85.56 | 85.56 | **85.56** |
| initiated_per_10min | 43.61 | 41.95 | **42.78** |
| off_ball_episodes_per_10min | 55.93 | 55.93 | **55.93** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 25.40 | 11.11 | **18.25** |
| catches | 1.33 | 0.33 | **0.83** |
| claims_non_save | 0.67 | 1.67 | **1.17** |
| dive.count | 4 | 5 | **4.50** |
| dive.down_max_ticks | 28.33 | 44.33 | **36.33** |
| dive.down_mean_ticks | 16.86 | 21.16 | **19.01** |
| dive.duration_max_ticks | 33.67 | 64 | **48.83** |
| dive.duration_mean_ticks | 24.03 | 34.74 | **29.38** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 8.33 | 17.78 | **13.06** |
| dive.live_ball_down.airborne_ticks_per_10min | 52.30 | 37.94 | **45.12** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 59.30 | 51.94 | **55.62** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 16.66 | 5.99 | **11.33** |
| dive.live_ball_down_ticks | 76 | 58 | **67** |
| dive.live_ball_down_ticks_per_10min | 75.96 | 57.93 | **66.95** |
| dive.per_10min | 4.00 | 5.00 | **4.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 48.75 | 68.18 | **58.47** |
| excursion_mean_s | 0.26 | 0.06 | **0.16** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 2 | 2 | **2** |
| goals_conceded | 3.67 | 4 | **3.83** |
| goals_conceded_gk_gt3m_off_line | 1 | 2 | **1.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.18 | 0.51 | **0.84** |
| hands.hold_mean_s | 0.89 | 1.52 | **1.20** |
| hands.holds | 2 | 0.33 | **1.17** |
| line_dist_at_conceded_shot_mean_m | 1.99 | 2.73 | **2.36** |
| line_dist_max_m | 5.83 | 5.26 | **5.55** |
| line_dist_mean_m | 3.11 | 3.10 | **3.11** |
| parries | 2.67 | 1 | **1.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.08 | 0.02 | **0.05** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.67 | **0.33** |
| rush_count | 1.67 | 0.67 | **1.17** |
| rush_per_10min | 1.66 | 0.67 | **1.17** |
| saves | 4.33 | 2 | **3.17** |
| tips_over | 0.33 | 0.67 | **0.50** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.77 | 9.09 | **8.93** |
| attacking.anchor_dist_m.forward | 12.34 | 11.97 | **12.16** |
| attacking.anchor_dist_m.goalkeeper | 1.09 | 1.08 | **1.08** |
| attacking.anchor_dist_m.midfielder | 15.77 | 15.04 | **15.40** |
| attacking.anchor_dist_shape_m.defender | 4.77 | 4.99 | **4.88** |
| attacking.anchor_dist_shape_m.forward | 9.00 | 9.06 | **9.03** |
| attacking.anchor_dist_shape_m.midfielder | 9.55 | 8.42 | **8.98** |
| attacking.bbox_area_m2 | 340.1 | 346.4 | **343.2** |
| attacking.bbox_depth_m | 20.42 | 20.50 | **20.46** |
| attacking.bbox_width_m | 16.48 | 16.93 | **16.70** |
| attacking.length_m | 20.42 | 20.50 | **20.46** |
| attacking.nearest_mate_mean_m | 10.76 | 10.99 | **10.88** |
| attacking.nearest_mate_p10_m | 4.01 | 4.34 | **4.17** |
| attacking.pct_of_open_play | 48.70 | 51.30 | **50** |
| attacking.stretch_m | 9.69 | 9.82 | **9.76** |
| attacking.width_m | 16.48 | 16.93 | **16.70** |
| defending.anchor_dist_m.defender | 7.42 | 8.13 | **7.77** |
| defending.anchor_dist_m.forward | 16.15 | 15.50 | **15.83** |
| defending.anchor_dist_m.goalkeeper | 1.29 | 1.30 | **1.30** |
| defending.anchor_dist_m.midfielder | 13.97 | 13.62 | **13.79** |
| defending.anchor_dist_shape_m.defender | 7.35 | 7.67 | **7.51** |
| defending.anchor_dist_shape_m.forward | 9.18 | 8.83 | **9.00** |
| defending.anchor_dist_shape_m.midfielder | 7.63 | 7.10 | **7.37** |
| defending.bbox_area_m2 | 255.7 | 251.9 | **253.8** |
| defending.bbox_depth_m | 15.73 | 15.43 | **15.58** |
| defending.bbox_width_m | 15.80 | 16.22 | **16.01** |
| defending.length_m | 15.73 | 15.43 | **15.58** |
| defending.line_x_std_m | 4.77 | 4.38 | **4.58** |
| defending.line_x_variance_m2 | 33.70 | 29.26 | **31.48** |
| defending.nearest_mate_mean_m | 9.60 | 9.61 | **9.61** |
| defending.nearest_mate_p10_m | 4.77 | 4.83 | **4.80** |
| defending.pct_of_open_play | 51.30 | 48.70 | **50** |
| defending.pct_outfield_behind_ball | 61.86 | 62.41 | **62.14** |
| defending.stretch_m | 8.14 | 8.18 | **8.16** |
| defending.swarm2_pct | 0.04 | 0.15 | **0.10** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.80 | 16.22 | **16.01** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 36.95 | 38.95 | **37.95** |
| counterpress_pct | 45.91 | 51.68 | **48.80** |
| forward_recovery_speed_mps_0_5s | 6.02 | 5.74 | **5.88** |
| forward_sprint_share_0_5s | 51.55 | 46.49 | **49.02** |
| forward_sprint_share_0_5s_7mps | 39.65 | 34.61 | **37.13** |
| forwards_staying_high_mean | 0.87 | 0.91 | **0.89** |
| in_shape_at_turnover_pct | 41.06 | 38.82 | **39.94** |
| mid_recovery_speed_mps_0_5s | 6.07 | 6.05 | **6.06** |
| mid_sprint_share_0_5s | 53.70 | 52.97 | **53.33** |
| mid_sprint_share_0_5s_7mps | 42.94 | 42.36 | **42.65** |
| outfield_stamina_end_permille | 979.7 | 990.4 | **985.0** |
| pct_outfield_behind_ball_at_3s | 59.36 | 61.41 | **60.38** |
| pct_outfield_behind_ball_at_6s | 61.01 | 53.89 | **57.45** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 14.24 | 16.16 | **15.20** |
| time_to_shape_s | 1.19 | 1.05 | **1.12** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 35.94 | 29.97 | **32.96** |
| time_to_shape_static_s | 1.09 | 0.90 | **1.00** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 23.32 | 25.94 | **24.63** |
| cluster_pct | 3.96 | 1.93 | **2.95** |
| depth_m | 20.27 | 20.49 | **20.38** |
| forward_options_mean | 0.19 | 0.17 | **0.18** |
| nearest_option_dist_m | 13.03 | 12.90 | **12.97** |
| open_options_mean | 1.22 | 1.22 | **1.22** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 64.04 | 64.51 | **64.27** |
| passes_completed_tracked | 176 | 168 | **172** |
| release_pass_completed_pct | 56.94 | 59.15 | **58.05** |
| releases_per_10min | 28.62 | 20.31 | **24.47** |
| run_abandon_per_10min | 0.33 | 0.33 | **0.33** |
| runs_in_behind_per_10min | 5.66 | 4.99 | **5.33** |
| ticks_with_le1_option_pct | 57.80 | 57.19 | **57.49** |
| width_m | 16.36 | 17.11 | **16.74** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.52 | 12.44 | **12.48** |
| accel_gt10_pct | 47.26 | 46.38 | **46.82** |
| accel_mean_mps2 | 12.44 | 12.35 | **12.39** |
| class_time_pct.0 | 11.80 | 12.43 | **12.12** |
| class_time_pct.1 | 8.07 | 7.78 | **7.93** |
| class_time_pct.2 | 60.62 | 59.45 | **60.04** |
| class_time_pct.3 | 19.51 | 20.34 | **19.92** |
| dspeed_max_mps_per_tick | 6.82 | 6.61 | **6.72** |
| heading_change_p95_deg_per_tick_gt3mps | 4.69 | 4.60 | **4.65** |
| heading_change_pct.0_10 | 97.89 | 97.89 | **97.89** |
| heading_change_pct.10_45 | 2.10 | 2.11 | **2.11** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 13.88 | 13.17 | **13.52** |
| lateral_accel_mean_mps2 | 8.52 | 8.44 | **8.48** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 114.9 | 103.0 | **109.0** |
| side_flips_by_class.0_share_pct | 42.21 | 40.92 | **41.56** |
| side_flips_by_class.1_per_player_min | 25.27 | 27.99 | **26.63** |
| side_flips_by_class.1_share_pct | 6.27 | 6.99 | **6.63** |
| side_flips_by_class.2_per_player_min | 21.83 | 22.07 | **21.95** |
| side_flips_by_class.2_share_pct | 41.22 | 41.91 | **41.57** |
| side_flips_by_class.3_per_player_min | 16.95 | 15.65 | **16.30** |
| side_flips_by_class.3_share_pct | 10.30 | 10.17 | **10.24** |
| side_flips_cause.desired_per_player_min | 15.27 | 14.52 | **14.89** |
| side_flips_cause.filter_per_player_min | 14.23 | 13.85 | **14.04** |
| side_flips_cause.limiter_per_player_min | 0.89 | 1.04 | **0.97** |
| side_flips_cause.sampler_per_player_min | 1.73 | 1.90 | **1.82** |
| side_flips_per_player_min | 32.12 | 31.31 | **31.71** |
| side_flips_schmitt_per_player_min | 43.75 | 43.13 | **43.44** |
| side_flips_speed_ge3_per_player_min | 42.49 | 41.51 | **42.00** |
| side_flips_speed_lt3_per_player_min | 12.98 | 12.79 | **12.89** |
| speed_oscillation_pct | 5.14 | 5.23 | **5.18** |
| turn_rate_mean_deg_per_s | 112.9 | 111.3 | **112.1** |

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
| correction_vel_corrected_p50_mps | 0.37 | 0.37 | **0.37** |
| correction_vel_corrected_p99_mps | 12.10 | 12.92 | **12.51** |
| correction_vel_corrected_pct | 0.07 | 0.07 | **0.07** |
| correction_vel_max_mps | 12.88 | 13.35 | **13.11** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.04 | 0.05 | **0.04** |
| opponent.depth_max_m | 0 | 0 | **0** |
| opponent.depth_mean_m | 0 | 0 | **0** |
| opponent.events_per_min | 0 | 0 | **0** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0 | 0 | **0** |
| teammate.depth_max_m | 0.07 | 0 | **0.04** |
| teammate.depth_mean_m | 0.07 | 0 | **0.04** |
| teammate.events_per_min | 0.10 | 0 | **0.05** |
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
| depth.mean_cm | 22.00 | 22.00 | **22.00** |
| depth.restart_onset_episodes_per_10min | 1 | 1 | **1** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1 | 1 | **1** |
| depth.ticks_gt5cm_per_10min | 1 | 1 | **1** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 29.56 | 29.57 | **29.57** |
| dual_chaser_pct_of_loose | 18.90 | 18.77 | **18.83** |
| dual_chaser_ticks_per_min | 341.6 | 339.4 | **340.5** |
| engagers3_pct_of_carrier_ticks | 0 | 0 | **0** |
| engagers3_ticks_per_min | 0 | 0 | **0** |
| mark_steal_per_defender_min | 0.09 | 0.14 | **0.12** |
| max_simultaneous_chasers | 4 | 3.33 | **3.67** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4.33 | 1.33 | **2.83** |
| headers_clear | 0.67 | 0.33 | **0.50** |
| headers_pass | 2.33 | 0.67 | **1.50** |
| headers_shot | 1.33 | 0.33 | **0.83** |
| jumps_gk | 4.33 | 5.33 | **4.83** |
| jumps_outfield | 8 | 6.33 | **7.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.46 | 15.58 | 31-46 |
| width_m | 16.70 | 16.01 | 35-48 |
| stretch_m | 9.76 | 8.16 | 7-16 |
| nearest_mate_mean_m | 10.88 | 9.61 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.17 | 4.80 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 semi_pro vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty semi_pro --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `d72e384f9d948eaa` | |
| 2 | `4997c50b490a6791` | |
| 3 | `ed31f626e7237930` | |

Match meta (mean over seeds): goals_total = 2.67, open_play_minutes = 10, open_play_pct_of_ticks = 95.97, shots_total = 23.67, ticks_simulated = 37516

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 0.33 | **0.50** |
| goals | 0.67 | 2 | **1.33** |
| offsides | 0.33 | 0.67 | **0.50** |
| passes_completed_pct | 87.11 | 86.73 | **86.92** |
| possession_pct | 51.22 | 48.78 | **50** |
| shots | 7.67 | 16 | **11.83** |
| shots_on_target | 3 | 6.33 | **4.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 7.67 | 16 | **11.83** |
| goals_per_shot | 0.13 | 0.13 | **0.13** |
| mean_distance_m | 10.75 | 10.28 | **10.51** |
| outside_box_pct | 41.11 | 38.53 | **39.82** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 7.67 | 16 | **11.83** |
| sot_pct | 40 | 40.05 | **40.02** |
| xg | 1.54 | 3.82 | **2.68** |
| xg_per_10min | 1.54 | 3.82 | **2.68** |
| xg_per_shot | 0.21 | 0.24 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 183 | 195 | **189** |
| clearances_per_10min | 2.33 | 3.33 | **2.83** |
| completion.ground_pct | 87.03 | 93.20 | **90.12** |
| completion.lofted_pct | 50 | 73.33 | **61.67** |
| completion.switch_pct | 88.89 | 56.67 | **72.78** |
| completion.through_pct | 86.70 | 82.28 | **84.49** |
| completion_pct | 86.16 | 87.77 | **86.97** |
| forward_share_pct | 51.98 | 53.39 | **52.69** |
| ground_share_pct | 63.16 | 56.20 | **59.68** |
| intercepted_pct | 12.81 | 10.48 | **11.65** |
| lofted_share_pct | 2.19 | 5.54 | **3.86** |
| mean_length_m | 12.10 | 12.20 | **12.15** |
| restart_passes_per_10min | 11.33 | 7 | **9.17** |
| switch_share_pct | 1.17 | 2.11 | **1.64** |
| through_share_pct | 34.65 | 38.26 | **36.46** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 21.33 | 21.67 | **21.50** |
| interceptions_per_10min | 20 | 23.67 | **21.83** |
| tackle_attempts_per_10min | 23 | 26.33 | **24.67** |
| tackle_success_pct | 66.84 | 62.63 | **64.73** |
| tackles_won_per_10min | 15.33 | 16.67 | **16** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.30 | 0.28 | **0.29** |
| closing_down_median_s | 0.05 | 0.08 | **0.07** |
| closing_down_unpressed_pct | 45.57 | 43.84 | **44.70** |
| pressure_share_pct | 37.77 | 37.29 | **37.53** |
| receptions_per_10min | 219 | 204.3 | **211.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 3.94 | **1.97** |
| goals_within_10s_per_10min | 0 | 0.67 | **0.33** |
| high_turnovers_won_per_10min | 7 | 15 | **11** |
| shot_pct_of_high_turnovers | 23.33 | 33.61 | **28.47** |
| shots_within_10s_per_10min | 1.67 | 6 | **3.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0 | 0.67 | **0.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 0.33 | **0.50** |
| fouls.challenge_per_10min | 0.67 | 0.33 | **0.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 0.33 | **0.50** |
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
| carrier_episodes_per_10min | 14.33 | 20.33 | **17.33** |
| controlled_player_episodes_per_10min | 73.33 | 71 | **72.17** |
| episodes_per_10min | 103.7 | 103.7 | **103.7** |
| initiated_per_10min | 55 | 48.67 | **51.83** |
| off_ball_episodes_per_10min | 69 | 69 | **69** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 32.54 | 20.83 | **26.69** |
| catches | 2 | 1.33 | **1.67** |
| claims_non_save | 0.67 | 1.67 | **1.17** |
| dive.count | 8 | 3.33 | **5.67** |
| dive.down_max_ticks | 41.67 | 22 | **31.83** |
| dive.down_mean_ticks | 16.62 | 13.11 | **14.87** |
| dive.duration_max_ticks | 60.67 | 39.33 | **50** |
| dive.duration_mean_ticks | 31.08 | 25.89 | **28.49** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 0 | 0 | **0** |
| dive.live_ball_down.airborne_ticks_per_10min | 82 | 46.33 | **64.17** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 99.67 | 54 | **76.83** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 10.33 | 20.33 | **15.33** |
| dive.live_ball_down_ticks | 110 | 74.33 | **92.17** |
| dive.live_ball_down_ticks_per_10min | 110 | 74.33 | **92.17** |
| dive.per_10min | 8 | 3.33 | **5.67** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 62.58 | 44.83 | **53.71** |
| excursion_mean_s | 0.24 | 0.42 | **0.33** |
| excursions_gt1s_per_10min | 0 | 0.33 | **0.17** |
| gathers | 2.67 | 3 | **2.83** |
| goals_conceded | 2 | 0.67 | **1.33** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 0.33 | **0.50** |
| goals_conceded_no_shot_found | 0 | 0.33 | **0.17** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.56 | 1.51 | **1.53** |
| hands.hold_mean_s | 1.38 | 0.81 | **1.10** |
| hands.holds | 2.33 | 2.33 | **2.33** |
| line_dist_at_conceded_shot_mean_m | 2.46 | 1.03 | **1.75** |
| line_dist_max_m | 5.38 | 6.77 | **6.08** |
| line_dist_mean_m | 3.06 | 3.10 | **3.08** |
| parries | 3.67 | 2.33 | **3** |
| parry_central_rest_pct | 11.11 | 12.50 | **11.81** |
| pct_outside_6yd | 0.04 | 0.14 | **0.09** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.33 | 1.33 | **0.83** |
| rush_per_10min | 0.33 | 1.33 | **0.83** |
| saves | 6.33 | 5 | **5.67** |
| tips_over | 0.67 | 1.33 | **1** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.05 | 9.65 | **9.35** |
| attacking.anchor_dist_m.forward | 13.71 | 12.62 | **13.16** |
| attacking.anchor_dist_m.goalkeeper | 1.13 | 1.11 | **1.12** |
| attacking.anchor_dist_m.midfielder | 17.65 | 16.38 | **17.01** |
| attacking.anchor_dist_shape_m.defender | 5.35 | 5.11 | **5.23** |
| attacking.anchor_dist_shape_m.forward | 9.71 | 9.40 | **9.55** |
| attacking.anchor_dist_shape_m.midfielder | 12.00 | 10.15 | **11.08** |
| attacking.bbox_area_m2 | 331.4 | 350.3 | **340.8** |
| attacking.bbox_depth_m | 19.52 | 20.63 | **20.08** |
| attacking.bbox_width_m | 16.83 | 16.91 | **16.87** |
| attacking.length_m | 19.52 | 20.63 | **20.08** |
| attacking.nearest_mate_mean_m | 10.68 | 11.00 | **10.84** |
| attacking.nearest_mate_p10_m | 4.14 | 4.22 | **4.18** |
| attacking.pct_of_open_play | 50.58 | 49.42 | **50** |
| attacking.stretch_m | 9.54 | 9.93 | **9.73** |
| attacking.width_m | 16.83 | 16.91 | **16.87** |
| defending.anchor_dist_m.defender | 8.51 | 8.70 | **8.61** |
| defending.anchor_dist_m.forward | 16.04 | 15.19 | **15.62** |
| defending.anchor_dist_m.goalkeeper | 1.33 | 1.29 | **1.31** |
| defending.anchor_dist_m.midfielder | 16.00 | 15.29 | **15.65** |
| defending.anchor_dist_shape_m.defender | 7.91 | 7.49 | **7.70** |
| defending.anchor_dist_shape_m.forward | 9.22 | 9.28 | **9.25** |
| defending.anchor_dist_shape_m.midfielder | 10.11 | 9.21 | **9.66** |
| defending.bbox_area_m2 | 244.0 | 276.7 | **260.3** |
| defending.bbox_depth_m | 15.21 | 16.31 | **15.76** |
| defending.bbox_width_m | 15.74 | 16.52 | **16.13** |
| defending.length_m | 15.21 | 16.31 | **15.76** |
| defending.line_x_std_m | 4.33 | 4.86 | **4.60** |
| defending.line_x_variance_m2 | 28.39 | 34.26 | **31.32** |
| defending.nearest_mate_mean_m | 9.40 | 9.95 | **9.68** |
| defending.nearest_mate_p10_m | 4.84 | 4.89 | **4.87** |
| defending.pct_of_open_play | 49.42 | 50.58 | **50** |
| defending.pct_outfield_behind_ball | 61.09 | 64.68 | **62.88** |
| defending.stretch_m | 8.00 | 8.48 | **8.24** |
| defending.swarm2_pct | 0.13 | 0.21 | **0.17** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.74 | 16.52 | **16.13** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 40.33 | 36 | **38.17** |
| counterpress_pct | 37.05 | 50.95 | **44.00** |
| forward_recovery_speed_mps_0_5s | 5.92 | 6.23 | **6.07** |
| forward_sprint_share_0_5s | 51.09 | 56.03 | **53.56** |
| forward_sprint_share_0_5s_7mps | 37.92 | 44.82 | **41.37** |
| forwards_staying_high_mean | 0.82 | 0.85 | **0.83** |
| in_shape_at_turnover_pct | 38.09 | 38.38 | **38.23** |
| mid_recovery_speed_mps_0_5s | 6.01 | 6.22 | **6.12** |
| mid_sprint_share_0_5s | 52.48 | 55.67 | **54.07** |
| mid_sprint_share_0_5s_7mps | 40.17 | 44.02 | **42.10** |
| outfield_stamina_end_permille | 978.5 | 955.8 | **967.2** |
| pct_outfield_behind_ball_at_3s | 60.65 | 63 | **61.83** |
| pct_outfield_behind_ball_at_6s | 59.39 | 58.92 | **59.16** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 17.22 | 15.75 | **16.48** |
| time_to_shape_s | 0.99 | 0.90 | **0.94** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 27.17 | 25.91 | **26.54** |
| time_to_shape_static_s | 1.37 | 1.18 | **1.27** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 24.76 | 23.82 | **24.29** |
| cluster_pct | 2.78 | 2.04 | **2.41** |
| depth_m | 20.01 | 20.33 | **20.17** |
| forward_options_mean | 0.19 | 0.19 | **0.19** |
| nearest_option_dist_m | 12.71 | 12.68 | **12.70** |
| open_options_mean | 1.17 | 1.15 | **1.16** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 62.33 | 55.54 | **58.94** |
| passes_completed_tracked | 155.3 | 169.3 | **162.3** |
| release_pass_completed_pct | 72.45 | 60.67 | **66.56** |
| releases_per_10min | 16 | 30.67 | **23.33** |
| run_abandon_per_10min | 0.33 | 0.33 | **0.33** |
| runs_in_behind_per_10min | 5.33 | 7.33 | **6.33** |
| ticks_with_le1_option_pct | 58.99 | 59.91 | **59.45** |
| width_m | 16.92 | 16.53 | **16.72** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.31 | 12.26 | **12.29** |
| accel_gt10_pct | 46.04 | 45.46 | **45.75** |
| accel_mean_mps2 | 12.22 | 12.17 | **12.20** |
| class_time_pct.0 | 12.45 | 12.34 | **12.39** |
| class_time_pct.1 | 7.96 | 7.54 | **7.75** |
| class_time_pct.2 | 60.49 | 61.18 | **60.84** |
| class_time_pct.3 | 19.10 | 18.95 | **19.02** |
| dspeed_max_mps_per_tick | 6.58 | 6.64 | **6.61** |
| heading_change_p95_deg_per_tick_gt3mps | 4.56 | 4.61 | **4.58** |
| heading_change_pct.0_10 | 98.06 | 97.99 | **98.02** |
| heading_change_pct.10_45 | 1.93 | 2.01 | **1.97** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 12.78 | 13.59 | **13.18** |
| lateral_accel_mean_mps2 | 8.18 | 8.40 | **8.29** |
| reversals_per_player_min | 0.03 | 0.03 | **0.03** |
| side_flips_by_class.0_per_player_min | 98.41 | 110.9 | **104.7** |
| side_flips_by_class.0_share_pct | 40.04 | 43.31 | **41.67** |
| side_flips_by_class.1_per_player_min | 28.95 | 25.67 | **27.31** |
| side_flips_by_class.1_share_pct | 7.51 | 6.09 | **6.80** |
| side_flips_by_class.2_per_player_min | 21.72 | 20.96 | **21.34** |
| side_flips_by_class.2_share_pct | 43.00 | 40.65 | **41.82** |
| side_flips_by_class.3_per_player_min | 15.15 | 16.61 | **15.88** |
| side_flips_by_class.3_share_pct | 9.46 | 9.96 | **9.71** |
| side_flips_cause.desired_per_player_min | 13.53 | 14.74 | **14.13** |
| side_flips_cause.filter_per_player_min | 13.93 | 13.59 | **13.76** |
| side_flips_cause.limiter_per_player_min | 1.41 | 1.33 | **1.37** |
| side_flips_cause.sampler_per_player_min | 1.71 | 1.92 | **1.81** |
| side_flips_per_player_min | 30.58 | 31.59 | **31.09** |
| side_flips_schmitt_per_player_min | 43.79 | 43.45 | **43.62** |
| side_flips_speed_ge3_per_player_min | 39.63 | 41.89 | **40.76** |
| side_flips_speed_lt3_per_player_min | 13.01 | 12.15 | **12.58** |
| speed_oscillation_pct | 5.06 | 5.09 | **5.08** |
| turn_rate_mean_deg_per_s | 107.8 | 109.4 | **108.6** |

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
| correction_vel_corrected_p50_mps | 0.35 | 0.36 | **0.36** |
| correction_vel_corrected_p99_mps | 12.13 | 13.17 | **12.65** |
| correction_vel_corrected_pct | 0.08 | 0.08 | **0.08** |
| correction_vel_max_mps | 12.88 | 13.51 | **13.20** |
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
| cruise_over72_pct | 30.01 | 29.79 | **29.90** |
| dual_chaser_pct_of_loose | 19.27 | 18.22 | **18.74** |
| dual_chaser_ticks_per_min | 350.2 | 330.7 | **340.4** |
| engagers3_pct_of_carrier_ticks | 0 | 0.08 | **0.04** |
| engagers3_ticks_per_min | 0 | 0.73 | **0.37** |
| mark_steal_per_defender_min | 0.12 | 0.09 | **0.11** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 5.67 | 4.67 | **5.17** |
| headers_clear | 1.33 | 0.67 | **1** |
| headers_pass | 2 | 1.33 | **1.67** |
| headers_shot | 2.33 | 2.67 | **2.50** |
| jumps_gk | 7.33 | 3.67 | **5.50** |
| jumps_outfield | 12 | 11.67 | **11.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 20.08 | 15.76 | 31-46 |
| width_m | 16.87 | 16.13 | 35-48 |
| stretch_m | 9.73 | 8.24 | 7-16 |
| nearest_mate_mean_m | 10.84 | 9.68 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.18 | 4.87 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 world_class vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `98df07063481f73a` | |
| 2 | `c939ceb84a3625bc` | |
| 3 | `3b1935c20db052fa` | |

Match meta (mean over seeds): goals_total = 4.33, open_play_minutes = 10, open_play_pct_of_ticks = 95.15, shots_total = 17.33, ticks_simulated = 37843

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 0 | **0.50** |
| goals | 3 | 1.33 | **2.17** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 86.94 | 86.45 | **86.70** |
| possession_pct | 52.41 | 47.59 | **50** |
| shots | 13 | 4.33 | **8.67** |
| shots_on_target | 7 | 3 | **5** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 13 | 4.33 | **8.67** |
| goals_per_shot | 0.22 | 0.38 | **0.30** |
| mean_distance_m | 10.08 | 11.49 | **10.79** |
| outside_box_pct | 38.10 | 51.19 | **44.64** |
| penalties | 0 | 0 | **0** |
| per_10min | 13 | 4.33 | **8.67** |
| sot_pct | 51.43 | 80.95 | **66.19** |
| xg | 2.93 | 0.85 | **1.89** |
| xg_per_10min | 2.93 | 0.85 | **1.89** |
| xg_per_shot | 0.22 | 0.18 | **0.20** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 228.3 | 200.3 | **214.3** |
| clearances_per_10min | 3 | 3 | **3** |
| completion.ground_pct | 93.85 | 94.51 | **94.18** |
| completion.lofted_pct | 66.83 | 27.78 | **47.30** |
| completion.switch_pct | 83.33 | 24.44 | **53.89** |
| completion.through_pct | 80.27 | 79.87 | **80.07** |
| completion_pct | 87.55 | 85.90 | **86.72** |
| forward_share_pct | 49.45 | 53.46 | **51.45** |
| ground_share_pct | 58.50 | 49.92 | **54.21** |
| intercepted_pct | 10.82 | 12.43 | **11.63** |
| lofted_share_pct | 3.36 | 2.53 | **2.95** |
| mean_length_m | 12.35 | 12.92 | **12.63** |
| restart_passes_per_10min | 6 | 9.67 | **7.83** |
| switch_share_pct | 1.33 | 2.33 | **1.83** |
| through_share_pct | 38.14 | 47.54 | **42.84** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 24.67 | 21 | **22.83** |
| interceptions_per_10min | 25 | 24.67 | **24.83** |
| tackle_attempts_per_10min | 39.33 | 26 | **32.67** |
| tackle_success_pct | 68.63 | 60.92 | **64.77** |
| tackles_won_per_10min | 27 | 16 | **21.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.33 | 0.26 | **0.30** |
| closing_down_median_s | 0.11 | 0.02 | **0.06** |
| closing_down_unpressed_pct | 47.57 | 49.35 | **48.46** |
| pressure_share_pct | 30.63 | 32.06 | **31.35** |
| receptions_per_10min | 224 | 255.3 | **239.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 4.44 | 0 | **2.22** |
| goals_within_10s_per_10min | 0.67 | 0 | **0.33** |
| high_turnovers_won_per_10min | 12.67 | 10.33 | **11.50** |
| shot_pct_of_high_turnovers | 25.51 | 7.84 | **16.67** |
| shots_within_10s_per_10min | 3.33 | 1.33 | **2.33** |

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
| carrier_episodes_per_10min | 22 | 22.33 | **22.17** |
| controlled_player_episodes_per_10min | 83 | 83.67 | **83.33** |
| episodes_per_10min | 122.7 | 122.7 | **122.7** |
| initiated_per_10min | 62.67 | 60 | **61.33** |
| off_ball_episodes_per_10min | 78.33 | 78.33 | **78.33** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 41.67 | 52.22 | **46.94** |
| catches | 1 | 3.33 | **2.17** |
| claims_non_save | 0.33 | 2 | **1.17** |
| dive.count | 2.67 | 6.67 | **4.67** |
| dive.down_max_ticks | 24.67 | 50 | **37.33** |
| dive.down_mean_ticks | 15.61 | 23.20 | **19.40** |
| dive.duration_max_ticks | 36 | 75 | **55.50** |
| dive.duration_mean_ticks | 28.39 | 35.14 | **31.77** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 0 | 8.47 | **4.23** |
| dive.live_ball_down.airborne_ticks_per_10min | 34.33 | 71.33 | **52.83** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 44 | 80.33 | **62.17** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 1.33 | 9 | **5.17** |
| dive.live_ball_down_ticks | 45.33 | 89.33 | **67.33** |
| dive.live_ball_down_ticks_per_10min | 45.33 | 89.33 | **67.33** |
| dive.per_10min | 2.67 | 6.67 | **4.67** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 55.28 | 71.30 | **63.29** |
| excursion_mean_s | 0.19 | 0.44 | **0.32** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 1.33 | 5.33 | **3.33** |
| goals_conceded | 1.33 | 3 | **2.17** |
| goals_conceded_gk_gt3m_off_line | 1.33 | 1.33 | **1.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.15 | 2.12 | **1.63** |
| hands.hold_mean_s | 1.66 | 1.31 | **1.48** |
| hands.holds | 1 | 5 | **3** |
| line_dist_at_conceded_shot_mean_m | 3.93 | 2.82 | **3.38** |
| line_dist_max_m | 5.64 | 5.48 | **5.56** |
| line_dist_mean_m | 3.15 | 3.11 | **3.13** |
| parries | 1 | 2.67 | **1.83** |
| parry_central_rest_pct | 0 | 11.11 | **5.56** |
| pct_outside_6yd | 0.03 | 0.07 | **0.05** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 0.33 | 0.67 | **0.50** |
| rush_per_10min | 0.33 | 0.67 | **0.50** |
| saves | 2.33 | 6.33 | **4.33** |
| tips_over | 0.33 | 0.33 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.41 | 8.61 | **8.51** |
| attacking.anchor_dist_m.forward | 12.23 | 12.06 | **12.15** |
| attacking.anchor_dist_m.goalkeeper | 1.08 | 1.14 | **1.11** |
| attacking.anchor_dist_m.midfielder | 14.22 | 15.37 | **14.79** |
| attacking.anchor_dist_shape_m.defender | 4.99 | 4.99 | **4.99** |
| attacking.anchor_dist_shape_m.forward | 9.73 | 9.70 | **9.71** |
| attacking.anchor_dist_shape_m.midfielder | 8.74 | 10.39 | **9.57** |
| attacking.bbox_area_m2 | 335.1 | 330.1 | **332.6** |
| attacking.bbox_depth_m | 19.46 | 19.11 | **19.29** |
| attacking.bbox_width_m | 16.85 | 17.02 | **16.94** |
| attacking.length_m | 19.46 | 19.11 | **19.29** |
| attacking.nearest_mate_mean_m | 10.64 | 10.69 | **10.66** |
| attacking.nearest_mate_p10_m | 3.97 | 4.46 | **4.21** |
| attacking.pct_of_open_play | 52.85 | 47.15 | **50** |
| attacking.stretch_m | 9.52 | 9.43 | **9.47** |
| attacking.width_m | 16.85 | 17.02 | **16.94** |
| defending.anchor_dist_m.defender | 7.80 | 7.83 | **7.81** |
| defending.anchor_dist_m.forward | 14.26 | 14.39 | **14.32** |
| defending.anchor_dist_m.goalkeeper | 1.28 | 1.28 | **1.28** |
| defending.anchor_dist_m.midfielder | 12.95 | 14.34 | **13.65** |
| defending.anchor_dist_shape_m.defender | 7.60 | 7.28 | **7.44** |
| defending.anchor_dist_shape_m.forward | 9.50 | 9.31 | **9.40** |
| defending.anchor_dist_shape_m.midfielder | 7.61 | 9.19 | **8.40** |
| defending.bbox_area_m2 | 261.6 | 248.1 | **254.9** |
| defending.bbox_depth_m | 15.99 | 15.32 | **15.66** |
| defending.bbox_width_m | 15.74 | 15.99 | **15.87** |
| defending.length_m | 15.99 | 15.32 | **15.66** |
| defending.line_x_std_m | 4.87 | 4.40 | **4.64** |
| defending.line_x_variance_m2 | 34.77 | 27.51 | **31.14** |
| defending.nearest_mate_mean_m | 9.54 | 9.53 | **9.54** |
| defending.nearest_mate_p10_m | 3.93 | 4.93 | **4.43** |
| defending.pct_of_open_play | 47.15 | 52.85 | **50** |
| defending.pct_outfield_behind_ball | 66.65 | 64.19 | **65.42** |
| defending.stretch_m | 8.23 | 8.08 | **8.15** |
| defending.swarm2_pct | 1.57 | 0.16 | **0.86** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.74 | 15.99 | **15.87** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 42.67 | 49 | **45.83** |
| counterpress_pct | 56.69 | 49.02 | **52.85** |
| forward_recovery_speed_mps_0_5s | 5.84 | 5.77 | **5.81** |
| forward_sprint_share_0_5s | 48.58 | 46.79 | **47.68** |
| forward_sprint_share_0_5s_7mps | 36.27 | 34.24 | **35.25** |
| forwards_staying_high_mean | 0.85 | 0.76 | **0.80** |
| in_shape_at_turnover_pct | 42.03 | 37.36 | **39.70** |
| mid_recovery_speed_mps_0_5s | 6.13 | 6.06 | **6.09** |
| mid_sprint_share_0_5s | 54.16 | 52.82 | **53.49** |
| mid_sprint_share_0_5s_7mps | 43.26 | 41.69 | **42.47** |
| outfield_stamina_end_permille | 988.3 | 978.7 | **983.5** |
| pct_outfield_behind_ball_at_3s | 69.10 | 63.91 | **66.51** |
| pct_outfield_behind_ball_at_6s | 61.31 | 65.12 | **63.21** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 10.02 | 14.22 | **12.12** |
| time_to_shape_s | 0.90 | 1.03 | **0.96** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 25.77 | 33.21 | **29.49** |
| time_to_shape_static_s | 0.82 | 0.97 | **0.89** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 24.29 | 21.34 | **22.81** |
| cluster_pct | 3.41 | 2.76 | **3.09** |
| depth_m | 19.52 | 19.16 | **19.34** |
| forward_options_mean | 0.21 | 0.26 | **0.23** |
| nearest_option_dist_m | 12.52 | 12.67 | **12.60** |
| open_options_mean | 1.25 | 1.34 | **1.29** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 62.65 | 62.82 | **62.74** |
| passes_completed_tracked | 199 | 167.7 | **183.3** |
| release_pass_completed_pct | 54.78 | 55.01 | **54.89** |
| releases_per_10min | 37.33 | 38 | **37.67** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 7.33 | 7 | **7.17** |
| ticks_with_le1_option_pct | 56.84 | 51.86 | **54.35** |
| width_m | 17.04 | 16.75 | **16.89** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.79 | 12.94 | **12.86** |
| accel_gt10_pct | 48.09 | 48.27 | **48.18** |
| accel_mean_mps2 | 12.69 | 12.81 | **12.75** |
| class_time_pct.0 | 12.94 | 12.37 | **12.66** |
| class_time_pct.1 | 8.34 | 7.99 | **8.16** |
| class_time_pct.2 | 60.35 | 60.45 | **60.40** |
| class_time_pct.3 | 18.37 | 19.19 | **18.78** |
| dspeed_max_mps_per_tick | 6.71 | 6.90 | **6.80** |
| heading_change_p95_deg_per_tick_gt3mps | 4.66 | 4.65 | **4.66** |
| heading_change_pct.0_10 | 98.00 | 97.85 | **97.93** |
| heading_change_pct.10_45 | 1.99 | 2.13 | **2.06** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 14.74 | 14.62 | **14.68** |
| lateral_accel_mean_mps2 | 8.70 | 8.62 | **8.66** |
| reversals_per_player_min | 0.01 | 0.03 | **0.02** |
| side_flips_by_class.0_per_player_min | 113.1 | 116.4 | **114.7** |
| side_flips_by_class.0_share_pct | 42.67 | 43.27 | **42.97** |
| side_flips_by_class.1_per_player_min | 31.17 | 29.10 | **30.13** |
| side_flips_by_class.1_share_pct | 7.57 | 6.99 | **7.28** |
| side_flips_by_class.2_per_player_min | 22.85 | 22.58 | **22.72** |
| side_flips_by_class.2_share_pct | 40.19 | 41.09 | **40.64** |
| side_flips_by_class.3_per_player_min | 17.88 | 14.97 | **16.43** |
| side_flips_by_class.3_share_pct | 9.57 | 8.66 | **9.11** |
| side_flips_cause.desired_per_player_min | 16.13 | 15.63 | **15.88** |
| side_flips_cause.filter_per_player_min | 14.70 | 14.40 | **14.55** |
| side_flips_cause.limiter_per_player_min | 1.41 | 1.39 | **1.40** |
| side_flips_cause.sampler_per_player_min | 2.06 | 1.81 | **1.94** |
| side_flips_per_player_min | 34.30 | 33.23 | **33.77** |
| side_flips_schmitt_per_player_min | 46.39 | 46.05 | **46.22** |
| side_flips_speed_ge3_per_player_min | 45.12 | 42.47 | **43.79** |
| side_flips_speed_lt3_per_player_min | 12.62 | 14.24 | **13.43** |
| speed_oscillation_pct | 5.22 | 5.21 | **5.21** |
| turn_rate_mean_deg_per_s | 112.5 | 113.6 | **113.0** |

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
| correction_vel_corrected_p50_mps | 0.46 | 0.50 | **0.48** |
| correction_vel_corrected_p99_mps | 12.93 | 12.77 | **12.85** |
| correction_vel_corrected_pct | 0.10 | 0.10 | **0.10** |
| correction_vel_max_mps | 13.45 | 14.00 | **13.73** |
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
| depth.mean_cm | 22.00 | 22.00 | **22.00** |
| depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.67 | 0.67 | **0.67** |
| depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 31.81 | 29.78 | **30.80** |
| dual_chaser_pct_of_loose | 20.96 | 18.16 | **19.56** |
| dual_chaser_ticks_per_min | 399.5 | 346.6 | **373.1** |
| engagers3_pct_of_carrier_ticks | 0.10 | 0 | **0.05** |
| engagers3_ticks_per_min | 0.87 | 0 | **0.43** |
| mark_steal_per_defender_min | 0.07 | 0.13 | **0.10** |
| max_simultaneous_chasers | 4 | 3.67 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4 | 3.67 | **3.83** |
| headers_clear | 0 | 0.67 | **0.33** |
| headers_pass | 2 | 2.67 | **2.33** |
| headers_shot | 2 | 0.33 | **1.17** |
| jumps_gk | 3 | 5.33 | **4.17** |
| jumps_outfield | 9 | 8.33 | **8.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.29 | 15.66 | 31-46 |
| width_m | 16.94 | 15.87 | 35-48 |
| stretch_m | 9.47 | 8.15 | 7-16 |
| nearest_mate_mean_m | 10.66 | 9.54 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.21 | 4.43 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 professional vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `8e6215af788722fd` | |
| 2 | `bde4cffccfee6cb8` | |
| 3 | `3d130ae0498dff79` | |

Match meta (mean over seeds): goals_total = 6, open_play_minutes = 10.00, open_play_pct_of_ticks = 93.07, shots_total = 22.33, ticks_simulated = 38695.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 1.67 | **1.17** |
| goals | 1.33 | 4.67 | **3** |
| offsides | 0.67 | 1 | **0.83** |
| passes_completed_pct | 84.06 | 85.85 | **84.95** |
| possession_pct | 48.48 | 51.52 | **50** |
| shots | 6 | 16.33 | **11.17** |
| shots_on_target | 3.33 | 9 | **6.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 6 | 16.33 | **11.17** |
| goals_per_shot | 0.23 | 0.28 | **0.25** |
| mean_distance_m | 10.11 | 10.08 | **10.09** |
| outside_box_pct | 23.81 | 30.65 | **27.23** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 6.00 | 16.33 | **11.17** |
| sot_pct | 54.76 | 57.12 | **55.94** |
| xg | 1.26 | 3.82 | **2.54** |
| xg_per_10min | 1.26 | 3.81 | **2.54** |
| xg_per_shot | 0.21 | 0.24 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 173.6 | 223.3 | **198.5** |
| clearances_per_10min | 1.67 | 4.00 | **2.83** |
| completion.ground_pct | 89.10 | 91.84 | **90.47** |
| completion.lofted_pct | 40.40 | 49.17 | **44.79** |
| completion.switch_pct | 36.11 | 41.67 | **38.89** |
| completion.through_pct | 80.87 | 81.41 | **81.14** |
| completion_pct | 83.73 | 86.57 | **85.15** |
| forward_share_pct | 53.38 | 50.47 | **51.92** |
| ground_share_pct | 53.10 | 61.00 | **57.05** |
| intercepted_pct | 14.72 | 9.68 | **12.20** |
| lofted_share_pct | 3.62 | 4.17 | **3.89** |
| mean_length_m | 12.67 | 12.33 | **12.50** |
| restart_passes_per_10min | 17.33 | 6.67 | **12.00** |
| switch_share_pct | 2.12 | 1.63 | **1.87** |
| through_share_pct | 43.28 | 34.83 | **39.05** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 19.66 | 24.00 | **21.83** |
| interceptions_per_10min | 21.66 | 25.33 | **23.50** |
| tackle_attempts_per_10min | 18.66 | 48.32 | **33.49** |
| tackle_success_pct | 68.13 | 65.23 | **66.68** |
| tackles_won_per_10min | 12.66 | 31.33 | **22.00** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.31 | 0.36 | **0.34** |
| closing_down_median_s | 0.02 | 0.14 | **0.08** |
| closing_down_unpressed_pct | 48.93 | 43.14 | **46.04** |
| pressure_share_pct | 32.08 | 34.28 | **33.18** |
| receptions_per_10min | 249.6 | 200.0 | **224.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 4.17 | 7.68 | **5.92** |
| goals_within_10s_per_10min | 0.33 | 1.33 | **0.83** |
| high_turnovers_won_per_10min | 7.33 | 17.00 | **12.16** |
| shot_pct_of_high_turnovers | 22.22 | 35.46 | **28.84** |
| shots_within_10s_per_10min | 1.67 | 6.67 | **4.17** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 0 | **0.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 0.67 | 1.67 | **1.17** |
| fouls.challenge_per_10min | 0.67 | 1.67 | **1.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 0.67 | 1.67 | **1.17** |
| fouls_per_yellow | NaN | 1.50 | **1.50** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0.33 | **0.17** |
| penalties_conceded | 0.33 | 0 | **0.17** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0 | 0.67 | **0.33** |
| yellow_cards_per_10min | 0 | 0.67 | **0.33** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 27.33 | 16.66 | **22.00** |
| controlled_player_episodes_per_10min | 84.65 | 81.65 | **83.15** |
| episodes_per_10min | 121.6 | 121.6 | **121.6** |
| initiated_per_10min | 52.66 | 68.99 | **60.82** |
| off_ball_episodes_per_10min | 77.66 | 77.66 | **77.66** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 37.04 | 33.33 | **35.19** |
| catches | 2.33 | 0.33 | **1.33** |
| claims_non_save | 0.33 | 0.33 | **0.33** |
| dive.count | 11 | 3.33 | **7.17** |
| dive.down_max_ticks | 47.33 | 29.67 | **38.50** |
| dive.down_mean_ticks | 24.16 | 22.41 | **23.28** |
| dive.duration_max_ticks | 69.33 | 49.67 | **59.50** |
| dive.duration_mean_ticks | 37.69 | 37.53 | **37.61** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 2.22 | 0 | **1.11** |
| dive.live_ball_down.airborne_ticks_per_10min | 135.3 | 41.32 | **88.32** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 158.0 | 49.32 | **103.7** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 32.66 | 5.33 | **19.00** |
| dive.live_ball_down_ticks | 190.7 | 54.67 | **122.7** |
| dive.live_ball_down_ticks_per_10min | 190.6 | 54.65 | **122.6** |
| dive.per_10min | 11.00 | 3.33 | **7.17** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 69.81 | 70.77 | **70.29** |
| excursion_mean_s | 0.27 | 0.01 | **0.14** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 2.67 | 0.67 | **1.67** |
| goals_conceded | 4.67 | 1.33 | **3** |
| goals_conceded_gk_gt3m_off_line | 3 | 1 | **2** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.72 | 0.56 | **1.14** |
| hands.hold_mean_s | 1.45 | 1.68 | **1.57** |
| hands.holds | 2.67 | 0.33 | **1.50** |
| line_dist_at_conceded_shot_mean_m | 2.51 | 3.33 | **2.92** |
| line_dist_max_m | 5.60 | 5.42 | **5.51** |
| line_dist_mean_m | 3.07 | 3.13 | **3.10** |
| parries | 3.67 | 2 | **2.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.07 | 0.00 | **0.04** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 1.33 | 0.33 | **0.83** |
| rush_per_10min | 1.33 | 0.33 | **0.83** |
| saves | 7 | 2.67 | **4.83** |
| tips_over | 1 | 0.33 | **0.67** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.94 | 8.95 | **8.94** |
| attacking.anchor_dist_m.forward | 12.69 | 12.74 | **12.71** |
| attacking.anchor_dist_m.goalkeeper | 1.14 | 1.09 | **1.12** |
| attacking.anchor_dist_m.midfielder | 15.01 | 15.52 | **15.27** |
| attacking.anchor_dist_shape_m.defender | 5.83 | 5.09 | **5.46** |
| attacking.anchor_dist_shape_m.forward | 9.59 | 9.28 | **9.44** |
| attacking.anchor_dist_shape_m.midfielder | 9.70 | 9.74 | **9.72** |
| attacking.bbox_area_m2 | 332.0 | 334.2 | **333.1** |
| attacking.bbox_depth_m | 18.87 | 19.68 | **19.28** |
| attacking.bbox_width_m | 17.18 | 16.66 | **16.92** |
| attacking.length_m | 18.87 | 19.68 | **19.28** |
| attacking.nearest_mate_mean_m | 10.70 | 10.71 | **10.70** |
| attacking.nearest_mate_p10_m | 4.33 | 4.05 | **4.19** |
| attacking.pct_of_open_play | 46.26 | 53.74 | **50** |
| attacking.stretch_m | 9.40 | 9.54 | **9.47** |
| attacking.width_m | 17.18 | 16.66 | **16.92** |
| defending.anchor_dist_m.defender | 7.81 | 8.14 | **7.97** |
| defending.anchor_dist_m.forward | 14.94 | 15.09 | **15.01** |
| defending.anchor_dist_m.goalkeeper | 1.34 | 1.35 | **1.34** |
| defending.anchor_dist_m.midfielder | 13.91 | 13.87 | **13.89** |
| defending.anchor_dist_shape_m.defender | 7.43 | 7.94 | **7.68** |
| defending.anchor_dist_shape_m.forward | 9.17 | 9.49 | **9.33** |
| defending.anchor_dist_shape_m.midfielder | 8.33 | 8.60 | **8.47** |
| defending.bbox_area_m2 | 253.7 | 278.7 | **266.2** |
| defending.bbox_depth_m | 15.36 | 16.00 | **15.68** |
| defending.bbox_width_m | 16.23 | 16.55 | **16.39** |
| defending.length_m | 15.36 | 16.00 | **15.68** |
| defending.line_x_std_m | 4.53 | 4.65 | **4.59** |
| defending.line_x_variance_m2 | 29.62 | 32.60 | **31.11** |
| defending.nearest_mate_mean_m | 9.66 | 9.86 | **9.76** |
| defending.nearest_mate_p10_m | 5.02 | 3.87 | **4.44** |
| defending.pct_of_open_play | 53.74 | 46.26 | **50** |
| defending.pct_outfield_behind_ball | 62.63 | 64.47 | **63.55** |
| defending.stretch_m | 8.13 | 8.41 | **8.27** |
| defending.swarm2_pct | 0.23 | 2.79 | **1.51** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.23 | 16.55 | **16.39** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 48.99 | 34.33 | **41.66** |
| counterpress_pct | 44.23 | 61.61 | **52.92** |
| forward_recovery_speed_mps_0_5s | 5.79 | 6.07 | **5.93** |
| forward_sprint_share_0_5s | 47.30 | 52.81 | **50.06** |
| forward_sprint_share_0_5s_7mps | 35.42 | 39.64 | **37.53** |
| forwards_staying_high_mean | 0.84 | 0.90 | **0.87** |
| in_shape_at_turnover_pct | 38.08 | 46.62 | **42.35** |
| mid_recovery_speed_mps_0_5s | 5.86 | 6.29 | **6.08** |
| mid_sprint_share_0_5s | 49.61 | 57.27 | **53.44** |
| mid_sprint_share_0_5s_7mps | 38.19 | 45.99 | **42.09** |
| outfield_stamina_end_permille | 983.2 | 972.6 | **977.9** |
| pct_outfield_behind_ball_at_3s | 61.82 | 58.22 | **60.02** |
| pct_outfield_behind_ball_at_6s | 62.72 | 62.46 | **62.59** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 10.90 | 21.48 | **16.19** |
| time_to_shape_s | 0.92 | 0.91 | **0.92** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 25.19 | 41.98 | **33.58** |
| time_to_shape_static_s | 0.95 | 0.65 | **0.80** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.81 | 23.74 | **22.77** |
| cluster_pct | 3.57 | 2.66 | **3.12** |
| depth_m | 18.91 | 19.87 | **19.39** |
| forward_options_mean | 0.21 | 0.19 | **0.20** |
| nearest_option_dist_m | 12.79 | 12.53 | **12.66** |
| open_options_mean | 1.23 | 1.26 | **1.24** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 56.18 | 66.50 | **61.34** |
| passes_completed_tracked | 143 | 191 | **167** |
| release_pass_completed_pct | 52.34 | 59.47 | **55.91** |
| releases_per_10min | 28.00 | 36.33 | **32.16** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 3.00 | 6.67 | **4.83** |
| ticks_with_le1_option_pct | 56.22 | 55.82 | **56.02** |
| width_m | 16.96 | 16.51 | **16.74** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.80 | 12.92 | **12.86** |
| accel_gt10_pct | 48.11 | 48.45 | **48.28** |
| accel_mean_mps2 | 12.67 | 12.85 | **12.76** |
| class_time_pct.0 | 12.29 | 12.98 | **12.63** |
| class_time_pct.1 | 7.97 | 8.22 | **8.10** |
| class_time_pct.2 | 61.14 | 60.20 | **60.67** |
| class_time_pct.3 | 18.59 | 18.60 | **18.60** |
| dspeed_max_mps_per_tick | 6.56 | 6.78 | **6.67** |
| heading_change_p95_deg_per_tick_gt3mps | 4.57 | 4.59 | **4.58** |
| heading_change_pct.0_10 | 97.92 | 97.87 | **97.90** |
| heading_change_pct.10_45 | 2.07 | 2.11 | **2.09** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 13.78 | 15.33 | **14.56** |
| lateral_accel_mean_mps2 | 8.36 | 8.76 | **8.56** |
| reversals_per_player_min | 0.02 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 105.7 | 114.4 | **110.1** |
| side_flips_by_class.0_share_pct | 40.55 | 42.93 | **41.74** |
| side_flips_by_class.1_per_player_min | 34.41 | 33.38 | **33.89** |
| side_flips_by_class.1_share_pct | 8.55 | 7.94 | **8.25** |
| side_flips_by_class.2_per_player_min | 21.37 | 23.08 | **22.22** |
| side_flips_by_class.2_share_pct | 40.74 | 40.15 | **40.45** |
| side_flips_by_class.3_per_player_min | 17.53 | 16.77 | **17.15** |
| side_flips_by_class.3_share_pct | 10.16 | 8.97 | **9.57** |
| side_flips_cause.desired_per_player_min | 13.87 | 16.64 | **15.25** |
| side_flips_cause.filter_per_player_min | 14.88 | 14.31 | **14.59** |
| side_flips_cause.limiter_per_player_min | 1.39 | 1.49 | **1.44** |
| side_flips_cause.sampler_per_player_min | 1.91 | 2.17 | **2.04** |
| side_flips_per_player_min | 32.06 | 34.60 | **33.33** |
| side_flips_schmitt_per_player_min | 44.40 | 44.98 | **44.69** |
| side_flips_speed_ge3_per_player_min | 40.59 | 44.70 | **42.65** |
| side_flips_speed_lt3_per_player_min | 14.88 | 14.22 | **14.55** |
| speed_oscillation_pct | 5.11 | 5.21 | **5.16** |
| turn_rate_mean_deg_per_s | 110.7 | 112.1 | **111.4** |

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
| correction_vel_corrected_p50_mps | 0.37 | 0.37 | **0.37** |
| correction_vel_corrected_p99_mps | 12.80 | 12.52 | **12.66** |
| correction_vel_corrected_pct | 0.11 | 0.11 | **0.11** |
| correction_vel_max_mps | 13.89 | 13.87 | **13.88** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.07 | 0.07 | **0.07** |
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
| depth.max_cm | 0.05 | 0.05 | **0.05** |
| depth.mean_cm | 0.07 | 0.07 | **0.07** |
| depth.onset_closing_speed_mean_mps | 8.82 | 8.82 | **8.82** |
| depth.onset_closing_speed_shallow_mean_mps | 8.82 | 8.82 | **8.82** |
| depth.restart_onset_episodes_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt5cm_per_10min | 0 | 0 | **0** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 30.38 | 32.30 | **31.34** |
| dual_chaser_pct_of_loose | 17.87 | 18.89 | **18.38** |
| dual_chaser_ticks_per_min | 345.5 | 365.2 | **355.4** |
| engagers3_pct_of_carrier_ticks | 0 | 0.14 | **0.07** |
| engagers3_ticks_per_min | 0 | 1.10 | **0.55** |
| mark_steal_per_defender_min | 0.14 | 0.15 | **0.14** |
| max_simultaneous_chasers | 3.67 | 4 | **3.83** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 5.33 | 5.33 | **5.33** |
| headers_clear | 0.67 | 1 | **0.83** |
| headers_pass | 2.67 | 1.33 | **2** |
| headers_shot | 2 | 3 | **2.50** |
| jumps_gk | 11.33 | 2.67 | **7** |
| jumps_outfield | 15 | 14 | **14.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.28 | 15.68 | 31-46 |
| width_m | 16.92 | 16.39 | 35-48 |
| stretch_m | 9.47 | 8.27 | 7-16 |
| nearest_mate_mean_m | 10.70 | 9.76 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.19 | 4.44 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 legendary vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `8e6f3a7a607b0478` | |
| 2 | `f7da5acd71cfc893` | |
| 3 | `f4f0b66ef5375e46` | |

Match meta (mean over seeds): goals_total = 5.67, open_play_minutes = 10.00, open_play_pct_of_ticks = 93.35, shots_total = 18.67, ticks_simulated = 38575

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 1.33 | **1.17** |
| goals | 4.33 | 1.33 | **2.83** |
| offsides | 1.33 | 0 | **0.67** |
| passes_completed_pct | 85.43 | 88.24 | **86.84** |
| possession_pct | 49.03 | 50.97 | **50** |
| shots | 10.67 | 8 | **9.33** |
| shots_on_target | 5.67 | 4.67 | **5.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 10.67 | 8 | **9.33** |
| goals_per_shot | 0.38 | 0.14 | **0.26** |
| mean_distance_m | 10.49 | 11.43 | **10.96** |
| outside_box_pct | 45.83 | 61.11 | **53.47** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 10.67 | 8.00 | **9.33** |
| sot_pct | 46.53 | 58.33 | **52.43** |
| xg | 2.47 | 1.78 | **2.13** |
| xg_per_10min | 2.47 | 1.78 | **2.13** |
| xg_per_shot | 0.23 | 0.21 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 207.6 | 233.6 | **220.6** |
| clearances_per_10min | 4.00 | 0.67 | **2.33** |
| completion.ground_pct | 92.31 | 92.87 | **92.59** |
| completion.lofted_pct | 77.78 | 65 | **71.39** |
| completion.switch_pct | 22.22 | 38.10 | **30.16** |
| completion.through_pct | 79.52 | 83.89 | **81.70** |
| completion_pct | 86.33 | 88.19 | **87.26** |
| forward_share_pct | 50.63 | 51.33 | **50.98** |
| ground_share_pct | 58.33 | 55.96 | **57.14** |
| intercepted_pct | 9.67 | 9.99 | **9.83** |
| lofted_share_pct | 2.77 | 2.55 | **2.66** |
| mean_length_m | 12.42 | 12.17 | **12.30** |
| restart_passes_per_10min | 8.67 | 15.33 | **12.00** |
| switch_share_pct | 1.13 | 2.13 | **1.63** |
| through_share_pct | 38.90 | 41.49 | **40.19** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 18.00 | 20.33 | **19.16** |
| interceptions_per_10min | 23.33 | 20.00 | **21.66** |
| tackle_attempts_per_10min | 39.99 | 39.99 | **39.99** |
| tackle_success_pct | 72.95 | 56.82 | **64.88** |
| tackles_won_per_10min | 29.66 | 22.66 | **26.16** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.30 | 0.32 | **0.31** |
| closing_down_median_s | 0.11 | 0.03 | **0.07** |
| closing_down_unpressed_pct | 51.45 | 46.47 | **48.96** |
| pressure_share_pct | 29.67 | 31.98 | **30.82** |
| receptions_per_10min | 262.6 | 234.6 | **248.6** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 2.56 | 0 | **1.28** |
| goals_within_10s_per_10min | 0.33 | 0 | **0.17** |
| high_turnovers_won_per_10min | 10.00 | 13.00 | **11.50** |
| shot_pct_of_high_turnovers | 21.41 | 18.73 | **20.07** |
| shots_within_10s_per_10min | 2.33 | 3.00 | **2.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 0.67 | **0.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 1.33 | **1.17** |
| fouls.challenge_per_10min | 0.67 | 0.67 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.67 | **0.33** |
| fouls.impeding_per_10min | 0.33 | 0 | **0.17** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.00 | 1.33 | **1.17** |
| fouls_per_yellow | 2 | 1 | **1.50** |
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
| carrier_episodes_per_10min | 25.33 | 20.66 | **23.00** |
| controlled_player_episodes_per_10min | 79.66 | 79.99 | **79.82** |
| episodes_per_10min | 127.3 | 127.3 | **127.3** |
| initiated_per_10min | 67.66 | 59.66 | **63.66** |
| off_ball_episodes_per_10min | 81.32 | 81.32 | **81.32** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 62.38 | 24.44 | **43.41** |
| catches | 3 | 1 | **2** |
| claims_non_save | 1.33 | 0 | **0.67** |
| dive.count | 5.33 | 6.33 | **5.83** |
| dive.down_max_ticks | 49.67 | 46.33 | **48** |
| dive.down_mean_ticks | 27.23 | 24.29 | **25.76** |
| dive.duration_max_ticks | 74.67 | 68.33 | **71.50** |
| dive.duration_mean_ticks | 43.91 | 36.01 | **39.96** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 3.70 | 29.10 | **16.40** |
| dive.live_ball_down.airborne_ticks_per_10min | 54.00 | 57.66 | **55.83** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 60.66 | 67.66 | **64.16** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 5.67 | 31.33 | **18.50** |
| dive.live_ball_down_ticks | 66.33 | 99 | **82.67** |
| dive.live_ball_down_ticks_per_10min | 66.33 | 98.99 | **82.66** |
| dive.per_10min | 5.33 | 6.33 | **5.83** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 85.83 | 62.75 | **74.29** |
| excursion_mean_s | 0.45 | 0.20 | **0.33** |
| excursions_gt1s_per_10min | 0.33 | 0 | **0.17** |
| gathers | 4.33 | 1 | **2.67** |
| goals_conceded | 1.33 | 4.33 | **2.83** |
| goals_conceded_gk_gt3m_off_line | 1 | 2.67 | **1.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.91 | 0.70 | **1.31** |
| hands.hold_mean_s | 1.22 | 1.03 | **1.13** |
| hands.holds | 4 | 1 | **2.50** |
| line_dist_at_conceded_shot_mean_m | 1.89 | 3.17 | **2.53** |
| line_dist_max_m | 7.31 | 5.65 | **6.48** |
| line_dist_mean_m | 3.11 | 3.12 | **3.12** |
| parries | 1.33 | 2 | **1.67** |
| parry_central_rest_pct | 0 | 16.67 | **8.33** |
| pct_outside_6yd | 0.17 | 0.05 | **0.11** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 1.67 | 1.67 | **1.67** |
| rush_per_10min | 1.67 | 1.67 | **1.67** |
| saves | 4.67 | 3.33 | **4** |
| tips_over | 0.33 | 0.33 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 8.51 | 8.56 | **8.53** |
| attacking.anchor_dist_m.forward | 12.52 | 12.15 | **12.34** |
| attacking.anchor_dist_m.goalkeeper | 1.13 | 1.11 | **1.12** |
| attacking.anchor_dist_m.midfielder | 15.62 | 14.41 | **15.01** |
| attacking.anchor_dist_shape_m.defender | 5.32 | 5.58 | **5.45** |
| attacking.anchor_dist_shape_m.forward | 9.80 | 10.03 | **9.91** |
| attacking.anchor_dist_shape_m.midfielder | 10.72 | 9.67 | **10.20** |
| attacking.bbox_area_m2 | 319.6 | 323.1 | **321.3** |
| attacking.bbox_depth_m | 18.81 | 18.74 | **18.78** |
| attacking.bbox_width_m | 16.45 | 16.81 | **16.63** |
| attacking.length_m | 18.81 | 18.74 | **18.78** |
| attacking.nearest_mate_mean_m | 10.38 | 10.43 | **10.41** |
| attacking.nearest_mate_p10_m | 4.03 | 4.07 | **4.05** |
| attacking.pct_of_open_play | 49.44 | 50.56 | **50** |
| attacking.stretch_m | 9.22 | 9.30 | **9.26** |
| attacking.width_m | 16.45 | 16.81 | **16.63** |
| defending.anchor_dist_m.defender | 7.87 | 7.71 | **7.79** |
| defending.anchor_dist_m.forward | 14.54 | 13.80 | **14.17** |
| defending.anchor_dist_m.goalkeeper | 1.30 | 1.33 | **1.32** |
| defending.anchor_dist_m.midfielder | 13.61 | 13.85 | **13.73** |
| defending.anchor_dist_shape_m.defender | 8.19 | 7.55 | **7.87** |
| defending.anchor_dist_shape_m.forward | 9.94 | 9.55 | **9.75** |
| defending.anchor_dist_shape_m.midfielder | 9.28 | 9.15 | **9.21** |
| defending.bbox_area_m2 | 235.6 | 259.9 | **247.8** |
| defending.bbox_depth_m | 14.71 | 16.29 | **15.50** |
| defending.bbox_width_m | 15.37 | 15.45 | **15.41** |
| defending.length_m | 14.71 | 16.29 | **15.50** |
| defending.line_x_std_m | 4.20 | 4.84 | **4.52** |
| defending.line_x_variance_m2 | 26.83 | 35.37 | **31.10** |
| defending.nearest_mate_mean_m | 8.98 | 9.49 | **9.24** |
| defending.nearest_mate_p10_m | 3.22 | 3.82 | **3.52** |
| defending.pct_of_open_play | 50.56 | 49.44 | **50** |
| defending.pct_outfield_behind_ball | 66.46 | 64.99 | **65.72** |
| defending.stretch_m | 7.83 | 8.24 | **8.04** |
| defending.swarm2_pct | 3.19 | 2.23 | **2.71** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 15.37 | 15.45 | **15.41** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 40.33 | 48.33 | **44.33** |
| counterpress_pct | 57.55 | 47.88 | **52.72** |
| forward_recovery_speed_mps_0_5s | 5.82 | 6.07 | **5.95** |
| forward_sprint_share_0_5s | 46.62 | 51.74 | **49.18** |
| forward_sprint_share_0_5s_7mps | 35.23 | 40.53 | **37.88** |
| forwards_staying_high_mean | 0.87 | 0.92 | **0.89** |
| in_shape_at_turnover_pct | 47.73 | 49.43 | **48.58** |
| mid_recovery_speed_mps_0_5s | 6.01 | 6.16 | **6.09** |
| mid_sprint_share_0_5s | 52.05 | 54.17 | **53.11** |
| mid_sprint_share_0_5s_7mps | 41.11 | 43.06 | **42.08** |
| outfield_stamina_end_permille | 980.6 | 977 | **978.8** |
| pct_outfield_behind_ball_at_3s | 68.23 | 68.38 | **68.31** |
| pct_outfield_behind_ball_at_6s | 59.68 | 62.83 | **61.25** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 18.67 | 14.79 | **16.73** |
| time_to_shape_s | 0.72 | 0.63 | **0.68** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 27.57 | 26.10 | **26.84** |
| time_to_shape_static_s | 0.84 | 0.68 | **0.76** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.02 | 22.33 | **21.67** |
| cluster_pct | 4.00 | 3.26 | **3.63** |
| depth_m | 19.07 | 18.71 | **18.89** |
| forward_options_mean | 0.26 | 0.21 | **0.24** |
| nearest_option_dist_m | 12.76 | 12.19 | **12.47** |
| open_options_mean | 1.25 | 1.24 | **1.25** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 65.04 | 65.64 | **65.34** |
| passes_completed_tracked | 175.3 | 203.7 | **189.5** |
| release_pass_completed_pct | 55.77 | 70.85 | **63.31** |
| releases_per_10min | 35.66 | 42.00 | **38.83** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 3.33 | 3.00 | **3.17** |
| ticks_with_le1_option_pct | 55.67 | 57.62 | **56.65** |
| width_m | 16.30 | 16.73 | **16.51** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.61 | 13.50 | **13.56** |
| accel_gt10_pct | 51.64 | 50.48 | **51.06** |
| accel_mean_mps2 | 13.49 | 13.35 | **13.42** |
| class_time_pct.0 | 12.46 | 13.08 | **12.77** |
| class_time_pct.1 | 10.27 | 8.60 | **9.44** |
| class_time_pct.2 | 59.31 | 59.63 | **59.47** |
| class_time_pct.3 | 17.96 | 18.69 | **18.32** |
| dspeed_max_mps_per_tick | 6.45 | 6.49 | **6.47** |
| heading_change_p95_deg_per_tick_gt3mps | 4.74 | 4.69 | **4.72** |
| heading_change_pct.0_10 | 97.91 | 97.89 | **97.90** |
| heading_change_pct.10_45 | 2.08 | 2.10 | **2.09** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 15.87 | 16.49 | **16.18** |
| lateral_accel_mean_mps2 | 9.04 | 8.95 | **8.99** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 111.2 | 122.5 | **116.8** |
| side_flips_by_class.0_share_pct | 37.47 | 41.99 | **39.73** |
| side_flips_by_class.1_per_player_min | 36.87 | 36.02 | **36.45** |
| side_flips_by_class.1_share_pct | 10.21 | 8.08 | **9.14** |
| side_flips_by_class.2_per_player_min | 25.89 | 26.03 | **25.96** |
| side_flips_by_class.2_share_pct | 41.41 | 40.59 | **41.00** |
| side_flips_by_class.3_per_player_min | 22.79 | 19.08 | **20.94** |
| side_flips_by_class.3_share_pct | 10.92 | 9.34 | **10.13** |
| side_flips_cause.desired_per_player_min | 15.88 | 18.12 | **17.00** |
| side_flips_cause.filter_per_player_min | 17.24 | 16.18 | **16.71** |
| side_flips_cause.limiter_per_player_min | 1.37 | 1.43 | **1.40** |
| side_flips_cause.sampler_per_player_min | 2.57 | 2.48 | **2.53** |
| side_flips_per_player_min | 37.05 | 38.21 | **37.63** |
| side_flips_schmitt_per_player_min | 49.43 | 48.35 | **48.89** |
| side_flips_speed_ge3_per_player_min | 46.70 | 49.20 | **47.95** |
| side_flips_speed_lt3_per_player_min | 16.44 | 15.23 | **15.83** |
| speed_oscillation_pct | 5.24 | 5.32 | **5.28** |
| turn_rate_mean_deg_per_s | 116.3 | 115.4 | **115.9** |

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
| correction_vel_corrected_p50_mps | 0.39 | 0.43 | **0.41** |
| correction_vel_corrected_p99_mps | 12.69 | 13.03 | **12.86** |
| correction_vel_corrected_pct | 0.11 | 0.11 | **0.11** |
| correction_vel_max_mps | 12.94 | 13.91 | **13.42** |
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
| cruise_over72_pct | 31.83 | 30.34 | **31.08** |
| dual_chaser_pct_of_loose | 20.26 | 20.36 | **20.31** |
| dual_chaser_ticks_per_min | 406.6 | 407.6 | **407.1** |
| engagers3_pct_of_carrier_ticks | 0.09 | 0.12 | **0.10** |
| engagers3_ticks_per_min | 0.73 | 1.00 | **0.87** |
| mark_steal_per_defender_min | 0.22 | 0.08 | **0.15** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 4.33 | 3 | **3.67** |
| headers_clear | 0 | 0 | **0** |
| headers_pass | 2 | 1 | **1.50** |
| headers_shot | 2.33 | 2 | **2.17** |
| jumps_gk | 5.33 | 5.33 | **5.33** |
| jumps_outfield | 10.67 | 8.67 | **9.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 18.78 | 15.50 | 31-46 |
| width_m | 16.63 | 15.41 | 35-48 |
| stretch_m | 9.26 | 8.04 | 7-16 |
| nearest_mate_mean_m | 10.41 | 9.24 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 4.05 | 3.52 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 world_class vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `f5adc0927c1acd01` | |
| 2 | `03f4758b5f008673` | |
| 3 | `a2edbef46d309d55` | |

Match meta (mean over seeds): goals_total = 3.33, open_play_minutes = 10.01, open_play_pct_of_ticks = 94.80, shots_total = 19, ticks_simulated = 38021.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 2 | **1.50** |
| goals | 1.33 | 2 | **1.67** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 86.20 | 86.28 | **86.24** |
| possession_pct | 49.20 | 50.80 | **50** |
| shots | 6.67 | 12.33 | **9.50** |
| shots_on_target | 4.33 | 4.67 | **4.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 6.67 | 12.33 | **9.50** |
| goals_per_shot | 0.25 | 0.16 | **0.21** |
| mean_distance_m | 10.22 | 10.49 | **10.35** |
| outside_box_pct | 37.30 | 25.68 | **31.49** |
| penalties | 0 | 0 | **0** |
| per_10min | 6.66 | 12.32 | **9.49** |
| sot_pct | 66.03 | 36.74 | **51.39** |
| xg | 1.33 | 2.50 | **1.91** |
| xg_per_10min | 1.32 | 2.50 | **1.91** |
| xg_per_shot | 0.22 | 0.21 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 217.1 | 219.1 | **218.1** |
| clearances_per_10min | 0.66 | 2.33 | **1.50** |
| completion.ground_pct | 90.52 | 89.67 | **90.09** |
| completion.lofted_pct | 23.33 | 63.89 | **43.61** |
| completion.switch_pct | 66.67 | 83.33 | **75** |
| completion.through_pct | 80.48 | 84.54 | **82.51** |
| completion_pct | 85.61 | 86.63 | **86.12** |
| forward_share_pct | 49.10 | 49.52 | **49.31** |
| ground_share_pct | 58.44 | 58.97 | **58.70** |
| intercepted_pct | 10.75 | 8.49 | **9.62** |
| lofted_share_pct | 1.53 | 2.72 | **2.12** |
| mean_length_m | 12.57 | 12.04 | **12.31** |
| restart_passes_per_10min | 16.31 | 10.32 | **13.32** |
| switch_share_pct | 1.67 | 1.04 | **1.36** |
| through_share_pct | 40.03 | 38.32 | **39.17** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 17.64 | 19.31 | **18.48** |
| interceptions_per_10min | 18.64 | 23.31 | **20.97** |
| tackle_attempts_per_10min | 39.29 | 41.61 | **40.45** |
| tackle_success_pct | 62.52 | 70.10 | **66.31** |
| tackles_won_per_10min | 24.98 | 29.29 | **27.14** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.27 | 0.26 | **0.27** |
| closing_down_median_s | 0.06 | 0.08 | **0.07** |
| closing_down_unpressed_pct | 49.21 | 46.33 | **47.77** |
| pressure_share_pct | 33.11 | 32.81 | **32.96** |
| receptions_per_10min | 245.7 | 244.7 | **245.2** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 3.70 | 3.03 | **3.37** |
| goals_within_10s_per_10min | 0.33 | 0.33 | **0.33** |
| high_turnovers_won_per_10min | 11.66 | 10.99 | **11.32** |
| shot_pct_of_high_turnovers | 9.76 | 37.12 | **23.44** |
| shots_within_10s_per_10min | 1.00 | 4.33 | **2.66** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 1 | **1** |
| blue_cards | 0 | 0.33 | **0.17** |
| fouls | 1 | 2 | **1.50** |
| fouls.challenge_per_10min | 1.00 | 1.00 | **1.00** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 1.00 | **0.50** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.00 | 2.00 | **1.50** |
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
| carrier_episodes_per_10min | 21.31 | 27.30 | **24.30** |
| controlled_player_episodes_per_10min | 89.90 | 83.24 | **86.57** |
| episodes_per_10min | 134.2 | 134.2 | **134.2** |
| initiated_per_10min | 64.25 | 69.92 | **67.09** |
| off_ball_episodes_per_10min | 85.57 | 85.57 | **85.57** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 22.54 | 61.67 | **42.10** |
| catches | 1 | 3.33 | **2.17** |
| claims_non_save | 1 | 0.33 | **0.67** |
| dive.count | 7 | 5.67 | **6.33** |
| dive.down_max_ticks | 58.67 | 29.67 | **44.17** |
| dive.down_mean_ticks | 21.22 | 20.37 | **20.80** |
| dive.duration_max_ticks | 93.67 | 35 | **64.33** |
| dive.duration_mean_ticks | 40.80 | 26.52 | **33.66** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 1.33 | 0 | **0.67** |
| dive.in_goal_scored_pct | 8.33 | 11.11 | **9.72** |
| dive.live_ball_down.airborne_ticks_per_10min | 80.24 | 55.25 | **67.74** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 95.21 | 57.91 | **76.56** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 14.99 | 7.65 | **11.32** |
| dive.live_ball_down_ticks | 110.3 | 65.67 | **88** |
| dive.live_ball_down_ticks_per_10min | 110.2 | 65.55 | **87.88** |
| dive.per_10min | 6.99 | 5.66 | **6.32** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 77.33 | 56.59 | **66.96** |
| excursion_mean_s | 0.48 | 0.51 | **0.49** |
| excursions_gt1s_per_10min | 0.33 | 0.33 | **0.33** |
| gathers | 2 | 3.67 | **2.83** |
| goals_conceded | 2 | 1.33 | **1.67** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 1.33 | **1** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.33 | 1.51 | **1.42** |
| hands.hold_mean_s | 1.30 | 1.27 | **1.28** |
| hands.holds | 1.33 | 3.67 | **2.50** |
| line_dist_at_conceded_shot_mean_m | 2.93 | 2.61 | **2.77** |
| line_dist_max_m | 6.20 | 5.57 | **5.89** |
| line_dist_mean_m | 3.08 | 3.13 | **3.10** |
| parries | 3.33 | 1.67 | **2.50** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.25 | 0.10 | **0.18** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0.33 | 0 | **0.17** |
| rush_count | 3.33 | 0.67 | **2** |
| rush_per_10min | 3.33 | 0.67 | **2.00** |
| saves | 5 | 5 | **5** |
| tips_over | 0.67 | 0 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.32 | 9.06 | **9.19** |
| attacking.anchor_dist_m.forward | 13.10 | 13.01 | **13.06** |
| attacking.anchor_dist_m.goalkeeper | 1.15 | 1.12 | **1.14** |
| attacking.anchor_dist_m.midfielder | 14.87 | 15.06 | **14.97** |
| attacking.anchor_dist_shape_m.defender | 6.53 | 5.92 | **6.22** |
| attacking.anchor_dist_shape_m.forward | 10.77 | 9.91 | **10.34** |
| attacking.anchor_dist_shape_m.midfielder | 10.22 | 10.11 | **10.17** |
| attacking.bbox_area_m2 | 304.7 | 305.4 | **305.0** |
| attacking.bbox_depth_m | 17.89 | 18.44 | **18.17** |
| attacking.bbox_width_m | 16.44 | 15.92 | **16.18** |
| attacking.length_m | 17.89 | 18.44 | **18.17** |
| attacking.nearest_mate_mean_m | 10.09 | 10.15 | **10.12** |
| attacking.nearest_mate_p10_m | 3.81 | 3.74 | **3.77** |
| attacking.pct_of_open_play | 48.97 | 51.03 | **50** |
| attacking.stretch_m | 8.96 | 9.08 | **9.02** |
| attacking.width_m | 16.44 | 15.92 | **16.18** |
| defending.anchor_dist_m.defender | 7.90 | 8.84 | **8.37** |
| defending.anchor_dist_m.forward | 14.36 | 14.72 | **14.54** |
| defending.anchor_dist_m.goalkeeper | 1.38 | 1.36 | **1.37** |
| defending.anchor_dist_m.midfielder | 13.94 | 13.17 | **13.55** |
| defending.anchor_dist_shape_m.defender | 7.76 | 8.53 | **8.14** |
| defending.anchor_dist_shape_m.forward | 9.53 | 10.40 | **9.97** |
| defending.anchor_dist_shape_m.midfielder | 9.23 | 8.82 | **9.02** |
| defending.bbox_area_m2 | 252.4 | 256.8 | **254.6** |
| defending.bbox_depth_m | 15.50 | 15.09 | **15.30** |
| defending.bbox_width_m | 15.78 | 16.18 | **15.98** |
| defending.length_m | 15.50 | 15.09 | **15.30** |
| defending.line_x_std_m | 4.51 | 4.47 | **4.49** |
| defending.line_x_variance_m2 | 30.24 | 28.96 | **29.60** |
| defending.nearest_mate_mean_m | 9.39 | 9.35 | **9.37** |
| defending.nearest_mate_p10_m | 3.94 | 3.21 | **3.57** |
| defending.pct_of_open_play | 51.03 | 48.97 | **50** |
| defending.pct_outfield_behind_ball | 64.16 | 67.00 | **65.58** |
| defending.stretch_m | 8.10 | 8.18 | **8.14** |
| defending.swarm2_pct | 2.16 | 3.32 | **2.74** |
| defending.swarm3_pct | 0 | 0.00 | **0.00** |
| defending.width_m | 15.78 | 16.18 | **15.98** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 46.28 | 38.96 | **42.62** |
| counterpress_pct | 44.28 | 60.71 | **52.49** |
| forward_recovery_speed_mps_0_5s | 5.99 | 6.03 | **6.01** |
| forward_sprint_share_0_5s | 51.26 | 51.22 | **51.24** |
| forward_sprint_share_0_5s_7mps | 39.59 | 40.63 | **40.11** |
| forwards_staying_high_mean | 0.87 | 0.76 | **0.81** |
| in_shape_at_turnover_pct | 43.27 | 54.22 | **48.75** |
| mid_recovery_speed_mps_0_5s | 6.00 | 6.10 | **6.05** |
| mid_sprint_share_0_5s | 52.09 | 53.28 | **52.68** |
| mid_sprint_share_0_5s_7mps | 40.65 | 42.48 | **41.56** |
| outfield_stamina_end_permille | 988.5 | 971.3 | **979.9** |
| pct_outfield_behind_ball_at_3s | 63.94 | 66.80 | **65.37** |
| pct_outfield_behind_ball_at_6s | 57.00 | 66.74 | **61.87** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 13.46 | 22.01 | **17.73** |
| time_to_shape_s | 0.91 | 0.66 | **0.78** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 26.44 | 29.53 | **27.99** |
| time_to_shape_static_s | 0.74 | 0.75 | **0.75** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.61 | 21.79 | **21.70** |
| cluster_pct | 5.50 | 4.97 | **5.23** |
| depth_m | 18.24 | 18.79 | **18.51** |
| forward_options_mean | 0.22 | 0.21 | **0.22** |
| nearest_option_dist_m | 12.37 | 12.50 | **12.43** |
| open_options_mean | 1.18 | 1.17 | **1.17** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 61.26 | 66.76 | **64.01** |
| passes_completed_tracked | 185 | 186 | **185.5** |
| release_pass_completed_pct | 53.37 | 62.89 | **58.13** |
| releases_per_10min | 38.96 | 35.95 | **37.45** |
| run_abandon_per_10min | 0.33 | 0.33 | **0.33** |
| runs_in_behind_per_10min | 4.66 | 6.66 | **5.66** |
| ticks_with_le1_option_pct | 60.99 | 61.39 | **61.19** |
| width_m | 16.39 | 15.60 | **15.99** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 13.53 | 13.62 | **13.57** |
| accel_gt10_pct | 51.28 | 51.18 | **51.23** |
| accel_mean_mps2 | 13.42 | 13.48 | **13.45** |
| class_time_pct.0 | 12.86 | 12.87 | **12.86** |
| class_time_pct.1 | 8.97 | 9.84 | **9.40** |
| class_time_pct.2 | 60.47 | 59.29 | **59.88** |
| class_time_pct.3 | 17.71 | 18.00 | **17.85** |
| dspeed_max_mps_per_tick | 6.16 | 6.50 | **6.33** |
| heading_change_p95_deg_per_tick_gt3mps | 4.65 | 4.72 | **4.68** |
| heading_change_pct.0_10 | 97.88 | 97.85 | **97.86** |
| heading_change_pct.10_45 | 2.11 | 2.14 | **2.13** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0 | **0.00** |
| heading_sign_flips_per_player_min | 16.49 | 15.70 | **16.10** |
| lateral_accel_mean_mps2 | 8.88 | 9.13 | **9.00** |
| reversals_per_player_min | 0.02 | 0 | **0.01** |
| side_flips_by_class.0_per_player_min | 115.2 | 114.3 | **114.8** |
| side_flips_by_class.0_share_pct | 40.26 | 39.98 | **40.12** |
| side_flips_by_class.1_per_player_min | 34.29 | 34.13 | **34.21** |
| side_flips_by_class.1_share_pct | 8.37 | 9.10 | **8.74** |
| side_flips_by_class.2_per_player_min | 25.19 | 24.96 | **25.08** |
| side_flips_by_class.2_share_pct | 41.40 | 40.22 | **40.81** |
| side_flips_by_class.3_per_player_min | 20.80 | 21.86 | **21.33** |
| side_flips_by_class.3_share_pct | 9.96 | 10.70 | **10.33** |
| side_flips_cause.desired_per_player_min | 16.58 | 16.11 | **16.35** |
| side_flips_cause.filter_per_player_min | 16.46 | 16.42 | **16.44** |
| side_flips_cause.limiter_per_player_min | 1.56 | 1.55 | **1.55** |
| side_flips_cause.sampler_per_player_min | 2.23 | 2.71 | **2.47** |
| side_flips_per_player_min | 36.83 | 36.79 | **36.81** |
| side_flips_schmitt_per_player_min | 48.93 | 48.57 | **48.75** |
| side_flips_speed_ge3_per_player_min | 46.86 | 47.02 | **46.94** |
| side_flips_speed_lt3_per_player_min | 14.95 | 15.10 | **15.03** |
| speed_oscillation_pct | 5.27 | 5.41 | **5.34** |
| turn_rate_mean_deg_per_s | 114.6 | 115.9 | **115.3** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.15 | 0.15 | **0.15** |
| any.depth_mean_m | 0.10 | 0.10 | **0.10** |
| any.events_per_min | 0.17 | 0.17 | **0.17** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.10 | 0.10 | **0.10** |
| any.ticks_per_min | 0.17 | 0.17 | **0.17** |
| correction_vel_corrected_p50_mps | 0.35 | 0.39 | **0.37** |
| correction_vel_corrected_p99_mps | 12.40 | 12.21 | **12.31** |
| correction_vel_corrected_pct | 0.12 | 0.12 | **0.12** |
| correction_vel_max_mps | 13.37 | 13.15 | **13.26** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.07 | 0.08 | **0.07** |
| opponent.depth_max_m | 0.00 | 0.00 | **0.00** |
| opponent.depth_mean_m | 0.00 | 0.00 | **0.00** |
| opponent.events_per_min | 0.03 | 0.03 | **0.03** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0.07 | 0.07 | **0.07** |
| teammate.depth_max_m | 0.07 | 0.15 | **0.11** |
| teammate.depth_mean_m | 0.04 | 0.15 | **0.09** |
| teammate.events_per_min | 0.07 | 0.07 | **0.07** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.03 | 0.07 | **0.05** |
| teammate.ticks_per_min | 0.07 | 0.07 | **0.07** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 1 | 1 | **1** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 14.67 | 14.67 | **14.67** |
| depth.mean_cm | 15.44 | 15.44 | **15.44** |
| depth.onset_closing_speed_mean_mps | 1.75 | 1.75 | **1.75** |
| depth.onset_closing_speed_shallow_mean_mps | 1.75 | 1.75 | **1.75** |
| depth.restart_onset_episodes_per_10min | 1.00 | 1.00 | **1.00** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1.00 | 1.00 | **1.00** |
| depth.ticks_gt5cm_per_10min | 1.00 | 1.00 | **1.00** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 31.51 | 32.50 | **32.00** |
| dual_chaser_pct_of_loose | 20.83 | 20.10 | **20.47** |
| dual_chaser_ticks_per_min | 416.1 | 401.9 | **409.0** |
| engagers3_pct_of_carrier_ticks | 0.11 | 0.22 | **0.16** |
| engagers3_ticks_per_min | 0.87 | 1.63 | **1.25** |
| mark_steal_per_defender_min | 0.03 | 0.04 | **0.04** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 3 | 2.67 | **2.83** |
| headers_clear | 0.67 | 0.33 | **0.50** |
| headers_pass | 2 | 0 | **1** |
| headers_shot | 0.33 | 2.33 | **1.33** |
| jumps_gk | 8 | 3.67 | **5.83** |
| jumps_outfield | 8 | 6 | **7** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 18.17 | 15.30 | 31-46 |
| width_m | 16.18 | 15.98 | 35-48 |
| stretch_m | 9.02 | 8.14 | 7-16 |
| nearest_mate_mean_m | 10.12 | 9.37 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.77 | 3.57 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 legendary vs amateur (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `bf36e1fa1068d33c` | |
| 2 | `1608630acb992583` | |
| 3 | `926043a31fd47f1b` | |

Match meta (mean over seeds): goals_total = 6.33, open_play_minutes = 10.01, open_play_pct_of_ticks = 92.70, shots_total = 28.67, ticks_simulated = 38873

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.67 | 0.67 | **1.17** |
| goals | 5 | 1.33 | **3.17** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 86.03 | 87.48 | **86.75** |
| possession_pct | 49.63 | 50.37 | **50** |
| shots | 20 | 8.67 | **14.33** |
| shots_on_target | 11 | 3.67 | **7.33** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 20 | 8.67 | **14.33** |
| goals_per_shot | 0.25 | 0.13 | **0.19** |
| mean_distance_m | 9.62 | 12.03 | **10.82** |
| outside_box_pct | 26.72 | 58.06 | **42.39** |
| penalties | 0 | 0 | **0** |
| per_10min | 19.99 | 8.66 | **14.32** |
| sot_pct | 54.92 | 43.07 | **49.00** |
| xg | 4.68 | 1.94 | **3.31** |
| xg_per_10min | 4.67 | 1.93 | **3.30** |
| xg_per_shot | 0.23 | 0.21 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 207.2 | 134.3 | **170.7** |
| clearances_per_10min | 5.33 | 0.67 | **3.00** |
| completion.ground_pct | 92.82 | 83.78 | **88.30** |
| completion.lofted_pct | 61.85 | 36.67 | **49.26** |
| completion.switch_pct | 45 | 33.33 | **39.17** |
| completion.through_pct | 76.57 | 88.38 | **82.48** |
| completion_pct | 86.06 | 83.40 | **84.73** |
| forward_share_pct | 47.30 | 53.09 | **50.20** |
| ground_share_pct | 63.68 | 73.92 | **68.80** |
| intercepted_pct | 9.50 | 15.86 | **12.68** |
| lofted_share_pct | 4.48 | 2.87 | **3.68** |
| mean_length_m | 12.07 | 12.09 | **12.08** |
| restart_passes_per_10min | 9.99 | 16.32 | **13.16** |
| switch_share_pct | 1.10 | 0.75 | **0.92** |
| through_share_pct | 31.84 | 23.20 | **27.52** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 17.32 | 19.66 | **18.49** |
| interceptions_per_10min | 20.99 | 19.65 | **20.32** |
| tackle_attempts_per_10min | 40.97 | 10.66 | **25.82** |
| tackle_success_pct | 68.28 | 90.24 | **79.26** |
| tackles_won_per_10min | 27.98 | 9.66 | **18.82** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.39 | 0.32 | **0.35** |
| closing_down_median_s | 0.14 | 0.01 | **0.08** |
| closing_down_unpressed_pct | 37.53 | 51.74 | **44.63** |
| pressure_share_pct | 35.93 | 34.28 | **35.10** |
| receptions_per_10min | 160.9 | 232.8 | **196.9** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 16.35 | 3.70 | **10.03** |
| goals_within_10s_per_10min | 2.66 | 0.33 | **1.50** |
| high_turnovers_won_per_10min | 16.65 | 7.33 | **11.99** |
| shot_pct_of_high_turnovers | 48.89 | 16.93 | **32.91** |
| shots_within_10s_per_10min | 8.99 | 1.33 | **5.16** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 1.33 | **0.83** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.67 | 0.67 | **1.17** |
| fouls.challenge_per_10min | 1.67 | 0.67 | **1.17** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.67 | 0.67 | **1.17** |
| fouls_per_yellow | 2 | 1 | **1.50** |
| keeper_8s | 0 | 0 | **0** |
| penalties_awarded | 0 | 0 | **0** |
| penalties_conceded | 0 | 0 | **0** |
| red_cards | 0 | 0 | **0** |
| red_cards_per_10min | 0 | 0 | **0** |
| yellow_cards | 0.67 | 0.33 | **0.50** |
| yellow_cards_per_10min | 0.67 | 0.33 | **0.50** |

### Contact episodes

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_episodes_per_10min | 14.99 | 28.31 | **21.65** |
| controlled_player_episodes_per_10min | 76.29 | 84.61 | **80.45** |
| episodes_per_10min | 116.6 | 116.6 | **116.6** |
| initiated_per_10min | 64.29 | 52.30 | **58.30** |
| off_ball_episodes_per_10min | 73.29 | 73.29 | **73.29** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 22.22 | 43.23 | **32.73** |
| catches | 0.67 | 3 | **1.83** |
| claims_non_save | 1 | 2 | **1.50** |
| dive.count | 3 | 10.33 | **6.67** |
| dive.down_max_ticks | 26.33 | 54.67 | **40.50** |
| dive.down_mean_ticks | 17.31 | 25.76 | **21.53** |
| dive.duration_max_ticks | 46 | 86.33 | **66.17** |
| dive.duration_mean_ticks | 32.31 | 37.01 | **34.66** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.67 | **0.33** |
| dive.in_goal_scored_pct | 11.11 | 4.17 | **7.64** |
| dive.live_ball_down.airborne_ticks_per_10min | 39.63 | 109.2 | **74.44** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 47.29 | 125.5 | **86.42** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 4.99 | 21.98 | **13.49** |
| dive.live_ball_down_ticks | 52.33 | 147.7 | **100** |
| dive.live_ball_down_ticks_per_10min | 52.28 | 147.5 | **99.90** |
| dive.per_10min | 3.00 | 10.32 | **6.66** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 65.64 | 69.36 | **67.50** |
| excursion_mean_s | 0.14 | 0.16 | **0.15** |
| excursions_gt1s_per_10min | 0 | 0 | **0** |
| gathers | 1.67 | 5 | **3.33** |
| goals_conceded | 1.33 | 5 | **3.17** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 2.33 | **1.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.89 | 1.89 | **1.39** |
| hands.hold_mean_s | 1.17 | 1.44 | **1.30** |
| hands.holds | 1 | 3.67 | **2.33** |
| line_dist_at_conceded_shot_mean_m | 1.17 | 2.78 | **1.98** |
| line_dist_max_m | 5.57 | 5.57 | **5.57** |
| line_dist_mean_m | 3.11 | 3.00 | **3.05** |
| parries | 3 | 3.33 | **3.17** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.03 | 0.04 | **0.04** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.67 | **0.33** |
| rush_count | 1.33 | 1 | **1.17** |
| rush_per_10min | 1.33 | 1.00 | **1.17** |
| saves | 3.67 | 7.33 | **5.50** |
| tips_over | 0 | 1 | **0.50** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.26 | 9.87 | **9.57** |
| attacking.anchor_dist_m.forward | 12.25 | 14.47 | **13.36** |
| attacking.anchor_dist_m.goalkeeper | 1.12 | 1.17 | **1.15** |
| attacking.anchor_dist_m.midfielder | 15.40 | 17.46 | **16.43** |
| attacking.anchor_dist_shape_m.defender | 5.30 | 6.59 | **5.95** |
| attacking.anchor_dist_shape_m.forward | 9.17 | 10.57 | **9.87** |
| attacking.anchor_dist_shape_m.midfielder | 9.16 | 12.40 | **10.78** |
| attacking.bbox_area_m2 | 370.3 | 299.9 | **335.1** |
| attacking.bbox_depth_m | 20.28 | 18.15 | **19.22** |
| attacking.bbox_width_m | 17.89 | 16.18 | **17.03** |
| attacking.length_m | 20.28 | 18.15 | **19.22** |
| attacking.nearest_mate_mean_m | 11.24 | 10.11 | **10.67** |
| attacking.nearest_mate_p10_m | 4.02 | 3.90 | **3.96** |
| attacking.pct_of_open_play | 52.15 | 47.85 | **50** |
| attacking.stretch_m | 9.98 | 9.00 | **9.49** |
| attacking.width_m | 17.89 | 16.18 | **17.03** |
| defending.anchor_dist_m.defender | 8.28 | 8.70 | **8.49** |
| defending.anchor_dist_m.forward | 14.83 | 15.81 | **15.32** |
| defending.anchor_dist_m.goalkeeper | 1.34 | 1.38 | **1.36** |
| defending.anchor_dist_m.midfielder | 14.40 | 16.03 | **15.21** |
| defending.anchor_dist_shape_m.defender | 7.83 | 8.15 | **7.99** |
| defending.anchor_dist_shape_m.forward | 9.88 | 9.27 | **9.57** |
| defending.anchor_dist_shape_m.midfielder | 9.01 | 11.02 | **10.01** |
| defending.bbox_area_m2 | 313.9 | 240.1 | **277.0** |
| defending.bbox_depth_m | 17.32 | 14.65 | **15.99** |
| defending.bbox_width_m | 17.00 | 16.22 | **16.61** |
| defending.length_m | 17.32 | 14.65 | **15.99** |
| defending.line_x_std_m | 5.45 | 3.88 | **4.66** |
| defending.line_x_variance_m2 | 45.35 | 21.32 | **33.34** |
| defending.nearest_mate_mean_m | 10.15 | 9.47 | **9.81** |
| defending.nearest_mate_p10_m | 3.27 | 4.75 | **4.01** |
| defending.pct_of_open_play | 47.85 | 52.15 | **50** |
| defending.pct_outfield_behind_ball | 64.27 | 65.15 | **64.71** |
| defending.stretch_m | 8.96 | 7.91 | **8.43** |
| defending.swarm2_pct | 4.56 | 0.45 | **2.50** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 17.00 | 16.22 | **16.61** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 27.65 | 43.64 | **35.64** |
| counterpress_pct | 68.53 | 41.97 | **55.25** |
| forward_recovery_speed_mps_0_5s | 6.32 | 5.75 | **6.03** |
| forward_sprint_share_0_5s | 55.70 | 45.23 | **50.47** |
| forward_sprint_share_0_5s_7mps | 44.38 | 34.32 | **39.35** |
| forwards_staying_high_mean | 0.83 | 0.86 | **0.84** |
| in_shape_at_turnover_pct | 58.38 | 40.14 | **49.26** |
| mid_recovery_speed_mps_0_5s | 6.22 | 5.82 | **6.02** |
| mid_sprint_share_0_5s | 55.57 | 48.60 | **52.08** |
| mid_sprint_share_0_5s_7mps | 46.48 | 36.89 | **41.68** |
| outfield_stamina_end_permille | 958 | 990.1 | **974.0** |
| pct_outfield_behind_ball_at_3s | 63.37 | 66.56 | **64.96** |
| pct_outfield_behind_ball_at_6s | 65.97 | 56.15 | **61.06** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 13.07 | 14.48 | **13.78** |
| time_to_shape_s | 0.87 | 0.79 | **0.83** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 26.55 | 31.27 | **28.91** |
| time_to_shape_static_s | 0.73 | 0.77 | **0.75** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 22.37 | 22.03 | **22.20** |
| cluster_pct | 2.99 | 4.40 | **3.70** |
| depth_m | 20.23 | 18.48 | **19.36** |
| forward_options_mean | 0.22 | 0.16 | **0.19** |
| nearest_option_dist_m | 13.26 | 12.30 | **12.78** |
| open_options_mean | 1.24 | 1.13 | **1.19** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 67.67 | 63.51 | **65.59** |
| passes_completed_tracked | 176.3 | 108.3 | **142.3** |
| release_pass_completed_pct | 56.08 | 49.17 | **52.62** |
| releases_per_10min | 34.31 | 5.00 | **19.65** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 6.33 | 2.67 | **4.50** |
| ticks_with_le1_option_pct | 56.16 | 62.47 | **59.31** |
| width_m | 17.58 | 16.35 | **16.96** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.55 | 12.53 | **12.54** |
| accel_gt10_pct | 47.22 | 46.49 | **46.85** |
| accel_mean_mps2 | 12.48 | 12.40 | **12.44** |
| class_time_pct.0 | 12.46 | 12.07 | **12.26** |
| class_time_pct.1 | 9.29 | 8.34 | **8.81** |
| class_time_pct.2 | 61.04 | 60.30 | **60.67** |
| class_time_pct.3 | 17.21 | 19.30 | **18.25** |
| dspeed_max_mps_per_tick | 6.71 | 6.56 | **6.63** |
| heading_change_p95_deg_per_tick_gt3mps | 4.61 | 4.54 | **4.58** |
| heading_change_pct.0_10 | 97.87 | 98.02 | **97.95** |
| heading_change_pct.10_45 | 2.12 | 1.97 | **2.04** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 13.94 | 11.70 | **12.82** |
| lateral_accel_mean_mps2 | 8.49 | 7.97 | **8.23** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 107.4 | 81.48 | **94.46** |
| side_flips_by_class.0_share_pct | 40.79 | 34.60 | **37.69** |
| side_flips_by_class.1_per_player_min | 30.36 | 32.14 | **31.25** |
| side_flips_by_class.1_share_pct | 8.59 | 9.45 | **9.02** |
| side_flips_by_class.2_per_player_min | 22.17 | 20.86 | **21.52** |
| side_flips_by_class.2_share_pct | 41.12 | 44.30 | **42.71** |
| side_flips_by_class.3_per_player_min | 18.20 | 17.20 | **17.70** |
| side_flips_by_class.3_share_pct | 9.50 | 11.65 | **10.58** |
| side_flips_cause.desired_per_player_min | 14.57 | 11.15 | **12.86** |
| side_flips_cause.filter_per_player_min | 14.52 | 14.19 | **14.35** |
| side_flips_cause.limiter_per_player_min | 1.54 | 1.39 | **1.47** |
| side_flips_cause.sampler_per_player_min | 2.27 | 1.67 | **1.97** |
| side_flips_per_player_min | 32.90 | 28.41 | **30.65** |
| side_flips_schmitt_per_player_min | 43.23 | 42.01 | **42.62** |
| side_flips_speed_ge3_per_player_min | 43.05 | 35.73 | **39.39** |
| side_flips_speed_lt3_per_player_min | 12.98 | 13.53 | **13.26** |
| speed_oscillation_pct | 4.95 | 5.24 | **5.09** |
| turn_rate_mean_deg_per_s | 110.1 | 106.2 | **108.2** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.07 | 0.07 | **0.07** |
| any.depth_mean_m | 0.04 | 0.04 | **0.04** |
| any.events_per_min | 0.07 | 0.07 | **0.07** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.03 | 0.03 | **0.03** |
| any.ticks_per_min | 0.07 | 0.07 | **0.07** |
| correction_vel_corrected_p50_mps | 0.43 | 0.43 | **0.43** |
| correction_vel_corrected_p99_mps | 12.25 | 13.03 | **12.64** |
| correction_vel_corrected_pct | 0.10 | 0.10 | **0.10** |
| correction_vel_max_mps | 12.82 | 13.52 | **13.17** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.07 | 0.06 | **0.07** |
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
| teammate.ticks_gt1cm_per_min | 0.03 | 0 | **0.02** |
| teammate.ticks_per_min | 0.07 | 0 | **0.03** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.33 | 7.33 | **7.33** |
| depth.mean_cm | 11.13 | 11.13 | **11.13** |
| depth.onset_closing_speed_mean_mps | 0.59 | 0.59 | **0.59** |
| depth.onset_closing_speed_shallow_mean_mps | 0.59 | 0.59 | **0.59** |
| depth.restart_onset_episodes_per_10min | 0.33 | 0.33 | **0.33** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.33 | 0.33 | **0.33** |
| depth.ticks_gt5cm_per_10min | 0.33 | 0.33 | **0.33** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 32.64 | 30.40 | **31.52** |
| dual_chaser_pct_of_loose | 16.85 | 16.17 | **16.51** |
| dual_chaser_ticks_per_min | 329.0 | 315.9 | **322.4** |
| engagers3_pct_of_carrier_ticks | 0.20 | 0.06 | **0.13** |
| engagers3_ticks_per_min | 1.56 | 0.50 | **1.03** |
| mark_steal_per_defender_min | 0 | 0.15 | **0.07** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 7 | 3.33 | **5.17** |
| headers_clear | 0.67 | 2 | **1.33** |
| headers_pass | 1.33 | 0.67 | **1** |
| headers_shot | 5 | 0.67 | **2.83** |
| jumps_gk | 3.67 | 8.67 | **6.17** |
| jumps_outfield | 10 | 13 | **11.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.22 | 15.99 | 31-46 |
| width_m | 17.03 | 16.61 | 35-48 |
| stretch_m | 9.49 | 8.43 | 7-16 |
| nearest_mate_mean_m | 10.67 | 9.81 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.96 | 4.01 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 5v5 amateur vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 5v5 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `ebb393eb068e071a` | |
| 2 | `891d423aa52136f3` | |
| 3 | `a026c23e42d9168a` | |

Match meta (mean over seeds): goals_total = 5, open_play_minutes = 10.01, open_play_pct_of_ticks = 93.58, shots_total = 22.33, ticks_simulated = 38518

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 0.67 | **1** |
| goals | 0.67 | 4.33 | **2.50** |
| offsides | 1 | 1 | **1** |
| passes_completed_pct | 88.20 | 84.48 | **86.34** |
| possession_pct | 44.93 | 55.07 | **50** |
| shots | 5.33 | 17 | **11.17** |
| shots_on_target | 3.33 | 8 | **5.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 5.33 | 17 | **11.17** |
| goals_per_shot | 0.12 | 0.25 | **0.18** |
| mean_distance_m | 11.04 | 9.63 | **10.33** |
| outside_box_pct | 44.44 | 32.81 | **38.63** |
| penalties | 0 | 0 | **0** |
| per_10min | 5.33 | 16.99 | **11.16** |
| sot_pct | 62.22 | 43.58 | **52.90** |
| xg | 1.10 | 4.11 | **2.61** |
| xg_per_10min | 1.10 | 4.11 | **2.61** |
| xg_per_shot | 0.21 | 0.24 | **0.22** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 144.9 | 214.8 | **179.8** |
| clearances_per_10min | 2.00 | 2.67 | **2.33** |
| completion.ground_pct | 85.96 | 91.67 | **88.81** |
| completion.lofted_pct | 63.33 | 42.66 | **53.00** |
| completion.switch_pct | 83.33 | 43.89 | **63.61** |
| completion.through_pct | 75.37 | 78.66 | **77.01** |
| completion_pct | 82.44 | 85.33 | **83.88** |
| forward_share_pct | 59.59 | 47.77 | **53.68** |
| ground_share_pct | 74.32 | 61.72 | **68.02** |
| intercepted_pct | 15.73 | 9.67 | **12.70** |
| lofted_share_pct | 3.17 | 4.26 | **3.71** |
| mean_length_m | 12.07 | 12.36 | **12.22** |
| restart_passes_per_10min | 18.65 | 7.99 | **13.32** |
| switch_share_pct | 0.88 | 1.88 | **1.38** |
| through_share_pct | 22.52 | 34.03 | **28.27** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 22.65 | 15.65 | **19.15** |
| interceptions_per_10min | 20.98 | 22.65 | **21.81** |
| tackle_attempts_per_10min | 8.00 | 40.29 | **24.14** |
| tackle_success_pct | 90.30 | 69.11 | **79.71** |
| tackles_won_per_10min | 7.33 | 27.64 | **17.49** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.34 | 0.31 | **0.32** |
| closing_down_median_s | 0.03 | 0.13 | **0.08** |
| closing_down_unpressed_pct | 52.88 | 40.21 | **46.54** |
| pressure_share_pct | 34.63 | 36.15 | **35.39** |
| receptions_per_10min | 234.5 | 167.2 | **200.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 6.67 | 13.33 | **10** |
| goals_within_10s_per_10min | 0.33 | 2.33 | **1.33** |
| high_turnovers_won_per_10min | 6.00 | 16.32 | **11.16** |
| shot_pct_of_high_turnovers | 18.89 | 46.22 | **32.55** |
| shots_within_10s_per_10min | 1.00 | 8.33 | **4.66** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 1 | **0.83** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 0.67 | **1** |
| fouls.challenge_per_10min | 1.33 | 0.67 | **1.00** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0 | **0** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 0.67 | **1.00** |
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
| carrier_episodes_per_10min | 24.32 | 15.65 | **19.99** |
| controlled_player_episodes_per_10min | 86.26 | 77.27 | **81.77** |
| episodes_per_10min | 122.6 | 122.6 | **122.6** |
| initiated_per_10min | 51.29 | 71.27 | **61.28** |
| off_ball_episodes_per_10min | 82.59 | 82.59 | **82.59** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 55.19 | 15 | **35.09** |
| catches | 3.67 | 0.67 | **2.17** |
| claims_non_save | 0.67 | 0.67 | **0.67** |
| dive.count | 9 | 3 | **6** |
| dive.down_max_ticks | 63.67 | 24.33 | **44** |
| dive.down_mean_ticks | 23.80 | 14.25 | **19.02** |
| dive.duration_max_ticks | 94.67 | 40.67 | **67.67** |
| dive.duration_mean_ticks | 38.53 | 25.17 | **31.85** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.67 | 0 | **0.33** |
| dive.in_goal_scored_pct | 8.33 | 0 | **4.17** |
| dive.live_ball_down.airborne_ticks_per_10min | 98.94 | 41.32 | **70.13** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 105.3 | 49.65 | **77.46** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 7.32 | 13.66 | **10.49** |
| dive.live_ball_down_ticks | 112.7 | 63.33 | **88** |
| dive.live_ball_down_ticks_per_10min | 112.6 | 63.31 | **87.95** |
| dive.per_10min | 8.99 | 3.00 | **6.00** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 73.58 | 42.92 | **58.25** |
| excursion_mean_s | 0.70 | 0.35 | **0.53** |
| excursions_gt1s_per_10min | 0.33 | 0 | **0.17** |
| gathers | 4.33 | 1.33 | **2.83** |
| goals_conceded | 4.33 | 0.67 | **2.50** |
| goals_conceded_gk_gt3m_off_line | 2 | 0.33 | **1.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.76 | 0.51 | **1.13** |
| hands.hold_mean_s | 1.31 | 0.45 | **0.88** |
| hands.holds | 4 | 1.33 | **2.67** |
| line_dist_at_conceded_shot_mean_m | 2.98 | 1.60 | **2.29** |
| line_dist_max_m | 6.99 | 5.54 | **6.26** |
| line_dist_mean_m | 3.03 | 3.10 | **3.07** |
| parries | 2.67 | 2.67 | **2.67** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.14 | 0.06 | **0.10** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 2 | 0.67 | **1.33** |
| rush_per_10min | 2.00 | 0.67 | **1.33** |
| saves | 6.67 | 3.67 | **5.17** |
| tips_over | 0.33 | 0.33 | **0.33** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 9.17 | 9.53 | **9.35** |
| attacking.anchor_dist_m.forward | 13.72 | 12.18 | **12.95** |
| attacking.anchor_dist_m.goalkeeper | 1.18 | 1.11 | **1.14** |
| attacking.anchor_dist_m.midfielder | 16.04 | 16.68 | **16.36** |
| attacking.anchor_dist_shape_m.defender | 5.87 | 5.43 | **5.65** |
| attacking.anchor_dist_shape_m.forward | 9.51 | 9.58 | **9.54** |
| attacking.anchor_dist_shape_m.midfielder | 10.99 | 11.08 | **11.03** |
| attacking.bbox_area_m2 | 311.7 | 348.7 | **330.2** |
| attacking.bbox_depth_m | 19.49 | 20.22 | **19.86** |
| attacking.bbox_width_m | 15.80 | 16.97 | **16.38** |
| attacking.length_m | 19.49 | 20.22 | **19.86** |
| attacking.nearest_mate_mean_m | 10.27 | 10.93 | **10.60** |
| attacking.nearest_mate_p10_m | 3.99 | 3.86 | **3.92** |
| attacking.pct_of_open_play | 48.06 | 51.94 | **50** |
| attacking.stretch_m | 9.25 | 9.76 | **9.51** |
| attacking.width_m | 15.80 | 16.97 | **16.38** |
| defending.anchor_dist_m.defender | 8.62 | 8.58 | **8.60** |
| defending.anchor_dist_m.forward | 16.01 | 13.20 | **14.60** |
| defending.anchor_dist_m.goalkeeper | 1.38 | 1.30 | **1.34** |
| defending.anchor_dist_m.midfielder | 14.80 | 14.65 | **14.73** |
| defending.anchor_dist_shape_m.defender | 8.43 | 7.24 | **7.84** |
| defending.anchor_dist_shape_m.forward | 9.51 | 8.94 | **9.23** |
| defending.anchor_dist_shape_m.midfielder | 9.31 | 9.67 | **9.49** |
| defending.bbox_area_m2 | 232.3 | 340.8 | **286.6** |
| defending.bbox_depth_m | 14.27 | 18.19 | **16.23** |
| defending.bbox_width_m | 16.26 | 17.67 | **16.97** |
| defending.length_m | 14.27 | 18.19 | **16.23** |
| defending.line_x_std_m | 3.84 | 5.63 | **4.73** |
| defending.line_x_variance_m2 | 21.82 | 45.80 | **33.81** |
| defending.nearest_mate_mean_m | 9.31 | 10.83 | **10.07** |
| defending.nearest_mate_p10_m | 4.70 | 3.97 | **4.33** |
| defending.pct_of_open_play | 51.94 | 48.06 | **50** |
| defending.pct_outfield_behind_ball | 63.40 | 67.83 | **65.62** |
| defending.stretch_m | 7.87 | 9.29 | **8.58** |
| defending.swarm2_pct | 0.24 | 3.15 | **1.69** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 16.26 | 17.67 | **16.97** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 41.96 | 26.31 | **34.13** |
| counterpress_pct | 29.33 | 57.80 | **43.57** |
| forward_recovery_speed_mps_0_5s | 5.61 | 6.24 | **5.92** |
| forward_sprint_share_0_5s | 43.61 | 54.56 | **49.09** |
| forward_sprint_share_0_5s_7mps | 32.89 | 43.98 | **38.44** |
| forwards_staying_high_mean | 0.83 | 0.74 | **0.78** |
| in_shape_at_turnover_pct | 34.51 | 49.76 | **42.14** |
| mid_recovery_speed_mps_0_5s | 5.86 | 6.13 | **6.00** |
| mid_sprint_share_0_5s | 48.53 | 53.60 | **51.07** |
| mid_sprint_share_0_5s_7mps | 36.58 | 43.61 | **40.10** |
| outfield_stamina_end_permille | 984.5 | 985.5 | **985** |
| pct_outfield_behind_ball_at_3s | 60.44 | 73.85 | **67.15** |
| pct_outfield_behind_ball_at_6s | 60.40 | 66.04 | **63.22** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 17.80 | 6.05 | **11.92** |
| time_to_shape_s | 1.04 | 1.17 | **1.11** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 29.32 | 19.18 | **24.25** |
| time_to_shape_static_s | 1.15 | 1.02 | **1.09** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.04 | 24.34 | **21.69** |
| cluster_pct | 5.18 | 3.51 | **4.35** |
| depth_m | 19.91 | 20.20 | **20.05** |
| forward_options_mean | 0.26 | 0.21 | **0.23** |
| nearest_option_dist_m | 12.47 | 12.95 | **12.71** |
| open_options_mean | 1.15 | 1.18 | **1.17** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 61.32 | 65.93 | **63.62** |
| passes_completed_tracked | 115 | 180.7 | **147.8** |
| release_pass_completed_pct | 57.94 | 56.64 | **57.29** |
| releases_per_10min | 9.66 | 36.96 | **23.31** |
| run_abandon_per_10min | 0 | 0.67 | **0.33** |
| runs_in_behind_per_10min | 5.00 | 8.33 | **6.66** |
| ticks_with_le1_option_pct | 61.55 | 58.91 | **60.23** |
| width_m | 15.53 | 16.74 | **16.13** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 12.57 | 12.77 | **12.67** |
| accel_gt10_pct | 47.06 | 47.79 | **47.42** |
| accel_mean_mps2 | 12.47 | 12.72 | **12.59** |
| class_time_pct.0 | 11.89 | 13.00 | **12.45** |
| class_time_pct.1 | 8.63 | 8.17 | **8.40** |
| class_time_pct.2 | 60.04 | 60.52 | **60.28** |
| class_time_pct.3 | 19.44 | 18.31 | **18.87** |
| dspeed_max_mps_per_tick | 6.50 | 6.58 | **6.54** |
| heading_change_p95_deg_per_tick_gt3mps | 4.59 | 4.68 | **4.64** |
| heading_change_pct.0_10 | 98.01 | 97.86 | **97.93** |
| heading_change_pct.10_45 | 1.98 | 2.12 | **2.05** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0 | **0.00** |
| heading_sign_flips_per_player_min | 11.64 | 14.64 | **13.14** |
| lateral_accel_mean_mps2 | 7.95 | 8.67 | **8.31** |
| reversals_per_player_min | 0.02 | 0 | **0.01** |
| side_flips_by_class.0_per_player_min | 85.51 | 112.8 | **99.17** |
| side_flips_by_class.0_share_pct | 35.86 | 42.98 | **39.42** |
| side_flips_by_class.1_per_player_min | 27.49 | 34.03 | **30.76** |
| side_flips_by_class.1_share_pct | 8.35 | 8.13 | **8.24** |
| side_flips_by_class.2_per_player_min | 20.68 | 21.82 | **21.25** |
| side_flips_by_class.2_share_pct | 43.74 | 38.63 | **41.18** |
| side_flips_by_class.3_per_player_min | 17.63 | 19.15 | **18.39** |
| side_flips_by_class.3_share_pct | 12.04 | 10.26 | **11.15** |
| side_flips_cause.desired_per_player_min | 11.72 | 15.42 | **13.57** |
| side_flips_cause.filter_per_player_min | 13.78 | 14.68 | **14.23** |
| side_flips_cause.limiter_per_player_min | 1.27 | 1.71 | **1.49** |
| side_flips_cause.sampler_per_player_min | 1.61 | 2.37 | **1.99** |
| side_flips_per_player_min | 28.38 | 34.18 | **31.28** |
| side_flips_schmitt_per_player_min | 43.01 | 43.21 | **43.11** |
| side_flips_speed_ge3_per_player_min | 35.79 | 45.17 | **40.48** |
| side_flips_speed_lt3_per_player_min | 13.46 | 12.86 | **13.16** |
| speed_oscillation_pct | 5.16 | 5.04 | **5.10** |
| turn_rate_mean_deg_per_s | 107.5 | 112.0 | **109.7** |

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
| correction_vel_corrected_p50_mps | 0.36 | 0.35 | **0.36** |
| correction_vel_corrected_p99_mps | 12.58 | 12.41 | **12.50** |
| correction_vel_corrected_pct | 0.11 | 0.10 | **0.11** |
| correction_vel_max_mps | 12.91 | 13.02 | **12.96** |
| correction_vel_p50_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p95_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_p99_mps | 0.00 | 0.00 | **0.00** |
| correction_vel_pct_gt_0_3 | 0.07 | 0.06 | **0.07** |
| opponent.depth_max_m | 0 | 0 | **0** |
| opponent.depth_mean_m | 0 | 0 | **0** |
| opponent.events_per_min | 0 | 0 | **0** |
| opponent.stuck_mean_ticks | 0 | 0 | **0** |
| opponent.stuck_pairs | 0 | 0 | **0** |
| opponent.ticks_gt1cm_per_min | 0 | 0 | **0** |
| opponent.ticks_per_min | 0 | 0 | **0** |
| teammate.depth_max_m | 0.07 | 0.07 | **0.07** |
| teammate.depth_mean_m | 0.04 | 0.07 | **0.06** |
| teammate.events_per_min | 0.07 | 0.03 | **0.05** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.03 | 0.03 | **0.03** |
| teammate.ticks_per_min | 0.07 | 0.03 | **0.05** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_episode_mean_ticks | 1 | 1 | **1** |
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 7.33 | 7.33 | **7.33** |
| depth.mean_cm | 14.76 | 14.76 | **14.76** |
| depth.onset_closing_speed_mean_mps | 3.48 | 3.48 | **3.48** |
| depth.onset_closing_speed_shallow_mean_mps | 3.48 | 3.48 | **3.48** |
| depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.67 | 0.67 | **0.67** |
| depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 30.91 | 31.54 | **31.22** |
| dual_chaser_pct_of_loose | 17.35 | 15.49 | **16.42** |
| dual_chaser_ticks_per_min | 348.0 | 310.7 | **329.3** |
| engagers3_pct_of_carrier_ticks | 0 | 0.01 | **0.01** |
| engagers3_ticks_per_min | 0 | 0.10 | **0.05** |
| mark_steal_per_defender_min | 0.14 | 0.13 | **0.13** |
| max_simultaneous_chasers | 4 | 4 | **4** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 6.33 | 4.67 | **5.50** |
| headers_clear | 1.67 | 0 | **0.83** |
| headers_pass | 3 | 2.33 | **2.67** |
| headers_shot | 1.67 | 2.33 | **2** |
| jumps_gk | 11.33 | 2.33 | **6.83** |
| jumps_outfield | 13.67 | 11.67 | **12.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 19.86 | 16.23 | 31-46 |
| width_m | 16.38 | 16.97 | 35-48 |
| stretch_m | 9.51 | 8.58 | 7-16 |
| nearest_mate_mean_m | 10.60 | 10.07 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 3.92 | 4.33 | none published (in-possession mean near 9-10 m, estimate) |

Note: 5v5 has no published team-shape envelope; the 11v11 ranges are printed for reference only and do not apply to a 4-outfielder team on a small pitch.

## 11v11 semi_pro vs amateur (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty semi_pro --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `c621fdf92c924145` | |
| 2 | `31de199680a6cfbc` | |
| 3 | `b1338edabf6b21ae` | |

Match meta (mean over seeds): goals_total = 2.33, open_play_minutes = 10, open_play_pct_of_ticks = 96.58, shots_total = 13.33, ticks_simulated = 37276

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 0.67 | **0.83** |
| goals | 2.33 | 0 | **1.17** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 79.95 | 81.67 | **80.81** |
| possession_pct | 52.91 | 47.09 | **50** |
| shots | 10.33 | 3 | **6.67** |
| shots_on_target | 4.33 | 1 | **2.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 10.33 | 3 | **6.67** |
| goals_per_shot | 0.26 | 0 | **0.13** |
| mean_distance_m | 10.36 | 15.50 | **12.93** |
| outside_box_pct | 4.76 | 33.33 | **19.05** |
| penalties | 0 | 0 | **0** |
| per_10min | 10.33 | 3 | **6.67** |
| sot_pct | 45.79 | 33.33 | **39.56** |
| xg | 2.91 | 0.32 | **1.61** |
| xg_per_10min | 2.91 | 0.32 | **1.61** |
| xg_per_shot | 0.28 | 0.11 | **0.20** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 141.3 | 129.3 | **135.3** |
| clearances_per_10min | 3.33 | 4.67 | **4** |
| completion.ground_pct | 87.18 | 84.71 | **85.95** |
| completion.lofted_pct | 36.64 | 32.03 | **34.33** |
| completion.through_pct | 85.21 | 85.63 | **85.42** |
| completion_pct | 75.21 | 76.10 | **75.66** |
| forward_share_pct | 63.29 | 72.74 | **68.02** |
| ground_share_pct | 43.66 | 58.77 | **51.22** |
| intercepted_pct | 19.58 | 21.07 | **20.33** |
| lofted_share_pct | 22.63 | 16.88 | **19.75** |
| mean_length_m | 15.85 | 15.89 | **15.87** |
| restart_passes_per_10min | 6.67 | 7.67 | **7.17** |
| switch_share_pct | 0 | 0 | **0** |
| through_share_pct | 33.71 | 24.35 | **29.03** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 22 | 24.67 | **23.33** |
| interceptions_per_10min | 27.33 | 27.67 | **27.50** |
| tackle_attempts_per_10min | 17 | 6.33 | **11.67** |
| tackle_success_pct | 48.79 | 95.24 | **72.02** |
| tackles_won_per_10min | 8.33 | 6 | **7.17** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.37 | 0.45 | **0.41** |
| closing_down_median_s | 0.03 | 0.11 | **0.07** |
| closing_down_unpressed_pct | 51.74 | 47.02 | **49.38** |
| pressure_share_pct | 33.27 | 35.27 | **34.27** |
| receptions_per_10min | 141.7 | 153 | **147.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 8.93 | 0 | **4.46** |
| goals_within_10s_per_10min | 1 | 0 | **0.50** |
| high_turnovers_won_per_10min | 12 | 6.33 | **9.17** |
| shot_pct_of_high_turnovers | 34.84 | 12.50 | **23.67** |
| shots_within_10s_per_10min | 4.67 | 0.67 | **2.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0.33 | **0.33** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 0.67 | **0.83** |
| fouls.challenge_per_10min | 1 | 0.33 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0 | 0.33 | **0.17** |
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
| carrier_episodes_per_10min | 10 | 11 | **10.50** |
| controlled_player_episodes_per_10min | 82.67 | 77.33 | **80** |
| episodes_per_10min | 114.7 | 114.7 | **114.7** |
| initiated_per_10min | 62 | 52.67 | **57.33** |
| off_ball_episodes_per_10min | 93.67 | 93.67 | **93.67** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 16.67 | 72.22 | **44.44** |
| catches | 0.33 | 2 | **1.17** |
| claims_non_save | 0.33 | 1 | **0.67** |
| dive.count | 1 | 4.33 | **2.67** |
| dive.down_max_ticks | 20.33 | 51 | **35.67** |
| dive.down_mean_ticks | 27 | 28.83 | **27.92** |
| dive.duration_max_ticks | 37.33 | 76.33 | **56.83** |
| dive.duration_mean_ticks | 50 | 46.25 | **48.12** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.33 | 0.67 | **0.50** |
| dive.in_goal_scored_pct | 0 | 0 | **0** |
| dive.live_ball_down.airborne_ticks_per_10min | 13 | 58.33 | **35.67** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 13.33 | 63 | **38.17** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 6.33 | 0.67 | **3.50** |
| dive.live_ball_down_ticks | 19.67 | 63.67 | **41.67** |
| dive.live_ball_down_ticks_per_10min | 19.67 | 63.67 | **41.67** |
| dive.per_10min | 1 | 4.33 | **2.67** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 82.25 | 92.88 | **87.57** |
| excursion_mean_s | 0.77 | 0.89 | **0.83** |
| excursions_gt1s_per_10min | 1.33 | 2.67 | **2** |
| gathers | 0.67 | 3 | **1.83** |
| goals_conceded | 0 | 2.33 | **1.17** |
| goals_conceded_gk_gt3m_off_line | 0 | 0.33 | **0.17** |
| goals_conceded_no_shot_found | 0 | 0.33 | **0.17** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.17 | 2.29 | **1.23** |
| hands.hold_mean_s | 0.50 | 1.72 | **1.11** |
| hands.holds | 0.33 | 3 | **1.67** |
| line_dist_at_conceded_shot_mean_m | 0 | 2.43 | **1.22** |
| line_dist_max_m | 7.55 | 7.86 | **7.71** |
| line_dist_mean_m | 4.57 | 4.35 | **4.46** |
| parries | 1 | 0.67 | **0.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.53 | 1.02 | **0.78** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 4.33 | 7 | **5.67** |
| rush_per_10min | 4.33 | 7 | **5.67** |
| saves | 1.33 | 2.67 | **2** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 21.00 | 20.46 | **20.73** |
| attacking.anchor_dist_m.forward | 22.07 | 23.67 | **22.87** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.24 | **2.24** |
| attacking.anchor_dist_m.midfielder | 17.53 | 18.46 | **18.00** |
| attacking.anchor_dist_shape_m.defender | 15.48 | 16.59 | **16.04** |
| attacking.anchor_dist_shape_m.forward | 15.95 | 17.48 | **16.72** |
| attacking.anchor_dist_shape_m.midfielder | 10.45 | 11.47 | **10.96** |
| attacking.bbox_area_m2 | 1920.8 | 1919.7 | **1920.3** |
| attacking.bbox_depth_m | 42.30 | 41.18 | **41.74** |
| attacking.bbox_width_m | 44.47 | 44.77 | **44.62** |
| attacking.length_m | 42.30 | 41.18 | **41.74** |
| attacking.nearest_mate_mean_m | 12.12 | 12.11 | **12.12** |
| attacking.nearest_mate_p10_m | 6.17 | 5.88 | **6.02** |
| attacking.pct_of_open_play | 49.78 | 50.22 | **50** |
| attacking.stretch_m | 19.58 | 19.30 | **19.44** |
| attacking.width_m | 44.47 | 44.77 | **44.62** |
| defending.anchor_dist_m.defender | 17.75 | 18.83 | **18.29** |
| defending.anchor_dist_m.forward | 25.59 | 27.89 | **26.74** |
| defending.anchor_dist_m.goalkeeper | 2.48 | 2.56 | **2.52** |
| defending.anchor_dist_m.midfielder | 16.91 | 19.44 | **18.17** |
| defending.anchor_dist_shape_m.defender | 15.62 | 17.24 | **16.43** |
| defending.anchor_dist_shape_m.forward | 17.12 | 19.17 | **18.15** |
| defending.anchor_dist_shape_m.midfielder | 9.27 | 11.20 | **10.24** |
| defending.bbox_area_m2 | 1517.6 | 1409.1 | **1463.4** |
| defending.bbox_depth_m | 38.25 | 35.58 | **36.92** |
| defending.bbox_width_m | 37.93 | 37.63 | **37.78** |
| defending.length_m | 38.25 | 35.58 | **36.92** |
| defending.line_x_std_m | 5.57 | 5.21 | **5.39** |
| defending.line_x_variance_m2 | 59.27 | 48.89 | **54.08** |
| defending.nearest_mate_mean_m | 11.01 | 10.28 | **10.64** |
| defending.nearest_mate_p10_m | 6.20 | 5.13 | **5.66** |
| defending.pct_of_open_play | 50.22 | 49.78 | **50** |
| defending.pct_outfield_behind_ball | 75.28 | 63.91 | **69.59** |
| defending.stretch_m | 17.05 | 16.21 | **16.63** |
| defending.swarm2_pct | 0.03 | 0.11 | **0.07** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.93 | 37.63 | **37.78** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 21 | 26 | **23.50** |
| counterpress_pct | 59.12 | 47.59 | **53.36** |
| forward_recovery_speed_mps_0_5s | 6.79 | 6.87 | **6.83** |
| forward_sprint_share_0_5s | 63.56 | 64.98 | **64.27** |
| forward_sprint_share_0_5s_7mps | 54.90 | 55.94 | **55.42** |
| forwards_staying_high_mean | 1.38 | 1.77 | **1.57** |
| in_shape_at_turnover_pct | 68.36 | 32.94 | **50.65** |
| mid_recovery_speed_mps_0_5s | 6.08 | 6.06 | **6.07** |
| mid_sprint_share_0_5s | 54.65 | 53.50 | **54.07** |
| mid_sprint_share_0_5s_7mps | 43.77 | 41.59 | **42.68** |
| outfield_stamina_end_permille | 920.6 | 920.3 | **920.5** |
| pct_outfield_behind_ball_at_3s | 77.03 | 64.33 | **70.68** |
| pct_outfield_behind_ball_at_6s | 76.67 | 66.78 | **71.72** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 14.24 | 8.90 | **11.57** |
| time_to_shape_s | 0.65 | 1.91 | **1.28** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 15.72 | 33.67 | **24.69** |
| time_to_shape_static_s | 0.68 | 1.54 | **1.11** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 20.30 | 17.24 | **18.77** |
| cluster_pct | 4.50 | 2.91 | **3.71** |
| depth_m | 41.93 | 40.63 | **41.28** |
| forward_options_mean | 0.46 | 0.69 | **0.58** |
| nearest_option_dist_m | 13.56 | 12.77 | **13.16** |
| open_options_mean | 2.87 | 3.15 | **3.01** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 61.46 | 63.56 | **62.51** |
| passes_completed_tracked | 106.7 | 96.33 | **101.5** |
| release_pass_completed_pct | 40 | 75 | **57.50** |
| releases_per_10min | 3.67 | 1.33 | **2.50** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1.67 | 2 | **1.83** |
| ticks_with_le1_option_pct | 33.18 | 31.32 | **32.25** |
| width_m | 44.52 | 45.29 | **44.91** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.69 | 9.81 | **9.75** |
| accel_gt10_pct | 33.48 | 34.09 | **33.79** |
| accel_mean_mps2 | 9.67 | 9.79 | **9.73** |
| class_time_pct.0 | 5.80 | 5.95 | **5.88** |
| class_time_pct.1 | 2.99 | 3.15 | **3.07** |
| class_time_pct.2 | 68.86 | 71.23 | **70.04** |
| class_time_pct.3 | 22.35 | 19.67 | **21.01** |
| dspeed_max_mps_per_tick | 6.43 | 6.47 | **6.45** |
| heading_change_p95_deg_per_tick_gt3mps | 3.76 | 3.65 | **3.70** |
| heading_change_pct.0_10 | 98.65 | 98.69 | **98.67** |
| heading_change_pct.10_45 | 1.34 | 1.31 | **1.32** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0 | **0.00** |
| heading_sign_flips_per_player_min | 5.45 | 5.20 | **5.33** |
| lateral_accel_mean_mps2 | 5.84 | 5.76 | **5.80** |
| reversals_per_player_min | 0.01 | 0 | **0.00** |
| side_flips_by_class.0_per_player_min | 96.45 | 82.20 | **89.33** |
| side_flips_by_class.0_share_pct | 40.62 | 35.40 | **38.01** |
| side_flips_by_class.1_per_player_min | 22.84 | 30.92 | **26.88** |
| side_flips_by_class.1_share_pct | 4.93 | 7.02 | **5.98** |
| side_flips_by_class.2_per_player_min | 8.60 | 9.47 | **9.04** |
| side_flips_by_class.2_share_pct | 43.03 | 48.60 | **45.82** |
| side_flips_by_class.3_per_player_min | 7.02 | 6.36 | **6.69** |
| side_flips_by_class.3_share_pct | 11.42 | 8.98 | **10.20** |
| side_flips_cause.desired_per_player_min | 5.47 | 5.30 | **5.38** |
| side_flips_cause.filter_per_player_min | 7.00 | 7.28 | **7.14** |
| side_flips_cause.limiter_per_player_min | 0.64 | 0.65 | **0.64** |
| side_flips_cause.sampler_per_player_min | 0.66 | 0.63 | **0.65** |
| side_flips_per_player_min | 13.78 | 13.85 | **13.81** |
| side_flips_schmitt_per_player_min | 31.12 | 31.50 | **31.31** |
| side_flips_speed_ge3_per_player_min | 16.52 | 15.99 | **16.25** |
| side_flips_speed_lt3_per_player_min | 6.93 | 7.90 | **7.42** |
| speed_oscillation_pct | 3.36 | 3.62 | **3.49** |
| turn_rate_mean_deg_per_s | 79.30 | 77.54 | **78.42** |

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
| correction_vel_corrected_p99_mps | 12.50 | 12.80 | **12.65** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 13.28 | 14.03 | **13.66** |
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
| cruise_over72_pct | 35.45 | 36.91 | **36.18** |
| dual_chaser_pct_of_loose | 13.90 | 19.01 | **16.46** |
| dual_chaser_ticks_per_min | 309.1 | 421.0 | **365.1** |
| engagers3_pct_of_carrier_ticks | 0.05 | 0 | **0.02** |
| engagers3_ticks_per_min | 0.30 | 0 | **0.15** |
| mark_steal_per_defender_min | 0.09 | 0.26 | **0.18** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 20.67 | 14 | **17.33** |
| headers_clear | 0.33 | 1 | **0.67** |
| headers_pass | 17 | 11.67 | **14.33** |
| headers_shot | 3.33 | 1.33 | **2.33** |
| jumps_gk | 1 | 6.67 | **3.83** |
| jumps_outfield | 37.33 | 37.67 | **37.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 41.74 | 36.92 | 31-46 |
| width_m | 44.62 | 37.78 | 35-48 |
| stretch_m | 19.44 (outside) | 16.63 (outside) | 7-16 |
| nearest_mate_mean_m | 12.12 | 10.64 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.02 | 5.66 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 amateur vs semi_pro (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `b2e25681d2ff0667` | |
| 2 | `5fdf8dd95d7c2a6b` | |
| 3 | `dc354856d656e462` | |

Match meta (mean over seeds): goals_total = 3, open_play_minutes = 10.01, open_play_pct_of_ticks = 96.39, shots_total = 13.33, ticks_simulated = 37396.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 0.67 | 0.67 | **0.67** |
| goals | 2 | 1 | **1.50** |
| offsides | 0 | 0.33 | **0.17** |
| passes_completed_pct | 81.74 | 81.50 | **81.62** |
| possession_pct | 54.96 | 45.04 | **50** |
| shots | 7 | 6.33 | **6.67** |
| shots_on_target | 3 | 3.33 | **3.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 7 | 6.33 | **6.67** |
| goals_per_shot | 0.31 | 0.16 | **0.23** |
| mean_distance_m | 12.53 | 13.60 | **13.07** |
| outside_box_pct | 2.22 | 5.56 | **3.89** |
| penalties | 0 | 0 | **0** |
| per_10min | 6.99 | 6.33 | **6.66** |
| sot_pct | 37.78 | 56.48 | **47.13** |
| xg | 1.22 | 1.05 | **1.14** |
| xg_per_10min | 1.22 | 1.05 | **1.14** |
| xg_per_shot | 0.19 | 0.17 | **0.18** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 139.2 | 136.6 | **137.9** |
| clearances_per_10min | 3.33 | 4.33 | **3.83** |
| completion.ground_pct | 81.83 | 91.45 | **86.64** |
| completion.lofted_pct | 39.22 | 35.11 | **37.16** |
| completion.switch_pct | 0 | 0 | **0** |
| completion.through_pct | 90.61 | 85.88 | **88.24** |
| completion_pct | 78.09 | 77.16 | **77.63** |
| forward_share_pct | 69.11 | 63.13 | **66.12** |
| ground_share_pct | 64.12 | 40.89 | **52.50** |
| intercepted_pct | 19.28 | 18.96 | **19.12** |
| lofted_share_pct | 12.92 | 21.71 | **17.32** |
| mean_length_m | 15.16 | 16.00 | **15.58** |
| restart_passes_per_10min | 5.33 | 6.66 | **5.99** |
| switch_share_pct | 0.23 | 0.46 | **0.34** |
| through_share_pct | 22.96 | 37.41 | **30.18** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 22.32 | 21.31 | **21.82** |
| interceptions_per_10min | 25.64 | 26.98 | **26.31** |
| tackle_attempts_per_10min | 6.66 | 14.32 | **10.49** |
| tackle_success_pct | 87.96 | 51.16 | **69.56** |
| tackles_won_per_10min | 5.66 | 6.99 | **6.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.44 | 0.37 | **0.40** |
| closing_down_median_s | 0.07 | 0.14 | **0.11** |
| closing_down_unpressed_pct | 50.01 | 53.71 | **51.86** |
| pressure_share_pct | 31.03 | 32.11 | **31.57** |
| receptions_per_10min | 146.9 | 152.5 | **149.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 4.76 | 4.17 | **4.46** |
| goals_within_10s_per_10min | 0.33 | 0.33 | **0.33** |
| high_turnovers_won_per_10min | 6.33 | 10.66 | **8.49** |
| shot_pct_of_high_turnovers | 39.29 | 16.67 | **27.98** |
| shots_within_10s_per_10min | 2.66 | 1.67 | **2.16** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 0 | **0.17** |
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
| carrier_episodes_per_10min | 10.66 | 9.99 | **10.32** |
| controlled_player_episodes_per_10min | 73.60 | 74.60 | **74.10** |
| episodes_per_10min | 100.6 | 100.6 | **100.6** |
| initiated_per_10min | 45.63 | 54.95 | **50.29** |
| off_ball_episodes_per_10min | 79.93 | 79.93 | **79.93** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 68.89 | 0 | **34.44** |
| catches | 2 | 0 | **1** |
| claims_non_save | 0.67 | 0 | **0.33** |
| dive.count | 2.67 | 2.33 | **2.50** |
| dive.down_max_ticks | 42.33 | 34.33 | **38.33** |
| dive.down_mean_ticks | 34.67 | 28.20 | **31.43** |
| dive.duration_max_ticks | 61.67 | 45 | **53.33** |
| dive.duration_mean_ticks | 51.42 | 37.33 | **44.38** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 8.33 | 40 | **24.17** |
| dive.live_ball_down.airborne_ticks_per_10min | 38.97 | 32.29 | **35.63** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 40.96 | 34.62 | **37.79** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 0 | 1.66 | **0.83** |
| dive.live_ball_down_ticks | 41 | 36.33 | **38.67** |
| dive.live_ball_down_ticks_per_10min | 40.96 | 36.28 | **38.62** |
| dive.per_10min | 2.66 | 2.33 | **2.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 104.1 | 75.87 | **89.97** |
| excursion_mean_s | 0.79 | 0.85 | **0.82** |
| excursions_gt1s_per_10min | 1.67 | 2.66 | **2.16** |
| gathers | 2.67 | 0 | **1.33** |
| goals_conceded | 1 | 2 | **1.50** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 1.33 | **0.83** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.03 | 0 | **1.02** |
| hands.hold_mean_s | 1.54 | NaN | **1.54** |
| hands.holds | 2.33 | 0 | **1.17** |
| line_dist_at_conceded_shot_mean_m | 1.30 | 2.92 | **2.11** |
| line_dist_max_m | 7.77 | 7.50 | **7.63** |
| line_dist_mean_m | 4.45 | 4.61 | **4.53** |
| parries | 1.33 | 1 | **1.17** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.65 | 1.16 | **0.91** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 5 | 7.67 | **6.33** |
| rush_per_10min | 5.00 | 7.66 | **6.33** |
| saves | 3.33 | 1 | **2.17** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.56 | 21.55 | **19.55** |
| attacking.anchor_dist_m.forward | 24.85 | 23.29 | **24.07** |
| attacking.anchor_dist_m.goalkeeper | 2.21 | 2.23 | **2.22** |
| attacking.anchor_dist_m.midfielder | 18.00 | 17.85 | **17.92** |
| attacking.anchor_dist_shape_m.defender | 13.50 | 16.42 | **14.96** |
| attacking.anchor_dist_shape_m.forward | 18.46 | 17.24 | **17.85** |
| attacking.anchor_dist_shape_m.midfielder | 11.14 | 10.83 | **10.98** |
| attacking.bbox_area_m2 | 1866.3 | 1858.0 | **1862.1** |
| attacking.bbox_depth_m | 41.65 | 40.03 | **40.84** |
| attacking.bbox_width_m | 43.56 | 44.94 | **44.25** |
| attacking.length_m | 41.65 | 40.03 | **40.84** |
| attacking.nearest_mate_mean_m | 11.92 | 11.92 | **11.92** |
| attacking.nearest_mate_p10_m | 6.00 | 5.69 | **5.84** |
| attacking.pct_of_open_play | 53.50 | 46.50 | **50** |
| attacking.stretch_m | 19.13 | 18.98 | **19.05** |
| attacking.width_m | 43.56 | 44.94 | **44.25** |
| defending.anchor_dist_m.defender | 16.09 | 19.89 | **17.99** |
| defending.anchor_dist_m.forward | 28.61 | 24.57 | **26.59** |
| defending.anchor_dist_m.goalkeeper | 2.46 | 2.50 | **2.48** |
| defending.anchor_dist_m.midfielder | 18.50 | 18.24 | **18.37** |
| defending.anchor_dist_shape_m.defender | 14.67 | 16.75 | **15.71** |
| defending.anchor_dist_shape_m.forward | 19.53 | 17.41 | **18.47** |
| defending.anchor_dist_shape_m.midfielder | 10.00 | 10.46 | **10.23** |
| defending.bbox_area_m2 | 1424.5 | 1490.4 | **1457.4** |
| defending.bbox_depth_m | 36.21 | 36.67 | **36.44** |
| defending.bbox_width_m | 37.54 | 38.54 | **38.04** |
| defending.length_m | 36.21 | 36.67 | **36.44** |
| defending.line_x_std_m | 5.43 | 5.25 | **5.34** |
| defending.line_x_variance_m2 | 56.74 | 51.18 | **53.96** |
| defending.nearest_mate_mean_m | 10.56 | 10.81 | **10.68** |
| defending.nearest_mate_p10_m | 5.97 | 5.83 | **5.90** |
| defending.pct_of_open_play | 46.50 | 53.50 | **50** |
| defending.pct_outfield_behind_ball | 70.54 | 70.35 | **70.44** |
| defending.stretch_m | 16.53 | 16.69 | **16.61** |
| defending.swarm2_pct | 0.11 | 0.15 | **0.13** |
| defending.swarm3_pct | 0 | 0.00 | **0.00** |
| defending.width_m | 37.54 | 38.54 | **38.04** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 24.98 | 18.32 | **21.65** |
| counterpress_pct | 48.18 | 35.44 | **41.81** |
| forward_recovery_speed_mps_0_5s | 6.84 | 6.85 | **6.84** |
| forward_sprint_share_0_5s | 64.63 | 64.51 | **64.57** |
| forward_sprint_share_0_5s_7mps | 54.97 | 55.58 | **55.27** |
| forwards_staying_high_mean | 1.36 | 1.16 | **1.26** |
| in_shape_at_turnover_pct | 52.39 | 55.07 | **53.73** |
| mid_recovery_speed_mps_0_5s | 6.16 | 5.96 | **6.06** |
| mid_sprint_share_0_5s | 55.39 | 52.14 | **53.76** |
| mid_sprint_share_0_5s_7mps | 43.74 | 41.31 | **42.53** |
| outfield_stamina_end_permille | 918.1 | 913.7 | **915.9** |
| pct_outfield_behind_ball_at_3s | 75.37 | 72.50 | **73.94** |
| pct_outfield_behind_ball_at_6s | 78.97 | 77.98 | **78.47** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 10.25 | 13.78 | **12.02** |
| time_to_shape_s | 1.06 | 1.45 | **1.25** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 15.76 | 22.93 | **19.34** |
| time_to_shape_static_s | 1.07 | 0.96 | **1.02** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 21.20 | 17.86 | **19.53** |
| cluster_pct | 5.43 | 6.06 | **5.75** |
| depth_m | 42.23 | 39.20 | **40.72** |
| forward_options_mean | 0.60 | 0.56 | **0.58** |
| nearest_option_dist_m | 13.20 | 13.19 | **13.19** |
| open_options_mean | 2.89 | 3.29 | **3.09** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 70.14 | 59.43 | **64.78** |
| passes_completed_tracked | 107 | 104.7 | **105.8** |
| release_pass_completed_pct | 66.67 | 46.67 | **56.67** |
| releases_per_10min | 3.00 | 2.66 | **2.83** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 0.33 | 1.00 | **0.67** |
| ticks_with_le1_option_pct | 31.42 | 29.34 | **30.38** |
| width_m | 43.85 | 45.04 | **44.44** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.73 | 9.74 | **9.74** |
| accel_gt10_pct | 33.85 | 33.86 | **33.85** |
| accel_mean_mps2 | 9.72 | 9.73 | **9.72** |
| class_time_pct.0 | 6.10 | 5.44 | **5.77** |
| class_time_pct.1 | 2.96 | 3.45 | **3.20** |
| class_time_pct.2 | 68.60 | 70.24 | **69.42** |
| class_time_pct.3 | 22.34 | 20.87 | **21.61** |
| dspeed_max_mps_per_tick | 6.74 | 6.74 | **6.74** |
| heading_change_p95_deg_per_tick_gt3mps | 3.80 | 3.74 | **3.77** |
| heading_change_pct.0_10 | 98.62 | 98.66 | **98.64** |
| heading_change_pct.10_45 | 1.37 | 1.34 | **1.35** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 5.26 | 5.56 | **5.41** |
| lateral_accel_mean_mps2 | 5.87 | 5.82 | **5.84** |
| reversals_per_player_min | 0.00 | 0.01 | **0.00** |
| side_flips_by_class.0_per_player_min | 81.01 | 98.51 | **89.76** |
| side_flips_by_class.0_share_pct | 36.58 | 38.10 | **37.34** |
| side_flips_by_class.1_per_player_min | 23.45 | 25.34 | **24.40** |
| side_flips_by_class.1_share_pct | 5.13 | 6.23 | **5.68** |
| side_flips_by_class.2_per_player_min | 9.13 | 8.88 | **9.01** |
| side_flips_by_class.2_share_pct | 46.34 | 44.35 | **45.34** |
| side_flips_by_class.3_per_player_min | 7.23 | 7.62 | **7.42** |
| side_flips_by_class.3_share_pct | 11.95 | 11.32 | **11.64** |
| side_flips_cause.desired_per_player_min | 5.21 | 5.31 | **5.26** |
| side_flips_cause.filter_per_player_min | 7.18 | 7.37 | **7.28** |
| side_flips_cause.limiter_per_player_min | 0.48 | 0.66 | **0.57** |
| side_flips_cause.sampler_per_player_min | 0.64 | 0.72 | **0.68** |
| side_flips_per_player_min | 13.51 | 14.06 | **13.79** |
| side_flips_schmitt_per_player_min | 32.41 | 32.03 | **32.22** |
| side_flips_speed_ge3_per_player_min | 15.83 | 16.33 | **16.08** |
| side_flips_speed_lt3_per_player_min | 7.42 | 8.16 | **7.79** |
| speed_oscillation_pct | 3.50 | 3.54 | **3.52** |
| turn_rate_mean_deg_per_s | 80.37 | 79.42 | **79.90** |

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
| correction_vel_corrected_p99_mps | 10.89 | 11.90 | **11.39** |
| correction_vel_corrected_pct | 0.04 | 0.04 | **0.04** |
| correction_vel_max_mps | 11.57 | 12.73 | **12.15** |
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
| cruise_over72_pct | 34.88 | 36.76 | **35.82** |
| dual_chaser_pct_of_loose | 16.44 | 15.68 | **16.06** |
| dual_chaser_ticks_per_min | 356.3 | 340.0 | **348.2** |
| engagers3_pct_of_carrier_ticks | 0.02 | 0.11 | **0.06** |
| engagers3_ticks_per_min | 0.13 | 0.87 | **0.50** |
| mark_steal_per_defender_min | 0.19 | 0.06 | **0.12** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 12.33 | 19.33 | **15.83** |
| headers_clear | 0.67 | 0 | **0.33** |
| headers_pass | 11 | 16.33 | **13.67** |
| headers_shot | 0.67 | 3 | **1.83** |
| jumps_gk | 2.33 | 2.33 | **2.33** |
| jumps_outfield | 26.67 | 34.67 | **30.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.84 | 36.44 | 31-46 |
| width_m | 44.25 | 38.04 | 35-48 |
| stretch_m | 19.05 (outside) | 16.61 (outside) | 7-16 |
| nearest_mate_mean_m | 11.92 | 10.68 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.84 | 5.90 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 professional vs semi_pro (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty semi_pro`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `f9c926588560409e` | |
| 2 | `99a142c9aaab0097` | |
| 3 | `34ce659fd39794cf` | |

Match meta (mean over seeds): goals_total = 2.67, open_play_minutes = 10.00, open_play_pct_of_ticks = 96.59, shots_total = 11, ticks_simulated = 37282

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 1.33 | **1.17** |
| goals | 1.67 | 1 | **1.33** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 80.49 | 83.11 | **81.80** |
| possession_pct | 47.90 | 52.10 | **50** |
| shots | 4.67 | 6.33 | **5.50** |
| shots_on_target | 2.33 | 0.67 | **1.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 4.67 | 6.33 | **5.50** |
| goals_per_shot | 0.32 | 0.16 | **0.24** |
| mean_distance_m | 9.10 | 14.38 | **11.74** |
| outside_box_pct | 0 | 15.87 | **7.94** |
| penalties | 0 | 0 | **0** |
| per_10min | 4.67 | 6.33 | **5.50** |
| sot_pct | 43.33 | 10.32 | **26.83** |
| xg | 1.57 | 1.23 | **1.40** |
| xg_per_10min | 1.57 | 1.23 | **1.40** |
| xg_per_shot | 0.33 | 0.19 | **0.26** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 151.3 | 154.3 | **152.8** |
| clearances_per_10min | 7.33 | 4.00 | **5.67** |
| completion.ground_pct | 94.36 | 91.87 | **93.12** |
| completion.lofted_pct | 33.89 | 34.15 | **34.02** |
| completion.switch_pct | 0 | NaN | **0** |
| completion.through_pct | 88.80 | 89.59 | **89.20** |
| completion_pct | 76.41 | 77.65 | **77.03** |
| forward_share_pct | 62.62 | 67.26 | **64.94** |
| ground_share_pct | 36.47 | 38.66 | **37.57** |
| intercepted_pct | 20.81 | 19.13 | **19.97** |
| lofted_share_pct | 26.20 | 23.25 | **24.72** |
| mean_length_m | 16.33 | 15.83 | **16.08** |
| restart_passes_per_10min | 6.33 | 5.33 | **5.83** |
| switch_share_pct | 0.21 | 0 | **0.10** |
| through_share_pct | 37.32 | 38.10 | **37.71** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 20.33 | 23.33 | **21.83** |
| interceptions_per_10min | 29.66 | 31.33 | **30.50** |
| tackle_attempts_per_10min | 18.33 | 16.33 | **17.33** |
| tackle_success_pct | 60.10 | 62.52 | **61.31** |
| tackles_won_per_10min | 11.00 | 10.33 | **10.67** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.33 | 0.40 | **0.37** |
| closing_down_median_s | 0.07 | 0 | **0.04** |
| closing_down_unpressed_pct | 50.74 | 53.35 | **52.05** |
| pressure_share_pct | 30.73 | 27.29 | **29.01** |
| receptions_per_10min | 169.7 | 168.0 | **168.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 8.33 | 2.22 | **5.28** |
| goals_within_10s_per_10min | 0.67 | 0.33 | **0.50** |
| high_turnovers_won_per_10min | 9.33 | 10.00 | **9.67** |
| shot_pct_of_high_turnovers | 13.46 | 25.56 | **19.51** |
| shots_within_10s_per_10min | 1.33 | 2.67 | **2.00** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1.33 | 0.33 | **0.83** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 1.33 | **1.17** |
| fouls.challenge_per_10min | 0.67 | 0 | **0.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 1.33 | **0.83** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.00 | 1.33 | **1.17** |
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
| carrier_episodes_per_10min | 12.67 | 14.00 | **13.33** |
| controlled_player_episodes_per_10min | 96.66 | 99.33 | **97.99** |
| episodes_per_10min | 133.7 | 133.7 | **133.7** |
| initiated_per_10min | 67.00 | 66.66 | **66.83** |
| off_ball_episodes_per_10min | 107.0 | 107.0 | **107.0** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 100 | 0 | **50** |
| catches | 0.67 | 0 | **0.33** |
| claims_non_save | 0.67 | 0.67 | **0.67** |
| dive.count | 0.67 | 2.33 | **1.50** |
| dive.down_max_ticks | 1 | 40.67 | **20.83** |
| dive.down_mean_ticks | 1.50 | 30.17 | **15.83** |
| dive.duration_max_ticks | 13.67 | 57.67 | **35.67** |
| dive.duration_mean_ticks | 20.50 | 40.75 | **30.62** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 0 | 25 | **12.50** |
| dive.live_ball_down.airborne_ticks_per_10min | 4.33 | 15.00 | **9.67** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 8.67 | 15.00 | **11.83** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 4.33 | 0 | **2.17** |
| dive.live_ball_down_ticks | 13 | 15 | **14** |
| dive.live_ball_down_ticks_per_10min | 13.00 | 15.00 | **14.00** |
| dive.per_10min | 0.67 | 2.33 | **1.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 30.50 | 84.50 | **57.50** |
| excursion_mean_s | 0.94 | 1.04 | **0.99** |
| excursions_gt1s_per_10min | 2.33 | 3.33 | **2.83** |
| gathers | 1.33 | 0.67 | **1** |
| goals_conceded | 1 | 1.67 | **1.33** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 0.67 | **0.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.34 | 0.48 | **0.41** |
| hands.hold_mean_s | 0.44 | 1.43 | **0.94** |
| hands.holds | 1 | 0.33 | **0.67** |
| line_dist_at_conceded_shot_mean_m | 3.14 | 2.60 | **2.87** |
| line_dist_max_m | 7.89 | 8.22 | **8.06** |
| line_dist_mean_m | 4.52 | 4.60 | **4.56** |
| parries | 0 | 0.33 | **0.17** |
| parry_central_rest_pct | NaN | 0 | **0** |
| pct_outside_6yd | 1.25 | 1.18 | **1.22** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 8 | 6.67 | **7.33** |
| rush_per_10min | 8.00 | 6.67 | **7.33** |
| saves | 0.67 | 0.33 | **0.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.57 | 21.62 | **20.09** |
| attacking.anchor_dist_m.forward | 22.50 | 22.70 | **22.60** |
| attacking.anchor_dist_m.goalkeeper | 2.22 | 2.26 | **2.24** |
| attacking.anchor_dist_m.midfielder | 16.59 | 18.04 | **17.32** |
| attacking.anchor_dist_shape_m.defender | 14.82 | 16.21 | **15.51** |
| attacking.anchor_dist_shape_m.forward | 16.23 | 17.00 | **16.62** |
| attacking.anchor_dist_shape_m.midfielder | 9.86 | 10.85 | **10.35** |
| attacking.bbox_area_m2 | 1855.2 | 1828.1 | **1841.7** |
| attacking.bbox_depth_m | 41.36 | 39.79 | **40.58** |
| attacking.bbox_width_m | 43.78 | 44.52 | **44.15** |
| attacking.length_m | 41.36 | 39.79 | **40.58** |
| attacking.nearest_mate_mean_m | 12.17 | 11.89 | **12.03** |
| attacking.nearest_mate_p10_m | 6.27 | 6.01 | **6.14** |
| attacking.pct_of_open_play | 48.75 | 51.25 | **50** |
| attacking.stretch_m | 18.89 | 18.83 | **18.86** |
| attacking.width_m | 43.78 | 44.52 | **44.15** |
| defending.anchor_dist_m.defender | 16.87 | 19.23 | **18.05** |
| defending.anchor_dist_m.forward | 27.21 | 24.88 | **26.05** |
| defending.anchor_dist_m.goalkeeper | 2.48 | 2.47 | **2.48** |
| defending.anchor_dist_m.midfielder | 17.52 | 17.88 | **17.70** |
| defending.anchor_dist_shape_m.defender | 15.52 | 16.53 | **16.03** |
| defending.anchor_dist_shape_m.forward | 18.03 | 17.62 | **17.82** |
| defending.anchor_dist_shape_m.midfielder | 9.34 | 10.09 | **9.71** |
| defending.bbox_area_m2 | 1446.7 | 1398.6 | **1422.6** |
| defending.bbox_depth_m | 36.59 | 35.39 | **35.99** |
| defending.bbox_width_m | 37.91 | 37.64 | **37.77** |
| defending.length_m | 36.59 | 35.39 | **35.99** |
| defending.line_x_std_m | 5.20 | 4.82 | **5.01** |
| defending.line_x_variance_m2 | 48.75 | 42.82 | **45.79** |
| defending.nearest_mate_mean_m | 10.89 | 10.49 | **10.69** |
| defending.nearest_mate_p10_m | 6.04 | 5.76 | **5.90** |
| defending.pct_of_open_play | 51.25 | 48.75 | **50** |
| defending.pct_outfield_behind_ball | 68.62 | 71.95 | **70.28** |
| defending.stretch_m | 16.57 | 16.26 | **16.42** |
| defending.swarm2_pct | 0.16 | 0.14 | **0.15** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.91 | 37.64 | **37.77** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 23.33 | 28.66 | **26.00** |
| counterpress_pct | 58.03 | 62.91 | **60.47** |
| forward_recovery_speed_mps_0_5s | 6.80 | 6.95 | **6.88** |
| forward_sprint_share_0_5s | 64.11 | 65.54 | **64.82** |
| forward_sprint_share_0_5s_7mps | 56.33 | 57.49 | **56.91** |
| forwards_staying_high_mean | 1.44 | 1.66 | **1.55** |
| in_shape_at_turnover_pct | 50.18 | 66.27 | **58.23** |
| mid_recovery_speed_mps_0_5s | 5.96 | 6.18 | **6.07** |
| mid_sprint_share_0_5s | 51.54 | 55.22 | **53.38** |
| mid_sprint_share_0_5s_7mps | 40.37 | 44.16 | **42.26** |
| outfield_stamina_end_permille | 899.4 | 894.6 | **897.0** |
| pct_outfield_behind_ball_at_3s | 70.05 | 75.13 | **72.59** |
| pct_outfield_behind_ball_at_6s | 76.81 | 72.28 | **74.54** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 12.68 | 7.18 | **9.93** |
| time_to_shape_s | 1.09 | 0.76 | **0.92** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 21.30 | 14.02 | **17.66** |
| time_to_shape_static_s | 0.93 | 0.65 | **0.79** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.14 | 19.75 | **18.95** |
| cluster_pct | 3.65 | 3.43 | **3.54** |
| depth_m | 40.91 | 39.56 | **40.24** |
| forward_options_mean | 0.55 | 0.53 | **0.54** |
| nearest_option_dist_m | 13.46 | 13.62 | **13.54** |
| open_options_mean | 3.24 | 3.15 | **3.20** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 64.10 | 64.57 | **64.34** |
| passes_completed_tracked | 118 | 119.7 | **118.8** |
| release_pass_completed_pct | 6.67 | 30 | **18.33** |
| releases_per_10min | 4.67 | 3.33 | **4.00** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.33 | 1.33 | **0.83** |
| ticks_with_le1_option_pct | 25.26 | 28.28 | **26.77** |
| width_m | 43.61 | 44.25 | **43.93** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.08 | 9.90 | **9.99** |
| accel_gt10_pct | 35.42 | 34.52 | **34.97** |
| accel_mean_mps2 | 10.06 | 9.87 | **9.96** |
| class_time_pct.0 | 6.09 | 6.17 | **6.13** |
| class_time_pct.1 | 2.86 | 2.94 | **2.90** |
| class_time_pct.2 | 70.86 | 71.05 | **70.95** |
| class_time_pct.3 | 20.19 | 19.85 | **20.02** |
| dspeed_max_mps_per_tick | 6.82 | 6.71 | **6.76** |
| heading_change_p95_deg_per_tick_gt3mps | 3.80 | 3.78 | **3.79** |
| heading_change_pct.0_10 | 98.62 | 98.66 | **98.64** |
| heading_change_pct.10_45 | 1.38 | 1.33 | **1.35** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.09 | 6.02 | **6.05** |
| lateral_accel_mean_mps2 | 6.03 | 6.09 | **6.06** |
| reversals_per_player_min | 0.02 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 96.41 | 94.78 | **95.59** |
| side_flips_by_class.0_share_pct | 38.67 | 38.79 | **38.73** |
| side_flips_by_class.1_per_player_min | 27.74 | 30.20 | **28.97** |
| side_flips_by_class.1_share_pct | 5.22 | 5.88 | **5.55** |
| side_flips_by_class.2_per_player_min | 9.81 | 9.45 | **9.63** |
| side_flips_by_class.2_share_pct | 45.53 | 44.53 | **45.03** |
| side_flips_by_class.3_per_player_min | 7.95 | 8.23 | **8.09** |
| side_flips_by_class.3_share_pct | 10.59 | 10.80 | **10.69** |
| side_flips_cause.desired_per_player_min | 6.21 | 5.97 | **6.09** |
| side_flips_cause.filter_per_player_min | 7.59 | 7.60 | **7.59** |
| side_flips_cause.limiter_per_player_min | 0.74 | 0.86 | **0.80** |
| side_flips_cause.sampler_per_player_min | 0.67 | 0.64 | **0.66** |
| side_flips_per_player_min | 15.21 | 15.08 | **15.14** |
| side_flips_schmitt_per_player_min | 33.76 | 33.86 | **33.81** |
| side_flips_speed_ge3_per_player_min | 17.09 | 17.00 | **17.04** |
| side_flips_speed_lt3_per_player_min | 9.61 | 9.23 | **9.42** |
| speed_oscillation_pct | 3.53 | 3.52 | **3.53** |
| turn_rate_mean_deg_per_s | 80.94 | 80.34 | **80.64** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.08 | 0.08 | **0.08** |
| any.depth_mean_m | 0.03 | 0.03 | **0.03** |
| any.events_per_min | 0.10 | 0.10 | **0.10** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.20 | 0.20 | **0.20** |
| any.ticks_per_min | 0.20 | 0.20 | **0.20** |
| correction_vel_corrected_p50_mps | 0.34 | 0.34 | **0.34** |
| correction_vel_corrected_p99_mps | 12.19 | 12.39 | **12.29** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 13.25 | 13.15 | **13.20** |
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
| teammate.depth_mean_m | 0.03 | 0 | **0.02** |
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
| depth.max_cm | 7.93 | 7.93 | **7.93** |
| depth.mean_cm | 10.28 | 10.28 | **10.28** |
| depth.restart_onset_episodes_per_10min | 1 | 1 | **1** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1.33 | 1.33 | **1.33** |
| depth.ticks_gt5cm_per_10min | 1.67 | 1.67 | **1.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 37.53 | 38.49 | **38.01** |
| dual_chaser_pct_of_loose | 15.41 | 16.57 | **15.99** |
| dual_chaser_ticks_per_min | 343.4 | 369.4 | **356.4** |
| engagers3_pct_of_carrier_ticks | 0.17 | 0.01 | **0.09** |
| engagers3_ticks_per_min | 1.20 | 0.03 | **0.62** |
| mark_steal_per_defender_min | 0.15 | 0.09 | **0.12** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 26 | 23.33 | **24.67** |
| headers_clear | 2 | 0.33 | **1.17** |
| headers_pass | 22.33 | 20.67 | **21.50** |
| headers_shot | 1.67 | 2.33 | **2** |
| jumps_gk | 0.67 | 1.67 | **1.17** |
| jumps_outfield | 52 | 48.33 | **50.17** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.58 | 35.99 | 31-46 |
| width_m | 44.15 | 37.77 | 35-48 |
| stretch_m | 18.86 (outside) | 16.42 (outside) | 7-16 |
| nearest_mate_mean_m | 12.03 | 10.69 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.14 | 5.90 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 semi_pro vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty semi_pro --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `0d07f3490fbe3492` | |
| 2 | `d7c503a3033128a4` | |
| 3 | `546abf717d26533b` | |

Match meta (mean over seeds): goals_total = 3, open_play_minutes = 10.01, open_play_pct_of_ticks = 96.44, shots_total = 11.67, ticks_simulated = 37387.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 0.33 | **0.83** |
| goals | 1.67 | 1.33 | **1.50** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 81.40 | 79.94 | **80.67** |
| possession_pct | 51.90 | 48.10 | **50** |
| shots | 6 | 5.67 | **5.83** |
| shots_on_target | 3.33 | 2.67 | **3** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 6 | 5.67 | **5.83** |
| goals_per_shot | 0.26 | 0.31 | **0.29** |
| mean_distance_m | 11.57 | 12.05 | **11.81** |
| outside_box_pct | 8.33 | 7.41 | **7.87** |
| penalties | 0 | 0 | **0** |
| per_10min | 5.99 | 5.66 | **5.83** |
| sot_pct | 59.81 | 59.26 | **59.54** |
| xg | 1.45 | 1.13 | **1.29** |
| xg_per_10min | 1.45 | 1.13 | **1.29** |
| xg_per_shot | 0.22 | 0.20 | **0.21** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 157.4 | 157.8 | **157.6** |
| clearances_per_10min | 3.66 | 7.33 | **5.49** |
| completion.ground_pct | 94.87 | 96.70 | **95.79** |
| completion.lofted_pct | 36.11 | 40.52 | **38.32** |
| completion.switch_pct | 100 | 11.11 | **55.56** |
| completion.through_pct | 86.15 | 88.11 | **87.13** |
| completion_pct | 78.12 | 78.09 | **78.10** |
| forward_share_pct | 68.80 | 62.67 | **65.73** |
| ground_share_pct | 38.31 | 34.38 | **36.34** |
| intercepted_pct | 18.15 | 19.05 | **18.60** |
| lofted_share_pct | 22.91 | 26.21 | **24.56** |
| mean_length_m | 15.55 | 15.85 | **15.70** |
| restart_passes_per_10min | 4.33 | 6.99 | **5.66** |
| switch_share_pct | 0.20 | 1.49 | **0.85** |
| through_share_pct | 38.78 | 39.42 | **39.10** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 26.29 | 23.97 | **25.13** |
| interceptions_per_10min | 29.96 | 28.63 | **29.29** |
| tackle_attempts_per_10min | 15.64 | 16.31 | **15.98** |
| tackle_success_pct | 49.92 | 57.35 | **53.64** |
| tackles_won_per_10min | 7.66 | 9.32 | **8.49** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.30 | 0.42 | **0.36** |
| closing_down_median_s | 0.05 | 0.13 | **0.09** |
| closing_down_unpressed_pct | 52.04 | 53.78 | **52.91** |
| pressure_share_pct | 31.91 | 25.87 | **28.89** |
| receptions_per_10min | 173.4 | 169.8 | **171.6** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 14.81 | 8.12 | **11.47** |
| goals_within_10s_per_10min | 0.67 | 1.00 | **0.83** |
| high_turnovers_won_per_10min | 7.65 | 13.32 | **10.49** |
| shot_pct_of_high_turnovers | 39.39 | 24.53 | **31.96** |
| shots_within_10s_per_10min | 2.33 | 3.33 | **2.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 1 | **0.67** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 0.33 | **0.83** |
| fouls.challenge_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 1.00 | 0 | **0.50** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.33 | 0.33 | **0.83** |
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
| carrier_episodes_per_10min | 13.98 | 10.98 | **12.48** |
| controlled_player_episodes_per_10min | 82.21 | 82.22 | **82.22** |
| episodes_per_10min | 110.2 | 110.2 | **110.2** |
| initiated_per_10min | 56.59 | 53.60 | **55.09** |
| off_ball_episodes_per_10min | 85.23 | 85.23 | **85.23** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 66.67 | 83.33 | **75** |
| catches | 0.67 | 1.33 | **1** |
| claims_non_save | 0.67 | 0 | **0.33** |
| dive.count | 1 | 1.67 | **1.33** |
| dive.down_max_ticks | 13.67 | 53 | **33.33** |
| dive.down_mean_ticks | 18 | 45.56 | **31.78** |
| dive.duration_max_ticks | 18.67 | 84.67 | **51.67** |
| dive.duration_mean_ticks | 24.25 | 74.33 | **49.29** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.67 | **0.33** |
| dive.in_goal_scored_pct | 0 | 11.11 | **5.56** |
| dive.live_ball_down.airborne_ticks_per_10min | 8.67 | 20.97 | **14.82** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 10.67 | 20.97 | **15.82** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 3 | 0 | **1.50** |
| dive.live_ball_down_ticks | 13.67 | 21 | **17.33** |
| dive.live_ball_down_ticks_per_10min | 13.67 | 20.97 | **17.32** |
| dive.per_10min | 1.00 | 1.67 | **1.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 56.25 | 146.3 | **101.3** |
| excursion_mean_s | 1.12 | 0.87 | **0.99** |
| excursions_gt1s_per_10min | 3.00 | 1.67 | **2.33** |
| gathers | 1.33 | 1.33 | **1.33** |
| goals_conceded | 1.33 | 1.67 | **1.50** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 1 | **0.67** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.74 | 2.67 | **1.71** |
| hands.hold_mean_s | 0.80 | 2.29 | **1.54** |
| hands.holds | 1 | 1.33 | **1.17** |
| line_dist_at_conceded_shot_mean_m | 2.29 | 4.00 | **3.15** |
| line_dist_max_m | 7.79 | 7.65 | **7.72** |
| line_dist_mean_m | 4.53 | 4.59 | **4.56** |
| parries | 1.33 | 0.33 | **0.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.87 | 0.99 | **0.93** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0.33 | **0.17** |
| rush_count | 5 | 7 | **6** |
| rush_per_10min | 4.99 | 6.99 | **5.99** |
| saves | 2 | 1.67 | **1.83** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.82 | 20.17 | **18.99** |
| attacking.anchor_dist_m.forward | 23.75 | 21.62 | **22.69** |
| attacking.anchor_dist_m.goalkeeper | 2.22 | 2.23 | **2.23** |
| attacking.anchor_dist_m.midfielder | 17.54 | 16.64 | **17.09** |
| attacking.anchor_dist_shape_m.defender | 14.47 | 15.01 | **14.74** |
| attacking.anchor_dist_shape_m.forward | 16.96 | 17.05 | **17.01** |
| attacking.anchor_dist_shape_m.midfielder | 10.94 | 10.38 | **10.66** |
| attacking.bbox_area_m2 | 1793.9 | 1931.9 | **1862.9** |
| attacking.bbox_depth_m | 39.88 | 41.27 | **40.58** |
| attacking.bbox_width_m | 43.72 | 45.41 | **44.57** |
| attacking.length_m | 39.88 | 41.27 | **40.58** |
| attacking.nearest_mate_mean_m | 11.70 | 12.35 | **12.02** |
| attacking.nearest_mate_p10_m | 5.96 | 5.90 | **5.93** |
| attacking.pct_of_open_play | 51.43 | 48.57 | **50** |
| attacking.stretch_m | 18.60 | 19.37 | **18.98** |
| attacking.width_m | 43.72 | 45.41 | **44.57** |
| defending.anchor_dist_m.defender | 15.51 | 18.79 | **17.15** |
| defending.anchor_dist_m.forward | 26.51 | 25.57 | **26.04** |
| defending.anchor_dist_m.goalkeeper | 2.52 | 2.47 | **2.49** |
| defending.anchor_dist_m.midfielder | 17.36 | 17.07 | **17.21** |
| defending.anchor_dist_shape_m.defender | 14.93 | 15.90 | **15.41** |
| defending.anchor_dist_shape_m.forward | 17.86 | 18.50 | **18.18** |
| defending.anchor_dist_shape_m.midfielder | 9.87 | 10.09 | **9.98** |
| defending.bbox_area_m2 | 1367.5 | 1434.4 | **1401.0** |
| defending.bbox_depth_m | 35.79 | 35.65 | **35.72** |
| defending.bbox_width_m | 36.81 | 38.22 | **37.51** |
| defending.length_m | 35.79 | 35.65 | **35.72** |
| defending.line_x_std_m | 4.57 | 5.47 | **5.02** |
| defending.line_x_variance_m2 | 40.64 | 52.09 | **46.36** |
| defending.nearest_mate_mean_m | 10.33 | 10.71 | **10.52** |
| defending.nearest_mate_p10_m | 5.66 | 5.86 | **5.76** |
| defending.pct_of_open_play | 48.57 | 51.43 | **50** |
| defending.pct_outfield_behind_ball | 73.53 | 70.09 | **71.81** |
| defending.stretch_m | 16.11 | 16.51 | **16.31** |
| defending.swarm2_pct | 0.17 | 0.03 | **0.10** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 36.81 | 38.22 | **37.51** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 29.29 | 24.63 | **26.96** |
| counterpress_pct | 50.15 | 54.29 | **52.22** |
| forward_recovery_speed_mps_0_5s | 6.75 | 7.06 | **6.91** |
| forward_sprint_share_0_5s | 63.36 | 68.23 | **65.79** |
| forward_sprint_share_0_5s_7mps | 54.17 | 59.60 | **56.88** |
| forwards_staying_high_mean | 1.48 | 1.20 | **1.34** |
| in_shape_at_turnover_pct | 57.96 | 58.27 | **58.12** |
| mid_recovery_speed_mps_0_5s | 6.12 | 6.05 | **6.08** |
| mid_sprint_share_0_5s | 54.21 | 52.35 | **53.28** |
| mid_sprint_share_0_5s_7mps | 42.49 | 41.28 | **41.89** |
| outfield_stamina_end_permille | 904.4 | 906.6 | **905.5** |
| pct_outfield_behind_ball_at_3s | 71.83 | 75.61 | **73.72** |
| pct_outfield_behind_ball_at_6s | 75.15 | 79.44 | **77.30** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 9.16 | 14.86 | **12.01** |
| time_to_shape_s | 1.01 | 1.02 | **1.02** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 26.21 | 24.17 | **25.19** |
| time_to_shape_static_s | 0.74 | 0.75 | **0.74** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 19.67 | 17.84 | **18.76** |
| cluster_pct | 4.74 | 3.90 | **4.32** |
| depth_m | 39.52 | 40.09 | **39.81** |
| forward_options_mean | 0.57 | 0.55 | **0.56** |
| nearest_option_dist_m | 13.12 | 13.98 | **13.55** |
| open_options_mean | 3.38 | 3.04 | **3.21** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 66.44 | 63.50 | **64.97** |
| passes_completed_tracked | 123 | 125.7 | **124.3** |
| release_pass_completed_pct | 39.44 | 46.67 | **43.06** |
| releases_per_10min | 4.00 | 5.66 | **4.83** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 0.33 | 0 | **0.17** |
| ticks_with_le1_option_pct | 24.82 | 29.93 | **27.37** |
| width_m | 43.58 | 44.58 | **44.08** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.02 | 10.08 | **10.05** |
| accel_gt10_pct | 35.14 | 35.43 | **35.28** |
| accel_mean_mps2 | 10.00 | 10.06 | **10.03** |
| class_time_pct.0 | 6.09 | 5.94 | **6.02** |
| class_time_pct.1 | 3.05 | 3.04 | **3.04** |
| class_time_pct.2 | 70.01 | 70.52 | **70.26** |
| class_time_pct.3 | 20.85 | 20.50 | **20.68** |
| dspeed_max_mps_per_tick | 6.68 | 6.71 | **6.70** |
| heading_change_p95_deg_per_tick_gt3mps | 3.83 | 3.78 | **3.80** |
| heading_change_pct.0_10 | 98.62 | 98.63 | **98.63** |
| heading_change_pct.10_45 | 1.37 | 1.36 | **1.37** |
| heading_change_pct.45_90 | 0.00 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.18 | 6.01 | **6.09** |
| lateral_accel_mean_mps2 | 6.09 | 6.12 | **6.11** |
| reversals_per_player_min | 0.00 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 93.96 | 102.4 | **98.20** |
| side_flips_by_class.0_share_pct | 38.11 | 39.90 | **39.00** |
| side_flips_by_class.1_per_player_min | 25.81 | 27.11 | **26.46** |
| side_flips_by_class.1_share_pct | 5.23 | 5.37 | **5.30** |
| side_flips_by_class.2_per_player_min | 9.66 | 9.58 | **9.62** |
| side_flips_by_class.2_share_pct | 44.98 | 44.44 | **44.71** |
| side_flips_by_class.3_per_player_min | 8.47 | 7.66 | **8.06** |
| side_flips_by_class.3_share_pct | 11.67 | 10.29 | **10.98** |
| side_flips_cause.desired_per_player_min | 5.93 | 6.29 | **6.11** |
| side_flips_cause.filter_per_player_min | 7.74 | 7.58 | **7.66** |
| side_flips_cause.limiter_per_player_min | 0.67 | 0.63 | **0.65** |
| side_flips_cause.sampler_per_player_min | 0.69 | 0.74 | **0.71** |
| side_flips_per_player_min | 15.03 | 15.24 | **15.13** |
| side_flips_schmitt_per_player_min | 34.68 | 34.11 | **34.39** |
| side_flips_speed_ge3_per_player_min | 17.30 | 17.60 | **17.45** |
| side_flips_speed_lt3_per_player_min | 8.53 | 8.51 | **8.52** |
| speed_oscillation_pct | 3.55 | 3.54 | **3.54** |
| turn_rate_mean_deg_per_s | 81.71 | 81.11 | **81.41** |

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
| correction_vel_corrected_p50_mps | 0.35 | 0.37 | **0.36** |
| correction_vel_corrected_p99_mps | 12.59 | 12.38 | **12.48** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 13.07 | 12.84 | **12.96** |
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
| cruise_over72_pct | 36.18 | 37.63 | **36.90** |
| dual_chaser_pct_of_loose | 16.31 | 16.43 | **16.37** |
| dual_chaser_ticks_per_min | 363.4 | 365.7 | **364.6** |
| engagers3_pct_of_carrier_ticks | 0 | 0.07 | **0.04** |
| engagers3_ticks_per_min | 0 | 0.57 | **0.28** |
| mark_steal_per_defender_min | 0.11 | 0.13 | **0.12** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 18 | 20 | **19** |
| headers_clear | 0.67 | 1.67 | **1.17** |
| headers_pass | 16 | 17 | **16.50** |
| headers_shot | 1.33 | 1.33 | **1.33** |
| jumps_gk | 0.67 | 3 | **1.83** |
| jumps_outfield | 43.67 | 39.67 | **41.67** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.58 | 35.72 | 31-46 |
| width_m | 44.57 | 37.51 | 35-48 |
| stretch_m | 18.98 (outside) | 16.31 (outside) | 7-16 |
| nearest_mate_mean_m | 12.02 | 10.52 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.93 | 5.76 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 world_class vs professional (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty professional`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `9a865f3aebfcf73d` | |
| 2 | `09f38769ac613c88` | |
| 3 | `4da3441647b7be2e` | |

Match meta (mean over seeds): goals_total = 3, open_play_minutes = 10, open_play_pct_of_ticks = 95.66, shots_total = 13.67, ticks_simulated = 37639.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 3 | 1.67 | **2.33** |
| goals | 2 | 1 | **1.50** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 79.09 | 81.51 | **80.30** |
| possession_pct | 49.73 | 50.27 | **50** |
| shots | 9 | 4.67 | **6.83** |
| shots_on_target | 5 | 3.33 | **4.17** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 9 | 4.67 | **6.83** |
| goals_per_shot | 0.25 | 0.22 | **0.23** |
| mean_distance_m | 10.80 | 11.59 | **11.20** |
| outside_box_pct | 0 | 6.67 | **3.33** |
| penalties | 0.33 | 0 | **0.17** |
| per_10min | 9 | 4.67 | **6.83** |
| sot_pct | 53.17 | 71.67 | **62.42** |
| xg | 2.28 | 0.95 | **1.61** |
| xg_per_10min | 2.28 | 0.95 | **1.61** |
| xg_per_shot | 0.26 | 0.20 | **0.23** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 167.3 | 156.3 | **161.8** |
| clearances_per_10min | 4.33 | 4.33 | **4.33** |
| completion.ground_pct | 90.48 | 92.66 | **91.57** |
| completion.lofted_pct | 34.56 | 36.97 | **35.76** |
| completion.switch_pct | 100 | 50 | **75** |
| completion.through_pct | 89.02 | 89.29 | **89.15** |
| completion_pct | 75.93 | 76.57 | **76.25** |
| forward_share_pct | 63.00 | 63.78 | **63.39** |
| ground_share_pct | 40.18 | 35.80 | **37.99** |
| intercepted_pct | 19.83 | 19.91 | **19.87** |
| lofted_share_pct | 25.02 | 26.33 | **25.67** |
| mean_length_m | 16.58 | 16.31 | **16.44** |
| restart_passes_per_10min | 7 | 11.33 | **9.17** |
| switch_share_pct | 0.59 | 0.44 | **0.51** |
| through_share_pct | 34.80 | 37.87 | **36.34** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 24 | 26.33 | **25.17** |
| interceptions_per_10min | 31 | 33 | **32** |
| tackle_attempts_per_10min | 20.33 | 12.33 | **16.33** |
| tackle_success_pct | 70.76 | 55.73 | **63.24** |
| tackles_won_per_10min | 14.33 | 6.67 | **10.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.41 | 0.36 | **0.38** |
| closing_down_median_s | 0.11 | 0.04 | **0.08** |
| closing_down_unpressed_pct | 52.68 | 56.89 | **54.78** |
| pressure_share_pct | 26.50 | 26.71 | **26.60** |
| receptions_per_10min | 173.3 | 182 | **177.7** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 5.34 | 0 | **2.67** |
| goals_within_10s_per_10min | 0.67 | 0 | **0.33** |
| high_turnovers_won_per_10min | 10 | 10 | **10** |
| shot_pct_of_high_turnovers | 25.47 | 11.15 | **18.31** |
| shots_within_10s_per_10min | 2.67 | 1 | **1.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 1.33 | **1** |
| blue_cards | 0 | 0 | **0** |
| fouls | 3 | 1.67 | **2.33** |
| fouls.challenge_per_10min | 1.33 | 1.33 | **1.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.67 | 0 | **0.33** |
| fouls.impeding_per_10min | 1 | 0.33 | **0.67** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 3 | 1.67 | **2.33** |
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
| carrier_episodes_per_10min | 11.33 | 15 | **13.17** |
| controlled_player_episodes_per_10min | 95.67 | 100.7 | **98.17** |
| episodes_per_10min | 140.7 | 140.7 | **140.7** |
| initiated_per_10min | 72.33 | 68.33 | **70.33** |
| off_ball_episodes_per_10min | 114.3 | 114.3 | **114.3** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 66.67 | 69.05 | **67.86** |
| catches | 1.67 | 2 | **1.83** |
| claims_non_save | 0.33 | 0.67 | **0.50** |
| dive.count | 2.67 | 4.33 | **3.50** |
| dive.down_max_ticks | 51.67 | 35 | **43.33** |
| dive.down_mean_ticks | 34.94 | 19.07 | **27.01** |
| dive.duration_max_ticks | 80.33 | 51.33 | **65.83** |
| dive.duration_mean_ticks | 53.53 | 35.04 | **44.28** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.67 | 0 | **0.33** |
| dive.in_goal_scored_pct | 0 | 27.78 | **13.89** |
| dive.live_ball_down.airborne_ticks_per_10min | 37 | 43.33 | **40.17** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 39 | 50.67 | **44.83** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 0.67 | 10.33 | **5.50** |
| dive.live_ball_down_ticks | 39.67 | 61 | **50.33** |
| dive.live_ball_down_ticks_per_10min | 39.67 | 61 | **50.33** |
| dive.per_10min | 2.67 | 4.33 | **3.50** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 108.7 | 69.29 | **88.99** |
| excursion_mean_s | 0.81 | 1.01 | **0.91** |
| excursions_gt1s_per_10min | 0.33 | 2 | **1.17** |
| gathers | 2 | 2.67 | **2.33** |
| goals_conceded | 1 | 2 | **1.50** |
| goals_conceded_gk_gt3m_off_line | 1 | 1.33 | **1.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 2.12 | 1.57 | **1.84** |
| hands.hold_mean_s | 1.87 | 1.27 | **1.57** |
| hands.holds | 2 | 2.67 | **2.33** |
| line_dist_at_conceded_shot_mean_m | 2.77 | 4.14 | **3.46** |
| line_dist_max_m | 7.53 | 7.78 | **7.66** |
| line_dist_mean_m | 4.55 | 4.55 | **4.55** |
| parries | 1 | 1.33 | **1.17** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.50 | 0.89 | **0.69** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 4 | 5 | **4.50** |
| rush_per_10min | 4 | 5 | **4.50** |
| saves | 2.67 | 3.33 | **3** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.75 | 20.51 | **19.13** |
| attacking.anchor_dist_m.forward | 23.07 | 22.29 | **22.68** |
| attacking.anchor_dist_m.goalkeeper | 2.21 | 2.22 | **2.22** |
| attacking.anchor_dist_m.midfielder | 15.93 | 17.12 | **16.52** |
| attacking.anchor_dist_shape_m.defender | 14.36 | 15.79 | **15.07** |
| attacking.anchor_dist_shape_m.forward | 17.15 | 18.30 | **17.73** |
| attacking.anchor_dist_shape_m.midfielder | 9.24 | 11.40 | **10.32** |
| attacking.bbox_area_m2 | 1861.6 | 1866.3 | **1863.9** |
| attacking.bbox_depth_m | 41.46 | 40.34 | **40.90** |
| attacking.bbox_width_m | 43.85 | 45.01 | **44.43** |
| attacking.length_m | 41.46 | 40.34 | **40.90** |
| attacking.nearest_mate_mean_m | 12.11 | 12.06 | **12.08** |
| attacking.nearest_mate_p10_m | 6.11 | 5.96 | **6.04** |
| attacking.pct_of_open_play | 51.05 | 48.95 | **50** |
| attacking.stretch_m | 18.93 | 19.07 | **19.00** |
| attacking.width_m | 43.85 | 45.01 | **44.43** |
| defending.anchor_dist_m.defender | 16.21 | 19.10 | **17.65** |
| defending.anchor_dist_m.forward | 26.59 | 25.31 | **25.95** |
| defending.anchor_dist_m.goalkeeper | 2.50 | 2.46 | **2.48** |
| defending.anchor_dist_m.midfielder | 16.01 | 17.66 | **16.84** |
| defending.anchor_dist_shape_m.defender | 15.65 | 16.58 | **16.11** |
| defending.anchor_dist_shape_m.forward | 19.26 | 19.46 | **19.36** |
| defending.anchor_dist_shape_m.midfielder | 9.52 | 10.92 | **10.22** |
| defending.bbox_area_m2 | 1395.0 | 1380.1 | **1387.6** |
| defending.bbox_depth_m | 36.09 | 35.63 | **35.86** |
| defending.bbox_width_m | 37.24 | 37.15 | **37.19** |
| defending.length_m | 36.09 | 35.63 | **35.86** |
| defending.line_x_std_m | 5.08 | 4.61 | **4.85** |
| defending.line_x_variance_m2 | 47.39 | 39.86 | **43.62** |
| defending.nearest_mate_mean_m | 10.35 | 10.42 | **10.39** |
| defending.nearest_mate_p10_m | 5.69 | 5.71 | **5.70** |
| defending.pct_of_open_play | 48.95 | 51.05 | **50** |
| defending.pct_outfield_behind_ball | 72.50 | 70.78 | **71.64** |
| defending.stretch_m | 16.27 | 16.09 | **16.18** |
| defending.swarm2_pct | 3.04 | 0.15 | **1.59** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.24 | 37.15 | **37.19** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 25.67 | 29.67 | **27.67** |
| counterpress_pct | 62.32 | 57.47 | **59.89** |
| forward_recovery_speed_mps_0_5s | 6.87 | 6.98 | **6.92** |
| forward_sprint_share_0_5s | 64.75 | 66.16 | **65.45** |
| forward_sprint_share_0_5s_7mps | 55.96 | 57.77 | **56.86** |
| forwards_staying_high_mean | 1.65 | 1.36 | **1.51** |
| in_shape_at_turnover_pct | 70.31 | 70.74 | **70.52** |
| mid_recovery_speed_mps_0_5s | 6.25 | 6.22 | **6.24** |
| mid_sprint_share_0_5s | 57.19 | 55.65 | **56.42** |
| mid_sprint_share_0_5s_7mps | 46.12 | 44.98 | **45.55** |
| outfield_stamina_end_permille | 883.7 | 889.3 | **886.5** |
| pct_outfield_behind_ball_at_3s | 76.48 | 74.69 | **75.59** |
| pct_outfield_behind_ball_at_6s | 77.69 | 77.06 | **77.37** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 15.51 | 12.01 | **13.76** |
| time_to_shape_s | 0.65 | 0.61 | **0.63** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 30.28 | 24.39 | **27.33** |
| time_to_shape_static_s | 0.31 | 0.46 | **0.39** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 17.02 | 17.23 | **17.12** |
| cluster_pct | 4.43 | 5.56 | **5.00** |
| depth_m | 41.30 | 38.64 | **39.97** |
| forward_options_mean | 0.58 | 0.56 | **0.57** |
| nearest_option_dist_m | 13.26 | 13.20 | **13.23** |
| open_options_mean | 3.24 | 3.40 | **3.32** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 70.72 | 70.14 | **70.43** |
| passes_completed_tracked | 126.3 | 118 | **122.2** |
| release_pass_completed_pct | 35.56 | 15 | **25.28** |
| releases_per_10min | 3.33 | 4.67 | **4** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0.67 | 1 | **0.83** |
| ticks_with_le1_option_pct | 27.13 | 23.61 | **25.37** |
| width_m | 43.57 | 44.90 | **44.23** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.20 | 10.19 | **10.19** |
| accel_gt10_pct | 36.07 | 35.96 | **36.02** |
| accel_mean_mps2 | 10.18 | 10.16 | **10.17** |
| class_time_pct.0 | 6.43 | 6.18 | **6.31** |
| class_time_pct.1 | 3.19 | 2.95 | **3.07** |
| class_time_pct.2 | 70.49 | 71.77 | **71.13** |
| class_time_pct.3 | 19.89 | 19.10 | **19.49** |
| dspeed_max_mps_per_tick | 6.62 | 6.62 | **6.62** |
| heading_change_p95_deg_per_tick_gt3mps | 3.83 | 3.78 | **3.81** |
| heading_change_pct.0_10 | 98.63 | 98.65 | **98.64** |
| heading_change_pct.10_45 | 1.36 | 1.35 | **1.35** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.48 | 6.35 | **6.42** |
| lateral_accel_mean_mps2 | 6.16 | 6.17 | **6.16** |
| reversals_per_player_min | 0 | 0.00 | **0.00** |
| side_flips_by_class.0_per_player_min | 93.94 | 103.0 | **98.45** |
| side_flips_by_class.0_share_pct | 37.91 | 39.87 | **38.89** |
| side_flips_by_class.1_per_player_min | 33.56 | 31.55 | **32.55** |
| side_flips_by_class.1_share_pct | 6.69 | 5.83 | **6.26** |
| side_flips_by_class.2_per_player_min | 10.15 | 9.60 | **9.87** |
| side_flips_by_class.2_share_pct | 44.87 | 43.23 | **44.05** |
| side_flips_by_class.3_per_player_min | 8.45 | 9.26 | **8.85** |
| side_flips_by_class.3_share_pct | 10.52 | 11.08 | **10.80** |
| side_flips_cause.desired_per_player_min | 6.20 | 6.23 | **6.21** |
| side_flips_cause.filter_per_player_min | 8.11 | 8.16 | **8.14** |
| side_flips_cause.limiter_per_player_min | 0.85 | 0.90 | **0.87** |
| side_flips_cause.sampler_per_player_min | 0.77 | 0.66 | **0.72** |
| side_flips_per_player_min | 15.94 | 15.95 | **15.95** |
| side_flips_schmitt_per_player_min | 35.27 | 34.45 | **34.86** |
| side_flips_speed_ge3_per_player_min | 17.86 | 17.63 | **17.75** |
| side_flips_speed_lt3_per_player_min | 9.67 | 10.36 | **10.02** |
| speed_oscillation_pct | 3.59 | 3.55 | **3.57** |
| turn_rate_mean_deg_per_s | 80.95 | 80.10 | **80.53** |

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
| correction_vel_corrected_p99_mps | 11.41 | 12.43 | **11.92** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 12.10 | 14.39 | **13.25** |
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
| cruise_over72_pct | 39.37 | 39.80 | **39.59** |
| dual_chaser_pct_of_loose | 15.28 | 15.36 | **15.32** |
| dual_chaser_ticks_per_min | 354.6 | 356.7 | **355.6** |
| engagers3_pct_of_carrier_ticks | 0.15 | 0.11 | **0.13** |
| engagers3_ticks_per_min | 0.97 | 0.70 | **0.83** |
| mark_steal_per_defender_min | 0.21 | 0.21 | **0.21** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 29.33 | 24.33 | **26.83** |
| headers_clear | 0.33 | 0.67 | **0.50** |
| headers_pass | 26 | 21.33 | **23.67** |
| headers_shot | 3 | 2.33 | **2.67** |
| jumps_gk | 2.33 | 4.67 | **3.50** |
| jumps_outfield | 61 | 57.67 | **59.33** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.90 | 35.86 | 31-46 |
| width_m | 44.43 | 37.19 | 35-48 |
| stretch_m | 19.00 (outside) | 16.18 (outside) | 7-16 |
| nearest_mate_mean_m | 12.08 | 10.39 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 6.04 | 5.70 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 professional vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty professional --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `25ae4d5360093bd1` | |
| 2 | `d886901f27f4efe4` | |
| 3 | `b5139006a1ce5c4e` | |

Match meta (mean over seeds): goals_total = 1.33, open_play_minutes = 10.00, open_play_pct_of_ticks = 97.75, shots_total = 8.67, ticks_simulated = 36833

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 1.33 | **1.17** |
| goals | 0.33 | 1 | **0.67** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 81.19 | 83.15 | **82.17** |
| possession_pct | 52.32 | 47.68 | **50** |
| shots | 2.33 | 6.33 | **4.33** |
| shots_on_target | 0.67 | 2.67 | **1.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 2.33 | 6.33 | **4.33** |
| goals_per_shot | 0.11 | 0.15 | **0.13** |
| mean_distance_m | 14.24 | 11.77 | **13.01** |
| outside_box_pct | 0 | 0 | **0** |
| penalties | 0 | 0 | **0** |
| per_10min | 2.33 | 6.33 | **4.33** |
| sot_pct | 44.44 | 42.06 | **43.25** |
| xg | 0.37 | 1.38 | **0.87** |
| xg_per_10min | 0.37 | 1.38 | **0.87** |
| xg_per_shot | 0.15 | 0.21 | **0.18** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 160.7 | 185.3 | **173.0** |
| clearances_per_10min | 6.00 | 3.00 | **4.50** |
| completion.ground_pct | 93.54 | 91.38 | **92.46** |
| completion.lofted_pct | 30.43 | 29.35 | **29.89** |
| completion.switch_pct | 0 | NaN | **0** |
| completion.through_pct | 85.20 | 91.74 | **88.47** |
| completion_pct | 76.20 | 77.74 | **76.97** |
| forward_share_pct | 65.32 | 62.33 | **63.82** |
| ground_share_pct | 37.99 | 44.38 | **41.19** |
| intercepted_pct | 20.58 | 18.66 | **19.62** |
| lofted_share_pct | 22.32 | 22.12 | **22.22** |
| mean_length_m | 16.07 | 15.81 | **15.94** |
| restart_passes_per_10min | 6.67 | 4.00 | **5.33** |
| switch_share_pct | 0.21 | 0 | **0.10** |
| through_share_pct | 39.69 | 33.49 | **36.59** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 24.00 | 24.00 | **24.00** |
| interceptions_per_10min | 34.67 | 33.00 | **33.83** |
| tackle_attempts_per_10min | 14.67 | 26.00 | **20.33** |
| tackle_success_pct | 70.37 | 64.94 | **67.65** |
| tackles_won_per_10min | 10.00 | 17.33 | **13.67** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.37 | 0.37 | **0.37** |
| closing_down_median_s | 0.01 | 0.08 | **0.04** |
| closing_down_unpressed_pct | 59.53 | 50.77 | **55.15** |
| pressure_share_pct | 21.18 | 27.21 | **24.20** |
| receptions_per_10min | 198.0 | 180.0 | **189.0** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 3.70 | 2.78 | **3.24** |
| goals_within_10s_per_10min | 0.33 | 0.33 | **0.33** |
| high_turnovers_won_per_10min | 11.67 | 12.33 | **12.00** |
| shot_pct_of_high_turnovers | 14.55 | 16.38 | **15.46** |
| shots_within_10s_per_10min | 1.67 | 2.00 | **1.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 0 | **0.50** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 1.33 | **1.17** |
| fouls.challenge_per_10min | 0.33 | 0.67 | **0.50** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.67 | 0.67 | **0.67** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1 | 1.33 | **1.17** |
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
| carrier_episodes_per_10min | 17.00 | 12.00 | **14.50** |
| controlled_player_episodes_per_10min | 92.33 | 94.99 | **93.66** |
| episodes_per_10min | 133.3 | 133.3 | **133.3** |
| initiated_per_10min | 60.33 | 73.00 | **66.66** |
| off_ball_episodes_per_10min | 104.3 | 104.3 | **104.3** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 33.33 | 0 | **16.67** |
| catches | 1 | 0 | **0.50** |
| claims_non_save | 0.33 | 0.67 | **0.50** |
| dive.count | 3.67 | 1.67 | **2.67** |
| dive.down_max_ticks | 43.33 | 27.33 | **35.33** |
| dive.down_mean_ticks | 25.12 | 22.67 | **23.89** |
| dive.duration_max_ticks | 71.67 | 32.67 | **52.17** |
| dive.duration_mean_ticks | 46.20 | 28.83 | **37.52** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 0 | 16.67 | **8.33** |
| dive.live_ball_down.airborne_ticks_per_10min | 62.33 | 11.33 | **36.83** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 71.67 | 12.00 | **41.83** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 7 | 7.67 | **7.33** |
| dive.live_ball_down_ticks | 78.67 | 19.67 | **49.17** |
| dive.live_ball_down_ticks_per_10min | 78.67 | 19.66 | **49.17** |
| dive.per_10min | 3.67 | 1.67 | **2.67** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 89.87 | 54.33 | **72.10** |
| excursion_mean_s | 1.40 | 1.11 | **1.26** |
| excursions_gt1s_per_10min | 2.33 | 1.33 | **1.83** |
| gathers | 1.33 | 0.67 | **1** |
| goals_conceded | 1 | 0.33 | **0.67** |
| goals_conceded_gk_gt3m_off_line | 0 | 0 | **0** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.38 | 0.60 | **0.99** |
| hands.hold_mean_s | 1.63 | 1.80 | **1.72** |
| hands.holds | 1.33 | 0.33 | **0.83** |
| line_dist_at_conceded_shot_mean_m | 1.42 | 0.76 | **1.09** |
| line_dist_max_m | 7.71 | 7.80 | **7.76** |
| line_dist_mean_m | 4.56 | 4.66 | **4.61** |
| parries | 2 | 1 | **1.50** |
| parry_central_rest_pct | 12.50 | 0 | **6.25** |
| pct_outside_6yd | 0.92 | 0.76 | **0.84** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 4.33 | 5 | **4.67** |
| rush_per_10min | 4.33 | 5.00 | **4.67** |
| saves | 3 | 1 | **2** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.82 | 19.72 | **18.77** |
| attacking.anchor_dist_m.forward | 21.49 | 21.46 | **21.47** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.25 | **2.25** |
| attacking.anchor_dist_m.midfielder | 15.43 | 17.36 | **16.39** |
| attacking.anchor_dist_shape_m.defender | 14.57 | 15.20 | **14.88** |
| attacking.anchor_dist_shape_m.forward | 15.93 | 15.71 | **15.82** |
| attacking.anchor_dist_shape_m.midfielder | 9.23 | 11.30 | **10.27** |
| attacking.bbox_area_m2 | 1779.8 | 1776.0 | **1777.9** |
| attacking.bbox_depth_m | 39.67 | 38.42 | **39.05** |
| attacking.bbox_width_m | 43.74 | 44.82 | **44.28** |
| attacking.length_m | 39.67 | 38.42 | **39.05** |
| attacking.nearest_mate_mean_m | 11.90 | 11.75 | **11.83** |
| attacking.nearest_mate_p10_m | 6.24 | 5.72 | **5.98** |
| attacking.pct_of_open_play | 48.53 | 51.47 | **50** |
| attacking.stretch_m | 18.62 | 18.58 | **18.60** |
| attacking.width_m | 43.74 | 44.82 | **44.28** |
| defending.anchor_dist_m.defender | 16.66 | 18.01 | **17.33** |
| defending.anchor_dist_m.forward | 24.99 | 23.05 | **24.02** |
| defending.anchor_dist_m.goalkeeper | 2.46 | 2.48 | **2.47** |
| defending.anchor_dist_m.midfielder | 16.42 | 17.32 | **16.87** |
| defending.anchor_dist_shape_m.defender | 15.36 | 15.82 | **15.59** |
| defending.anchor_dist_shape_m.forward | 17.11 | 16.31 | **16.71** |
| defending.anchor_dist_shape_m.midfielder | 9.02 | 10.90 | **9.96** |
| defending.bbox_area_m2 | 1394.8 | 1409.6 | **1402.2** |
| defending.bbox_depth_m | 35.77 | 35.29 | **35.53** |
| defending.bbox_width_m | 37.43 | 38.12 | **37.78** |
| defending.length_m | 35.77 | 35.29 | **35.53** |
| defending.line_x_std_m | 5.13 | 5.10 | **5.12** |
| defending.line_x_variance_m2 | 48.55 | 45.69 | **47.12** |
| defending.nearest_mate_mean_m | 10.59 | 10.40 | **10.50** |
| defending.nearest_mate_p10_m | 6.09 | 5.43 | **5.76** |
| defending.pct_of_open_play | 51.47 | 48.53 | **50** |
| defending.pct_outfield_behind_ball | 70.72 | 70.37 | **70.54** |
| defending.stretch_m | 16.41 | 16.21 | **16.31** |
| defending.swarm2_pct | 0.14 | 1.84 | **0.99** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.43 | 38.12 | **37.78** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 34.00 | 30.33 | **32.17** |
| counterpress_pct | 60.13 | 53.74 | **56.94** |
| forward_recovery_speed_mps_0_5s | 6.89 | 6.88 | **6.88** |
| forward_sprint_share_0_5s | 64.89 | 65.11 | **65.00** |
| forward_sprint_share_0_5s_7mps | 56.02 | 56.27 | **56.14** |
| forwards_staying_high_mean | 1.71 | 1.36 | **1.53** |
| in_shape_at_turnover_pct | 66.79 | 43.26 | **55.03** |
| mid_recovery_speed_mps_0_5s | 6.21 | 6.10 | **6.15** |
| mid_sprint_share_0_5s | 56.37 | 53.31 | **54.84** |
| mid_sprint_share_0_5s_7mps | 44.35 | 42.30 | **43.33** |
| outfield_stamina_end_permille | 884.2 | 879.2 | **881.7** |
| pct_outfield_behind_ball_at_3s | 75.18 | 68.44 | **71.81** |
| pct_outfield_behind_ball_at_6s | 75.76 | 78.00 | **76.88** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 8.25 | 17.27 | **12.76** |
| time_to_shape_s | 0.76 | 1.02 | **0.89** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 17.16 | 24.02 | **20.59** |
| time_to_shape_static_s | 0.87 | 0.73 | **0.80** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 18.97 | 17.44 | **18.20** |
| cluster_pct | 3.68 | 5.88 | **4.78** |
| depth_m | 39.20 | 37.38 | **38.29** |
| forward_options_mean | 0.55 | 0.60 | **0.58** |
| nearest_option_dist_m | 13.11 | 12.76 | **12.93** |
| open_options_mean | 3.31 | 3.65 | **3.48** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 62.52 | 68.86 | **65.69** |
| passes_completed_tracked | 124.3 | 143 | **133.7** |
| release_pass_completed_pct | 13.70 | 34.44 | **24.07** |
| releases_per_10min | 8.00 | 3.33 | **5.67** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0 | 1.00 | **0.50** |
| ticks_with_le1_option_pct | 25.68 | 20.05 | **22.87** |
| width_m | 43.36 | 44.72 | **44.04** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.23 | 10.24 | **10.24** |
| accel_gt10_pct | 36.18 | 36.23 | **36.20** |
| accel_mean_mps2 | 10.20 | 10.21 | **10.20** |
| class_time_pct.0 | 6.19 | 6.28 | **6.23** |
| class_time_pct.1 | 2.99 | 3.45 | **3.22** |
| class_time_pct.2 | 71.31 | 70.92 | **71.11** |
| class_time_pct.3 | 19.52 | 19.35 | **19.43** |
| dspeed_max_mps_per_tick | 6.49 | 6.60 | **6.54** |
| heading_change_p95_deg_per_tick_gt3mps | 3.82 | 3.81 | **3.82** |
| heading_change_pct.0_10 | 98.64 | 98.63 | **98.63** |
| heading_change_pct.10_45 | 1.36 | 1.36 | **1.36** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.37 | 7.05 | **6.71** |
| lateral_accel_mean_mps2 | 6.24 | 6.22 | **6.23** |
| reversals_per_player_min | 0.00 | 0.01 | **0.00** |
| side_flips_by_class.0_per_player_min | 97.50 | 105.6 | **101.6** |
| side_flips_by_class.0_share_pct | 37.20 | 38.42 | **37.81** |
| side_flips_by_class.1_per_player_min | 34.43 | 32.69 | **33.56** |
| side_flips_by_class.1_share_pct | 6.36 | 6.54 | **6.45** |
| side_flips_by_class.2_per_player_min | 10.42 | 11.11 | **10.77** |
| side_flips_by_class.2_share_pct | 45.85 | 45.72 | **45.79** |
| side_flips_by_class.3_per_player_min | 8.84 | 8.30 | **8.57** |
| side_flips_by_class.3_share_pct | 10.59 | 9.32 | **9.95** |
| side_flips_cause.desired_per_player_min | 6.16 | 6.63 | **6.40** |
| side_flips_cause.filter_per_player_min | 8.55 | 8.97 | **8.76** |
| side_flips_cause.limiter_per_player_min | 0.71 | 0.85 | **0.78** |
| side_flips_cause.sampler_per_player_min | 0.80 | 0.79 | **0.79** |
| side_flips_per_player_min | 16.21 | 17.25 | **16.73** |
| side_flips_schmitt_per_player_min | 36.19 | 36.61 | **36.40** |
| side_flips_speed_ge3_per_player_min | 18.21 | 19.16 | **18.69** |
| side_flips_speed_lt3_per_player_min | 9.57 | 10.93 | **10.25** |
| speed_oscillation_pct | 3.64 | 3.70 | **3.67** |
| turn_rate_mean_deg_per_s | 81.80 | 81.26 | **81.53** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.15 | 0.15 | **0.15** |
| any.depth_mean_m | 0.07 | 0.07 | **0.07** |
| any.events_per_min | 0.13 | 0.13 | **0.13** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.20 | 0.20 | **0.20** |
| any.ticks_per_min | 0.23 | 0.23 | **0.23** |
| correction_vel_corrected_p50_mps | 0.33 | 0.33 | **0.33** |
| correction_vel_corrected_p99_mps | 12.75 | 12.17 | **12.46** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 13.80 | 13.70 | **13.75** |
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
| teammate.events_per_min | 0.07 | 0.07 | **0.07** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.13 | 0.07 | **0.10** |
| teammate.ticks_per_min | 0.13 | 0.10 | **0.12** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 14.67 | 14.67 | **14.67** |
| depth.mean_cm | 10.29 | 10.29 | **10.29** |
| depth.restart_onset_episodes_per_10min | 1.33 | 1.33 | **1.33** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1.00 | 1.00 | **1.00** |
| depth.ticks_gt5cm_per_10min | 1.67 | 1.67 | **1.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 38.21 | 40.53 | **39.37** |
| dual_chaser_pct_of_loose | 15.29 | 18.25 | **16.77** |
| dual_chaser_ticks_per_min | 347.3 | 413.6 | **380.5** |
| engagers3_pct_of_carrier_ticks | 0 | 0.02 | **0.01** |
| engagers3_ticks_per_min | 0 | 0.13 | **0.07** |
| mark_steal_per_defender_min | 0.11 | 0.07 | **0.09** |
| max_simultaneous_chasers | 4 | 4.67 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 25 | 25 | **25** |
| headers_clear | 1 | 0.67 | **0.83** |
| headers_pass | 23.33 | 22.67 | **23** |
| headers_shot | 0.67 | 1.67 | **1.17** |
| jumps_gk | 4 | 1.67 | **2.83** |
| jumps_outfield | 53.33 | 55.67 | **54.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.05 | 35.53 | 31-46 |
| width_m | 44.28 | 37.78 | 35-48 |
| stretch_m | 18.60 (outside) | 16.31 (outside) | 7-16 |
| nearest_mate_mean_m | 11.83 | 10.50 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.98 | 5.76 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 legendary vs world_class (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty world_class`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `154313796caf8940` | |
| 2 | `b479409c3589f026` | |
| 3 | `ec070847eb888a1d` | |

Match meta (mean over seeds): goals_total = 0.33, open_play_minutes = 10, open_play_pct_of_ticks = 97.88, shots_total = 4, ticks_simulated = 36778.3

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.67 | 1.67 | **1.67** |
| goals | 0.33 | 0 | **0.17** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 78.44 | 80.61 | **79.53** |
| possession_pct | 49.24 | 50.76 | **50** |
| shots | 1.67 | 2.33 | **2** |
| shots_on_target | 0.33 | 1 | **0.67** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 1.67 | 2.33 | **2** |
| goals_per_shot | 0.17 | 0 | **0.08** |
| mean_distance_m | 8.93 | 13.44 | **11.19** |
| outside_box_pct | 0 | 10 | **5** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 1.67 | 2.33 | **2** |
| sot_pct | 16.67 | 30 | **23.33** |
| xg | 0.41 | 0.55 | **0.48** |
| xg_per_10min | 0.41 | 0.55 | **0.48** |
| xg_per_shot | 0.24 | 0.30 | **0.27** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 170.3 | 189.7 | **180** |
| clearances_per_10min | 4 | 2.33 | **3.17** |
| completion.ground_pct | 88.86 | 87.97 | **88.42** |
| completion.lofted_pct | 32.03 | 35.87 | **33.95** |
| completion.switch_pct | 0 | 50 | **25** |
| completion.through_pct | 87.21 | 90.74 | **88.97** |
| completion_pct | 72.59 | 77.28 | **74.94** |
| forward_share_pct | 59.30 | 60.46 | **59.88** |
| ground_share_pct | 41.08 | 43.78 | **42.43** |
| intercepted_pct | 21.14 | 17.82 | **19.48** |
| lofted_share_pct | 27.61 | 22.15 | **24.88** |
| mean_length_m | 16.23 | 15.77 | **16.00** |
| restart_passes_per_10min | 8.33 | 8 | **8.17** |
| switch_share_pct | 0.98 | 0.54 | **0.76** |
| through_share_pct | 31.31 | 34.07 | **32.69** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 25.33 | 24 | **24.67** |
| interceptions_per_10min | 33.67 | 36 | **34.83** |
| tackle_attempts_per_10min | 27 | 22 | **24.50** |
| tackle_success_pct | 72.14 | 71.72 | **71.93** |
| tackles_won_per_10min | 19.33 | 15.67 | **17.50** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.31 | 0.36 | **0.34** |
| closing_down_median_s | 0.05 | 0.03 | **0.04** |
| closing_down_unpressed_pct | 56.78 | 52.56 | **54.67** |
| pressure_share_pct | 25.64 | 27.75 | **26.70** |
| receptions_per_10min | 205.3 | 185.3 | **195.3** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 1.75 | 0 | **0.88** |
| goals_within_10s_per_10min | 0.33 | 0 | **0.17** |
| high_turnovers_won_per_10min | 15.33 | 10.33 | **12.83** |
| shot_pct_of_high_turnovers | 5.89 | 5.56 | **5.72** |
| shots_within_10s_per_10min | 1 | 0.67 | **0.83** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.33 | 1.67 | **1** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.67 | 1.67 | **1.67** |
| fouls.challenge_per_10min | 1 | 1 | **1** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.67 | 0.67 | **0.67** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.67 | 1.67 | **1.67** |
| fouls_per_yellow | 4 | NaN | **4** |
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
| carrier_episodes_per_10min | 17 | 20.33 | **18.67** |
| controlled_player_episodes_per_10min | 101 | 103.3 | **102.2** |
| episodes_per_10min | 137.7 | 137.7 | **137.7** |
| initiated_per_10min | 72.67 | 65 | **68.83** |
| off_ball_episodes_per_10min | 100.3 | 100.3 | **100.3** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 87.50 | 100 | **93.75** |
| catches | 1.33 | 0.67 | **1** |
| claims_non_save | 0 | 0.33 | **0.17** |
| dive.count | 1.33 | 0.67 | **1** |
| dive.down_max_ticks | 29.33 | 0 | **14.67** |
| dive.down_mean_ticks | 42 | 0 | **21** |
| dive.duration_max_ticks | 41 | 9 | **25** |
| dive.duration_mean_ticks | 57.83 | 27 | **42.42** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0.67 | 0 | **0.33** |
| dive.in_goal_scored_pct | 0 | 0 | **0** |
| dive.live_ball_down.airborne_ticks_per_10min | 22 | 7.67 | **14.83** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 22 | 13 | **17.50** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 0 | 1 | **0.50** |
| dive.live_ball_down_ticks | 22 | 14 | **18** |
| dive.live_ball_down_ticks_per_10min | 22 | 14 | **18** |
| dive.per_10min | 1.33 | 0.67 | **1** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 117.8 | 39.50 | **78.67** |
| excursion_mean_s | 1.06 | 0.74 | **0.90** |
| excursions_gt1s_per_10min | 1 | 0.67 | **0.83** |
| gathers | 1.33 | 1 | **1.17** |
| goals_conceded | 0 | 0.33 | **0.17** |
| goals_conceded_gk_gt3m_off_line | 0 | 0.33 | **0.17** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.47 | 0.33 | **0.90** |
| hands.hold_mean_s | 1.83 | 0.49 | **1.16** |
| hands.holds | 1.33 | 0.67 | **1** |
| line_dist_at_conceded_shot_mean_m | 0 | 1.65 | **0.83** |
| line_dist_max_m | 7.70 | 6.93 | **7.32** |
| line_dist_mean_m | 4.56 | 4.63 | **4.60** |
| parries | 0.33 | 0 | **0.17** |
| parry_central_rest_pct | 0 | NaN | **0** |
| pct_outside_6yd | 0.59 | 0.45 | **0.52** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 3.67 | 2.67 | **3.17** |
| rush_per_10min | 3.67 | 2.67 | **3.17** |
| saves | 1.67 | 0.67 | **1.17** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 18.81 | 20.20 | **19.51** |
| attacking.anchor_dist_m.forward | 23.07 | 22.14 | **22.60** |
| attacking.anchor_dist_m.goalkeeper | 2.24 | 2.22 | **2.23** |
| attacking.anchor_dist_m.midfielder | 15.26 | 16.32 | **15.79** |
| attacking.anchor_dist_shape_m.defender | 16.57 | 16.17 | **16.37** |
| attacking.anchor_dist_shape_m.forward | 18.23 | 18.35 | **18.29** |
| attacking.anchor_dist_shape_m.midfielder | 9.84 | 11.18 | **10.51** |
| attacking.bbox_area_m2 | 1798.5 | 1758.8 | **1778.7** |
| attacking.bbox_depth_m | 40.11 | 38.30 | **39.21** |
| attacking.bbox_width_m | 43.90 | 44.79 | **44.34** |
| attacking.length_m | 40.11 | 38.30 | **39.21** |
| attacking.nearest_mate_mean_m | 11.97 | 11.67 | **11.82** |
| attacking.nearest_mate_p10_m | 6.07 | 5.51 | **5.79** |
| attacking.pct_of_open_play | 49.57 | 50.43 | **50** |
| attacking.stretch_m | 18.83 | 18.56 | **18.69** |
| attacking.width_m | 43.90 | 44.79 | **44.34** |
| defending.anchor_dist_m.defender | 17.96 | 19.17 | **18.57** |
| defending.anchor_dist_m.forward | 25.47 | 23.45 | **24.46** |
| defending.anchor_dist_m.goalkeeper | 2.55 | 2.50 | **2.52** |
| defending.anchor_dist_m.midfielder | 15.58 | 16.44 | **16.01** |
| defending.anchor_dist_shape_m.defender | 17.25 | 16.71 | **16.98** |
| defending.anchor_dist_shape_m.forward | 19.38 | 18.78 | **19.08** |
| defending.anchor_dist_shape_m.midfielder | 9.95 | 11.03 | **10.49** |
| defending.bbox_area_m2 | 1408.6 | 1391.2 | **1399.9** |
| defending.bbox_depth_m | 36.20 | 35.18 | **35.69** |
| defending.bbox_width_m | 37.59 | 37.94 | **37.77** |
| defending.length_m | 36.20 | 35.18 | **35.69** |
| defending.line_x_std_m | 5.21 | 5.14 | **5.17** |
| defending.line_x_variance_m2 | 46.13 | 46.18 | **46.16** |
| defending.nearest_mate_mean_m | 10.39 | 10.38 | **10.39** |
| defending.nearest_mate_p10_m | 5.33 | 5.65 | **5.49** |
| defending.pct_of_open_play | 50.43 | 49.57 | **50** |
| defending.pct_outfield_behind_ball | 70.78 | 72.34 | **71.56** |
| defending.stretch_m | 16.46 | 16.20 | **16.33** |
| defending.swarm2_pct | 2.92 | 1.75 | **2.33** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.59 | 37.94 | **37.77** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 31.67 | 38 | **34.83** |
| counterpress_pct | 67.76 | 65.05 | **66.40** |
| forward_recovery_speed_mps_0_5s | 7.13 | 6.97 | **7.05** |
| forward_sprint_share_0_5s | 68.37 | 65.17 | **66.77** |
| forward_sprint_share_0_5s_7mps | 60.03 | 57.51 | **58.77** |
| forwards_staying_high_mean | 1.34 | 1.49 | **1.42** |
| in_shape_at_turnover_pct | 64.87 | 53.57 | **59.22** |
| mid_recovery_speed_mps_0_5s | 6.24 | 6.28 | **6.26** |
| mid_sprint_share_0_5s | 57.20 | 56.70 | **56.95** |
| mid_sprint_share_0_5s_7mps | 45.33 | 44.93 | **45.13** |
| outfield_stamina_end_permille | 871.3 | 865.8 | **868.6** |
| pct_outfield_behind_ball_at_3s | 76.09 | 73.86 | **74.98** |
| pct_outfield_behind_ball_at_6s | 79.99 | 78.89 | **79.44** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 12.37 | 15.81 | **14.09** |
| time_to_shape_s | 0.74 | 1.03 | **0.89** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 18.46 | 24.62 | **21.54** |
| time_to_shape_static_s | 0.63 | 0.72 | **0.68** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 16.06 | 16.90 | **16.48** |
| cluster_pct | 5.76 | 9.19 | **7.47** |
| depth_m | 38.97 | 37.55 | **38.26** |
| forward_options_mean | 0.50 | 0.55 | **0.52** |
| nearest_option_dist_m | 13.37 | 12.82 | **13.09** |
| open_options_mean | 3.21 | 3.35 | **3.28** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 69.57 | 74.92 | **72.25** |
| passes_completed_tracked | 124.7 | 146 | **135.3** |
| release_pass_completed_pct | 18.80 | 38.73 | **28.77** |
| releases_per_10min | 7.33 | 6 | **6.67** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 0 | 0 | **0** |
| ticks_with_le1_option_pct | 27.81 | 25.29 | **26.55** |
| width_m | 43.35 | 43.96 | **43.66** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.56 | 10.52 | **10.54** |
| accel_gt10_pct | 37.73 | 37.44 | **37.59** |
| accel_mean_mps2 | 10.53 | 10.48 | **10.50** |
| class_time_pct.0 | 6.37 | 6.54 | **6.45** |
| class_time_pct.1 | 3.68 | 3.02 | **3.35** |
| class_time_pct.2 | 70.96 | 71.77 | **71.36** |
| class_time_pct.3 | 18.99 | 18.67 | **18.83** |
| dspeed_max_mps_per_tick | 7.05 | 6.62 | **6.84** |
| heading_change_p95_deg_per_tick_gt3mps | 3.86 | 3.83 | **3.84** |
| heading_change_pct.0_10 | 98.68 | 98.66 | **98.67** |
| heading_change_pct.10_45 | 1.31 | 1.34 | **1.32** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.68 | 6.96 | **6.82** |
| lateral_accel_mean_mps2 | 6.43 | 6.37 | **6.40** |
| reversals_per_player_min | 0.01 | 0.01 | **0.01** |
| side_flips_by_class.0_per_player_min | 97.82 | 100.3 | **99.08** |
| side_flips_by_class.0_share_pct | 36.55 | 37.84 | **37.20** |
| side_flips_by_class.1_per_player_min | 38.59 | 37.14 | **37.87** |
| side_flips_by_class.1_share_pct | 8.37 | 6.45 | **7.41** |
| side_flips_by_class.2_per_player_min | 10.73 | 10.82 | **10.78** |
| side_flips_by_class.2_share_pct | 44.72 | 44.64 | **44.68** |
| side_flips_by_class.3_per_player_min | 9.29 | 10.31 | **9.80** |
| side_flips_by_class.3_share_pct | 10.35 | 11.06 | **10.71** |
| side_flips_cause.desired_per_player_min | 6.21 | 6.70 | **6.45** |
| side_flips_cause.filter_per_player_min | 9.22 | 9.01 | **9.11** |
| side_flips_cause.limiter_per_player_min | 0.78 | 0.78 | **0.78** |
| side_flips_cause.sampler_per_player_min | 0.82 | 0.88 | **0.85** |
| side_flips_per_player_min | 17.03 | 17.37 | **17.20** |
| side_flips_schmitt_per_player_min | 37.41 | 37.20 | **37.31** |
| side_flips_speed_ge3_per_player_min | 18.72 | 19.15 | **18.94** |
| side_flips_speed_lt3_per_player_min | 10.89 | 10.81 | **10.85** |
| speed_oscillation_pct | 3.63 | 3.75 | **3.69** |
| turn_rate_mean_deg_per_s | 82.33 | 81.32 | **81.83** |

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
| correction_vel_corrected_p99_mps | 12.23 | 12.85 | **12.54** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 13.30 | 14.47 | **13.88** |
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
| cruise_over72_pct | 40.37 | 41.36 | **40.87** |
| dual_chaser_pct_of_loose | 15.50 | 16.94 | **16.22** |
| dual_chaser_ticks_per_min | 370.9 | 405.5 | **388.2** |
| engagers3_pct_of_carrier_ticks | 0.50 | 0.16 | **0.33** |
| engagers3_ticks_per_min | 3.33 | 0.97 | **2.15** |
| mark_steal_per_defender_min | 0.17 | 0.10 | **0.14** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 23.67 | 19 | **21.33** |
| headers_clear | 0.33 | 1.33 | **0.83** |
| headers_pass | 23.33 | 16.33 | **19.83** |
| headers_shot | 0 | 1.33 | **0.67** |
| jumps_gk | 1.33 | 1 | **1.17** |
| jumps_outfield | 51.33 | 50.33 | **50.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.21 | 35.69 | 31-46 |
| width_m | 44.34 | 37.77 | 35-48 |
| stretch_m | 18.69 (outside) | 16.33 (outside) | 7-16 |
| nearest_mate_mean_m | 11.82 | 10.39 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.79 | 5.49 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 world_class vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty world_class --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `9f4657c7ac559a1a` | |
| 2 | `66559c81c54e7f2c` | |
| 3 | `5c49a37ed722f23a` | |

Match meta (mean over seeds): goals_total = 2, open_play_minutes = 10.00, open_play_pct_of_ticks = 96.89, shots_total = 9, ticks_simulated = 37172.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1 | 1.33 | **1.17** |
| goals | 0.33 | 1.67 | **1** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 80.71 | 79.86 | **80.28** |
| possession_pct | 46.10 | 53.90 | **50** |
| shots | 3 | 6 | **4.50** |
| shots_on_target | 1.67 | 3.33 | **2.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 3 | 6 | **4.50** |
| goals_per_shot | 0.07 | 0.24 | **0.15** |
| mean_distance_m | 14.21 | 12.73 | **13.47** |
| outside_box_pct | 11.11 | 0 | **5.56** |
| penalties | 0 | 0 | **0** |
| per_10min | 3.00 | 6.00 | **4.50** |
| sot_pct | 64.44 | 51.19 | **57.82** |
| xg | 0.42 | 1.07 | **0.74** |
| xg_per_10min | 0.42 | 1.07 | **0.74** |
| xg_per_shot | 0.13 | 0.17 | **0.15** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 163.3 | 176.9 | **170.1** |
| clearances_per_10min | 4.33 | 1.33 | **2.83** |
| completion.ground_pct | 88.40 | 93.21 | **90.81** |
| completion.lofted_pct | 34.32 | 24.52 | **29.42** |
| completion.switch_pct | 100 | 0 | **50** |
| completion.through_pct | 90.79 | 88.05 | **89.42** |
| completion_pct | 76.71 | 75.79 | **76.25** |
| forward_share_pct | 64.27 | 59.54 | **61.90** |
| ground_share_pct | 46.14 | 45.18 | **45.66** |
| intercepted_pct | 19.60 | 20.94 | **20.27** |
| lofted_share_pct | 23.79 | 22.79 | **23.29** |
| mean_length_m | 15.96 | 16.15 | **16.06** |
| restart_passes_per_10min | 8.33 | 5.67 | **7.00** |
| switch_share_pct | 0.40 | 0.39 | **0.40** |
| through_share_pct | 30.07 | 32.03 | **31.05** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 24.99 | 20.33 | **22.66** |
| interceptions_per_10min | 36.99 | 31.99 | **34.49** |
| tackle_attempts_per_10min | 19.33 | 29.99 | **24.66** |
| tackle_success_pct | 65.58 | 75.82 | **70.70** |
| tackles_won_per_10min | 12.33 | 22.66 | **17.49** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.31 | **0.32** |
| closing_down_median_s | 0 | 0 | **0** |
| closing_down_unpressed_pct | 57.12 | 55.33 | **56.23** |
| pressure_share_pct | 27.08 | 28.37 | **27.73** |
| receptions_per_10min | 189.6 | 182.6 | **186.1** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 3.33 | 1.67 | **2.50** |
| goals_within_10s_per_10min | 0.33 | 0.33 | **0.33** |
| high_turnovers_won_per_10min | 9.66 | 15.33 | **12.50** |
| shot_pct_of_high_turnovers | 11.67 | 11.92 | **11.79** |
| shots_within_10s_per_10min | 1.33 | 2.00 | **1.67** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 1 | **0.83** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1 | 1.33 | **1.17** |
| fouls.challenge_per_10min | 0.67 | 0.67 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0.33 | **0.17** |
| fouls.impeding_per_10min | 0.33 | 0.33 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1 | 1.33 | **1.17** |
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
| carrier_episodes_per_10min | 21.33 | 18.99 | **20.16** |
| controlled_player_episodes_per_10min | 110.6 | 113.0 | **111.8** |
| episodes_per_10min | 150.6 | 150.6 | **150.6** |
| initiated_per_10min | 72.98 | 77.64 | **75.31** |
| off_ball_episodes_per_10min | 110.3 | 110.3 | **110.3** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 22.22 | 83.33 | **52.78** |
| catches | 0.67 | 1 | **0.83** |
| claims_non_save | 0 | 0.33 | **0.17** |
| dive.count | 4 | 2 | **3** |
| dive.down_max_ticks | 26.33 | 40.67 | **33.50** |
| dive.down_mean_ticks | 17.68 | 51.30 | **34.49** |
| dive.duration_max_ticks | 37 | 64 | **50.50** |
| dive.duration_mean_ticks | 27.72 | 78.90 | **53.31** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.67 | **0.33** |
| dive.in_goal_scored_pct | 18.89 | 0 | **9.44** |
| dive.live_ball_down.airborne_ticks_per_10min | 37.00 | 13.67 | **25.33** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 43.66 | 14 | **28.83** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 6.00 | 0.67 | **3.33** |
| dive.live_ball_down_ticks | 49.67 | 14.67 | **32.17** |
| dive.live_ball_down_ticks_per_10min | 49.66 | 14.67 | **32.16** |
| dive.per_10min | 4.00 | 2 | **3.00** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 55.88 | 152.9 | **104.4** |
| excursion_mean_s | 1.63 | 0.76 | **1.19** |
| excursions_gt1s_per_10min | 1.33 | 0 | **0.67** |
| gathers | 0.67 | 1.33 | **1** |
| goals_conceded | 1.67 | 0.33 | **1** |
| goals_conceded_gk_gt3m_off_line | 0.33 | 0.33 | **0.33** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.22 | 1.56 | **0.89** |
| hands.hold_mean_s | 0.59 | 1.40 | **0.99** |
| hands.holds | 0.67 | 1.33 | **1** |
| line_dist_at_conceded_shot_mean_m | 1.71 | 1.58 | **1.64** |
| line_dist_max_m | 7.80 | 7.43 | **7.62** |
| line_dist_mean_m | 4.49 | 4.60 | **4.54** |
| parries | 1.67 | 0.33 | **1** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.59 | 0.33 | **0.46** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 2.67 | 2.67 | **2.67** |
| rush_per_10min | 2.67 | 2.67 | **2.67** |
| saves | 2.67 | 1.33 | **2** |
| tips_over | 0.33 | 0 | **0.17** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.44 | 21.09 | **20.26** |
| attacking.anchor_dist_m.forward | 24.99 | 23.41 | **24.20** |
| attacking.anchor_dist_m.goalkeeper | 2.32 | 2.26 | **2.29** |
| attacking.anchor_dist_m.midfielder | 16.56 | 18.50 | **17.53** |
| attacking.anchor_dist_shape_m.defender | 17.14 | 16.19 | **16.67** |
| attacking.anchor_dist_shape_m.forward | 18.17 | 19.08 | **18.62** |
| attacking.anchor_dist_shape_m.midfielder | 10.30 | 12.75 | **11.53** |
| attacking.bbox_area_m2 | 1681.3 | 1786.1 | **1733.7** |
| attacking.bbox_depth_m | 38.26 | 39.09 | **38.67** |
| attacking.bbox_width_m | 42.75 | 44.40 | **43.58** |
| attacking.length_m | 38.26 | 39.09 | **38.67** |
| attacking.nearest_mate_mean_m | 11.42 | 11.75 | **11.59** |
| attacking.nearest_mate_p10_m | 5.81 | 5.78 | **5.79** |
| attacking.pct_of_open_play | 48.84 | 51.16 | **50** |
| attacking.stretch_m | 18.05 | 18.68 | **18.37** |
| attacking.width_m | 42.75 | 44.40 | **43.58** |
| defending.anchor_dist_m.defender | 18.10 | 19.55 | **18.82** |
| defending.anchor_dist_m.forward | 26.34 | 26.01 | **26.18** |
| defending.anchor_dist_m.goalkeeper | 2.47 | 2.46 | **2.46** |
| defending.anchor_dist_m.midfielder | 16.86 | 18.35 | **17.61** |
| defending.anchor_dist_shape_m.defender | 17.26 | 16.38 | **16.82** |
| defending.anchor_dist_shape_m.forward | 18.78 | 20.01 | **19.40** |
| defending.anchor_dist_shape_m.midfielder | 9.92 | 12.06 | **10.99** |
| defending.bbox_area_m2 | 1405.3 | 1492.7 | **1449.0** |
| defending.bbox_depth_m | 35.87 | 36.41 | **36.14** |
| defending.bbox_width_m | 37.81 | 38.97 | **38.39** |
| defending.length_m | 35.87 | 36.41 | **36.14** |
| defending.line_x_std_m | 5.20 | 5.34 | **5.27** |
| defending.line_x_variance_m2 | 46.96 | 48.61 | **47.79** |
| defending.nearest_mate_mean_m | 10.49 | 10.50 | **10.50** |
| defending.nearest_mate_p10_m | 5.61 | 5.35 | **5.48** |
| defending.pct_of_open_play | 51.16 | 48.84 | **50** |
| defending.pct_outfield_behind_ball | 69.12 | 69.87 | **69.50** |
| defending.stretch_m | 16.36 | 16.84 | **16.60** |
| defending.swarm2_pct | 3.82 | 2.09 | **2.96** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 37.81 | 38.97 | **38.39** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 34.66 | 30.32 | **32.49** |
| counterpress_pct | 65.29 | 66.53 | **65.91** |
| forward_recovery_speed_mps_0_5s | 6.89 | 6.98 | **6.93** |
| forward_sprint_share_0_5s | 65.48 | 66.27 | **65.87** |
| forward_sprint_share_0_5s_7mps | 56.23 | 57.80 | **57.01** |
| forwards_staying_high_mean | 1.54 | 1.55 | **1.55** |
| in_shape_at_turnover_pct | 62.19 | 59.05 | **60.62** |
| mid_recovery_speed_mps_0_5s | 6.28 | 6.18 | **6.23** |
| mid_sprint_share_0_5s | 56.97 | 55.07 | **56.02** |
| mid_sprint_share_0_5s_7mps | 44.69 | 44.11 | **44.40** |
| outfield_stamina_end_permille | 917.3 | 913.9 | **915.6** |
| pct_outfield_behind_ball_at_3s | 72.40 | 73.82 | **73.11** |
| pct_outfield_behind_ball_at_6s | 75.28 | 74.67 | **74.97** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 11.51 | 13.91 | **12.71** |
| time_to_shape_s | 0.58 | 0.88 | **0.73** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 17.34 | 22.06 | **19.70** |
| time_to_shape_static_s | 0.63 | 0.79 | **0.71** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 15.39 | 17.50 | **16.44** |
| cluster_pct | 6.77 | 7.60 | **7.19** |
| depth_m | 37.21 | 37.81 | **37.51** |
| forward_options_mean | 0.48 | 0.50 | **0.49** |
| nearest_option_dist_m | 13.07 | 13.26 | **13.16** |
| open_options_mean | 3.36 | 3.30 | **3.33** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 69.44 | 72.43 | **70.93** |
| passes_completed_tracked | 125.3 | 132.3 | **128.8** |
| release_pass_completed_pct | 30.95 | 27.78 | **29.37** |
| releases_per_10min | 3.67 | 5.00 | **4.33** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1 | 0.67 | **0.83** |
| ticks_with_le1_option_pct | 27.66 | 24.83 | **26.24** |
| width_m | 43.05 | 44.32 | **43.68** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.38 | 10.35 | **10.37** |
| accel_gt10_pct | 36.91 | 36.86 | **36.88** |
| accel_mean_mps2 | 10.34 | 10.33 | **10.33** |
| class_time_pct.0 | 6.31 | 6.71 | **6.51** |
| class_time_pct.1 | 3.32 | 3.14 | **3.23** |
| class_time_pct.2 | 71.40 | 70.35 | **70.88** |
| class_time_pct.3 | 18.96 | 19.80 | **19.38** |
| dspeed_max_mps_per_tick | 6.50 | 6.70 | **6.60** |
| heading_change_p95_deg_per_tick_gt3mps | 3.95 | 3.89 | **3.92** |
| heading_change_pct.0_10 | 98.58 | 98.65 | **98.62** |
| heading_change_pct.10_45 | 1.41 | 1.34 | **1.37** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0 | **0.00** |
| heading_sign_flips_per_player_min | 6.57 | 7.04 | **6.80** |
| lateral_accel_mean_mps2 | 6.43 | 6.44 | **6.44** |
| reversals_per_player_min | 0.00 | 0 | **0.00** |
| side_flips_by_class.0_per_player_min | 95.85 | 96.87 | **96.36** |
| side_flips_by_class.0_share_pct | 37.01 | 37.66 | **37.33** |
| side_flips_by_class.1_per_player_min | 34.24 | 37.56 | **35.90** |
| side_flips_by_class.1_share_pct | 6.94 | 6.81 | **6.87** |
| side_flips_by_class.2_per_player_min | 10.45 | 10.99 | **10.72** |
| side_flips_by_class.2_share_pct | 45.66 | 44.72 | **45.19** |
| side_flips_by_class.3_per_player_min | 9.00 | 9.52 | **9.26** |
| side_flips_by_class.3_share_pct | 10.40 | 10.81 | **10.61** |
| side_flips_cause.desired_per_player_min | 6.12 | 6.59 | **6.36** |
| side_flips_cause.filter_per_player_min | 8.52 | 8.85 | **8.69** |
| side_flips_cause.limiter_per_player_min | 0.88 | 0.91 | **0.90** |
| side_flips_cause.sampler_per_player_min | 0.81 | 0.94 | **0.87** |
| side_flips_per_player_min | 16.34 | 17.29 | **16.82** |
| side_flips_schmitt_per_player_min | 36.22 | 36.06 | **36.14** |
| side_flips_speed_ge3_per_player_min | 18.41 | 19.49 | **18.95** |
| side_flips_speed_lt3_per_player_min | 9.97 | 10.46 | **10.22** |
| speed_oscillation_pct | 3.70 | 3.71 | **3.70** |
| turn_rate_mean_deg_per_s | 83.75 | 82.14 | **82.94** |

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
| correction_vel_corrected_p50_mps | 0.32 | 0.32 | **0.32** |
| correction_vel_corrected_p99_mps | 12.73 | 11.44 | **12.09** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 15.25 | 14.57 | **14.91** |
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
| depth.mean_cm | 10.24 | 10.24 | **10.24** |
| depth.restart_onset_episodes_per_10min | 0.67 | 0.67 | **0.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 0.67 | 0.67 | **0.67** |
| depth.ticks_gt5cm_per_10min | 0.67 | 0.67 | **0.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 39.02 | 40.20 | **39.61** |
| dual_chaser_pct_of_loose | 15.92 | 17.30 | **16.61** |
| dual_chaser_ticks_per_min | 382.8 | 412.4 | **397.6** |
| engagers3_pct_of_carrier_ticks | 0.06 | 0.22 | **0.14** |
| engagers3_ticks_per_min | 0.40 | 1 | **0.70** |
| mark_steal_per_defender_min | 0.19 | 0.08 | **0.14** |
| max_simultaneous_chasers | 4.33 | 4 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 27.33 | 23.33 | **25.33** |
| headers_clear | 2 | 0 | **1** |
| headers_pass | 23.33 | 21.33 | **22.33** |
| headers_shot | 2 | 2 | **2** |
| jumps_gk | 3 | 2 | **2.50** |
| jumps_outfield | 61.67 | 57.33 | **59.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 38.67 | 36.14 | 31-46 |
| width_m | 43.58 | 38.39 | 35-48 |
| stretch_m | 18.37 (outside) | 16.60 (outside) | 7-16 |
| nearest_mate_mean_m | 11.59 | 10.50 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.79 | 5.48 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 legendary vs amateur (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty legendary --away-difficulty amateur`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `6cebeaa7c130dbd1` | |
| 2 | `3b0877134cfc11a1` | |
| 3 | `041039c212f377a6` | |

Match meta (mean over seeds): goals_total = 2.67, open_play_minutes = 10, open_play_pct_of_ticks = 96.33, shots_total = 10, ticks_simulated = 37371

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.67 | 0.67 | **1.17** |
| goals | 2 | 0.67 | **1.33** |
| offsides | 0.33 | 0 | **0.17** |
| passes_completed_pct | 78.59 | 84.04 | **81.31** |
| possession_pct | 42.30 | 57.70 | **50** |
| shots | 6.33 | 3.67 | **5** |
| shots_on_target | 3.33 | 1.67 | **2.50** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 6.33 | 3.67 | **5** |
| goals_per_shot | 0.33 | 0.13 | **0.23** |
| mean_distance_m | 12.48 | 14.65 | **13.56** |
| outside_box_pct | 6.67 | 22.22 | **14.44** |
| penalties | 0 | 0.33 | **0.17** |
| per_10min | 6.33 | 3.67 | **5** |
| sot_pct | 53.33 | 42.22 | **47.78** |
| xg | 1.15 | 0.88 | **1.02** |
| xg_per_10min | 1.15 | 0.88 | **1.02** |
| xg_per_shot | 0.18 | 0.23 | **0.20** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 161.3 | 132 | **146.7** |
| clearances_per_10min | 7.33 | 1.67 | **4.50** |
| completion.ground_pct | 91.93 | 88.53 | **90.23** |
| completion.lofted_pct | 39.30 | 40.04 | **39.67** |
| completion.switch_pct | 0 | 100 | **50** |
| completion.through_pct | 89.21 | 88.02 | **88.62** |
| completion_pct | 76.95 | 80.61 | **78.78** |
| forward_share_pct | 57.34 | 70.81 | **64.08** |
| ground_share_pct | 44.87 | 60.18 | **52.52** |
| intercepted_pct | 17.31 | 17.58 | **17.44** |
| lofted_share_pct | 26.84 | 15.68 | **21.26** |
| mean_length_m | 15.97 | 15.42 | **15.69** |
| restart_passes_per_10min | 5.67 | 8 | **6.83** |
| switch_share_pct | 0.40 | 0.71 | **0.55** |
| through_share_pct | 28.29 | 24.14 | **26.22** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 17.67 | 26.33 | **22** |
| interceptions_per_10min | 23 | 27.67 | **25.33** |
| tackle_attempts_per_10min | 42.33 | 7.33 | **24.83** |
| tackle_success_pct | 68.47 | 95.83 | **82.15** |
| tackles_won_per_10min | 28.67 | 7 | **17.83** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.40 | 0.26 | **0.33** |
| closing_down_median_s | 0.16 | 0 | **0.08** |
| closing_down_unpressed_pct | 49.10 | 55.86 | **52.48** |
| pressure_share_pct | 33.03 | 34.50 | **33.77** |
| receptions_per_10min | 153.3 | 175.7 | **164.5** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 20.20 | 0 | **10.10** |
| goals_within_10s_per_10min | 1.67 | 0 | **0.83** |
| high_turnovers_won_per_10min | 9.33 | 7.33 | **8.33** |
| shot_pct_of_high_turnovers | 37.88 | 10 | **23.94** |
| shots_within_10s_per_10min | 3.33 | 0.67 | **2** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 0.67 | 1 | **0.83** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.67 | 0.67 | **1.17** |
| fouls.challenge_per_10min | 1.33 | 0 | **0.67** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0.33 | 0 | **0.17** |
| fouls.impeding_per_10min | 0 | 0.67 | **0.33** |
| fouls.other_per_10min | 0 | 0 | **0** |
| fouls_per_10min | 1.67 | 0.67 | **1.17** |
| fouls_per_yellow | 4 | NaN | **4** |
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
| carrier_episodes_per_10min | 16.67 | 23 | **19.83** |
| controlled_player_episodes_per_10min | 101.7 | 108.7 | **105.2** |
| episodes_per_10min | 142.3 | 142.3 | **142.3** |
| initiated_per_10min | 78.33 | 64 | **71.17** |
| off_ball_episodes_per_10min | 102.7 | 102.7 | **102.7** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 0 | 58.33 | **29.17** |
| catches | 0 | 1.33 | **0.67** |
| claims_non_save | 1 | 0 | **0.50** |
| dive.count | 1 | 3.33 | **2.17** |
| dive.down_max_ticks | 15.67 | 38.33 | **27** |
| dive.down_mean_ticks | 20.25 | 19.46 | **19.85** |
| dive.duration_max_ticks | 18.33 | 53.33 | **35.83** |
| dive.duration_mean_ticks | 24.25 | 37.44 | **30.85** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0.33 | **0.17** |
| dive.in_goal_scored_pct | 16.67 | 23.33 | **20** |
| dive.live_ball_down.airborne_ticks_per_10min | 10 | 33 | **21.50** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 10.33 | 41.67 | **26** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 0.33 | 0.67 | **0.50** |
| dive.live_ball_down_ticks | 10.67 | 42.33 | **26.50** |
| dive.live_ball_down_ticks_per_10min | 10.67 | 42.33 | **26.50** |
| dive.per_10min | 1 | 3.33 | **2.17** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 56.25 | 71.27 | **63.76** |
| excursion_mean_s | 0.75 | 1.07 | **0.91** |
| excursions_gt1s_per_10min | 1.33 | 2 | **1.67** |
| gathers | 1 | 1.33 | **1.17** |
| goals_conceded | 0.67 | 2 | **1.33** |
| goals_conceded_gk_gt3m_off_line | 0.67 | 1.33 | **1** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 0.18 | 1.49 | **0.84** |
| hands.hold_mean_s | 0.55 | 1.68 | **1.11** |
| hands.holds | 0.33 | 1.33 | **0.83** |
| line_dist_at_conceded_shot_mean_m | 1.42 | 2.80 | **2.11** |
| line_dist_max_m | 7.62 | 7.50 | **7.56** |
| line_dist_mean_m | 4.56 | 4.53 | **4.55** |
| parries | 0.67 | 1 | **0.83** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.59 | 0.81 | **0.70** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 4 | 4 | **4** |
| rush_per_10min | 4 | 4 | **4** |
| saves | 0.67 | 2.33 | **1.50** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 19.41 | 19.06 | **19.23** |
| attacking.anchor_dist_m.forward | 20.25 | 23.09 | **21.67** |
| attacking.anchor_dist_m.goalkeeper | 2.23 | 2.26 | **2.25** |
| attacking.anchor_dist_m.midfielder | 16.77 | 16.96 | **16.86** |
| attacking.anchor_dist_shape_m.defender | 15.37 | 15.69 | **15.53** |
| attacking.anchor_dist_shape_m.forward | 15.12 | 17.30 | **16.21** |
| attacking.anchor_dist_shape_m.midfielder | 10.92 | 10.45 | **10.69** |
| attacking.bbox_area_m2 | 1868.3 | 1808.7 | **1838.5** |
| attacking.bbox_depth_m | 41.57 | 39.29 | **40.43** |
| attacking.bbox_width_m | 43.96 | 44.35 | **44.16** |
| attacking.length_m | 41.57 | 39.29 | **40.43** |
| attacking.nearest_mate_mean_m | 12.13 | 11.58 | **11.86** |
| attacking.nearest_mate_p10_m | 6.20 | 5.62 | **5.91** |
| attacking.pct_of_open_play | 47.94 | 52.06 | **50** |
| attacking.stretch_m | 19.18 | 18.67 | **18.92** |
| attacking.width_m | 43.96 | 44.35 | **44.16** |
| defending.anchor_dist_m.defender | 17.93 | 17.45 | **17.69** |
| defending.anchor_dist_m.forward | 23.71 | 25.60 | **24.66** |
| defending.anchor_dist_m.goalkeeper | 2.52 | 2.53 | **2.53** |
| defending.anchor_dist_m.midfielder | 16.85 | 16.84 | **16.85** |
| defending.anchor_dist_shape_m.defender | 15.95 | 16.14 | **16.05** |
| defending.anchor_dist_shape_m.forward | 16.38 | 18.69 | **17.53** |
| defending.anchor_dist_shape_m.midfielder | 10.55 | 9.78 | **10.17** |
| defending.bbox_area_m2 | 1534.9 | 1341.6 | **1438.2** |
| defending.bbox_depth_m | 37.99 | 34.48 | **36.24** |
| defending.bbox_width_m | 38.65 | 37.27 | **37.96** |
| defending.length_m | 37.99 | 34.48 | **36.24** |
| defending.line_x_std_m | 5.69 | 4.68 | **5.18** |
| defending.line_x_variance_m2 | 57.65 | 41.45 | **49.55** |
| defending.nearest_mate_mean_m | 11.03 | 10.12 | **10.58** |
| defending.nearest_mate_p10_m | 5.64 | 5.46 | **5.55** |
| defending.pct_of_open_play | 52.06 | 47.94 | **50** |
| defending.pct_outfield_behind_ball | 70.54 | 71.26 | **70.90** |
| defending.stretch_m | 17.17 | 15.88 | **16.53** |
| defending.swarm2_pct | 6.81 | 0.24 | **3.52** |
| defending.swarm3_pct | 0.02 | 0 | **0.01** |
| defending.width_m | 38.65 | 37.27 | **37.96** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 17.33 | 34 | **25.67** |
| counterpress_pct | 59.03 | 44.22 | **51.62** |
| forward_recovery_speed_mps_0_5s | 6.73 | 6.92 | **6.82** |
| forward_sprint_share_0_5s | 62.34 | 65.33 | **63.84** |
| forward_sprint_share_0_5s_7mps | 55.46 | 56.89 | **56.17** |
| forwards_staying_high_mean | 1.31 | 1.44 | **1.38** |
| in_shape_at_turnover_pct | 59.23 | 61.17 | **60.20** |
| mid_recovery_speed_mps_0_5s | 5.93 | 6.33 | **6.13** |
| mid_sprint_share_0_5s | 51.40 | 57.86 | **54.63** |
| mid_sprint_share_0_5s_7mps | 40.60 | 46.00 | **43.30** |
| outfield_stamina_end_permille | 904.6 | 904.0 | **904.3** |
| pct_outfield_behind_ball_at_3s | 78.89 | 73.07 | **75.98** |
| pct_outfield_behind_ball_at_6s | 82.33 | 77.61 | **79.97** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 15.28 | 8.86 | **12.07** |
| time_to_shape_s | 0.99 | 0.89 | **0.94** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 24.77 | 17.60 | **21.19** |
| time_to_shape_static_s | 0.75 | 0.60 | **0.68** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 14.65 | 19.74 | **17.20** |
| cluster_pct | 4.71 | 3.73 | **4.22** |
| depth_m | 41.03 | 39.94 | **40.48** |
| forward_options_mean | 0.61 | 0.53 | **0.57** |
| nearest_option_dist_m | 13.07 | 13.16 | **13.11** |
| open_options_mean | 2.94 | 2.91 | **2.92** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 71.95 | 65.58 | **68.76** |
| passes_completed_tracked | 126.3 | 105.7 | **116** |
| release_pass_completed_pct | 57.78 | 75 | **66.39** |
| releases_per_10min | 4 | 1.33 | **2.67** |
| run_abandon_per_10min | 0 | 0 | **0** |
| runs_in_behind_per_10min | 1.33 | 0 | **0.67** |
| ticks_with_le1_option_pct | 33.06 | 33.17 | **33.11** |
| width_m | 43.10 | 45.40 | **44.25** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 10.23 | 10.04 | **10.13** |
| accel_gt10_pct | 36.07 | 35.09 | **35.58** |
| accel_mean_mps2 | 10.21 | 9.99 | **10.10** |
| class_time_pct.0 | 5.78 | 6.32 | **6.05** |
| class_time_pct.1 | 4.05 | 2.95 | **3.50** |
| class_time_pct.2 | 68.24 | 71.10 | **69.67** |
| class_time_pct.3 | 21.94 | 19.62 | **20.78** |
| dspeed_max_mps_per_tick | 6.93 | 6.56 | **6.75** |
| heading_change_p95_deg_per_tick_gt3mps | 3.83 | 3.75 | **3.79** |
| heading_change_pct.0_10 | 98.52 | 98.65 | **98.59** |
| heading_change_pct.10_45 | 1.47 | 1.34 | **1.41** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 6.26 | 5.61 | **5.94** |
| lateral_accel_mean_mps2 | 6.10 | 6.06 | **6.08** |
| reversals_per_player_min | 0.01 | 0.00 | **0.01** |
| side_flips_by_class.0_per_player_min | 104.0 | 82.12 | **93.04** |
| side_flips_by_class.0_share_pct | 37.29 | 36.25 | **36.77** |
| side_flips_by_class.1_per_player_min | 28.65 | 33.65 | **31.15** |
| side_flips_by_class.1_share_pct | 7.21 | 6.95 | **7.08** |
| side_flips_by_class.2_per_player_min | 10.38 | 9.12 | **9.75** |
| side_flips_by_class.2_share_pct | 43.99 | 45.27 | **44.63** |
| side_flips_by_class.3_per_player_min | 8.46 | 8.45 | **8.45** |
| side_flips_by_class.3_share_pct | 11.51 | 11.52 | **11.52** |
| side_flips_cause.desired_per_player_min | 6.02 | 5.37 | **5.70** |
| side_flips_cause.filter_per_player_min | 8.18 | 7.71 | **7.94** |
| side_flips_cause.limiter_per_player_min | 0.80 | 0.65 | **0.72** |
| side_flips_cause.sampler_per_player_min | 1.10 | 0.60 | **0.85** |
| side_flips_per_player_min | 16.10 | 14.33 | **15.21** |
| side_flips_schmitt_per_player_min | 34.15 | 33.46 | **33.80** |
| side_flips_speed_ge3_per_player_min | 18.82 | 16.30 | **17.56** |
| side_flips_speed_lt3_per_player_min | 8.73 | 8.50 | **8.61** |
| speed_oscillation_pct | 3.56 | 3.59 | **3.57** |
| turn_rate_mean_deg_per_s | 82.84 | 80.58 | **81.71** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.15 | 0.15 | **0.15** |
| any.depth_mean_m | 0.07 | 0.07 | **0.07** |
| any.events_per_min | 0.17 | 0.17 | **0.17** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.20 | 0.20 | **0.20** |
| any.ticks_per_min | 0.27 | 0.27 | **0.27** |
| correction_vel_corrected_p50_mps | 0.36 | 0.37 | **0.37** |
| correction_vel_corrected_p99_mps | 11.31 | 12.31 | **11.81** |
| correction_vel_corrected_pct | 0.05 | 0.05 | **0.05** |
| correction_vel_max_mps | 12.74 | 14.89 | **13.82** |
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
| teammate.events_per_min | 0.10 | 0.07 | **0.08** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.13 | 0.07 | **0.10** |
| teammate.ticks_per_min | 0.17 | 0.10 | **0.13** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 14.67 | 14.67 | **14.67** |
| depth.mean_cm | 10.33 | 10.33 | **10.33** |
| depth.restart_onset_episodes_per_10min | 1.67 | 1.67 | **1.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 1.33 | 1.33 | **1.33** |
| depth.ticks_gt5cm_per_10min | 1.67 | 1.67 | **1.67** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 36.97 | 37.36 | **37.16** |
| dual_chaser_pct_of_loose | 14.48 | 18.10 | **16.29** |
| dual_chaser_ticks_per_min | 339.2 | 424.1 | **381.7** |
| engagers3_pct_of_carrier_ticks | 0.28 | 0.27 | **0.28** |
| engagers3_ticks_per_min | 2.13 | 1.33 | **1.73** |
| mark_steal_per_defender_min | 0.14 | 0.14 | **0.14** |
| max_simultaneous_chasers | 4.67 | 4 | **4.33** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 22.33 | 18 | **20.17** |
| headers_clear | 0.33 | 1 | **0.67** |
| headers_pass | 20 | 16.33 | **18.17** |
| headers_shot | 2 | 0.67 | **1.33** |
| jumps_gk | 0.33 | 3 | **1.67** |
| jumps_outfield | 42 | 43 | **42.50** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 40.43 | 36.24 | 31-46 |
| width_m | 44.16 | 37.96 | 35-48 |
| stretch_m | 18.92 (outside) | 16.53 (outside) | 7-16 |
| nearest_mate_mean_m | 11.86 | 10.58 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.91 | 5.55 | none published (in-possession mean near 9-10 m, estimate) |

Envelope: peer-reviewed 11v11 ranges (length 31-46 m, width 35-48 m, stretch index 7-16 m) quoted in the research report; the report's tighter targets are 31-36 / 35-40 / 7-10 m out of possession and 40-46 / 42-48 / 12-16 m in possession (estimates).

## 11v11 amateur vs legendary (10 min x 3 seeds from 1)

Command: `psfc-replay analyze --format 11v11 --seeds 3 --seed-base 1 --minutes 10 --home-difficulty amateur --away-difficulty legendary`

Gameplay version: `0.1.0-5v5`

| seed | final state_hash | score (H-A) |
|---|---|---|
| 1 | `73a92b48c248d53d` | |
| 2 | `657d38d947198b15` | |
| 3 | `a7a1fa294e0909dd` | |

Match meta (mean over seeds): goals_total = 1.33, open_play_minutes = 10, open_play_pct_of_ticks = 97.12, shots_total = 9, ticks_simulated = 37078.7

### Match

| metric | home | away | teams mean |
|---|---:|---:|---:|
| fouls | 1.33 | 1.67 | **1.50** |
| goals | 0 | 1.33 | **0.67** |
| offsides | 0 | 0 | **0** |
| passes_completed_pct | 85.21 | 80.21 | **82.71** |
| possession_pct | 52.26 | 47.74 | **50** |
| shots | 2.33 | 6.67 | **4.50** |
| shots_on_target | 0.67 | 3 | **1.83** |

### Shooting and xG

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count | 2.33 | 6.67 | **4.50** |
| goals_per_shot | 0 | 0.12 | **0.06** |
| mean_distance_m | 14.93 | 11.28 | **13.10** |
| outside_box_pct | 45 | 4.76 | **24.88** |
| penalties | 0 | 0 | **0** |
| per_10min | 2.33 | 6.67 | **4.50** |
| sot_pct | 20 | 32.47 | **26.23** |
| xg | 0.35 | 1.19 | **0.77** |
| xg_per_10min | 0.35 | 1.19 | **0.77** |
| xg_per_shot | 0.15 | 0.19 | **0.17** |

### Pass mix and completion

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attempts_per_10min | 124 | 153.3 | **138.7** |
| clearances_per_10min | 3 | 3 | **3** |
| completion.ground_pct | 88.52 | 90.36 | **89.44** |
| completion.lofted_pct | 36.58 | 45.36 | **40.97** |
| completion.switch_pct | NaN | 100 | **100** |
| completion.through_pct | 81.57 | 91.29 | **86.43** |
| completion_pct | 79.30 | 79.17 | **79.24** |
| forward_share_pct | 71.45 | 56.06 | **63.75** |
| ground_share_pct | 58.69 | 49.08 | **53.89** |
| intercepted_pct | 18.90 | 15.17 | **17.03** |
| lofted_share_pct | 14.23 | 25.10 | **19.67** |
| mean_length_m | 15.04 | 15.97 | **15.51** |
| restart_passes_per_10min | 10 | 5.67 | **7.83** |
| switch_share_pct | 0 | 0.18 | **0.09** |
| through_share_pct | 27.08 | 25.81 | **26.44** |

### Defending: tackles and interceptions

| metric | home | away | teams mean |
|---|---:|---:|---:|
| interception_events_per_10min | 19.33 | 17.33 | **18.33** |
| interceptions_per_10min | 23.33 | 23.33 | **23.33** |
| tackle_attempts_per_10min | 7 | 21.67 | **14.33** |
| tackle_success_pct | 90.30 | 76.04 | **83.17** |
| tackles_won_per_10min | 6.33 | 16.33 | **11.33** |

### Closing down and pressure

| metric | home | away | teams mean |
|---|---:|---:|---:|
| closing_down_mean_s | 0.32 | 0.36 | **0.34** |
| closing_down_median_s | 0 | 0.12 | **0.06** |
| closing_down_unpressed_pct | 56.82 | 47.17 | **51.99** |
| pressure_share_pct | 26.51 | 28.95 | **27.73** |
| receptions_per_10min | 163 | 140.7 | **151.8** |

### Punishing errors

| metric | home | away | teams mean |
|---|---:|---:|---:|
| goal_pct_of_high_turnovers | 0 | 6.67 | **3.33** |
| goals_within_10s_per_10min | 0 | 1 | **0.50** |
| high_turnovers_won_per_10min | 3.33 | 11.33 | **7.33** |
| shot_pct_of_high_turnovers | 6.67 | 27.41 | **17.04** |
| shots_within_10s_per_10min | 0.33 | 3.67 | **2** |

### Referee events

| metric | home | away | teams mean |
|---|---:|---:|---:|
| advantages_played | 1 | 1.33 | **1.17** |
| blue_cards | 0 | 0 | **0** |
| fouls | 1.33 | 1.67 | **1.50** |
| fouls.challenge_per_10min | 1 | 1.67 | **1.33** |
| fouls.double_touch_per_10min | 0 | 0 | **0** |
| fouls.holding_pushing_per_10min | 0 | 0 | **0** |
| fouls.impeding_per_10min | 0.33 | 0 | **0.17** |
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
| carrier_episodes_per_10min | 15 | 10 | **12.50** |
| controlled_player_episodes_per_10min | 89.33 | 84.33 | **86.83** |
| episodes_per_10min | 125 | 125 | **125** |
| initiated_per_10min | 58.67 | 66.33 | **62.50** |
| off_ball_episodes_per_10min | 100 | 100 | **100** |

### Goalkeeper

| metric | home | away | teams mean |
|---|---:|---:|---:|
| catch_share_pct | 58.33 | 50 | **54.17** |
| catches | 1.33 | 0.33 | **0.83** |
| claims_non_save | 0 | 0.33 | **0.17** |
| dive.count | 3.33 | 1.33 | **2.33** |
| dive.down_max_ticks | 28.33 | 24 | **26.17** |
| dive.down_mean_ticks | 14.75 | 31 | **22.88** |
| dive.duration_max_ticks | 43 | 32 | **37.50** |
| dive.duration_mean_ticks | 22.63 | 41.67 | **32.15** |
| dive.frozen_ticks | 0 | 0 | **0** |
| dive.frozen_ticks_per_10min | 0 | 0 | **0** |
| dive.gt90_count | 0 | 0 | **0** |
| dive.in_goal_scored_pct | 0 | 0 | **0** |
| dive.live_ball_down.airborne_ticks_per_10min | 36.33 | 9 | **22.67** |
| dive.live_ball_down.dead_ball_ticks_per_10min | 39.33 | 9.67 | **24.50** |
| dive.live_ball_down.gather_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.redive_ticks_per_10min | 0 | 0 | **0** |
| dive.live_ball_down.scramble_ticks_per_10min | 2.33 | 1.67 | **2** |
| dive.live_ball_down_ticks | 41.67 | 11.33 | **26.50** |
| dive.live_ball_down_ticks_per_10min | 41.67 | 11.33 | **26.50** |
| dive.per_10min | 3.33 | 1.33 | **2.33** |
| dive.reset_by_kickoff_pct | 0 | 0 | **0** |
| dive.to_normal_mean_ticks | 39.77 | 79.33 | **59.55** |
| excursion_mean_s | 0.66 | 0.93 | **0.79** |
| excursions_gt1s_per_10min | 0.67 | 0.67 | **0.67** |
| gathers | 1 | 0.67 | **0.83** |
| goals_conceded | 1.33 | 0 | **0.67** |
| goals_conceded_gk_gt3m_off_line | 1 | 0 | **0.50** |
| goals_conceded_no_shot_found | 0 | 0 | **0** |
| hands.gt6s_count | 0 | 0 | **0** |
| hands.gt8s_count | 0 | 0 | **0** |
| hands.hold_max_s | 1.52 | 0.16 | **0.84** |
| hands.hold_mean_s | 1.52 | 0.48 | **1.00** |
| hands.holds | 1 | 0.33 | **0.67** |
| line_dist_at_conceded_shot_mean_m | 1.17 | 0 | **0.58** |
| line_dist_max_m | 6.98 | 7.30 | **7.14** |
| line_dist_mean_m | 4.35 | 4.59 | **4.47** |
| parries | 1.67 | 0.67 | **1.17** |
| parry_central_rest_pct | 0 | 0 | **0** |
| pct_outside_6yd | 0.31 | 0.28 | **0.30** |
| pct_outside_box | 0 | 0 | **0** |
| rebound_goals_conceded | 0 | 0 | **0** |
| rush_count | 2.67 | 1.67 | **2.17** |
| rush_per_10min | 2.67 | 1.67 | **2.17** |
| saves | 3 | 1 | **2** |
| tips_over | 0 | 0 | **0** |

### Defence and shape

| metric | home | away | teams mean |
|---|---:|---:|---:|
| attacking.anchor_dist_m.defender | 17.83 | 20.94 | **19.38** |
| attacking.anchor_dist_m.forward | 26.69 | 25.11 | **25.90** |
| attacking.anchor_dist_m.goalkeeper | 2.20 | 2.43 | **2.31** |
| attacking.anchor_dist_m.midfielder | 17.57 | 20.11 | **18.84** |
| attacking.anchor_dist_shape_m.defender | 15.71 | 16.53 | **16.12** |
| attacking.anchor_dist_shape_m.forward | 19.64 | 18.65 | **19.15** |
| attacking.anchor_dist_shape_m.midfielder | 10.33 | 13.58 | **11.96** |
| attacking.bbox_area_m2 | 1782.2 | 1751.8 | **1767.0** |
| attacking.bbox_depth_m | 39.71 | 38.67 | **39.19** |
| attacking.bbox_width_m | 43.41 | 43.36 | **43.39** |
| attacking.length_m | 39.71 | 38.67 | **39.19** |
| attacking.nearest_mate_mean_m | 11.57 | 11.64 | **11.61** |
| attacking.nearest_mate_p10_m | 5.47 | 5.97 | **5.72** |
| attacking.pct_of_open_play | 44.18 | 55.82 | **50** |
| attacking.stretch_m | 18.57 | 18.44 | **18.50** |
| attacking.width_m | 43.41 | 43.36 | **43.39** |
| defending.anchor_dist_m.defender | 18.16 | 20.66 | **19.41** |
| defending.anchor_dist_m.forward | 29.59 | 23.91 | **26.75** |
| defending.anchor_dist_m.goalkeeper | 2.54 | 2.48 | **2.51** |
| defending.anchor_dist_m.midfielder | 17.84 | 18.27 | **18.06** |
| defending.anchor_dist_shape_m.defender | 16.39 | 16.35 | **16.37** |
| defending.anchor_dist_shape_m.forward | 21.18 | 17.92 | **19.55** |
| defending.anchor_dist_shape_m.midfielder | 9.69 | 12.37 | **11.03** |
| defending.bbox_area_m2 | 1502.0 | 1525.9 | **1514.0** |
| defending.bbox_depth_m | 37.18 | 37.11 | **37.14** |
| defending.bbox_width_m | 38.45 | 38.89 | **38.67** |
| defending.length_m | 37.18 | 37.11 | **37.14** |
| defending.line_x_std_m | 6.14 | 5.57 | **5.86** |
| defending.line_x_variance_m2 | 67.68 | 57.31 | **62.50** |
| defending.nearest_mate_mean_m | 10.46 | 10.96 | **10.71** |
| defending.nearest_mate_p10_m | 5.41 | 5.54 | **5.48** |
| defending.pct_of_open_play | 55.82 | 44.18 | **50** |
| defending.pct_outfield_behind_ball | 69.12 | 73.58 | **71.35** |
| defending.stretch_m | 16.88 | 17.07 | **16.97** |
| defending.swarm2_pct | 0.11 | 3.73 | **1.92** |
| defending.swarm3_pct | 0 | 0 | **0** |
| defending.width_m | 38.45 | 38.89 | **38.67** |

### Defensive transition

| metric | home | away | teams mean |
|---|---:|---:|---:|
| count_per_10min | 30.33 | 14 | **22.17** |
| counterpress_pct | 36.50 | 70.24 | **53.37** |
| forward_recovery_speed_mps_0_5s | 6.74 | 6.91 | **6.82** |
| forward_sprint_share_0_5s | 63.72 | 65.12 | **64.42** |
| forward_sprint_share_0_5s_7mps | 54.31 | 56.94 | **55.62** |
| forwards_staying_high_mean | 1.54 | 0.46 | **1.00** |
| in_shape_at_turnover_pct | 45.50 | 69.29 | **57.39** |
| mid_recovery_speed_mps_0_5s | 6.25 | 5.87 | **6.06** |
| mid_sprint_share_0_5s | 56.68 | 48.13 | **52.40** |
| mid_sprint_share_0_5s_7mps | 43.97 | 38.51 | **41.24** |
| outfield_stamina_end_permille | 921.9 | 915.4 | **918.6** |
| pct_outfield_behind_ball_at_3s | 74.28 | 79.31 | **76.80** |
| pct_outfield_behind_ball_at_6s | 73.11 | 94.92 | **84.01** |
| time_to_shape_capped_pct | 0 | 0 | **0** |
| time_to_shape_excluded_pct | 9.23 | 14.88 | **12.06** |
| time_to_shape_s | 1.00 | 0.66 | **0.83** |
| time_to_shape_static_capped_pct | 0 | 0 | **0** |
| time_to_shape_static_excluded_pct | 23.69 | 19.64 | **21.67** |
| time_to_shape_static_s | 0.79 | 0.65 | **0.72** |

### Attacking support

| metric | home | away | teams mean |
|---|---:|---:|---:|
| carrier_pct_of_open_play | 15.39 | 14.38 | **14.88** |
| cluster_pct | 4.01 | 5.00 | **4.51** |
| depth_m | 40.27 | 39.34 | **39.80** |
| forward_options_mean | 0.71 | 0.58 | **0.65** |
| nearest_option_dist_m | 12.58 | 13.13 | **12.85** |
| open_options_mean | 3.34 | 3.32 | **3.33** |
| open_options_p10 | 0 | 0 | **0** |
| pass_target_open_pct | 66.36 | 69.35 | **67.85** |
| passes_completed_tracked | 99 | 120.7 | **109.8** |
| release_pass_completed_pct | 33.33 | 36.94 | **35.14** |
| releases_per_10min | 2.33 | 6.67 | **4.50** |
| run_abandon_per_10min | 0.33 | 0 | **0.17** |
| runs_in_behind_per_10min | 1.33 | 1.33 | **1.33** |
| ticks_with_le1_option_pct | 25.42 | 25.32 | **25.37** |
| width_m | 43.97 | 45.38 | **44.67** |

### Movement smoothness

| metric | home | away | teams mean |
|---|---:|---:|---:|
| accel_from_pos_mean_mps2 | 9.39 | 9.32 | **9.36** |
| accel_gt10_pct | 32.97 | 32.76 | **32.87** |
| accel_mean_mps2 | 9.36 | 9.30 | **9.33** |
| class_time_pct.0 | 6.51 | 6.32 | **6.42** |
| class_time_pct.1 | 2.72 | 3.19 | **2.95** |
| class_time_pct.2 | 65.80 | 66.76 | **66.28** |
| class_time_pct.3 | 24.97 | 23.73 | **24.35** |
| dspeed_max_mps_per_tick | 6.61 | 6.99 | **6.80** |
| heading_change_p95_deg_per_tick_gt3mps | 4.00 | 4.00 | **4.00** |
| heading_change_pct.0_10 | 98.66 | 98.62 | **98.64** |
| heading_change_pct.10_45 | 1.33 | 1.37 | **1.35** |
| heading_change_pct.45_90 | 0.01 | 0.01 | **0.01** |
| heading_change_pct.gt90 | 0.00 | 0.00 | **0.00** |
| heading_sign_flips_per_player_min | 5.14 | 5.65 | **5.39** |
| lateral_accel_mean_mps2 | 6.54 | 6.54 | **6.54** |
| reversals_per_player_min | 0.00 | 0.02 | **0.01** |
| side_flips_by_class.0_per_player_min | 70.92 | 87.32 | **79.12** |
| side_flips_by_class.0_share_pct | 34.49 | 38.47 | **36.48** |
| side_flips_by_class.1_per_player_min | 30.83 | 28.71 | **29.77** |
| side_flips_by_class.1_share_pct | 6.42 | 6.50 | **6.46** |
| side_flips_by_class.2_per_player_min | 9.34 | 9.12 | **9.23** |
| side_flips_by_class.2_share_pct | 47.21 | 43.70 | **45.46** |
| side_flips_by_class.3_per_player_min | 7.07 | 6.86 | **6.97** |
| side_flips_by_class.3_share_pct | 11.88 | 11.32 | **11.60** |
| side_flips_cause.desired_per_player_min | 5.02 | 5.42 | **5.22** |
| side_flips_cause.filter_per_player_min | 6.79 | 7.02 | **6.91** |
| side_flips_cause.limiter_per_player_min | 0.68 | 0.82 | **0.75** |
| side_flips_cause.sampler_per_player_min | 0.65 | 0.77 | **0.71** |
| side_flips_per_player_min | 13.14 | 14.03 | **13.58** |
| side_flips_schmitt_per_player_min | 30.26 | 30.17 | **30.21** |
| side_flips_speed_ge3_per_player_min | 16.43 | 18.43 | **17.43** |
| side_flips_speed_lt3_per_player_min | 7.23 | 6.27 | **6.75** |
| speed_oscillation_pct | 3.89 | 3.64 | **3.76** |
| turn_rate_mean_deg_per_s | 85.52 | 85.40 | **85.46** |

### Collisions and push-out

| metric | home | away | teams mean |
|---|---:|---:|---:|
| any.depth_max_m | 0.15 | 0.15 | **0.15** |
| any.depth_mean_m | 0.07 | 0.07 | **0.07** |
| any.events_per_min | 0.27 | 0.27 | **0.27** |
| any.stuck_mean_ticks | 0 | 0 | **0** |
| any.stuck_pairs | 0 | 0 | **0** |
| any.ticks_gt1cm_per_min | 0.33 | 0.33 | **0.33** |
| any.ticks_per_min | 0.37 | 0.37 | **0.37** |
| correction_vel_corrected_p50_mps | 0.33 | 0.32 | **0.32** |
| correction_vel_corrected_p99_mps | 11.76 | 10.98 | **11.37** |
| correction_vel_corrected_pct | 0.06 | 0.06 | **0.06** |
| correction_vel_max_mps | 14.44 | 12.30 | **13.37** |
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
| teammate.depth_mean_m | 0.05 | 0.07 | **0.06** |
| teammate.events_per_min | 0.07 | 0.20 | **0.13** |
| teammate.stuck_mean_ticks | 0 | 0 | **0** |
| teammate.stuck_pairs | 0 | 0 | **0** |
| teammate.ticks_gt1cm_per_min | 0.07 | 0.27 | **0.17** |
| teammate.ticks_per_min | 0.07 | 0.30 | **0.18** |

### Collision depth

| metric | home | away | teams mean |
|---|---:|---:|---:|
| depth.carrier_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.carrier_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.jostle_pair_ticks_per_10min | 0 | 0 | **0** |
| depth.max_cm | 14.67 | 14.67 | **14.67** |
| depth.mean_cm | 10.80 | 10.80 | **10.80** |
| depth.restart_onset_episodes_per_10min | 2.67 | 2.67 | **2.67** |
| depth.running_ticks_gt10cm_per_10min | 0 | 0 | **0** |
| depth.running_ticks_gt5cm_per_10min | 0 | 0 | **0** |
| depth.ticks_gt10cm_per_10min | 2 | 2 | **2** |
| depth.ticks_gt5cm_per_10min | 3 | 3 | **3** |

### Coordination

| metric | home | away | teams mean |
|---|---:|---:|---:|
| cruise_over72_pct | 30.94 | 33.27 | **32.11** |
| dual_chaser_pct_of_loose | 17.27 | 12.21 | **14.74** |
| dual_chaser_ticks_per_min | 424.7 | 303.4 | **364.0** |
| engagers3_pct_of_carrier_ticks | 0 | 0.01 | **0.01** |
| engagers3_ticks_per_min | 0 | 0.07 | **0.03** |
| mark_steal_per_defender_min | 0.21 | 0.27 | **0.24** |
| max_simultaneous_chasers | 4 | 4.33 | **4.17** |

### Aerial

| metric | home | away | teams mean |
|---|---:|---:|---:|
| headers | 15 | 21.33 | **18.17** |
| headers_clear | 1.33 | 0.33 | **0.83** |
| headers_pass | 12.67 | 17.67 | **15.17** |
| headers_shot | 1 | 3.33 | **2.17** |
| jumps_gk | 3 | 1.67 | **2.33** |
| jumps_outfield | 42 | 37.67 | **39.83** |
| max_airborne_outfield | 1 | 1 | **1** |

### Team shape vs envelope (teams mean)

| metric | in possession | out of possession | 11v11 envelope (m) |
|---|---:|---:|---|
| length_m | 39.19 | 37.14 | 31-46 |
| width_m | 43.39 | 38.67 | 35-48 |
| stretch_m | 18.50 (outside) | 16.97 (outside) | 7-16 |
| nearest_mate_mean_m | 11.61 | 10.71 | none published (in-possession mean near 9-10 m, estimate) |
| nearest_mate_p10_m | 5.72 | 5.48 | none published (in-possession mean near 9-10 m, estimate) |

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

